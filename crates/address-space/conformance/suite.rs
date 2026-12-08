//! The tests every implementation of wcontainers-address-space runs, written against its traits alone.
//!
//! Each suite function takes a machine's memory, which it makes its address spaces from, and a core of that machine, which
//! allocates its views.
//!
//! No start is a free choice: shards are placed end to end and each one is checked from the shard before it and the one after
//! it, and each refused start reaches one byte into a held shard with room beside it, so a start one byte off is seen.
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

/// The length of the long shards the tests place: no multiple of a word, so an address space that rounds a shard's end is seen.
const LONG_SHARD: u64 = u8::MAX as u64;

/// The length of a word, the middle length the tests place.
const WORD: u64 = size_of::<u32>() as u64;

/// Where the tests place their first shard: one long shard in, so that a shard fits before it.
const FIRST_START: u64 = LONG_SHARD;

/// A start far after the first shards, with room for a long shard and more between them.
const FAR_START: u64 = u16::MAX as u64;

/// What the tests' shards allow: reading and writing data, running nothing.
const READ_WRITE: MemoryPermissions = MemoryPermissions {
    data: DataPermission::ReadWrite,
    execute: false,
};

/// What the shards that tests do not write allow: reading data and running it.
const READ_AND_RUN: MemoryPermissions = MemoryPermissions {
    data: DataPermission::Read,
    execute: true,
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

/// Returns the lengths of the shards the tests place: one byte, a word, and a long one.
fn shard_lengths() -> [u64; 3] {
    [size_of::<u8>() as u64, WORD, LONG_SHARD]
}

/// Makes an empty address space from the memory, with how many addresses it covers.
fn empty_space<M: Memory, Space: AddressSpace<M>>(memory: &M) -> (Space, u64) {
    let Ok(space) = Space::new(memory) else {
        panic!("an empty address space could not be made");
    };
    let covered = space.as_capability().len();
    (space, covered)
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

/// Places new shards of the lengths end to end from `first`, checks each from its neighbours, and returns their starts.
fn place_end_to_end<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    space: &mut Space,
    core: &mut Core,
    first: u64,
    lengths: [u64; 3],
    permissions: MemoryPermissions,
) -> [u64; 3] {
    let starts = lengths.map({
        let mut next = first;
        move |length| {
            let start = next;
            next += length;
            start
        }
    });
    for (start, length) in starts.into_iter().zip(lengths) {
        let Ok(()) = place(space, start, shard(core, length, permissions)) else {
            panic!("a shard could not be placed in a free part of the address space");
        };
    }
    finds_end_to_end(space, starts, lengths, permissions);
    starts
}

/// Checks that shards of the lengths are found end to end from their starts: each at its first and last address, the address
/// after it starting the next, nothing just before the first or just after the last, and none held under an inside address.
fn finds_end_to_end<M: Memory, Space: AddressSpace<M>>(
    space: &Space,
    starts: [u64; 3],
    lengths: [u64; 3],
    permissions: MemoryPermissions,
) {
    let [first, ..] = starts;
    finds_nothing(space, first - 1);
    for (index, (start, length)) in starts.into_iter().zip(lengths).enumerate() {
        finds(space, start, start, length, permissions);
        finds(space, start + length - 1, start, length, permissions);
        match (starts.get(index + 1), lengths.get(index + 1)) {
            (Some(&next), Some(&next_length)) => {
                finds(space, start + length, next, next_length, permissions)
            }
            _ => finds_nothing(space, start + length),
        }
    }
    let [.., last] = starts;
    assert!(
        space.get(&(last + 1)).is_none(),
        "a shard is held under an address inside it, not under its start only"
    );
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
    let MemoryAndCore { memory, .. } = machine;
    let (mut space, covered) = empty_space::<M, Space>(&memory);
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
    let (mut space, _) = empty_space::<M, Space>(&memory);
    let starts = place_end_to_end(
        &mut space,
        &mut core,
        FIRST_START,
        shard_lengths(),
        READ_WRITE,
    );
    finds_end_to_end(&space, starts, shard_lengths(), READ_WRITE);
}

/// Checks that a shard is refused as taken where one is held, as an overlap that reaches one byte into a held shard from either
/// side, and placed right beside it; each refused shard comes back.
pub fn refuses_a_shard_over_a_held_one<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _) = empty_space::<M, Space>(&memory);
    let start = FAR_START;
    assert!(place(&mut space, start, shard(&mut core, LONG_SHARD, READ_WRITE)).is_ok());
    for other in shard_lengths() {
        match place(&mut space, start, shard(&mut core, other, READ_WRITE)) {
            Err((CreateError::IdentifierTaken, returned)) => {
                assert_eq!(returned.backing.len(), other);
            }
            _ => panic!("a shard placed where one is held was not refused as taken"),
        }
    }
    let onto_its_last_byte = shard_lengths().map(|other| (start + LONG_SHARD - 1, other));
    let onto_its_first_byte = [WORD, LONG_SHARD].map(|other| (start - other + 1, other));
    for (at, other) in onto_its_last_byte.into_iter().chain(onto_its_first_byte) {
        match place(&mut space, at, shard(&mut core, other, READ_WRITE)) {
            Err((CreateError::Failed(MemoryError::Overlap), returned)) => {
                assert_eq!(returned.backing.len(), other);
            }
            _ => panic!("a shard over a held one at {at:#x} was not refused as an overlap"),
        }
    }
    finds(&space, start, start, LONG_SHARD, READ_WRITE);
    let (before, just_before) = (start - WORD, start - 1);
    match place(&mut space, before, shard(&mut core, WORD, READ_WRITE)) {
        Ok(()) => finds(&space, just_before, before, WORD, READ_WRITE),
        Err((CreateError::Failed(MemoryError::OutOfMemory), _)) => {
            finds_nothing(&space, just_before)
        }
        Err(_) => panic!("a shard right before a held one was refused as taken or overlapping"),
    }
    let (after, just_after) = (start + LONG_SHARD, start + LONG_SHARD);
    match place(&mut space, after, shard(&mut core, WORD, READ_WRITE)) {
        Ok(()) => finds(&space, just_after, after, WORD, READ_WRITE),
        Err((CreateError::Failed(MemoryError::OutOfMemory), _)) => {
            finds_nothing(&space, just_after)
        }
        Err(_) => panic!("a shard right after a held one was refused as taken or overlapping"),
    }
    finds(
        &space,
        start + LONG_SHARD - 1,
        start,
        LONG_SHARD,
        READ_WRITE,
    );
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
    for length in shard_lengths() {
        let (mut space, covered) = empty_space::<M, Space>(&memory);
        let start = covered - length;
        match place(&mut space, start, shard(&mut core, length, READ_WRITE)) {
            Ok(()) => finds(&space, covered - 1, start, length, READ_WRITE),
            Err((CreateError::Failed(MemoryError::OutOfMemory), _)) => finds_nothing(&space, start),
            Err(_) => panic!("a shard of {length} bytes that ends at the last address was refused"),
        }
    }
}

