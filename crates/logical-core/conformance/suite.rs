//! The tests every implementation of wcontainers-logical-core runs, written against its traits alone.
//!
//! Each suite function takes a core of a new machine, which also allocates the memory of the shards it places, with the machine's
//! memory and a maker of address spaces of that memory.
//!
//! The suite is plain code that Verus does not check, so before each call whose bounds are a requirement it checks them itself.

use wcontainers_address_space::{AddressRange, AddressSpace, AddressSpaceCapability};
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::{AddressSpaceRanges, LogicalCore};
use wcontainers_memory::Memory;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// A core of a new machine, with the machine's memory and a maker of empty address spaces of a given length made from it.
pub struct CoreUnderTest<Core, M, NewSpace> {
    pub core: Core,
    /// The memory of the core's machine, which the tables, address spaces and views are made from.
    pub memory: M,
    /// Makes an empty address space of the memory's machine that covers the given number of addresses.
    pub new_space: NewSpace,
}

/// How many addresses each address space the tests place covers: no multiple of a word, so the bytes at one offset of two
/// address spaces placed end to end in a task differ in their address's low byte.
const SPACE_LENGTH: u64 = u16::MAX as u64;

/// Where the shard starts in each address space, so that its address in the task differs from its address in the space.
const SHARD_START: u64 = u8::MAX as u64;

/// How long the shard in each address space is: no multiple of a word, so a lend rounded to a word is seen.
const SHARD_LENGTH: u64 = u8::MAX as u64;

/// Where the shard of the second address space of a batch starts: at the end of its address space, far past the ranges
/// invalidated for the first, so each is invalidated by its own ranges alone.
const LATER_SHARD_START: u64 = SPACE_LENGTH - SHARD_LENGTH;

/// Slots of the task's table far from the first slot and from each other, so that no two address spaces there meet.
const FAR_SLOTS: [u64; 2] = [u8::BITS as u64, u16::BITS as u64];

/// The length of a word, the middle length the tests borrow.
const WORD: u64 = size_of::<u32>() as u64;

/// What a shard the tests write allows: reading and writing data, running nothing.
const READ_WRITE: MemoryPermissions = MemoryPermissions {
    data: DataPermission::ReadWrite,
    execute: false,
};

/// What a shard the tests only read allows.
const READ_ONLY: MemoryPermissions = MemoryPermissions {
    data: DataPermission::Read,
    execute: false,
};

/// Each data permission a shard may have.
const DATA_PERMISSIONS: [DataPermission; 3] = [
    DataPermission::None,
    DataPermission::Read,
    DataPermission::ReadWrite,
];

/// Returns each access an instruction may make.
fn every_access() -> [Access; 3] {
    [Access::Read, Access::Write, Access::Execute]
}

/// Returns each permission a shard may have.
fn every_permission() -> impl Iterator<Item = MemoryPermissions> {
    DATA_PERMISSIONS.into_iter().flat_map(|data| {
        [false, true]
            .into_iter()
            .map(move |execute| MemoryPermissions { data, execute })
    })
}

/// Says whether a shard's permissions allow an access, as the address space interface states it.
fn allows(permissions: MemoryPermissions, access: &Access) -> bool {
    match access {
        Access::Read => matches!(
            permissions.data,
            DataPermission::Read | DataPermission::ReadWrite
        ),
        Access::Write => matches!(permissions.data, DataPermission::ReadWrite),
        Access::Execute => permissions.execute,
    }
}

/// Returns the offsets into a shard and the lengths the tests borrow there: a byte and a word from its first and its second byte,
/// a word from its second word, its last byte, and the whole shard.
fn borrows() -> [(u64, u64); 7] {
    let byte = size_of::<u8>() as u64;
    [
        (u64::MIN, byte),
        (byte, byte),
        (SHARD_LENGTH - byte, byte),
        (u64::MIN, WORD),
        (byte, WORD),
        (WORD, WORD),
        (u64::MIN, SHARD_LENGTH),
    ]
}

