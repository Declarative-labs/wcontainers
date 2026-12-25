#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_address_space::{
    AddressRange, AddressSpace, AddressSpaceCapability as _, PlacedMemoryShards,
};
use wcontainers_core_preempter::CorePreempter;
use wcontainers_infallible_closure::InfallibleClosure;
use wcontainers_infallible_waker::InfallibleWaker;
use wcontainers_machine_owned::{CoreIndex, MachineOwned};
use wcontainers_memory::{MemoryWriterOf, UnattachedAllocation as _};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::Access;
use wcontainers_memory_write_logs::allocation_ownership::AllocationAttachment;
use wcontainers_memory_write_logs::memory_allocation::{AccessTurnLoc, ByteValue};
use wcontainers_memory_write_logs::memory_writer::MemoryWriterState;
use wcontainers_memory_write_logs::writer_policy::WriterPolicy;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

/// A unit of execution that runs one task at a time and keeps copies of the memory shards it reads.
pub trait LogicalCore<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>: MachineOwned + Sized {
    spec fn index(&self) -> CoreIndex;

    /// Shows that another logical core of the same machine has a different number.
    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self)
        requires
            old(self).machine() == other.machine(),
        ensures
            *final(self) == *old(self),
            final(self).index() != other.index(),
    ;

    /// The task's memory capabilities this core reads through, as they were when last set.
    spec fn memory_capabilities(&self) -> MemoryCapabilities;

    /// Every possible copy of a memory shard that this core's processor specification allows it to possibly hold.
    spec fn translation_lookaside_buffer(&self) -> TranslationLookasideBuffer<
        Memory,
        MemoryCapabilities,
    >;

    /// Shows this core has a row in the address space exactly when it joined it, and each copy it holds is part of a memory shard of its newest state or row.
    proof fn lemma_presumed_translation_lookaside_buffer_covers_this_core(
        tracked &self,
        tracked address_space: &MemoryCapabilities::AddressSpace,
    )
        requires
            address_space.machine() == self.machine(),
        ensures
            address_space.presumed_translation_lookaside_buffers().contains_key(self.index())
                == self.translation_lookaside_buffer().contains_key(address_space.capability()),
            self.translation_lookaside_buffer().contains_key(address_space.capability())
                ==> presumed_translation_lookaside_buffer_covers(
                self.translation_lookaside_buffer().index(address_space.capability()),
                wcontainers_capability_table::CapabilityTable::state(address_space),
                address_space.presumed_translation_lookaside_buffers(),
                self.index(),
            ),
    ;

    /// Reads this logical core's number, which no other logical core of this machine should have.
    fn core_index(&self) -> (core_index: u64)
        ensures
            core_index as CoreIndex == self.index(),
        no_unwind
    ;

    /// The advertised "type" of this core, which is not expected to be unique.
    type Kind: Clone + Eq + Send + Sync;

    #[allow(reviewable::method_without_clause, reason = "a kind is a label that promises nothing")]
    fn kind(&self) -> Self::Kind
        no_unwind
    ;

    /// Borrows the waker to wake when there is work for this logical core.
    #[allow(reviewable::method_without_clause, reason = "no clause can say whom a waker wakes")]
    fn waker(&self) -> &InfallibleWaker
        no_unwind
    ;

    /// Blocks until there may be work for this logical core.
    #[allow(
        reviewable::method_without_clause,
        reason = "it may return early, and no clause can say when a method returns"
    )]
    fn park(&self)
        no_unwind
    ;

    type Preempter: CorePreempter;

    spec fn preempter(&self) -> Self::Preempter;

    /// Borrows the preempter of this logical core to arm it for the next run.
    fn borrow_preempter_mut(&mut self) -> (preempter: &mut Self::Preempter)
        ensures
            *preempter == old(self).preempter(),
            *final(preempter) == final(self).preempter(),
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            final(self).translation_lookaside_buffer() == old(self).translation_lookaside_buffer(),
        no_unwind
    ;

    type RunError: Send;

    /// Moves the calling thread onto this core for as long as the work runs on the input, and returns what the work returned or else the input.
    fn run<Input, Output>(
        &mut self,
        input: Input,
        work: impl for <'run>InfallibleClosure<(&'run mut Self, Input), Output = Output>,
    ) -> (ran: Result<Output, (Self::RunError, Input)>)
        requires
            forall|core: &mut Self| *core == *old(self) ==> #[trigger] work.requires((core, input)),
            forall|core: &mut Self, output: Output| #[trigger]
                work.ensures((core, input), output) ==> final(core).index() == core.index()
                    && final(core).machine() == core.machine(),
        ensures
            match ran {
                Ok(output) => exists|core: &mut Self|
                    *core == *old(self) && *final(core) == *final(self) && #[trigger] work.ensures(
                        (core, input),
                        output,
                    ),
                Err((_, returned)) => returned == input && *final(self) == *old(self),
            },
        no_unwind
    ;

    /// The allocations this core made and ended, in chronological order.
    spec fn allocation_log_sequence(&self) -> Seq<
        wcontainers_memory::allocation_log::MemoryAllocationChange,
    >;

    /// Makes an allocation of `length` bytes of this machine's memory, which is attached to no address space yet.
    #[allow(reviewable::proof_only_argument, reason = "an access turn exists only in proofs")]
    fn allocate(&mut self, length: u64, access_turn: Ghost<AccessTurnLoc>) -> (allocated: Result<
        Memory::UnattachedAllocation,
        Memory::AllocateError,
    >)
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).preempter() == old(self).preempter(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            final(self).translation_lookaside_buffer() == old(self).translation_lookaside_buffer(),
            allocated matches Ok(unattached) ==> {
                let ownership = unattached.ownership();
                let allocation = ownership.allocation;

                &&& ownership.is_whole_and_never_attached()
                &&& ownership.destroyed == ISet::<AllocationAttachment>::empty()
                &&& allocation.identifier.machine == old(self).machine()
                &&& allocation.identifier.length == length
                &&& allocation.identifier.initial_contents.len() == length
                &&& allocation.policy == (WriterPolicy {
                    allows: |write: ByteValue| true,
                    access_turn: access_turn@,
                })
                &&& allocation.policy_epoch == 0
                &&& allocation.policy_starting_values == allocation.identifier.initial_values()
                &&& Memory::allocated_byte_expectation() matches Some(byte) ==> forall|offset: int|
                    0 <= offset < length
                        ==> #[trigger] allocation.identifier.initial_contents[offset] == byte
                &&& final(self).allocation_log_sequence() == old(
                    self,
                ).allocation_log_sequence().push(
                    wcontainers_memory::allocation_log::MemoryAllocationChange::Allocated(
                        allocation.identifier,
                    ),
                )
            },
            allocated is Err ==> final(self).allocation_log_sequence() == old(
                self,
            ).allocation_log_sequence(),
        no_unwind
    ;

    /// Ends an allocation of this machine's memory that is attached to no address space.
    fn deallocate(&mut self, unattached: Memory::UnattachedAllocation)
        requires
            unattached.ownership().allocation.identifier.machine == old(self).machine(),
            unattached.ownership().ownership_fraction == 1real,
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).preempter() == old(self).preempter(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            final(self).translation_lookaside_buffer() == old(self).translation_lookaside_buffer(),
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence().push(
                wcontainers_memory::allocation_log::MemoryAllocationChange::Deallocated(
                    unattached.ownership().allocation.identifier,
                ),
            ),
        no_unwind
    ;

    /// Sets the task's memory capabilities this core reads through, as a context switch does, joining and leaving among the address spaces it is handed.
    fn set_memory_capabilities<'capabilities>(
        &mut self,
        memory_capabilities: &'capabilities MemoryCapabilities,
        address_spaces: &mut [&mut MemoryCapabilities::AddressSpace],
    ) -> (missing: Option<(u64, &'capabilities AddressSpaceCapability<Memory, MemoryCapabilities>)>)
        requires
            memory_capabilities.machine() == old(self).machine(),
            belong_to_machine(old(address_spaces)@, old(self).machine()),
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence(),
            final(self).preempter() == old(self).preempter(),
            final(self).memory_capabilities() == *memory_capabilities,
            reconciles(
                old(address_spaces)@,
                final(address_spaces)@,
                old(self).index(),
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            asks(missing, final(self).translation_lookaside_buffer(), *memory_capabilities),
        no_unwind
    ;

    type ReadOnlyBytes<'memory>: VolatileBytes<MemoryWriter = MemoryWriterOf<Memory>> where
        Self: 'memory,
    ;

    type WritableBytes<'memory>: VolatileBytesMut<MemoryWriter = MemoryWriterOf<Memory>> where
        Self: 'memory,
    ;

    /// Lends the bytes from an address for reading, as the chip does by itself for a guest instruction; the copy it goes through may be old.
    fn borrow_for_read<'memory>(
        &'memory mut self,
        address: u64,
        length: u64,
        access: Access,
    ) -> (borrowed: Result<Self::ReadOnlyBytes<'memory>, BorrowForReadError>)
        requires
            has_joined_every_address_space(
                old(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence(),
            final(self).preempter() == old(self).preempter(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            copies_only_through(
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
            borrowed matches Ok(bytes) ==> copy_lends_bytes(
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
                address,
                length,
                access,
                bytes,
            ),
            borrowed is Err ==> no_copy_allows_access(
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
                address,
                length,
                access,
            ),
        no_unwind
    ;

    /// Lends the bytes from an address for writing, as the chip does by itself for a guest instruction; the copy it goes through may be old.
    fn borrow_for_write<'memory>(&'memory mut self, address: u64, length: u64) -> (borrowed: Result<
        Self::WritableBytes<'memory>,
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
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence(),
            final(self).preempter() == old(self).preempter(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            copies_only_through(
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
            borrowed matches Ok(bytes) ==> copy_lends_bytes(
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
                address,
                length,
                Access::Write,
                bytes,
            ),
            borrowed is Err ==> no_copy_allows_access(
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
                address,
                length,
                Access::Write,
            ),
        no_unwind
    ;

    /// Clears all state from this core's TLB, without dropping anything semantically (so things like buffered writes are expected to be completed once this returns).
    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [AddressSpaceRanges<'_, MemoryCapabilities::AddressSpace>],
    )
        requires
            forall|index: int|
                #![trigger old(address_spaces)@[index]]
                0 <= index < old(address_spaces)@.len() ==> {
                    let address_space = *old(address_spaces)@[index].address_space;

                    &&& address_space.machine() == old(self).machine()
                    &&& old(self).translation_lookaside_buffer().contains_key(
                        address_space.capability(),
                    )
                },
        ensures
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).allocation_log_sequence() == old(self).allocation_log_sequence(),
            final(self).preempter() == old(self).preempter(),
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
                    &&& after.ranges == before.ranges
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
        no_unwind
    ;
}

/// An address space and the ranges of it a core is to invalidate.
pub struct AddressSpaceRanges<'batch, Space> {
    pub address_space: &'batch mut Space,
    pub ranges: &'batch [AddressRange],
}

/// Whether a handed address space kept its row, or was joined with an empty one, or was left, as setting memory capabilities must.
pub open spec fn joins_or_leaves<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    before: MemoryCapabilities::AddressSpace,
    after: MemoryCapabilities::AddressSpace,
    core: CoreIndex,
    copies_before: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    copies_after: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    let capability = before.capability();
    let rows_before = before.presumed_translation_lookaside_buffers();
    let rows_after = after.presumed_translation_lookaside_buffers();
    let held = memory_capabilities.state().values().contains(capability);
    let must_join = held && !rows_before.contains_key(core);
    let must_leave = !held && copies_before.contains_key(capability);
    let kept = rows_after == rows_before;
    let joined = must_join && rows_after == rows_before.insert(core, Set::empty());
    let left = must_leave && rows_after == rows_before.remove(core);

    &&& keeps_memory_shards_and_capability(before, after)
    &&& kept || joined || left
    &&& must_join ==> copies_after.contains_key(capability)
    &&& must_leave ==> !copies_after.contains_key(capability)
}

/// Whether the core kept, joined or left each handed address space, joined or left no other, and kept only old copies of those the task does not hold.
#[verifier::prophetic]
pub open spec fn reconciles<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    handed_before: Seq<&mut MemoryCapabilities::AddressSpace>,
    handed_after: Seq<&mut MemoryCapabilities::AddressSpace>,
    core: CoreIndex,
    copies_before: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    copies_after: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    &&& forall|index: int|
        #![trigger handed_after[index]]
        0 <= index < handed_before.len() ==> {
            &&& *final(handed_after[index]) == *final(handed_before[index])
            &&& joins_or_leaves(
                *handed_before[index],
                *handed_after[index],
                core,
                copies_before,
                copies_after,
                memory_capabilities,
            )
        }
    &&& forall|capability: AddressSpaceCapability<Memory, MemoryCapabilities>|
        #![trigger copies_before.contains_key(capability)]
        #![trigger copies_after.contains_key(capability)]
        copies_after.contains_key(capability) != copies_before.contains_key(capability) ==> exists|
            index: int,
        |
            0 <= index < handed_before.len() && #[trigger] handed_before[index].capability()
                == capability && handed_after[index].presumed_translation_lookaside_buffers()
                != handed_before[index].presumed_translation_lookaside_buffers()
    &&& forall|capability: AddressSpaceCapability<Memory, MemoryCapabilities>| #[trigger]
        copies_after.contains_key(capability) && !memory_capabilities.state().values().contains(
            capability,
        ) ==> copies_after.index(capability).subset_of(copies_before.index(capability))
}

/// Whether `missing` is the capability of one of the task's address spaces that the core lacks, with its start, or none when the core lacks none.
pub open spec fn asks<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    missing: Option<(u64, &AddressSpaceCapability<Memory, MemoryCapabilities>)>,
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    match missing {
        Some((start, capability)) => {
            &&& memory_capabilities.state().contains_key(start)
            &&& memory_capabilities.state().index(start) == *capability
            &&& !copies.contains_key(*capability)
        },
        None => has_joined_every_address_space(copies, memory_capabilities),
    }
}

pub open spec fn belong_to_machine<Memory: wcontainers_memory::Memory>(
    address_spaces: Seq<&mut impl AddressSpace<Memory>>,
    machine: wcontainers_machine_owned::MachineIdentifier,
) -> bool {
    forall|index: int|
        0 <= index < address_spaces.len() ==> (*#[trigger] address_spaces[index]).machine()
            == machine
}

pub open spec fn keeps_memory_shards_and_capability<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(before: Space, after: Space) -> bool {
    &&& after.state() == before.state()
    &&& after.capability() == before.capability()
    &&& after.dropped_memory_shards() == before.dropped_memory_shards()
    &&& after.account() == before.account()
    &&& after.kept_membership_fraction() == before.kept_membership_fraction()
    &&& after.relevant_turns() == before.relevant_turns()
    &&& after.is_unchanged_since_last_accounting() == before.is_unchanged_since_last_accounting()
}

pub type AddressSpaceCapability<Memory, MemoryCapabilities> =
    <<MemoryCapabilities as MemoryCapabilityTable<Memory>>::AddressSpace as AddressSpace<
    Memory,
>>::AddressSpaceCapability;

pub type TranslationLookasideBuffer<Memory, MemoryCapabilities> = Map<
    AddressSpaceCapability<Memory, MemoryCapabilities>,
    PlacedMemoryShards<<Memory as wcontainers_memory::Memory>::View>,
>;

pub open spec fn presumed_translation_lookaside_buffer_covers<MemoryView: VolatileBytes>(
    copies: PlacedMemoryShards<MemoryView>,
    shards: Map<u64, wcontainers_memory_shard::MemoryShard<MemoryView>>,
    presumed_buffers: Map<CoreIndex, PlacedMemoryShards<MemoryView>>,
    core: CoreIndex,
) -> bool {
    wcontainers_address_space::are_parts_of(
        copies,
        shards.kv_pairs().union(presumed_buffers.index(core)),
    )
}

/// Whether only one core's row changed, keeping only parts of its memory shards that lie outside the ranges.
pub open spec fn forgets_ranges<MemoryView: VolatileBytes>(
    before: Map<CoreIndex, PlacedMemoryShards<MemoryView>>,
    after: Map<CoreIndex, PlacedMemoryShards<MemoryView>>,
    core: CoreIndex,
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
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    forall|start: u64| #[trigger]
        memory_capabilities.state().contains_key(start) ==> copies.contains_key(
            memory_capabilities.state().index(start),
        )
}

/// Whether a core kept the address spaces it has joined and every copy it holds, and added copies only of those the task's memory capabilities hold.
pub open spec fn copies_only_through<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    before: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    after: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
) -> bool {
    &&& after.dom() == before.dom()
    &&& forall|capability: AddressSpaceCapability<Memory, MemoryCapabilities>| #[trigger]
        before.contains_key(capability) ==> before.index(capability).subset_of(
            after.index(capability),
        )
    &&& forall|capability: AddressSpaceCapability<Memory, MemoryCapabilities>| #[trigger]
        after.contains_key(capability) && !memory_capabilities.state().values().contains(capability)
            ==> after.index(capability).subset_of(before.index(capability))
}

/// Whether a copy the core holds, of the address space at `start_in_task` in the task, lies within its range and allows the access.
pub open spec fn copy_allows_access<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    start_in_task: u64,
    start: u64,
    shard: wcontainers_memory_shard::MemoryShard<Memory::View>,
    address: u64,
    length: u64,
    access: Access,
) -> bool {
    let capability = memory_capabilities.state().index(start_in_task);

    &&& memory_capabilities.state().contains_key(start_in_task)
    &&& copies.contains_key(capability)
    &&& copies.index(capability).contains((start, shard))
    &&& start_in_task <= address
    &&& start + shard.backing.spec_view_target().length <= capability.length()
    &&& wcontainers_address_space::shard_allows_access(
        start,
        shard,
        (address - start_in_task) as u64,
        length as nat,
        access,
    )
}

/// Whether no copy the core holds lies over the `length` bytes from an address and allows the access.
pub open spec fn no_copy_allows_access<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    length: u64,
    access: Access,
) -> bool {
    forall|
        start_in_task: u64,
        start: u64,
        shard: wcontainers_memory_shard::MemoryShard<Memory::View>,
    |
        !#[trigger] copy_allows_access(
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
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    length: u64,
    access: Access,
    bytes: impl VolatileBytes,
) -> bool {
    exists|
        start_in_task: u64,
        start: u64,
        shard: wcontainers_memory_shard::MemoryShard<Memory::View>,
    | #[trigger]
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
        ) && wcontainers_address_space::may_be_placed_in(
            shard,
            memory_capabilities.state().index(start_in_task).identity(),
        )
}

