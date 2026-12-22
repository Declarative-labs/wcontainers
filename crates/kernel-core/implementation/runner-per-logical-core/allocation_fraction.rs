//! What the fraction an address space has of each allocation becomes when a memory shard comes in, is dropped or goes out, proven once.

use vstd::multiset::Multiset;
use vstd::prelude::*;
use wcontainers_address_space::DroppedMemoryShardIdentifier;
use wcontainers_memory_shard::MemoryShard;
use wcontainers_memory_write_logs::memory_allocation::MemoryAllocationIdentifier;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

broadcast use vstd::multiset::group_multiset_axioms;

/// The allocation whose ownership the memory shard's bytes have a fraction of.
pub(crate) open spec fn allocation_of(
    shard: MemoryShard<impl VolatileBytes>,
) -> MemoryAllocationIdentifier {
    shard.backing.spec_view_target().attachment.ownership.allocation.identifier
}

/// The fraction of its allocation's ownership that the memory shard's bytes have.
pub(crate) open spec fn ownership_fraction_of(shard: MemoryShard<impl VolatileBytes>) -> real {
    shard.backing.spec_view_target().attachment.ownership.ownership_fraction
}

/// Shows that the memory shards have together what one of them has plus what the others have.
pub(crate) proof fn lemma_memory_shards_with_one<Key, MemoryView: VolatileBytes>(
    shards: Multiset<(Key, MemoryShard<MemoryView>)>,
    shard: (Key, MemoryShard<MemoryView>),
    allocation: MemoryAllocationIdentifier,
)
    requires
        shards.contains(shard),
    ensures
        wcontainers_address_space::memory_shards_allocation_share(shards, allocation)
            == wcontainers_volatile_bytes::allocation_share(shard.1.backing, allocation)
            + wcontainers_address_space::memory_shards_allocation_share(
            shards.remove(shard),
            allocation,
        ),
    decreases shards.len(),
{
    let chosen = shards.choose();
    assert(shards.len() > 0);
    if chosen != shard {
        let rest = shards.remove(chosen);
        assert(rest.contains(shard));
        lemma_memory_shards_with_one(rest, shard, allocation);
        let others = shards.remove(shard);
        assert(others.contains(chosen));
        lemma_memory_shards_with_one(others, chosen, allocation);
        assert(rest.remove(shard) =~= others.remove(chosen));
    }
}

/// Shows that the pairs of a map are the pairs of the map without one key, and that key's pair.
pub(crate) proof fn lemma_pairs_with_one<Key, MemoryView: VolatileBytes>(
    shards: Map<Key, MemoryShard<MemoryView>>,
    key: Key,
    allocation: MemoryAllocationIdentifier,
)
    requires
        shards.contains_key(key),
    ensures
        wcontainers_address_space::memory_shards_allocation_share(
            Multiset::from_set(shards.kv_pairs()),
            allocation,
        ) == wcontainers_volatile_bytes::allocation_share(shards.index(key).backing, allocation)
            + wcontainers_address_space::memory_shards_allocation_share(
            Multiset::from_set(shards.remove(key).kv_pairs()),
            allocation,
        ),
{
    let pairs = Multiset::from_set(shards.kv_pairs());
    let pair = (key, shards.index(key));
    let fewer = Multiset::from_set(shards.remove(key).kv_pairs());
    assert forall|other: (Key, MemoryShard<MemoryView>)|
        shards.kv_pairs().contains(other) <==> (shards.contains_key(other.0) && shards.index(
            other.0,
        ) == other.1) by {
        shards.dom().lemma_map_contains(|k: Key| (k, shards.index(k)), other);
    }
    assert forall|other: (Key, MemoryShard<MemoryView>)|
        shards.remove(key).kv_pairs().contains(other) <==> (other.0 != key && shards.contains_key(
            other.0,
        ) && shards.index(other.0) == other.1) by {
        shards.remove(key).dom().lemma_map_contains(|k: Key| (k, shards.remove(key).index(k)), other);
    }
    assert(pairs.contains(pair));
    assert(pairs.remove(pair) =~= fewer);
    lemma_memory_shards_with_one(pairs, pair, allocation);
}

/// Shows that a memory shard that came in adds its fraction of each allocation to what the address space has.
pub(crate) proof fn lemma_allocation_fraction_after_create<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    shards_after: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    address: u64,
)
    requires
        shards_after.contains_key(address),
        shards_after.remove(address) == shards,
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
                == wcontainers_address_space::allocation_fraction(shards, dropped, allocation)
                + wcontainers_volatile_bytes::allocation_share(
                shards_after.index(address).backing,
                allocation,
            ),
{
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
            == wcontainers_address_space::allocation_fraction(shards, dropped, allocation)
            + wcontainers_volatile_bytes::allocation_share(
            shards_after.index(address).backing,
            allocation,
        ) by {
        lemma_pairs_with_one(shards_after, address, allocation);
    }
}

