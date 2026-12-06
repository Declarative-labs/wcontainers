//! The tests every implementation of wcontainers-logical-core runs, written against its traits alone.
//!
//! Each suite function takes a core, a function that makes an address space of the core's machine, and a function that
//! makes a view of a given length.

use wcontainers_address_space::{AddressRange, AddressSpace};
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::{AddressSpaceRanges, LogicalCore};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// How many shards of one length the tests fit side by side in an address space.
const SHARDS_IN_SPACE: u64 = u8::BITS as u64;

/// The byte the tests write.
const WRITTEN: u8 = u8::MAX;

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
    /// The task's address of the byte `offset` bytes into the shard.
    fn address(&self, offset: u64) -> u64 {
        self.start_in_task + self.shard_start + offset
    }

    /// The range of the address space the shard covers.
    fn shard_range(&self) -> AddressRange {
        AddressRange {
            address: self.shard_start,
            length: self.shard_length,
        }
    }
}

/// Makes an address space with one shard of the permissions in it, and places it in the table at the `slot`-th place.
fn place<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>(
    table: &mut Table,
    new_space: &mut impl FnMut() -> Table::AddressSpace,
    make_view: &impl Fn(u64) -> MemoryView,
    slot: u64,
    permissions: MemoryPermissions,
) -> PlacedSpace<Table::AddressSpace> {
    let mut space = new_space();
    let length = space.len();
    let shard_length = length / SHARDS_IN_SPACE;
    assert!(
        shard_length > u64::MIN,
        "the suite needs address spaces of at least {SHARDS_IN_SPACE} addresses"
    );
    let shard_start = shard_length;
    let backing = make_view(shard_length);
    assert_eq!(
        backing.len(),
        shard_length,
        "the view maker gives views of the asked length"
    );
    let Ok(()) = space.create(
        shard_start,
        MemoryShard {
            backing,
            permissions,
        },
    ) else {
        panic!("a shard could not be placed in an empty address space");
    };
    let start_in_task = length * (slot + 1);
    let Ok(()) = table.create(start_in_task, space.make_capability()) else {
        panic!("an address space could not be placed in the task's table");
    };
    PlacedSpace {
        space,
        start_in_task,
        shard_start,
        shard_length,
    }
}

/// An empty task's table.
fn empty_table<MemoryView: VolatileBytes, Table: MemoryCapabilityTable<MemoryView>>() -> Table {
    let Ok(table) = Table::new() else {
        panic!("an empty table could not be made");
    };
    table
}

/// Reads one byte of the shard of a placed address space, through the address space itself.
fn byte_in_shard<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    placed: &PlacedSpace<Space>,
    offset: u64,
) -> u8 {
    let Some((_, shard)) = placed.space.lookup(placed.shard_start) else {
        panic!("the shard is no longer held");
    };
    let Some([byte]) = shard.backing.read_array_at::<1>(offset) else {
        panic!("the shard holds no byte at {offset}");
    };
    byte
}

/// Checks that setting a task's table names exactly the starts of the address spaces the core has not joined, and none
/// once they are handed to it.
pub fn asks_for_each_address_space_it_has_not_joined<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
    Core: LogicalCore<MemoryView, Table>,
>(
    mut core: Core,
    mut new_space: impl FnMut() -> Table::AddressSpace,
    make_view: impl Fn(u64) -> MemoryView,
) {
    let mut table = empty_table::<MemoryView, Table>();
    let mut first = place(&mut table, &mut new_space, &make_view, u64::MIN, READ_WRITE);
    let mut second = place(
        &mut table,
        &mut new_space,
        &make_view,
        SHARDS_IN_SPACE,
        READ_WRITE,
    );
    let mut missing = core.set_memory_capabilities(&table, &mut []);
    missing.sort_unstable();
    assert_eq!(missing, vec![first.start_in_task, second.start_in_task]);
    let missing = core.set_memory_capabilities(&table, &mut [&mut first.space, &mut second.space]);
    assert!(
        missing.is_empty(),
        "the core still lacks {missing:?} after both address spaces were handed to it"
    );
    let missing = core.set_memory_capabilities(&table, &mut []);
    assert!(missing.is_empty(), "the core lacks {missing:?} it joined");
}

/// Checks that a byte written through a borrow lands in the shard at its offset, and is read back through a borrow.
pub fn lends_the_bytes_of_the_shard_at_the_address<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
    Core: LogicalCore<MemoryView, Table>,
>(
    mut core: Core,
    mut new_space: impl FnMut() -> Table::AddressSpace,
    make_view: impl Fn(u64) -> MemoryView,
) {
    let mut table = empty_table::<MemoryView, Table>();
    let mut placed = place(&mut table, &mut new_space, &make_view, u64::MIN, READ_WRITE);
    let index = core.core_index();
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    let offset = SHARDS_IN_SPACE;
    let before = byte_in_shard(&placed, offset - 1);
    for written in [WRITTEN, u8::MIN] {
        let Ok(mut bytes) = core.borrow_for_write(placed.address(offset), 1) else {
            return;
        };
        assert_eq!(bytes.len(), 1);
        assert!(bytes.write_array_at(u64::MIN, [written]));
        drop(bytes);
        assert_eq!(byte_in_shard(&placed, offset), written);
        assert_eq!(
            byte_in_shard(&placed, offset - 1),
            before,
            "the write reached the byte before the address"
        );
        if let Ok(bytes) = core.borrow_for_read(placed.address(offset - 1), 2, Access::Read) {
            assert_eq!(bytes.read_array_at::<2>(u64::MIN), Some([before, written]));
        }
    }
    assert_eq!(core.core_index(), index);
}

