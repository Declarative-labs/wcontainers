// One memory writer: its membership of each address space it belongs to, and all its writes in order. Each step
// here takes the membership that the step is about, runs the step of `allocation_tokens.rs` on it, and says what
// that did to the memory writer as the interface names it.
use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPointsTo};
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceLoc, AllocationAttachment, AllocationAttachmentFraction,
    AllocationOwnershipFraction,
};
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::writer_policy::WriterPolicy;
use wcontainers_memory_write_logs::*;

use crate::allocation_tokens::{
    AllocationRecord, AttachmentToken, EndedState, MemberState, OwnershipToken, TurnToken,
};
use crate::log_core::*;
use crate::membership::*;

verus! {

/// One memory writer: the entry that is its identity, its memberships by address space, and all its writes in order.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct WriterState {
    /// The one entry of a map that nothing else has, whose location is the memory writer's identity.
    pub(crate) tracked identity: GhostPointsTo<(), ()>,
    pub(crate) tracked members: Map<AddressSpaceLoc, MemberState>,
    pub(crate) ghost writes: Seq<ByteValue>,
}

impl WriterState {
    /// Whether each membership is under the identity of its own address space, and the identity's entry is the one of its attach.
    pub(crate) open spec fn is_kept(self) -> bool {
        &&& self.identity.key() == ()
        &&& forall|address_space: AddressSpaceLoc| #[trigger]
            self.members.contains_key(address_space) ==> self.members.index(
                address_space,
            ).address_space() == address_space
    }

    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        self.is_kept()
    }

    /// What the memory writer says.
    pub(crate) open spec fn view(self) -> MemoryWriterState {
        MemoryWriterState {
            identity: MemoryWriterLoc(self.identity.id()),
            write_log_sequence: self.writes,
            memberships: Map::new(
                self.members.dom(),
                |address_space: AddressSpaceLoc| self.members.index(address_space)@,
            ),
        }
    }

    /// Shows that the memory writer with one membership put in place of the one it had says the same but for that membership.
    proof fn lemma_view_with_member(self, before: Self, address_space: AddressSpaceLoc)
        requires
            self.members == before.members.remove(address_space).insert(
                address_space,
                self.members.index(address_space),
            ),
            self.writes == before.writes,
            self.identity == before.identity,
        ensures
            self@ == (MemoryWriterState {
                memberships: before@.memberships.insert(
                    address_space,
                    self.members.index(address_space)@,
                ),
                ..before@
            }),
    {
        assert(self@.memberships =~= before@.memberships.insert(
            address_space,
            self.members.index(address_space)@,
        ));
    }

    /// Makes a memory writer with an identity of its own, which has written nothing and belongs to no address space.
    pub(crate) proof fn new() -> (tracked state: Self)
        ensures
            state@.write_log_sequence == Seq::<ByteValue>::empty(),
            state@.memberships == Map::<AddressSpaceLoc, AddressSpaceMembership>::empty(),
    {
        let tracked (mut map, _) = GhostMapAuth::<(), ()>::new(Map::empty());
        let tracked identity = map.insert((), ());
        let tracked state = WriterState {
            identity,
            members: Map::tracked_empty(),
            writes: Seq::empty(),
        };
        assert(state@.memberships =~= Map::<AddressSpaceLoc, AddressSpaceMembership>::empty());
        state
    }

    /// Shows that two memory writers have two identities.
    pub(crate) proof fn lemma_memory_writers_are_two(tracked &mut self, tracked other: &Self)
        ensures
            *final(self) == *old(self),
            old(self)@.identity != other@.identity,
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        if self.identity.id() == other.identity.id() {
            self.identity.disjoint(&other.identity);
            assert(false);
        }
    }

    /// Begins the memory writer's membership of the address space of a membership that no memory writer holds.
    pub(crate) proof fn begin_membership(tracked &mut self, tracked given: EndedState)
        requires
            !old(self)@.belongs_to(given.address_space()),
        ensures
            final(self)@ == (MemoryWriterState {
                memberships: old(self)@.memberships.insert(
                    given.address_space(),
                    membership_begun_with(given.said),
                ),
                ..old(self)@
            }),
    {
        use_type_invariant(&*self);
        let address_space = given.address_space();
        let tracked member = MemberState::begin(given);
        self.members.tracked_insert(address_space, member);
        assert(self@.memberships =~= old(self)@.memberships.insert(
            address_space,
            membership_begun_with(given.said),
        ));
    }

    /// Splits off a positive part of the memory writer's fraction of the address space's membership, for a memory writer that starts there.
    pub(crate) proof fn split_membership_to(
        tracked &mut self,
        address_space: AddressSpaceLoc,
    ) -> (tracked given: EndedState)
        requires
            old(self)@.belongs_to(address_space),
        ensures
            given.address_space() == address_space,
            is_membership_split(final(self)@, old(self)@, address_space, given.said),
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked given = member.split_membership();
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        given
    }

    /// Ends the memory writer's membership of the address space, and returns what it held there.
    pub(crate) proof fn end_membership(
        tracked &mut self,
        address_space: AddressSpaceLoc,
    ) -> (tracked ended: EndedState)
        requires
            old(self)@.belongs_to(address_space),
        ensures
            ended.address_space() == address_space,
            ended.said == old(self)@.membership(address_space),
            final(self)@ == (MemoryWriterState {
                memberships: old(self)@.memberships.remove(address_space),
                ..old(self)@
            }),
    {
        use_type_invariant(&*self);
        let tracked member = self.members.tracked_remove(address_space);
        let tracked ended = member.into_ended();
        assert(self@.memberships =~= old(self)@.memberships.remove(address_space));
        ended
    }

    /// Adds a membership no memory writer holds to the memory writer's membership of its address space.
    pub(crate) proof fn combine_membership(
        tracked &mut self,
        address_space: AddressSpaceLoc,
        tracked given: EndedState,
    )
        requires
            old(self)@.belongs_to(address_space),
            given.address_space() == address_space,
        ensures
            is_membership_begun(final(self)@, old(self)@, address_space, given.said),
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.join_ended(given);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
    }

    /// Shows that the memory writer's fraction of the address space of a membership no memory writer holds is positive, and at most 1 with it.
    pub(crate) proof fn lemma_membership_fraction_is_bounded(
        tracked &mut self,
        tracked given: &EndedState,
    )
        ensures
            final(self)@ == old(self)@,
            0real < given.said.membership_fraction,
            old(self)@.belongs_to(given.address_space()) ==> {
                &&& 0real < old(self)@.membership(given.address_space()).membership_fraction
                &&& old(self)@.membership(given.address_space()).membership_fraction
                    + given.said.membership_fraction <= 1real
            },
    {
        use_type_invariant(&*self);
        let address_space = given.address_space();
        given.lemma_fraction_is_positive();
        if self.members.contains_key(address_space) {
            let tracked mut member = self.members.tracked_remove(address_space);
            member.lemma_membership_fraction_is_bounded(given);
            self.members.tracked_insert(address_space, member);
            assert(self.members =~= old(self).members);
        }
    }

    /// Gives the memory writer the turn through its membership of the address space.
    pub(crate) proof fn accept_turn(
        tracked &mut self,
        address_space: AddressSpaceLoc,
        tracked turn: TurnToken,
    )
        requires
            old(self)@.belongs_to(address_space),
        ensures
            final(self)@ == old(self)@.with_turns(
                address_space,
                old(self)@.membership(address_space).turns.insert(turn.allocation()),
            ),
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.accept_turn(turn);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
    }

    /// Takes the turn of the allocation from the memory writer's membership of the address space.
    pub(crate) proof fn give_turn(
        tracked &mut self,
        address_space: AddressSpaceLoc,
        allocation: MemoryAllocationLoc,
    ) -> (tracked turn: TurnToken)
        requires
            old(self)@.has_turn(address_space, allocation),
        ensures
            turn.allocation() == allocation,
            final(self)@ == old(self)@.with_turns(
                address_space,
                old(self)@.membership(address_space).turns.remove(allocation),
            ),
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked turn = member.give_turn(allocation);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        turn
    }

    /// Shows that two memory writers never both have the turn of one allocation.
    pub(crate) proof fn lemma_turn_is_one(
        tracked &mut self,
        tracked other: &Self,
        address_space: AddressSpaceLoc,
        other_address_space: AddressSpaceLoc,
        allocation: MemoryAllocationLoc,
    )
        requires
            old(self)@.has_turn(address_space, allocation),
            other@.has_turn(other_address_space, allocation),
        ensures
            false,
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.lemma_turn_is_one(other.members.tracked_borrow(other_address_space), allocation);
    }

    /// Shows that the interface's statements about the memory writer in the attachment's allocation are those about its membership there.
    pub(crate) proof fn lemma_membership_says(self, attachment: AllocationAttachmentFraction)
        requires
            self@.belongs_to(attachment.identifier.address_space),
        ensures
            has_exclusive_access(self@, attachment) == member_has_exclusive_access(
                self.members.index(attachment.identifier.address_space)@,
                attachment.ownership,
                attachment.identifier.address_space,
            ),
            is_checkpointed(self@, attachment) == member_is_checkpointed(
                self.members.index(attachment.identifier.address_space)@,
                attachment.ownership,
                attachment.identifier.address_space,
            ),
            has_exclusive_access_since_checkpoint(self@, attachment)
                == member_has_exclusive_access_since_checkpoint(
                self.members.index(attachment.identifier.address_space)@,
                attachment.ownership,
                attachment.identifier.address_space,
            ),
            forall|logs: WriterEventLogs|
                #![trigger logs_have_log(logs, self@, attachment)]
                logs_have_log(logs, self@, attachment) == member_logs_have_log(
                    logs,
                    self.members.index(attachment.identifier.address_space)@,
                    attachment.ownership.allocation.identifier.location,
                ),
            forall|logs: WriterEventLogs|
                #![trigger are_logs_of_exclusive_writer(logs, self@, attachment)]
                are_logs_of_exclusive_writer(logs, self@, attachment)
                    == member_are_logs_of_exclusive_writer(
                    logs,
                    self.members.index(attachment.identifier.address_space)@,
                    attachment.ownership,
                ),
    {
        let membership = self.members.index(attachment.identifier.address_space)@;
        assert(self@.membership(attachment.identifier.address_space) == membership);
        lemma_exclusive_access_is_member_exclusive_access(self@, attachment);
    }

    /// Attaches a new allocation to an address space the memory writer belongs to, where its log begins and counts no other.
    pub(crate) proof fn attach_first(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked ownership: OwnershipToken,
        address_space: AddressSpaceLoc,
        coherence: Coherence,
    ) -> (tracked attachment: AttachmentToken)
        requires
            old(central).is_kept(),
            old(central).id() == ownership@.allocation.identifier.location,
            ownership@.is_whole_and_never_attached(),
            old(self)@.belongs_to(address_space),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            logs_have_log(final(central).logs(), final(self)@, attachment@),
            attachment@.attachment_fraction == 1real,
            attachment@.identifier.allocation == ownership@.allocation.identifier,
            attachment@.identifier.address_space == address_space,
            attachment@.identifier.coherence == coherence,
            attachment@.ownership == (AllocationOwnershipFraction {
                attachments: ISet::<AllocationAttachment>::empty().insert(attachment@.identifier),
                ..ownership@
            }),
            !old(self)@.membership(address_space).logs.contains_key(
                ownership@.allocation.identifier.location,
            ),
            adds_non_exclusive_checkpoints(
                old(central).logs(),
                final(central).logs(),
                final(self)@,
                old(self)@,
                attachment@,
            ),
            is_after_checkpoint(final(self)@, old(self)@, attachment@),
            forall|other: MemoryWriterIdentifier|
                other != final(self)@.membership(address_space).identifier(
                    ownership@.allocation.identifier.location,
                ) ==> #[trigger] count(
                    final(self)@.membership(address_space).log(
                        ownership@.allocation.identifier.location,
                    ).counts(),
                    other,
                ) == 0,
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked attachment = member.attach_first(central, ownership, coherence);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        old(self).lemma_membership_says(attachment@);
        self.lemma_membership_says(attachment@);
        lemma_counted_checkpoints_are_beside_others(
            old(central).logs(),
            central.logs(),
            self@,
            old(self)@,
            attachment@,
        );
        attachment
    }

    /// Records that the log of a membership that ended is sealed in the attachment's allocation, after a checkpoint of the memory writer.
    pub(crate) proof fn observe_seal(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        tracked ended: &EndedState,
    )
        requires
            old(central).is_kept(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            old(self)@.belongs_to(attachment@.identifier.address_space),
            ended.said.logs.contains_key(attachment@.ownership.allocation.identifier.location),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            logs_have_log(final(central).logs(), final(self)@, attachment@),
            knows_sealed_log(final(self)@, old(self)@, attachment@, ended.said),
            adds_non_exclusive_checkpoints(
                old(central).logs(),
                final(central).logs(),
                final(self)@,
                old(self)@,
                attachment@,
            ),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let allocation = attachment@.ownership.allocation.identifier.location;
        let tracked mut member = self.members.tracked_remove(address_space);
        let before = member@;
        member.checkpoint_and_observe_seal(central, attachment, ended);
        let now = member@;
        self.members.tracked_insert(address_space, member);
        let middle = choose|middle: AddressSpaceMembership| #[trigger]
            member_is_after_checkpoint(
                middle,
                before,
                attachment@.ownership,
                address_space,
                attachment@.identifier,
            ) && member_knows_sealed_log(now, middle, allocation, ended.said);
        let checkpointed = MemoryWriterState {
            memberships: old(self)@.memberships.insert(address_space, middle),
            ..old(self)@
        };
        assert(old(self)@.membership(address_space) == before);
        assert(checkpointed.membership(address_space) == middle);
        lemma_exclusive_access_is_member_exclusive_access(old(self)@, attachment@);
        lemma_exclusive_access_is_member_exclusive_access(checkpointed, attachment@);
        assert(is_after_checkpoint(checkpointed, old(self)@, attachment@));
        assert(self@.memberships =~= checkpointed.memberships.insert(address_space, now));
        assert(self@.membership(address_space) == now);
        lemma_exclusive_access_is_member_exclusive_access(self@, attachment@);
        lemma_counted_checkpoints_are_beside_others(
            old(central).logs(),
            central.logs(),
            self@,
            old(self)@,
            attachment@,
        );
    }

    /// Records the checkpoint that the memory writer's evidence gives it in the attachment's allocation.
    pub(crate) proof fn observe_checkpoint(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            may_access(old(self)@, attachment@),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            is_after_checkpoint(final(self)@, old(self)@, attachment@),
            logs_have_log(final(central).logs(), final(self)@, attachment@),
            adds_non_exclusive_checkpoints(
                old(central).logs(),
                final(central).logs(),
                final(self)@,
                old(self)@,
                attachment@,
            ),
            logs_extend(
                final(central).logs(),
                final(self)@.membership(
                    attachment@.identifier.address_space,
                ).known_sealed_logs.index(attachment@.ownership.allocation.identifier.location),
            ),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let tracked mut member = self.members.tracked_remove(address_space);
        member.observe_checkpoint(central, attachment);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        old(self).lemma_membership_says(attachment@);
        self.lemma_membership_says(attachment@);
        lemma_counted_checkpoints_are_beside_others(
            old(central).logs(),
            central.logs(),
            self@,
            old(self)@,
            attachment@,
        );
    }

    /// Records the given write of the memory writer through the attachment's bytes.
    pub(crate) proof fn observe_write(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        position: nat,
        value: u8,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            is_checkpointed(old(self)@, attachment@),
            logs_have_log(old(central).logs(), old(self)@, attachment@),
            (attachment@.ownership.allocation.policy.allows)(
                write_through(old(self)@, attachment@, position, value),
            ),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(self)@ == with_event(
                old(self)@,
                attachment@,
                WriterEvent::Write(write_through(old(self)@, attachment@, position, value)),
            ),
            logs_have_log(final(central).logs(), final(self)@, attachment@),
            ({
                let membership = final(self)@.membership(attachment@.identifier.address_space);
                final(central).logs() == old(central).logs().insert(
                    membership.identifier(old(central).id()),
                    membership.log(old(central).id()),
                )
            }),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let write = write_through(old(self)@, attachment@, position, value);
        old(self).lemma_membership_says(attachment@);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.observe_write(
            central,
            attachment,
            position,
            value,
            MemoryWriterLoc(self.identity.id()),
        );
        self.members.tracked_insert(address_space, member);
        assert(self@.membership(address_space) == member@);
        self.writes = self.writes.push(write);
        let expected = with_event(old(self)@, attachment@, WriterEvent::Write(write));
        assert(self@.memberships =~= expected.memberships);
        self.lemma_membership_says(attachment@);
    }

    /// Adds the memory writer's read of the value through coherent bytes to its log, and gives the read's promise.
    pub(crate) proof fn observe_read(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        position: nat,
        value: u8,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            attachment@.identifier.coherence is Coherent,
            is_checkpointed(old(self)@, attachment@),
            logs_have_log(old(central).logs(), old(self)@, attachment@),
            has_exclusive_access(old(self)@, attachment@) && !has_non_coherent_write(
                old(central).logs(),
                attachment@.ownership.allocation.policy_epoch,
            ) ==> is_possible_value(
                old(central).logs(),
                followed(
                    old(self)@.membership(attachment@.identifier.address_space).log(
                        old(central).id(),
                    ),
                    old(self)@.membership(attachment@.identifier.address_space).identifier(
                        old(central).id(),
                    ),
                ),
                attachment@.ownership.allocation,
                position,
                value,
            ),
            !has_exclusive_access(old(self)@, attachment@)
                ==> crate::memory_allocation::read_was_possible(
                attachment@.ownership.allocation.policy.allows,
                old(self)@.membership(attachment@.identifier.address_space).identifier(
                    old(central).id(),
                ),
                old(self)@.membership(attachment@.identifier.address_space).log(old(central).id()),
                old(self)@.membership(attachment@.identifier.address_space).known_sealed_logs.index(
                    old(central).id(),
                ),
                attachment@.ownership.allocation,
                position,
                value,
            ),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            read_is_logged(final(self)@, old(self)@, attachment@, position, value),
            ({
                let membership = final(self)@.membership(attachment@.identifier.address_space);
                final(central).logs() == old(central).logs().insert(
                    membership.identifier(old(central).id()),
                    membership.log(old(central).id()),
                )
            }),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let ownership = attachment@.ownership;
        let allocation = ownership.allocation.identifier.location;
        old(self).lemma_membership_says(attachment@);
        let before = old(self).members.index(address_space)@;
        assert(old(self)@.membership(address_space) == before);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.observe_read(
            central,
            attachment,
            position,
            value,
            MemoryWriterLoc(self.identity.id()),
        );
        let after = member@;
        self.members.tracked_insert(address_space, member);
        assert(self@.membership(address_space) == after);
        let log = before.log(allocation);
        let exclusive = member_has_exclusive_access(before, ownership, address_space);
        let read = member_write_through_read(
            ownership,
            attachment@.identifier,
            old(self)@.identity,
            position,
            value,
        );
        assert(read == write_through(old(self)@, attachment@, position, value));
        let logs = choose|logs: WriterEventLogs| #[trigger]
            logs_allow_read(
                logs,
                ownership.allocation.policy.allows,
                before.identifier(allocation),
                log,
                before.known_sealed_logs.index(allocation),
                ownership.allocation,
                position,
                value,
            ) && {
                &&& after == if exclusive && has_non_coherent_write(
                    logs,
                    ownership.allocation.policy_epoch,
                ) {
                    before
                } else {
                    member_with_event(before, allocation, WriterEvent::Read(read))
                }
                &&& exclusive ==> member_are_logs_of_exclusive_writer(logs, before, ownership)
            };
        let expected = if has_exclusive_access(old(self)@, attachment@) && has_non_coherent_write(
            logs,
            ownership.allocation.policy_epoch,
        ) {
            old(self)@
        } else {
            with_event(old(self)@, attachment@, WriterEvent::Read(read))
        };
        assert(self@.memberships =~= expected.memberships);
        assert(self@ == expected);
        assert(has_exclusive_access(old(self)@, attachment@) ==> are_logs_of_exclusive_writer(
            logs,
            old(self)@,
            attachment@,
        ));
    }

    /// Replaces the writer policy of the allocation, by a memory writer with exclusive access there with all of the attachment.
    pub(crate) proof fn replace_policy(
        tracked &self,
        tracked central: &mut AllocationRecord,
        tracked attachment: AttachmentToken,
        policy: WriterPolicy,
    ) -> (tracked replaced: AttachmentToken)
        requires
            old(central).is_kept(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            attachment@.attachment_fraction == 1real,
            may_replace_policy(self@, attachment@),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(central).logs() == old(central).logs(),
            is_policy_replaced(replaced@, attachment@, self@, policy, old(central).logs()),
    {
        use_type_invariant(self);
        let address_space = attachment@.identifier.address_space;
        let before = attachment@;
        self.lemma_membership_says(before);
        let tracked member = self.members.tracked_borrow(address_space);
        let tracked replaced = member.replace_policy(central, attachment, policy);
        assert(is_policy_replaced(replaced@, before, self@, policy, old(central).logs()));
        replaced
    }

    /// Shows that the logs of an allocation the memory writer has exclusive access to since its checkpoint are its own log and sealed ones.
    pub(crate) proof fn lemma_exclusive_access_knows_the_logs(
        tracked &self,
        tracked central: &AllocationRecord,
        tracked attachment: &AttachmentToken,
    )
        requires
            central.is_kept(),
            central.id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            has_exclusive_access_since_checkpoint(self@, attachment@),
        ensures
            are_logs_of_exclusive_writer(central.logs(), self@, attachment@),
    {
        use_type_invariant(self);
        let address_space = attachment@.identifier.address_space;
        self.lemma_membership_says(attachment@);
        let tracked member = self.members.tracked_borrow(address_space);
        member.lemma_exclusive_access_knows_the_logs(central, attachment)
    }

    /// Shows that the logs have the memory writer's log in the attachment's allocation as it has it, when its latest checkpoint there was made beside others through this attachment.
    pub(crate) proof fn lemma_log_kept_without_exclusive_access(
        tracked &self,
        tracked central: &AllocationRecord,
        tracked attachment: &AttachmentToken,
    )
        requires
            central.is_kept(),
            central.id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            self@.belongs_to(attachment@.identifier.address_space),
            self@.membership(attachment@.identifier.address_space).non_exclusive_checkpoints.get(
                attachment@.ownership.allocation.identifier.location,
            ) == Some(attachment@.identifier),
        ensures
            logs_have_log(central.logs(), self@, attachment@),
    {
        use_type_invariant(self);
        let address_space = attachment@.identifier.address_space;
        self.lemma_membership_says(attachment@);
        let tracked member = self.members.tracked_borrow(address_space);
        member.lemma_log_kept_without_exclusive_access(central, attachment);
    }

    /// Shows that a memory writer with exclusive access to an allocation and one with an attachment of it in its address space are never both there.
    pub(crate) proof fn lemma_exclusive_access_excludes_other_writers(
        tracked &mut self,
        tracked central: &AllocationRecord,
        tracked attachment: &AttachmentToken,
        tracked other: &Self,
        tracked other_attachment: &AttachmentToken,
    )
        requires
            central.is_kept(),
            central.id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            other_attachment@.owns_its_allocation(),
            has_exclusive_access(old(self)@, attachment@),
            other_attachment@.ownership.allocation.identifier.location
                == attachment@.ownership.allocation.identifier.location,
            other@.belongs_to(other_attachment@.identifier.address_space),
        ensures
            false,
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        let address_space = attachment@.identifier.address_space;
        old(self).lemma_membership_says(attachment@);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked other_member = other.members.tracked_borrow(
            other_attachment@.identifier.address_space,
        );
        member.lemma_exclusive_access_excludes_other_writers(
            central,
            attachment,
            other_member,
            other_attachment,
        );
    }
}

