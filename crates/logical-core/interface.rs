#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_address_space::{AddressRange, AddressSpace, PlacedMemoryShards};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::Access;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

/// One "logical core", defined as: a unit of execution that runs one task at a time and keeps copies of the memory shards it reads.
pub trait LogicalCore<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>: Sized {
    spec fn index(&self) -> wcontainers_address_space::CoreIndex;

    /// The machine this logical core belongs to.
    spec fn machine(&self) -> vstd::tokens::InstanceId;

    /// Shows that another logical core of the same machine has a different number.
    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self)
        requires
            old(self).machine() == other.machine(),
        ensures
            *final(self) == *old(self),
            final(self).index() != other.index(),
    ;

    /// The task's memory capabilities this core reads through, as they were at the core's last load.
    spec fn memory_capabilities(&self) -> MemoryCapabilities;

    /// Every possible copy of a memory shard that this core's processor specification allows it to possibly hold.
    spec fn translation_lookaside_buffer(&self) -> TranslationLookasideBuffer<
        MemoryView,
        MemoryCapabilities,
    >;

    /// Shows that this core has a row in the address space, and each copy it holds of it is part of a memory shard of its newest state or of that row.
    proof fn lemma_presumed_translation_lookaside_buffer_covers_this_core(
        tracked &self,
        tracked address_space: &MemoryCapabilities::AddressSpace,
    )
        requires
            self.translation_lookaside_buffer().contains_key(address_space.capability()),
        ensures
            presumed_translation_lookaside_buffer_covers(
                self.translation_lookaside_buffer().index(address_space.capability()),
                wcontainers_capability_table::CapabilityTable::state(address_space),
                address_space.presumed_translation_lookaside_buffers(),
                self.index(),
            ),
    ;

    /// Reads this logical core's number, which no other logical core of this machine should have.
    fn core_index(&self) -> (core_index: u64)
        ensures
            core_index as wcontainers_address_space::CoreIndex == self.index(),
    ;

    /// The advertised "type" of this core, which is not expected to be unique.
    type Kind: Clone + Eq + Send + Sync;

    #[allow(reviewable::method_without_clause, reason = "a kind is a label that promises nothing")]
    fn kind(&self) -> Self::Kind;

    /// Joins the address space with an empty row, unless the address space already has a row for this index.
    fn join_address_space(
        &mut self,
        address_space: &mut MemoryCapabilities::AddressSpace,
    ) -> (joined: bool)
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            keeps_memory_shards_and_capability(*old(address_space), *final(address_space)),
            joined == !old(address_space).presumed_translation_lookaside_buffers().contains_key(
                old(self).index(),
            ),
            joined ==> final(address_space).presumed_translation_lookaside_buffers() == old(
                address_space,
            ).presumed_translation_lookaside_buffers().insert(old(self).index(), Set::empty()),
            joined ==> final(self).translation_lookaside_buffer() == old(
                self,
            ).translation_lookaside_buffer().insert(old(address_space).capability(), Set::empty()),
            !joined ==> final(address_space).presumed_translation_lookaside_buffers() == old(
                address_space,
            ).presumed_translation_lookaside_buffers(),
            !joined ==> final(self).translation_lookaside_buffer() == old(
                self,
            ).translation_lookaside_buffer(),
    ;

    /// Leaves the address space, which then holds no row for this core.
    fn leave_address_space(&mut self, address_space: &mut MemoryCapabilities::AddressSpace)
        requires
            old(self).translation_lookaside_buffer().contains_key(old(address_space).capability()),
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            final(self).translation_lookaside_buffer().dom() == old(
                self,
            ).translation_lookaside_buffer().dom().remove(old(address_space).capability()),
            keeps_memory_shards_and_capability(*old(address_space), *final(address_space)),
            final(address_space).presumed_translation_lookaside_buffers() == old(
                address_space,
            ).presumed_translation_lookaside_buffers().remove(old(self).index()),
    ;

    /// Loads a task's memory capabilities, as a context switch does; a change to them reaches this core at its next load.
    fn load_memory_capabilities(&mut self, memory_capabilities: &MemoryCapabilities)
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == *memory_capabilities,
            copies_only_through(
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
    ;

    type ReadOnlyBytes<'memory>: VolatileBytes where Self: 'memory;

    type WritableBytes<'memory>: VolatileBytesMut where Self: 'memory;

    /// Lends the bytes from an address for reading, as the chip does by itself for a guest instruction; the copy it goes through may be old.
    fn borrow_for_read(&mut self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        Self::ReadOnlyBytes<'_>,
        BorrowForReadError,
    >)
        requires
            has_joined_every_address_space(
                old(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            copies_only_through(
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
            match borrowed {
                Ok(bytes) => copy_lends_bytes(
                    final(self).translation_lookaside_buffer(),
                    old(self).memory_capabilities(),
                    address,
                    length,
                    access,
                    bytes,
                ),
                Err(_) => !copies_allow_access(
                    final(self).translation_lookaside_buffer(),
                    old(self).memory_capabilities(),
                    address,
                    length,
                    access,
                ),
            },
    ;

    /// Lends the bytes from an address for writing, as the chip does by itself for a guest instruction; the copy it goes through may be old.
    fn borrow_for_write(&mut self, address: u64, length: u64) -> (borrowed: Result<
        Self::WritableBytes<'_>,
        BorrowForWriteError,
    >)
        requires
            has_joined_every_address_space(
                old(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            copies_only_through(
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
            match borrowed {
                Ok(bytes) => copy_lends_bytes(
                    final(self).translation_lookaside_buffer(),
                    old(self).memory_capabilities(),
                    address,
                    length,
                    Access::Write,
                    bytes,
                ),
                Err(_) => !copies_allow_access(
                    final(self).translation_lookaside_buffer(),
                    old(self).memory_capabilities(),
                    address,
                    length,
                    Access::Write,
                ),
            },
    ;

    /// Takes the memory shards over each address space's ranges out of this core's row of it, dropping its old copies of them.
    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [AddressSpaceRanges<'_, MemoryCapabilities::AddressSpace>],
    )
        requires
            forall|index: int|
                0 <= index < old(address_spaces)@.len() ==> old(
                    self,
                ).translation_lookaside_buffer().contains_key(
                    (*#[trigger] old(address_spaces)@[index].address_space).capability(),
                ),
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            final(self).translation_lookaside_buffer().dom() == old(
                self,
            ).translation_lookaside_buffer().dom(),
            old(address_spaces)@.len() == 0 ==> *final(self) == *old(self),
            forall|index: int|
                #![trigger final(address_spaces)@[index]]
                0 <= index < old(address_spaces)@.len() ==> {
                    let before = old(address_spaces)@[index];
                    let after = final(address_spaces)@[index];

                    &&& *final(after.address_space) == *final(before.address_space)
                    &&& keeps_memory_shards_and_capability(
                        *before.address_space,
                        *after.address_space,
                    )
                    &&& forgets_ranges(
                        before.address_space.presumed_translation_lookaside_buffers(),
                        after.address_space.presumed_translation_lookaside_buffers(),
                        old(self).index(),
                        before.ranges@,
                    )
                    &&& copies_over_ranges_are_newest(
                        final(self).translation_lookaside_buffer().index(
                            before.address_space.capability(),
                        ),
                        wcontainers_capability_table::CapabilityTable::state(&*after.address_space),
                        before.ranges@,
                    )
                },
    ;
}

/// An address space and the ranges of it a core is to invalidate.
pub struct AddressSpaceRanges<'batch, Space> {
    pub address_space: &'batch mut Space,
    pub ranges: &'batch [AddressRange],
}

pub open spec fn keeps_memory_shards_and_capability<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(before: Space, after: Space) -> bool {
    &&& after.state() == before.state()
    &&& after.capability() == before.capability()
}

pub type AddressSpaceCapability<MemoryView, MemoryCapabilities> =
    <<MemoryCapabilities as MemoryCapabilityTable<MemoryView>>::AddressSpace as AddressSpace<
    MemoryView,
>>::AddressSpaceCapability;

pub type TranslationLookasideBuffer<MemoryView, MemoryCapabilities> = Map<
    AddressSpaceCapability<MemoryView, MemoryCapabilities>,
    PlacedMemoryShards<MemoryView>,
>;

pub open spec fn presumed_translation_lookaside_buffer_covers<MemoryView: VolatileBytes>(
    copies: PlacedMemoryShards<MemoryView>,
    shards: Map<u64, wcontainers_memory_shard::MemoryShard<MemoryView>>,
    presumed_buffers: Map<wcontainers_address_space::CoreIndex, PlacedMemoryShards<MemoryView>>,
    core: wcontainers_address_space::CoreIndex,
) -> bool {
    &&& presumed_buffers.contains_key(core)
    &&& wcontainers_address_space::are_parts_of(
        copies,
        shards.kv_pairs().union(presumed_buffers.index(core)),
    )
}

/// Whether only one core's row changed, keeping only parts of its memory shards that lie outside the ranges.
pub open spec fn forgets_ranges<MemoryView: VolatileBytes>(
    before: Map<wcontainers_address_space::CoreIndex, PlacedMemoryShards<MemoryView>>,
    after: Map<wcontainers_address_space::CoreIndex, PlacedMemoryShards<MemoryView>>,
    core: wcontainers_address_space::CoreIndex,
    ranges: Seq<AddressRange>,
) -> bool {
    &&& after.dom() == before.dom()
    &&& after.remove(core) == before.remove(core)
    &&& wcontainers_address_space::are_parts_of(after.index(core), before.index(core))
    &&& wcontainers_address_space::memory_shards_are_outside_ranges(after.index(core), ranges)
}

pub open spec fn copies_over_ranges_are_newest<MemoryView: VolatileBytes>(
    copies: PlacedMemoryShards<MemoryView>,
    shards: Map<u64, wcontainers_memory_shard::MemoryShard<MemoryView>>,
    ranges: Seq<AddressRange>,
) -> bool {
    wcontainers_address_space::are_parts_of(
        copies.filter(
            |copy: (u64, wcontainers_memory_shard::MemoryShard<MemoryView>)|
                !wcontainers_address_space::shard_is_outside_ranges(copy.0, copy.1, ranges),
        ),
        shards.kv_pairs(),
    )
}

pub open spec fn has_joined_every_address_space<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>(
    copies: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    forall|start: u64| #[trigger]
        memory_capabilities.state().contains_key(start) ==> copies.contains_key(
            memory_capabilities.state().index(start),
        )
}

/// Whether a core kept the address spaces it has joined and added copies only of those the task's memory capabilities hold.
pub open spec fn copies_only_through<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>(
    before: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    after: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    &&& after.dom() == before.dom()
    &&& forall|capability: AddressSpaceCapability<MemoryView, MemoryCapabilities>| #[trigger]
        after.contains_key(capability) && !memory_capabilities.state().values().contains(capability)
            ==> after.index(capability).subset_of(before.index(capability))
}

/// Whether a copy the core holds, of the address space at `start_in_task` in the task, lies within its range and allows the access.
pub open spec fn copy_allows_access<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>(
    copies: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    start_in_task: u64,
    start: u64,
    shard: wcontainers_memory_shard::MemoryShard<MemoryView>,
    address: u64,
    length: u64,
    access: Access,
) -> bool {
    let capability = memory_capabilities.state().index(start_in_task);

    &&& memory_capabilities.state().contains_key(start_in_task)
    &&& copies.contains_key(capability)
    &&& copies.index(capability).contains((start, shard))
    &&& start_in_task <= address
    &&& start + shard.backing.spec_view_target().length
        <= MemoryCapabilities::AddressSpace::length_of(capability)
    &&& wcontainers_address_space::shard_allows_access(
        start,
        shard,
        (address - start_in_task) as u64,
        length as nat,
        access,
    )
}

pub open spec fn copies_allow_access<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>(
    copies: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    length: u64,
    access: Access,
) -> bool {
    exists|start_in_task: u64, start: u64, shard: wcontainers_memory_shard::MemoryShard<MemoryView>|
     #[trigger]
        copy_allows_access(
            copies,
            memory_capabilities,
            start_in_task,
            start,
            shard,
            address,
            length,
            access,
        )
}

/// Whether bytes are the `length` bytes from an address, in a copy the core holds that allows the access.
pub open spec fn copy_lends_bytes<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    Bytes: VolatileBytes,
>(
    copies: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    length: u64,
    access: Access,
    bytes: Bytes,
) -> bool {
    exists|start_in_task: u64, start: u64, shard: wcontainers_memory_shard::MemoryShard<MemoryView>|
     #[trigger]
        copy_allows_access(
            copies,
            memory_capabilities,
            start_in_task,
            start,
            shard,
            address,
            length,
            access,
        ) && wcontainers_volatile_bytes::views_bytes_of(
            bytes,
            shard.backing,
            address - start_in_task - start,
            length as int,
        )
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum BorrowForReadError {
    #[error("no one shard holds all the bytes and allows the access")]
    NotAllowed,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum BorrowForWriteError {
    #[error("no one shard holds all the bytes and allows writing")]
    NotWritable,
}

} // verus!