/// Returns the byte a test writes at a task's address in one round: the address's low byte moved on by the round, so each round
/// writes every byte unlike the other round.
fn byte_for(address: u64, round: u8) -> u8 {
    address.to_le_bytes()[usize::MIN].wrapping_add(round)
}

/// The rounds of writes: each writes every byte unlike the round before.
const ROUNDS: [u8; 2] = [u8::MAX, u8::MIN];

/// The round whose bytes a shard holds when it is placed, unlike either round of writes.
const PLACED_ROUND: u8 = u8::MAX - 1;

/// One address space with one shard in it, placed in a task's table.
struct PlacedSpace<Space> {
    space: Space,
    /// Where the address space starts in the task.
    start_in_task: u64,
    /// Where the shard starts in the address space.
    shard_start: u64,
    shard_length: u64,
}

impl<Space> PlacedSpace<Space> {
    /// Returns the task's address of the byte `offset` bytes into the shard.
    fn address(&self, offset: u64) -> u64 {
        self.start_in_task + self.shard_start + offset
    }

    /// Returns the range of the address space the shard covers.
    fn shard_range(&self) -> AddressRange {
        AddressRange {
            address: self.shard_start,
            length: self.shard_length,
        }
    }
}

/// Makes an address space with one shard of the permissions at `shard_start` in it, its bytes those of the placed round, and
/// places it in the table at the `slot`-th place; a placement refused here is seen by the borrows that follow.
fn place<M: Memory, Table: MemoryCapabilityTable<M>, Core: LogicalCore<M, Table>>(
    table: &mut Table,
    core: &mut Core,
    memory: &M,
    new_space: &mut impl FnMut(&M, u64) -> Table::AddressSpace,
    slot: u64,
    permissions: MemoryPermissions,
    shard_start: u64,
) -> PlacedSpace<Table::AddressSpace> {
    let mut space = new_space(memory, SPACE_LENGTH);
    let length = space.as_capability().len();
    let shard_length = SHARD_LENGTH;
    let start_in_task = length * (slot + 1);
    let Ok(mut backing) = core.allocate(shard_length) else {
        panic!("the core could not allocate {shard_length} bytes");
    };
    for offset in u64::MIN..backing.len() {
        let address = start_in_task + shard_start + offset;
        backing.write_array_at(offset, [byte_for(address, PLACED_ROUND)]);
    }
    let _ = space.create(
        shard_start,
        MemoryShard {
            backing,
            permissions,
        },
    );
    let _ = table.create(start_in_task, space.as_capability().clone());
    PlacedSpace {
        space,
        start_in_task,
        shard_start,
        shard_length,
    }
}

/// Makes an empty task's table of the memory's machine.
fn empty_table<M: Memory, Table: MemoryCapabilityTable<M>>(memory: &M) -> Table {
    let Ok(table) = Table::new(memory) else {
        panic!("an empty table could not be made");
    };
    table
}

/// Reads one byte of the shard of a placed address space, through the address space itself.
fn byte_in_shard<M: Memory, Space: AddressSpace<M>>(
    placed: &PlacedSpace<Space>,
    offset: u64,
) -> u8 {
    let Some((_, shard)) = placed.space.lookup(placed.shard_start) else {
        panic!("the shard is no longer held");
    };
    assert!(
        offset < shard.backing.len(),
        "the shard holds no byte at {offset}"
    );
    let [byte] = shard.backing.read_array_at::<1>(offset);
    byte
}

