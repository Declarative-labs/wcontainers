//! The tests every implementation of wcontainers-address-space runs, written against its traits alone.
//!
//! Each suite function takes makers of empty address spaces and of views.

use wcontainers_address_space::{AddressSpace, SetPermissionsError, SplitError};
use wcontainers_capability_table::{CreateError, DuplicateFromError, DuplicateWithinError};
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// Makers of empty address spaces and of views.
pub struct SpaceMakers<NewSpace, MakeView> {
    /// Makes an empty address space, each of one length of more than `SHARDS_IN_SPACE` words.
    pub new_space: NewSpace,
    /// Makes a view of a given length.
    pub make_view: MakeView,
}

/// How many shards of one length the tests fit side by side in the address space.
const SHARDS_IN_SPACE: u64 = u8::BITS as u64;

/// What the tests' shards allow: reading and writing data, running nothing.
const READ_WRITE: MemoryPermissions = MemoryPermissions {
    data: DataPermission::ReadWrite,
    execute: false,
};

/// Each data permission a shard may have.
const DATA_PERMISSIONS: [DataPermission; 3] = [
    DataPermission::None,
    DataPermission::Read,
    DataPermission::ReadWrite,
];

/// Returns each permission a shard may have.
fn every_permission() -> impl Iterator<Item = MemoryPermissions> {
    DATA_PERMISSIONS.into_iter().flat_map(|data| {
        [false, true]
            .into_iter()
            .map(move |execute| MemoryPermissions { data, execute })
    })
}

/// Returns the lengths of the shards the tests place: one byte, a word, and an eighth of the address space.
fn shard_lengths(length: u64) -> [u64; 3] {
    [size_of::<u8>() as u64, size_of::<u32>() as u64, length]
}

/// Makes an empty address space, with the length of the longest shards the tests place in it.
fn empty_space<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    new_space: &mut impl FnMut() -> Space,
) -> (Space, u64) {
    let space = new_space();
    let shard_length = space.len() / SHARDS_IN_SPACE;
    assert!(
        shard_length > size_of::<u32>() as u64,
        "the suite needs an address space of more than {SHARDS_IN_SPACE} words"
    );
    (space, shard_length)
}

/// Makes a shard of `length` bytes with the permissions.
fn shard<MemoryView: VolatileBytes>(
    make_view: &impl Fn(u64) -> MemoryView,
    length: u64,
    permissions: MemoryPermissions,
) -> MemoryShard<MemoryView> {
    let backing = make_view(length);
    assert_eq!(
        backing.len(),
        length,
        "the view maker gives views of the asked length"
    );
    MemoryShard {
        backing,
        permissions,
    }
}

/// Says whether two permissions are the same.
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
    assert_eq!(found_start, start, "the shard found at {address:#x}");
    assert_eq!(
        found.backing.len(),
        length,
        "the shard found at {address:#x}"
    );
    assert!(same_permissions(found.permissions, permissions));
    let Some(held) = space.get(&start) else {
        panic!("the shard found at {address:#x} is not held under its start {start:#x}");
    };
    assert_eq!(held.backing.len(), length);
    assert!(same_permissions(held.permissions, permissions));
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

/// Checks that address spaces made by `new` and by the maker hold no shard at their first and last address.
pub fn holds_nothing_when_new<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers { mut new_space, .. } = makers;
    let Ok(made) = Space::new() else {
        panic!("an empty address space could not be made");
    };
    let (space, _) = empty_space(&mut new_space);
    for space in [&made, &space] {
        finds_nothing(space, u64::MIN);
        if space.len() > u64::MIN {
            finds_nothing(space, space.len() - 1);
        }
        assert!(space.get(&u64::MIN).is_none());
    }
}

/// Checks that placed shards of each length are found from their first to their last address and nowhere else.
pub fn finds_a_placed_shard_at_each_of_its_addresses<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, longest) = empty_space(&mut new_space);
    let starts = [longest, longest * 3, longest * 5];
    for (start, length) in starts.into_iter().zip(shard_lengths(longest)) {
        assert!(
            space
                .create(start, shard(&make_view, length, READ_WRITE))
                .is_ok()
        );
    }
    for (start, length) in starts.into_iter().zip(shard_lengths(longest)) {
        finds(&space, start, start, length, READ_WRITE);
        finds(&space, start + length / 2, start, length, READ_WRITE);
        finds(&space, start + length - 1, start, length, READ_WRITE);
        finds_nothing(&space, start - 1);
        finds_nothing(&space, start + length);
        if length > 1 {
            assert!(space.get(&(start + 1)).is_none());
        }
    }
}

