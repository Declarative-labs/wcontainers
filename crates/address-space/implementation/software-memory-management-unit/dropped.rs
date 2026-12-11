//! The memory shards an address space dropped and keeps until they are taken, each under its address and the drop epoch of the
//! change that dropped it, and the drop epoch the next change gives.
//!
//! The list rises in drop epoch, so the next drop epoch is one past the newest one held, in one step, until the epochs pass the
//! largest `u64`; after that it is the first epoch no shard holds, found by walking the list from the newest shard, or from the
//! oldest after a wrap.
use crate::entries::*;
use alloc::vec::Vec;
use vstd::prelude::*;
use wcontainers_address_space::DroppedMemoryShardIdentifier;
use wcontainers_memory_shard::MemoryShard;

verus! {

broadcast use Set::lemma_map_contains;

/// Whether the entries' drop epochs rise strictly along the list.
pub open spec fn epochs_rise<X>(entries: Seq<(DroppedMemoryShardIdentifier, X)>) -> bool {
    forall|first: int, second: int|
        0 <= first < second < entries.len() ==> #[trigger] entries[first].0.drop_epoch
            < #[trigger] entries[second].0.drop_epoch
}

/// Whether no entry carries the drop epoch.
pub open spec fn epoch_is_free<X>(
    entries: Seq<(DroppedMemoryShardIdentifier, X)>,
    epoch: u64,
) -> bool {
    forall|index: int|
        0 <= index < entries.len() ==> #[trigger] entries[index].0.drop_epoch != epoch
}

/// The memory shards a change dropped, each under its address and the change's drop epoch: those of the old state whose address
/// the new one holds nothing at.
pub open spec fn dropped_by<V>(
    before: Map<u64, MemoryShard<V>>,
    after: Map<u64, MemoryShard<V>>,
    drop_epoch: u64,
) -> Map<DroppedMemoryShardIdentifier, MemoryShard<V>> {
    Map::new(
        before.dom().filter(|address: u64| !after.contains_key(address)).map(
            |address: u64| DroppedMemoryShardIdentifier { address, drop_epoch },
        ),
        |dropped: DroppedMemoryShardIdentifier| before.index(dropped.address),
    )
}

/// A change that keeps every address drops nothing.
pub proof fn lemma_keeping_every_address_drops_nothing<V>(
    before: Map<u64, MemoryShard<V>>,
    after: Map<u64, MemoryShard<V>>,
    drop_epoch: u64,
)
    requires
        before.dom().subset_of(after.dom()),
    ensures
        dropped_by(before, after, drop_epoch) == Map::<
            DroppedMemoryShardIdentifier,
            MemoryShard<V>,
        >::empty(),
{
    assert(before.dom().filter(|address: u64| !after.contains_key(address)) =~= Set::<
        u64,
    >::empty());
    assert(dropped_by(before, after, drop_epoch) =~= Map::<
        DroppedMemoryShardIdentifier,
        MemoryShard<V>,
    >::empty());
}

/// Removing one address drops exactly the shard there, under the change's drop epoch.
pub proof fn lemma_removing_drops_it<V>(
    before: Map<u64, MemoryShard<V>>,
    start: u64,
    drop_epoch: u64,
)
    requires
        before.contains_key(start),
    ensures
        dropped_by(before, before.remove(start), drop_epoch) == Map::<
            DroppedMemoryShardIdentifier,
            MemoryShard<V>,
        >::empty().insert(
            DroppedMemoryShardIdentifier { address: start, drop_epoch },
            before[start],
        ),
{
    let after = before.remove(start);
    let gone = before.dom().filter(|address: u64| !after.contains_key(address));
    assert(gone =~= set![start]);
    let named = DroppedMemoryShardIdentifier { address: start, drop_epoch };
    assert(gone.map(|address: u64| DroppedMemoryShardIdentifier { address, drop_epoch })
        =~= set![
        named,
    ]) by {
        assert(gone.contains(start));
    }
    assert(dropped_by(before, after, drop_epoch) =~= Map::<
        DroppedMemoryShardIdentifier,
        MemoryShard<V>,
    >::empty().insert(named, before[start]));
}

/// The dropped memory shards of an address space and the drop epoch its next change gives.
#[verifier::reject_recursive_types(V)]
pub struct DroppedMemoryShards<V> {
    entries: Vec<(DroppedMemoryShardIdentifier, MemoryShard<V>)>,
    next_drop_epoch: u64,
}

/// Finds the first place whose drop epoch is not below `epoch`, in a list that rises in drop epoch.
fn first_not_below<X>(entries: &[(DroppedMemoryShardIdentifier, X)], epoch: u64) -> (position:
    usize)
    requires
        epochs_rise(entries@),
    ensures
        position <= entries@.len(),
        forall|index: int|
            0 <= index < position ==> #[trigger] entries@[index].0.drop_epoch < epoch,
        forall|index: int|
            position <= index < entries@.len() ==> #[trigger] entries@[index].0.drop_epoch >= epoch,
{
    let mut low: usize = 0;
    let mut high: usize = entries.len();
    while low < high
        invariant
            low <= high <= entries@.len(),
            epochs_rise(entries@),
            forall|index: int| 0 <= index < low ==> #[trigger] entries@[index].0.drop_epoch < epoch,
            forall|index: int|
                high <= index < entries@.len() ==> #[trigger] entries@[index].0.drop_epoch >= epoch,
        decreases high - low,
    {
        let middle = low + (high - low) / 2;
        if entries[middle].0.drop_epoch < epoch {
            proof {
                assert forall|index: int|
                    0 <= index <= middle implies #[trigger] entries@[index].0.drop_epoch
                    < epoch by {
                    if index < middle {
                        assert(entries@[index].0.drop_epoch < entries@[middle as int].0.drop_epoch);
                    }
                }
            }
            low = middle + 1;
        } else {
            proof {
                assert forall|index: int|
                    middle <= index < entries@.len() implies #[trigger] entries@[index].0.drop_epoch
                    >= epoch by {
                    if index > middle {
                        assert(entries@[middle as int].0.drop_epoch < entries@[index].0.drop_epoch);
                    }
                }
            }
            high = middle;
        }
    }
    low
}

/// Finds a drop epoch no entry holds: one past the entry at `position` when the entries after it do not hold it, walking past
/// those that do; and when that walk passes the largest `u64`, the first epoch from zero that no entry holds.
fn free_epoch_from<X>(entries: &[(DroppedMemoryShardIdentifier, X)], position: usize) -> (epoch:
    u64)
    requires
        epochs_rise(entries@),
        position < entries@.len(),
    ensures
        epoch_is_free(entries@, epoch),
{
    let mut candidate = entries[position].0.drop_epoch;
    let mut index = position + 1;
    let mut passed_the_largest = candidate == u64::MAX;
    if !passed_the_largest {
        candidate += 1;
    }
    while !passed_the_largest && index < entries.len() && entries[index].0.drop_epoch == candidate
        invariant
            epochs_rise(entries@),
            position < index <= entries@.len(),
            !passed_the_largest ==> entries@[index - 1].0.drop_epoch + 1 == candidate,
            passed_the_largest ==> entries@[index - 1].0.drop_epoch == u64::MAX,
        decreases entries@.len() - index,
    {
        if candidate == u64::MAX {
            passed_the_largest = true;
        } else {
            candidate += 1;
        }
        index += 1;
    }
    if !passed_the_largest {
        proof {
            assert forall|other: int|
                0 <= other < entries@.len() implies #[trigger] entries@[other].0.drop_epoch
                != candidate by {
                if other < index - 1 {
                    assert(entries@[other].0.drop_epoch < entries@[index - 1].0.drop_epoch);
                } else if other > index {
                    assert(entries@[index as int].0.drop_epoch < entries@[other].0.drop_epoch);
                    assert(entries@[index - 1].0.drop_epoch < entries@[index as int].0.drop_epoch);
                } else if other == index {
                    assert(entries@[index - 1].0.drop_epoch < entries@[index as int].0.drop_epoch);
                }
            }
        }
        return candidate;
    }
    // Every epoch from the entry's up to the largest is held, so the walk starts over from zero, over the oldest entries.

    let mut from_zero: u64 = 0;
    let mut low: usize = 0;
    while low < entries.len() && entries[low].0.drop_epoch == from_zero
        invariant
            epochs_rise(entries@),
            low <= entries@.len(),
            from_zero == low as u64,
            low as int == from_zero as int,
            forall|earlier: int|
                0 <= earlier < low ==> #[trigger] entries@[earlier].0.drop_epoch == earlier,
        decreases entries@.len() - low,
    {
        proof {
            assert(entries@[low as int].0.drop_epoch == from_zero);
        }
        from_zero += 1;
        low += 1;
    }
    proof {
        assert forall|other: int|
            0 <= other < entries@.len() implies #[trigger] entries@[other].0.drop_epoch
            != from_zero by {
            if other < low {
                assert(entries@[other].0.drop_epoch == other);
            } else if other > low {
                assert(entries@[low as int].0.drop_epoch < entries@[other].0.drop_epoch);
                if low > 0 {
                    assert(entries@[low - 1].0.drop_epoch < entries@[low as int].0.drop_epoch);
                }
            } else if low > 0 {
                assert(entries@[low - 1].0.drop_epoch < entries@[low as int].0.drop_epoch);
            }
        }
    }
    from_zero
}

/// Entries that rise in drop epoch have unique identifiers.
proof fn lemma_rising_keys_are_unique<X>(entries: Seq<(DroppedMemoryShardIdentifier, X)>)
    requires
        epochs_rise(entries),
    ensures
        keys_unique(entries),
{
    assert forall|first: int, second: int|
        0 <= first < entries.len() && 0 <= second < entries.len() && first
            != second implies #[trigger] entries[first].0 != #[trigger] entries[second].0 by {
        if first < second {
            assert(entries[first].0.drop_epoch < entries[second].0.drop_epoch);
        } else {
            assert(entries[second].0.drop_epoch < entries[first].0.drop_epoch);
        }
    }
}