/// Checks that setting a task's table names exactly the starts of the address spaces the core has not joined.
pub fn asks_for_each_address_space_it_has_not_joined<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Table>,
>(
    machine: CoreUnderTest<Core, M, impl FnMut(&M, u64) -> Table::AddressSpace>,
) {
    let CoreUnderTest {
        mut core,
        memory,
        mut new_space,
    } = machine;
    let mut table = empty_table::<M, Table>(&memory);
    let mut first = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        u64::MIN,
        READ_WRITE,
        SHARD_START,
    );
    let mut second = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        FAR_SLOTS[0],
        READ_WRITE,
        SHARD_START,
    );
    let mut third = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        FAR_SLOTS[1],
        READ_WRITE,
        SHARD_START,
    );
    let mut missing = core.set_memory_capabilities(&table, &mut []);
    missing.sort_unstable();
    assert_eq!(
        missing,
        vec![
            first.start_in_task,
            second.start_in_task,
            third.start_in_task
        ]
    );
    let mut missing = core.set_memory_capabilities(&table, &mut [&mut second.space]);
    missing.sort_unstable();
    assert_eq!(missing, vec![first.start_in_task, third.start_in_task]);
    let missing = core.set_memory_capabilities(&table, &mut [&mut first.space, &mut third.space]);
    assert!(
        missing.is_empty(),
        "the core still lacks {missing:?} after every address space was handed to it"
    );
    let missing = core.set_memory_capabilities(&table, &mut []);
    assert!(missing.is_empty(), "the core lacks {missing:?} it joined");
}

/// Checks that bytes written through a borrow of each length at each offset land in the shard and are read back.
pub fn lends_the_bytes_of_the_shard_at_the_address<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Table>,
>(
    machine: CoreUnderTest<Core, M, impl FnMut(&M, u64) -> Table::AddressSpace>,
) {
    let CoreUnderTest {
        mut core,
        memory,
        mut new_space,
    } = machine;
    let mut table = empty_table::<M, Table>(&memory);
    let mut first = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        u64::MIN,
        READ_WRITE,
        SHARD_START,
    );
    let mut second = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        FAR_SLOTS[0],
        READ_WRITE,
        SHARD_START,
    );
    let index = core.core_index();
    core.set_memory_capabilities(&table, &mut [&mut first.space, &mut second.space]);
    for placed in [&first, &second] {
        for (offset, length) in borrows() {
            for round in ROUNDS {
                let address = placed.address(offset);
                let Ok(mut bytes) = core.borrow_for_write(address, length) else {
                    panic!(
                        "{length} bytes at {address:#x} of a read-write shard were not lent for writing"
                    );
                };
                assert_eq!(bytes.len(), length, "the suite writes only the bytes lent");
                for written in u64::MIN..length {
                    bytes.write_array_at(written, [byte_for(address + written, round)]);
                }
                drop(bytes);
                for written in u64::MIN..length {
                    assert_eq!(
                        byte_in_shard(placed, offset + written),
                        byte_for(address + written, round),
                        "the byte {written} of a write of {length} at {address:#x} did not land in the shard"
                    );
                }
                let Ok(bytes) = core.borrow_for_read(address, length, Access::Read) else {
                    panic!(
                        "{length} bytes at {address:#x} of a read-write shard were not lent for reading"
                    );
                };
                assert_eq!(bytes.len(), length, "the suite reads only the bytes lent");
                for read in u64::MIN..length {
                    assert_eq!(
                        bytes.read_array_at::<1>(read),
                        [byte_for(address + read, round)],
                        "the byte {read} of a read of {length} at {address:#x} is not the shard's"
                    );
                }
            }
        }
    }
    assert_eq!(core.core_index(), index, "the core's index changed");
}

