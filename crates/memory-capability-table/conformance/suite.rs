//! The tests every implementation of wcontainers-memory-capability-table runs, written against its traits alone.
//!
//! Each suite function takes a machine's memory, which it makes its tables from, a maker of address spaces of that memory and a
//! core of that machine, which allocates the memory of the shards it places.
//!
//! No start is a free choice: address spaces are placed end to end and each one is checked from the one before it and the one
//! after it, and each refused start reaches one byte into a placed address space with room beside it, so a start one byte off is
//! seen.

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

/// How many addresses a long address space covers: no multiple of a word, so a table that rounds an end is seen.
const LONG_SPACE: u64 = u16::MAX as u64;

/// How many addresses a short address space covers.
const SHORT_SPACE: u64 = u8::MAX as u64;

/// Where the tests place their first address space: one long address space in, so that one fits before it.
const FIRST_START: u64 = LONG_SPACE;

/// A start far after the first address spaces, with room for long ones and more between them.
const FAR_START: u64 = u32::MAX as u64;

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

/// Places new address spaces of the lengths end to end from `first`, checks each from its neighbours, and returns their starts.
fn place_end_to_end<M: Memory, Table: MemoryCapabilityTable<M>>(
    table: &mut Table,
    memory: &M,
    new_space: &mut impl FnMut(&M, u64) -> Table::AddressSpace,
    first: u64,
    lengths: &[u64],
) -> Vec<u64> {
    let mut next = first;
    let starts: Vec<u64> = lengths
        .iter()
        .map(|length| {
            let start = next;
            next += length;
            start
        })
        .collect();
    for (&start, &length) in starts.iter().zip(lengths) {
        let capability = capability_of::<M, Table>(memory, new_space, length);
        let Ok(()) = table.create(start, capability) else {
            panic!("an address space could not be placed in an empty part of the table");
        };
    }
    finds_end_to_end(table, &starts, lengths);
    starts
}

/// Checks that address spaces of the lengths are found end to end from their starts: each at its first and last address, the
/// address after it starting the next, nothing just before the first or just after the last, and none held under an inside
/// address.
fn finds_end_to_end<M: Memory, Table: MemoryCapabilityTable<M>>(
    table: &Table,
    starts: &[u64],
    lengths: &[u64],
) {
    if let Some(&first) = starts.first() {
        finds_nothing(table, first - 1);
    }
    for (index, (&start, &length)) in starts.iter().zip(lengths).enumerate() {
        finds(table, start, start, length);
        finds(table, start + length - 1, start, length);
        assert!(
            table.get(&(start + 1)).is_none(),
            "a capability is held under an address inside one, not under its start"
        );
        match (starts.get(index + 1), lengths.get(index + 1)) {
            (Some(&next), Some(&next_length)) => finds(table, start + length, next, next_length),
            _ => finds_nothing(table, start + length),
        }
    }
}

