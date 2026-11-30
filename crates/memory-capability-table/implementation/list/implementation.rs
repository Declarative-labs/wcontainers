#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use core::marker::PhantomData;

use vstd::prelude::*;
use wcontainers_capability_table::{CapabilityTable, CreateError, DuplicateError};
use wcontainers_memory_capability_table::{
    BorrowForReadError, BorrowForWriteError, GuestMemoryAccess, MemoryCapabilityTable, MemoryError,
    SetPermissionsError, SplitError,
};
use wcontainers_memory_shard::{Access, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

verus! {

/// The shards a task holds, under their start addresses, in a list sorted by start that every call scans.
pub struct SortedShardList<MemoryView: VolatileBytes> {
    sorted: SortedEntries<MemoryView>,
}

struct SortedEntries<MemoryView: VolatileBytes> {
    entries: Vec<(u64, MemoryShard<MemoryView>)>,
}

/// `length` bytes of a held shard from `offset`, lent for reading while the table is borrowed.
pub struct ReadOnlyShardBytes<'memory, MemoryView: VolatileBytes> {
    part: ShardPart<'memory, MemoryView>,
}

struct ShardPart<'memory, MemoryView: VolatileBytes> {
    backing: &'memory MemoryView,
    offset: u64,
    length: u64,
}

/// A narrowed view of a held shard, lent for writing while the table is mutably borrowed.
pub struct WritableShardBytes<'memory, MemoryView> {
    narrowed: MemoryView,
    table_borrow: PhantomData<&'memory mut ()>,
}

/// Whether a shard starting at `start` ends at or before the last address.
spec fn ends_in_address_space<MemoryView: VolatileBytes>(entry: (u64, MemoryShard<MemoryView>)) -> bool {
    entry.0 + entry.1.backing.spec_view_target().length <= u64::MAX + 1
}

/// Whether the first shard starts before the second and ends at or before the second's start.
spec fn lies_before<MemoryView: VolatileBytes>(
    first: (u64, MemoryShard<MemoryView>),
    second: (u64, MemoryShard<MemoryView>),
) -> bool {
    &&& first.0 < second.0
    &&& first.0 + first.1.backing.spec_view_target().length <= second.0
}

spec fn is_sorted_and_apart<MemoryView: VolatileBytes>(entries: Seq<(u64, MemoryShard<MemoryView>)>) -> bool {
    &&& forall|index: int| 0 <= index < entries.len() ==> ends_in_address_space(#[trigger] entries[index])
    &&& forall|earlier: int, later: int|
        0 <= earlier < later < entries.len() ==> lies_before(#[trigger] entries[earlier], #[trigger] entries[later])
}

spec fn starts<MemoryView>(entries: Seq<(u64, MemoryShard<MemoryView>)>) -> Seq<u64> {
    entries.map_values(|entry: (u64, MemoryShard<MemoryView>)| entry.0)
}

spec fn shard_map<MemoryView>(entries: Seq<(u64, MemoryShard<MemoryView>)>) -> Map<u64, MemoryShard<MemoryView>> {
    Map::new(
        starts(entries).to_set(),
        |start: u64|
            entries[choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start].1,
    )
}

proof fn lemma_shard_map_domain<MemoryView>(entries: Seq<(u64, MemoryShard<MemoryView>)>)
    ensures
        forall|start: u64|
            #[trigger] shard_map(entries).contains_key(start) <==> exists|index: int|
                0 <= index < entries.len() && #[trigger] entries[index].0 == start,
{
    let starts = starts(entries);
    starts.to_set_ensures();
    assert forall|start: u64| #[trigger] shard_map(entries).contains_key(start) <==> exists|index: int|
        0 <= index < entries.len() && #[trigger] entries[index].0 == start by {
        if exists|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start {
            let index = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start;
            assert(starts[index] == start);
        }
        if starts.contains(start) {
            let index = choose|index: int| 0 <= index < starts.len() && starts[index] == start;
            assert(entries[index].0 == start);
        }
    }
}

// VERUS: a proof function cannot call `use_type_invariant`, so the state is empty for a list that breaks the invariant.
spec fn held_shards<MemoryView: VolatileBytes>(entries: Seq<(u64, MemoryShard<MemoryView>)>) -> Map<
    u64,
    MemoryShard<MemoryView>,
> {
    if is_sorted_and_apart(entries) {
        shard_map(entries)
    } else {
        Map::empty()
    }
}

proof fn lemma_entry_is_held<MemoryView: VolatileBytes>(entries: Seq<(u64, MemoryShard<MemoryView>)>, index: int)
    requires
        is_sorted_and_apart(entries),
        0 <= index < entries.len(),
    ensures
        shard_map(entries).contains_key(entries[index].0),
        shard_map(entries).index(entries[index].0) == entries[index].1,
{
    lemma_shard_map_domain(entries);
    let start = entries[index].0;
    assert(entries[index].0 == start);
    let chosen = choose|chosen: int| 0 <= chosen < entries.len() && #[trigger] entries[chosen].0 == start;
    if chosen < index {
        assert(lies_before(entries[chosen], entries[index]));
    } else if index < chosen {
        assert(lies_before(entries[index], entries[chosen]));
    }
}

proof fn lemma_start_is_not_held<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    start: u64,
    position: int,
)
    requires
        0 <= position <= entries.len(),
        forall|index: int| 0 <= index < position ==> #[trigger] entries[index].0 < start,
        forall|index: int| position <= index < entries.len() ==> #[trigger] entries[index].0 > start,
    ensures
        !shard_map(entries).contains_key(start),
{
    lemma_shard_map_domain(entries);
    if shard_map(entries).contains_key(start) {
        let index = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start;
        if index < position {
            assert(entries[index].0 < start);
        } else {
            assert(entries[index].0 > start);
        }
    }
}