/// Checks that a joined shard of each permission is lent for exactly the accesses its permissions allow, at two lengths.
pub fn lends_a_shard_for_the_accesses_it_allows<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Table>,
>(
    machine: CoreUnderTest<Core, M, impl FnMut(&M, u64) -> Table::AddressSpace>,
) {
    let CoreUnderTest {
        mut core,
        memory,
        mut new_space,
    } = machine;
    let mut table = empty_table::<M, Table>(&memory);
    let mut placed: Vec<_> = every_permission()
        .zip(u64::MIN..)
        .map(|(permissions, slot)| {
            (
                place(
                    &mut table,
                    &mut core,
                    &memory,
                    &mut new_space,
                    slot,
                    permissions,
                    SHARD_START,
                ),
                permissions,
            )
        })
        .collect();
    let mut handed: Vec<_> = placed
        .iter_mut()
        .map(|(placed, _)| &mut placed.space)
        .collect();
    core.set_memory_capabilities(&table, &mut handed);
    for (placed, permissions) in &placed {
        for length in [size_of::<u8>() as u64, WORD] {
            let address = placed.address(u64::MIN);
            for access in every_access() {
                let allowed = allows(*permissions, &access);
                let lent = core.borrow_for_read(address, length, access);
                assert_eq!(
                    lent.is_ok(),
                    allowed,
                    "a borrow of {length} bytes at {address:#x} for reading was answered against the shard's permissions"
                );
                if let Ok(bytes) = lent {
                    assert_eq!(bytes.len(), length, "the suite reads only the bytes lent");
                    for read in u64::MIN..length {
                        assert_eq!(
                            bytes.read_array_at::<1>(read),
                            [byte_for(address + read, PLACED_ROUND)],
                            "the byte {read} of a borrow at {address:#x} is not the shard's"
                        );
                    }
                }
            }
            assert_eq!(
                core.borrow_for_write(address, length).is_ok(),
                allows(*permissions, &Access::Write),
                "a borrow of {length} bytes at {address:#x} for writing was answered against the shard's permissions"
            );
        }
    }
}

/// Checks that nothing is lent past a shard or outside every address space of the task, for two lengths.
pub fn refuses_what_no_shard_allows<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Table>,
>(
    machine: CoreUnderTest<Core, M, impl FnMut(&M, u64) -> Table::AddressSpace>,
) {
    let CoreUnderTest {
        mut core,
        memory,
        mut new_space,
    } = machine;
    let mut table = empty_table::<M, Table>(&memory);
    let mut placed = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        u64::MIN,
        READ_WRITE,
        SHARD_START,
    );
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    for length in [size_of::<u8>() as u64, WORD, SHARD_LENGTH + 1] {
        let past = SHARD_LENGTH - length + 1;
        if past != SHARD_LENGTH {
            assert!(
                core.borrow_for_read(placed.address(past), length, Access::Read)
                    .is_err(),
                "{length} bytes from {past} bytes into the shard, past its end, were lent"
            );
        }
        assert!(
            core.borrow_for_write(placed.address(past), length).is_err(),
            "{length} bytes from {past} bytes into the shard, past its end, were lent for writing"
        );
        assert!(
            core.borrow_for_read(placed.address(SHARD_LENGTH), length, Access::Read)
                .is_err(),
            "no shard holds the byte"
        );
        assert!(
            core.borrow_for_read(SHARD_START, length, Access::Read)
                .is_err(),
            "the shard was found at its address in the address space, below every address space of the task"
        );
    }
}

/// Checks that nothing is lent at the addresses of an address space the task's table no longer holds.
pub fn lends_nothing_of_an_address_space_the_task_let_go<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Table>,
>(
    machine: CoreUnderTest<Core, M, impl FnMut(&M, u64) -> Table::AddressSpace>,
) {
    let CoreUnderTest {
        mut core,
        memory,
        mut new_space,
    } = machine;
    let mut table = empty_table::<M, Table>(&memory);
    let mut placed = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        u64::MIN,
        READ_WRITE,
        SHARD_START,
    );
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    assert!(
        core.borrow_for_read(placed.address(u64::MIN), 1, Access::Read)
            .is_ok(),
        "a joined address space was not lent"
    );
    let missing = core.set_memory_capabilities(&empty_table::<M, Table>(&memory), &mut []);
    assert!(
        missing.is_empty(),
        "the core asks for {missing:?} of an empty table"
    );
    assert!(
        core.borrow_for_read(placed.address(u64::MIN), 1, Access::Read)
            .is_err(),
        "a let-go address space was read through a kept copy"
    );
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    let missing =
        core.set_memory_capabilities(&empty_table::<M, Table>(&memory), &mut [&mut placed.space]);
    assert!(
        missing.is_empty(),
        "the core asks for {missing:?} of an empty table it was handed more than"
    );
    assert!(
        core.borrow_for_read(placed.address(u64::MIN), 1, Access::Read)
            .is_err(),
        "a let-go address space was read"
    );
    assert!(
        core.borrow_for_write(placed.address(u64::MIN), 1).is_err(),
        "a let-go address space was written"
    );
}

