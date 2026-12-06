//! The tests every implementation of wcontainers-address-space runs, written against its traits alone.

use wcontainers_address_space::{AddressSpace, SetPermissionsError, SplitError};
use wcontainers_capability_table::{CreateError, DuplicateWithinError};
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// How many shards of one length the tests fit side by side in the address space.
const SHARDS_IN_SPACE: u64 = u8::BITS as u64;

/// What the tests' shards allow: reading and writing data, running nothing.
const READ_WRITE: MemoryPermissions = MemoryPermissions {
    data: DataPermission::ReadWrite,
    execute: false,
};

/// What `set_permissions` changes a shard to: running only.
const EXECUTE_ONLY: MemoryPermissions = MemoryPermissions {
    data: DataPermission::None,
    execute: true,
};

/// The address space the tests start from, with the length of the shards they place in it.
fn empty_space<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>() -> (Space, u64) {
    let Ok(space) = Space::new() else {
        panic!("an empty address space could not be made");
    };
    let shard_length = space.len() / SHARDS_IN_SPACE;
    assert!(
        shard_length > u64::MIN,
        "the suite needs an address space of at least {SHARDS_IN_SPACE} addresses"
    );
    (space, shard_length)
}

/// A shard of `length` bytes that may be read and written.
fn shard<MemoryView: VolatileBytes>(
    make_view: &impl Fn(u64) -> MemoryView,
    length: u64,
) -> MemoryShard<MemoryView> {
    let backing = make_view(length);
    assert_eq!(
        backing.len(),
        length,
        "the view maker gives views of the asked length"
    );
    MemoryShard {
        backing,
        permissions: READ_WRITE,
    }
}

/// Whether two permissions are the same.
fn same_permissions(first: MemoryPermissions, second: MemoryPermissions) -> bool {
    let same_data = matches!(
        (first.data, second.data),
        (DataPermission::None, DataPermission::None)
            | (DataPermission::Read, DataPermission::Read)
            | (DataPermission::ReadWrite, DataPermission::ReadWrite)
    );
    same_data && first.execute == second.execute
}

/// Checks that the lookup of an address finds the shard placed at `start` with `length` bytes and the permissions.
fn finds<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    space: &Space,
    address: u64,
    start: u64,
    length: u64,
    permissions: MemoryPermissions,
) {
    let Some((found_start, found)) = space.lookup(address) else {
        panic!("no shard was found at {address:#x}, inside the shard at {start:#x}");
    };
    assert_eq!(found_start, start);
    assert_eq!(found.backing.len(), length);
    assert!(same_permissions(found.permissions, permissions));
}

/// Checks that the lookup of an address finds no shard.
fn finds_nothing<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    space: &Space,
    address: u64,
) {
    assert!(
        space.lookup(address).is_none(),
        "a shard was found at {address:#x}, where none is held"
    );
}

/// Checks that a new address space holds no shard at its first and last address.
pub fn holds_nothing_when_new<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>() {
    let (space, _) = empty_space::<MemoryView, Space>();
    finds_nothing(&space, u64::MIN);
    finds_nothing(&space, space.len() - 1);
    assert!(space.get(&u64::MIN).is_none());
}

/// Checks that a placed shard is found from its first to its last address and nowhere outside them.
pub fn finds_a_placed_shard_at_each_of_its_addresses<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let start = length;
    assert!(space.create(start, shard(&make_view, length)).is_ok());
    finds(&space, start, start, length, READ_WRITE);
    finds(&space, start + length / 2, start, length, READ_WRITE);
    finds(&space, start + length - 1, start, length, READ_WRITE);
    finds_nothing(&space, start - 1);
    finds_nothing(&space, start + length);
    let Some(held) = space.get(&start) else {
        panic!("the placed shard is not held under its start");
    };
    assert_eq!(held.backing.len(), length);
    assert!(space.get(&(start + 1)).is_none());
}