proof fn lemma_one_holder<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    first: int,
    second: int,
    address: u64,
)
    requires
        is_sorted_and_apart(entries),
        0 <= first < entries.len(),
        0 <= second < entries.len(),
        wcontainers_memory_capability_table::contains_address(entries[first].0, entries[first].1, address),
        wcontainers_memory_capability_table::contains_address(entries[second].0, entries[second].1, address),
    ensures
        first == second,
{
    if first < second {
        assert(lies_before(entries[first], entries[second]));
    } else if second < first {
        assert(lies_before(entries[second], entries[first]));
    }
}

/// No held shard allows the access when the one holder of the address refuses it, or nothing holds the address.
proof fn lemma_access_is_refused<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    holder: Option<int>,
    address: u64,
    length: nat,
    access: Access,
)
    requires
        is_sorted_and_apart(entries),
        match holder {
            Some(index) => {
                &&& 0 <= index < entries.len()
                &&& wcontainers_memory_capability_table::contains_address(entries[index].0, entries[index].1, address)
                &&& !wcontainers_memory_capability_table::shard_allows_access(entries[index].0, entries[index].1, address, length, access)
            },
            None => forall|index: int|
                0 <= index < entries.len() ==> !wcontainers_memory_capability_table::contains_address(
                    #[trigger] entries[index].0,
                    entries[index].1,
                    address,
                ),
        },
    ensures
        !wcontainers_memory_capability_table::shards_allow_access(shard_map(entries), address, length, access),
{
    lemma_shard_map_domain(entries);
    let shards = shard_map(entries);
    assert forall|start: u64| #[trigger] shards.contains_key(start) implies !wcontainers_memory_capability_table::shard_allows_access(
        start,
        shards.index(start),
        address,
        length,
        access,
    ) by {
        let index = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start;
        lemma_entry_is_held(entries, index);
        if wcontainers_memory_capability_table::shard_allows_access(start, shards.index(start), address, length, access) {
            if let Some(holder) = holder {
                lemma_one_holder(entries, holder, index, address);
            }
        }
    }
}

proof fn lemma_insert_keeps_order<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    position: int,
    entry: (u64, MemoryShard<MemoryView>),
)
    requires
        is_sorted_and_apart(entries),
        0 <= position <= entries.len(),
        ends_in_address_space(entry),
        0 < position ==> lies_before(entries[position - 1], entry),
        position < entries.len() ==> lies_before(entry, entries[position]),
    ensures
        is_sorted_and_apart(entries.insert(position, entry)),
{
    let inserted = entries.insert(position, entry);
    assert forall|earlier: int, later: int| 0 <= earlier < later < inserted.len() implies lies_before(
        #[trigger] inserted[earlier],
        #[trigger] inserted[later],
    ) by {
        if later < position {
            assert(lies_before(entries[earlier], entries[later]));
        } else if later == position {
            if earlier < position - 1 {
                assert(lies_before(entries[earlier], entries[position - 1]));
            }
        } else if earlier < position {
            assert(lies_before(entries[earlier], entries[later - 1]));
        } else if earlier == position {
            if position < later - 1 {
                assert(lies_before(entries[position], entries[later - 1]));
            }
        } else {
            assert(lies_before(entries[earlier - 1], entries[later - 1]));
        }
    }
    assert forall|index: int| 0 <= index < inserted.len() implies ends_in_address_space(#[trigger] inserted[index]) by {
        if index < position {
            assert(ends_in_address_space(entries[index]));
        } else if position < index {
            assert(ends_in_address_space(entries[index - 1]));
        }
    }
}

