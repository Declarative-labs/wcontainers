//! The tests every implementation of wcontainers-address-space runs, written against its traits alone.
//!
//! Each suite function takes a machine's memory, which it makes its address spaces from, and a core of that machine, which
//! allocates its views.
//!
//! The suite is plain code that Verus does not check, so before each call whose bounds are a requirement it checks them itself.

use wcontainers_address_space::{AddressSpace, AddressSpaceCapability, MemoryError};
use wcontainers_capability_table::{CreateError, DuplicateFromError, DuplicateWithinError};
use wcontainers_logical_core::LogicalCore;
use wcontainers_memory::Memory;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// A machine's memory and a core of the same machine.
pub struct MemoryAndCore<M, Core> {
    pub memory: M,
    pub core: Core,
}

/// How many shards of one length the tests fit side by side in the address space.
const SHARDS_IN_SPACE: u64 = u8::BITS as u64;

/// The longest shard the tests place, so that a long address space does not ask for a long allocation.
const LONGEST_SHARD: u64 = u8::MAX as u64 + 1;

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

/// Returns the lengths of the shards the tests place: one byte, a word, and the longest.
fn shard_lengths(length: u64) -> [u64; 3] {
    [size_of::<u8>() as u64, size_of::<u32>() as u64, length]
}

/// Makes an empty address space from the memory, with how many addresses it covers and the length of the longest shards the
/// tests place in it.
fn empty_space<M: Memory, Space: AddressSpace<M>>(memory: &M) -> (Space, u64, u64) {
    let Ok(space) = Space::new(memory) else {
        panic!("an empty address space could not be made");
    };
    let covered = space.as_capability().len();
    let shard_length = (covered / SHARDS_IN_SPACE).min(LONGEST_SHARD);
    assert!(
        shard_length > size_of::<u32>() as u64,
        "the suite needs an address space of more than {SHARDS_IN_SPACE} words"
    );
    (space, covered, shard_length)
}

/// Makes a shard of a new allocation of `length` bytes that the core makes, with the permissions.
fn shard<M: Memory, Capabilities: MemoryCapabilityTable<M>, Core: LogicalCore<M, Capabilities>>(
    core: &mut Core,
    length: u64,
    permissions: MemoryPermissions,
) -> MemoryShard<M::View> {
    let Ok(backing) = core.allocate(length) else {
        panic!("the core could not allocate {length} bytes");
    };
    assert_eq!(
        backing.len(),
        length,
        "the core allocates views of the asked length"
    );
    MemoryShard {
        backing,
        permissions,
    }
}

/// Places a shard at `start`, after checking that it lies within the address space, as placing requires.
fn place<M: Memory, Space: AddressSpace<M>>(
    space: &mut Space,
    start: u64,
    shard: MemoryShard<M::View>,
) -> Result<(), (CreateError<MemoryError>, MemoryShard<M::View>)> {
    let length = shard.backing.len();
    assert!(
        start
            .checked_add(length)
            .is_some_and(|end| end <= space.as_capability().len()),
        "the suite places a shard only where it lies within the address space"
    );
    space.create(start, shard)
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
fn finds<M: Memory, Space: AddressSpace<M>>(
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
fn finds_nothing<M: Memory, Space: AddressSpace<M>>(space: &Space, address: u64) {
    assert!(
        space.lookup(address).is_none(),
        "a shard was found at {address:#x}, where none is held"
    );
}

/// Checks that a new address space holds no shard at its first and last address, and has no dropped shard to give back.
pub fn holds_nothing_when_new<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, covered, _) = empty_space::<M, Space>(&memory);
    finds_nothing(&space, u64::MIN);
    finds_nothing(&space, covered - 1);
    assert!(space.get(&u64::MIN).is_none());
    assert!(space.take_dropped_memory_shard().is_none());
}

