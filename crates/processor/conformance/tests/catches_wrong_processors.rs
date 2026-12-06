//! Runs the suite on a plain processor that lends each core under a lock on the calling thread, which must pass, and on
//! wrong versions of it, each of which some suite function must refuse.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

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
use wcontainers_memory_shard::{Access, MemoryPermissions, MemoryShard};
use wcontainers_processor::Processor;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// Bytes the processor suite never reaches: it lends cores, not memory.
struct NoBytes;

impl VolatileBytes for NoBytes {
    fn len(&self) -> u64 {
        u64::MIN
    }

    fn read_array_at<const LENGTH: usize>(&self, _offset: u64) -> Option<[u8; LENGTH]> {
        None
    }
}

impl VolatileBytesMut for NoBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, _offset: u64, _bytes: [u8; LENGTH]) -> bool {
        false
    }

    fn copy_from(
        &mut self,
        _offset: u64,
        _source: &Self,
        _source_offset: u64,
        _length: usize,
    ) -> usize {
        usize::MIN
    }
}

#[derive(PartialEq)]
struct Capability;

impl CapabilityConfig<Capability> for Capability {}

/// An address space the processor suite never makes.
struct Space;

impl MachineOwned for Space {}

impl
    CapabilityTable<
        u64,
        MemoryShard<NoBytes>,
        MemoryShard<NoBytes>,
        MemoryError,
        MemoryError,
        MemoryError,
        MemoryError,
    > for Space
{
    fn new() -> Result<Self, MemoryError> {
        Err(MemoryError::OutOfMemory)
    }

    fn create(
        &mut self,
        _identifier: u64,
        _config: MemoryShard<NoBytes>,
    ) -> Result<(), CreateError<MemoryError>> {
        Err(CreateError::Failed(MemoryError::OutOfMemory))
    }

    fn get(&self, _identifier: &u64) -> Option<&MemoryShard<NoBytes>> {
        None
    }

    fn drop(&mut self, _identifier: &u64) {}

    fn duplicate_within(
        &mut self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<MemoryError>> {
        Err(DuplicateWithinError::NothingHeld)
    }

    fn duplicate_from(
        &mut self,
        _other: &mut Self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateFromError<MemoryError>> {
        Err(DuplicateFromError::NothingHeld)
    }
}

impl AddressSpace<NoBytes> for Space {
    type AddressSpaceCapability = Capability;

    fn len(&self) -> u64 {
        u64::MIN
    }

    fn make_capability(&self) -> Capability {
        Capability
    }

    fn lookup(&self, _address: u64) -> Option<(u64, &MemoryShard<NoBytes>)> {
        None
    }

    fn set_permissions(
        &mut self,
        _address: &u64,
        _permissions: MemoryPermissions,
    ) -> Result<(), SetPermissionsError> {
        Err(SetPermissionsError::NothingHeld)
    }

    fn split(&mut self, _address: &u64, _offset: u64) -> Result<(), SplitError> {
        Err(SplitError::NothingHeld)
    }

    fn presumed_translation_lookaside_buffer_may_overlap(
        &self,
        _core_index: u64,
        _ranges: &[AddressRange],
    ) -> bool {
        true
    }
}

/// A task's table the processor suite never fills.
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
        _identifier: u64,
        _config: Capability,
    ) -> Result<(), CreateError<PlacementError>> {
        Err(CreateError::Failed(PlacementError::OutOfMemory))
    }

    fn get(&self, identifier: &u64) -> Option<&Capability> {
        self.placed.get(identifier)
    }

    fn drop(&mut self, _identifier: &u64) {}

    fn duplicate_within(
        &mut self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<PlacementError>> {
        Err(DuplicateWithinError::NothingHeld)
    }

    fn duplicate_from(
        &mut self,
        _other: &mut Self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateFromError<PlacementError>> {
        Err(DuplicateFromError::NothingHeld)
    }
}

impl MemoryCapabilityTable<NoBytes> for Table {
    type AddressSpace = Space;

    fn lookup(&self, _address: u64) -> Option<(u64, &Capability)> {
        None
    }
}

/// Which mistake a wrong version makes; `CORRECT` makes none.
const CORRECT: u8 = 0;
const LISTS_NOTHING: u8 = 1;
const REFUSES_EVERY_RUN: u8 = 2;
const KIND_DIFFERS_FROM_THE_LISTING: u8 = 3;
const LENDS_THE_NEXT_CORE: u8 = 4;
const LISTS_A_NUMBER_TWICE: u8 = 5;

/// How many cores the reference processor has.
const CORES: u64 = u8::BITS as u64;

/// A core that knows its number and kind and lends no memory.
struct Core {
    index: u64,
    kind: u64,
}

impl MachineOwned for Core {}

impl LogicalCore<NoBytes, Table> for Core {
    type Kind = u64;

    type ReadOnlyBytes<'memory>
        = NoBytes
    where
        Self: 'memory;

    type WritableBytes<'memory>
        = NoBytes
    where
        Self: 'memory;

    fn core_index(&self) -> u64 {
        self.index
    }

    fn kind(&self) -> u64 {
        self.kind
    }

    fn set_memory_capabilities(
        &mut self,
        memory_capabilities: &Table,
        _address_spaces: &mut [&mut Space],
    ) -> Vec<u64> {
        memory_capabilities.placed.keys().copied().collect()
    }

    fn borrow_for_read(
        &mut self,
        _address: u64,
        _length: u64,
        _access: Access,
    ) -> Result<NoBytes, BorrowForReadError> {
        Err(BorrowForReadError::NotAllowed)
    }

    fn borrow_for_write(
        &mut self,
        _address: u64,
        _length: u64,
    ) -> Result<NoBytes, BorrowForWriteError> {
        Err(BorrowForWriteError::NotWritable)
    }

    fn invalidate_translation_lookaside_buffer(
        &mut self,
        _address_spaces: &mut [AddressSpaceRanges<'_, Space>],
    ) {
    }
}

/// Cores under locks, each lent to one work at a time on the calling thread, with the mistake `WRONG`.
struct Reference<const WRONG: u8> {
    cores: Vec<Mutex<Core>>,
}

impl<const WRONG: u8> MachineOwned for Reference<WRONG> {}

impl<const WRONG: u8> Reference<WRONG> {
    fn new() -> Self {
        let kind_of = |index: u64| index % 2;
        Reference {
            cores: (u64::MIN..CORES)
                .map(|index| {
                    Mutex::new(Core {
                        index,
                        kind: kind_of(index),
                    })
                })
                .collect(),
        }
    }
}

impl<const WRONG: u8> Processor<NoBytes, Table> for Reference<WRONG> {
    type Core = Core;

    type ListCoresError = ();

    type RunOnCoreError = ();

    fn list_cores(&self) -> Result<Vec<(u64, u64)>, ()> {
        if WRONG == LISTS_NOTHING {
            return Ok(Vec::new());
        }
        Ok(self
            .cores
            .iter()
            .map(|core| {
                let core = core.lock().expect("an unpoisoned core");
                let number = if WRONG == LISTS_A_NUMBER_TWICE {
                    core.index / 2
                } else {
                    core.index
                };
                let kind = if WRONG == KIND_DIFFERS_FROM_THE_LISTING {
                    core.kind + 1
                } else {
                    core.kind
                };
                (number, kind)
            })
            .collect())
    }

    fn run_on_core<Output>(
        &self,
        core_index: u64,
        work: impl FnOnce(&mut Core) -> Output,
    ) -> Result<Output, ()> {
        if WRONG == REFUSES_EVERY_RUN {
            return Err(());
        }
        let lent = if WRONG == LENDS_THE_NEXT_CORE {
            (core_index + 1) % CORES
        } else {
            core_index
        };
        let core = self
            .cores
            .get(usize::try_from(lent).map_err(|_| ())?)
            .ok_or(())?;
        let mut core = core.lock().map_err(|_| ())?;
        Ok(work(&mut core))
    }
}

fn refuses(test: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(test)).is_err()
}

/// Runs every suite function on a version; true for each one that refused it.
fn run_all<const WRONG: u8>() -> Vec<bool> {
    use wcontainers_processor_conformance as suite;
    vec![
        refuses(|| suite::lists_the_same_cores_again(Reference::<WRONG>::new())),
        refuses(|| suite::runs_the_work_on_the_calling_thread(Reference::<WRONG>::new())),
        refuses(|| suite::runs_the_work_once_for_each_listed_core(Reference::<WRONG>::new())),
        refuses(|| suite::lends_each_listed_core_under_its_number(Reference::<WRONG>::new())),
    ]
}

#[test]
fn passes_the_correct_reference() {
    assert_eq!(run_all::<CORRECT>(), vec![false; 4]);
}

/// The wrong version and the suite function, by its place in `run_all`, when that function passed the version.
fn passed_by<const WRONG: u8>(target: usize) -> Option<(u8, usize, Vec<bool>)> {
    let refused = run_all::<WRONG>();
    (!refused[target]).then_some((WRONG, target, refused))
}

#[test]
fn refuses_each_wrong_version() {
    let passed: Vec<_> = [
        passed_by::<LISTS_NOTHING>(0),
        passed_by::<REFUSES_EVERY_RUN>(1),
        passed_by::<KIND_DIFFERS_FROM_THE_LISTING>(2),
        passed_by::<LENDS_THE_NEXT_CORE>(3),
        passed_by::<LISTS_A_NUMBER_TWICE>(3),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(
        passed.is_empty(),
        "wrong versions a suite function passed (version, function, every refusal): {passed:?}"
    );
}
