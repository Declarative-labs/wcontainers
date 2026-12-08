//! The tests every implementation of wcontainers-memory-capability-table runs, written against its traits alone.
//!
//! Each suite function takes a machine's memory, which it makes its tables from, a maker of address spaces of that memory and a
//! core of that machine, which allocates the memory of the shards it places.

use wcontainers_address_space::{AddressSpace, AddressSpaceCapability};
use wcontainers_capability_table::{
    CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};
use wcontainers_logical_core::LogicalCore;
use wcontainers_memory::Memory;
use wcontainers_memory_capability_table::{MemoryCapabilityTable, PlacementError};
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// A machine's memory, with a maker of empty address spaces of a given length made from it, and a core of the same machine.
pub struct TableMakers<M, NewSpace, Core> {
    pub memory: M,
    /// Makes an empty address space of the memory's machine that covers the given number of addresses.
    pub new_space: NewSpace,
    /// Allocates the memory of the shards the suite places.
    pub core: Core,
}

/// The capability of an address space of the table's kind.
type Capability<M, Table> =
    <<Table as MemoryCapabilityTable<M>>::AddressSpace as AddressSpace<M>>::AddressSpaceCapability;

/// Returns the lengths of the address spaces the tests place: a long one and a short one.
fn space_lengths() -> [u64; 2] {
    [u64::from(u16::MAX) + 1, u64::from(u8::MAX) + 1]
}

/// Makes an empty table from the memory.
fn new_table<M: Memory, Table: MemoryCapabilityTable<M>>(memory: &M) -> Table {
    let Ok(table) = Table::new(memory) else {
        panic!("an empty table could not be made");
    };
    table
}

/// Makes an address space of `length` addresses and returns its capability.
fn capability_of<M: Memory, Table: MemoryCapabilityTable<M>>(
    memory: &M,
    new_space: &mut impl FnMut(&M, u64) -> Table::AddressSpace,
    length: u64,
) -> Capability<M, Table> {
    let space = new_space(memory, length);
    assert_eq!(
        space.as_capability().len(),
        length,
        "the maker gives address spaces of the asked length"
    );
    space.as_capability().clone()
}

/// Checks that the lookup of an address finds the address space placed at `start`.
fn finds<M: Memory, Table: MemoryCapabilityTable<M>>(
    table: &Table,
    address: u64,
    start: u64,
    capability: &Capability<M, Table>,
) {
    let Some((found_start, found)) = table.lookup(address) else {
        panic!("no address space was found at {address:#x}, inside the one at {start:#x}");
    };
    assert_eq!(
        found_start, start,
        "the address space found at {address:#x}"
    );
    assert!(found == capability);
    assert!(
        table.get(&start) == Some(capability),
        "the address space found at {address:#x} is not held under its start {start:#x}"
    );
}

/// Checks that the lookup of an address finds no address space.
fn finds_nothing<M: Memory, Table: MemoryCapabilityTable<M>>(table: &Table, address: u64) {
    assert!(
        table.lookup(address).is_none(),
        "an address space was found at {address:#x}, where none is placed"
    );
}

/// Checks that a new table places no address space anywhere.
pub fn holds_nothing_when_new<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let table: Table = new_table(&makers.memory);
    for address in [u64::MIN, space_lengths()[0], u64::MAX] {
        finds_nothing(&table, address);
    }
    assert!(table.get(&u64::MIN).is_none());
}

/// Checks that placed address spaces of two lengths are found from their start to their last address and nowhere else.
pub fn finds_a_placed_address_space_at_each_of_its_addresses<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let mut table: Table = new_table(&memory);
    let [long, short] = space_lengths();
    let placed = [(long, long), (long * 3, short)];
    for (start, length) in placed {
        let capability = capability_of::<M, Table>(&memory, &mut new_space, length);
        let Ok(()) = table.create(start, capability) else {
            panic!("an address space could not be placed in an empty part of the table");
        };
    }
    for (start, length) in placed {
        let Some(held) = table.get(&start) else {
            panic!("the placed address space is not held under its start");
        };
        finds(&table, start, start, held);
        finds(&table, start + length / 2, start, held);
        finds(&table, start + length - 1, start, held);
        assert!(
            table.get(&(start + 1)).is_none(),
            "a capability is held under an address inside one, not under its start"
        );
        finds_nothing(&table, start - 1);
        finds_nothing(&table, start + length);
    }
}