/// Whether the memory writer read the value at the address through a copy the core holds that allows the access.
pub open spec fn copy_read_value<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    value: u8,
    access: Access,
    after: MemoryWriterState,
    before: MemoryWriterState,
) -> bool {
    exists|
        start_in_task: u64,
        start: u64,
        shard: wcontainers_memory_shard::MemoryShard<Memory::View>,
    | #[trigger]
        copy_allows_access(
            copies,
            memory_capabilities,
            start_in_task,
            start,
            shard,
            address,
            1,
            access,
        ) && wcontainers_memory_write_logs::reads_are_logged(
            after,
            before,
            shard.backing.spec_view_target(),
            (address - start_in_task - start) as u64,
            seq![value],
        )
}

/// Whether the memory writer wrote the value at the address through a copy the core holds that allows writing.
pub open spec fn copy_wrote_value<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    value: u8,
    after: MemoryWriterState,
    before: MemoryWriterState,
) -> bool {
    exists|
        start_in_task: u64,
        start: u64,
        shard: wcontainers_memory_shard::MemoryShard<Memory::View>,
    | #[trigger]
        copy_allows_access(
            copies,
            memory_capabilities,
            start_in_task,
            start,
            shard,
            address,
            1,
            Access::Write,
        ) && wcontainers_memory_write_logs::writes_are_logged(
            after,
            before,
            shard.backing.spec_view_target(),
            (address - start_in_task - start) as u64,
            seq![value],
        )
}

/// Whether the memory writer belongs to each address space of the memory capabilities, with a fraction of each relevant turn's ownership.
pub open spec fn may_access_memory_capabilities<Memory: wcontainers_memory::Memory>(
    writer_state: MemoryWriterState,
    memory_capabilities: impl MemoryCapabilityTable<Memory>,
) -> bool {
    forall|start: u64| #[trigger]
        memory_capabilities.state().contains_key(start) ==> writer_state.may_access_address_space(
            memory_capabilities.state().index(start).identity(),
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
