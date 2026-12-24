#![no_std]

use thiserror::Error;
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use wcontainers_capability_table::{CapabilityConfig, CapabilityTable};
use wcontainers_core_account::{AddressSpaceAccount as _, CoreAccount};
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_partial_eq::InfalliblePartialEq;
use wcontainers_invariant_namespace::InvariantNamespace;
use wcontainers_machine_owned::{CoreIndex, MachineOwned};
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_shard::{MemoryPermissions, MemoryShard};
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceLoc, AddressSpaceToken as _, AllocationAttachmentFraction,
};
use wcontainers_memory_write_logs::memory_allocation::{
    AccessTurnLoc, ByteValue, MemoryAllocationIdentifier,
};
use wcontainers_memory_write_logs::memory_writer::{
    AddressSpaceMembership, AddressSpaceMembershipToken as _, MemoryWriter,
};
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// A capability to act within one address space, which refers to the address space and is not the address space itself.
pub trait AddressSpaceCapability: Sized + MachineOwned + InfallibleClone + InfalliblePartialEq {
    /// How many addresses the address space covers, from zero.
    spec fn length(&self) -> u64;

    /// The identity of the address space that the capability refers to.
    spec fn identity(&self) -> AddressSpaceLoc;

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

/// What one logical core makes address spaces from and destroys them into.
pub trait AddressSpaceSource<Memory: wcontainers_memory::Memory>: Sized + MachineOwned + Send {
    type AddressSpace: AddressSpace<Memory>;

    /// The logical core's account in the machine's accounting of allocations.
    spec fn core_account(&self) -> Memory::CoreAccount;

    fn new(memory: &mut Memory, core_index: u64) -> (made: Result<Self, OutOfMemory>)
        requires
            !old(memory).cores_with_accounts().contains(core_index as CoreIndex),
        ensures
            match made {
                Ok(source) => {
                    &&& final(memory).machine() == old(memory).machine()
                    &&& source.machine() == old(memory).machine()
                    &&& final(memory).allocation_accounting() == old(memory).allocation_accounting()
                    &&& final(memory).cores_with_accounts() == old(
                        memory,
                    ).cores_with_accounts().insert(core_index as CoreIndex)
                    &&& wcontainers_core_account::is_new_core_account(
                        source.core_account(),
                        old(memory).allocation_accounting(),
                        core_index as CoreIndex,
                    )
                },
                Err(_) => *final(memory) == *old(memory),
            },
        no_unwind
    ;

    /// Makes an empty address space that this logical core owns.
    fn new_address_space(&mut self) -> (made: Result<Self::AddressSpace, OutOfMemory>)
        ensures
            final(self).machine() == old(self).machine(),
            final(self).core_account() == old(self).core_account(),
            made matches Ok(address_space) ==> {
                &&& address_space.state() == Map::<u64, MemoryShard<Memory::View>>::empty()
                &&& address_space.machine() == old(self).machine()
                &&& address_space.presumed_translation_lookaside_buffers() == Map::<
                    CoreIndex,
                    PlacedMemoryShards<Memory::View>,
                >::empty()
                &&& address_space.dropped_memory_shards() == Map::<
                    DroppedMemoryShardIdentifier,
                    MemoryShard<Memory::View>,
                >::empty()
                &&& address_space.account().accounting() == old(self).core_account().accounting()
                &&& address_space.account().owning_core_index() == old(
                    self,
                ).core_account().core_index()
                &&& address_space.is_unchanged_since_last_accounting()
                &&& address_space.kept_membership_fraction() == 1real
                &&& address_space.relevant_turns() == Set::<AccessTurnLoc>::empty()
            },
        no_unwind
    ;

