//! Runs the address space, memory capability table and logical core suites on the software memory management unit.

use std::sync::atomic::{AtomicU8, Ordering};

use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
use wcontainers_address_space_software_memory_management_unit::numbers::SpaceNumbers;
use wcontainers_address_space_software_memory_management_unit::shared::SPACE_LENGTH;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

/// A view of a range of bytes that live as long as the test binary, each test's bytes its own.
#[derive(Clone, Copy)]
struct LeakedBytes {
    bytes: &'static [AtomicU8],
}

/// Makes a view of `length` bytes of their own, all zero.
fn leaked(length: u64) -> LeakedBytes {
    let length = usize::try_from(length).expect("a test view fits the host's addresses");
    LeakedBytes {
        bytes: Vec::from_iter((usize::MIN..length).map(|_| AtomicU8::new(u8::MIN))).leak(),
    }
}

impl LeakedBytes {
    /// The bytes from `offset` for `LENGTH` bytes, if they lie inside.
    fn range<const LENGTH: usize>(&self, offset: u64) -> Option<&'static [AtomicU8]> {
        let start = usize::try_from(offset).ok()?;
        self.bytes.get(start..start.checked_add(LENGTH)?)
    }
}

impl VolatileBytes for LeakedBytes {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let range = self.range::<LENGTH>(offset)?;
        Some(std::array::from_fn(|index| {
            range[index].load(Ordering::SeqCst)
        }))
    }
}

impl VolatileBytesMut for LeakedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Some(range) = self.range::<LENGTH>(offset) else {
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

impl SharedVolatileBytes for LeakedBytes {
    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        let start = usize::try_from(offset).expect("an offset inside the view");
        let end = start + usize::try_from(length).expect("a length inside the view");
        LeakedBytes {
            bytes: &self.bytes[start..end],
        }
    }
}

/// One core of a new machine, and a function that makes address spaces of that machine.
fn machine() -> (
    SoftwareLogicalCore<LeakedBytes>,
    impl FnMut() -> SoftwareAddressSpace<LeakedBytes>,
) {
    let Ok(table) = SoftwareMemoryCapabilityTable::<LeakedBytes>::new() else {
        panic!("an empty table could not be made");
    };
    let (mut cores, mut numbers): (Vec<_>, SpaceNumbers) = SoftwareLogicalCore::new_machine(&table);
    let core = cores.pop().expect("the machine has a core");
    let new_space = move || {
        SoftwareAddressSpace::new_on(&mut numbers, SPACE_LENGTH)
            .expect("the machine numbers another address space")
    };
    (core, new_space)
}

mod address_space {
    use super::*;

    wcontainers_address_space_conformance::tests!(
        LeakedBytes,
        SoftwareAddressSpace<LeakedBytes>,
        leaked
    );
}

mod memory_capability_table {
    use super::*;

    wcontainers_memory_capability_table_conformance::tests!(
        LeakedBytes,
        SoftwareMemoryCapabilityTable<LeakedBytes>
    );
}

mod logical_core {
    use super::*;

    wcontainers_logical_core_conformance::tests!(
        LeakedBytes,
        SoftwareMemoryCapabilityTable<LeakedBytes>,
        machine(),
        leaked
    );
}