/// Checks that a shard is refused where one is held, and over any address of a held shard, and placed right beside it.
pub fn refuses_a_shard_over_a_held_one<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let start = length * 2;
    assert!(space.create(start, shard(&make_view, length)).is_ok());
    assert!(matches!(
        space.create(start, shard(&make_view, length)),
        Err(CreateError::IdentifierTaken)
    ));
    assert!(matches!(
        space.create(start - length + 1, shard(&make_view, length)),
        Err(CreateError::Failed(_))
    ));
    assert!(matches!(
        space.create(start + length - 1, shard(&make_view, length)),
        Err(CreateError::Failed(_))
    ));
    finds_nothing(&space, start - 1);
    finds_nothing(&space, start + length);
    finds(&space, start, start, length, READ_WRITE);
    if space
        .create(start + length, shard(&make_view, length))
        .is_ok()
    {
        finds(&space, start + length, start + length, length, READ_WRITE);
        finds(&space, start + length - 1, start, length, READ_WRITE);
    }
}

/// Checks that a shard that would end past the last address is refused.
pub fn refuses_a_shard_past_the_end<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let start = space.len() - length + 1;
    assert!(matches!(
        space.create(start, shard(&make_view, length)),
        Err(CreateError::Failed(_))
    ));
    finds_nothing(&space, start);
    let last = space.len() - length;
    if space.create(last, shard(&make_view, length)).is_ok() {
        finds(&space, space.len() - 1, last, length, READ_WRITE);
    }
}

/// Checks that a dropped shard is no longer found, that the others stay, and that dropping where nothing is held changes nothing.
pub fn drops_a_shard<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let (first, second) = (length, length * 3);
    assert!(space.create(first, shard(&make_view, length)).is_ok());
    assert!(space.create(second, shard(&make_view, length)).is_ok());
    space.drop(&first);
    finds_nothing(&space, first);
    assert!(space.get(&first).is_none());
    finds(&space, second, second, length, READ_WRITE);
    space.drop(&(second + 1));
    finds(&space, second, second, length, READ_WRITE);
    assert!(space.create(first, shard(&make_view, length)).is_ok());
    finds(&space, first, first, length, READ_WRITE);
}

/// Checks that permissions are set on the shard held at an address only, and refused where no shard starts.
pub fn sets_the_permissions_of_one_shard<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let (first, second) = (length, length * 2);
    assert!(space.create(first, shard(&make_view, length)).is_ok());
    assert!(space.create(second, shard(&make_view, length)).is_ok());
    assert!(matches!(
        space.set_permissions(&(first + 1), EXECUTE_ONLY),
        Err(SetPermissionsError::NothingHeld)
    ));
    assert!(matches!(
        space.set_permissions(&(length * 4), EXECUTE_ONLY),
        Err(SetPermissionsError::NothingHeld)
    ));
    finds(&space, first, first, length, READ_WRITE);
    match space.set_permissions(&first, EXECUTE_ONLY) {
        Ok(()) => finds(&space, first + 1, first, length, EXECUTE_ONLY),
        Err(SetPermissionsError::Failed(_)) => finds(&space, first + 1, first, length, READ_WRITE),
        Err(SetPermissionsError::NothingHeld) => panic!("a shard is held at {first:#x}"),
    }
    finds(&space, second, second, length, READ_WRITE);
}

/// Checks that a split leaves two shards that meet at the offset with the shard's permissions, and that a split at no
/// offset inside the shard, or where no shard starts, is refused.
pub fn splits_a_shard_in_two<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let start = length;
    assert!(space.create(start, shard(&make_view, length)).is_ok());
    assert!(matches!(
        space.split(&start, u64::MIN),
        Err(SplitError::OutsideShard | SplitError::Failed(_))
    ));
    assert!(matches!(
        space.split(&start, length),
        Err(SplitError::OutsideShard | SplitError::Failed(_))
    ));
    assert!(matches!(
        space.split(&(start + 1), 1),
        Err(SplitError::NothingHeld)
    ));
    finds(&space, start + length - 1, start, length, READ_WRITE);
    let offset = length / 2 + 1;
    match space.split(&start, offset) {
        Ok(()) => {
            finds(&space, start, start, offset, READ_WRITE);
            finds(&space, start + offset - 1, start, offset, READ_WRITE);
            finds(
                &space,
                start + offset,
                start + offset,
                length - offset,
                READ_WRITE,
            );
            finds(
                &space,
                start + length - 1,
                start + offset,
                length - offset,
                READ_WRITE,
            );
            finds_nothing(&space, start + length);
        }
        Err(SplitError::Failed(_)) => finds(&space, start + offset, start, length, READ_WRITE),
        Err(other) => panic!("a split inside a held shard was refused as {other:?}"),
    }
}