/// Checks that placed shards of each length are found from their first to their last address and nowhere else.
pub fn finds_a_placed_shard_at_each_of_its_addresses<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _, longest) = empty_space::<M, Space>(&memory);
    let starts = [longest, longest * 3, longest * 5];
    for (start, length) in starts.into_iter().zip(shard_lengths(longest)) {
        assert!(place(&mut space, start, shard(&mut core, length, READ_WRITE)).is_ok());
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

/// Checks that a shard is refused as taken where one is held, as an overlap over a held shard's addresses, and placed right
/// beside it; each refused shard comes back.
pub fn refuses_a_shard_over_a_held_one<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _, length) = empty_space::<M, Space>(&memory);
    let start = length * 2;
    assert!(place(&mut space, start, shard(&mut core, length, READ_WRITE)).is_ok());
    for other in shard_lengths(length) {
        match place(&mut space, start, shard(&mut core, other, READ_WRITE)) {
            Err((CreateError::IdentifierTaken, returned)) => {
                assert_eq!(returned.backing.len(), other);
            }
            _ => panic!("a shard placed where one is held was not refused as taken"),
        }
        let mut overlapping = vec![start + length - 1];
        if other > 1 {
            overlapping.push(start - other + 1);
        }
        for at in overlapping {
            match place(&mut space, at, shard(&mut core, other, READ_WRITE)) {
                Err((CreateError::Failed(MemoryError::Overlap), returned)) => {
                    assert_eq!(returned.backing.len(), other);
                }
                _ => panic!("a shard over a held one at {at:#x} was not refused as an overlap"),
            }
        }
    }
    finds(&space, start, start, length, READ_WRITE);
    let word = size_of::<u32>() as u64;
    for at in [start - word, start + length] {
        match place(&mut space, at, shard(&mut core, word, READ_WRITE)) {
            Ok(()) => finds(&space, at, at, word, READ_WRITE),
            Err((CreateError::Failed(MemoryError::OutOfMemory), _)) => finds_nothing(&space, at),
            Err(_) => panic!("a shard right beside a held one was refused as taken or overlapping"),
        }
    }
    finds(&space, start, start, length, READ_WRITE);
}

/// Checks that a shard of each length is placed where it ends at the last address.
pub fn places_a_shard_that_ends_at_the_last_address<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (_, _, longest) = empty_space::<M, Space>(&memory);
    for length in shard_lengths(longest) {
        let (mut space, covered, _) = empty_space::<M, Space>(&memory);
        let start = covered - length;
        match place(&mut space, start, shard(&mut core, length, READ_WRITE)) {
            Ok(()) => finds(&space, covered - 1, start, length, READ_WRITE),
            Err((CreateError::Failed(MemoryError::OutOfMemory), _)) => finds_nothing(&space, start),
            Err(_) => panic!("a shard of {length} bytes that ends at the last address was refused"),
        }
    }
}

/// Checks that a dropped shard is no longer found and is given back once, the others stay, and a drop where nothing is held
/// changes nothing.
pub fn drops_a_shard_and_gives_it_back<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _, length) = empty_space::<M, Space>(&memory);
    let starts = [length, length * 3, length * 5];
    let permissions = MemoryPermissions {
        data: DataPermission::Read,
        execute: true,
    };
    for (start, shard_length) in starts.into_iter().zip(shard_lengths(length)) {
        assert!(
            place(
                &mut space,
                start,
                shard(&mut core, shard_length, permissions)
            )
            .is_ok()
        );
    }
    space.drop(&starts[1]);
    finds_nothing(&space, starts[1]);
    assert!(space.get(&starts[1]).is_none());
    finds(&space, starts[0], starts[0], 1, permissions);
    finds(&space, starts[2], starts[2], length, permissions);
    space.drop(&(starts[2] + 1));
    finds(&space, starts[2], starts[2], length, permissions);
    let Some((dropped_start, dropped)) = space.take_dropped_memory_shard() else {
        panic!("the dropped shard was not given back");
    };
    assert_eq!(dropped_start, starts[1]);
    assert_eq!(dropped.backing.len(), size_of::<u32>() as u64);
    assert!(same_permissions(dropped.permissions, permissions));
    assert!(
        space.take_dropped_memory_shard().is_none(),
        "one dropped shard was given back twice"
    );
    // The dropped shard holds the whole allocation the core made for it, as ending an allocation requires; its length is the one
    // part of that requirement plain code can see.
    assert_eq!(dropped.backing.len(), shard_lengths(length)[1]);
    core.deallocate(dropped.backing);
    space.drop(&starts[0]);
    finds_nothing(&space, starts[0]);
    finds(&space, starts[2], starts[2], length, permissions);
    assert!(place(&mut space, starts[0], shard(&mut core, length, READ_WRITE)).is_ok());
    finds(&space, starts[0], starts[0], length, READ_WRITE);
    let Some((dropped_start, dropped)) = space.take_dropped_memory_shard() else {
        panic!("the second dropped shard was not given back");
    };
    assert_eq!(dropped_start, starts[0]);
    assert_eq!(dropped.backing.len(), 1);
    assert!(space.take_dropped_memory_shard().is_none());
}