/// What this implementation does where the interfaces leave a choice: it lends what a copy allows, holds what fits, and
/// answers no for a core with nothing left to drop.
mod choices_of_this_implementation {
    use super::*;
    use wcontainers_address_space::{AddressRange, AddressSpace};
    use wcontainers_address_space_software_memory_management_unit::shared::CORES;
    use wcontainers_logical_core::{AddressSpaceRanges, LogicalCore};
    use wcontainers_memory_capability_table::MemoryCapabilityTable;
    use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};

    /// How many shards of one length fit side by side in an address space.
    const SHARDS_IN_SPACE: u64 = u8::BITS as u64;

    const READ_WRITE: MemoryPermissions = MemoryPermissions {
        data: DataPermission::ReadWrite,
        execute: false,
    };

    const READ_ONLY: MemoryPermissions = MemoryPermissions {
        data: DataPermission::Read,
        execute: false,
    };

    /// The length of the tests' shards.
    const SHARD_LENGTH: u64 = SPACE_LENGTH / SHARDS_IN_SPACE;

    fn shard(permissions: MemoryPermissions) -> MemoryShard<LeakedBytes> {
        MemoryShard {
            backing: leaked(SHARD_LENGTH),
            permissions,
        }
    }

    fn all_of(space: &SoftwareAddressSpace<LeakedBytes>) -> [AddressRange; 1] {
        [AddressRange {
            address: u64::MIN,
            length: space.len(),
        }]
    }

    /// A core of a new machine that joined one address space, holding one read-write shard, placed at `SPACE_LENGTH` in its task.
    fn joined() -> (
        SoftwareLogicalCore<LeakedBytes>,
        SoftwareAddressSpace<LeakedBytes>,
        SoftwareMemoryCapabilityTable<LeakedBytes>,
    ) {
        let (mut core, mut new_space) = machine();
        let mut space = new_space();
        assert!(space.create(SHARD_LENGTH, shard(READ_WRITE)).is_ok());
        let mut table = SoftwareMemoryCapabilityTable::new().expect("an empty table");
        assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
        assert!(
            core.set_memory_capabilities(&table, &mut [&mut space])
                .is_empty()
        );
        (core, space, table)
    }

    #[test]
    fn lends_a_joined_shard_for_reading_and_writing_again_and_again() {
        let (mut core, _space, _table) = joined();
        let address = SPACE_LENGTH + SHARD_LENGTH;
        for _ in 0..2 {
            assert!(core.borrow_for_write(address, 1).is_ok());
            assert!(
                core.borrow_for_read(address, SHARD_LENGTH, Access::Read)
                    .is_ok()
            );
        }
        assert!(
            core.borrow_for_read(address, SHARD_LENGTH + 1, Access::Read)
                .is_err()
        );
    }

    #[test]
    fn lends_through_a_shard_a_change_made_read_only_until_the_core_invalidates_it() {
        let (mut core, mut space, _table) = joined();
        let address = SPACE_LENGTH + SHARD_LENGTH;
        assert!(core.borrow_for_write(address, 1).is_ok());
        assert!(space.set_permissions(&SHARD_LENGTH, READ_ONLY).is_ok());
        assert!(
            core.borrow_for_write(address, 1).is_ok(),
            "the copy the core holds still allows writing"
        );
        let ranges = all_of(&space);
        assert!(
            space.presumed_translation_lookaside_buffer_may_overlap(core.core_index(), &ranges)
        );
        core.invalidate_translation_lookaside_buffer(&mut [AddressSpaceRanges {
            address_space: &mut space,
            ranges: &ranges,
        }]);
        assert!(
            !space.presumed_translation_lookaside_buffer_may_overlap(core.core_index(), &ranges)
        );
        assert!(core.borrow_for_write(address, 1).is_err());
        assert!(core.borrow_for_read(address, 1, Access::Read).is_ok());
    }

    #[test]
    fn a_new_address_space_says_no_for_every_core() {
        let (_, mut new_space) = machine();
        let space = new_space();
        let ranges = all_of(&space);
        for core in u64::MIN..CORES {
            assert!(!space.presumed_translation_lookaside_buffer_may_overlap(core, &ranges));
        }
    }

    #[test]
    fn a_core_that_never_joined_says_no_after_changes() {
        let (core, mut new_space) = machine();
        let mut space = new_space();
        assert!(space.create(SHARD_LENGTH, shard(READ_WRITE)).is_ok());
        assert!(space.set_permissions(&SHARD_LENGTH, READ_ONLY).is_ok());
        space.drop(&SHARD_LENGTH);
        let ranges = all_of(&space);
        for index in u64::MIN..CORES {
            assert!(
                !space.presumed_translation_lookaside_buffer_may_overlap(index, &ranges),
                "core {index} never joined"
            );
        }
        assert!(core.core_index() < CORES);
    }

    #[test]
    fn an_address_space_made_alone_says_no_for_every_core_after_changes() {
        let mut space = SoftwareAddressSpace::<LeakedBytes>::new().expect("an empty address space");
        assert!(space.create(SHARD_LENGTH, shard(READ_WRITE)).is_ok());
        assert!(space.set_permissions(&SHARD_LENGTH, READ_ONLY).is_ok());
        space.drop(&SHARD_LENGTH);
        let ranges = all_of(&space);
        for index in u64::MIN..CORES {
            assert!(
                !space.presumed_translation_lookaside_buffer_may_overlap(index, &ranges),
                "core {index} never joined"
            );
        }
    }

    #[test]
    fn keeps_what_it_joined_across_task_switches() {
        let (mut core, mut space, table) = joined();
        let Ok(empty) = SoftwareMemoryCapabilityTable::new() else {
            panic!("an empty table");
        };
        assert!(core.set_memory_capabilities(&empty, &mut []).is_empty());
        assert!(
            core.set_memory_capabilities(&table, &mut []).is_empty(),
            "the core kept its row while no task held the space"
        );
        assert!(
            core.borrow_for_read(SPACE_LENGTH + SHARD_LENGTH, 1, Access::Read)
                .is_ok()
        );
        assert!(
            core.set_memory_capabilities(&empty, &mut [&mut space])
                .is_empty()
        );
        assert_eq!(
            core.set_memory_capabilities(&table, &mut []),
            vec![SPACE_LENGTH],
            "the core left the space it was handed"
        );
    }

    #[test]
    fn holds_every_change_that_fits() {
        let mut space = SoftwareAddressSpace::<LeakedBytes>::new().expect("an empty address space");
        assert!(space.create(SHARD_LENGTH, shard(READ_WRITE)).is_ok());
        assert!(space.create(SHARD_LENGTH * 2, shard(READ_WRITE)).is_ok());
        assert!(
            space
                .duplicate_within(&SHARD_LENGTH, SHARD_LENGTH * 4)
                .is_ok()
        );
        assert!(space.split(&SHARD_LENGTH, SHARD_LENGTH / 2).is_ok());
        assert!(space.set_permissions(&SHARD_LENGTH, READ_ONLY).is_ok());
        assert_eq!(
            space.lookup(SHARD_LENGTH * 4 + 1).map(|(start, _)| start),
            Some(SHARD_LENGTH * 4)
        );
        let mut other = SoftwareAddressSpace::<LeakedBytes>::new().expect("an empty address space");
        assert!(
            other
                .duplicate_from(&mut space, &(SHARD_LENGTH * 2), SHARD_LENGTH)
                .is_ok()
        );
        assert_eq!(
            other
                .lookup(SHARD_LENGTH)
                .map(|(start, shard)| (start, shard.backing.len())),
            Some((SHARD_LENGTH, SHARD_LENGTH))
        );
        let mut table =
            SoftwareMemoryCapabilityTable::<LeakedBytes>::new().expect("an empty table");
        assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
        assert!(
            table
                .create(SPACE_LENGTH * 2, other.make_capability())
                .is_ok()
        );
        assert!(
            table
                .duplicate_within(&SPACE_LENGTH, SPACE_LENGTH * 4)
                .is_ok()
        );
        assert_eq!(
            table.lookup(SPACE_LENGTH * 3 - 1).map(|(start, _)| start),
            Some(SPACE_LENGTH * 2)
        );
        assert_eq!(
            table.lookup(SPACE_LENGTH * 5 - 1).map(|(start, _)| start),
            Some(SPACE_LENGTH * 4)
        );
        let mut task = SoftwareMemoryCapabilityTable::<LeakedBytes>::new().expect("an empty table");
        assert!(
            task.duplicate_from(&mut table, &(SPACE_LENGTH * 2), u64::MIN)
                .is_ok()
        );
        assert!(task.lookup(SPACE_LENGTH - 1).is_some_and(
            |(start, capability)| start == u64::MIN && *capability == other.make_capability()
        ));
    }
}
