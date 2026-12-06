//! The tests every implementation of wcontainers-memory-capability-table runs, written against its traits alone.
//!
//! Each suite function takes makers of empty tables, of empty address spaces of a given length, and of views.

use wcontainers_address_space::AddressSpace;
use wcontainers_capability_table::{
    CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// Makers of empty tables, of empty address spaces of a given length, and of views.
pub struct TableMakers<NewTable, NewSpace, MakeView> {
    pub new_table: NewTable,
    /// Makes an empty address space that covers the given number of addresses.
    pub new_space: NewSpace,
    /// Makes a view of a given length.
    pub make_view: MakeView,
}

/// The capability of an address space of the table's kind.
type Capability<MemoryView, Table> =
    <<Table as MemoryCapabilityTable<MemoryView>>::AddressSpace as AddressSpace<MemoryView>>::AddressSpaceCapability;

/// Returns the lengths of the address spaces the tests place: a long one and a short one.
fn space_lengths() -> [u64; 2] {
    [u64::from(u16::MAX) + 1, u64::from(u8::MAX) + 1]
}

/// Makes an address space of `length` addresses and returns its capability.
fn capability_of<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>(
    new_space: &mut impl FnMut(u64) -> Table::AddressSpace,
    length: u64,
) -> Capability<MemoryView, Table> {
    let space = new_space(length);
    assert_eq!(
        space.len(),
        length,
        "the maker gives address spaces of the asked length"
    );
    space.make_capability()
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
fn finds_nothing<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>(
    table: &Table,
    address: u64,
) {
    assert!(
        table.lookup(address).is_none(),
        "an address space was found at {address:#x}, where none is placed"
    );
}

/// Checks that a table made by `new`, and one from the maker, place no address space anywhere.
pub fn holds_nothing_when_new<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let Ok(made) = Table::new() else {
        panic!("an empty table could not be made");
    };
    for table in [made, (makers.new_table)()] {
        for address in [u64::MIN, space_lengths()[0], u64::MAX] {
            finds_nothing(&table, address);
        }
        assert!(table.get(&u64::MIN).is_none());
    }
}

/// Checks that placed address spaces of two lengths are found from their start to their last address and nowhere else.
pub fn finds_a_placed_address_space_at_each_of_its_addresses<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let TableMakers {
        new_table,
        mut new_space,
        ..
    } = makers;
    let mut table = new_table();
    let [long, short] = space_lengths();
    let placed = [(long, long), (long * 3, short)];
    for (start, length) in placed {
        let capability = capability_of::<MemoryView, Table>(&mut new_space, length);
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

/// Checks that an address space is refused over a placed one or its start, and placed right beside it.
pub fn refuses_an_address_space_over_a_placed_one<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let TableMakers {
        new_table,
        mut new_space,
        ..
    } = makers;
    let mut table = new_table();
    let [long, short] = space_lengths();
    let start = long * 2;
    let placed = capability_of::<MemoryView, Table>(&mut new_space, long);
    assert!(table.create(start, placed).is_ok());
    for length in space_lengths() {
        assert!(matches!(
            table.create(
                start,
                capability_of::<MemoryView, Table>(&mut new_space, length)
            ),
            Err(CreateError::IdentifierTaken)
        ));
        assert!(matches!(
            table.create(
                start - length + 1,
                capability_of::<MemoryView, Table>(&mut new_space, length)
            ),
            Err(CreateError::Failed(_))
        ));
        assert!(matches!(
            table.create(
                start + long - 1,
                capability_of::<MemoryView, Table>(&mut new_space, length)
            ),
            Err(CreateError::Failed(_))
        ));
    }
    finds_nothing(&table, start - 1);
    finds_nothing(&table, start + long);
    let below = capability_of::<MemoryView, Table>(&mut new_space, short);
    assert!(
        table.create(start - short, below).is_ok(),
        "an address space right below a placed one was refused"
    );
    let after = capability_of::<MemoryView, Table>(&mut new_space, short);
    assert!(
        table.create(start + long, after).is_ok(),
        "an address space right after a placed one was refused"
    );
    let (Some(below), Some(after), Some(placed)) = (
        table.get(&(start - short)),
        table.get(&(start + long)),
        table.get(&start),
    ) else {
        panic!("a placed address space is not held under its start");
    };
    finds(&table, start - 1, start - short, below);
    finds(&table, start + long, start + long, after);
    finds(&table, start + long - 1, start, placed);
}

/// Checks that a dropped address space is no longer found and the others stay.
pub fn drops_an_address_space<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let TableMakers {
        new_table,
        mut new_space,
        ..
    } = makers;
    let mut table = new_table();
    let [long, short] = space_lengths();
    let placed = [(long, long), (long * 3, short), (long * 5, long)];
    for (start, length) in placed {
        assert!(
            table
                .create(
                    start,
                    capability_of::<MemoryView, Table>(&mut new_space, length)
                )
                .is_ok()
        );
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
pub fn places_one_address_space_at_two_starts<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let TableMakers {
        new_table,
        mut new_space,
        ..
    } = makers;
    let mut table = new_table();
    let [long, short] = space_lengths();
    for (first, length, second) in [(long, long, long * 3), (long * 5, short, long * 7)] {
        assert!(
            table
                .create(
                    first,
                    capability_of::<MemoryView, Table>(&mut new_space, length)
                )
                .is_ok()
        );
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
            Err(DuplicateWithinError::Failed(_)) => finds_nothing(&table, second),
            Err(_) => panic!("a duplicate to a free start was refused as taken or empty"),
        }
    }
}

