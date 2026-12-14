#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_capability_table::{CapabilityConfig, CapabilityTable};
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_partial_eq::InfalliblePartialEq;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_shard::{MemoryPermissions, MemoryShard};
#[allow(
    unused_imports,
    reason = "only specifications use it, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// A capability to act within one address space, which refers to the address space and is not the address space itself.
pub trait AddressSpaceCapability: Sized + CapabilityConfig<
    Self,
> + MachineOwned + InfallibleClone + InfalliblePartialEq {
    /// How many addresses the address space covers, from zero.
    spec fn length(&self) -> u64;

    fn len(&self) -> (length: u64)
        ensures
            length == self.length(),
        no_unwind
    ;

    fn is_empty(&self) -> (empty: bool)
        ensures
            empty == (self.length() == 0),
        no_unwind
    {
        self.len() == u64::MIN
    }

    broadcast proof fn lemma_eq_on_one_machine(&self, other: &Self)
        requires
            self.machine() == other.machine(),
        ensures
            #[trigger] self.eq_spec(other) == (*self == *other),
    ;
}

/// A table of memory shards under the addresses they start at, which the cores that joined it read through.
#[allow(
    reviewable::explicit_shared_error::MemoryError,
    reason = "create, duplicate_within and duplicate_from are each a placement of a memory shard at an address, which fails in the same three ways whichever of them asks"
)]
#[allow(
    reviewable::explicit_shared_error::OutOfMemory,
    reason = "new, set_permissions and split each fail only when no memory is left, so none has a case of its own to report"
)]
pub trait AddressSpace<Memory: wcontainers_memory::Memory>: MachineOwned + CapabilityTable<
    u64,
    MemoryShard<Memory::View>,
    MemoryShard<Memory::View>,
    OutOfMemory,
    MemoryError,
    MemoryError,
    MemoryError,
    Config = Memory,
