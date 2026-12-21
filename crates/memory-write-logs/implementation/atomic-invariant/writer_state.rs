// One memory writer: its membership of each address space it belongs to, and all its writes in order. Each step
// here takes the membership that the step is about, runs the step of `allocation_tokens.rs` on it, and says what
// that did to the memory writer as the interface names it.
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPointsTo};
use vstd::resource::Loc;
use wcontainers_memory_write_logs::allocation_ownership::{
    AllocationAttachment, AllocationAttachmentFraction, AllocationOwnershipFraction,
};
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::*;

use crate::allocation_tokens::{
    AttachmentToken, EndedState, MemberState, OpenedLogs, OwnershipToken,
};
use crate::membership::*;

verus! {

/// One memory writer: the entry that is its identity, its memberships by address space, and all its writes in order.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct WriterState {
    /// The one entry of a map that nothing else has, whose location is the memory writer's identity.
    pub(crate) tracked identity: GhostPointsTo<(), ()>,
    pub(crate) tracked members: Map<Loc, MemberState>,
    pub(crate) ghost writes: Seq<ByteValue>,
}

impl WriterState {
    /// Whether each membership is under the identity of its own address space, and the identity's entry is the one of its attach.
    pub(crate) open spec fn is_kept(self) -> bool {
        &&& self.identity.key() == ()
        &&& forall|address_space: Loc| #[trigger]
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
            identity: self.identity.id(),
            write_log_sequence: self.writes,
            memberships: Map::new(
                self.members.dom(),
                |address_space: Loc| self.members.index(address_space)@,
            ),
        }
    }

    /// Shows that the memory writer with one membership put in place of the one it had says the same but for that membership.
    proof fn lemma_view_with_member(self, before: Self, address_space: Loc)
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
            state@.memberships == Map::<Loc, AddressSpaceMembership>::empty(),
    {
        let tracked (mut map, _) = GhostMapAuth::<(), ()>::new(Map::empty());
        let tracked identity = map.insert((), ());
        let tracked state = WriterState {
            identity,
            members: Map::tracked_empty(),
            writes: Seq::empty(),
        };
        assert(state@.memberships =~= Map::<Loc, AddressSpaceMembership>::empty());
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

    /// Begins the memory writer's membership of the tasks' address space.
    pub(crate) proof fn begin_membership(tracked &mut self, tracked tasks: EndedState)
        requires
            !old(self)@.belongs_to(tasks.address_space()),
        ensures
            final(self)@ == (MemoryWriterState {
                memberships: old(self)@.memberships.insert(
                    tasks.address_space(),
                    membership_begun_with(tasks.said),
                ),
                ..old(self)@
            }),
    {
        use_type_invariant(&*self);
        let address_space = tasks.address_space();
        let tracked member = MemberState::begin(tasks);
        self.members.tracked_insert(address_space, member);
        assert(self@.memberships =~= old(self)@.memberships.insert(
            address_space,
            membership_begun_with(tasks.said),
        ));
    }

    /// Takes a positive fraction of the memory writer's fraction of the address space's tasks, for a task that starts there.
    pub(crate) proof fn split_membership_to(tracked &mut self, address_space: Loc) -> (tracked tasks:
        EndedState)
        requires
            old(self)@.belongs_to(address_space),
        ensures
            tasks.address_space() == address_space,
            final(self)@ == (MemoryWriterState {
                memberships: old(self)@.memberships.insert(
                    address_space,
                    AddressSpaceMembership {
                        tasks: final(self)@.membership(address_space).tasks,
                        ..old(self)@.membership(address_space)
                    },
                ),
                ..old(self)@
            }),
            tasks.said == (AddressSpaceMembership {
                tasks: tasks.said.tasks,
                ..membership_of_new_address_space(address_space)
            }),
            forall|other: Loc| #[trigger]
                final(self)@.membership(address_space).tasks.index(other) + tasks.said.tasks.index(
                    other,
                ) == old(self)@.membership(address_space).tasks.index(other),
            forall|other: Loc|
                other != address_space ==> #[trigger] tasks.said.tasks.index(other) == 0real,
            0real < tasks.said.tasks.index(address_space) < old(self)@.membership(
                address_space,
            ).tasks.index(address_space),
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked tasks = member.split_tasks();
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        tasks
    }

    /// Ends the memory writer's membership of the address space, and returns what it had there.
    pub(crate) proof fn end_membership(tracked &mut self, address_space: Loc) -> (tracked tasks:
        EndedState)
        requires
            old(self)@.belongs_to(address_space),
        ensures
            tasks.address_space() == address_space,
            tasks.said == old(self)@.membership(address_space),
            final(self)@ == (MemoryWriterState {
                memberships: old(self)@.memberships.remove(address_space),
                ..old(self)@
            }),
    {
        use_type_invariant(&*self);
        let tracked member = self.members.tracked_remove(address_space);
        let tracked tasks = member.into_ended();
        assert(self@.memberships =~= old(self)@.memberships.remove(address_space));
        tasks
    }

    /// Joins tasks that are no memory writer's into the membership of the address space.
    pub(crate) proof fn combine_membership(tracked &mut self, address_space: Loc, tracked tasks: EndedState)
        requires
            old(self)@.belongs_to(address_space),
        ensures
            ({
                let before = old(self)@.membership(address_space);
                let after = final(self)@.membership(address_space);
                let joined = tasks.said;
                &&& final(self)@ == (MemoryWriterState {
                    memberships: old(self)@.memberships.insert(address_space, after),
                    ..old(self)@
                })
                &&& after == (AddressSpaceMembership {
                    tasks: after.tasks,
                    alone: Map::<Loc, ISet<AllocationAttachment>>::empty(),
                    ..before
                })
                &&& forall|other: Loc| #[trigger]
                    after.tasks.index(other) == before.tasks.index(other) + joined.tasks.index(
                        other,
                    )
                &&& forall|other: Loc|
                    joined.tasks.index(other) > 0real ==> #[trigger] after.tasks.index(other)
                        <= 1real
            }),
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.join_ended(tasks);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
    }

    /// Shows that the memory writer's fraction of the tasks' address space is positive when it belongs there, and at most 1 together with theirs.
    pub(crate) proof fn lemma_membership_fraction_is_bounded(tracked &mut self, tracked tasks: &EndedState)
        ensures
            final(self)@ == old(self)@,
            0real < tasks.said.tasks.index(tasks.address_space()),
            old(self)@.belongs_to(tasks.address_space()) ==> {
                &&& 0real < old(self)@.membership(tasks.address_space()).tasks.index(
                    tasks.address_space(),
                )
                &&& old(self)@.membership(tasks.address_space()).tasks.index(tasks.address_space())
                    + tasks.said.tasks.index(tasks.address_space()) <= 1real
            },
    {
        use_type_invariant(&*self);
        let address_space = tasks.address_space();
        tasks.lemma_fraction_is_positive();
        if self.members.contains_key(address_space) {
            let tracked mut member = self.members.tracked_remove(address_space);
            member.lemma_membership_fraction_is_bounded(tasks);
            self.members.tracked_insert(address_space, member);
            assert(self.members =~= old(self).members);
        }
    }

    /// Shows that the interface's statements about the memory writer in the attachment's allocation are those about its membership there.
    pub(crate) proof fn lemma_membership_says(self, attachment: AllocationAttachmentFraction)
        requires
            self@.belongs_to(attachment.identifier.address_space),
        ensures
            is_alone(self@, attachment) == member_is_alone(
                self.members.index(attachment.identifier.address_space)@,
                attachment.ownership,
            ),
            is_checkpointed(self@, attachment) == member_is_checkpointed(
                self.members.index(attachment.identifier.address_space)@,
                attachment.ownership,
            ),
            is_alone_since_checkpoint(self@, attachment) == member_is_alone_since_checkpoint(
                self.members.index(attachment.identifier.address_space)@,
                attachment.ownership,
            ),
            forall|logs: WriterEventLogs|
                #![trigger logs_have_log(logs, self@, attachment)]
                logs_have_log(logs, self@, attachment) == member_logs_have_log(
                    logs,
                    self.members.index(attachment.identifier.address_space)@,
                    attachment.ownership.id(),
                ),
            forall|logs: WriterEventLogs|
                #![trigger are_logs_of_alone_writer(logs, self@, attachment)]
                are_logs_of_alone_writer(logs, self@, attachment)
                    == member_are_logs_of_alone_writer(
                    logs,
                    self.members.index(attachment.identifier.address_space)@,
                    attachment.ownership,
                ),
    {
        let membership = self.members.index(attachment.identifier.address_space)@;
        assert(self@.membership(attachment.identifier.address_space) == membership);
    }

    /// Attaches a new allocation to an address space the memory writer belongs to, where its log begins and counts no other.
    pub(crate) proof fn attach_new_allocation(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked ownership: OwnershipToken,
        address_space: Loc,
        coherence: Coherence,
    ) -> (tracked attachment: AttachmentToken)
        requires
            ownership@.ownership_fraction == 1real,
            ownership@.attachments == ISet::<AllocationAttachment>::empty(),
            old(self)@.belongs_to(address_space),
        ensures
            attachment@.attachment_fraction == 1real,
            attachment@.identifier.address_space == address_space,
            attachment@.identifier.coherence == coherence,
            attachment@.ownership == (AllocationOwnershipFraction {
                attachments: ISet::<AllocationAttachment>::empty().insert(attachment@.identifier),
                ..ownership@
            }),
            !old(self)@.membership(address_space).logs.contains_key(ownership@.id()),
            is_after_checkpoint(final(self)@, old(self)@, attachment@),
            forall|other: MemoryWriterIdentifier|
                other != final(self)@.membership(address_space).identifier(ownership@.id())
                    ==> #[trigger] count(
                    final(self)@.membership(address_space).log(ownership@.id()).counts(),
                    other,
                ) == 0,
        opens_invariants [allocation_write_logs_namespace()]
    {
        use_type_invariant(&*self);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked attachment = member.attach_new_allocation(credit, ownership, coherence);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        old(self).lemma_membership_says(attachment@);
        self.lemma_membership_says(attachment@);
        attachment
    }

    /// Records that the log of tasks that left is closed in the attachment's allocation, after a checkpoint of the memory writer.
    pub(crate) proof fn observe_close_of_writers_that_left(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: &AttachmentToken,
        tracked tasks: &EndedState,
    )
        requires
            may_access(old(self)@, attachment@),
            tasks.said.logs.contains_key(attachment@.ownership.id()),
        ensures
            knows_closed_log_of_tasks_that_left(final(self)@, old(self)@, attachment@, tasks.said),
        opens_invariants [allocation_write_logs_namespace()]
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let allocation = attachment@.ownership.id();
        let tracked mut member = self.members.tracked_remove(address_space);
        let before = member@;
        member.checkpoint_and_observe_close_of_tasks(credit, attachment, tasks);
        let now = member@;
        self.members.tracked_insert(address_space, member);
        let middle = choose|middle: AddressSpaceMembership| #[trigger]
            member_is_after_checkpoint(middle, before, attachment@.ownership)
                && member_knows_closed_log(now, middle, allocation, tasks.said);
        let checkpointed = MemoryWriterState {
            memberships: old(self)@.memberships.insert(address_space, middle),
            ..old(self)@
        };
        assert(old(self)@.membership(address_space) == before);
        assert(checkpointed.membership(address_space) == middle);
        assert(is_after_checkpoint(checkpointed, old(self)@, attachment@));
        assert(self@.memberships =~= checkpointed.memberships.insert(address_space, now));
        assert(self@.membership(address_space) == now);
    }

    /// Records the checkpoint that the memory writer's evidence gives it in the attachment's allocation.
    pub(crate) proof fn observe_checkpoint(
        tracked &mut self,
        tracked opened: &mut OpenedLogs,
        tracked attachment: &AttachmentToken,
    )
        requires
            old(opened).id() == attachment@.ownership.id(),
            may_access(old(self)@, attachment@),
        ensures
            final(opened).id() == old(opened).id(),
            is_after_checkpoint(final(self)@, old(self)@, attachment@),
            logs_have_log(final(opened).logs(), final(self)@, attachment@),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let tracked mut member = self.members.tracked_remove(address_space);
        member.observe_checkpoint(opened, attachment);
        self.members.tracked_insert(address_space, member);
        self.lemma_view_with_member(*old(self), address_space);
        old(self).lemma_membership_says(attachment@);
        self.lemma_membership_says(attachment@);
    }

    /// Records the given write of the memory writer through the attachment's bytes.
    pub(crate) proof fn observe_write(
        tracked &mut self,
        tracked opened: &mut OpenedLogs,
        tracked attachment: &AttachmentToken,
        position: nat,
        value: u8,
    )
        requires
            old(opened).id() == attachment@.ownership.id(),
            is_checkpointed(old(self)@, attachment@),
            logs_have_log(old(opened).logs(), old(self)@, attachment@),
            (attachment@.ownership.allocation.policy.allows)(
                write_through(old(self)@, attachment@, position, value),
            ),
        ensures
            final(opened).id() == old(opened).id(),
            final(self)@ == with_event(
                old(self)@,
                attachment@,
                WriterEvent::Write(write_through(old(self)@, attachment@, position, value)),
            ),
            logs_have_log(final(opened).logs(), final(self)@, attachment@),
            ({
                let membership = final(self)@.membership(attachment@.identifier.address_space);
                final(opened).logs() == old(opened).logs().insert(
                    membership.identifier(old(opened).id()),
                    membership.log(old(opened).id()),
                )
            }),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let write = write_through(old(self)@, attachment@, position, value);
        old(self).lemma_membership_says(attachment@);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.observe_write(opened, attachment, position, value, self.identity.id());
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
        tracked opened: &mut OpenedLogs,
        tracked attachment: &AttachmentToken,
        position: nat,
        value: u8,
    )
        requires
            old(opened).id() == attachment@.ownership.id(),
            attachment@.identifier.coherence is Coherent,
            is_checkpointed(old(self)@, attachment@),
            logs_have_log(old(opened).logs(), old(self)@, attachment@),
            is_alone(old(self)@, attachment@) && !has_non_coherent_write(
                old(opened).logs(),
                attachment@.ownership.allocation.policy_epoch,
            ) ==> is_possible_value(
                old(opened).logs(),
                followed(
                    old(self)@.membership(attachment@.identifier.address_space).log(
                        old(opened).id(),
                    ),
                    old(self)@.membership(attachment@.identifier.address_space).identifier(
                        old(opened).id(),
                    ),
                ),
                attachment@.ownership.byte(position),
                value,
            ),
            !is_alone(old(self)@, attachment@) ==> crate::memory_allocation::read_was_possible(
                attachment@.ownership.allocation.policy.allows,
                old(self)@.membership(attachment@.identifier.address_space).identifier(
                    old(opened).id(),
                ),
                old(self)@.membership(attachment@.identifier.address_space).log(old(opened).id()),
                old(self)@.membership(attachment@.identifier.address_space).known.index(
                    old(opened).id(),
                ),
                attachment@.ownership.byte(position),
                value,
            ),
        ensures
            final(opened).id() == old(opened).id(),
            read_is_logged(final(self)@, old(self)@, attachment@, position, value),
            ({
                let membership = final(self)@.membership(attachment@.identifier.address_space);
                final(opened).logs() == old(opened).logs().insert(
                    membership.identifier(old(opened).id()),
                    membership.log(old(opened).id()),
                )
            }),
    {
        use_type_invariant(&*self);
        let address_space = attachment@.identifier.address_space;
        let ownership = attachment@.ownership;
        let allocation = ownership.id();
        old(self).lemma_membership_says(attachment@);
        let before = old(self).members.index(address_space)@;
        assert(old(self)@.membership(address_space) == before);
        let tracked mut member = self.members.tracked_remove(address_space);
        member.observe_read(opened, attachment, position, value, self.identity.id());
        let after = member@;
        self.members.tracked_insert(address_space, member);
        assert(self@.membership(address_space) == after);
        let byte = ownership.byte(position);
        let log = before.log(allocation);
        let alone = member_is_alone(before, ownership);
        let logs = choose|logs: WriterEventLogs| #[trigger]
            logs_allow_read(
                logs,
                ownership.allocation.policy.allows,
                before.identifier(allocation),
                log,
                before.known.index(allocation),
                byte,
                value,
            ) && {
                &&& after == member_with_entry(
                    before,
                    allocation,
                    read_entry(
                        logs,
                        alone,
                        log,
                        byte,
                        value,
                        attachment@.identifier,
                        old(self)@.identity,
                    ),
                )
                &&& alone && ownership.has_only_coherent_attachments() ==> has_only_coherent_writes(
                    logs,
                )
            };
        let expected = with_event(
            old(self)@,
            attachment@,
            read_entry(
                logs,
                is_alone(old(self)@, attachment@),
                log,
                byte,
                value,
                attachment@.identifier,
                old(self)@.identity,
            ),
        );
        assert(self@.memberships =~= expected.memberships);
        assert(self@ == expected);
    }

    /// Replaces the writer policy and the access ordering of the allocation, by a memory writer alone there with all of the attachment.
    pub(crate) proof fn replace_policy(
        tracked &self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: AttachmentToken,
        policy: spec_fn(ByteValue) -> bool,
        access_ordering: AccessOrdering,
    ) -> (tracked replaced: AttachmentToken)
        requires
            attachment@.attachment_fraction == 1real,
            may_replace_policy(self@, attachment@),
        ensures
            exists|logs: WriterEventLogs| #[trigger]
                is_policy_replaced(replaced@, attachment@, self@, policy, access_ordering, logs),
        opens_invariants [allocation_write_logs_namespace()]
    {
        use_type_invariant(self);
        let address_space = attachment@.identifier.address_space;
        let before = attachment@;
        self.lemma_membership_says(before);
        let tracked member = self.members.tracked_borrow(address_space);
        let tracked replaced = member.replace_policy(credit, attachment, policy, access_ordering);
        let logs = choose|logs: WriterEventLogs| #[trigger]
            member_is_policy_replaced(replaced@, before, member@, policy, access_ordering, logs);
        assert(is_policy_replaced(replaced@, before, self@, policy, access_ordering, logs));
        replaced
    }

    /// Returns all the logs of the allocation in which the memory writer is alone after its checkpoint.
    pub(crate) proof fn find_logs_when_alone(
        tracked &self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: &AttachmentToken,
    ) -> (logs: WriterEventLogs)
        requires
            is_alone_since_checkpoint(self@, attachment@),
        ensures
            are_logs_of_alone_writer(logs, self@, attachment@),
        opens_invariants [allocation_write_logs_namespace()]
    {
        use_type_invariant(self);
        let address_space = attachment@.identifier.address_space;
        self.lemma_membership_says(attachment@);
        let tracked member = self.members.tracked_borrow(address_space);
        member.find_logs_when_alone(credit, attachment)
    }

    /// Shows that a memory writer alone in an allocation and another one with an attachment of it in an address space it belongs to are never both there.
    pub(crate) proof fn lemma_alone_excludes_other_writers(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: &AttachmentToken,
        tracked other: &Self,
        tracked other_attachment: &AttachmentToken,
    )
        requires
            is_alone(old(self)@, attachment@),
            other_attachment@.ownership.id() == attachment@.ownership.id(),
            may_access(other@, other_attachment@),
        ensures
            false,
        opens_invariants [allocation_write_logs_namespace()]
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        let address_space = attachment@.identifier.address_space;
        old(self).lemma_membership_says(attachment@);
        let tracked mut member = self.members.tracked_remove(address_space);
        let tracked other_member = other.members.tracked_borrow(
            other_attachment@.identifier.address_space,
        );
        member.lemma_alone_excludes_other_writers(
            credit,
            attachment,
            other_member,
            other_attachment,
        );
    }
}

/// Whether the later memory writer is the earlier one after a checkpoint in the attachment's allocation, and knows the closed log the tasks had there.
pub(crate) open spec fn knows_closed_log_of_tasks_that_left(
    after: MemoryWriterState,
    before: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    tasks: AddressSpaceMembership,
) -> bool {
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.id();
    let now = after.membership(address_space);
    let log = tasks.identifier(allocation);
    exists|checkpointed: MemoryWriterState| #[trigger]
        is_after_checkpoint(checkpointed, before, attachment) && {
            let then = checkpointed.membership(address_space);
            &&& after == (MemoryWriterState {
                memberships: checkpointed.memberships.insert(address_space, now),
                ..checkpointed
            })
            &&& now == (AddressSpaceMembership { known: now.known, ..then })
            &&& now.known.remove(allocation) == then.known.remove(allocation)
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                then.known.index(allocation).contains_key(other) ==> now.known.index(
                    allocation,
                ).contains_key(other)
            &&& now.known.index(allocation).contains_key(log)
            &&& now.known.index(allocation).index(log).is_closed()
            &&& adds_only_checkpoints(
                tasks.log(allocation)@,
                now.known.index(allocation).index(log)@,
            )
        }
}

} // verus!
