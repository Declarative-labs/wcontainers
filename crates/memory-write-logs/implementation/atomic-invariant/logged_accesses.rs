// The proofs about logged reads and writes of several bytes, which are plain data: each byte is one checkpoint step and
// one access step, and the statements about several bytes follow from the definitions.
use vstd::prelude::*;
use vstd::resource::Loc;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::*;

verus! {

/// Shows that a checkpoint and one more entry in one allocation leave the memory writer's latest values in every other allocation as they were.
proof fn lemma_entry_keeps_latest_values_elsewhere(
    after: MemoryWriterState,
    checkpointed: MemoryWriterState,
    middle: MemoryWriterState,
    attachment: AllocationAttachmentFraction,
    entry: WriterEvent,
)
    requires
        is_after_checkpoint(checkpointed, middle, attachment),
        after == with_event(checkpointed, attachment, entry),
    ensures
        forall|other: AllocationAttachmentFraction, position: nat|
            #![trigger last_value_alone(after, other, position)]
            other.ownership.id() != attachment.ownership.id() ==> last_value_alone(
                after,
                other,
                position,
            ) == last_value_alone(middle, other, position),
{
    let home = attachment.identifier.address_space;
    let allocation = attachment.ownership.id();
    assert forall|other: AllocationAttachmentFraction, position: nat|
        other.ownership.id() != allocation implies #[trigger] last_value_alone(
        after,
        other,
        position,
    ) == last_value_alone(middle, other, position) by {
        let space = other.identifier.address_space;
        let there = other.ownership.id();
        let now = after.membership(space);
        let held = checkpointed.membership(space);
        let then = middle.membership(space);
        assert(after.belongs_to(space) == middle.belongs_to(space));
        if space == home {
            assert(held.logs.remove(allocation).index(there) == held.logs.index(there));
            assert(then.logs.remove(allocation).index(there) == then.logs.index(there));
            assert(held.alone.remove(allocation).contains_key(there) == held.alone.contains_key(
                there,
            ));
            assert(then.alone.remove(allocation).contains_key(there) == then.alone.contains_key(
                there,
            ));
            assert(held.alone.remove(allocation).index(there) == held.alone.index(there));
            assert(then.alone.remove(allocation).index(there) == then.alone.index(there));
            assert(now.logs.index(there) == held.logs.index(there));
            assert(now.alone == held.alone);
            assert(now.tasks == then.tasks);
        } else {
            assert(held == then);
            assert(now == held);
        }
        assert(is_alone(after, other) == is_alone(middle, other));
    }
}