/// Shows that dropping a memory shard, which keeps it as a dropped memory shard, changes no fraction the address space has.
pub(crate) proof fn lemma_allocation_fraction_after_drop<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    address: u64,
    identifier: DroppedMemoryShardIdentifier,
)
    requires
        shards.contains_key(address),
        !dropped.contains_key(identifier),
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(
                shards.remove(address),
                dropped.insert(identifier, shards.index(address)),
                allocation,
            ) == wcontainers_address_space::allocation_fraction(shards, dropped, allocation),
{
    let dropped_after = dropped.insert(identifier, shards.index(address));
    assert(dropped_after.remove(identifier) =~= dropped);
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(
            shards.remove(address),
            dropped_after,
            allocation,
        ) == wcontainers_address_space::allocation_fraction(shards, dropped, allocation) by {
        lemma_pairs_with_one(shards, address, allocation);
        lemma_pairs_with_one(dropped_after, identifier, allocation);
    }
}

/// Shows that a dropped memory shard that went out removes its fraction of each allocation from what the address space has.
pub(crate) proof fn lemma_allocation_fraction_after_dropped_memory_shard_left<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    identifier: DroppedMemoryShardIdentifier,
)
    requires
        dropped.contains_key(identifier),
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(
                shards,
                dropped.remove(identifier),
                allocation,
            ) == wcontainers_address_space::allocation_fraction(shards, dropped, allocation)
                - wcontainers_volatile_bytes::allocation_share(
                dropped.index(identifier).backing,
                allocation,
            ),
{
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(
            shards,
            dropped.remove(identifier),
            allocation,
        ) == wcontainers_address_space::allocation_fraction(shards, dropped, allocation)
            - wcontainers_volatile_bytes::allocation_share(
            dropped.index(identifier).backing,
            allocation,
        ) by {
        lemma_pairs_with_one(dropped, identifier, allocation);
    }
}

/// Shows that a memory shard whose permissions changed, with the same bytes, changes no fraction the address space has.
pub(crate) proof fn lemma_allocation_fraction_after_set_permissions<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    shards_after: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    address: u64,
)
    requires
        shards.contains_key(address),
        shards_after.contains_key(address),
        shards_after.remove(address) == shards.remove(address),
        shards_after.index(address).backing == shards.index(address).backing,
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
                == wcontainers_address_space::allocation_fraction(shards, dropped, allocation),
{
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
            == wcontainers_address_space::allocation_fraction(shards, dropped, allocation) by {
        lemma_pairs_with_one(shards, address, allocation);
        lemma_pairs_with_one(shards_after, address, allocation);
    }
}

/// Shows that a memory shard split in two, whose fractions add up to its own, changes no fraction the address space has.
pub(crate) proof fn lemma_allocation_fraction_after_split<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    shards_after: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    address: u64,
    second_address: u64,
)
    requires
        shards.contains_key(address),
        address != second_address,
        shards_after.contains_key(address),
        shards_after.contains_key(second_address),
        shards_after.remove(address).remove(second_address) == shards.remove(address),
        allocation_of(shards_after.index(address)) == allocation_of(shards.index(address)),
        allocation_of(shards_after.index(second_address)) == allocation_of(shards.index(address)),
        ownership_fraction_of(shards_after.index(address))
            + ownership_fraction_of(shards_after.index(second_address))
            == ownership_fraction_of(shards.index(address)),
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
                == wcontainers_address_space::allocation_fraction(shards, dropped, allocation),
{
    let first_removed = shards_after.remove(address);
    assert(first_removed.contains_key(second_address));
    assert(first_removed.index(second_address) == shards_after.index(second_address));
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
            == wcontainers_address_space::allocation_fraction(shards, dropped, allocation) by {
        lemma_pairs_with_one(shards, address, allocation);
        lemma_pairs_with_one(shards_after, address, allocation);
        lemma_pairs_with_one(first_removed, second_address, allocation);
    }
}

/// Shows that a memory shard duplicated within the address space, into two whose fractions add up to its own, changes no fraction.
pub(crate) proof fn lemma_allocation_fraction_after_duplicate_within<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    shards_after: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    address: u64,
    new_address: u64,
)
    requires
        shards.contains_key(address),
        !shards.contains_key(new_address),
        shards_after == shards.insert(address, shards_after.index(address)).insert(
            new_address,
            shards_after.index(new_address),
        ),
        allocation_of(shards_after.index(address)) == allocation_of(shards.index(address)),
        allocation_of(shards_after.index(new_address)) == allocation_of(shards.index(address)),
        ownership_fraction_of(shards_after.index(address))
            + ownership_fraction_of(shards_after.index(new_address))
            == ownership_fraction_of(shards.index(address)),
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
                == wcontainers_address_space::allocation_fraction(shards, dropped, allocation),
{
    assert(shards_after.remove(address).remove(new_address) =~= shards.remove(address));
    lemma_allocation_fraction_after_split(shards, shards_after, dropped, address, new_address);
}