/// Shows that the memory writer has exclusive access to the attachment's allocation exactly when its membership of the attachment's address space is.
pub(crate) proof fn lemma_exclusive_access_is_member_exclusive_access(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
)
    requires
        writer_state.belongs_to(attachment.identifier.address_space),
    ensures
        member_has_exclusive_access(
            writer_state.membership(attachment.identifier.address_space),
            attachment.ownership,
            attachment.identifier.address_space,
        ) ==> has_exclusive_access(writer_state, attachment),
        has_exclusive_access(writer_state, attachment) ==> member_has_exclusive_access(
            writer_state.membership(attachment.identifier.address_space),
            attachment.ownership,
            attachment.identifier.address_space,
        ),
{
}

/// Shows that checkpoints added by the counting rule for the memory writer's own log are made beside others as the interface says.
pub(crate) proof fn lemma_counted_checkpoints_are_beside_others(
    before: WriterEventLogs,
    after: WriterEventLogs,
    writer_state: MemoryWriterState,
    previous: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
)
    requires
        writer_state.belongs_to(attachment.identifier.address_space),
        adds_only_checkpoints_to_logs(before, after),
        ({
            let then = previous.membership(attachment.identifier.address_space);
            let allocation = attachment.ownership.allocation.identifier.location;
            let own = writer_state.membership(attachment.identifier.address_space).identifier(
                allocation,
            );
            before.contains_key(own) ==> then.logs.contains_key(allocation) && then.identifier(
                allocation,
            ) == own
        }),
        ({
            let membership = writer_state.membership(attachment.identifier.address_space);
            let allocation = attachment.ownership.allocation.identifier.location;
            adds_counted_checkpoints(
                before,
                after,
                if member_has_exclusive_access(
                    membership,
                    attachment.ownership,
                    attachment.identifier.address_space,
                ) {
                    set![membership.identifier(allocation)]
                } else {
                    Set::empty()
                },
                membership.identifier(allocation),
                membership.known_sealed_logs.index(allocation),
            )
        }),
    ensures
        adds_non_exclusive_checkpoints(before, after, writer_state, previous, attachment),
{
    reveal(adds_counted_checkpoints);
    lemma_exclusive_access_is_member_exclusive_access(writer_state, attachment);
}

/// Whether the later memory writer is the earlier one after a checkpoint in the attachment's allocation, and knows an ended membership's sealed log.
pub(crate) open spec fn knows_sealed_log(
    after: MemoryWriterState,
    before: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    ended: AddressSpaceMembership,
) -> bool {
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let now = after.membership(address_space);
    let log = ended.identifier(allocation);
    let sealed = now.known_sealed_logs.index(allocation).index(log);
    exists|checkpointed: MemoryWriterState| #[trigger]
        is_after_checkpoint(checkpointed, before, attachment) && {
            let then = checkpointed.membership(address_space);
            &&& after == (MemoryWriterState {
                memberships: checkpointed.memberships.insert(address_space, now),
                ..checkpointed
            })
            &&& now == (AddressSpaceMembership {
                known_sealed_logs: then.known_sealed_logs.insert(
                    allocation,
                    then.known_sealed_logs.index(allocation).insert(log, sealed),
                ),
                ..then
            })
            &&& sealed.is_sealed()
            &&& adds_only_checkpoints(ended.log(allocation)@, sealed@)
        }
}

} // verus!