> {
    /// A type that refers to this address space, as a capability that can be placed in some separate capability table.
    type AddressSpaceCapability: AddressSpaceCapability;

    spec fn capability(&self) -> Self::AddressSpaceCapability;

    /// Each joined core's row: the old memory shards, or parts of them, that a change took out since the core last invalidated them, which it may still use.
    spec fn presumed_translation_lookaside_buffers(&self) -> Map<
        CoreIndex,
        PlacedMemoryShards<Memory::View>,
    >;

    /// The memory shards that have been dereferenced but have not been deallocated yet, each under what identifies it.
    spec fn dropped_memory_shards(&self) -> Map<
        DroppedMemoryShardIdentifier,
        MemoryShard<Memory::View>,
    >;

    /// The drop epoch that a memory shard dropped by the next change is kept under.
    spec fn next_drop_epoch(&self) -> u64;

    proof fn lemma_ensures_on_change(&self, after: &Self)
        requires
            self.ensures_on_change(after),
        ensures
            after.capability() == self.capability(),
            keeps_presumed_translation_lookaside_buffers(
                self.state(),
                self.presumed_translation_lookaside_buffers(),
                after.state(),
                after.presumed_translation_lookaside_buffers(),
            ),
            after.dropped_memory_shards() == self.dropped_memory_shards().union_prefer_right(
                Map::new(
                    self.state().dom().filter(
                        |address: u64| !after.state().contains_key(address),
                    ).map(
                        |address: u64|
                            DroppedMemoryShardIdentifier {
                                address,
                                drop_epoch: self.next_drop_epoch(),
                            },
                    ),
                    |dropped: DroppedMemoryShardIdentifier| self.state().index(dropped.address),
                ),
            ),
    ;

    proof fn lemma_ensures_on_new(&self, memory: &Memory)
        requires
            self.ensures_on_new(memory),
        ensures
            self.machine() == memory.machine(),
            self.presumed_translation_lookaside_buffers() == Map::<
                CoreIndex,
                PlacedMemoryShards<Memory::View>,
            >::empty(),
            self.dropped_memory_shards() == Map::<
                DroppedMemoryShardIdentifier,
                MemoryShard<Memory::View>,
            >::empty(),
    ;

    proof fn lemma_ensures_on_duplicate(
        shard: MemoryShard<Memory::View>,
        kept: MemoryShard<Memory::View>,
        copy: MemoryShard<Memory::View>,
    )
        requires
            Self::ensures_on_duplicate(shard, kept, copy),
        ensures
            wcontainers_volatile_bytes::views_bytes_of(
                kept.backing,
                shard.backing,
                0,
                shard.backing.spec_view_target().length as int,
            ),
            wcontainers_volatile_bytes::views_bytes_of(
                copy.backing,
                shard.backing,
                0,
                shard.backing.spec_view_target().length as int,
            ),
            kept.backing.spec_view_target().ownership.frac()
                + copy.backing.spec_view_target().ownership.frac()
                == shard.backing.spec_view_target().ownership.frac(),
            kept.permissions == shard.permissions,
            copy.permissions == shard.permissions,
    ;

    broadcast proof fn lemma_always_true(&self)
        ensures
            shards_are_disjoint(#[trigger] self.state()),
            memory_shards_lie_within(self.state(), self.capability().length()),
            self.capability().machine() == self.machine(),
            forall|start: u64, shard: MemoryShard<Memory::View>| #[trigger]
                self.create_requirements(start, shard) == {
                    &&& shard.backing.spec_view_target().ownership@.machine == self.machine()
                    &&& start + shard.backing.spec_view_target().length
                        <= self.capability().length()
                },
            forall|start: u64, shard: MemoryShard<Memory::View>, failure: MemoryError|
                #![trigger self.create_failure_is_applicable(start, shard, failure)]
                #![trigger self.duplicate_within_failure_is_applicable(start, shard, failure)]
                #![trigger self.duplicate_from_failure_is_applicable(start, shard, failure)]
                self.create_failure_is_applicable(start, shard, failure)
                    || self.duplicate_within_failure_is_applicable(start, shard, failure)
                    || self.duplicate_from_failure_is_applicable(start, shard, failure)
                    ==> placement_failure_is_applicable(
                    self.state(),
                    self.capability().length(),
                    start,
                    shard,
                    failure,
                ),
            forall|other: &Self| #[trigger]
                self.duplicate_from_requirements(other) == (other.machine() == self.machine()),
            forall|dropped: DroppedMemoryShardIdentifier| #[trigger]
                self.dropped_memory_shards().contains_key(dropped) ==> dropped.drop_epoch
                    != self.next_drop_epoch(),
    ;

    /// A capability that places an address space in a task's memory capabilities describes only itself.
    proof fn lemma_capability_describes_itself(
        config: Self::AddressSpaceCapability,
        capability: Self::AddressSpaceCapability,
    )
        ensures
            config.describes(capability) == (config == capability),
    ;

    fn as_capability(&self) -> (capability: &Self::AddressSpaceCapability)
        ensures
            *capability == self.capability(),
        no_unwind
    ;

    /// Looks up the shard that contains an address, with the address the shard starts at.
    fn lookup(&self, address: u64) -> (found: Option<(u64, &MemoryShard<Memory::View>)>)
        ensures
            ({
                let shards = self.state();
                match found {
                    Some((start, shard)) => {
                        &&& shards.contains_key(start)
                        &&& *shard == shards.index(start)
                        &&& contains_address(start, *shard, address)
                    },
                    None => forall|start: u64| #[trigger]
                        shards.contains_key(start) ==> !contains_address(
                            start,
                            shards.index(start),
                            address,
                        ),
                }
            }),
        no_unwind
    ;

    fn set_permissions(&mut self, address: &u64, permissions: MemoryPermissions) -> (set: Result<
        (),
        OutOfMemory,
    >)
        requires
            old(self).state().contains_key(*address),
        ensures
            old(self).ensures_on_change(final(self)),
            ({
                let before = old(self).state();
                let after = final(self).state();
                match set {
                    Ok(_) => {
                        let shard = before.index(*address);
                        let changed = after.index(*address);

                        &&& after.contains_key(*address)
                        &&& after.remove(*address) == before.remove(*address)
                        &&& changed.backing == shard.backing
                        &&& changed.permissions == permissions
                    },
                    Err(_) => after == before,
                }
            }),
        no_unwind
    ;

    /// Splits a shard `offset` bytes in, into two views of its allocation with its permissions.
    fn split(&mut self, address: &u64, offset: u64) -> (split: Result<(), OutOfMemory>)
        requires
            old(self).state().contains_key(*address),
            0 < offset < old(self).state().index(*address).backing.spec_view_target().length,
        ensures
            old(self).ensures_on_change(final(self)),
            ({
                let before = old(self).state();
                let after = final(self).state();
                match split {
                    Ok(_) => {
                        let shard = before.index(*address);
                        let second_address = (*address + offset) as u64;
                        let first = after.index(*address);
                        let second = after.index(second_address);

                        &&& after.contains_key(*address)
                        &&& after.contains_key(second_address)
                        &&& after.remove(*address).remove(second_address) == before.remove(*address)
                        &&& wcontainers_volatile_bytes::views_bytes_of(
                            first.backing,
                            shard.backing,
                            0,
                            offset as int,
                        )
                        &&& wcontainers_volatile_bytes::views_bytes_of(
                            second.backing,
                            shard.backing,
                            offset as int,
                            shard.backing.spec_view_target().length - offset,
                        )
                        &&& first.permissions == shard.permissions
                        &&& second.permissions == shard.permissions
                        &&& first.backing.spec_view_target().ownership.frac()
                            + second.backing.spec_view_target().ownership.frac()
                            == shard.backing.spec_view_target().ownership.frac()
                    },
                    Err(_) => after == before,
                }
            }),
        no_unwind
    ;

    /// Reads the drop epoch that a memory shard dropped by the next change is kept under.
    fn read_next_drop_epoch(&self) -> (drop_epoch: u64)
        ensures
            drop_epoch == self.next_drop_epoch(),
        no_unwind
    ;

    fn take_dropped_memory_shard(&mut self, identifier: DroppedMemoryShardIdentifier) -> (taken:
        Option<MemoryShard<Memory::View>>)
        requires
            rows_hold_no_dropped_address(
                old(self).presumed_translation_lookaside_buffers(),
                old(self).dropped_memory_shards(),
            ),
        ensures
            final(self).state() == old(self).state(),
            final(self).capability() == old(self).capability(),
            final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers(),
            match taken {
                Some(dropped) => {
                    &&& old(self).dropped_memory_shards().index(identifier) == dropped
                    &&& final(self).dropped_memory_shards() == old(
                        self,
                    ).dropped_memory_shards().remove(identifier)
                },
                None => {
                    &&& !old(self).dropped_memory_shards().contains_key(identifier)
                    &&& final(self).dropped_memory_shards() == old(self).dropped_memory_shards()
                },
            },
        no_unwind
    ;

    /// Checks whether a core may still use an old memory shard within the ranges; false means it cannot, true promises nothing.
    fn check_presumed_translation_lookaside_buffer_overlap(
        &self,
        core_index: u64,
        ranges: &[AddressRange],
    ) -> (may_overlap: bool)
        ensures
            !may_overlap && self.presumed_translation_lookaside_buffers().contains_key(
                core_index as CoreIndex,
            ) ==> memory_shards_are_outside_ranges(
                self.presumed_translation_lookaside_buffers().index(core_index as CoreIndex),
                ranges@,
            ),
        no_unwind
    ;
}

/// The number that identifies one logical core of a machine, which exec code passes as a `u64` of the same value.
pub type CoreIndex = nat;

#[derive(Clone, Copy)]
pub struct DroppedMemoryShardIdentifier {
    pub address: u64,
    pub drop_epoch: u64,
}

/// Memory shards, each with the address it starts at.
pub type PlacedMemoryShards<MemoryView> = Set<(u64, MemoryShard<MemoryView>)>;

/// A range of `length` addresses from `address`.
#[derive(Clone, Copy)]
pub struct AddressRange {
    pub address: u64,
    pub length: u64,
}

/// Whether no address is both in a shard that starts at `start` and in one of the ranges.
pub open spec fn shard_is_outside_ranges<MemoryView: VolatileBytes>(
    start: u64,
    shard: MemoryShard<MemoryView>,
    ranges: Seq<AddressRange>,
) -> bool {
    forall|index: int, address: u64|
        #![trigger ranges[index], contains_address(start, shard, address)]
        0 <= index < ranges.len() && contains_address(start, shard, address) ==> !(
        ranges[index].address <= address < ranges[index].address + ranges[index].length)
}

pub open spec fn memory_shards_are_outside_ranges<MemoryView: VolatileBytes>(
    shards: PlacedMemoryShards<MemoryView>,
    ranges: Seq<AddressRange>,
) -> bool {
    forall|start: u64, shard: MemoryShard<MemoryView>| #[trigger]
        shards.contains((start, shard)) ==> shard_is_outside_ranges(start, shard, ranges)
}

/// Whether a change kept each core's row and added to it exactly the memory shards it took out.
pub open spec fn keeps_presumed_translation_lookaside_buffers<MemoryView: VolatileBytes>(
    before: Map<u64, MemoryShard<MemoryView>>,
    buffer_before: Map<CoreIndex, PlacedMemoryShards<MemoryView>>,
    after: Map<u64, MemoryShard<MemoryView>>,
    buffer_after: Map<CoreIndex, PlacedMemoryShards<MemoryView>>,
) -> bool {
    &&& buffer_after.dom() == buffer_before.dom()
    &&& forall|core: CoreIndex| #[trigger]
        buffer_before.contains_key(core) ==> buffer_after.index(core) == buffer_before.index(
            core,
        ).union(before.kv_pairs().difference(after.kv_pairs()))
}

/// Whether no row holds an address of a dropped memory shard.
pub open spec fn rows_hold_no_dropped_address<MemoryView: VolatileBytes>(
    rows: Map<CoreIndex, PlacedMemoryShards<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
) -> bool {
    forall|
        core: CoreIndex,
        held: (u64, MemoryShard<MemoryView>),
        gone: DroppedMemoryShardIdentifier,
        address: u64,
    |
        #![trigger rows[core].contains(held), dropped.contains_key(gone), contains_address(held.0, held.1, address)]
        rows.contains_key(core) && rows[core].contains(held) && dropped.contains_key(gone)
            && contains_address(held.0, held.1, address) ==> !contains_address(
            gone.address,
            dropped.index(gone),
            address,
        )
}

/// Whether a memory shard that starts at `start` is part of one that starts at `from`: some of its bytes, with its permissions.
pub open spec fn is_part_of<MemoryView: VolatileBytes>(
    start: u64,
    part: MemoryShard<MemoryView>,
    from: u64,
    shard: MemoryShard<MemoryView>,
) -> bool {
    &&& part.permissions == shard.permissions
    &&& from <= start
    &&& start + part.backing.spec_view_target().length <= from
        + shard.backing.spec_view_target().length
    &&& wcontainers_volatile_bytes::views_bytes_of(
        part.backing,
        shard.backing,
        start - from,
        part.backing.spec_view_target().length as int,
    )
}

pub open spec fn are_parts_of<MemoryView: VolatileBytes>(
    parts: PlacedMemoryShards<MemoryView>,
    shards: PlacedMemoryShards<MemoryView>,
) -> bool {
    forall|start: u64, part: MemoryShard<MemoryView>| #[trigger]
        parts.contains((start, part)) ==> exists|from: u64, shard: MemoryShard<MemoryView>|
         #[trigger]
            shards.contains((from, shard)) && is_part_of(start, part, from, shard)
}

/// Whether every memory shard ends within the first `length` addresses.
pub open spec fn memory_shards_lie_within<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    length: u64,
) -> bool {
    forall|start: u64| #[trigger]
        shards.contains_key(start) ==> start + shards.index(start).backing.spec_view_target().length
            <= length
}