/// Checks that an address space is refused as taken at a placed one's start, as an overlap over its addresses, and placed right
/// beside it; each refused capability comes back.
pub fn refuses_an_address_space_over_a_placed_one<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let mut table: Table = new_table(&memory);
    let [long, short] = space_lengths();
    let start = long * 2;
    let placed = capability_of::<M, Table>(&memory, &mut new_space, long);
    assert!(table.create(start, placed).is_ok());
    for length in space_lengths() {
        let refused = capability_of::<M, Table>(&memory, &mut new_space, length);
        let kept = refused.clone();
        match table.create(start, refused) {
            Err((CreateError::IdentifierTaken, returned)) => assert!(returned == kept),
            _ => panic!("an address space placed at a placed one's start was not refused as taken"),
        }
        for at in [start - length + 1, start + long - 1] {
            let refused = capability_of::<M, Table>(&memory, &mut new_space, length);
            let kept = refused.clone();
            match table.create(at, refused) {
                Err((CreateError::Failed(PlacementError::Overlap), returned)) => {
                    assert!(returned == kept)
                }
                _ => panic!(
                    "an address space over a placed one at {at:#x} was not refused as an overlap"
                ),
            }
        }
    }
    finds_nothing(&table, start - 1);
    finds_nothing(&table, start + long);
    for at in [start - short, start + long] {
        let beside = capability_of::<M, Table>(&memory, &mut new_space, short);
        match table.create(at, beside) {
            Ok(()) => {
                let Some(held) = table.get(&at) else {
                    panic!("a placed address space is not held under its start");
                };
                finds(&table, at + short - 1, at, held);
            }
            Err((CreateError::Failed(PlacementError::OutOfMemory), _)) => finds_nothing(&table, at),
            Err(_) => panic!(
                "an address space right beside a placed one was refused as taken or overlapping"
            ),
        }
    }
    let Some(placed) = table.get(&start) else {
        panic!("the placed address space is not held under its start");
    };
    finds(&table, start + long - 1, start, placed);
}

/// Checks that a dropped address space is no longer found and the others stay.
pub fn drops_an_address_space<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let mut table: Table = new_table(&memory);
    let [long, short] = space_lengths();
    let placed = [(long, long), (long * 3, short), (long * 5, long)];
    for (start, length) in placed {
        let capability = capability_of::<M, Table>(&memory, &mut new_space, length);
        assert!(table.create(start, capability).is_ok());
    }
    let [(first, _), (second, second_length), (third, third_length)] = placed;
    assert!(
        table
            .lookup(second)
            .is_some_and(|(_, found)| Some(found) == table.get(&second)),
        "the lookup gives another capability than the one placed at its start"
    );
    table.drop(&first);
    finds_nothing(&table, first);
    assert!(table.get(&first).is_none());
    assert_eq!(table.lookup(second).map(|(found, _)| found), Some(second));
    table.drop(&(second + 1));
    assert_eq!(
        table
            .lookup(second + second_length - 1)
            .map(|(found, _)| found),
        Some(second)
    );
    table.drop(&second);
    finds_nothing(&table, second);
    assert_eq!(
        table
            .lookup(third + third_length - 1)
            .map(|(found, _)| found),
        Some(third)
    );
}

/// Checks that address spaces of two lengths placed at a second start are found at both, and refused over others.
pub fn places_one_address_space_at_two_starts<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let mut table: Table = new_table(&memory);
    let [long, short] = space_lengths();
    for (first, length, second) in [(long, long, long * 3), (long * 5, short, long * 7)] {
        let capability = capability_of::<M, Table>(&memory, &mut new_space, length);
        assert!(table.create(first, capability).is_ok());
        assert!(matches!(
            table.duplicate_within(&(first + 1), second),
            Err(DuplicateWithinError::NothingHeld)
        ));
        assert!(matches!(
            table.duplicate_within(&first, first + 1),
            Err(DuplicateWithinError::Failed(PlacementError::Overlap))
        ));
        assert!(matches!(
            table.duplicate_within(&first, first),
            Err(DuplicateWithinError::IdentifierTaken)
        ));
        finds_nothing(&table, first + length);
        match table.duplicate_within(&first, second) {
            Ok(()) => {
                let (Some((_, at_first)), Some((at, at_second))) =
                    (table.lookup(first), table.lookup(second + length - 1))
                else {
                    panic!("the address space is not found at both starts");
                };
                assert!(at_first == at_second);
                assert_eq!(at, second);
                finds_nothing(&table, second + length);
            }
            Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory)) => {
                finds_nothing(&table, second)
            }
            Err(_) => {
                panic!("a duplicate to a free start was refused as taken, empty or overlapping")
            }
        }
    }
}

