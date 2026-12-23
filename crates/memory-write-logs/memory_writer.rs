use vstd::prelude::*;
use vstd::resource::frac_opt::Frac;

use crate::allocation_ownership::*;
use crate::memory_allocation::*;
use crate::writer_policy::*;
use crate::*;

verus! {

/// What a memory writer owns and knows within one address space it belongs to.
pub ghost struct AddressSpaceMembership {
    /// The memory writer's identifier and its copy of its log, per allocation it has begun a log in through this address space.
    pub logs: Map<MemoryAllocationLoc, (MemoryWriterIdentifier, WriterEventLog)>,
    /// The fraction of the address space's membership that this memory writer holds.
    ///
    /// For example, this value is 1 when it is the only member of the address space.
    pub membership_fraction: real,
    /// The sealed logs of other memory writers that this one knows in full, per allocation.
    ///
    /// It is NOT an exhaustive list of all logs that can be in this list. It is only what is explicitly known.
    pub known_sealed_logs: IMap<MemoryAllocationLoc, WriterEventLogs>,
    #[allow(reviewable::summary_not_one_line, reviewable::summary_too_long, reason = "what this field holds per allocation does not fit one short line")]
    /// The allocations whose latest checkpoint by this memory writer had exclusive access,
    /// each with every attachment of the allocation ever destroyed up to when the checkpoint was made.
    pub exclusive_checkpoints: Map<MemoryAllocationLoc, ISet<AllocationAttachment>>,
    /// The turns that a memory writer needs to access every allocation in the address space.
    pub relevant_turns: Set<AccessTurnLoc>,
    /// The allocations whose latest checkpoint by this memory writer was made without exclusive access, each with the attachment it was made through.
    pub non_exclusive_checkpoints: Map<MemoryAllocationLoc, AllocationAttachment>,
}

impl AddressSpaceMembership {
    /// The identifier of the memory writer's log in the allocation.
    pub open spec fn identifier(self, allocation: MemoryAllocationLoc) -> MemoryWriterIdentifier {
        self.logs.index(allocation).0
    }

    /// The memory writer's copy of its log in the allocation.
    pub open spec fn log(self, allocation: MemoryAllocationLoc) -> WriterEventLog {
        self.logs.index(allocation).1
    }
}

pub ghost struct MemoryWriterState {
    pub identity: MemoryWriterLoc,
    /// Every write of the stream to any allocation, in chronological order.
    pub write_log_sequence: Seq<ByteValue>,
    pub memberships: Map<AddressSpaceLoc, AddressSpaceMembership>,
    /// The fraction of each turn's ownership that this memory writer has.
    pub owned_turns: Map<AccessTurnLoc, real>,
}

impl MemoryWriterState {
    pub open spec fn belongs_to(self, address_space: AddressSpaceLoc) -> bool {
        self.memberships.contains_key(address_space)
    }

    pub open spec fn membership(self, address_space: AddressSpaceLoc) -> AddressSpaceMembership {
        self.memberships.index(address_space)
    }

    /// Whether the memory writer belongs to the address space and has a fraction of the ownership of each relevant turn there.
    pub open spec fn may_access_address_space(self, address_space: AddressSpaceLoc) -> bool {
        self.belongs_to(address_space) && self.membership(address_space).relevant_turns.subset_of(
            self.owned_turns.dom(),
        )
    }

    /// Whether the memory writer holds all of the address space's membership.
    pub open spec fn has_all_membership(self, address_space: AddressSpaceLoc) -> bool {
        self.belongs_to(address_space) && self.membership(address_space).membership_fraction
            == 1real
    }
}

/// What a memory writer has in an address space it does not belong to: no fraction, no log and nothing known.
pub open spec fn no_membership() -> AddressSpaceMembership {
    AddressSpaceMembership {
        logs: Map::empty(),
        membership_fraction: 0real,
        known_sealed_logs: IMap::new(
            |allocation: MemoryAllocationLoc| true,
            |allocation: MemoryAllocationLoc| WriterEventLogs::empty(),
        ),
        exclusive_checkpoints: Map::empty(),
        relevant_turns: Set::empty(),
        non_exclusive_checkpoints: Map::empty(),
    }
}

/// The membership of a new address space: all of it, with no log and nothing known.
pub open spec fn membership_of_new_address_space() -> AddressSpaceMembership {
    AddressSpaceMembership { membership_fraction: 1real, ..no_membership() }
}

/// Whether the memory writer gave away a positive part of its fraction of the address space's membership, with its known sealed logs and relevant turns.
pub open spec fn is_membership_split(
    after: MemoryWriterState,
    before: MemoryWriterState,
    address_space: AddressSpaceLoc,
    given: AddressSpaceMembership,
) -> bool {
    let then = before.membership(address_space);
    let now = after.membership(address_space);
    &&& after == (MemoryWriterState {
        memberships: before.memberships.insert(
            address_space,
            AddressSpaceMembership { membership_fraction: now.membership_fraction, ..then },
        ),
        ..before
    })
    &&& given == (AddressSpaceMembership {
        membership_fraction: given.membership_fraction,
        known_sealed_logs: then.known_sealed_logs,
        relevant_turns: then.relevant_turns,
        ..no_membership()
    })
    &&& now.membership_fraction + given.membership_fraction == then.membership_fraction
    &&& 0real < given.membership_fraction < then.membership_fraction
}

/// Whether the membership of the address space gained the joined one's fraction, known sealed logs and relevant turns, or began with them.
pub open spec fn is_membership_begun(
    after: MemoryWriterState,
    before: MemoryWriterState,
    address_space: AddressSpaceLoc,
    joined: AddressSpaceMembership,
) -> bool {
    let then = if before.belongs_to(address_space) {
        before.membership(address_space)
    } else {
        no_membership()
    };
    let now = after.membership(address_space);
    &&& after == (MemoryWriterState {
        memberships: before.memberships.insert(address_space, now),
        ..before
    })
    &&& now == (AddressSpaceMembership {
        membership_fraction: then.membership_fraction + joined.membership_fraction,
        known_sealed_logs: IMap::new(
            |allocation: MemoryAllocationLoc| true,
            |allocation: MemoryAllocationLoc|
                then.known_sealed_logs.index(allocation).union_prefer_right(
                    joined.known_sealed_logs.index(allocation),
                ),
        ),
        exclusive_checkpoints: Map::<MemoryAllocationLoc, ISet<AllocationAttachment>>::empty(),
        relevant_turns: joined.relevant_turns,
        ..then
    })
    &&& before.belongs_to(address_space) ==> now.membership_fraction <= 1real
    &&& before.belongs_to(address_space) ==> joined.relevant_turns == then.relevant_turns
}

/// Whether the only change to the memory writer is the turn added to the relevant turns of the address space.
pub open spec fn is_relevant_turn_added(
    after: MemoryWriterState,
    before: MemoryWriterState,
    address_space: AddressSpaceLoc,
    turn: AccessTurnLoc,
) -> bool {
    let then = before.membership(address_space);
    after == (MemoryWriterState {
        memberships: before.memberships.insert(
            address_space,
            AddressSpaceMembership { relevant_turns: then.relevant_turns.insert(turn), ..then },
        ),
        ..before
    })
}

/// Whether the memory writer has exclusive access to the allocation: all the ownership, and all of the one address space with live attachments of it.
pub open spec fn has_exclusive_access(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    &&& writer_state.belongs_to(attachment.identifier.address_space)
    &&& attachment.ownership.ownership_fraction == 1real
    &&& forall|other: AllocationAttachment| #[trigger]
        attachment.ownership.attachments.contains(other) ==> {
            ||| attachment.ownership.destroyed.contains(other)
            ||| other.address_space == attachment.identifier.address_space
                && writer_state.membership(other.address_space).membership_fraction == 1real
        }
}

/// Whether the memory writer has had exclusive access to the allocation since its latest checkpoint there, with no attachment destroyed since.
pub open spec fn has_exclusive_access_since_checkpoint(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    &&& has_exclusive_access(writer_state, attachment)
    &&& membership.exclusive_checkpoints.contains_key(
        attachment.ownership.allocation.identifier.location,
    )
    &&& attachment.ownership.destroyed.subset_of(
        membership.exclusive_checkpoints.index(attachment.ownership.allocation.identifier.location),
    )
}

/// Whether the memory writer has had exclusive access since its latest checkpoint in the allocation, with each non-coherent attachment destroyed.
pub open spec fn may_replace_policy(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    &&& has_exclusive_access_since_checkpoint(writer_state, attachment)
    &&& forall|other: AllocationAttachment| #[trigger]
        attachment.ownership.attachments.contains(other) && other.coherence is NonCoherent
            ==> attachment.ownership.destroyed.contains(other)
}

/// Whether the memory writer's log in the allocation is open, with an exclusive checkpoint recorded exactly when it has exclusive access.
pub open spec fn is_checkpointed(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation.identifier.location;
    let exclusive = has_exclusive_access(writer_state, attachment);
    &&& writer_state.belongs_to(attachment.identifier.address_space)
    &&& membership.logs.contains_key(allocation)
    &&& !membership.log(allocation).is_sealed()
    &&& membership.exclusive_checkpoints.contains_key(allocation) == exclusive
    &&& exclusive ==> attachment.ownership.destroyed.subset_of(
        membership.exclusive_checkpoints.index(allocation),
    )
}

/// Whether the later memory writer is the earlier one after a checkpoint in the allocation, where its log or exclusive access began or ended.
pub open spec fn is_after_checkpoint(
    after: MemoryWriterState,
    before: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let now = after.membership(address_space);
    let then = before.membership(address_space);
    let same_log = then.logs.contains_key(allocation) && now.identifier(allocation)
        == then.identifier(allocation);
    let events = now.log(allocation)@;
    &&& before.belongs_to(address_space)
    &&& after == (MemoryWriterState {
        memberships: before.memberships.insert(address_space, now),
        ..before
    })
    &&& now.membership_fraction == then.membership_fraction
    &&& now.logs.remove(allocation) == then.logs.remove(allocation)
    &&& now.known_sealed_logs == then.known_sealed_logs
    &&& now.exclusive_checkpoints.remove(allocation) == then.exclusive_checkpoints.remove(
        allocation,
    )
    &&& now.relevant_turns == then.relevant_turns
    &&& now.non_exclusive_checkpoints == if has_exclusive_access(after, attachment) {
        then.non_exclusive_checkpoints.remove(allocation)
    } else {
        then.non_exclusive_checkpoints.insert(allocation, attachment.identifier)
    }
    &&& is_checkpointed(after, attachment)
    &&& has_exclusive_access_since_checkpoint(before, attachment) ==> same_log && events
        == then.log(allocation)@
    &&& same_log ==> adds_only_checkpoints(then.log(allocation)@, events)
    &&& !same_log ==> adds_only_checkpoints(Seq::empty(), events)
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        now.known_sealed_logs.index(allocation).contains_key(other) ==> count(
            now.log(allocation).counts(),
            other,
        ) == now.known_sealed_logs.index(allocation).index(other)@.len()
}

/// Whether the logs gain only checkpoints and seals, and each one made without exclusive access is not exclusive and grows counts only to known seals.
pub open spec fn adds_non_exclusive_checkpoints(
    before: WriterEventLogs,
    after: WriterEventLogs,
    writer_state: MemoryWriterState,
    previous: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let then = previous.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation.identifier.location;
    let own = membership.identifier(allocation);
    let known = membership.known_sealed_logs.index(allocation);
    &&& adds_only_checkpoints_to_logs(before, after)
    &&& before.contains_key(own) ==> then.logs.contains_key(allocation) && then.identifier(
        allocation,
    ) == own
    &&& forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, log, checkpoint) && !has_event_at(before, log, checkpoint) && !(log
            == own && has_exclusive_access(writer_state, attachment)) ==> {
            &&& !is_exclusive_checkpoint(after, log, checkpoint)
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                checkpoint_count(after.index(log)@[checkpoint], other) > count(
                    WriterEventLog(after.index(log)@.take(checkpoint)).counts(),
                    other,
                ) && checkpoint > 0 ==> log == own && known.contains_key(other) && checkpoint_count(
                    after.index(log)@[checkpoint],
                    other,
                ) == known.index(other)@.len()
        }
}