pub open spec fn shards_are_disjoint<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
) -> bool {
    forall|first: u64, second: u64|
        #![trigger shards.contains_key(first), shards.contains_key(second)]
        shards.contains_key(first) && shards.contains_key(second) && first != second ==> first
            + shards.index(first).backing.spec_view_target().length <= second || second
            + shards.index(second).backing.spec_view_target().length <= first
}

/// Whether a placement failure reports the state that placing a shard at `start` meets.
pub open spec fn placement_failure_is_applicable<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    length: u64,
    start: u64,
    shard: MemoryShard<MemoryView>,
    failure: MemoryError,
) -> bool {
    let lies_within = start + shard.backing.spec_view_target().length <= length;
    let overlaps = !shards_are_disjoint(shards.insert(start, shard));
    match failure {
        MemoryError::OutsideAddressSpace => !lies_within,
        MemoryError::Overlap => lies_within && overlaps,
        MemoryError::OutOfMemory => lies_within && !overlaps,
    }
}

/// The share of the allocation that the memory shards have together.
pub open spec fn memory_shards_allocation_share<Key, MemoryView: VolatileBytes>(
    shards: vstd::multiset::Multiset<(Key, MemoryShard<MemoryView>)>,
    allocation: wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
) -> real
    decreases shards.len(),
{
    if shards.len() == 0 {
        0real
    } else {
        let shard = shards.choose();
        wcontainers_volatile_bytes::allocation_share(shard.1.backing, allocation)
            + memory_shards_allocation_share(shards.remove(shard), allocation)
    }
}