/// Checks that a shard is refused where one is held or over a held shard's addresses, and placed right beside it.
pub fn refuses_a_shard_over_a_held_one<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let start = length * 2;
    assert!(
        space
            .create(start, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    for other in shard_lengths(length) {
        assert!(matches!(
            space.create(start, shard(&make_view, other, READ_WRITE)),
            Err(CreateError::IdentifierTaken)
        ));
        if other > 1 {
            assert!(matches!(
                space.create(start - other + 1, shard(&make_view, other, READ_WRITE)),
                Err(CreateError::Failed(_))
            ));
        }
        assert!(matches!(
            space.create(start + length - 1, shard(&make_view, other, READ_WRITE)),
            Err(CreateError::Failed(_))
        ));
    }
    finds(&space, start, start, length, READ_WRITE);
    let word = size_of::<u32>() as u64;
    assert!(
        space
            .create(start - word, shard(&make_view, word, READ_WRITE))
            .is_ok(),
        "a shard right below a held one was refused"
    );
    assert!(
        space
            .create(start + length, shard(&make_view, word, READ_WRITE))
            .is_ok(),
        "a shard right after a held one was refused"
    );
    finds(&space, start - 1, start - word, word, READ_WRITE);
    finds(&space, start + length, start + length, word, READ_WRITE);
    finds(&space, start, start, length, READ_WRITE);
}

/// Checks that a shard of each length is refused past the last address and placed where it ends there.
pub fn refuses_a_shard_past_the_end<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    for length in shard_lengths(empty_space(&mut new_space).1) {
        let (mut space, _) = empty_space(&mut new_space);
        let start = space.len() - length + 1;
        assert!(matches!(
            space.create(start, shard(&make_view, length, READ_WRITE)),
            Err(CreateError::Failed(_))
        ));
        finds_nothing(&space, start);
        assert!(
            space
                .create(start - 1, shard(&make_view, length, READ_WRITE))
                .is_ok(),
            "a shard of {length} bytes that ends at the last address was refused"
        );
        finds(&space, space.len() - 1, start - 1, length, READ_WRITE);
    }
}