/// The value the memory writer last wrote or read at the position, none unless it has had exclusive access since its latest checkpoint.
pub open spec fn last_exclusive_value(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    position: nat,
) -> Option<u8> {
    let membership = writer_state.membership(attachment.identifier.address_space);
    if has_exclusive_access_since_checkpoint(writer_state, attachment) {
        last_fixed_value(
            membership.log(attachment.ownership.allocation.identifier.location)@,
            attachment.ownership.allocation,
            position,
        )
    } else {
        None
    }
}

/// The memory writer with one more event in its log in the attachment's allocation, which is among all its writes when it is a write.
pub open spec fn with_event(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    event: WriterEvent,
) -> MemoryWriterState {
    let address_space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let membership = writer_state.membership(address_space);
    MemoryWriterState {
        identity: writer_state.identity,
        write_log_sequence: if event is Write {
            writer_state.write_log_sequence.push(event->Write_0)
        } else {
            writer_state.write_log_sequence
        },
        memberships: writer_state.memberships.insert(
            address_space,
            AddressSpaceMembership {
                logs: membership.logs.insert(
                    allocation,
                    (
                        membership.identifier(allocation),
                        WriterEventLog(membership.log(allocation)@.push(event)),
                    ),
                ),
                ..membership
            },
        ),
        owned_turns: writer_state.owned_turns,
    }
}