/// Checks that each permission is set on the shard held at an address only.
pub fn sets_the_permissions_of_one_shard<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _, length) = empty_space::<M, Space>(&memory);
    let (first, second) = (length, length * 2);
    assert!(place(&mut space, first, shard(&mut core, length, READ_WRITE)).is_ok());
    assert!(place(&mut space, second, shard(&mut core, length, READ_WRITE)).is_ok());
    let mut now = READ_WRITE;
    for permissions in every_permission() {
        if space.set_permissions(&first, permissions).is_ok() {
            now = permissions;
        }
        finds(&space, first + length - 1, first, length, now);
        finds(&space, second, second, length, READ_WRITE);
    }
}

/// Checks that a split at each offset inside a held shard leaves two shards that meet there.
pub fn splits_a_shard_in_two<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _, length) = empty_space::<M, Space>(&memory);
    let read_only = MemoryPermissions {
        data: DataPermission::Read,
        execute: true,
    };
    for (slot, offset) in [u64::MIN + 1, length / 2, length - 1]
        .into_iter()
        .enumerate()
    {
        let start = length * (slot as u64 * 2 + 1);
        assert!(place(&mut space, start, shard(&mut core, length, read_only)).is_ok());
        finds(&space, start + length - 1, start, length, read_only);
        let held = space.get(&start).map(|held| held.backing.len());
        assert!(
            held.is_some_and(|held| u64::MIN < offset && offset < held),
            "the suite splits a held shard only inside it"
        );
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
            Err(_) => finds(&space, start + length - 1, start, length, read_only),
        }
    }
}

/// Checks that a shard is copied to a new start only where it fits, refused from nothing or onto a taken start, as an overlap
/// over a held shard, and as outside the address space past its end.
pub fn duplicates_a_shard_only_where_it_fits<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, covered, length) = empty_space::<M, Space>(&memory);
    let (start, other) = (length, length * 3);
    assert!(place(&mut space, start, shard(&mut core, length, READ_WRITE)).is_ok());
    assert!(place(&mut space, other, shard(&mut core, length, READ_WRITE)).is_ok());
    assert!(matches!(
        space.duplicate_within(&(start + 1), length * 5),
        Err(DuplicateWithinError::NothingHeld)
    ));
    assert!(matches!(
        space.duplicate_within(&start, other),
        Err(DuplicateWithinError::IdentifierTaken)
    ));
    for overlapping in [start + 1, other - length + 1] {
        assert!(matches!(
            space.duplicate_within(&start, overlapping),
            Err(DuplicateWithinError::Failed(MemoryError::Overlap))
        ));
    }
    assert!(matches!(
        space.duplicate_within(&start, covered - length + 1),
        Err(DuplicateWithinError::Failed(
            MemoryError::OutsideAddressSpace
        ))
    ));
    finds_nothing(&space, covered - 1);
    for new_start in [length * 5, length * 6] {
        match space.duplicate_within(&start, new_start) {
            Ok(()) => finds(
                &space,
                new_start + length - 1,
                new_start,
                length,
                READ_WRITE,
            ),
            Err(DuplicateWithinError::Failed(MemoryError::OutOfMemory)) => {
                finds_nothing(&space, new_start)
            }
            Err(_) => {
                panic!("a duplicate to a free start was refused as taken, empty or not fitting")
            }
        }
    }
    finds(&space, start, start, length, READ_WRITE);
    finds(&space, other, other, length, READ_WRITE);
}