proof fn lemma_insert<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    position: int,
    entry: (u64, MemoryShard<MemoryView>),
)
    requires
        is_sorted_and_apart(entries),
        0 <= position <= entries.len(),
        ends_in_address_space(entry),
        0 < position ==> lies_before(entries[position - 1], entry),
        position < entries.len() ==> lies_before(entry, entries[position]),
    ensures
        is_sorted_and_apart(entries.insert(position, entry)),
        !shard_map(entries).contains_key(entry.0),
        shard_map(entries.insert(position, entry)) == shard_map(entries).insert(entry.0, entry.1),
{
    lemma_shard_map_domain(entries);
    lemma_shard_map_domain(entries.insert(position, entry));
    let inserted = entries.insert(position, entry);
    lemma_insert_keeps_order(entries, position, entry);
    lemma_start_is_not_held_beside(entries, position, entry);
    let expected = shard_map(entries).insert(entry.0, entry.1);
    assert forall|start: u64| #[trigger] shard_map(inserted).contains_key(start) <==> expected.contains_key(start) by {
        if shard_map(inserted).contains_key(start) {
            let index = choose|index: int| 0 <= index < inserted.len() && #[trigger] inserted[index].0 == start;
            if index < position {
                assert(entries[index].0 == start);
            } else if position < index {
                assert(entries[index - 1].0 == start);
            }
        }
        if shard_map(entries).contains_key(start) {
            let index = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start;
            if index < position {
                assert(inserted[index].0 == start);
            } else {
                assert(inserted[index + 1].0 == start);
            }
        }
        if start == entry.0 {
            assert(inserted[position].0 == start);
        }
    }
    assert forall|start: u64| #[trigger] shard_map(inserted).contains_key(start) implies shard_map(inserted).index(
        start,
    ) == expected.index(start) by {
        let index = choose|index: int| 0 <= index < inserted.len() && #[trigger] inserted[index].0 == start;
        lemma_entry_is_held(inserted, index);
        if index < position {
            lemma_entry_is_held(entries, index);
        } else if position < index {
            lemma_entry_is_held(entries, index - 1);
        }
    }
    assert(shard_map(inserted) =~= expected);
}

proof fn lemma_start_is_not_held_beside<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    position: int,
    entry: (u64, MemoryShard<MemoryView>),
)
    requires
        is_sorted_and_apart(entries),
        0 <= position <= entries.len(),
        0 < position ==> lies_before(entries[position - 1], entry),
        position < entries.len() ==> lies_before(entry, entries[position]),
    ensures
        !shard_map(entries).contains_key(entry.0),
{
    assert forall|index: int| 0 <= index < position implies #[trigger] entries[index].0 < entry.0 by {
        if index < position - 1 {
            assert(lies_before(entries[index], entries[position - 1]));
        }
    }
    assert forall|index: int| position <= index < entries.len() implies #[trigger] entries[index].0 > entry.0 by {
        if position < index {
            assert(lies_before(entries[position], entries[index]));
        }
    }
    lemma_start_is_not_held(entries, entry.0, position);
}

proof fn lemma_remove<MemoryView: VolatileBytes>(entries: Seq<(u64, MemoryShard<MemoryView>)>, position: int)
    requires
        is_sorted_and_apart(entries),
        0 <= position < entries.len(),
    ensures
        is_sorted_and_apart(entries.remove(position)),
        shard_map(entries.remove(position)) == shard_map(entries).remove(entries[position].0),
{
    lemma_shard_map_domain(entries);
    lemma_shard_map_domain(entries.remove(position));
    let removed = entries.remove(position);
    assert forall|earlier: int, later: int| 0 <= earlier < later < removed.len() implies lies_before(
        #[trigger] removed[earlier],
        #[trigger] removed[later],
    ) by {
        if later < position {
            assert(lies_before(entries[earlier], entries[later]));
        } else if earlier < position {
            assert(lies_before(entries[earlier], entries[later + 1]));
        } else {
            assert(lies_before(entries[earlier + 1], entries[later + 1]));
        }
    }
    assert forall|index: int| 0 <= index < removed.len() implies ends_in_address_space(#[trigger] removed[index]) by {
        if index < position {
            assert(ends_in_address_space(entries[index]));
        } else {
            assert(ends_in_address_space(entries[index + 1]));
        }
    }
    let gone = entries[position].0;
    let expected = shard_map(entries).remove(gone);
    assert forall|start: u64| #[trigger] shard_map(removed).contains_key(start) <==> expected.contains_key(start) by {
        if shard_map(removed).contains_key(start) {
            let index = choose|index: int| 0 <= index < removed.len() && #[trigger] removed[index].0 == start;
            if index < position {
                assert(entries[index].0 == start);
                assert(lies_before(entries[index], entries[position]));
            } else {
                assert(entries[index + 1].0 == start);
                assert(lies_before(entries[position], entries[index + 1]));
            }
        }
        if expected.contains_key(start) {
            let index = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start;
            if index < position {
                assert(removed[index].0 == start);
            } else {
                assert(removed[index - 1].0 == start);
            }
        }
    }
    assert forall|start: u64| #[trigger] shard_map(removed).contains_key(start) implies shard_map(removed).index(
        start,
    ) == expected.index(start) by {
        let index = choose|index: int| 0 <= index < removed.len() && #[trigger] removed[index].0 == start;
        lemma_entry_is_held(removed, index);
        if index < position {
            lemma_entry_is_held(entries, index);
        } else {
            lemma_entry_is_held(entries, index + 1);
        }
    }
    assert(shard_map(removed) =~= expected);
}