/// Checks that the lookup of an address finds the address space of `length` addresses placed at `start`, held under its start.
fn finds<M: Memory, Table: MemoryCapabilityTable<M>>(
    table: &Table,
    address: u64,
    start: u64,
    length: u64,
) {
    let Some((found_start, found)) = table.lookup(address) else {
        panic!("no address space was found at {address:#x}, inside the one at {start:#x}");
    };
    assert_eq!(
        found_start, start,
        "the address space found at {address:#x}"
    );
    assert_eq!(
        found.len(),
        length,
        "the address space found at {address:#x}"
    );
    assert!(
        table.get(&start) == Some(found),
        "the address space found at {address:#x} is not the one held under its start {start:#x}"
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
    for address in [u64::MIN, FIRST_START, u64::MAX] {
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
    let lengths = [LONG_SPACE, SHORT_SPACE];
    let starts = place_end_to_end(&mut table, &memory, &mut new_space, FIRST_START, &lengths);
    finds_end_to_end(&table, &starts, &lengths);
}

/// Checks that an address space is refused as taken at a placed one's start, as an overlap that reaches one byte into it from
/// either side, and placed right beside it; each refused capability comes back.
pub fn refuses_an_address_space_over_a_placed_one<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let mut table: Table = new_table(&memory);
    let start = FAR_START;
    let placed = capability_of::<M, Table>(&memory, &mut new_space, LONG_SPACE);
    assert!(table.create(start, placed).is_ok());
    for length in [LONG_SPACE, SHORT_SPACE] {
        let refused = capability_of::<M, Table>(&memory, &mut new_space, length);
        let kept = refused.clone();
        match table.create(start, refused) {
            Err((CreateError::IdentifierTaken, returned)) => assert!(returned == kept),
            _ => panic!("an address space placed at a placed one's start was not refused as taken"),
        }
        for at in [start - length + 1, start + LONG_SPACE - 1] {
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
    finds_end_to_end(&table, &[start], &[LONG_SPACE]);
    let (before, just_before) = (start - SHORT_SPACE, start - 1);
    let beside = capability_of::<M, Table>(&memory, &mut new_space, SHORT_SPACE);
    match table.create(before, beside) {
        Ok(()) => finds(&table, just_before, before, SHORT_SPACE),
        Err((CreateError::Failed(PlacementError::OutOfMemory), _)) => {
            finds_nothing(&table, just_before)
        }
        Err(_) => {
            panic!("an address space right before a placed one was refused as taken or overlapping")
        }
    }
    let (after, just_after) = (start + LONG_SPACE, start + LONG_SPACE);
    let beside = capability_of::<M, Table>(&memory, &mut new_space, SHORT_SPACE);
    match table.create(after, beside) {
        Ok(()) => finds(&table, just_after, after, SHORT_SPACE),
        Err((CreateError::Failed(PlacementError::OutOfMemory), _)) => {
            finds_nothing(&table, just_after)
        }
        Err(_) => {
            panic!("an address space right after a placed one was refused as taken or overlapping")
        }
    }
    finds(&table, start + LONG_SPACE - 1, start, LONG_SPACE);
}

/// Checks that a drop at an address inside an address space changes nothing, and a dropped one is no longer found while the
/// others stay.
pub fn drops_an_address_space<M: Memory, Table: MemoryCapabilityTable<M>>(
    makers: TableMakers<M, impl FnMut(&M, u64) -> Table::AddressSpace, impl LogicalCore<M, Table>>,
) {
    let TableMakers {
        memory,
        mut new_space,
        ..
    } = makers;
    let mut table: Table = new_table(&memory);
    let lengths = [LONG_SPACE, SHORT_SPACE, LONG_SPACE];
    let starts = place_end_to_end(&mut table, &memory, &mut new_space, FIRST_START, &lengths);
    let [first, second, third] = [starts[0], starts[1], starts[2]];
    for (&start, &length) in starts.iter().zip(&lengths) {
        for inside in start + 1..start + length {
            table.drop(&inside);
        }
    }
    finds_end_to_end(&table, &starts, &lengths);
    table.drop(&first);
    finds_nothing(&table, first);
    finds_nothing(&table, second - 1);
    assert!(table.get(&first).is_none());
    finds_end_to_end(&table, &starts[1..], &lengths[1..]);
    table.drop(&second);
    finds_nothing(&table, second);
    finds_nothing(&table, third - 1);
    finds_end_to_end(&table, &starts[2..], &lengths[2..]);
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
    for (first, length) in [(FIRST_START, LONG_SPACE), (FAR_START, SHORT_SPACE)] {
        let capability = capability_of::<M, Table>(&memory, &mut new_space, length);
        assert!(table.create(first, capability).is_ok());
        let second = first + length;
        assert!(matches!(
            table.duplicate_within(&(first + 1), second),
            Err(DuplicateWithinError::NothingHeld)
        ));
        assert!(matches!(
            table.duplicate_within(&first, first + length - 1),
            Err(DuplicateWithinError::Failed(PlacementError::Overlap))
        ));
        assert!(matches!(
            table.duplicate_within(&first, first),
            Err(DuplicateWithinError::IdentifierTaken)
        ));
        finds_end_to_end(&table, &[first], &[length]);
        match table.duplicate_within(&first, second) {
            Ok(()) => {
                finds_end_to_end(&table, &[first, second], &[length, length]);
                assert!(table.get(&first) == table.get(&second));
            }
            Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory)) => {
                finds_end_to_end(&table, &[first], &[length])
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
    let held = FIRST_START;
    let capability = capability_of::<M, Table>(&memory, &mut new_space, LONG_SPACE);
    assert!(table.create(held, capability).is_ok());
    let lengths = [LONG_SPACE, SHORT_SPACE];
    let from = place_end_to_end(&mut other, &memory, &mut new_space, FIRST_START, &lengths);
    let (from_long, from_short) = (from[0], from[1]);
    assert!(matches!(
        table.duplicate_from(&mut other, &(from_long + 1), held + LONG_SPACE),
        Err(DuplicateFromError::NothingHeld)
    ));
    assert!(matches!(
        table.duplicate_from(&mut other, &from_short, held),
        Err(DuplicateFromError::IdentifierTaken)
    ));
    assert!(matches!(
        table.duplicate_from(&mut other, &from_long, held + LONG_SPACE - 1),
        Err(DuplicateFromError::Failed(PlacementError::Overlap))
    ));
    for (from, length, new_start, before) in [
        (from_long, LONG_SPACE, held + LONG_SPACE, Some(held)),
        (from_short, SHORT_SPACE, FAR_START, None),
    ] {
        match table.duplicate_from(&mut other, &from, new_start) {
            Ok(()) => {
                let (Some(placed), Some(original)) = (table.get(&new_start), other.get(&from))
                else {
                    panic!("the address space is not held at both starts");
                };
                assert!(placed == original);
                match before {
                    Some(before) => finds(&table, new_start - 1, before, LONG_SPACE),
                    None => finds_nothing(&table, new_start - 1),
                }
                finds(&table, new_start, new_start, length);
                finds(&table, new_start + length - 1, new_start, length);
            }
            Err(DuplicateFromError::Failed(PlacementError::OutOfMemory)) => {
                finds_nothing(&table, new_start)
            }
            Err(_) => panic!(
                "a placement of a held address space at a free start was refused as taken, empty or overlapping"
            ),
        }
    }
    finds(&table, held + LONG_SPACE - 1, held, LONG_SPACE);
    finds_end_to_end(&other, &[from_long, from_short], &lengths);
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
    let mut space = new_space(&memory, LONG_SPACE);
    assert!(
        table
            .create(FIRST_START, space.as_capability().clone())
            .is_ok()
    );
    let Ok(backing) = core.allocate(SHORT_SPACE) else {
        panic!("the core could not allocate {SHORT_SPACE} bytes");
    };
    assert_eq!(backing.len(), SHORT_SPACE);
    let shard = MemoryShard {
        backing,
        permissions: MemoryPermissions {
            data: DataPermission::ReadWrite,
            execute: false,
        },
    };
    assert!(
        SHORT_SPACE
            .checked_add(SHORT_SPACE)
            .is_some_and(|end| end <= space.as_capability().len()),
        "the suite places a shard only where it lies within the address space"
    );
    assert!(space.create(SHORT_SPACE, shard).is_ok());
    let Some((start, held)) = table.lookup(FIRST_START + SHORT_SPACE) else {
        panic!("the address space is not found after a shard was placed in it");
    };
    assert_eq!(start, FIRST_START);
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
