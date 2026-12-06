//! The tests every implementation of wcontainers-memory-capability-table runs, written against its traits alone.

use wcontainers_address_space::AddressSpace;
use wcontainers_capability_table::{CapabilityTable, CreateError, DuplicateWithinError};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_volatile_bytes::VolatileBytes;

/// The capability of an address space of the table's kind.
type Capability<MemoryView, Table> =
    <<Table as MemoryCapabilityTable<MemoryView>>::AddressSpace as AddressSpace<MemoryView>>::AddressSpaceCapability;

/// An empty table, with the capability and length of a new address space to place in it.
fn empty_table<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>()
-> (Table, Capability<MemoryView, Table>, u64) {
    let Ok(table) = Table::new() else {
        panic!("an empty table could not be made");
    };
    let Ok(space) = Table::AddressSpace::new() else {
        panic!("an address space could not be made");
    };
    let length = space.len();
    assert!(
        length > u64::MIN,
        "the suite needs address spaces that cover at least one address"
    );
    (table, space.make_capability(), length)
}

/// Checks that the lookup of an address finds the address space placed at `start`.
fn finds<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>(
    table: &Table,
    address: u64,
    start: u64,
    capability: &Capability<MemoryView, Table>,
) {
    let Some((found_start, found)) = table.lookup(address) else {
        panic!("no address space was found at {address:#x}, inside the one at {start:#x}");
    };
    assert_eq!(found_start, start);
    assert!(found == capability);
}

/// Checks that the lookup of an address finds no address space.
fn finds_nothing<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>(
    table: &Table,
    address: u64,
) {
    assert!(
        table.lookup(address).is_none(),
        "an address space was found at {address:#x}, where none is placed"
    );
}

/// Checks that a new table places no address space anywhere.
pub fn holds_nothing_when_new<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>() {
    let (table, _, length) = empty_table::<MemoryView, Table>();
    finds_nothing(&table, u64::MIN);
    finds_nothing(&table, length);
    finds_nothing(&table, u64::MAX);
    assert!(table.get(&u64::MIN).is_none());
}

/// Checks that a placed address space is found from its start to its last address and nowhere outside them.
pub fn finds_a_placed_address_space_at_each_of_its_addresses<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>() {
    let (mut table, capability, length) = empty_table::<MemoryView, Table>();
    let start = length;
    let Ok(()) = table.create(start, capability) else {
        panic!("an address space could not be placed in an empty table");
    };
    let Some(placed) = table.get(&start) else {
        panic!("the placed address space is not held under its start");
    };
    finds(&table, start, start, placed);
    finds(&table, start + length - 1, start, placed);
    assert!(
        table.get(&(start + 1)).is_none(),
        "a capability is held under an address inside one, not under its start"
    );
    finds_nothing(&table, start - 1);
    finds_nothing(&table, start + length);
}

/// Checks that an address space is refused where it would overlap one placed, and where one starts.
pub fn refuses_an_address_space_over_a_placed_one<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>() {
    let (mut table, capability, length) = empty_table::<MemoryView, Table>();
    let start = length * 2;
    assert!(table.create(start, capability).is_ok());
    let (_, again, _) = empty_table::<MemoryView, Table>();
    assert!(matches!(
        table.create(start, again),
        Err(CreateError::IdentifierTaken)
    ));
    let (_, below, _) = empty_table::<MemoryView, Table>();
    assert!(matches!(
        table.create(start - length + 1, below),
        Err(CreateError::Failed(_))
    ));
    let (_, inside, _) = empty_table::<MemoryView, Table>();
    assert!(matches!(
        table.create(start + length - 1, inside),
        Err(CreateError::Failed(_))
    ));
    finds_nothing(&table, start - 1);
    finds_nothing(&table, start + length);
    let (_, beside, _) = empty_table::<MemoryView, Table>();
    if table.create(start + length, beside).is_ok() {
        assert_eq!(
            table.lookup(start + length).map(|(found, _)| found),
            Some(start + length)
        );
        assert_eq!(
            table.lookup(start + length - 1).map(|(found, _)| found),
            Some(start)
        );
    }
}

/// Checks that a dropped address space is no longer found and the others stay.
pub fn drops_an_address_space<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>() {
    let (mut table, capability, length) = empty_table::<MemoryView, Table>();
    let (_, other, _) = empty_table::<MemoryView, Table>();
    let (first, second) = (length, length * 3);
    assert!(table.create(first, capability).is_ok());
    assert!(table.create(second, other).is_ok());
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
        table.lookup(second + length - 1).map(|(found, _)| found),
        Some(second)
    );
}

/// Checks that one address space placed at a second start is found at both, and refused where it would overlap.
pub fn places_one_address_space_at_two_starts<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>() {
    let (mut table, capability, length) = empty_table::<MemoryView, Table>();
    let (first, second) = (length, length * 3);
    assert!(table.create(first, capability).is_ok());
    assert!(matches!(
        table.duplicate_within(&(first + 1), second),
        Err(DuplicateWithinError::NothingHeld)
    ));
    assert!(matches!(
        table.duplicate_within(&first, first + 1),
        Err(DuplicateWithinError::Failed(_))
    ));
    assert!(matches!(
        table.duplicate_within(&first, first),
        Err(DuplicateWithinError::IdentifierTaken)
    ));
    finds_nothing(&table, first + length);
    if table.duplicate_within(&first, second).is_ok() {
        let (Some((_, at_first)), Some((_, at_second))) =
            (table.lookup(first), table.lookup(second + length - 1))
        else {
            panic!("the address space is not found at both starts");
        };
        assert!(at_first == at_second);
        assert_eq!(table.lookup(second).map(|(found, _)| found), Some(second));
    }
}

/// Runs each suite function above as its own test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($view:ty, $table:ty) => {
        #[test]
        fn holds_nothing_when_new() {
            $crate::holds_nothing_when_new::<$view, $table>();
        }

        #[test]
        fn finds_a_placed_address_space_at_each_of_its_addresses() {
            $crate::finds_a_placed_address_space_at_each_of_its_addresses::<$view, $table>();
        }

        #[test]
        fn refuses_an_address_space_over_a_placed_one() {
            $crate::refuses_an_address_space_over_a_placed_one::<$view, $table>();
        }

        #[test]
        fn drops_an_address_space() {
            $crate::drops_an_address_space::<$view, $table>();
        }

        #[test]
        fn places_one_address_space_at_two_starts() {
            $crate::places_one_address_space_at_two_starts::<$view, $table>();
        }
    };
}