/// Shows that logged writes or reads leave the memory writer's identity, memberships, fractions of tasks and joined detaches as they were.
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
        after.memberships.dom() == before.memberships.dom(),
        forall|address_space: Loc|
            #![trigger after.membership(address_space)]
            before.belongs_to(address_space) ==> after.membership(address_space).tasks
                == before.membership(address_space).tasks,
        forall|other: AllocationAttachmentFraction, position: nat|
            #![trigger last_value_alone(after, other, position)]
            other.ownership.id() != target.attachment.ownership.id() ==> last_value_alone(
                after,
                other,
                position,
            ) == last_value_alone(before, other, position),
    decreases values.len(),
{
    let ownership = target.attachment.ownership;
    let home = target.attachment.identifier.address_space;
    if values.len() > 0 {
        if writes_are_logged(after, before, target, offset, values) {
            let (middle, checkpointed) = choose|middle: MemoryWriterState, checkpointed: MemoryWriterState|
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
            lemma_entry_keeps_latest_values_elsewhere(
                after,
                checkpointed,
                middle,
                target.attachment,
                WriterEvent::Write(writes_to(checkpointed, target, offset, values).last()),
            );
            assert forall|address_space: Loc|
                #![trigger after.membership(address_space)]
                before.belongs_to(address_space) implies after.membership(address_space).tasks
                == before.membership(address_space).tasks by {
                assert(middle.membership(address_space).tasks == before.membership(
                    address_space,
                ).tasks);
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
            let (middle, checkpointed) = choose|middle: MemoryWriterState, checkpointed: MemoryWriterState|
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
            let logs = choose|logs: WriterEventLogs| #[trigger]
                logs_allow_read(
                    logs,
                    ownership.allocation.policy.allows,
                    held.identifier(ownership.id()),
                    held.log(ownership.id()),
                    held.known.index(ownership.id()),
                    ownership.byte(at),
                    values.last(),
                ) && after == with_event(
                    checkpointed,
                    target.attachment,
                    WriterEvent::Read {
                        byte: write_through(checkpointed, target.attachment, at, values.last()),
                        fraction: held.log(ownership.id()).fraction(),
                        after_non_coherent_write: is_alone(checkpointed, target.attachment)
                            && has_non_coherent_write(logs, ownership.byte(at).policy_epoch),
                    },
                );
            lemma_entry_keeps_latest_values_elsewhere(
                after,
                checkpointed,
                middle,
                target.attachment,
                WriterEvent::Read {
                    byte: write_through(checkpointed, target.attachment, at, values.last()),
                    fraction: held.log(ownership.id()).fraction(),
                    after_non_coherent_write: is_alone(checkpointed, target.attachment)
                        && has_non_coherent_write(logs, ownership.byte(at).policy_epoch),
                },
            );
            assert forall|address_space: Loc|
                #![trigger after.membership(address_space)]
                before.belongs_to(address_space) implies after.membership(address_space).tasks
                == before.membership(address_space).tasks by {
                assert(middle.membership(address_space).tasks == before.membership(
                    address_space,
                ).tasks);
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
        let allocation = ownership.id();
        let space = target.attachment.identifier.address_space;
        let last = read.len() - 1;
        let position = (target.start + offset + last) as nat;
        let (middle, checkpointed) = choose|middle: MemoryWriterState, checkpointed: MemoryWriterState|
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
            assert forall|index: int| 0 <= index < values.drop_last().len() implies ownership.byte(
                (target.start + offset + index) as nat,
            ).values =~= ISet::<u8>::empty().insert(#[trigger] values.drop_last()[index]) by {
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
        let byte = ownership.byte(position);
        let reader = checkpointed.membership(space).identifier(allocation);
        let log = checkpointed.membership(space).log(allocation);
        let known = checkpointed.membership(space).known.index(allocation);
        let value = read.last();
        let logs = choose|logs: WriterEventLogs| #[trigger]
            logs_allow_read(
                logs,
                ownership.allocation.policy.allows,
                reader,
                log,
                known,
                byte,
                value,
            );
        crate::log_lemmas::lemma_possible_value_is_first_or_written(
            logs,
            followed(log, reader),
            byte,
            value,
        );
        assert(ownership.byte(position).values =~= ISet::<u8>::empty().insert(values[last]));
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

/// Returns the index of the latest entry fixing the byte after the entries' latest checkpoint, with no checkpoint or fixing entry after it.
proof fn latest_fixing_entry(entries: Seq<WriterEvent>, byte: ByteUnderPolicy) -> (index: int)
    requires
        last_fixed_value(entries, byte) is Some,
    ensures
        0 <= index < entries.len(),
        fixed_value(entries[index], byte) == last_fixed_value(entries, byte),
        forall|later: int|
            index < later < entries.len() ==> !(#[trigger] entries[later] is Checkpoint)
                && fixed_value(entries[later], byte) is None,
    decreases entries.len(),
{
    if fixed_value(entries.last(), byte) is Some {
        entries.len() - 1
    } else {
        let index = latest_fixing_entry(entries.drop_last(), byte);
        assert forall|later: int| index < later < entries.len() implies !(
        #[trigger] entries[later] is Checkpoint) && fixed_value(entries[later], byte) is None by {
            if later < entries.len() - 1 {
                assert(entries.drop_last()[later] == entries[later]);
            }
        }
        index
    }
}

/// Shows that after one more access by a memory writer alone, the value it last wrote or read is that access's value there and as before elsewhere.
proof fn lemma_last_values_after_one_more(
    after: MemoryWriterState,
    middle: MemoryWriterState,
    checkpointed: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
    entry: WriterEvent,
)
    requires
        values.len() > 0,
        is_alone(middle, target.attachment),
        is_after_checkpoint(checkpointed, middle, target.attachment),
        after == with_event(checkpointed, target.attachment, entry),
        !(entry is Checkpoint),
        forall|position: nat| #[trigger]
            fixed_value(entry, target.attachment.ownership.byte(position)) == if position == (
            target.start + offset + values.len() - 1) as nat {
                Some(values.last())
            } else {
                None::<u8>
            },
        forall|position: nat|
            #![trigger last_value_alone(middle, target.attachment, position)]
            {
                let index = position - target.start - offset;
                &&& 0 <= index < values.len() - 1 ==> last_value_alone(
                    middle,
                    target.attachment,
                    position,
                ) == Some(values.drop_last()[index])
                &&& !(0 <= index < values.len() - 1) && last_value_alone(
                    before,
                    target.attachment,
                    position,
                ) is Some ==> last_value_alone(middle, target.attachment, position)
                    == last_value_alone(before, target.attachment, position)
            },
    ensures
        is_alone(after, target.attachment),
        forall|position: nat|
            #![trigger last_value_alone(after, target.attachment, position)]
            {
                let index = position - target.start - offset;
                &&& 0 <= index < values.len() ==> last_value_alone(
                    after,
                    target.attachment,
                    position,
                ) == Some(values[index])
                &&& !(0 <= index < values.len()) && last_value_alone(
                    before,
                    target.attachment,
                    position,
                ) is Some ==> last_value_alone(after, target.attachment, position)
                    == last_value_alone(before, target.attachment, position)
            },
{
    let attachment = target.attachment;
    let space = attachment.identifier.address_space;
    let allocation = attachment.ownership.id();
    let at = (target.start + offset + values.len() - 1) as nat;
    let then = checkpointed.membership(space);
    let entries = then.log(allocation)@;
    assert(is_alone(checkpointed, attachment));
    assert(after.membership(space).log(allocation)@ == entries.push(entry));
    assert(entries.push(entry).drop_last() =~= entries);
    assert(after.membership(space).alone == then.alone);
    assert forall|position: nat|
        #![trigger last_value_alone(after, attachment, position)]
        {
            let index = position - target.start - offset;
            &&& 0 <= index < values.len() ==> last_value_alone(after, attachment, position) == Some(
                values[index],
            )
            &&& !(0 <= index < values.len()) && last_value_alone(
                before,
                attachment,
                position,
            ) is Some ==> last_value_alone(after, attachment, position) == last_value_alone(
                before,
                attachment,
                position,
            )
        } by {
        let index = position - target.start - offset;
        let byte = attachment.ownership.byte(position);
        assert(fixed_value(entry, byte) == fixed_value(entry, attachment.ownership.byte(position)));
        if position == at {
            assert(last_fixed_value(entries.push(entry), byte) == Some(values.last()));
        } else {
            assert(last_fixed_value(entries.push(entry), byte) == last_fixed_value(entries, byte));
            if last_value_alone(middle, attachment, position) is Some {
                assert(then.log(allocation)@ == middle.membership(space).log(allocation)@);
            }
            if 0 <= index < values.len() - 1 {
                assert(values.drop_last()[index] == values[index]);
            }
        }
    }
}

/// Shows that a memory writer alone in an allocation with only coherent attachments reads from each byte the value it last wrote or read there.
pub(crate) proof fn lemma_alone_reads_its_last_value(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        is_alone(before, target.attachment),
        target.attachment.ownership.has_only_coherent_attachments(),
        target.attachment.identifier.coherence is Coherent,
        writes_are_logged(after, before, target, offset, values) || reads_are_logged(
            after,
            before,
            target,
            offset,
            values,
        ),
    ensures
        is_alone(after, target.attachment),
        forall|index: int|
            0 <= index < values.len() && reads_are_logged(after, before, target, offset, values)
                && last_value_alone(
                before,
                target.attachment,
                (target.start + offset + index) as nat,
            ) is Some ==> last_value_alone(
                before,
                target.attachment,
                (target.start + offset + index) as nat,
            ) == Some(#[trigger] values[index]),
        forall|position: nat|
            #![trigger last_value_alone(after, target.attachment, position)]
            {
                let index = position - target.start - offset;
                &&& 0 <= index < values.len() ==> last_value_alone(
                    after,
                    target.attachment,
                    position,
                ) == Some(values[index])
                &&& !(0 <= index < values.len()) && last_value_alone(
                    before,
                    target.attachment,
                    position,
                ) is Some ==> last_value_alone(after, target.attachment, position)
                    == last_value_alone(before, target.attachment, position)
            },
    decreases values.len(),
{
    let attachment = target.attachment;
    let ownership = attachment.ownership;
    let allocation = ownership.id();
    let space = attachment.identifier.address_space;
    if values.len() > 0 {
        let last = values.len() - 1;
        let at = (target.start + offset + last) as nat;
        let value = values.last();
        let byte = ownership.byte(at);
        if reads_are_logged(after, before, target, offset, values) {
            let (middle, checkpointed) = choose|middle: MemoryWriterState, checkpointed: MemoryWriterState|
                #![trigger is_after_checkpoint(checkpointed, middle, attachment)]
                reads_are_logged(middle, before, target, offset, values.drop_last())
                    && is_after_checkpoint(checkpointed, middle, attachment) && read_is_logged(
                    after,
                    checkpointed,
                    attachment,
                    (target.start + offset + values.len() - 1) as nat,
                    values.last(),
                );
            lemma_alone_reads_its_last_value(middle, before, target, offset, values.drop_last());
            let membership = checkpointed.membership(space);
            let reader = membership.identifier(allocation);
            let log = membership.log(allocation);
            assert(is_alone(checkpointed, attachment));
            let logs = choose|logs: WriterEventLogs| #[trigger]
                logs_allow_read(
                    logs,
                    ownership.allocation.policy.allows,
                    reader,
                    log,
                    membership.known.index(allocation),
                    byte,
                    value,
                ) && {
                    &&& after == with_event(
                        checkpointed,
                        attachment,
                        WriterEvent::Read {
                            byte: write_through(checkpointed, attachment, at, value),
                            fraction: log.fraction(),
                            after_non_coherent_write: is_alone(checkpointed, attachment)
                                && has_non_coherent_write(logs, byte.policy_epoch),
                        },
                    )
                    &&& is_alone(checkpointed, attachment)
                        && ownership.has_only_coherent_attachments() ==> has_only_coherent_writes(
                        logs,
                    )
                };
            let entry = WriterEvent::Read {
                byte: write_through(checkpointed, attachment, at, value),
                fraction: log.fraction(),
                after_non_coherent_write: false,
            };
            assert(log.fraction() == 1real);
            assert forall|position: nat| #[trigger]
                fixed_value(entry, ownership.byte(position)) == if position == at {
                    Some(value)
                } else {
                    None::<u8>
                } by {}
            assert(last_value_alone(middle, attachment, at) == last_value_alone(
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
                entry,
            );
            if last_value_alone(before, attachment, at) is Some {
                // The writer was alone at its step before this read, so its checkpoint added nothing to its log.
                assert(log@ == middle.membership(space).log(allocation)@);
                let index = latest_fixing_entry(log@, byte);
                assert(fixes_byte(logs, byte, reader, index));
                crate::log_lemmas::lemma_alone_reads_its_last_value(logs, reader, byte, index);
            }
            assert forall|index: int|
                0 <= index < values.len() && last_value_alone(
                    before,
                    attachment,
                    (target.start + offset + index) as nat,
                ) is Some implies last_value_alone(
                before,
                attachment,
                (target.start + offset + index) as nat,
            ) == Some(#[trigger] values[index]) by {
                if index < last {
                    assert(values.drop_last()[index] == values[index]);
                }
            }
        } else {
            let (middle, checkpointed) = choose|middle: MemoryWriterState, checkpointed: MemoryWriterState|
                #![trigger is_after_checkpoint(checkpointed, middle, attachment)]
                writes_are_logged(middle, before, target, offset, values.drop_last())
                    && is_after_checkpoint(checkpointed, middle, attachment) && after == with_event(
                    checkpointed,
                    attachment,
                    WriterEvent::Write(writes_to(checkpointed, target, offset, values).last()),
                );
            lemma_alone_reads_its_last_value(middle, before, target, offset, values.drop_last());
            let entry = WriterEvent::Write(writes_to(checkpointed, target, offset, values).last());
            assert(writes_to(checkpointed, target, offset, values).last() == write_through(
                checkpointed,
                attachment,
                at,
                value,
            ));
            assert forall|position: nat| #[trigger]
                fixed_value(entry, ownership.byte(position)) == if position == at {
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
                entry,
            );
        }
    }
}

} // verus!