/// Checks that a shard is copied under a new start only where it overlaps no held shard, and refused for a start that
/// holds nothing or a new start that is taken.
pub fn duplicates_a_shard_only_where_it_fits<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let (start, other) = (length, length * 3);
    assert!(space.create(start, shard(&make_view, length)).is_ok());
    assert!(space.create(other, shard(&make_view, length)).is_ok());
    assert!(matches!(
        space.duplicate_within(&(start + 1), length * 5),
        Err(DuplicateWithinError::NothingHeld)
    ));
    assert!(matches!(
        space.duplicate_within(&start, other),
        Err(DuplicateWithinError::IdentifierTaken)
    ));
    assert!(matches!(
        space.duplicate_within(&start, start + 1),
        Err(DuplicateWithinError::Failed(_))
    ));
    assert!(matches!(
        space.duplicate_within(&start, other - length + 1),
        Err(DuplicateWithinError::Failed(_))
    ));
    finds_nothing(&space, start + length);
    let free = length * 5;
    if space.duplicate_within(&start, free).is_ok() {
        finds(&space, free, free, length, READ_WRITE);
    }
    finds(&space, start, start, length, READ_WRITE);
}

/// Checks that the length and the capability stay the same across changes.
pub fn keeps_its_length_and_capability<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    make_view: impl Fn(u64) -> MemoryView,
) {
    let (mut space, length) = empty_space::<MemoryView, Space>();
    let (covered, capability) = (space.len(), space.make_capability());
    assert!(capability == space.make_capability());
    assert!(space.create(length, shard(&make_view, length)).is_ok());
    let _ = space.split(&length, length / 2);
    let _ = space.set_permissions(&length, EXECUTE_ONLY);
    space.drop(&length);
    assert_eq!(space.len(), covered);
    assert!(capability == space.make_capability());
}

/// Runs each suite function above as its own test, with a function that makes a view of a given length.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($view:ty, $space:ty, $make_view:expr) => {
        #[test]
        fn holds_nothing_when_new() {
            $crate::holds_nothing_when_new::<$view, $space>();
        }

        #[test]
        fn finds_a_placed_shard_at_each_of_its_addresses() {
            $crate::finds_a_placed_shard_at_each_of_its_addresses::<$view, $space>($make_view);
        }

        #[test]
        fn refuses_a_shard_over_a_held_one() {
            $crate::refuses_a_shard_over_a_held_one::<$view, $space>($make_view);
        }

        #[test]
        fn refuses_a_shard_past_the_end() {
            $crate::refuses_a_shard_past_the_end::<$view, $space>($make_view);
        }

        #[test]
        fn drops_a_shard() {
            $crate::drops_a_shard::<$view, $space>($make_view);
        }

        #[test]
        fn sets_the_permissions_of_one_shard() {
            $crate::sets_the_permissions_of_one_shard::<$view, $space>($make_view);
        }

        #[test]
        fn splits_a_shard_in_two() {
            $crate::splits_a_shard_in_two::<$view, $space>($make_view);
        }

        #[test]
        fn duplicates_a_shard_only_where_it_fits() {
            $crate::duplicates_a_shard_only_where_it_fits::<$view, $space>($make_view);
        }

        #[test]
        fn keeps_its_length_and_capability() {
            $crate::keeps_its_length_and_capability::<$view, $space>($make_view);
        }
    };
}