proof fn lemma_update<MemoryView: VolatileBytes>(
    entries: Seq<(u64, MemoryShard<MemoryView>)>,
    position: int,
    entry: (u64, MemoryShard<MemoryView>),
)
    requires
        is_sorted_and_apart(entries),
        0 <= position < entries.len(),
        entry.0 == entries[position].0,
        entry.1.backing.spec_view_target().length <= entries[position].1.backing.spec_view_target().length,
    ensures
        is_sorted_and_apart(entries.update(position, entry)),
        shard_map(entries.update(position, entry)) == shard_map(entries).insert(entry.0, entry.1),
{
    lemma_shard_map_domain(entries);
    lemma_shard_map_domain(entries.update(position, entry));
    let updated = entries.update(position, entry);
    assert forall|earlier: int, later: int| 0 <= earlier < later < updated.len() implies lies_before(
        #[trigger] updated[earlier],
        #[trigger] updated[later],
    ) by {
        assert(lies_before(entries[earlier], entries[later]));
    }
    assert forall|index: int| 0 <= index < updated.len() implies ends_in_address_space(#[trigger] updated[index]) by {
        assert(ends_in_address_space(entries[index]));
    }
    let expected = shard_map(entries).insert(entry.0, entry.1);
    lemma_entry_is_held(entries, position);
    assert forall|start: u64| #[trigger] shard_map(updated).contains_key(start) <==> expected.contains_key(start) by {
        if shard_map(updated).contains_key(start) {
            let index = choose|index: int| 0 <= index < updated.len() && #[trigger] updated[index].0 == start;
            assert(entries[index].0 == start);
        }
        if shard_map(entries).contains_key(start) {
            let index = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == start;
            assert(updated[index].0 == start);
        }
    }
    assert forall|start: u64| #[trigger] shard_map(updated).contains_key(start) implies shard_map(updated).index(
        start,
    ) == expected.index(start) by {
        let index = choose|index: int| 0 <= index < updated.len() && #[trigger] updated[index].0 == start;
        lemma_entry_is_held(updated, index);
        if index != position {
            lemma_entry_is_held(entries, index);
        }
    }
    assert(shard_map(updated) =~= expected);
}

/// Returns whether the shard starting at `start` holds the `length` bytes from the address and allows the access.
fn allows_access<MemoryView: VolatileBytes>(
    start: u64,
    shard: &MemoryShard<MemoryView>,
    address: u64,
    length: u64,
    access: &Access,
) -> (allowed: bool)
    ensures
        allowed == wcontainers_memory_capability_table::shard_allows_access(start, *shard, address, length as nat, *access),
{
    let permitted = match access {
        Access::Read => shard.permissions.read,
        Access::Write => shard.permissions.write,
        Access::Execute => shard.permissions.execute,
    };
    let held = shard.backing.len();
    permitted && start <= address && address - start < held && length <= held - (address - start)
}

impl<MemoryView: SharedVolatileBytes + 'static> SortedShardList<MemoryView> {
    pub fn new() -> (list: Self)
        ensures
            list.state() == Map::<u64, MemoryShard<MemoryView>>::empty(),
    {
        let list = SortedShardList { sorted: SortedEntries { entries: Vec::new() } };
        assert(shard_map(list.sorted.entries@) =~= Map::<u64, MemoryShard<MemoryView>>::empty());
        list
    }
}

impl<MemoryView: VolatileBytes> SortedEntries<MemoryView> {
    #[verifier::type_invariant]
    spec fn entries_are_sorted_and_apart(self) -> bool {
        is_sorted_and_apart(self.entries@)
    }
}