/// Shows that a memory shard copied into another address space removes the copy's fraction from this address space.
pub(crate) proof fn lemma_allocation_fraction_after_duplicate_from<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    shards_after: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    address: u64,
    copy: MemoryShard<MemoryView>,
)
    requires
        shards.contains_key(address),
        shards_after == shards.insert(address, shards_after.index(address)),
        allocation_of(shards_after.index(address)) == allocation_of(shards.index(address)),
        allocation_of(copy) == allocation_of(shards.index(address)),
        ownership_fraction_of(shards_after.index(address))
            + ownership_fraction_of(copy) == ownership_fraction_of(shards.index(address)),
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
                == wcontainers_address_space::allocation_fraction(shards, dropped, allocation)
                - wcontainers_volatile_bytes::allocation_share(copy.backing, allocation),
{
    assert(shards_after.remove(address) =~= shards.remove(address));
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(shards_after, dropped, allocation)
            == wcontainers_address_space::allocation_fraction(shards, dropped, allocation)
            - wcontainers_volatile_bytes::allocation_share(copy.backing, allocation) by {
        lemma_pairs_with_one(shards, address, allocation);
        lemma_pairs_with_one(shards_after, address, allocation);
    }
}

/// Shows that a change that kept a memory shard at every address it had dropped none, so the dropped memory shards and the account are as before.
pub(crate) proof fn lemma_change_keeping_every_address<
    Memory: wcontainers_memory::Memory,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(before: Space, after: Space)
    requires
        before.ensures_on_change(&after),
        forall|address: u64| #[trigger]
            before.state().contains_key(address) ==> after.state().contains_key(address),
    ensures
        after.dropped_memory_shards() == before.dropped_memory_shards(),
        after.account() == before.account(),
        after.capability() == before.capability(),
{
    before.lemma_ensures_on_change(&after);
    let gone = before.state().dom().filter(|address: u64| !after.state().contains_key(address));
    assert(gone =~= Set::<u64>::empty());
    let added = Map::new(
        gone.map(
            |address: u64|
                DroppedMemoryShardIdentifier { address, drop_epoch: before.next_drop_epoch() },
        ),
        |dropped: DroppedMemoryShardIdentifier| before.state().index(dropped.address),
    );
    assert forall|dropped: DroppedMemoryShardIdentifier| !added.contains_key(dropped) by {
        if gone.map(
            |address: u64|
                DroppedMemoryShardIdentifier { address, drop_epoch: before.next_drop_epoch() },
        ).contains(dropped) {
            let address = choose|address: u64| #[trigger]
                gone.contains(address) && DroppedMemoryShardIdentifier {
                    address,
                    drop_epoch: before.next_drop_epoch(),
                } == dropped;
            assert(gone.contains(address));
        }
    }
    assert(before.dropped_memory_shards().union_prefer_right(added)
        =~= before.dropped_memory_shards());
}

/// Shows that memory shards under no key have no fraction of any allocation.
pub(crate) proof fn lemma_fraction_of_no_memory_shard<Key, MemoryView: VolatileBytes>(
    shards: Map<Key, MemoryShard<MemoryView>>,
    allocation: MemoryAllocationIdentifier,
)
    requires
        forall|key: Key| !shards.contains_key(key),
    ensures
        wcontainers_address_space::memory_shards_allocation_share(
            Multiset::from_set(shards.kv_pairs()),
            allocation,
        ) == 0real,
{
    assert forall|other: (Key, MemoryShard<MemoryView>)| !shards.kv_pairs().contains(other) by {
        shards.dom().lemma_map_contains(|k: Key| (k, shards.index(k)), other);
    }
    assert(Multiset::from_set(shards.kv_pairs()) =~= Multiset::empty());
}

/// Shows that an address space with no memory shard and no dropped memory shard has no fraction of any allocation.
pub(crate) proof fn lemma_allocation_fraction_of_nothing<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
)
    requires
        forall|address: u64| !shards.contains_key(address),
        forall|identifier: DroppedMemoryShardIdentifier| !dropped.contains_key(identifier),
    ensures
        forall|allocation: MemoryAllocationIdentifier| #[trigger]
            wcontainers_address_space::allocation_fraction(shards, dropped, allocation) == 0real,
{
    assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
        wcontainers_address_space::allocation_fraction(shards, dropped, allocation) == 0real by {
        lemma_fraction_of_no_memory_shard(shards, allocation);
        lemma_fraction_of_no_memory_shard(dropped, allocation);
    }
}

} // verus!