/// Checks that a dropped shard is no longer found, the others stay, and a drop where nothing is held changes nothing.
pub fn drops_a_shard<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let starts = [length, length * 3, length * 5];
    for start in starts {
        assert!(
            space
                .create(start, shard(&make_view, length, READ_WRITE))
                .is_ok()
        );
    }
    space.drop(&starts[1]);
    finds_nothing(&space, starts[1]);
    assert!(space.get(&starts[1]).is_none());
    finds(&space, starts[0], starts[0], length, READ_WRITE);
    finds(&space, starts[2], starts[2], length, READ_WRITE);
    space.drop(&(starts[2] + 1));
    finds(&space, starts[2], starts[2], length, READ_WRITE);
    space.drop(&starts[0]);
    finds_nothing(&space, starts[0]);
    finds(&space, starts[2], starts[2], length, READ_WRITE);
    assert!(
        space
            .create(starts[0], shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    finds(&space, starts[0], starts[0], length, READ_WRITE);
}

/// Checks that each permission is set on the shard held at an address only, and refused where no shard starts.
pub fn sets_the_permissions_of_one_shard<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let (first, second) = (length, length * 2);
    assert!(
        space
            .create(first, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    assert!(
        space
            .create(second, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    let mut now = READ_WRITE;
    for permissions in every_permission() {
        assert!(matches!(
            space.set_permissions(&(first + 1), permissions),
            Err(SetPermissionsError::NothingHeld)
        ));
        assert!(matches!(
            space.set_permissions(&(length * 4), permissions),
            Err(SetPermissionsError::NothingHeld)
        ));
        match space.set_permissions(&first, permissions) {
            Ok(()) => now = permissions,
            Err(SetPermissionsError::Failed(_)) => {}
            Err(SetPermissionsError::NothingHeld) => panic!("a shard is held at {first:#x}"),
        }
        finds(&space, first + length - 1, first, length, now);
        finds(&space, second, second, length, READ_WRITE);
    }
}

/// Checks that a split at each offset leaves two shards that meet there, and is refused outside a held shard.
pub fn splits_a_shard_in_two<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let read_only = MemoryPermissions {
        data: DataPermission::Read,
        execute: true,
    };
    for (slot, offset) in [u64::MIN + 1, length / 2, length - 1]
        .into_iter()
        .enumerate()
    {
        let start = length * (slot as u64 * 2 + 1);
        assert!(
            space
                .create(start, shard(&make_view, length, read_only))
                .is_ok()
        );
        assert!(matches!(
            space.split(&start, u64::MIN),
            Err(SplitError::OutsideShard | SplitError::Failed(_))
        ));
        assert!(matches!(
            space.split(&start, length),
            Err(SplitError::OutsideShard | SplitError::Failed(_))
        ));
        assert!(matches!(
            space.split(&(start + 1), offset),
            Err(SplitError::NothingHeld)
        ));
        finds(&space, start + length - 1, start, length, read_only);
        match space.split(&start, offset) {
            Ok(()) => {
                finds(&space, start, start, offset, read_only);
                finds(&space, start + offset - 1, start, offset, read_only);
                finds(
                    &space,
                    start + offset,
                    start + offset,
                    length - offset,
                    read_only,
                );
                finds(
                    &space,
                    start + length - 1,
                    start + offset,
                    length - offset,
                    read_only,
                );
            }
            Err(SplitError::Failed(_)) => {}
            Err(other) => panic!("a split inside a held shard was refused as {other:?}"),
        }
    }
}

/// Checks that a shard is copied to a new start only where it fits, and refused from nothing or onto a taken start.
pub fn duplicates_a_shard_only_where_it_fits<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let (start, other) = (length, length * 3);
    assert!(
        space
            .create(start, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    assert!(
        space
            .create(other, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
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
    for new_start in [length * 5, length * 6] {
        match space.duplicate_within(&start, new_start) {
            Ok(()) => finds(
                &space,
                new_start + length - 1,
                new_start,
                length,
                READ_WRITE,
            ),
            Err(DuplicateWithinError::Failed(_)) => finds_nothing(&space, new_start),
            Err(_) => panic!("a duplicate to a free start was refused as taken or empty"),
        }
    }
    finds(&space, start, start, length, READ_WRITE);
    finds(&space, other, other, length, READ_WRITE);
}

/// Checks that a shard of another address space is copied only where it fits, and that the other one keeps it.
pub fn duplicates_a_shard_from_another_address_space<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let (mut other, _) = empty_space(&mut new_space);
    let word = size_of::<u32>() as u64;
    let (held, from_long, from_short) = (length, length * 3, length * 5);
    assert!(
        space
            .create(held, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    assert!(
        other
            .create(from_long, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    assert!(
        other
            .create(from_short, shard(&make_view, word, READ_WRITE))
            .is_ok()
    );
    assert!(matches!(
        space.duplicate_from(&mut other, &(from_long + 1), length * 6),
        Err(DuplicateFromError::NothingHeld)
    ));
    assert!(matches!(
        space.duplicate_from(&mut other, &from_long, held),
        Err(DuplicateFromError::IdentifierTaken)
    ));
    assert!(matches!(
        space.duplicate_from(&mut other, &from_long, held + length - 1),
        Err(DuplicateFromError::Failed(_))
    ));
    for (from, shard_length, new_start) in [
        (from_long, length, length * 4),
        (from_short, word, length * 6),
    ] {
        match space.duplicate_from(&mut other, &from, new_start) {
            Ok(()) => finds(
                &space,
                new_start + shard_length - 1,
                new_start,
                shard_length,
                READ_WRITE,
            ),
            Err(DuplicateFromError::Failed(_)) => finds_nothing(&space, new_start),
            Err(_) => {
                panic!("a duplicate of a held shard to a free start was refused as taken or empty")
            }
        }
        finds(&other, from, from, shard_length, READ_WRITE);
    }
    finds(&space, held, held, length, READ_WRITE);
}

/// Checks that the length and the capability stay the same across changes.
pub fn keeps_its_length_and_capability<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(
    makers: SpaceMakers<impl FnMut() -> Space, impl Fn(u64) -> MemoryView>,
) {
    let SpaceMakers {
        mut new_space,
        make_view,
    } = makers;
    let (mut space, length) = empty_space(&mut new_space);
    let (covered, capability) = (space.len(), space.make_capability());
    assert!(capability == space.make_capability());
    assert!(
        space
            .create(length, shard(&make_view, length, READ_WRITE))
            .is_ok()
    );
    let _ = space.split(&length, length / 2);
    let _ = space.set_permissions(&length, READ_WRITE);
    space.drop(&length);
    assert_eq!(space.len(), covered);
    assert!(capability == space.make_capability());
    let (other, _) = empty_space(&mut new_space);
    assert!(
        !(other.make_capability() == capability),
        "two address spaces have one capability"
    );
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
        fn finds_a_placed_shard_at_each_of_its_addresses() {
            $crate::finds_a_placed_shard_at_each_of_its_addresses($value);
        }

        #[test]
        fn refuses_a_shard_over_a_held_one() {
            $crate::refuses_a_shard_over_a_held_one($value);
        }

        #[test]
        fn refuses_a_shard_past_the_end() {
            $crate::refuses_a_shard_past_the_end($value);
        }

        #[test]
        fn drops_a_shard() {
            $crate::drops_a_shard($value);
        }

        #[test]
        fn sets_the_permissions_of_one_shard() {
            $crate::sets_the_permissions_of_one_shard($value);
        }

        #[test]
        fn splits_a_shard_in_two() {
            $crate::splits_a_shard_in_two($value);
        }

        #[test]
        fn duplicates_a_shard_only_where_it_fits() {
            $crate::duplicates_a_shard_only_where_it_fits($value);
        }

        #[test]
        fn duplicates_a_shard_from_another_address_space() {
            $crate::duplicates_a_shard_from_another_address_space($value);
        }

        #[test]
        fn keeps_its_length_and_capability() {
            $crate::keeps_its_length_and_capability($value);
        }
    };
}