impl<MemoryView: SharedVolatileBytes> SortedEntries<MemoryView> {
    // VERUS: no mutable borrow of a field of a type with a type invariant, so the list is taken out and put back.
    fn take_entries(&mut self) -> (entries: Vec<(u64, MemoryShard<MemoryView>)>)
        ensures
            entries@ == old(self).entries@,
            is_sorted_and_apart(entries@),
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut taken = SortedEntries { entries: Vec::new() };
        core::mem::swap(self, &mut taken);
        proof {
            use_type_invariant(&taken);
        }
        taken.entries
    }

    /// Finds the shard starting at `start`, or else the position a shard starting there would take.
    fn find_position(&self, start: u64) -> (found: Result<usize, usize>)
        ensures
            match found {
                Ok(index) => {
                    &&& index < self.entries@.len()
                    &&& self.entries@[index as int].0 == start
                    &&& shard_map(self.entries@).contains_key(start)
                    &&& shard_map(self.entries@).index(start) == self.entries@[index as int].1
                },
                Err(position) => {
                    &&& position <= self.entries@.len()
                    &&& !shard_map(self.entries@).contains_key(start)
                    &&& forall|index: int| 0 <= index < position ==> #[trigger] self.entries@[index].0 < start
                    &&& forall|index: int|
                        position <= index < self.entries@.len() ==> #[trigger] self.entries@[index].0 > start
                },
            },
    {
        proof {
            use_type_invariant(self);
        }
        let mut position = usize::MIN;
        while position < self.entries.len()
            invariant
                position <= self.entries@.len(),
                is_sorted_and_apart(self.entries@),
                forall|index: int| 0 <= index < position ==> #[trigger] self.entries@[index].0 < start,
            decreases self.entries@.len() - position,
        {
            let held = self.entries[position].0;
            if held == start {
                proof {
                    lemma_entry_is_held(self.entries@, position as int);
                }
                return Ok(position);
            }
            if held > start {
                proof {
                    assert forall|index: int| position < index < self.entries@.len() implies #[trigger] self.entries@[
                        index
                    ].0 > start by {
                        assert(lies_before(self.entries@[position as int], self.entries@[index]));
                    }
                    lemma_start_is_not_held(self.entries@, start, position as int);
                }
                return Err(position);
            }
            position += 1;
        }
        proof {
            lemma_start_is_not_held(self.entries@, start, position as int);
        }
        Err(position)
    }

    /// Finds the shard whose bytes contain the address.
    fn find_holder(&self, address: u64) -> (found: Option<usize>)
        ensures
            match found {
                Some(index) => index < self.entries@.len() && wcontainers_memory_capability_table::contains_address(
                    self.entries@[index as int].0,
                    self.entries@[index as int].1,
                    address,
                ),
                None => forall|index: int|
                    0 <= index < self.entries@.len() ==> !wcontainers_memory_capability_table::contains_address(
                        #[trigger] self.entries@[index].0,
                        self.entries@[index].1,
                        address,
                    ),
            },
    {
        let mut index = usize::MIN;
        while index < self.entries.len()
            invariant
                index <= self.entries@.len(),
                forall|earlier: int|
                    0 <= earlier < index ==> !wcontainers_memory_capability_table::contains_address(
                        #[trigger] self.entries@[earlier].0,
                        self.entries@[earlier].1,
                        address,
                    ),
            decreases self.entries@.len() - index,
        {
            let (start, shard) = &self.entries[index];
            if *start <= address && address - *start < shard.backing.len() {
                return Some(index);
            }
            index += 1;
        }
        None
    }

    /// Returns a view of `length` bytes of the shard at the index from `offset`, leaving the list as it was.
    fn narrow_shard(&mut self, index: usize, offset: u64, length: u64) -> (narrowed: MemoryView)
        requires
            index < old(self).entries@.len(),
            offset + length <= old(self).entries@[index as int].1.backing.spec_view_target().length,
        ensures
            final(self).entries@ == old(self).entries@,
            wcontainers_volatile_bytes::views_bytes_of(narrowed, old(self).entries@[index as int].1.backing, offset as int, length as int),
            offset == 0 && length == old(self).entries@[index as int].1.backing.spec_view_target().length
                ==> narrowed == old(self).entries@[index as int].1.backing,
    {
        let mut entries = self.take_entries();
        let narrowed = entries[index].1.backing.narrow(offset, length);
        *self = SortedEntries { entries };
        narrowed
    }

    /// Holds a shard at a start where none is held, unless it overlaps a held shard or ends past the last address.
    fn hold(&mut self, start: u64, shard: MemoryShard<MemoryView>) -> (held: Result<(), MemoryError>)
        requires
            !shard_map(old(self).entries@).contains_key(start),
        ensures
            is_sorted_and_apart(final(self).entries@),
            match held {
                Ok(()) => shard_map(final(self).entries@) == shard_map(old(self).entries@).insert(start, shard),
                Err(_) => final(self).entries@ == old(self).entries@,
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        let length = shard.backing.len();
        if (start as u128) + (length as u128) > (u64::MAX as u128) + 1 {
            return Err(MemoryError::OutOfMemory);
        }
        let position = match self.find_position(start) {
            Ok(_) => return Err(MemoryError::Overlap),
            Err(position) => position,
        };
        if position > 0 {
            let (before_start, before) = &self.entries[position - 1];
            if start - *before_start < before.backing.len() {
                return Err(MemoryError::Overlap);
            }
        }
        if position < self.entries.len() && length > self.entries[position].0 - start {
            return Err(MemoryError::Overlap);
        }
        let mut entries = self.take_entries();
        proof {
            lemma_insert(entries@, position as int, (start, shard));
        }
        entries.insert(position, (start, shard));
        *self = SortedEntries { entries };
        Ok(())
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> CapabilityTable<
    u64,
    MemoryShard<MemoryView>,
    MemoryShard<MemoryView>,
    MemoryError,
> for SortedShardList<MemoryView> {
    closed spec fn state(&self) -> Map<u64, MemoryShard<MemoryView>> {
        held_shards(self.sorted.entries@)
    }

    fn create(&mut self, identifier: u64, config: MemoryShard<MemoryView>) -> (created: Result<
        (),
        CreateError<MemoryError>,
    >) {
        proof {
            use_type_invariant(&self.sorted);
        }
        if self.sorted.find_position(identifier).is_ok() {
            return Err(CreateError::IdentifierTaken);
        }
        match self.sorted.hold(identifier, config) {
            Ok(()) => {
                assert(self.state().remove(identifier) =~= old(self).state());
                Ok(())
            },
            Err(error) => Err(CreateError::Failed(error)),
        }
    }

    fn get(&self, identifier: &u64) -> (capability: Option<&MemoryShard<MemoryView>>) {
        proof {
            use_type_invariant(&self.sorted);
        }
        match self.sorted.find_position(*identifier) {
            Ok(index) => Some(&self.sorted.entries[index].1),
            Err(_) => None,
        }
    }

    fn drop(&mut self, identifier: &u64) {
        proof {
            use_type_invariant(&self.sorted);
        }
        match self.sorted.find_position(*identifier) {
            Ok(index) => {
                let mut entries = self.sorted.take_entries();
                proof {
                    lemma_remove(entries@, index as int);
                }
                entries.remove(index);
                self.sorted = SortedEntries { entries };
            },
            Err(_) => {
                assert(old(self).state().remove(*identifier) =~= old(self).state());
            },
        }
    }

    fn duplicate_within(&mut self, identifier: &u64, new_identifier: u64) -> (duplicated: Result<
        (),
        DuplicateError<MemoryError>,
    >) {
        proof {
            use_type_invariant(&self.sorted);
        }
        let index = match self.sorted.find_position(*identifier) {
            Ok(index) => index,
            Err(_) => return Err(DuplicateError::NothingHeld),
        };
        if self.sorted.find_position(new_identifier).is_ok() {
            return Err(DuplicateError::IdentifierTaken);
        }
        let permissions = self.sorted.entries[index].1.permissions;
        let length = self.sorted.entries[index].1.backing.len();
        let duplicate = MemoryShard { backing: self.sorted.narrow_shard(index, u64::MIN, length), permissions };
        match self.sorted.hold(new_identifier, duplicate) {
            Ok(()) => Ok(()),
            Err(error) => Err(DuplicateError::Failed(error)),
        }
    }

    fn duplicate_from(&mut self, other: &mut Self, identifier: &u64, new_identifier: u64) -> (duplicated:
        Result<(), DuplicateError<MemoryError>>) {
        proof {
            use_type_invariant(&self.sorted);
            use_type_invariant(&other.sorted);
        }
        let index = match other.sorted.find_position(*identifier) {
            Ok(index) => index,
            Err(_) => return Err(DuplicateError::NothingHeld),
        };
        if self.sorted.find_position(new_identifier).is_ok() {
            return Err(DuplicateError::IdentifierTaken);
        }
        let permissions = other.sorted.entries[index].1.permissions;
        let length = other.sorted.entries[index].1.backing.len();
        let duplicate = MemoryShard { backing: other.sorted.narrow_shard(index, u64::MIN, length), permissions };
        match self.sorted.hold(new_identifier, duplicate) {
            Ok(()) => Ok(()),
            Err(error) => Err(DuplicateError::Failed(error)),
        }
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> MemoryCapabilityTable<MemoryView> for SortedShardList<MemoryView> {
    proof fn lemma_shards_are_disjoint(&self) {
        let entries = self.sorted.entries@;
        lemma_shard_map_domain(entries);
        if is_sorted_and_apart(entries) {
            let shards = shard_map(entries);
            assert forall|first: u64, second: u64|
                #![trigger shards.contains_key(first), shards.contains_key(second)]
                shards.contains_key(first) && shards.contains_key(second) && first != second implies first
                    + shards.index(first).backing.spec_view_target().length <= second || second + shards.index(
                    second,
                ).backing.spec_view_target().length <= first by {
                let one = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == first;
                let other = choose|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == second;
                lemma_entry_is_held(entries, one);
                lemma_entry_is_held(entries, other);
                if one < other {
                    assert(lies_before(entries[one], entries[other]));
                } else {
                    assert(lies_before(entries[other], entries[one]));
                }
            }
        }
    }

    proof fn lemma_reached_shards_are_held(&self) {
    }

    fn lookup(&self, address: u64) -> (found: Option<(u64, &MemoryShard<MemoryView>)>) {
        proof {
            use_type_invariant(&self.sorted);
        }
        match self.sorted.find_holder(address) {
            Some(index) => {
                proof {
                    lemma_entry_is_held(self.sorted.entries@, index as int);
                }
                let (start, shard) = &self.sorted.entries[index];
                Some((*start, shard))
            },
            None => {
                proof {
                    let entries = self.sorted.entries@;
                    let shards = shard_map(entries);
                    lemma_shard_map_domain(entries);
                    assert forall|start: u64| #[trigger] shards.contains_key(start) implies !wcontainers_memory_capability_table::contains_address(
                        start,
                        shards.index(start),
                        address,
                    ) by {
                        let index = choose|index: int|
                            0 <= index < entries.len() && #[trigger] entries[index].0 == start;
                        lemma_entry_is_held(entries, index);
                    }
                }
                None
            },
        }
    }

    fn set_permissions(&mut self, address: &u64, permissions: MemoryPermissions) -> (set: Result<
        (),
        SetPermissionsError,
    >) {
        proof {
            use_type_invariant(&self.sorted);
        }
        let index = match self.sorted.find_position(*address) {
            Ok(index) => index,
            Err(_) => return Err(SetPermissionsError::NothingHeld),
        };
        let mut entries = self.sorted.take_entries();
        let ghost before = entries@;
        entries[index].1.permissions = permissions;
        proof {
            lemma_update(before, index as int, entries@[index as int]);
            assert(entries@ == before.update(index as int, entries@[index as int]));
        }
        self.sorted = SortedEntries { entries };
        assert(self.state().remove(*address) =~= old(self).state().remove(*address));
        Ok(())
    }

    fn split(&mut self, address: &u64, offset: u64) -> (split: Result<(), SplitError>) {
        proof {
            use_type_invariant(&self.sorted);
        }
        let index = match self.sorted.find_position(*address) {
            Ok(index) => index,
            Err(_) => return Err(SplitError::NothingHeld),
        };
        proof {
            lemma_entry_is_held(self.sorted.entries@, index as int);
            assert(ends_in_address_space(self.sorted.entries@[index as int]));
        }
        let length = self.sorted.entries[index].1.backing.len();
        if offset == u64::MIN || offset >= length {
            return Err(SplitError::OutsideShard);
        }
        let permissions = self.sorted.entries[index].1.permissions;
        let first = MemoryShard { backing: self.sorted.narrow_shard(index, u64::MIN, offset), permissions };
        let second = MemoryShard { backing: self.sorted.narrow_shard(index, offset, length - offset), permissions };
        let second_start = *address + offset;
        let mut entries = self.sorted.take_entries();
        let ghost before = entries@;
        proof {
            lemma_update(before, index as int, (*address, first));
        }
        entries.set(index, (*address, first));
        let ghost updated = entries@;
        proof {
            if index + 1 < updated.len() {
                assert(lies_before(before[index as int], before[index + 1]));
            }
            assert(index < entries.len());
            lemma_insert(updated, index + 1, (second_start, second));
        }
        entries.insert(index + 1, (second_start, second));
        self.sorted = SortedEntries { entries };
        assert(self.state().remove(*address).remove(second_start) =~= old(self).state().remove(*address));
        Ok(())
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> GuestMemoryAccess<MemoryView> for SortedShardList<MemoryView> {
    type ReadOnlyBytes<'memory> = ReadOnlyShardBytes<'memory, MemoryView>;

    type WritableBytes<'memory> = WritableShardBytes<'memory, MemoryView>;

    closed spec fn shards(&self) -> Map<u64, MemoryShard<MemoryView>> {
        held_shards(self.sorted.entries@)
    }

    fn borrow_for_read(&self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        ReadOnlyShardBytes<'_, MemoryView>,
        BorrowForReadError,
    >) {
        proof {
            use_type_invariant(&self.sorted);
        }
        let index = match self.sorted.find_holder(address) {
            Some(index) => index,
            None => {
                proof {
                    lemma_access_is_refused(self.sorted.entries@, None, address, length as nat, access);
                }
                return Err(BorrowForReadError::NotAllowed);
            },
        };
        let (start, shard) = &self.sorted.entries[index];
        if !allows_access(*start, shard, address, length, &access) {
            proof {
                lemma_access_is_refused(self.sorted.entries@, Some(index as int), address, length as nat, access);
            }
            return Err(BorrowForReadError::NotAllowed);
        }
        proof {
            lemma_entry_is_held(self.sorted.entries@, index as int);
        }
        assert(self.shards().contains_key(*start));
        Ok(ReadOnlyShardBytes { part: ShardPart::new(&shard.backing, address - *start, length) })
    }

    fn borrow_for_write(&mut self, address: u64, length: u64) -> (borrowed: Result<
        WritableShardBytes<'_, MemoryView>,
        BorrowForWriteError,
    >) {
        proof {
            use_type_invariant(&self.sorted);
        }
        let index = match self.sorted.find_holder(address) {
            Some(index) => index,
            None => {
                proof {
                    lemma_access_is_refused(self.sorted.entries@, None, address, length as nat, Access::Write);
                }
                return Err(BorrowForWriteError::NotWritable);
            },
        };
        let start = self.sorted.entries[index].0;
        if !allows_access(start, &self.sorted.entries[index].1, address, length, &Access::Write) {
            proof {
                lemma_access_is_refused(self.sorted.entries@, Some(index as int), address, length as nat, Access::Write);
            }
            return Err(BorrowForWriteError::NotWritable);
        }
        proof {
            lemma_entry_is_held(self.sorted.entries@, index as int);
        }
        let narrowed = self.sorted.narrow_shard(index, address - start, length);
        Ok(WritableShardBytes { narrowed, table_borrow: PhantomData })
    }
}

impl<'memory, MemoryView: VolatileBytes> ShardPart<'memory, MemoryView> {
    #[verifier::type_invariant]
    spec fn lies_inside_backing(self) -> bool {
        self.offset + self.length <= self.backing.spec_view_target().length
    }

    fn new(backing: &'memory MemoryView, offset: u64, length: u64) -> (part: Self)
        requires
            offset + length <= backing.spec_view_target().length,
        ensures
            part.backing == backing,
            part.offset == offset,
            part.length == length,
    {
        ShardPart { backing, offset, length }
    }
}

impl<'memory, MemoryView: VolatileBytes> VolatileBytes for ReadOnlyShardBytes<'memory, MemoryView> {
    closed spec fn spec_view_target(&self) -> wcontainers_volatile_bytes::MemoryViewTarget {
        let backing = self.part.backing.spec_view_target();
        wcontainers_volatile_bytes::MemoryViewTarget {
            allocation: backing.allocation,
            start: (backing.start + self.part.offset) as nat,
            length: self.part.length,
        }
    }

    fn len(&self) -> (length: u64) {
        self.part.length
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: Option<[u8; LENGTH]>) {
        proof {
            use_type_invariant(&self.part);
        }
        if offset > self.part.length || LENGTH as u64 > self.part.length - offset {
            return None;
        }
        self.part.backing.read_array_at(self.part.offset + offset)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> (count: usize) {
        proof {
            use_type_invariant(&self.part);
        }
        if offset >= self.part.length {
            return usize::MIN;
        }
        let remaining = self.part.length - offset;
        let count = if into.len() as u64 <= remaining {
            into.len()
        } else {
            remaining as usize
        };
        let (head, _) = into.split_at_mut(count);
        self.part.backing.read_at(self.part.offset + offset, head)
    }
}

impl<'memory, MemoryView: VolatileBytesMut> VolatileBytes for WritableShardBytes<'memory, MemoryView> {
    closed spec fn spec_view_target(&self) -> wcontainers_volatile_bytes::MemoryViewTarget {
        self.narrowed.spec_view_target()
    }

    fn len(&self) -> (length: u64) {
        self.narrowed.len()
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: Option<[u8; LENGTH]>) {
        self.narrowed.read_array_at(offset)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> (count: usize) {
        self.narrowed.read_at(offset, into)
    }
}

impl<'memory, MemoryView: VolatileBytesMut> VolatileBytesMut for WritableShardBytes<'memory, MemoryView> {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> (written: bool) {
        self.narrowed.write_array_at(offset, bytes)
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> (count: usize) {
        self.narrowed.write_at(offset, bytes)
    }
}

} // verus!
