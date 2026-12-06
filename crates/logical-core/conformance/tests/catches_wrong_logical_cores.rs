//! Runs the suite on a plain core that copies the shards of the address spaces it joins, which must pass, and on wrong
//! versions of it, each of which some suite function must refuse.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use wcontainers_address_space::{
    AddressRange, AddressSpace, MemoryError, SetPermissionsError, SplitError,
};
use wcontainers_capability_table::{
    CapabilityConfig, CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};
use wcontainers_logical_core::{
    AddressSpaceRanges, BorrowForReadError, BorrowForWriteError, LogicalCore,
};
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::{MemoryCapabilityTable, PlacementError};
use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// Bytes that live as long as the test binary, each made unlike the bytes beside it.
#[derive(Clone, Copy)]
struct LeakedBytes {
    bytes: &'static [AtomicU8],
}

fn leaked(length: u64) -> LeakedBytes {
    let length = usize::try_from(length).expect("a test view fits the host's addresses");
    LeakedBytes {
        bytes: Vec::from_iter((usize::MIN..length).map(|index| AtomicU8::new(index as u8))).leak(),
    }
}

impl LeakedBytes {
    fn range(&self, offset: u64, length: usize) -> Option<&'static [AtomicU8]> {
        let start = usize::try_from(offset).ok()?;
        self.bytes.get(start..start.checked_add(length)?)
    }
}

impl VolatileBytes for LeakedBytes {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let range = self.range(offset, LENGTH)?;
        Some(std::array::from_fn(|index| {
            range[index].load(Ordering::SeqCst)
        }))
    }
}

impl VolatileBytesMut for LeakedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Some(range) = self.range(offset, LENGTH) else {
            return false;
        };
        for (byte, written) in range.iter().zip(bytes) {
            byte.store(written, Ordering::SeqCst);
        }
        true
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let mut count = usize::MIN;
        while count < length {
            match source.read_array_at::<1>(source_offset + count as u64) {
                Some(byte) if self.write_array_at(offset + count as u64, byte) => count += 1,
                _ => break,
            }
        }
        count
    }
}

/// How many addresses every address space here covers.
const LENGTH: u64 = u16::MAX as u64 + 1;

#[derive(PartialEq, Debug, Clone, Copy)]
struct Capability {
    number: u64,
    length: u64,
}

impl CapabilityConfig<Capability> for Capability {}

static NEXT_NUMBER: AtomicU64 = AtomicU64::new(u64::MIN);

fn copy(shard: &MemoryShard<LeakedBytes>) -> MemoryShard<LeakedBytes> {
    MemoryShard {
        backing: shard.backing,
        permissions: shard.permissions,
    }
}

/// Shards under their starts.
struct Space {
    shards: BTreeMap<u64, MemoryShard<LeakedBytes>>,
    number: u64,
}

impl MachineOwned for Space {}

