// The proofs about logged reads and writes of several bytes, which are plain data: each byte is one checkpoint step and
// one access step, and the statements about several bytes follow from the definitions.
use vstd::prelude::*;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::*;

verus! {

/// Shows that a checkpoint and at most one more event in one allocation leave the memory writer's latest values in every other allocation as they were.
proof fn lemma_event_keeps_latest_values_elsewhere(
    after: MemoryWriterState,
    checkpointed: MemoryWriterState,
    middle: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    event: WriterEvent,
)
    requires
        is_after_checkpoint(checkpointed, middle, attachment),
        after == with_event(checkpointed, attachment, event) || after == checkpointed,
    ensures
        forall|other: AllocationAttachmentFraction, position: nat|
            #![trigger last_exclusive_value(after, other, position)]
            other.ownership.allocation.identifier.location
                != attachment.ownership.allocation.identifier.location ==> last_exclusive_value(
                after,
                other,
                position,
            ) == last_exclusive_value(middle, other, position),
{
    let home = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    assert forall|other: AllocationAttachmentFraction, position: nat|
        other.ownership.allocation.identifier.location
            != allocation implies #[trigger] last_exclusive_value(after, other, position)
        == last_exclusive_value(middle, other, position) by {
        let space = other.identifier.address_space;
        let there = other.ownership.allocation.identifier.location;
        let now = after.membership(space);
        let held = checkpointed.membership(space);
        let then = middle.membership(space);
        assert(after.belongs_to(space) == middle.belongs_to(space));
        if space == home {
            assert(held.logs.remove(allocation).index(there) == held.logs.index(there));
            assert(then.logs.remove(allocation).index(there) == then.logs.index(there));
            assert(held.exclusive_checkpoints.remove(allocation).contains_key(there)
                == held.exclusive_checkpoints.contains_key(there));
            assert(then.exclusive_checkpoints.remove(allocation).contains_key(there)
                == then.exclusive_checkpoints.contains_key(there));
            assert(held.exclusive_checkpoints.remove(allocation).index(there)
                == held.exclusive_checkpoints.index(there));
            assert(then.exclusive_checkpoints.remove(allocation).index(there)
                == then.exclusive_checkpoints.index(there));
            if after == checkpointed {
                assert(now == held);
            }
            assert(now.logs.index(there) == held.logs.index(there));
            assert(now.exclusive_checkpoints == held.exclusive_checkpoints);
            assert(now.membership_fraction == then.membership_fraction);
        } else {
            assert(held == then);
            assert(now == held);
        }
        assert(has_exclusive_access(after, other) == has_exclusive_access(middle, other));
    }
}

/// Shows that logged writes or reads leave the memory writer's identity, memberships, membership fractions and latest values elsewhere as they were.
pub(crate) proof fn lemma_accesses_keep_evidence(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        writes_are_logged(after, before, target, offset, values) || reads_are_logged(
            after,
            before,
            target,
            offset,
            values,
        ),
    ensures
        after.identity == before.identity,
        after.owned_turns == before.owned_turns,
        after.memberships.dom() == before.memberships.dom(),
        forall|address_space: AddressSpaceLoc|
            #![trigger after.membership(address_space)]
            before.belongs_to(address_space) ==> after.membership(address_space).membership_fraction
                == before.membership(address_space).membership_fraction && after.membership(
                address_space,
            ).relevant_turns == before.membership(address_space).relevant_turns,
        forall|other: AllocationAttachmentFraction, position: nat|
            #![trigger last_exclusive_value(after, other, position)]
            other.ownership.allocation.identifier.location
                != target.attachment.ownership.allocation.identifier.location
                ==> last_exclusive_value(after, other, position) == last_exclusive_value(
                before,
                other,
                position,
            ),
    decreases values.len(),
{
    let ownership = target.attachment.ownership;
    let home = target.attachment.identifier.address_space;
    if values.len() > 0 {
        if writes_are_logged(after, before, target, offset, values) {
            let (middle, checkpointed) = choose|
                middle: MemoryWriterState,
                checkpointed: MemoryWriterState,
            |
                #![trigger is_after_checkpoint(checkpointed, middle, target.attachment)]
                writes_are_logged(middle, before, target, offset, values.drop_last())
                    && is_after_checkpoint(checkpointed, middle, target.attachment) && after
                    == with_event(
                    checkpointed,
                    target.attachment,
                    WriterEvent::Write(writes_to(checkpointed, target, offset, values).last()),
                );
            lemma_accesses_keep_evidence(middle, before, target, offset, values.drop_last());
            assert(checkpointed.memberships.dom() =~= middle.memberships.dom());
            assert(after.memberships.dom() =~= checkpointed.memberships.dom());
            lemma_event_keeps_latest_values_elsewhere(
                after,
                checkpointed,
                middle,
                target.attachment,
                WriterEvent::Write(writes_to(checkpointed, target, offset, values).last()),
            );
            assert forall|address_space: AddressSpaceLoc|
                #![trigger after.membership(address_space)]
                before.belongs_to(address_space) implies after.membership(
                address_space,
            ).membership_fraction == before.membership(address_space).membership_fraction
                && after.membership(address_space).relevant_turns == before.membership(
                address_space,
            ).relevant_turns by {
                assert(middle.membership(address_space).membership_fraction == before.membership(
                    address_space,
                ).membership_fraction);
                assert(middle.membership(address_space).relevant_turns == before.membership(
                    address_space,
                ).relevant_turns);
                if address_space != home {
                    assert(checkpointed.membership(address_space) == middle.membership(
                        address_space,
                    ));
                    assert(after.membership(address_space) == checkpointed.membership(
                        address_space,
                    ));
                }
            }
        } else if target.attachment.identifier.coherence is Coherent {
            let (middle, checkpointed) = choose|
                middle: MemoryWriterState,
                checkpointed: MemoryWriterState,
            |
                #![trigger is_after_checkpoint(checkpointed, middle, target.attachment)]
                reads_are_logged(middle, before, target, offset, values.drop_last())
                    && is_after_checkpoint(checkpointed, middle, target.attachment)
                    && read_is_logged(
                    after,
                    checkpointed,
                    target.attachment,
                    (target.start + offset + values.len() - 1) as nat,
                    values.last(),
                );
            lemma_accesses_keep_evidence(middle, before, target, offset, values.drop_last());
            assert(checkpointed.memberships.dom() =~= middle.memberships.dom());
            assert(after.memberships.dom() =~= checkpointed.memberships.dom());
            let at = (target.start + offset + values.len() - 1) as nat;
            let held = checkpointed.membership(home);
            let event = WriterEvent::Read(
                write_through(checkpointed, target.attachment, at, values.last()),
            );
            let logs = choose|logs: WriterEventLogs| #[trigger]
                logs_allow_read(
                    logs,
                    ownership.allocation.policy.allows,
                    held.identifier(ownership.allocation.identifier.location),
                    held.log(ownership.allocation.identifier.location),
                    held.known_sealed_logs.index(ownership.allocation.identifier.location),
                    ownership.allocation,
                    at,
                    values.last(),
                ) && {
                    &&& after == if has_exclusive_access(checkpointed, target.attachment)
                        && has_non_coherent_write(logs, ownership.allocation.policy_epoch) {
                        checkpointed
                    } else {
                        with_event(checkpointed, target.attachment, event)
                    }
                    &&& has_exclusive_access(checkpointed, target.attachment)
                        ==> are_logs_of_exclusive_writer(logs, checkpointed, target.attachment)
                };
            lemma_event_keeps_latest_values_elsewhere(
                after,
                checkpointed,
                middle,
                target.attachment,
                event,
            );
            assert forall|address_space: AddressSpaceLoc|
                #![trigger after.membership(address_space)]
                before.belongs_to(address_space) implies after.membership(
                address_space,
            ).membership_fraction == before.membership(address_space).membership_fraction
                && after.membership(address_space).relevant_turns == before.membership(
                address_space,
            ).relevant_turns by {
                assert(middle.membership(address_space).membership_fraction == before.membership(
                    address_space,
                ).membership_fraction);
                assert(middle.membership(address_space).relevant_turns == before.membership(
                    address_space,
                ).relevant_turns);
                if address_space != home {
                    assert(checkpointed.membership(address_space) == middle.membership(
                        address_space,
                    ));
                    assert(after.membership(address_space) == checkpointed.membership(
                        address_space,
                    ));
                }
            }
        }
    }
}

/// Shows that after writes of values from the offset on, the memory writer may still write any values to the bytes after them.
pub(crate) proof fn lemma_may_write_any_after_writes(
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
{
    let ownership = target.attachment.ownership;
    let from = (offset + values.len()) as u64;
    lemma_accesses_keep_evidence(middle, before, target, offset, values);
    assert forall|more: Seq<u8>| more.len() <= length - values.len() implies #[trigger] may_write(
        middle,
        target,
        from,
        more,
    ) by {
        let all = values + more;
        assert(may_write(before, target, offset, all));
        assert forall|index: int| 0 <= index < more.len() implies (
        ownership.allocation.policy.allows)(
            #[trigger] writes_to(middle, target, from, more)[index],
        ) by {
            assert(writes_to(middle, target, from, more)[index] == writes_to(
                before,
                target,
                offset,
                all,
            )[values.len() + index]);
        }
    }
}

/// Shows that a read through coherent bytes that are never written returns the values they had when their policy began.
pub(crate) proof fn lemma_never_written_read(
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
    decreases read.len(),
{
    if read.len() > 0 {
        let ownership = target.attachment.ownership;
        let allocation = ownership.allocation.identifier.location;
        let space = target.attachment.identifier.address_space;
        let last = read.len() - 1;
        let position = (target.start + offset + last) as nat;
        let (middle, checkpointed) = choose|
            middle: MemoryWriterState,
            checkpointed: MemoryWriterState,
        |
            #![trigger is_after_checkpoint(checkpointed, middle, target.attachment)]
            reads_are_logged(middle, before, target, offset, read.drop_last())
                && is_after_checkpoint(checkpointed, middle, target.attachment) && read_is_logged(
                after,
                checkpointed,
                target.attachment,
                (target.start + offset + read.len() - 1) as nat,
                read.last(),
            );
        assert(is_never_written_holding(target, offset, values.drop_last())) by {
            assert forall|index: int|
                0 <= index
                    < values.drop_last().len() implies ownership.allocation.policy_starting_values.index(
            (target.start + offset + index) as nat) =~= ISet::<u8>::empty().insert(
                #[trigger] values.drop_last()[index],
            ) by {
                assert(values.drop_last()[index] == values[index]);
            }
        }
        lemma_never_written_read(
            middle,
            before,
            target,
            offset,
            values.drop_last(),
            read.drop_last(),
        );
        let reader = checkpointed.membership(space).identifier(allocation);
        let log = checkpointed.membership(space).log(allocation);
        let known = checkpointed.membership(space).known_sealed_logs.index(allocation);
        let value = read.last();
        let logs = choose|logs: WriterEventLogs| #[trigger]
            logs_allow_read(
                logs,
                ownership.allocation.policy.allows,
                reader,
                log,
                known,
                ownership.allocation,
                position,
                value,
            );
        // The policy allows only coherent writes, so the logs have no write through non-coherent bytes and none to the byte.
        assert(!has_non_coherent_write(logs, ownership.allocation.policy_epoch)) by {
            if has_non_coherent_write(logs, ownership.allocation.policy_epoch) {
                let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
                    has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write && {
                        let write = logs.index(writer)@[index]->Write_0;
                        write.policy_epoch == ownership.allocation.policy_epoch
                            && write.attachment.coherence is NonCoherent
                    };
                assert((ownership.allocation.policy.allows)(logs.index(writer)@[index]->Write_0));
            }
        }
        crate::log_lemmas::lemma_possible_value_is_first_or_written(
            logs,
            followed(log, reader),
            ownership.allocation,
            position,
            value,
        );
        if is_written(logs, ownership.allocation, position, value) {
            let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write
                    && fixed_value(logs, writer, index, ownership.allocation, position) == Some(
                    value,
                );
            assert((ownership.allocation.policy.allows)(logs.index(writer)@[index]->Write_0));
            assert(false);
        }
        assert(ownership.allocation.policy_starting_values.index(position) =~= ISet::<
            u8,
        >::empty().insert(values[last]));
        assert(value == values[last]);
        assert(read =~= values) by {
            assert forall|index: int| 0 <= index < read.len() implies read[index]
                == values[index] by {
                if index < last {
                    assert(read.drop_last()[index] == read[index]);
                    assert(values.drop_last()[index] == values[index]);
                }
            }
        }
    }
}

/// Returns the index of the latest write or read of the byte after the events' latest checkpoint, with no checkpoint or access of it after.
proof fn latest_fixing_event(
    events: Seq<WriterEvent>,
    allocation: MemoryAllocation,
    position: nat,
) -> (index: int)
    requires
        last_fixed_value(events, allocation, position) is Some,
    ensures
        0 <= index < events.len(),
        accessed_value(events[index], allocation, position) == last_fixed_value(
            events,
            allocation,
            position,
        ),
        forall|later: int|
            index < later < events.len() ==> !(#[trigger] events[later] is Checkpoint)
                && accessed_value(events[later], allocation, position) is None,
    decreases events.len(),
{
    if accessed_value(events.last(), allocation, position) is Some {
        events.len() - 1
    } else {
        let index = latest_fixing_event(events.drop_last(), allocation, position);
        assert forall|later: int| index < later < events.len() implies !(
        #[trigger] events[later] is Checkpoint) && accessed_value(
            events[later],
            allocation,
            position,
        ) is None by {
            if later < events.len() - 1 {
                assert(events.drop_last()[later] == events[later]);
            }
        }
        index
    }
}

/// Shows that after one more exclusive access by a memory writer, the value it last wrote or read is that access's value there and as before elsewhere.
proof fn lemma_last_values_after_one_more(
    after: MemoryWriterState,
    middle: MemoryWriterState,
    checkpointed: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
    event: WriterEvent,
)
    requires
        values.len() > 0,
        has_exclusive_access(middle, target.attachment),
        is_after_checkpoint(checkpointed, middle, target.attachment),
        after == with_event(checkpointed, target.attachment, event),
        !(event is Checkpoint),
        forall|position: nat| #[trigger]
            accessed_value(event, target.attachment.ownership.allocation, position) == if position
                == (target.start + offset + values.len() - 1) as nat {
                Some(values.last())
            } else {
                None::<u8>
            },
        forall|position: nat|
            #![trigger last_exclusive_value(middle, target.attachment, position)]
            {
                let index = position - target.start - offset;
                &&& 0 <= index < values.len() - 1 ==> last_exclusive_value(
                    middle,
                    target.attachment,
                    position,
                ) == Some(values.drop_last()[index])
                &&& !(0 <= index < values.len() - 1) && last_exclusive_value(
                    before,
                    target.attachment,
                    position,
                ) is Some ==> last_exclusive_value(middle, target.attachment, position)
                    == last_exclusive_value(before, target.attachment, position)
            },
    ensures
        has_exclusive_access(after, target.attachment),
        forall|position: nat|
            #![trigger last_exclusive_value(after, target.attachment, position)]
            {
                let index = position - target.start - offset;
                &&& 0 <= index < values.len() ==> last_exclusive_value(
                    after,
                    target.attachment,
                    position,
                ) == Some(values[index])
                &&& !(0 <= index < values.len()) && last_exclusive_value(
                    before,
                    target.attachment,
                    position,
                ) is Some ==> last_exclusive_value(after, target.attachment, position)
                    == last_exclusive_value(before, target.attachment, position)
            },
{
    let attachment = target.attachment;
    let space = attachment.identifier.address_space;
    let allocation = attachment.ownership.allocation.identifier.location;
    let at = (target.start + offset + values.len() - 1) as nat;
    let then = checkpointed.membership(space);
    let events = then.log(allocation)@;
    assert(has_exclusive_access(checkpointed, attachment));
    assert(after.membership(space).log(allocation)@ == events.push(event));
    assert(events.push(event).drop_last() =~= events);
    assert(after.membership(space).exclusive_checkpoints == then.exclusive_checkpoints);
    assert forall|position: nat|
        #![trigger last_exclusive_value(after, attachment, position)]
        {
            let index = position - target.start - offset;
            &&& 0 <= index < values.len() ==> last_exclusive_value(after, attachment, position)
                == Some(values[index])
            &&& !(0 <= index < values.len()) && last_exclusive_value(
                before,
                attachment,
                position,
            ) is Some ==> last_exclusive_value(after, attachment, position) == last_exclusive_value(
                before,
                attachment,
                position,
            )
        } by {
        let index = position - target.start - offset;
        let memory = attachment.ownership.allocation;
        assert(accessed_value(event, memory, position) == accessed_value(
            event,
            attachment.ownership.allocation,
            position,
        ));
        if position == at {
            assert(last_fixed_value(events.push(event), memory, position) == Some(values.last()));
        } else {
            assert(last_fixed_value(events.push(event), memory, position) == last_fixed_value(
                events,
                memory,
                position,
            ));
            if last_exclusive_value(middle, attachment, position) is Some {
                assert(then.log(allocation)@ == middle.membership(space).log(allocation)@);
            }
            if 0 <= index < values.len() - 1 {
                assert(values.drop_last()[index] == values[index]);
            }
        }
    }
}

/// Shows that a memory writer with exclusive access to a fully coherent allocation reads from each byte the value it last wrote or read there.
pub(crate) proof fn lemma_exclusive_access_reads_its_last_value(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        target.attachment.owns_its_allocation(),
        has_exclusive_access(before, target.attachment),
        target.attachment.ownership.is_fully_coherent(),
        target.attachment.identifier.coherence is Coherent,
        writes_are_logged(after, before, target, offset, values) || reads_are_logged(
            after,
            before,
            target,
            offset,
            values,
        ),
    ensures
        has_exclusive_access(after, target.attachment),
        forall|index: int|
            0 <= index < values.len() && reads_are_logged(after, before, target, offset, values)
                && last_exclusive_value(
                before,
                target.attachment,
                (target.start + offset + index) as nat,
            ) is Some ==> last_exclusive_value(
                before,
                target.attachment,
                (target.start + offset + index) as nat,
            ) == Some(#[trigger] values[index]),
        forall|position: nat|
            #![trigger last_exclusive_value(after, target.attachment, position)]
            {
                let index = position - target.start - offset;
                &&& 0 <= index < values.len() ==> last_exclusive_value(
                    after,
                    target.attachment,
                    position,
                ) == Some(values[index])
                &&& !(0 <= index < values.len()) && last_exclusive_value(
                    before,
                    target.attachment,
                    position,
                ) is Some ==> last_exclusive_value(after, target.attachment, position)
                    == last_exclusive_value(before, target.attachment, position)
            },
    decreases values.len(),
{
    let attachment = target.attachment;
    let ownership = attachment.ownership;
    let allocation = ownership.allocation.identifier.location;
    let space = attachment.identifier.address_space;
    if values.len() > 0 {
        let last = values.len() - 1;
        let at = (target.start + offset + last) as nat;
        let value = values.last();
        let memory = ownership.allocation;
        if reads_are_logged(after, before, target, offset, values) {
            let (middle, checkpointed) = choose|
                middle: MemoryWriterState,
                checkpointed: MemoryWriterState,
            |
                #![trigger is_after_checkpoint(checkpointed, middle, attachment)]
                reads_are_logged(middle, before, target, offset, values.drop_last())
                    && is_after_checkpoint(checkpointed, middle, attachment) && read_is_logged(
                    after,
                    checkpointed,
                    attachment,
                    (target.start + offset + values.len() - 1) as nat,
                    values.last(),
                );
            lemma_exclusive_access_reads_its_last_value(
                middle,
                before,
                target,
                offset,
                values.drop_last(),
            );
            let membership = checkpointed.membership(space);
            let reader = membership.identifier(allocation);
            let log = membership.log(allocation);
            assert(has_exclusive_access(checkpointed, attachment));
            let event = WriterEvent::Read(write_through(checkpointed, attachment, at, value));
            let logs = choose|logs: WriterEventLogs| #[trigger]
                logs_allow_read(
                    logs,
                    ownership.allocation.policy.allows,
                    reader,
                    log,
                    membership.known_sealed_logs.index(allocation),
                    memory,
                    at,
                    value,
                ) && {
                    &&& after == if has_exclusive_access(checkpointed, attachment)
                        && has_non_coherent_write(logs, ownership.allocation.policy_epoch) {
                        checkpointed
                    } else {
                        with_event(checkpointed, attachment, event)
                    }
                    &&& has_exclusive_access(checkpointed, attachment)
                        ==> are_logs_of_exclusive_writer(logs, checkpointed, attachment)
                };
            // The exclusive writer's logs have only coherent writes, so the read is logged.
            assert(has_only_coherent_writes(logs));
            assert(!has_non_coherent_write(logs, ownership.allocation.policy_epoch));
            assert(after == with_event(checkpointed, attachment, event));
            assert forall|position: nat| #[trigger]
                accessed_value(event, memory, position) == if position == at {
                    Some(value)
                } else {
                    None::<u8>
                } by {}
            assert(last_exclusive_value(middle, attachment, at) == last_exclusive_value(
                middle,
                attachment,
                at,
            ));
            lemma_last_values_after_one_more(
                after,
                middle,
                checkpointed,
                before,
                target,
                offset,
                values,
                event,
            );
            if last_exclusive_value(before, attachment, at) is Some {
                // The writer had exclusive access at its step before this read, so its checkpoint added nothing to its log.
                assert(log@ == middle.membership(space).log(allocation)@);
                let index = latest_fixing_event(log@, memory, at);
                lemma_last_checkpoint_after(log@, index);
                assert(logs.index(reader) == log);
                crate::log_lemmas::lemma_exclusive_access_reads_its_last_value(
                    logs,
                    reader,
                    memory,
                    at,
                    index,
                );
            }
            assert forall|index: int|
                0 <= index < values.len() && last_exclusive_value(
                    before,
                    attachment,
                    (target.start + offset + index) as nat,
                ) is Some implies last_exclusive_value(
                before,
                attachment,
                (target.start + offset + index) as nat,
            ) == Some(#[trigger] values[index]) by {
                if index < last {
                    assert(values.drop_last()[index] == values[index]);
                }
            }
        } else {
            let (middle, checkpointed) = choose|
                middle: MemoryWriterState,
                checkpointed: MemoryWriterState,
            |
                #![trigger is_after_checkpoint(checkpointed, middle, attachment)]
                writes_are_logged(middle, before, target, offset, values.drop_last())
                    && is_after_checkpoint(checkpointed, middle, attachment) && after == with_event(
                    checkpointed,
                    attachment,
                    WriterEvent::Write(writes_to(checkpointed, target, offset, values).last()),
                );
            lemma_exclusive_access_reads_its_last_value(
                middle,
                before,
                target,
                offset,
                values.drop_last(),
            );
            let event = WriterEvent::Write(writes_to(checkpointed, target, offset, values).last());
            assert(writes_to(checkpointed, target, offset, values).last() == write_through(
                checkpointed,
                attachment,
                at,
                value,
            ));
            assert forall|position: nat| #[trigger]
                accessed_value(event, memory, position) == if position == at {
                    Some(value)
                } else {
                    None::<u8>
                } by {}
            lemma_last_values_after_one_more(
                after,
                middle,
                checkpointed,
                before,
                target,
                offset,
                values,
                event,
            );
        }
    }
}

/// Shows that an event after which no checkpoint comes, and which is none itself, comes after the latest checkpoint.
proof fn lemma_last_checkpoint_after(events: Seq<WriterEvent>, index: int)
    requires
        0 <= index < events.len(),
        !(events[index] is Checkpoint),
        forall|later: int|
            index < later < events.len() ==> !(#[trigger] events[later] is Checkpoint),
    ensures
        last_checkpoint(events) < index,
    decreases events.len(),
{
    let length = events.len() as int;
    assert(events.last() == events[length - 1]);
    assert(!(events[length - 1] is Checkpoint));
    let shorter = events.drop_last();
    if index < length - 1 {
        assert forall|later: int| index < later < shorter.len() implies !(
        #[trigger] shorter[later] is Checkpoint) by {
            assert(shorter[later] == events[later]);
        }
        assert(shorter[index] == events[index]);
        lemma_last_checkpoint_after(shorter, index);
    } else {
        lemma_last_checkpoint_bounded(shorter);
    }
    assert(last_checkpoint(events) == last_checkpoint(shorter));
}

/// Shows that the latest checkpoint is an index of the events or -1.
proof fn lemma_last_checkpoint_bounded(events: Seq<WriterEvent>)
    ensures
        -1 <= last_checkpoint(events) < events.len(),
    decreases events.len(),
{
    if events.len() > 0 && !(events.last() is Checkpoint) {
        lemma_last_checkpoint_bounded(events.drop_last());
    }
}

} // verus!