/// Checks that an address space of another table of the machine is placed here only where it fits, and the other table keeps
/// it.
pub fn places_an_address_space_of_another_table<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let (mut table, mut other): (Table, Table) = (new_table(&memory), new_table(&memory));
    let [long, short] = space_lengths();
    let (held, from_long, from_short) = (long, long * 3, long * 5);
    let capability = capability_of::<M, Table>(&memory, &mut new_space, long);
    assert!(table.create(held, capability).is_ok());
    for (start, length) in [(from_long, long), (from_short, short)] {
        let capability = capability_of::<M, Table>(&memory, &mut new_space, length);
        assert!(other.create(start, capability).is_ok());
    }
    assert!(matches!(
        table.duplicate_from(&mut other, &(from_long + 1), long * 7),
        Err(DuplicateFromError::NothingHeld)
    ));
    assert!(matches!(
        table.duplicate_from(&mut other, &from_short, held),
        Err(DuplicateFromError::IdentifierTaken)
    ));
    assert!(matches!(
        table.duplicate_from(&mut other, &from_short, held + long - 1),
        Err(DuplicateFromError::Failed(PlacementError::Overlap))
    ));
    for (from, length, new_start) in [(from_long, long, long * 7), (from_short, short, long * 9)] {
        match table.duplicate_from(&mut other, &from, new_start) {
            Ok(()) => {
                let (Some(placed), Some(original)) = (table.get(&new_start), other.get(&from))
                else {
                    panic!("the address space is not held at both starts");
                };
                assert!(placed == original);
                finds(&table, new_start + length - 1, new_start, placed);
            }
            Err(DuplicateFromError::Failed(PlacementError::OutOfMemory)) => {
                finds_nothing(&table, new_start)
            }
            Err(_) => panic!(
                "a placement of a held address space at a free start was refused as taken, empty or overlapping"
            ),
        }
        assert_eq!(
            other.lookup(from + length - 1).map(|(found, _)| found),
            Some(from)
        );
    }
}

/// Checks that the table keeps naming an address space by the same capability after a shard is placed in it.
pub fn keeps_the_capability_of_an_address_space_that_changes<
    M: Memory,
    Table: MemoryCapabilityTable<M>,
>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        mut core,
    } = makers;
    let mut table: Table = new_table(&memory);
    let [long, short] = space_lengths();
    let mut space = new_space(&memory, long);
    assert!(table.create(long, space.as_capability().clone()).is_ok());
    let Ok(backing) = core.allocate(short) else {
        panic!("the core could not allocate {short} bytes");
    };
    assert_eq!(backing.len(), short);
    let shard = MemoryShard {
        backing,
        permissions: MemoryPermissions {
            data: DataPermission::ReadWrite,
            execute: false,
        },
    };
    assert!(
        short * 2 <= space.as_capability().len(),
        "the suite places a shard only where it lies within the address space"
    );
    assert!(space.create(short, shard).is_ok());
    let Some((start, held)) = table.lookup(long + short) else {
        panic!("the address space is not found after a shard was placed in it");
    };
    assert_eq!(start, long);
    assert!(held == space.as_capability());
}

/// Runs each suite function above as its own test, with makers made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($table:ty, $value:expr) => {
        #[test]
        fn holds_nothing_when_new() {
            $crate::holds_nothing_when_new::<_, $table>($value);
        }

        #[test]
        fn finds_a_placed_address_space_at_each_of_its_addresses() {
            $crate::finds_a_placed_address_space_at_each_of_its_addresses::<_, $table>($value);
        }

        #[test]
        fn refuses_an_address_space_over_a_placed_one() {
            $crate::refuses_an_address_space_over_a_placed_one::<_, $table>($value);
        }

        #[test]
        fn drops_an_address_space() {
            $crate::drops_an_address_space::<_, $table>($value);
        }

        #[test]
        fn places_one_address_space_at_two_starts() {
            $crate::places_one_address_space_at_two_starts::<_, $table>($value);
        }

        #[test]
        fn places_an_address_space_of_another_table() {
            $crate::places_an_address_space_of_another_table::<_, $table>($value);
        }

        #[test]
        fn keeps_the_capability_of_an_address_space_that_changes() {
            $crate::keeps_the_capability_of_an_address_space_that_changes::<_, $table>($value);
        }
    };
}