    /// Accounts in the core account for the latest changes of the address space's memory shards, and makes this logical core its owner.
    proof fn account_for_changes(
        tracked &mut self,
        tracked address_space: &mut Self::AddressSpace,
        tracked credit: OpenInvariantCredit,
    )
        requires
            old(address_space).account().accounting() == old(self).core_account().accounting(),
            old(address_space).account().owning_core_index() == old(
                self,
            ).core_account().core_index() || old(
                address_space,
            ).is_unchanged_since_last_accounting(),
        ensures
            final(address_space).state() == old(address_space).state(),
            final(address_space).capability() == old(address_space).capability(),
            final(address_space).presumed_translation_lookaside_buffers() == old(
                address_space,
            ).presumed_translation_lookaside_buffers(),
            final(address_space).dropped_memory_shards() == old(
                address_space,
            ).dropped_memory_shards(),
            final(address_space).next_drop_epoch() == old(address_space).next_drop_epoch(),
            final(address_space).kept_membership_fraction() == old(
                address_space,
            ).kept_membership_fraction(),
            final(address_space).relevant_turns() == old(address_space).relevant_turns(),
            final(address_space).account().accounting() == old(
                address_space,
            ).account().accounting(),
            final(address_space).account().owning_core_index() == old(
                self,
            ).core_account().core_index(),
            final(address_space).is_unchanged_since_last_accounting(),
            final(self).machine() == old(self).machine(),
            final(self).core_account().accounting() == old(self).core_account().accounting(),
            final(self).core_account().core_index() == old(self).core_account().core_index(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).core_account().fraction_placed(allocation) == old(
                    self,
                ).core_account().fraction_placed(allocation) + allocation_fraction(
                    old(address_space).state(),
                    old(address_space).dropped_memory_shards(),
                    allocation,
                ) - old(address_space).account().fraction(allocation),
        opens_invariants [InvariantNamespace::AllocationAccounting as int]
    ;

    /// Destroys the address space and takes its table memory back.
    fn destroy_address_space(&mut self, address_space: Self::AddressSpace)
        requires
            address_space.state().is_empty(),
            address_space.dropped_memory_shards().is_empty(),
            address_space.presumed_translation_lookaside_buffers().is_empty(),
            address_space.is_unchanged_since_last_accounting(),
            address_space.machine() == old(self).machine(),
        ensures
            final(self).machine() == old(self).machine(),
            final(self).core_account() == old(self).core_account(),
        no_unwind
    ;
}

/// A table of memory shards under the addresses they start at, which the cores that joined it read through.
#[allow(
    reviewable::explicit_shared_error::MemoryError,
    reason = "create and duplicate_within are each a placement of a memory shard at an address, which fails in the same three ways whichever of them asks"
)]
#[allow(
    reviewable::explicit_shared_error::OutOfMemory,
    reason = "set_permissions and split each fail only when no memory is left, so neither has a case of its own to report"
)]
pub trait AddressSpace<Memory: wcontainers_memory::Memory>: Sized + MachineOwned + CapabilityConfig<
    <Self as AddressSpace<Memory>>::AddressSpaceCapability,