/// Checks that a drop at an address inside a shard changes nothing, a dropped shard is no longer found and is given back once,
/// and the others stay.
pub fn drops_a_shard_and_gives_it_back<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, _) = empty_space::<M, Space>(&memory);
    let lengths = shard_lengths();
    let starts = place_end_to_end(&mut space, &mut core, FIRST_START, lengths, READ_AND_RUN);
    let [first, middle, last] = starts;
    for (start, length) in starts.into_iter().zip(lengths) {
        for inside in start + 1..start + length {
            space.drop(&inside);
        }
    }
    finds_end_to_end(&space, starts, lengths, READ_AND_RUN);
    assert!(
        space.take_dropped_memory_shard().is_none(),
        "a drop where no shard starts gave a shard back"
    );
    space.drop(&middle);
    finds_nothing(&space, middle);
    finds_nothing(&space, last - 1);
    assert!(space.get(&middle).is_none());
    finds(&space, first, first, size_of::<u8>() as u64, READ_AND_RUN);
    finds(&space, last, last, LONG_SHARD, READ_AND_RUN);
    let Some((dropped_start, dropped)) = space.take_dropped_memory_shard() else {
        panic!("the dropped shard was not given back");
    };
    assert_eq!(dropped_start, middle);
    assert_eq!(dropped.backing.len(), WORD);
    assert!(same_permissions(dropped.permissions, READ_AND_RUN));
    assert!(
        space.take_dropped_memory_shard().is_none(),
        "one dropped shard was given back twice"
    );
    // The dropped shard holds the whole allocation the core made for it, as ending an allocation requires; its length is the one
    // part of that requirement plain code can see.
    core.deallocate(dropped.backing);
    space.drop(&first);
    finds_nothing(&space, first);
    finds(&space, last, last, LONG_SHARD, READ_AND_RUN);
    assert!(place(&mut space, first, shard(&mut core, WORD, READ_WRITE)).is_ok());
    finds(&space, middle, first, WORD, READ_WRITE);
    let Some((dropped_start, dropped)) = space.take_dropped_memory_shard() else {
        panic!("the second dropped shard was not given back");
    };
    assert_eq!(dropped_start, first);
    assert_eq!(dropped.backing.len(), size_of::<u8>() as u64);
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
    let (mut space, _) = empty_space::<M, Space>(&memory);
    let lengths = [LONG_SHARD; 3];
    let [before, changed, after] =
        place_end_to_end(&mut space, &mut core, FIRST_START, lengths, READ_WRITE);
    let mut now = READ_WRITE;
    for permissions in every_permission() {
        if space.set_permissions(&changed, permissions).is_ok() {
            now = permissions;
        }
        finds(&space, changed, changed, LONG_SHARD, now);
        finds(&space, changed + LONG_SHARD - 1, changed, LONG_SHARD, now);
        finds(&space, before, before, LONG_SHARD, READ_WRITE);
        finds(&space, after, after, LONG_SHARD, READ_WRITE);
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
    let (mut space, _) = empty_space::<M, Space>(&memory);
    let starts = place_end_to_end(
        &mut space,
        &mut core,
        FIRST_START,
        [LONG_SHARD; 3],
        READ_AND_RUN,
    );
    for (start, offset) in starts
        .into_iter()
        .zip([size_of::<u8>() as u64, WORD, LONG_SHARD - 1])
    {
        let held = space.get(&start).map(|held| held.backing.len());
        assert!(
            held.is_some_and(|held| u64::MIN < offset && offset < held),
            "the suite splits a held shard only inside it"
        );
        match space.split(&start, offset) {
            Ok(()) => {
                let rest = start + offset;
                let rest_length = LONG_SHARD - offset;
                finds(&space, start, start, offset, READ_AND_RUN);
                finds(&space, start + offset - 1, start, offset, READ_AND_RUN);
                finds(&space, rest, rest, rest_length, READ_AND_RUN);
                finds(
                    &space,
                    start + LONG_SHARD - 1,
                    rest,
                    rest_length,
                    READ_AND_RUN,
                );
            }
            Err(_) => {
                finds(&space, start + offset, start, LONG_SHARD, READ_AND_RUN);
                finds(
                    &space,
                    start + LONG_SHARD - 1,
                    start,
                    LONG_SHARD,
                    READ_AND_RUN,
                );
            }
        }
    }
}