/// Whether the logs have the memory writer's log in the attachment's allocation exactly as the memory writer has it.
pub open spec fn logs_have_log(
    logs: WriterEventLogs,
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let allocation = attachment.ownership.allocation.identifier.location;
    &&& logs.contains_key(membership.identifier(allocation))
    &&& logs.index(membership.identifier(allocation)) == membership.log(allocation)
}

/// The write of the value by the memory writer to the position of the attachment's allocation, through the attachment's bytes, under the policy as it is.
pub open spec fn write_through(
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    position: nat,
    value: u8,
) -> ByteValue {
    ByteValue {
        policy_epoch: attachment.ownership.allocation.policy_epoch,
        position,
        value,
        attachment: attachment.identifier,
        memory_writer: writer_state.identity,
    }
}

/// Whether the later memory writer is the checkpointed one after a read of the value, with the read's promise.
pub open spec fn read_is_logged(
    after: MemoryWriterState,
    checkpointed: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    position: nat,
    value: u8,
) -> bool {
    let membership = checkpointed.membership(attachment.identifier.address_space);
    let ownership = attachment.ownership;
    let allocation = ownership.allocation.identifier.location;
    let log = membership.log(allocation);
    let exclusive = has_exclusive_access(checkpointed, attachment);
    exists|logs: WriterEventLogs| #[trigger]
        logs_allow_read(
            logs,
            ownership.allocation.policy.allows,
            membership.identifier(allocation),
            log,
            membership.known_sealed_logs.index(allocation),
            ownership.allocation,
            position,
            value,
        ) && {
            &&& after == if exclusive && has_non_coherent_write(
                logs,
                ownership.allocation.policy_epoch,
            ) {
                checkpointed
            } else {
                with_event(
                    checkpointed,
                    attachment,
                    WriterEvent::Read(write_through(checkpointed, attachment, position, value)),
                )
            }
            &&& exclusive ==> are_logs_of_exclusive_writer(logs, checkpointed, attachment)
        }
}

/// Whether the logs are all the allocation's logs for a memory writer with exclusive access: its own log, and every other sealed and counted by it.
pub open spec fn are_logs_of_exclusive_writer(
    logs: WriterEventLogs,
    writer_state: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let membership = writer_state.membership(attachment.identifier.address_space);
    let ownership = attachment.ownership;
    let allocation = ownership.allocation.identifier.location;
    &&& logs_keep_policy(
        logs,
        ownership.allocation.policy.allows,
        ownership.allocation.policy_epoch,
    )
    &&& logs_have_log(logs, writer_state, attachment)
    &&& !membership.log(allocation).is_sealed()
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) && other != membership.identifier(allocation) ==> {
            &&& logs.index(other).is_sealed()
            &&& count(membership.log(allocation).counts(), other) == logs.index(other)@.len()
        }
    &&& ownership.is_fully_coherent() ==> has_only_coherent_writes(logs)
}