/// Checks that once shards are made read-only and their ranges invalidated, alone or in a batch, no write is lent.
pub fn refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Table>,
>(
    machine: CoreUnderTest<Core, M, impl FnMut(&M, u64) -> Table::AddressSpace>,
) {
    let CoreUnderTest {
        mut core,
        memory,
        mut new_space,
    } = machine;
    let mut table = empty_table::<M, Table>(&memory);
    let mut alone = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        u64::MIN,
        READ_WRITE,
        SHARD_START,
    );
    let mut first = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        FAR_SLOTS[0],
        READ_WRITE,
        SHARD_START,
    );
    let mut second = place(
        &mut table,
        &mut core,
        &memory,
        &mut new_space,
        FAR_SLOTS[1],
        READ_WRITE,
        LATER_SHARD_START,
    );
    core.set_memory_capabilities(
        &table,
        &mut [&mut alone.space, &mut first.space, &mut second.space],
    );
    // The shard of each address space is written, so the core holds a copy of it, and made read-only; the batch's copies are made
    // after the first invalidate, which may drop every copy the core holds, so only the batch's own ranges can drop them.
    for (index, placed) in [&mut alone, &mut first, &mut second]
        .into_iter()
        .enumerate()
    {
        let last = placed.shard_length - 1;
        assert!(
            core.borrow_for_write(placed.address(last), 1).is_ok(),
            "a joined read-write shard was not lent for writing"
        );
        // An address space may lack the memory to change a shard's permissions; the core then may still lend it for writing.
        if placed
            .space
            .set_permissions(&placed.shard_start, READ_ONLY)
            .is_err()
        {
            return;
        }
        if index == usize::MIN {
            let range = [placed.shard_range()];
            core.invalidate_translation_lookaside_buffer(&mut [AddressSpaceRanges {
                address_space: &mut placed.space,
                ranges: &range,
            }]);
            assert!(
                core.borrow_for_write(placed.address(last), 1).is_err(),
                "an invalidated shard was lent for its old permissions"
            );
        }
    }
    let nothing_held = AddressRange {
        address: u64::MIN,
        length: first.shard_start,
    };
    let first_ranges = [nothing_held, first.shard_range()];
    let second_ranges = [nothing_held, second.shard_range()];
    core.invalidate_translation_lookaside_buffer(&mut [
        AddressSpaceRanges {
            address_space: &mut first.space,
            ranges: &first_ranges,
        },
        AddressSpaceRanges {
            address_space: &mut second.space,
            ranges: &second_ranges,
        },
    ]);
    // The second first: a borrow the core cannot answer from a copy may drop every copy it holds, which would hide a batch that
    // skips the second address space.
    for placed in [&second, &first] {
        let last = placed.shard_length - 1;
        assert!(
            core.borrow_for_write(placed.address(last), 1).is_err(),
            "a shard invalidated in a batch was lent for its old permissions"
        );
        assert!(
            core.borrow_for_read(placed.address(last), 1, Access::Read)
                .is_ok(),
            "a read-only shard was not lent for reading"
        );
    }
}

/// Runs each suite function above as its own test, on a core and makers made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn asks_for_each_address_space_it_has_not_joined() {
            $crate::asks_for_each_address_space_it_has_not_joined($value);
        }

        #[test]
        fn lends_the_bytes_of_the_shard_at_the_address() {
            $crate::lends_the_bytes_of_the_shard_at_the_address($value);
        }

        #[test]
        fn lends_a_shard_for_the_accesses_it_allows() {
            $crate::lends_a_shard_for_the_accesses_it_allows($value);
        }

        #[test]
        fn refuses_what_no_shard_allows() {
            $crate::refuses_what_no_shard_allows($value);
        }

        #[test]
        fn lends_nothing_of_an_address_space_the_task_let_go() {
            $crate::lends_nothing_of_an_address_space_the_task_let_go($value);
        }

        #[test]
        fn refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated() {
            $crate::refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated($value);
        }
    };
}