/// Whether a shard that starts at `start` contains an address.
pub open spec fn contains_address<MemoryView: VolatileBytes>(
    start: u64,
    shard: MemoryShard<MemoryView>,
    address: u64,
) -> bool {
    start <= address < start + shard.backing.spec_view_target().length
}

/// Whether a shard that starts at `start` holds the `length` bytes from an address and its permissions allow an access.
pub open spec fn shard_allows_access<MemoryView: VolatileBytes>(
    start: u64,
    shard: MemoryShard<MemoryView>,
    address: u64,
    length: nat,
    access: wcontainers_memory_shard::Access,
) -> bool {
    let MemoryPermissions { data, execute } = shard.permissions;

    &&& contains_address(start, shard, address)
    &&& address + length <= start + shard.backing.spec_view_target().length
    &&& match access {
        wcontainers_memory_shard::Access::Read => data is Read || data is ReadWrite,
        wcontainers_memory_shard::Access::Write => data is ReadWrite,
        wcontainers_memory_shard::Access::Execute => execute,
    }
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum MemoryError {
    #[error("the shard would end past the end of the address space")]
    OutsideAddressSpace,
    #[error("the shard would overlap a shard the task already holds")]
    Overlap,
    #[error("no memory is left")]
    OutOfMemory,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
#[error("no memory is left")]
pub struct OutOfMemory;

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_address_space_default {
    AddressSpace::lemma_always_true,
    AddressSpaceCapability::lemma_eq_on_one_machine,
}

} // verus!