/// Whether the attachment is the earlier one with the new writer policy, and the values a memory writer with exclusive access can read from the logs.
pub open spec fn is_policy_replaced(
    after: AllocationAttachmentFraction,
    before: AllocationAttachmentFraction,
    writer_state: MemoryWriterState,
    policy: WriterPolicy,
    logs: WriterEventLogs,
) -> bool {
    &&& are_logs_of_exclusive_writer(logs, writer_state, before)
    &&& after == (AllocationAttachmentFraction {
        ownership: AllocationOwnershipFraction {
            allocation: MemoryAllocation {
                policy_epoch: before.ownership.allocation.policy_epoch + 1,
                policy,
                policy_starting_values: values_after(
                    logs,
                    writer_state.membership(before.identifier.address_space).identifier(
                        before.ownership.allocation.identifier.location,
                    ),
                    before.ownership,
                ),
                ..before.ownership.allocation
            },
            ..before.ownership
        },
        ..before
    })
}

pub trait AddressSpaceMembershipToken: Send {
    /// The address space whose membership this is a fraction of.
    spec fn address_space(&self) -> AddressSpaceLoc;

    spec fn membership(&self) -> AddressSpaceMembership;
}

/// One instance of something that writes sequentially, with its logs and what it knows of other writers.
pub trait MemoryWriter: Sized {
    type AllocationOwnershipFractionToken: AllocationOwnershipFractionToken;

    type AllocationAttachmentFractionToken: AllocationAttachmentFractionToken<
        AllocationOwnershipFractionToken = Self::AllocationOwnershipFractionToken,
    >;

    type AddressSpaceToken: AddressSpaceToken;

    type MemoryWriteLogs: MemoryWriteLogs;

    type AddressSpaceMembershipToken: AddressSpaceMembershipToken;

    spec fn writer_state(&self) -> MemoryWriterState;

    fn new() -> (memory_writer: Self)
        ensures
            memory_writer.writer_state().write_log_sequence == Seq::<ByteValue>::empty(),
            memory_writer.writer_state().memberships == Map::<
                AddressSpaceLoc,
                AddressSpaceMembership,
            >::empty(),
            memory_writer.writer_state().owned_turns == Map::<AccessTurnLoc, real>::empty(),
        no_unwind
    ;

    /// Shows that two memory writers have two identities.
    proof fn lemma_memory_writers_are_two(tracked &mut self, tracked other: &Self)
        ensures
            final(self).writer_state() == old(self).writer_state(),
            old(self).writer_state().identity != other.writer_state().identity,
    ;

    /// Makes the token of a new address space with all of its membership, which no memory writer holds yet.
    proof fn new_address_space() -> (tracked made: (
        Self::AddressSpaceToken,
        Self::AddressSpaceMembershipToken,
    ))
        ensures
            made.0.relevant_turns() == Set::<AccessTurnLoc>::empty(),
            made.1.address_space() == made.0.identity(),
            made.1.membership() == membership_of_new_address_space(),
    ;

    /// Makes a new allocation with the given writer policy, and returns all of its ownership and its logs.
    proof fn new_allocation(
        allocation: MemoryAllocationIdentifier,
        policy: WriterPolicy,
    ) -> (tracked made: (Self::AllocationOwnershipFractionToken, Self::MemoryWriteLogs))
        requires
            allocation.initial_contents.len() == allocation.length,
        ensures
            made.1.allocation_location() == made.0.ownership().allocation.identifier.location,
            made.1.logs() == WriterEventLogs::empty(),
            made.0.ownership().ownership_fraction == 1real,
            made.0.ownership().allocation.identifier == (MemoryAllocationIdentifier {
                location: made.0.ownership().allocation.identifier.location,
                ..allocation
            }),
            made.0.ownership().attachments == ISet::<AllocationAttachment>::empty(),
            made.0.ownership().destroyed == ISet::<AllocationAttachment>::empty(),
            made.0.ownership().allocation.policy_epoch == 0,
            made.0.ownership().allocation.policy == policy,
            made.0.ownership().allocation.policy_starting_values == allocation.initial_values(),
    ;

    /// Attaches an allocation that was attached before to another address space, which makes every memory writer of that address space a writer of it.
    proof fn attach_subsequent(
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked ownership: Self::AllocationOwnershipFractionToken,
        tracked address_space: &Self::AddressSpaceToken,
        coherence: Coherence,
    ) -> (tracked attachment: Self::AllocationAttachmentFractionToken)
        requires
            old(logs).allocation_location() == ownership.ownership().allocation.identifier.location,
            !ownership.ownership().is_whole_and_never_attached(),
            ownership.ownership().allocation.policy.access_ordering matches AccessOrdering::Serial {
                turn,
            } ==> address_space.relevant_turns().contains(turn@),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            final(logs).logs() == old(logs).logs(),
            attachment.attachment().attachment_fraction == 1real,
            attachment.attachment().identifier.allocation
                == ownership.ownership().allocation.identifier,
            attachment.attachment().identifier.address_space == address_space.identity(),
            attachment.attachment().identifier.coherence == coherence,
            !ownership.ownership().attachments.contains(attachment.attachment().identifier),
            attachment.attachment().ownership == (AllocationOwnershipFraction {
                attachments: ownership.ownership().attachments.insert(
                    attachment.attachment().identifier,
                ),
                ..ownership.ownership()
            }),
    ;