/// Checks that nothing is lent where no shard allows the access: a write to a read-only shard, running data, bytes
/// past the shard, and addresses outside every address space of the task.
pub fn refuses_what_no_shard_allows<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
    Core: LogicalCore<MemoryView, Table>,
>(
    mut core: Core,
    mut new_space: impl FnMut() -> Table::AddressSpace,
    make_view: impl Fn(u64) -> MemoryView,
) {
    let mut table = empty_table::<MemoryView, Table>();
    let mut placed = place(&mut table, &mut new_space, &make_view, u64::MIN, READ_ONLY);
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    assert!(
        core.borrow_for_write(placed.address(u64::MIN), 1).is_err(),
        "a read-only shard was lent for writing"
    );
    assert!(
        core.borrow_for_read(placed.address(u64::MIN), 1, Access::Execute)
            .is_err(),
        "data was lent to run"
    );
    assert!(
        core.borrow_for_read(placed.address(u64::MIN), 1, Access::Write)
            .is_err(),
        "a read-only shard was lent to write"
    );
    let last = placed.shard_length - 1;
    assert!(
        core.borrow_for_read(placed.address(last), 2, Access::Read)
            .is_err(),
        "bytes past the shard were lent"
    );
    assert!(
        core.borrow_for_read(placed.address(placed.shard_length), 1, Access::Read)
            .is_err(),
        "no shard holds the byte"
    );
    assert!(
        core.borrow_for_read(placed.start_in_task - 1, 1, Access::Read)
            .is_err(),
        "no address space holds the byte"
    );
    assert!(
        core.borrow_for_read(placed.shard_start, 1, Access::Read)
            .is_err(),
        "the shard was found at its address in the address space, not in the task"
    );
}

/// Checks that once the task's table no longer holds an address space, nothing is lent at its addresses, whether the
/// core keeps its copies or leaves it.
pub fn lends_nothing_of_an_address_space_the_task_let_go<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
    Core: LogicalCore<MemoryView, Table>,
>(
    mut core: Core,
    mut new_space: impl FnMut() -> Table::AddressSpace,
    make_view: impl Fn(u64) -> MemoryView,
) {
    let mut table = empty_table::<MemoryView, Table>();
    let mut placed = place(&mut table, &mut new_space, &make_view, u64::MIN, READ_WRITE);
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    let _ = core.borrow_for_read(placed.address(u64::MIN), 1, Access::Read);
    let missing = core.set_memory_capabilities(&empty_table::<MemoryView, Table>(), &mut []);
    assert!(missing.is_empty());
    assert!(
        core.borrow_for_read(placed.address(u64::MIN), 1, Access::Read)
            .is_err(),
        "a let-go address space was read through a kept copy"
    );
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    let missing = core.set_memory_capabilities(
        &empty_table::<MemoryView, Table>(),
        &mut [&mut placed.space],
    );
    assert!(missing.is_empty());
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

/// Checks that after a shard is made read-only and the core invalidates its range, the core no longer lends it for writing.
pub fn refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated<
    MemoryView: VolatileBytes,
    Table: MemoryCapabilityTable<MemoryView>,
    Core: LogicalCore<MemoryView, Table>,
>(
    mut core: Core,
    mut new_space: impl FnMut() -> Table::AddressSpace,
    make_view: impl Fn(u64) -> MemoryView,
) {
    let mut table = empty_table::<MemoryView, Table>();
    let mut placed = place(&mut table, &mut new_space, &make_view, u64::MIN, READ_WRITE);
    core.set_memory_capabilities(&table, &mut [&mut placed.space]);
    let _ = core.borrow_for_write(placed.address(u64::MIN), 1);
    let Ok(()) = placed.space.set_permissions(&placed.shard_start, READ_ONLY) else {
        panic!("the shard's permissions could not be set");
    };
    let range = [placed.shard_range()];
    core.invalidate_translation_lookaside_buffer(&mut [AddressSpaceRanges {
        address_space: &mut placed.space,
        ranges: &range,
    }]);
    assert!(
        core.borrow_for_write(placed.address(u64::MIN), 1).is_err(),
        "an invalidated shard was lent for its old permissions"
    );
}

/// Runs each suite function above as its own test, on a core and address-space maker made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($view:ty, $table:ty, $machine:expr, $make_view:expr) => {
        #[test]
        fn asks_for_each_address_space_it_has_not_joined() {
            let (core, new_space) = $machine;
            $crate::asks_for_each_address_space_it_has_not_joined::<$view, $table, _>(
                core, new_space, $make_view,
            );
        }

        #[test]
        fn lends_the_bytes_of_the_shard_at_the_address() {
            let (core, new_space) = $machine;
            $crate::lends_the_bytes_of_the_shard_at_the_address::<$view, $table, _>(
                core, new_space, $make_view,
            );
        }

        #[test]
        fn refuses_what_no_shard_allows() {
            let (core, new_space) = $machine;
            $crate::refuses_what_no_shard_allows::<$view, $table, _>(core, new_space, $make_view);
        }

        #[test]
        fn lends_nothing_of_an_address_space_the_task_let_go() {
            let (core, new_space) = $machine;
            $crate::lends_nothing_of_an_address_space_the_task_let_go::<$view, $table, _>(
                core, new_space, $make_view,
            );
        }

        #[test]
        fn refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated() {
            let (core, new_space) = $machine;
            $crate::refuses_a_write_once_the_range_of_a_read_only_shard_is_invalidated::<
                $view,
                $table,
                _,
            >(core, new_space, $make_view);
        }
    };
}