/// Checks that an address space of another table is placed here only where it fits, and the other table keeps it.
pub fn places_an_address_space_of_another_table<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let TableMakers {
        new_table,
        mut new_space,
        ..
    } = makers;
    let (mut table, mut other) = (new_table(), new_table());
    let [long, short] = space_lengths();
    let (held, from_long, from_short) = (long, long * 3, long * 5);
    assert!(
        table
            .create(
                held,
                capability_of::<MemoryView, Table>(&mut new_space, long)
            )
            .is_ok()
    );
    for (start, length) in [(from_long, long), (from_short, short)] {
        assert!(
            other
                .create(
                    start,
                    capability_of::<MemoryView, Table>(&mut new_space, length)
                )
                .is_ok()
        );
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
        Err(DuplicateFromError::Failed(_))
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
            Err(DuplicateFromError::Failed(_)) => finds_nothing(&table, new_start),
            Err(_) => panic!(
                "a placement of a held address space at a free start was refused as taken or empty"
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
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
>(
    makers: TableMakers<
        impl Fn() -> Table,
        impl FnMut(u64) -> Table::AddressSpace,
        impl Fn(u64) -> MemoryView,
    >,
) {
    let TableMakers {
        new_table,
        mut new_space,
        make_view,
    } = makers;
    let mut table = new_table();
    let [long, short] = space_lengths();
    let mut space = new_space(long);
    assert!(table.create(long, space.make_capability()).is_ok());
    let shard = MemoryShard {
        backing: make_view(short),
        permissions: MemoryPermissions {
            data: DataPermission::ReadWrite,
            execute: false,
        },
    };
    assert!(space.create(short, shard).is_ok());
    let Some((start, held)) = table.lookup(long + short) else {
        panic!("the address space is not found after a shard was placed in it");
    };
    assert_eq!(start, long);
    assert!(*held == space.make_capability());
}

/// Runs each suite function above as its own test, with makers made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn holds_nothing_when_new() {
            $crate::holds_nothing_when_new($value);
        }

        #[test]
        fn finds_a_placed_address_space_at_each_of_its_addresses() {
            $crate::finds_a_placed_address_space_at_each_of_its_addresses($value);
        }

        #[test]
        fn refuses_an_address_space_over_a_placed_one() {
            $crate::refuses_an_address_space_over_a_placed_one($value);
        }

        #[test]
        fn drops_an_address_space() {
            $crate::drops_an_address_space($value);
        }

        #[test]
        fn places_one_address_space_at_two_starts() {
            $crate::places_one_address_space_at_two_starts($value);
        }

        #[test]
        fn places_an_address_space_of_another_table() {
            $crate::places_an_address_space_of_another_table($value);
        }

        #[test]
        fn keeps_the_capability_of_an_address_space_that_changes() {
            $crate::keeps_the_capability_of_an_address_space_that_changes($value);
        }
    };
}