    /// Destroys the attachment, which takes all of it, and returns the ownership that was inside.
    proof fn destroy_attachment(
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked attachment: Self::AllocationAttachmentFractionToken,
    ) -> (tracked ownership: Self::AllocationOwnershipFractionToken)
        requires
            old(logs).allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().owns_its_allocation(),
            attachment.attachment().attachment_fraction == 1real,
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            final(logs).logs() == old(logs).logs(),
            ownership.ownership() == (AllocationOwnershipFraction {
                destroyed: attachment.attachment().ownership.destroyed.insert(
                    attachment.attachment().identifier,
                ),
                ..attachment.attachment().ownership
            }),
    ;

    /// Splits off a positive part of this memory writer's fraction of the address space's membership, for a memory writer that starts there.
    proof fn split_membership_to(
        tracked &mut self,
        address_space: AddressSpaceLoc,
    ) -> (tracked token: Self::AddressSpaceMembershipToken)
        requires
            old(self).writer_state().belongs_to(address_space),
        ensures
            token.address_space() == address_space,
            is_membership_split(
                final(self).writer_state(),
                old(self).writer_state(),
                address_space,
                token.membership(),
            ),
    ;

    /// Ends the memory writer's membership of the address space, and returns what it held there as a membership no memory writer holds.
    proof fn end_membership(tracked &mut self, address_space: AddressSpaceLoc) -> (tracked token:
        Self::AddressSpaceMembershipToken)
        requires
            old(self).writer_state().belongs_to(address_space),
        ensures
            token.address_space() == address_space,
            token.membership() == old(self).writer_state().membership(address_space),
            final(self).writer_state() == (MemoryWriterState {
                memberships: old(self).writer_state().memberships.remove(address_space),
                ..old(self).writer_state()
            }),
    ;

    /// Adds a membership no memory writer holds to this memory writer's membership of the address space, which begins with it when there is none.
    proof fn combine_membership(
        tracked &mut self,
        address_space: AddressSpaceLoc,
        tracked token: Self::AddressSpaceMembershipToken,
    )
        requires
            token.address_space() == address_space,
        ensures
            is_membership_begun(
                final(self).writer_state(),
                old(self).writer_state(),
                address_space,
                token.membership(),
            ),
    ;

    /// Shows that a fraction of a membership that nobody holds is positive, and at most 1 together with this memory writer's own.
    proof fn lemma_membership_fraction_is_bounded(
        tracked &mut self,
        tracked token: &Self::AddressSpaceMembershipToken,
    )
        ensures
            final(self).writer_state() == old(self).writer_state(),
            ({
                let address_space = token.address_space();
                let given = token.membership().membership_fraction;
                let membership = old(self).writer_state().membership(address_space);
                &&& 0real < given
                &&& old(self).writer_state().belongs_to(address_space) ==> 0real
                    < membership.membership_fraction && membership.membership_fraction + given
                    <= 1real
            }),
    ;

    /// Adds a turn to the relevant turns of the address space.
    proof fn add_relevant_turn(
        tracked &mut self,
        tracked address_space: &mut Self::AddressSpaceToken,
        turn: AccessTurnLoc,
    )
        requires
            old(self).writer_state().has_all_membership(old(address_space).identity()),
        ensures
            final(address_space).identity() == old(address_space).identity(),
            final(address_space).relevant_turns() == old(address_space).relevant_turns().insert(
                turn,
            ),
            is_relevant_turn_added(
                final(self).writer_state(),
                old(self).writer_state(),
                old(address_space).identity(),
                turn,
            ),
    ;

    /// Shows that a memory writer's membership and the address space agree on the relevant turns.
    proof fn lemma_relevant_turns_agree(
        tracked &self,
        tracked address_space: &Self::AddressSpaceToken,
    )
        requires
            self.writer_state().belongs_to(address_space.identity()),
        ensures
            self.writer_state().membership(address_space.identity()).relevant_turns
                == address_space.relevant_turns(),
    ;

    /// Adds a fraction of a turn's ownership to what the memory writer has of it.
    proof fn receive_turn(tracked &mut self, tracked turn: Frac<AccessTurn>)
        ensures
            0real < turn.frac(),
            final(self).writer_state() == (MemoryWriterState {
                owned_turns: old(self).writer_state().owned_turns.insert(
                    AccessTurnLoc(turn.id()),
                    turn.frac() + if old(self).writer_state().owned_turns.contains_key(
                        AccessTurnLoc(turn.id()),
                    ) {
                        old(self).writer_state().owned_turns.index(AccessTurnLoc(turn.id()))
                    } else {
                        0real
                    },
                ),
                ..old(self).writer_state()
            }),
    ;

    /// Gives away a fraction of a turn's ownership that the memory writer has.
    proof fn give_turn(tracked &mut self, turn: AccessTurnLoc, fraction: real) -> (tracked given:
        Frac<AccessTurn>)
        requires
            old(self).writer_state().owned_turns.contains_key(turn),
            0real < fraction < old(self).writer_state().owned_turns.index(turn) || fraction == old(
                self,
            ).writer_state().owned_turns.index(turn),
        ensures
            AccessTurnLoc(given.id()) == turn,
            given.frac() == fraction,
            final(self).writer_state() == (MemoryWriterState {
                owned_turns: if fraction == old(self).writer_state().owned_turns.index(turn) {
                    old(self).writer_state().owned_turns.remove(turn)
                } else {
                    old(self).writer_state().owned_turns.insert(
                        turn,
                        old(self).writer_state().owned_turns.index(turn) - fraction,
                    )
                },
                ..old(self).writer_state()
            }),
    ;