/// Checks that a shard is copied to a new start only where it fits, refused from nothing or onto a taken start, as an overlap
/// one byte into a held shard, and as outside the address space past its end.
pub fn duplicates_a_shard_only_where_it_fits<
    M: Memory,
    Capabilities: MemoryCapabilityTable<M>,
    Core: LogicalCore<M, Capabilities>,
    Space: AddressSpace<M>,
>(
    machine: MemoryAndCore<M, Core>,
) {
    let MemoryAndCore { memory, mut core } = machine;
    let (mut space, covered) = empty_space::<M, Space>(&memory);
    let (start, other) = (FIRST_START, FAR_START);
    for held in [start, other] {
        assert!(place(&mut space, held, shard(&mut core, LONG_SHARD, READ_WRITE)).is_ok());
    }
    assert!(matches!(
        space.duplicate_within(&(start + 1), covered - LONG_SHARD),
        Err(DuplicateWithinError::NothingHeld)
    ));
    assert!(matches!(
        space.duplicate_within(&start, other),
        Err(DuplicateWithinError::IdentifierTaken)
    ));
    for overlapping in [start + LONG_SHARD - 1, other - LONG_SHARD + 1] {
        assert!(matches!(
            space.duplicate_within(&start, overlapping),
            Err(DuplicateWithinError::Failed(MemoryError::Overlap))
        ));
    }
    let outside = covered - LONG_SHARD + 1;
    assert!(matches!(
        space.duplicate_within(&start, outside),
        Err(DuplicateWithinError::Failed(
            MemoryError::OutsideAddressSpace
        ))
    ));
    finds_nothing(&space, outside);
    for (before, new_start) in [(start, start + LONG_SHARD), (other, other + LONG_SHARD)] {
        match space.duplicate_within(&start, new_start) {
            Ok(()) => {
                finds(&space, new_start - 1, before, LONG_SHARD, READ_WRITE);
                finds(&space, new_start, new_start, LONG_SHARD, READ_WRITE);
                finds(
                    &space,
                    before + LONG_SHARD + LONG_SHARD - 1,
                    new_start,
                    LONG_SHARD,
                    READ_WRITE,
                );
            }
            Err(DuplicateWithinError::Failed(MemoryError::OutOfMemory)) => {
                finds_nothing(&space, new_start)
            }
            Err(_) => {
                panic!("a duplicate to a free start was refused as taken, empty or not fitting")
            }
        }
    }
    finds(&space, start, start, LONG_SHARD, READ_WRITE);
    finds(&space, other, other, LONG_SHARD, READ_WRITE);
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
    let (mut space, covered) = empty_space::<M, Space>(&memory);
    let (mut other, _) = empty_space::<M, Space>(&memory);
    let held = FIRST_START;
    assert!(place(&mut space, held, shard(&mut core, LONG_SHARD, READ_WRITE)).is_ok());
    let lengths = [LONG_SHARD, WORD, size_of::<u8>() as u64];
    let [from_long, from_word, _] =
        place_end_to_end(&mut other, &mut core, FIRST_START, lengths, READ_WRITE);
    assert!(matches!(
        space.duplicate_from(&mut other, &(from_long + 1), covered - LONG_SHARD),
        Err(DuplicateFromError::NothingHeld)
    ));
    assert!(matches!(
        space.duplicate_from(&mut other, &from_word, held),
        Err(DuplicateFromError::IdentifierTaken)
    ));
    assert!(matches!(
        space.duplicate_from(&mut other, &from_long, held + LONG_SHARD - 1),
        Err(DuplicateFromError::Failed(MemoryError::Overlap))
    ));
    let outside = covered - LONG_SHARD + 1;
    assert!(matches!(
        space.duplicate_from(&mut other, &from_long, outside),
        Err(DuplicateFromError::Failed(MemoryError::OutsideAddressSpace))
    ));
    finds_nothing(&space, outside);
    for (from, length, new_start, before) in [
        (from_long, LONG_SHARD, held + LONG_SHARD, Some(held)),
        (from_word, WORD, FAR_START, None),
    ] {
        match space.duplicate_from(&mut other, &from, new_start) {
            Ok(()) => {
                match before {
                    Some(before) => finds(&space, new_start - 1, before, LONG_SHARD, READ_WRITE),
                    None => finds_nothing(&space, new_start - 1),
                }
                finds(&space, new_start, new_start, length, READ_WRITE);
                finds(
                    &space,
                    new_start + length - 1,
                    new_start,
                    length,
                    READ_WRITE,
                );
            }
            Err(DuplicateFromError::Failed(MemoryError::OutOfMemory)) => {
                finds_nothing(&space, new_start)
            }
            Err(_) => {
                panic!(
                    "a duplicate of a held shard to a free start was refused as taken, empty or not fitting"
                )
            }
        }
    }
    finds(&space, held + LONG_SHARD - 1, held, LONG_SHARD, READ_WRITE);
    finds_end_to_end(
        &other,
        [from_long, from_word, from_word + WORD],
        lengths,
        READ_WRITE,
    );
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
    let (mut space, covered) = empty_space::<M, Space>(&memory);
    let capability = space.as_capability().clone();
    assert!(capability == *space.as_capability());
    assert_eq!(capability.len(), covered);
    let start = FIRST_START;
    assert!(place(&mut space, start, shard(&mut core, LONG_SHARD, READ_WRITE)).is_ok());
    let _ = space.split(&start, WORD);
    let _ = space.set_permissions(&start, READ_AND_RUN);
    space.drop(&start);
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
