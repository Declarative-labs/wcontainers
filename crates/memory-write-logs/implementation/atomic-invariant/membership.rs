// What the interface says of a memory writer in an attachment's allocation, said of one membership only. Each definition
// here is the interface's definition of the same name with the membership already chosen, so that the proofs about
// one membership do not carry the memory writer's other memberships.
use vstd::prelude::*;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::AddressSpaceMembership;
use wcontainers_memory_write_logs::writer_policy::*;

verus! {

/// The membership that begins with the given one: its fraction, the relevant turns and what it knew sealed, and no log.
pub(crate) open spec fn membership_begun_with(
    given: AddressSpaceMembership,
) -> AddressSpaceMembership {
    AddressSpaceMembership {
        logs: Map::empty(),
        known_sealed_logs: IMap::new(
            |allocation: MemoryAllocationLoc| true,
            |allocation: MemoryAllocationLoc| given.known_sealed_logs.index(allocation),
        ),
        exclusive_checkpoints: Map::empty(),
        non_exclusive_checkpoints: Map::empty(),
        ..given
    }
}

/// Whether the membership has exclusive access to the allocation: all the ownership, all the membership, and each live attachment there.
pub(crate) open spec fn member_has_exclusive_access(
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
    address_space: AddressSpaceLoc,
) -> bool {
    &&& ownership.ownership_fraction == 1real
    &&& forall|attachment: AllocationAttachment| #[trigger]
        ownership.attachments.contains(attachment) ==> ownership.destroyed.contains(attachment)
            || attachment.address_space == address_space && membership.membership_fraction == 1real
}

/// Whether the membership has had exclusive access to the allocation since its latest step there, with no attachment of it destroyed since.
pub(crate) open spec fn member_has_exclusive_access_since_checkpoint(
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
    address_space: AddressSpaceLoc,
) -> bool {
    &&& member_has_exclusive_access(membership, ownership, address_space)
    &&& membership.exclusive_checkpoints.contains_key(ownership.allocation.identifier.location)
    &&& ownership.destroyed.subset_of(
        membership.exclusive_checkpoints.index(ownership.allocation.identifier.location),
    )
}

/// Whether the membership's log in the allocation is open, and records an exclusive checkpoint exactly when it has exclusive access.
pub(crate) open spec fn member_is_checkpointed(
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
    address_space: AddressSpaceLoc,
) -> bool {
    let allocation = ownership.allocation.identifier.location;
    let exclusive = member_has_exclusive_access(membership, ownership, address_space);
    &&& membership.logs.contains_key(allocation)
    &&& !membership.log(allocation).is_sealed()
    &&& membership.exclusive_checkpoints.contains_key(allocation) == exclusive
    &&& exclusive ==> ownership.destroyed.subset_of(
        membership.exclusive_checkpoints.index(allocation),
    )
}

/// Whether the later membership is the earlier one after its checkpoint in the allocation through the attachment.
pub(crate) open spec fn member_is_after_checkpoint(
    now: AddressSpaceMembership,
    then: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
    address_space: AddressSpaceLoc,
    attachment: AllocationAttachment,
) -> bool {
    let allocation = ownership.allocation.identifier.location;
    let same_log = then.logs.contains_key(allocation) && now.identifier(allocation)
        == then.identifier(allocation);
    let events = now.log(allocation)@;
    &&& now.membership_fraction == then.membership_fraction
    &&& now.logs.remove(allocation) == then.logs.remove(allocation)
    &&& now.known_sealed_logs == then.known_sealed_logs
    &&& now.exclusive_checkpoints.remove(allocation) == then.exclusive_checkpoints.remove(
        allocation,
    )
    &&& now.non_exclusive_checkpoints == if member_has_exclusive_access(
        now,
        ownership,
        address_space,
    ) {
        then.non_exclusive_checkpoints.remove(allocation)
    } else {
        then.non_exclusive_checkpoints.insert(allocation, attachment)
    }
    &&& now.relevant_turns == then.relevant_turns
    &&& member_is_checkpointed(now, ownership, address_space)
    &&& member_has_exclusive_access_since_checkpoint(then, ownership, address_space) ==> same_log
        && events == then.log(allocation)@
    &&& same_log ==> adds_only_checkpoints(then.log(allocation)@, events)
    &&& !same_log ==> adds_only_checkpoints(Seq::empty(), events)
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        now.known_sealed_logs.index(allocation).contains_key(other) ==> count(
            now.log(allocation).counts(),
            other,
        ) == now.known_sealed_logs.index(allocation).index(other)@.len()
}

/// Whether the later membership is the earlier one with the sealed log that the ended membership had in the allocation known in full, and no other.
pub(crate) open spec fn member_knows_sealed_log(
    now: AddressSpaceMembership,
    then: AddressSpaceMembership,
    allocation: MemoryAllocationLoc,
    ended: AddressSpaceMembership,
) -> bool {
    let log = ended.identifier(allocation);
    let sealed = now.known_sealed_logs.index(allocation).index(log);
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

/// The membership with one more event in its log in the allocation.
pub(crate) open spec fn member_with_event(
    membership: AddressSpaceMembership,
    allocation: MemoryAllocationLoc,
    event: WriterEvent,
) -> AddressSpaceMembership {
    AddressSpaceMembership {
        logs: membership.logs.insert(
            allocation,
            (
                membership.identifier(allocation),
                WriterEventLog(membership.log(allocation)@.push(event)),
            ),
        ),
        ..membership
    }
}

/// Whether the logs have the membership's log in the allocation exactly as the membership has it.
pub(crate) open spec fn member_logs_have_log(
    logs: WriterEventLogs,
    membership: AddressSpaceMembership,
    allocation: MemoryAllocationLoc,
) -> bool {
    &&& logs.contains_key(membership.identifier(allocation))
    &&& logs.index(membership.identifier(allocation)) == membership.log(allocation)
}

/// The write of the value by the memory writer with the identity through the attachment's bytes, as the interface's `write_through` says.
pub(crate) open spec fn member_write_through(
    attachment: AllocationAttachmentFraction,
    memory_writer: MemoryWriterLoc,
    position: nat,
    value: u8,
) -> ByteValue {
    ByteValue {
        policy_epoch: attachment.ownership.allocation.policy_epoch,
        position,
        value,
        attachment: attachment.identifier,
        memory_writer,
    }
}

/// Whether the later membership is the checkpointed one with its read added, unless exclusive after a non-coherent write, with the read's promise.
pub(crate) open spec fn member_read_is_logged(
    after: AddressSpaceMembership,
    checkpointed: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
    attachment: AllocationAttachment,
    memory_writer: MemoryWriterLoc,
    position: nat,
    value: u8,
) -> bool {
    let allocation = ownership.allocation.identifier.location;
    let log = checkpointed.log(allocation);
    let exclusive = member_has_exclusive_access(checkpointed, ownership, attachment.address_space);
    exists|logs: WriterEventLogs| #[trigger]
        logs_allow_read(
            logs,
            ownership.allocation.policy.allows,
            checkpointed.identifier(allocation),
            log,
            checkpointed.known_sealed_logs.index(allocation),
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
                member_with_event(
                    checkpointed,
                    allocation,
                    WriterEvent::Read(
                        member_write_through_read(
                            ownership,
                            attachment,
                            memory_writer,
                            position,
                            value,
                        ),
                    ),
                )
            }
            &&& exclusive ==> member_are_logs_of_exclusive_writer(logs, checkpointed, ownership)
        }
}

/// The read of the value by the memory writer with the identity through the attachment, as the interface's `write_through` says it.
pub(crate) open spec fn member_write_through_read(
    ownership: AllocationOwnershipFraction,
    attachment: AllocationAttachment,
    memory_writer: MemoryWriterLoc,
    position: nat,
    value: u8,
) -> ByteValue {
    ByteValue {
        policy_epoch: ownership.allocation.policy_epoch,
        position,
        value,
        attachment,
        memory_writer,
    }
}

/// Whether the logs are all the allocation's logs for a membership with exclusive access: its own log as it has it, every other sealed and counted by it.
pub(crate) open spec fn member_are_logs_of_exclusive_writer(
    logs: WriterEventLogs,
    membership: AddressSpaceMembership,
    ownership: AllocationOwnershipFraction,
) -> bool {
    let allocation = ownership.allocation.identifier.location;
    &&& logs_keep_policy(
        logs,
        ownership.allocation.policy.allows,
        ownership.allocation.policy_epoch,
    )
    &&& member_logs_have_log(logs, membership, allocation)
    &&& !membership.log(allocation).is_sealed()
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) && other != membership.identifier(allocation) ==> {
            &&& logs.index(other).is_sealed()
            &&& count(membership.log(allocation).counts(), other) == logs.index(other)@.len()
        }
    &&& ownership.is_fully_coherent() ==> has_only_coherent_writes(logs)
}

/// Whether the attachment is the earlier one with the new writer policy.
pub(crate) open spec fn member_is_policy_replaced(
    after: AllocationAttachmentFraction,
    before: AllocationAttachmentFraction,
    membership: AddressSpaceMembership,
    policy: WriterPolicy,
    logs: WriterEventLogs,
) -> bool {
    &&& member_are_logs_of_exclusive_writer(logs, membership, before.ownership)
    &&& after == (AllocationAttachmentFraction {
        ownership: AllocationOwnershipFraction {
            allocation: MemoryAllocation {
                policy_epoch: before.ownership.allocation.policy_epoch + 1,
                policy,
                policy_starting_values: values_after(
                    logs,
                    membership.identifier(before.ownership.allocation.identifier.location),
                    before.ownership,
                ),
                ..before.ownership.allocation
            },
            ..before.ownership
        },
        ..before
    })
}

} // verus!