    /// Shows that two memory writers' fractions of a turn's ownership are positive, and at most 1 together.
    proof fn lemma_owned_turns_are_bounded(
        tracked &mut self,
        tracked other: &Self,
        turn: AccessTurnLoc,
    )
        requires
            old(self).writer_state().owned_turns.contains_key(turn),
            other.writer_state().owned_turns.contains_key(turn),
        ensures
            final(self).writer_state() == old(self).writer_state(),
            0real < old(self).writer_state().owned_turns.index(turn),
            0real < other.writer_state().owned_turns.index(turn),
            old(self).writer_state().owned_turns.index(turn)
                + other.writer_state().owned_turns.index(turn) <= 1real,
    ;

    /// Shows that a memory writer that may access the attachment's address space may access the attachment's allocation.
    proof fn lemma_may_access_attachment(
        tracked &self,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
    )
        requires
            attachment.attachment().owns_its_allocation(),
            self.writer_state().may_access_address_space(
                attachment.attachment().identifier.address_space,
            ),
        ensures
            may_access(self.writer_state(), attachment.attachment()),
    ;

    /// Attaches an allocation for the first time and begins this memory writer's log in it, which is the first log of the allocation.
    proof fn attach_first(
        tracked &mut self,
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked ownership: Self::AllocationOwnershipFractionToken,
        tracked address_space: &Self::AddressSpaceToken,
        coherence: Coherence,
    ) -> (tracked attachment: Self::AllocationAttachmentFractionToken)
        requires
            old(logs).allocation_location() == ownership.ownership().allocation.identifier.location,
            ownership.ownership().is_whole_and_never_attached(),
            old(self).writer_state().belongs_to(address_space.identity()),
            ownership.ownership().allocation.policy.access_ordering matches AccessOrdering::Serial {
                turn,
            } ==> address_space.relevant_turns().contains(turn@),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            logs_have_log(final(logs).logs(), final(self).writer_state(), attachment.attachment()),
            attachment.attachment().attachment_fraction == 1real,
            attachment.attachment().identifier.allocation
                == ownership.ownership().allocation.identifier,
            attachment.attachment().identifier.address_space == address_space.identity(),
            attachment.attachment().identifier.coherence == coherence,
            attachment.attachment().ownership == (AllocationOwnershipFraction {
                attachments: ISet::<AllocationAttachment>::empty().insert(
                    attachment.attachment().identifier,
                ),
                ..ownership.ownership()
            }),
            !old(self).writer_state().membership(address_space.identity()).logs.contains_key(
                ownership.ownership().allocation.identifier.location,
            ),
            adds_non_exclusive_checkpoints(
                old(logs).logs(),
                final(logs).logs(),
                final(self).writer_state(),
                old(self).writer_state(),
                attachment.attachment(),
            ),
            is_after_checkpoint(
                final(self).writer_state(),
                old(self).writer_state(),
                attachment.attachment(),
            ),
            forall|other: MemoryWriterIdentifier|
                other != final(self).writer_state().membership(address_space.identity()).identifier(
                    ownership.ownership().allocation.identifier.location,
                ) ==> #[trigger] count(
                    final(self).writer_state().membership(address_space.identity()).log(
                        ownership.ownership().allocation.identifier.location,
                    ).counts(),
                    other,
                ) == 0,
    ;

    /// Seals the log that an ended membership left behind in this allocation.
    proof fn observe_seal(
        tracked &mut self,
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
        tracked token: &Self::AddressSpaceMembershipToken,
    )
        requires
            old(logs).allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().owns_its_allocation(),
            old(self).writer_state().belongs_to(attachment.attachment().identifier.address_space),
            token.membership().logs.contains_key(
                attachment.attachment().ownership.allocation.identifier.location,
            ),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            logs_have_log(final(logs).logs(), final(self).writer_state(), attachment.attachment()),
            ({
                let address_space = attachment.attachment().identifier.address_space;
                let allocation = attachment.attachment().ownership.allocation.identifier.location;
                let now = final(self).writer_state().membership(address_space);
                let log = token.membership().identifier(allocation);
                let sealed = now.known_sealed_logs.index(allocation).index(log);
                exists|checkpointed: MemoryWriterState| #[trigger]
                    is_after_checkpoint(
                        checkpointed,
                        old(self).writer_state(),
                        attachment.attachment(),
                    ) && {
                        let then = checkpointed.membership(address_space);
                        &&& final(self).writer_state() == (MemoryWriterState {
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
                        &&& adds_only_checkpoints(token.membership().log(allocation)@, sealed@)
                    }
            }),
            adds_non_exclusive_checkpoints(
                old(logs).logs(),
                final(logs).logs(),
                final(self).writer_state(),
                old(self).writer_state(),
                attachment.attachment(),
            ),
    ;

    /// Records in the memory writer's log how far every other log of this allocation has come.
    proof fn observe_checkpoint(
        tracked &mut self,
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
    )
        requires
            attachment.attachment().owns_its_allocation(),
            old(logs).allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            may_access(old(self).writer_state(), attachment.attachment()),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            is_after_checkpoint(
                final(self).writer_state(),
                old(self).writer_state(),
                attachment.attachment(),
            ),
            logs_have_log(final(logs).logs(), final(self).writer_state(), attachment.attachment()),
            adds_non_exclusive_checkpoints(
                old(logs).logs(),
                final(logs).logs(),
                final(self).writer_state(),
                old(self).writer_state(),
                attachment.attachment(),
            ),
            logs_extend(
                final(logs).logs(),
                final(self).writer_state().membership(
                    attachment.attachment().identifier.address_space,
                ).known_sealed_logs.index(
                    attachment.attachment().ownership.allocation.identifier.location,
                ),
            ),
    ;

    /// Records one write by the memory writer through this attachment.
    proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
        position: nat,
        value: u8,
    )
        requires
            attachment.attachment().owns_its_allocation(),
            old(logs).allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            may_access(old(self).writer_state(), attachment.attachment()),
            is_checkpointed(old(self).writer_state(), attachment.attachment()),
            logs_have_log(old(logs).logs(), old(self).writer_state(), attachment.attachment()),
            (attachment.attachment().ownership.allocation.policy.allows)(
                write_through(old(self).writer_state(), attachment.attachment(), position, value),
            ),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            final(self).writer_state() == with_event(
                old(self).writer_state(),
                attachment.attachment(),
                WriterEvent::Write(
                    write_through(
                        old(self).writer_state(),
                        attachment.attachment(),
                        position,
                        value,
                    ),
                ),
            ),
            ({
                let membership = final(self).writer_state().membership(
                    attachment.attachment().identifier.address_space,
                );
                final(logs).logs() == old(logs).logs().insert(
                    membership.identifier(old(logs).allocation_location()),
                    membership.log(old(logs).allocation_location()),
                )
            }),
    ;

    /// Records one read by the memory writer through this attachment.
    proof fn observe_read(
        tracked &mut self,
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
        position: nat,
        value: u8,
    )
        requires
            attachment.attachment().owns_its_allocation(),
            old(logs).allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().identifier.coherence is Coherent,
            may_access(old(self).writer_state(), attachment.attachment()),
            is_checkpointed(old(self).writer_state(), attachment.attachment()),
            logs_have_log(old(logs).logs(), old(self).writer_state(), attachment.attachment()),
            has_exclusive_access(old(self).writer_state(), attachment.attachment())
                && !has_non_coherent_write(
                old(logs).logs(),
                attachment.attachment().ownership.allocation.policy_epoch,
            ) ==> ({
                let membership = old(self).writer_state().membership(
                    attachment.attachment().identifier.address_space,
                );
                is_possible_value(
                    old(logs).logs(),
                    followed(
                        membership.log(old(logs).allocation_location()),
                        membership.identifier(old(logs).allocation_location()),
                    ),
                    attachment.attachment().ownership.allocation,
                    position,
                    value,
                )
            }),
            !has_exclusive_access(old(self).writer_state(), attachment.attachment()) ==> ({
                let membership = old(self).writer_state().membership(
                    attachment.attachment().identifier.address_space,
                );
                exists|possible: WriterEventLogs| #[trigger]
                    logs_allow_read(
                        possible,
                        attachment.attachment().ownership.allocation.policy.allows,
                        membership.identifier(old(logs).allocation_location()),
                        membership.log(old(logs).allocation_location()),
                        membership.known_sealed_logs.index(old(logs).allocation_location()),
                        attachment.attachment().ownership.allocation,
                        position,
                        value,
                    )
            }),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            read_is_logged(
                final(self).writer_state(),
                old(self).writer_state(),
                attachment.attachment(),
                position,
                value,
            ),
            ({
                let membership = final(self).writer_state().membership(
                    attachment.attachment().identifier.address_space,
                );
                final(logs).logs() == old(logs).logs().insert(
                    membership.identifier(old(logs).allocation_location()),
                    membership.log(old(logs).allocation_location()),
                )
            }),
    ;

    /// Replaces the allocation's writer policy, which requires exclusive access to the allocation.
    proof fn replace_policy(
        tracked &self,
        tracked logs: &mut Self::MemoryWriteLogs,
        tracked attachment: Self::AllocationAttachmentFractionToken,
        policy: WriterPolicy,
    ) -> (tracked replaced: Self::AllocationAttachmentFractionToken)
        requires
            old(logs).allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().owns_its_allocation(),
            attachment.attachment().attachment_fraction == 1real,
            may_replace_policy(self.writer_state(), attachment.attachment()),
            policy.access_ordering matches AccessOrdering::Serial { turn }
                ==> self.writer_state().membership(
                attachment.attachment().identifier.address_space,
            ).relevant_turns.contains(turn@),
        ensures
            final(logs).allocation_location() == old(logs).allocation_location(),
            final(logs).logs() == old(logs).logs(),
            is_policy_replaced(
                replaced.attachment(),
                attachment.attachment(),
                self.writer_state(),
                policy,
                old(logs).logs(),
            ),
    ;

    /// Shows that the logs of an allocation the memory writer has exclusive access to are its own log and sealed ones.
    proof fn lemma_exclusive_access_knows_the_logs(
        tracked &self,
        tracked logs: &Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
    )
        requires
            logs.allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().owns_its_allocation(),
            has_exclusive_access_since_checkpoint(self.writer_state(), attachment.attachment()),
        ensures
            are_logs_of_exclusive_writer(logs.logs(), self.writer_state(), attachment.attachment()),
    ;

    /// Shows that the logs still have the log of a memory writer whose latest checkpoint, through this attachment, was made without exclusive access.
    proof fn lemma_log_kept_without_exclusive_access(
        tracked &self,
        tracked logs: &Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
    )
        requires
            logs.allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().owns_its_allocation(),
            self.writer_state().belongs_to(attachment.attachment().identifier.address_space),
            self.writer_state().membership(
                attachment.attachment().identifier.address_space,
            ).non_exclusive_checkpoints.get(
                attachment.attachment().ownership.allocation.identifier.location,
            ) == Some(attachment.attachment().identifier),
        ensures
            logs_have_log(logs.logs(), self.writer_state(), attachment.attachment()),
    ;

    /// Shows that no other memory writer can access an allocation that this one has exclusive access to.
    proof fn lemma_exclusive_access_excludes_other_writers(
        tracked &mut self,
        tracked logs: &Self::MemoryWriteLogs,
        tracked attachment: &Self::AllocationAttachmentFractionToken,
        tracked other: &Self,
        tracked other_attachment: &Self::AllocationAttachmentFractionToken,
    )
        requires
            logs.allocation_location()
                == attachment.attachment().ownership.allocation.identifier.location,
            attachment.attachment().owns_its_allocation(),
            other_attachment.attachment().owns_its_allocation(),
            has_exclusive_access(old(self).writer_state(), attachment.attachment()),
            other_attachment.attachment().ownership.allocation.identifier.location
                == attachment.attachment().ownership.allocation.identifier.location,
            other.writer_state().belongs_to(other_attachment.attachment().identifier.address_space),
        ensures
            false,
    ;

    /// Shows that after writes of values from the offset on, the memory writer may still write any values to the bytes after them.
    proof fn lemma_may_write_any_after_writes(
        before: MemoryWriterState,
        middle: MemoryWriterState,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
        length: int,
    )
        requires
            values.len() <= length,
            offset + length <= u64::MAX,
            may_write_any(before, target, offset, length),
            writes_are_logged(middle, before, target, offset, values),
        ensures
            may_write_any(middle, target, (offset + values.len()) as u64, length - values.len()),
    ;

    /// Shows that a read through coherent bytes that are never written returns the values they had when their policy became active.
    proof fn lemma_never_written_read(
        after: MemoryWriterState,
        before: MemoryWriterState,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
        read: Seq<u8>,
    )
        requires
            target.attachment.identifier.coherence is Coherent,
            read.len() == values.len(),
            is_never_written_holding(target, offset, values),
            reads_are_logged(after, before, target, offset, read),
        ensures
            read == values,
    ;

    /// Shows that a write or a read changes nothing about the memory writer except its log in that one allocation.
    broadcast proof fn lemma_accesses_keep_evidence(
        &self,
        before: &Self,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
    )
        requires
            writes_are_logged(self.writer_state(), before.writer_state(), target, offset, values)
                || reads_are_logged(
                self.writer_state(),
                before.writer_state(),
                target,
                offset,
                values,
            ),
        ensures
            #![trigger writes_are_logged(self.writer_state(), before.writer_state(), target, offset, values)]
            #![trigger reads_are_logged(self.writer_state(), before.writer_state(), target, offset, values)]
            self.writer_state().identity == before.writer_state().identity,
            self.writer_state().owned_turns == before.writer_state().owned_turns,
            self.writer_state().memberships.dom() == before.writer_state().memberships.dom(),
            forall|address_space: AddressSpaceLoc|
                #![trigger self.writer_state().membership(address_space)]
                before.writer_state().belongs_to(address_space) ==> self.writer_state().membership(
                    address_space,
                ).membership_fraction == before.writer_state().membership(
                    address_space,
                ).membership_fraction && self.writer_state().membership(
                    address_space,
                ).relevant_turns == before.writer_state().membership(address_space).relevant_turns,
            forall|other: AllocationAttachmentFraction, position: nat|
                #![trigger last_exclusive_value(self.writer_state(), other, position)]
                other.ownership.allocation.identifier.location
                    != target.attachment.ownership.allocation.identifier.location
                    ==> last_exclusive_value(self.writer_state(), other, position)
                    == last_exclusive_value(before.writer_state(), other, position),
    ;

    /// Shows that a memory writer with exclusive access to a fully coherent allocation reads from each byte the value it last wrote or read there.
    broadcast proof fn lemma_exclusive_access_reads_its_last_value(
        &self,
        before: &Self,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
    )
        requires
            target.attachment.owns_its_allocation(),
            has_exclusive_access(before.writer_state(), target.attachment),
            target.attachment.ownership.is_fully_coherent(),
            target.attachment.identifier.coherence is Coherent,
            writes_are_logged(self.writer_state(), before.writer_state(), target, offset, values)
                || reads_are_logged(
                self.writer_state(),
                before.writer_state(),
                target,
                offset,
                values,
            ),
        ensures
            #![trigger writes_are_logged(self.writer_state(), before.writer_state(), target, offset, values)]
            #![trigger reads_are_logged(self.writer_state(), before.writer_state(), target, offset, values)]
            ({
                let now = self.writer_state();
                let then = before.writer_state();
                let attachment = target.attachment;
                let start = target.start + offset;
                &&& forall|index: int|
                    #![trigger values[index]]
                    {
                        let earlier = last_exclusive_value(
                            then,
                            attachment,
                            (start + index) as nat,
                        );
                        reads_are_logged(now, then, target, offset, values) && 0 <= index
                            < values.len() && earlier is Some ==> earlier == Some(values[index])
                    }
                &&& forall|position: nat|
                    #![trigger last_exclusive_value(now, attachment, position)]
                    {
                        let index = position - start;
                        let earlier = last_exclusive_value(then, attachment, position);
                        let later = last_exclusive_value(now, attachment, position);
                        &&& 0 <= index < values.len() ==> later == Some(values[index])
                        &&& !(0 <= index < values.len()) && earlier is Some ==> later == earlier
                    }
            }),
    ;
}

// VERUS: a broadcast group marked this way is in force in every crate that imports this one, so a caller names none of its lemmas.
#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_memory_write_logs_default {
    MemoryWriter::lemma_accesses_keep_evidence,
    MemoryWriter::lemma_exclusive_access_reads_its_last_value,
}

} // verus!