impl
    CapabilityTable<
        u64,
        MemoryShard<LeakedBytes>,
        MemoryShard<LeakedBytes>,
        MemoryError,
        MemoryError,
        MemoryError,
        MemoryError,
    > for Space
{
    fn new() -> Result<Self, MemoryError> {
        Ok(Space {
            shards: BTreeMap::new(),
            number: NEXT_NUMBER.fetch_add(1, Ordering::SeqCst),
        })
    }

    fn create(
        &mut self,
        identifier: u64,
        config: MemoryShard<LeakedBytes>,
    ) -> Result<(), CreateError<MemoryError>> {
        if self.shards.contains_key(&identifier) {
            return Err(CreateError::IdentifierTaken);
        }
        self.shards.insert(identifier, config);
        Ok(())
    }

    fn get(&self, identifier: &u64) -> Option<&MemoryShard<LeakedBytes>> {
        self.shards.get(identifier)
    }

    fn drop(&mut self, identifier: &u64) {
        self.shards.remove(identifier);
    }

    fn duplicate_within(
        &mut self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<MemoryError>> {
        Err(DuplicateWithinError::Failed(MemoryError::OutOfMemory))
    }

    fn duplicate_from(
        &mut self,
        _other: &mut Self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateFromError<MemoryError>> {
        Err(DuplicateFromError::Failed(MemoryError::OutOfMemory))
    }
}

impl AddressSpace<LeakedBytes> for Space {
    type AddressSpaceCapability = Capability;

    fn len(&self) -> u64 {
        LENGTH
    }

    fn make_capability(&self) -> Capability {
        Capability {
            number: self.number,
            length: LENGTH,
        }
    }

    fn lookup(&self, address: u64) -> Option<(u64, &MemoryShard<LeakedBytes>)> {
        self.shards
            .iter()
            .find(|(start, shard)| **start <= address && address < **start + shard.backing.len())
            .map(|(start, shard)| (*start, shard))
    }

    fn set_permissions(
        &mut self,
        address: &u64,
        permissions: MemoryPermissions,
    ) -> Result<(), SetPermissionsError> {
        let Some(shard) = self.shards.get_mut(address) else {
            return Err(SetPermissionsError::NothingHeld);
        };
        shard.permissions = permissions;
        Ok(())
    }

    fn split(&mut self, _address: &u64, _offset: u64) -> Result<(), SplitError> {
        Err(SplitError::Failed(MemoryError::OutOfMemory))
    }

    fn presumed_translation_lookaside_buffer_may_overlap(
        &self,
        _core_index: u64,
        _ranges: &[AddressRange],
    ) -> bool {
        true
    }
}

/// Capabilities under their starts.
#[derive(Clone)]
struct Table {
    placed: BTreeMap<u64, Capability>,
}

impl
    CapabilityTable<
        u64,
        Capability,
        Capability,
        PlacementError,
        PlacementError,
        PlacementError,
        PlacementError,
    > for Table
{
    fn new() -> Result<Self, PlacementError> {
        Ok(Table {
            placed: BTreeMap::new(),
        })
    }

    fn create(
        &mut self,
        identifier: u64,
        config: Capability,
    ) -> Result<(), CreateError<PlacementError>> {
        if self.placed.contains_key(&identifier) {
            return Err(CreateError::IdentifierTaken);
        }
        self.placed.insert(identifier, config);
        Ok(())
    }

    fn get(&self, identifier: &u64) -> Option<&Capability> {
        self.placed.get(identifier)
    }

    fn drop(&mut self, identifier: &u64) {
        self.placed.remove(identifier);
    }

    fn duplicate_within(
        &mut self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<PlacementError>> {
        Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory))
    }

    fn duplicate_from(
        &mut self,
        _other: &mut Self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateFromError<PlacementError>> {
        Err(DuplicateFromError::Failed(PlacementError::OutOfMemory))
    }
}

impl MemoryCapabilityTable<LeakedBytes> for Table {
    type AddressSpace = Space;

    fn lookup(&self, address: u64) -> Option<(u64, &Capability)> {
        self.placed
            .iter()
            .find(|(start, capability)| **start <= address && address < **start + capability.length)
            .map(|(start, capability)| (*start, capability))
    }
}

/// Which mistake a wrong version makes; `CORRECT` makes none.
const CORRECT: u8 = 0;
const ASKS_FOR_NOTHING: u8 = 1;
const ASKS_FOR_JOINED_ONES_TOO: u8 = 2;
const LENDS_ONE_BYTE_LATE: u8 = 3;
const NUMBER_CHANGES: u8 = 4;
const WRITES_READ_ONLY_SHARDS: u8 = 5;
const RUNS_DATA: u8 = 6;
const LENDS_PAST_THE_SHARD: u8 = 7;
const KEEPS_THE_OLD_TABLE: u8 = 8;
const INVALIDATES_NOTHING: u8 = 9;
const NEVER_JOINS: u8 = 10;
const READS_FOR_A_WRITE: u8 = 11;

/// A core that copies the shards of each address space it joins, with the mistake `WRONG`.
struct Reference<const WRONG: u8> {
    index: u64,
    table: Table,
    joined: Vec<(Capability, BTreeMap<u64, MemoryShard<LeakedBytes>>)>,
}

impl<const WRONG: u8> MachineOwned for Reference<WRONG> {}

impl<const WRONG: u8> Reference<WRONG> {
    fn new() -> Self {
        Reference {
            index: u64::MIN,
            table: Table::new().expect("an empty table"),
            joined: Vec::new(),
        }
    }

    fn copies_of(space: &Space) -> BTreeMap<u64, MemoryShard<LeakedBytes>> {
        space
            .shards
            .iter()
            .map(|(start, shard)| (*start, copy(shard)))
            .collect()
    }

    fn allows(permissions: MemoryPermissions, access: &Access) -> bool {
        match access {
            Access::Read => matches!(
                permissions.data,
                DataPermission::Read | DataPermission::ReadWrite
            ),
            Access::Write => {
                matches!(permissions.data, DataPermission::ReadWrite)
                    || WRONG == WRITES_READ_ONLY_SHARDS
            }
            Access::Execute => permissions.execute || WRONG == RUNS_DATA,
        }
    }

    fn reach(&self, address: u64, length: u64, access: Access) -> Option<LeakedBytes> {
        let (start_in_task, capability) = self.table.lookup(address)?;
        let (_, copies) = self
            .joined
            .iter()
            .find(|(joined, _)| joined == capability)?;
        let offset = address - start_in_task;
        copies.iter().find_map(|(&start, shard)| {
            let fits =
                WRONG == LENDS_PAST_THE_SHARD || offset + length <= start + shard.backing.len();
            let inside = start <= offset && offset < start + shard.backing.len() && fits;
            let late = if WRONG == LENDS_ONE_BYTE_LATE {
                1
            } else {
                u64::MIN
            };
            let from = usize::try_from(offset - start + late).ok()?;
            let length = usize::try_from(length).ok()?;
            let bytes = shard
                .backing
                .bytes
                .get(from..(from + length).min(shard.backing.bytes.len()))?;
            (inside && Self::allows(shard.permissions, &access)).then_some(LeakedBytes { bytes })
        })
    }
}

impl<const WRONG: u8> LogicalCore<LeakedBytes, Table> for Reference<WRONG> {
    type Kind = ();

    type ReadOnlyBytes<'memory>
        = LeakedBytes
    where
        Self: 'memory;

    type WritableBytes<'memory>
        = LeakedBytes
    where
        Self: 'memory;

    fn core_index(&self) -> u64 {
        self.index
    }

    fn kind(&self) {}

    fn set_memory_capabilities(
        &mut self,
        memory_capabilities: &Table,
        address_spaces: &mut [&mut Space],
    ) -> Vec<u64> {
        if WRONG == NUMBER_CHANGES {
            self.index += 1;
        }
        for space in address_spaces.iter() {
            let capability = space.make_capability();
            let held = memory_capabilities
                .placed
                .values()
                .any(|placed| *placed == capability);
            let joined = self
                .joined
                .iter()
                .position(|(joined, _)| *joined == capability);
            match (held, joined) {
                (true, None) if WRONG != NEVER_JOINS => {
                    self.joined.push((capability, Self::copies_of(space)))
                }
                (false, Some(position)) => {
                    self.joined.remove(position);
                }
                _ => {}
            }
        }
        if WRONG != KEEPS_THE_OLD_TABLE || self.table.placed.is_empty() {
            self.table = memory_capabilities.clone();
        }
        memory_capabilities
            .placed
            .iter()
            .filter(|(_, capability)| {
                WRONG == ASKS_FOR_JOINED_ONES_TOO
                    || !self.joined.iter().any(|(joined, _)| joined == *capability)
            })
            .map(|(start, _)| *start)
            .filter(|_| WRONG != ASKS_FOR_NOTHING)
            .collect()
    }

    fn borrow_for_read(
        &mut self,
        address: u64,
        length: u64,
        access: Access,
    ) -> Result<LeakedBytes, BorrowForReadError> {
        self.reach(address, length, access)
            .ok_or(BorrowForReadError::NotAllowed)
    }

    fn borrow_for_write(
        &mut self,
        address: u64,
        length: u64,
    ) -> Result<LeakedBytes, BorrowForWriteError> {
        let access = if WRONG == READS_FOR_A_WRITE {
            Access::Read
        } else {
            Access::Write
        };
        self.reach(address, length, access)
            .ok_or(BorrowForWriteError::NotWritable)
    }

    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [AddressSpaceRanges<'_, Space>],
    ) {
        if WRONG == INVALIDATES_NOTHING {
            return;
        }
        for batch in address_spaces.iter() {
            let capability = batch.address_space.make_capability();
            if let Some((_, copies)) = self
                .joined
                .iter_mut()
                .find(|(joined, _)| *joined == capability)
            {
                *copies = Self::copies_of(batch.address_space);
            }
        }
    }
}

fn refuses(test: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(test)).is_err()
}

fn new_space() -> Space {
    Space::new().expect("an empty address space")
}

/// Runs every suite function on a version; true for each one that refused it.
fn run_all<const WRONG: u8>() -> Vec<bool> {
    use wcontainers_logical_core_conformance as suite;
    vec![
        refuses(|| {
            suite::asks_for_each_address_space_it_has_not_joined::<LeakedBytes, Table, _>(
                Reference::<WRONG>::new(),
                new_space,
                leaked,
            )
        }),
        refuses(|| {
            suite::lends_the_bytes_of_the_shard_at_the_address::<LeakedBytes, Table, _>(
                Reference::<WRONG>::new(),
                new_space,
                leaked,
            )
        }),
        refuses(|| {
            suite::refuses_what_no_shard_allows::<LeakedBytes, Table, _>(
                Reference::<WRONG>::new(),
                new_space,
                leaked,
            )
        }),
        refuses(|| {
            suite::lends_nothing_of_an_address_space_the_task_let_go::<LeakedBytes, Table, _>(
                Reference::<WRONG>::new(),
                new_space,
                leaked,
            )
        }),
        refuses(|| {
            suite::refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated::<
                LeakedBytes,
                Table,
                _,
            >(Reference::<WRONG>::new(), new_space, leaked)
        }),
    ]
}

#[test]
fn passes_the_correct_reference() {
    assert_eq!(run_all::<CORRECT>(), vec![false; 5]);
}

/// The wrong version and the suite function, by its place in `run_all`, when that function passed the version.
fn passed_by<const WRONG: u8>(target: usize) -> Option<(u8, usize, Vec<bool>)> {
    let refused = run_all::<WRONG>();
    (!refused[target]).then_some((WRONG, target, refused))
}

#[test]
fn refuses_each_wrong_version() {
    let passed: Vec<_> = [
        passed_by::<ASKS_FOR_NOTHING>(0),
        passed_by::<ASKS_FOR_JOINED_ONES_TOO>(0),
        passed_by::<LENDS_ONE_BYTE_LATE>(1),
        passed_by::<NUMBER_CHANGES>(1),
        passed_by::<WRITES_READ_ONLY_SHARDS>(2),
        passed_by::<RUNS_DATA>(2),
        passed_by::<LENDS_PAST_THE_SHARD>(2),
        passed_by::<KEEPS_THE_OLD_TABLE>(3),
        passed_by::<INVALIDATES_NOTHING>(4),
        passed_by::<NEVER_JOINS>(0),
        passed_by::<READS_FOR_A_WRITE>(2),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(
        passed.is_empty(),
        "wrong versions a suite function passed (version, function, every refusal): {passed:?}"
    );
}