/// Checks that a shard of another address space of the same machine is copied only where it fits, and that the other one keeps
/// it.
pub fn duplicates_a_shard_from_another_address_space<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, covered, length) = empty_space::<M, Space>(&memory);
    let (mut other, _, _) = empty_space::<M, Space>(&memory);
    let word = size_of::<u32>() as u64;
    let (held, from_long, from_short) = (length, length * 3, length * 5);
    assert!(place(&mut space, held, shard(&mut core, length, READ_WRITE)).is_ok());
    assert!(place(&mut other, from_long, shard(&mut core, length, READ_WRITE)).is_ok());
    assert!(place(&mut other, from_short, shard(&mut core, word, READ_WRITE)).is_ok());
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
        Err(DuplicateFromError::Failed(MemoryError::Overlap))
    ));
    assert!(matches!(
        space.duplicate_from(&mut other, &from_long, covered - length + 1),
        Err(DuplicateFromError::Failed(MemoryError::OutsideAddressSpace))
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
            Err(DuplicateFromError::Failed(MemoryError::OutOfMemory)) => {
                finds_nothing(&space, new_start)
            }
            Err(_) => {
                panic!(
                    "a duplicate of a held shard to a free start was refused as taken, empty or not fitting"
                )
            }
        }
        finds(&other, from, from, shard_length, READ_WRITE);
    }
    finds(&space, held, held, length, READ_WRITE);
}

/// Checks that the length and the capability stay the same across changes, and that a clone of the capability equals it.
pub fn keeps_its_length_and_capability<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, covered, length) = empty_space::<M, Space>(&memory);
    let capability = space.as_capability().clone();
    assert!(capability == *space.as_capability());
    assert_eq!(capability.len(), covered);
    assert!(place(&mut space, length, shard(&mut core, length, READ_WRITE)).is_ok());
    let _ = space.split(&length, length / 2);
    let _ = space.set_permissions(&length, READ_WRITE);
    space.drop(&length);
    assert_eq!(space.as_capability().len(), covered);
    assert!(capability == *space.as_capability());
}

/// Runs each suite function above as its own test, with a memory made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($space:ty, $value:expr) => {
        #[test]
        fn holds_nothing_when_new() {
            $crate::holds_nothing_when_new::<_, _, _, $space>($value);
        }

        #[test]
        fn finds_a_placed_shard_at_each_of_its_addresses() {
            $crate::finds_a_placed_shard_at_each_of_its_addresses::<_, _, _, $space>($value);
        }

        #[test]
        fn refuses_a_shard_over_a_held_one() {
            $crate::refuses_a_shard_over_a_held_one::<_, _, _, $space>($value);
        }

        #[test]
        fn places_a_shard_that_ends_at_the_last_address() {
            $crate::places_a_shard_that_ends_at_the_last_address::<_, _, _, $space>($value);
        }

        #[test]
        fn drops_a_shard_and_gives_it_back() {
            $crate::drops_a_shard_and_gives_it_back::<_, _, _, $space>($value);
        }

        #[test]
        fn sets_the_permissions_of_one_shard() {
            $crate::sets_the_permissions_of_one_shard::<_, _, _, $space>($value);
        }

        #[test]
        fn splits_a_shard_in_two() {
            $crate::splits_a_shard_in_two::<_, _, _, $space>($value);
        }

        #[test]
        fn duplicates_a_shard_only_where_it_fits() {
            $crate::duplicates_a_shard_only_where_it_fits::<_, _, _, $space>($value);
        }

        #[test]
        fn duplicates_a_shard_from_another_address_space() {
            $crate::duplicates_a_shard_from_another_address_space::<_, _, _, $space>($value);
        }

        #[test]
        fn keeps_its_length_and_capability() {
            $crate::keeps_its_length_and_capability::<_, _, _, $space>($value);
        }
    };
}