/// A list whose entries do not hold an epoch holds no identifier of that epoch.
proof fn lemma_free_epoch_names_nothing<X>(
    entries: Seq<(DroppedMemoryShardIdentifier, X)>,
    identifier: DroppedMemoryShardIdentifier,
)
    requires
        epoch_is_free(entries, identifier.drop_epoch),
    ensures
        !view_of(entries).contains_key(identifier),
{
    lemma_view_contains(entries, identifier);
}

impl<V> DroppedMemoryShards<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& epochs_rise(self.entries@)
        &&& epoch_is_free(self.entries@, self.next_drop_epoch)
    }

    // VERUS: a lemma on `&self` cannot use the type invariant, so the view leaves out any shard under the next drop epoch, which
    // the list never holds.
    /// The dropped memory shards, each under what identifies it.
    pub closed spec fn view(self) -> Map<DroppedMemoryShardIdentifier, MemoryShard<V>> {
        Map::new(
            view_of(self.entries@).dom().filter(
                |identifier: DroppedMemoryShardIdentifier|
                    identifier.drop_epoch != self.next_drop_epoch,
            ),
            |identifier: DroppedMemoryShardIdentifier| view_of(self.entries@)[identifier],
        )
    }

    /// The drop epoch the next change that drops a shard keeps it under.
    pub closed spec fn next(self) -> u64 {
        self.next_drop_epoch
    }

    /// No dropped memory shard is kept under the next drop epoch.
    pub proof fn lemma_next_is_free(self)
        ensures
            forall|identifier: DroppedMemoryShardIdentifier| #[trigger]
                self.view().contains_key(identifier) ==> identifier.drop_epoch != self.next(),
    {
    }

    /// The view is the list read as a map.
    proof fn lemma_view_is_list(self)
        requires
            self.is_well_formed(),
        ensures
            self.view() == view_of(self.entries@),
            keys_unique(self.entries@),
    {
        lemma_rising_keys_are_unique(self.entries@);
        assert forall|identifier: DroppedMemoryShardIdentifier| #[trigger]
            view_of(self.entries@).contains_key(identifier) implies identifier.drop_epoch
            != self.next_drop_epoch by {
            lemma_view_contains(self.entries@, identifier);
        }
        assert(self.view() =~= view_of(self.entries@));
    }

    /// Makes the list empty, with the next drop epoch zero.
    pub fn empty() -> (made: Self)
        ensures
            made.view() == Map::<DroppedMemoryShardIdentifier, MemoryShard<V>>::empty(),
    {
        let made = DroppedMemoryShards { entries: Vec::new(), next_drop_epoch: 0 };
        proof {
            assert(made.view() =~= Map::<DroppedMemoryShardIdentifier, MemoryShard<V>>::empty());
        }
        made
    }

    /// Reads the drop epoch the next change that drops a shard keeps it under.
    pub fn next_drop_epoch(&self) -> (epoch: u64)
        ensures
            epoch == self.next(),
    {
        self.next_drop_epoch
    }

    /// Keeps a dropped shard under its address and the next drop epoch, and moves the next drop epoch to one no shard holds.
    pub fn keep(&mut self, address: u64, shard: MemoryShard<V>)
        ensures
            final(self).view() == old(self).view().insert(
                DroppedMemoryShardIdentifier { address, drop_epoch: old(self).next() },
                shard,
            ),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_view_is_list();
        }
        let epoch = self.next_drop_epoch;
        let identifier = DroppedMemoryShardIdentifier { address, drop_epoch: epoch };
        let ghost before = self.entries@;
        let length = self.entries.len();
        // Before any wrap, the next drop epoch is past every one held, so the shard goes at the end.
        let position = if length == 0 || self.entries[length - 1].0.drop_epoch < epoch {
            proof {
                assert forall|index: int|
                    0 <= index < length implies #[trigger] before[index].0.drop_epoch < epoch by {
                    if index < length - 1 {
                        assert(before[index].0.drop_epoch < before[length - 1].0.drop_epoch);
                    }
                }
            }
            length
        } else {
            first_not_below(&self.entries, epoch)
        };
        let mut emptied = Self::empty();
        core::mem::swap(self, &mut emptied);
        proof {
            use_type_invariant(&emptied);
        }
        let DroppedMemoryShards { mut entries, next_drop_epoch: _ } = emptied;
        entries.insert(position, (identifier, shard));
        let ghost inserted = entries@;
        proof {
            assert(inserted == before.insert(position as int, (identifier, shard)));
            assert(epochs_rise(inserted)) by {
                assert forall|first: int, second: int|
                    0 <= first < second
                        < inserted.len() implies #[trigger] inserted[first].0.drop_epoch
                    < #[trigger] inserted[second].0.drop_epoch by {
                    let a = if first < position {
                        first
                    } else {
                        first - 1
                    };
                    let b = if second < position {
                        second
                    } else {
                        second - 1
                    };
                    if first != position {
                        assert(inserted[first] == before[a]);
                    }
                    if second != position {
                        assert(inserted[second] == before[b]);
                    }
                    if first != position && second != position && a < b {
                        assert(before[a].0.drop_epoch < before[b].0.drop_epoch);
                    }
                    if second != position && second > position {
                        assert(before[b].0.drop_epoch != epoch);
                    }
                }
            }
            lemma_free_epoch_names_nothing(before, identifier);
            lemma_view_insert(before, position as int, (identifier, shard));
        }
        let next = free_epoch_from(&entries, position);
        *self = DroppedMemoryShards { entries, next_drop_epoch: next };
        proof {
            use_type_invariant(&*self);
            self.lemma_view_is_list();
        }
    }

    /// Takes the shard kept under the identifier out, or none when no shard is kept under it.
    pub fn take(&mut self, identifier: DroppedMemoryShardIdentifier) -> (taken: Option<
        MemoryShard<V>,
    >)
        ensures
            final(self).next() == old(self).next(),
            match taken {
                Some(dropped) => {
                    &&& old(self).view().contains_key(identifier)
                    &&& old(self).view().index(identifier) == dropped
                    &&& final(self).view() == old(self).view().remove(identifier)
                },
                None => {
                    &&& !old(self).view().contains_key(identifier)
                    &&& final(self).view() == old(self).view()
                },
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_view_is_list();
        }
        let ghost before = self.entries@;
        let position = first_not_below(&self.entries, identifier.drop_epoch);
        if position == self.entries.len() || self.entries[position].0.drop_epoch
            != identifier.drop_epoch || self.entries[position].0.address != identifier.address {
            proof {
                lemma_view_contains(before, identifier);
                if view_of(before).contains_key(identifier) {
                    let index = choose|index: int|
                        0 <= index < before.len() && #[trigger] before[index].0 == identifier;
                    if index < position {
                        assert(before[index].0.drop_epoch < identifier.drop_epoch);
                    } else if index > position {
                        assert(before[position as int].0.drop_epoch < before[index].0.drop_epoch);
                    }
                }
            }
            return None;
        }
        proof {
            assert(before[position as int].0 == identifier);
            lemma_view_index(before, position as int);
            lemma_view_remove(before, position as int);
        }
        let next_drop_epoch = self.next_drop_epoch;
        let mut emptied = Self::empty();
        core::mem::swap(self, &mut emptied);
        proof {
            use_type_invariant(&emptied);
        }
        let DroppedMemoryShards { mut entries, next_drop_epoch: _ } = emptied;
        let (_, shard) = entries.remove(position);
        proof {
            assert(entries@ == before.remove(position as int));
            assert(epochs_rise(entries@)) by {
                assert forall|first: int, second: int|
                    0 <= first < second
                        < entries@.len() implies #[trigger] entries@[first].0.drop_epoch
                    < #[trigger] entries@[second].0.drop_epoch by {
                    let a = if first < position {
                        first
                    } else {
                        first + 1
                    };
                    let b = if second < position {
                        second
                    } else {
                        second + 1
                    };
                    assert(entries@[first] == before[a]);
                    assert(entries@[second] == before[b]);
                }
            }
            assert(epoch_is_free(entries@, next_drop_epoch)) by {
                assert forall|index: int|
                    0 <= index < entries@.len() implies #[trigger] entries@[index].0.drop_epoch
                    != next_drop_epoch by {
                    let a = if index < position {
                        index
                    } else {
                        index + 1
                    };
                    assert(entries@[index] == before[a]);
                }
            }
        }
        *self = DroppedMemoryShards { entries, next_drop_epoch };
        proof {
            use_type_invariant(&*self);
            self.lemma_view_is_list();
        }
        Some(shard)
    }
}

} // verus!