> + CapabilityTable<
    u64,
    MemoryShard<Memory::View>,
    MemoryShard<Memory::View>,
    MemoryError,
    MemoryError,
    core::convert::Infallible,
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

    /// The address space's account in the machine's accounting of allocations.
    spec fn account(&self) -> <Memory::CoreAccount as CoreAccount>::AddressSpaceAccount;

    /// The fraction of the address space's membership that this instance keeps.
    spec fn kept_membership_fraction(&self) -> real;

    /// The turns that a memory writer needs to access every allocation in the address space.
    spec fn relevant_turns(&self) -> Set<AccessTurnLoc>;

    /// Whether the address space is unchanged since a logical core last accounted for its changes.
    spec fn is_unchanged_since_last_accounting(&self) -> bool;

    proof fn lemma_ensures_on_change(&self, after: &Self)
        requires
            self.ensures_on_change(after),
        ensures
            after.capability() == self.capability(),
            after.account() == self.account(),
            after.kept_membership_fraction() == self.kept_membership_fraction(),
            after.relevant_turns() == self.relevant_turns(),
            after.is_unchanged_since_last_accounting() == (self.is_unchanged_since_last_accounting()
                && after.state() == self.state()),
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
            wcontainers_memory_write_logs::allocation_ownership::is_divided_into(
                shard.backing.spec_view_target().attachment,
                kept.backing.spec_view_target().attachment,
                copy.backing.spec_view_target().attachment,
            ),
            kept.permissions == shard.permissions,
            copy.permissions == shard.permissions,
    ;

    broadcast proof fn lemma_always_true(&self)
        ensures
            shards_are_disjoint(#[trigger] self.state()),
            memory_shards_lie_within(self.state(), self.capability().length()),
            self.capability().machine() == self.machine(),
            forall|capability: Self::AddressSpaceCapability| #[trigger]
                self.describes(capability) == (capability == self.capability()),
            forall|start: u64, shard: MemoryShard<Memory::View>| #[trigger]
                self.create_requirements(start, shard) == {
                    &&& shard.backing.spec_view_target().attachment.ownership.allocation.identifier.machine
                        == self.machine()
                    &&& start + shard.backing.spec_view_target().length
                        <= self.capability().length()
                    &&& may_be_placed_in(shard, self.capability().identity())
                },
            forall|start: u64| #[trigger]
                self.state().contains_key(start) ==> may_be_placed_in(
                    self.state().index(start),
                    self.capability().identity(),
                ),
            forall|core: CoreIndex, placed: (u64, MemoryShard<Memory::View>)|
                #![trigger self.presumed_translation_lookaside_buffers().index(core).contains(placed)]
                self.presumed_translation_lookaside_buffers().contains_key(core)
                    && self.presumed_translation_lookaside_buffers().index(core).contains(placed)
                    ==> may_be_placed_in(placed.1, self.capability().identity()),
            forall|start: u64, shard: MemoryShard<Memory::View>, failure: MemoryError|
                #![trigger self.create_failure_is_applicable(start, shard, failure)]
                #![trigger self.duplicate_within_failure_is_applicable(start, shard, failure)]
                self.create_failure_is_applicable(start, shard, failure)
                    || self.duplicate_within_failure_is_applicable(start, shard, failure)
                    ==> placement_failure_is_applicable(
                    self.state(),
                    self.capability().length(),
                    start,
                    shard,
                    failure,
                ),
            forall|other: &Self| !#[trigger] self.duplicate_from_requirements(other),
            self.configs() == Map::<
                u64,
                wcontainers_capability_table::CapabilityConfigFraction<MemoryShard<Memory::View>>,
            >::empty(),
            self.is_unchanged_since_last_accounting() ==> forall|
                allocation: MemoryAllocationIdentifier,
            | #[trigger]
                self.account().fraction(allocation) == allocation_fraction(
                    self.state(),
                    self.dropped_memory_shards(),
                    allocation,
                ),
            forall|dropped: DroppedMemoryShardIdentifier| #[trigger]
                self.dropped_memory_shards().contains_key(dropped) ==> dropped.drop_epoch
                    != self.next_drop_epoch(),
    ;

    /// Shows that another address space has a different identity.
    proof fn lemma_identity_is_unique(tracked &mut self, tracked other: &Self)
        ensures
            *final(self) == *old(self),
            final(self).capability().identity() != other.capability().identity(),
    ;

    /// Borrows the address space's token.
    proof fn borrow_token(tracked &self) -> (tracked token: &<MemoryWriterOf<
        Memory,
    > as MemoryWriter>::AddressSpaceToken)
        ensures
            token.identity() == self.capability().identity(),
            token.relevant_turns() == self.relevant_turns(),
    ;

    /// Adds a turn to the relevant turns of the address space.
    proof fn add_relevant_turn(
        tracked &mut self,
        tracked memory_writer: &mut MemoryWriterOf<Memory>,
        turn: AccessTurnLoc,
    )
        requires
            old(memory_writer).writer_state().has_all_membership(old(self).capability().identity()),
        ensures
            final(self).state() == old(self).state(),
            final(self).capability() == old(self).capability(),
            final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers(),
            final(self).dropped_memory_shards() == old(self).dropped_memory_shards(),
            final(self).next_drop_epoch() == old(self).next_drop_epoch(),
            final(self).account() == old(self).account(),
            final(self).kept_membership_fraction() == old(self).kept_membership_fraction(),
            final(self).relevant_turns() == old(self).relevant_turns().insert(turn),
            !final(self).is_unchanged_since_last_accounting(),
            wcontainers_memory_write_logs::memory_writer::is_relevant_turn_added(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                old(self).capability().identity(),
                turn,
            ),
    ;

    /// Gives all the membership that the address space keeps to the memory writer.
    proof fn give_membership(tracked &mut self, tracked memory_writer: &mut MemoryWriterOf<Memory>)
        requires
            old(self).kept_membership_fraction() > 0real,
        ensures
            final(self).state() == old(self).state(),
            final(self).capability() == old(self).capability(),
            final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers(),
            final(self).dropped_memory_shards() == old(self).dropped_memory_shards(),
            final(self).next_drop_epoch() == old(self).next_drop_epoch(),
            final(self).account() == old(self).account(),
            final(self).kept_membership_fraction() == 0real,
            final(self).relevant_turns() == old(self).relevant_turns(),
            !final(self).is_unchanged_since_last_accounting(),
            exists|joined: AddressSpaceMembership| #[trigger]
                wcontainers_memory_write_logs::memory_writer::is_membership_begun(
                    final(memory_writer).writer_state(),
                    old(memory_writer).writer_state(),
                    old(self).capability().identity(),
                    joined,
                ) && joined.membership_fraction == old(self).kept_membership_fraction()
                    && joined.relevant_turns == old(self).relevant_turns(),
    ;

    /// Keeps a membership of the address space that no memory writer holds.
    proof fn keep_membership(
        tracked &mut self,
        tracked token: <MemoryWriterOf<Memory> as MemoryWriter>::AddressSpaceMembershipToken,
    )
        requires
            token.address_space() == old(self).capability().identity(),
        ensures
            final(self).state() == old(self).state(),
            final(self).capability() == old(self).capability(),
            final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers(),
            final(self).dropped_memory_shards() == old(self).dropped_memory_shards(),
            final(self).next_drop_epoch() == old(self).next_drop_epoch(),
            final(self).account() == old(self).account(),
            final(self).kept_membership_fraction() == old(self).kept_membership_fraction()
                + token.membership().membership_fraction,
            final(self).relevant_turns() == old(self).relevant_turns(),
            !final(self).is_unchanged_since_last_accounting(),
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
            permissions.data is ReadWrite ==> allows_every_write(
                old(self).state().index(*address).backing.spec_view_target().attachment,
            ),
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
                        &&& wcontainers_memory_write_logs::allocation_ownership::is_divided_into(
                            shard.backing.spec_view_target().attachment,
                            first.backing.spec_view_target().attachment,
                            second.backing.spec_view_target().attachment,
                        )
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
            final(self).account() == old(self).account(),
            final(self).kept_membership_fraction() == old(self).kept_membership_fraction(),
            final(self).relevant_turns() == old(self).relevant_turns(),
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
pub open spec fn shard_is_outside_ranges(
    start: u64,
    shard: MemoryShard<impl VolatileBytes>,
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
pub open spec fn memory_shards_lie_within(
    shards: Map<u64, MemoryShard<impl VolatileBytes>>,
    length: u64,
) -> bool {
    forall|start: u64| #[trigger]
        shards.contains_key(start) ==> start + shards.index(start).backing.spec_view_target().length
            <= length
}

pub open spec fn shards_are_disjoint(shards: Map<u64, MemoryShard<impl VolatileBytes>>) -> bool {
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
pub open spec fn memory_shards_allocation_share<Key>(
    shards: vstd::multiset::Multiset<(Key, MemoryShard<impl VolatileBytes>)>,
    allocation: wcontainers_memory_write_logs::memory_allocation::MemoryAllocationIdentifier,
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

/// The fraction of the allocation that an address space's memory shards and dropped memory shards have together.
pub open spec fn allocation_fraction<MemoryView: VolatileBytes>(
    shards: Map<u64, MemoryShard<MemoryView>>,
    dropped: Map<DroppedMemoryShardIdentifier, MemoryShard<MemoryView>>,
    allocation: wcontainers_memory_write_logs::memory_allocation::MemoryAllocationIdentifier,
) -> real {
    memory_shards_allocation_share(
        vstd::multiset::Multiset::from_set(shards.kv_pairs()),
        allocation,
    ) + memory_shards_allocation_share(
        vstd::multiset::Multiset::from_set(dropped.kv_pairs()),
        allocation,
    )
}

/// Whether the memory shard is of an attachment to the address space, and its writer policy allows every write through it when it is writable.
pub open spec fn may_be_placed_in(
    shard: MemoryShard<impl VolatileBytes>,
    address_space: AddressSpaceLoc,
) -> bool {
    let attachment = shard.backing.spec_view_target().attachment;
    &&& attachment.identifier.address_space == address_space
    &&& shard.permissions.data is ReadWrite ==> allows_every_write(attachment)
}

/// Whether the writer policy of the attachment's allocation allows every write through the attachment.
pub open spec fn allows_every_write(attachment: AllocationAttachmentFraction) -> bool {
    let allocation = attachment.ownership.allocation;
    forall|write: ByteValue|
        write.attachment == attachment.identifier && write.policy_epoch == allocation.policy_epoch
            ==> #[trigger] (allocation.policy.allows)(write)
}

/// Whether a shard that starts at `start` contains an address.
pub open spec fn contains_address(
    start: u64,
    shard: MemoryShard<impl VolatileBytes>,
    address: u64,
) -> bool {
    start <= address < start + shard.backing.spec_view_target().length
}

/// Whether a shard that starts at `start` holds the `length` bytes from an address and its permissions allow an access.
pub open spec fn shard_allows_access(
    start: u64,
    shard: MemoryShard<impl VolatileBytes>,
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
