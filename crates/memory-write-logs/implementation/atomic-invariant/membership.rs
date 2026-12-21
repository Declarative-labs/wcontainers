// What the interface says of a memory writer in an attachment's allocation, said of one membership alone. Each definition
// here is the interface's definition of the same name with the membership already chosen, so that the proofs about
// one membership do not carry the memory writer's other memberships.
use vstd::prelude::*;
use vstd::resource::Loc;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::AddressSpaceMembership;
use wcontainers_memory_write_logs::writer_policy::*;

verus! {

/// What a memory writer has in an address space when its membership begins with the tasks: their fractions, and no log.
pub(crate) open spec fn membership_begun_with(
    tasks: AddressSpaceMembership,
) -> AddressSpaceMembership {
    AddressSpaceMembership {
        logs: Map::empty(),
        known: IMap::new(|allocation: Loc| true, |allocation: Loc| WriterEventLogs::empty()),
        alone: Map::empty(),
        ..tasks
    }
}

/// Whether the membership is alone in the allocation whose ownership this is all of.
pub(crate) open spec fn member_is_alone(
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
) -> bool {
    &&& ownership.ownership_fraction == 1real
    &&& forall|attachment: AllocationAttachment| #[trigger]
        ownership.attachments.contains(attachment) ==> ownership.destroyed.contains(attachment)
            || membership.tasks.index(attachment.address_space) == 1real
}

/// Whether the membership is alone in the allocation as at its latest step there, with no attachment of it ended since.
pub(crate) open spec fn member_is_alone_since_checkpoint(
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
) -> bool {
    &&& member_is_alone(membership, ownership)
    &&& membership.alone.contains_key(ownership.id())
    &&& ownership.destroyed.subset_of(membership.alone.index(ownership.id()))
}

/// Whether the membership's log in the allocation is open, and has the whole write access exactly when it is alone.
pub(crate) open spec fn member_is_checkpointed(
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
) -> bool {
    let allocation = ownership.id();
    let alone = member_is_alone(membership, ownership);
    &&& membership.logs.contains_key(allocation)
    &&& !membership.log(allocation).is_closed()
    &&& membership.alone.contains_key(allocation) == alone
    &&& alone ==> ownership.destroyed.subset_of(membership.alone.index(allocation))
    &&& (membership.log(allocation).fraction() == 1real) == alone
}

/// Whether the later membership is the earlier one after its checkpoint in the allocation.
pub(crate) open spec fn member_is_after_checkpoint(
    now: AddressSpaceMembership,
    then: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
) -> bool {
    let allocation = ownership.id();
    let same_log = then.logs.contains_key(allocation) && now.identifier(allocation)
        == then.identifier(allocation);
    let entries = now.log(allocation)@;
    &&& now.tasks == then.tasks
    &&& now.logs.remove(allocation) == then.logs.remove(allocation)
    &&& now.known.remove(allocation) == then.known.remove(allocation)
    &&& now.alone.remove(allocation) == then.alone.remove(allocation)
    &&& member_is_checkpointed(now, ownership)
    &&& member_is_alone_since_checkpoint(then, ownership) ==> same_log && entries == then.log(
        allocation,
    )@ && now.known.index(allocation) == then.known.index(allocation)
    &&& same_log ==> adds_only_checkpoints(then.log(allocation)@, entries)
    &&& !same_log ==> adds_only_checkpoints(Seq::empty(), entries)
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        then.known.index(allocation).contains_key(other) ==> now.known.index(
            allocation,
        ).contains_key(other)
}

/// Whether the later membership is the earlier one with the closed log that the tasks had in the allocation known in full.
pub(crate) open spec fn member_knows_closed_log(
    now: AddressSpaceMembership,
    then: AddressSpaceMembership,
    allocation: Loc,
    tasks: AddressSpaceMembership,
) -> bool {
    let log = tasks.identifier(allocation);
    &&& now == (AddressSpaceMembership { known: now.known, ..then })
    &&& now.known.remove(allocation) == then.known.remove(allocation)
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        then.known.index(allocation).contains_key(other) ==> now.known.index(
            allocation,
        ).contains_key(other)
    &&& now.known.index(allocation).contains_key(log)
    &&& now.known.index(allocation).index(log).is_closed()
    &&& adds_only_checkpoints(tasks.log(allocation)@, now.known.index(allocation).index(log)@)
}

/// The membership with one more entry in its log in the allocation.
pub(crate) open spec fn member_with_entry(
    membership: AddressSpaceMembership,
    allocation: Loc,
    entry: WriterEvent,
) -> AddressSpaceMembership {
    AddressSpaceMembership {
        logs: membership.logs.insert(
            allocation,
            (
                membership.identifier(allocation),
                WriterEventLog(membership.log(allocation)@.push(entry)),
            ),
        ),
        ..membership
    }
}

/// Whether the logs have the membership's log in the allocation exactly as the membership has it.
pub(crate) open spec fn member_logs_have_log(
    logs: WriterEventLogs,
    membership: AddressSpaceMembership,
    allocation: Loc,
) -> bool {
    &&& logs.contains_key(membership.identifier(allocation))
    &&& logs.index(membership.identifier(allocation)) == membership.log(allocation)
}

/// The write of the value by the memory writer with the identity through the attachment's bytes, as the interface's `write_through` says.
pub(crate) open spec fn member_write_through(
    attachment: AllocationAttachmentFraction,
    memory_writer: Loc,
    position: nat,
    value: u8,
) -> ByteValue {
    ByteValue {
        allocation: attachment.ownership@,
        policy_epoch: attachment.ownership.allocation.policy_epoch,
        position,
        value,
        attachment: attachment.identifier,
        memory_writer,
    }
}

/// The read entry of the value through the attachment, by a reader with the log, marked when it was made alone after a non-coherent write.
pub(crate) open spec fn read_entry(
    logs: WriterEventLogs,
    alone: bool,
    log: WriterEventLog,
    byte: ByteUnderPolicy,
    value: u8,
    attachment: AllocationAttachment,
    memory_writer: Loc,
) -> WriterEvent {
    WriterEvent::Read {
        byte: ByteValue {
            allocation: byte.allocation,
            policy_epoch: byte.policy_epoch,
            position: byte.position,
            value,
            attachment,
            memory_writer,
        },
        fraction: log.fraction(),
        after_non_coherent_write: alone && has_non_coherent_write(logs, byte.policy_epoch),
    }
}

/// Whether the later membership is the checkpointed one with its read of the value added, which the read's promise holds for.
pub(crate) open spec fn member_read_is_logged(
    after: AddressSpaceMembership,
    checkpointed: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
    attachment: AllocationAttachment,
    memory_writer: Loc,
    position: nat,
    value: u8,
) -> bool {
    let allocation = ownership.id();
    let log = checkpointed.log(allocation);
    let byte = ownership.byte(position);
    let alone = member_is_alone(checkpointed, ownership);
    exists|logs: WriterEventLogs| #[trigger]
        logs_allow_read(
            logs,
            ownership.allocation.policy.allows,
            checkpointed.identifier(allocation),
            log,
            checkpointed.known.index(allocation),
            byte,
            value,
        ) && {
            &&& after == member_with_entry(
                checkpointed,
                allocation,
                read_entry(logs, alone, log, byte, value, attachment, memory_writer),
            )
            &&& alone && ownership.has_only_coherent_attachments() ==> has_only_coherent_writes(
                logs,
            )
        }
}

/// Whether the logs are all the allocation's logs for a membership that is alone.
pub(crate) open spec fn member_are_logs_of_alone_writer(
    logs: WriterEventLogs,
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
) -> bool {
    let allocation = ownership.id();
    &&& logs_keep_policy(
        logs,
        ownership.allocation.policy.allows,
        ownership.allocation.policy_epoch,
    )
    &&& member_logs_have_log(logs, membership, allocation)
    &&& membership.log(allocation).fraction() == 1real
    &&& !membership.log(allocation).is_closed()
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) && other != membership.identifier(allocation) ==> logs.index(
            other,
        ).is_closed()
    &&& ownership.has_only_coherent_attachments() ==> has_only_coherent_writes(logs)
}

/// Whether the attachment is the earlier one with a new writer policy and access ordering.
pub(crate) open spec fn member_is_policy_replaced(
    after: AllocationAttachmentFraction,
    before: AllocationAttachmentFraction,
    membership: AddressSpaceMembership,
    allows: spec_fn(ByteValue) -> bool,
    access_ordering: AccessOrdering,
    logs: WriterEventLogs,
) -> bool {
    &&& member_are_logs_of_alone_writer(logs, membership, before.ownership)
    &&& after == (AllocationAttachmentFraction {
        ownership: AllocationOwnershipFraction {
            allocation: MemoryAllocation {
                policy_epoch: before.ownership.allocation.policy_epoch + 1,
                policy: WriterPolicy {
                    allows,
                    access_ordering,
                    policy_starting_values: values_after(
                        logs,
                        membership.identifier(before.ownership.id()),
                        before.ownership,
                    ),
                },
                ..before.ownership.allocation
            },
            ..before.ownership
        },
        ..before
    })
}

} // verus!
