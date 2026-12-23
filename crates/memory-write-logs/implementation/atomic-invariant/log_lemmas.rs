// The proofs about plain logs: what consistent logs imply for the values a read may return.
use vstd::prelude::*;
use wcontainers_memory_write_logs::memory_allocation::*;

use crate::memory_allocation::*;

verus! {

/// Shows that a rank puts an event before every event it happened before.
proof fn lemma_happens_before_ranks(
    logs: WriterEventLogs,
    rank: spec_fn(MemoryWriterIdentifier, int) -> int,
    bound: int,
    writer: MemoryWriterIdentifier,
    index: int,
    other: MemoryWriterIdentifier,
    later: int,
)
    requires
        is_ranked(logs, rank, bound),
        logs.contains_key(writer) && logs.contains_key(other),
        0 <= index < logs.index(writer)@.len() && 0 <= later < logs.index(other)@.len(),
        happens_before(logs, writer, index, other, later),
    ensures
        rank(writer, index) < rank(other, later),
{
    if !(writer == other && index < later) {
        let checkpoint = choose|checkpoint: int|
            0 <= checkpoint < later && #[trigger] checkpoint_count(
                logs.index(other)@[checkpoint],
                writer,
            ) > index;
        assert(rank(writer, index) < rank(other, checkpoint));
    }
}

/// Shows that when the reader follows a fixing event that every other fixing event happened before, only its value is possible.
pub(crate) proof fn lemma_only_possible_value(
    logs: WriterEventLogs,
    followed: WriterEventCounts,
    allocation: MemoryAllocation,
    position: nat,
    writer: MemoryWriterIdentifier,
    index: int,
)
    requires
        logs_are_consistent(logs),
        fixes_byte(logs, allocation, position, writer, index),
        index < count(followed, writer),
        forall|other: MemoryWriterIdentifier, other_index: int| #[trigger]
            fixes_byte(logs, allocation, position, other, other_index) && (other != writer
                || other_index != index) ==> happens_before(
                logs,
                other,
                other_index,
                writer,
                index,
            ),
    ensures
        forall|value: u8|
            is_possible_value(logs, followed, allocation, position, value) <==> Some(value)
                == fixed_value(logs, writer, index, allocation, position),
{
    if is_replaced(logs, followed, allocation, position, writer, index) {
        let (other, later) = choose|other: MemoryWriterIdentifier, later: int| #[trigger]
            fixes_byte(logs, allocation, position, other, later) && happens_before(
                logs,
                writer,
                index,
                other,
                later,
            ) && later < count(followed, other);
        let (rank, bound) = choose|rank: spec_fn(MemoryWriterIdentifier, int) -> int, bound: int|
            is_ranked(logs, rank, bound);
        lemma_happens_before_ranks(logs, rank, bound, writer, index, other, later);
        if other != writer || later != index {
            lemma_happens_before_ranks(logs, rank, bound, other, later, writer, index);
        }
    }
    assert forall|other: MemoryWriterIdentifier, other_index: int| #[trigger]
        fixes_byte(logs, allocation, position, other, other_index) && (other != writer
            || other_index != index) implies is_replaced(
        logs,
        followed,
        allocation,
        position,
        other,
        other_index,
    ) by {}
}

/// Shows that a reader whose latest checkpoint counts every other log sealed reads exactly its last event fixing the byte after it.
pub(crate) proof fn lemma_exclusive_access_reads_its_last_value(
    logs: WriterEventLogs,
    reader: MemoryWriterIdentifier,
    allocation: MemoryAllocation,
    position: nat,
    index: int,
)
    requires
        logs_are_consistent(logs),
        logs.contains_key(reader),
        forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) && other != reader ==> logs.index(other).is_sealed() && count(
                logs.index(reader).counts(),
                other,
            ) == logs.index(other)@.len(),
        last_checkpoint(logs.index(reader)@) < index < logs.index(reader)@.len(),
        accessed_value(logs.index(reader)@[index], allocation, position) is Some,
        forall|later: int|
            index < later < logs.index(reader)@.len() ==> accessed_value(
                #[trigger] logs.index(reader)@[later],
                allocation,
                position,
            ) is None,
    ensures
        fixes_byte(logs, allocation, position, reader, index),
        fixed_value(logs, reader, index, allocation, position) == accessed_value(
            logs.index(reader)@[index],
            allocation,
            position,
        ),
        forall|value: u8|
            is_possible_value(
                logs,
                followed(logs.index(reader), reader),
                allocation,
                position,
                value,
            ) <==> Some(value) == accessed_value(logs.index(reader)@[index], allocation, position),
{
    let events = logs.index(reader)@;
    lemma_last_checkpoint(events, WriterEvent::Seal);
    let checkpoint = last_checkpoint(events);
    assert(checkpoint >= 0) by {
        assert(is_checkpoint_at(logs, reader, 0));
    }
    assert(last_checkpoint(events.take(index)) == checkpoint) by {
        lemma_last_checkpoint_before(events, index);
        lemma_last_checkpoint_before(events, events.len() as int);
        lemma_take_of_push(events, WriterEvent::Seal, events.len() as int);
        let before = last_checkpoint(events.take(index));
        if before < checkpoint {
            assert(events[checkpoint] is Checkpoint);
        } else if before > checkpoint {
            assert(events[before] is Checkpoint);
        }
    }
    assert(is_exclusive_checkpoint(logs, reader, checkpoint));
    assert(follows_exclusive_checkpoint(logs, reader, index));
    assert forall|later: int| index < later < events.len() implies !(#[trigger] fixes_byte(
        logs,
        allocation,
        position,
        reader,
        later,
    )) by {
        assert(accessed_value(events[later], allocation, position) is None);
    }
    assert forall|other: MemoryWriterIdentifier, other_index: int| #[trigger]
        fixes_byte(logs, allocation, position, other, other_index) && (other != reader
            || other_index != index) implies happens_before(
        logs,
        other,
        other_index,
        reader,
        index,
    ) by {
        if other != reader {
            assert(checkpoint_count(events[checkpoint], other) == logs.index(other)@.len());
        } else if other_index > index {
            assert(!fixes_byte(logs, allocation, position, reader, other_index));
        }
    }
    lemma_only_possible_value(
        logs,
        followed(logs.index(reader), reader),
        allocation,
        position,
        reader,
        index,
    );
}

/// Shows that a possible value of a byte is one it had when its policy began, or the value of a write to it, when each read that fixes it is justified.
pub(crate) proof fn lemma_possible_value_is_first_or_written(
    logs: WriterEventLogs,
    followed: WriterEventCounts,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
)
    requires
        reads_are_justified(logs, allocation, position),
        is_possible_value(logs, followed, allocation, position, value),
    ensures
        allocation.policy_starting_values.index(position).contains(value) || is_written(
            logs,
            allocation,
            position,
            value,
        ),
{
    if !allocation.policy_starting_values.index(position).contains(value) {
        let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
            fixes_byte(logs, allocation, position, writer, index) && fixed_value(
                logs,
                writer,
                index,
                allocation,
                position,
            ) == Some(value);
        assert(has_event_at(logs, writer, index));
        if logs.index(writer)@[index] is Read {
            assert(fixes_byte(logs, allocation, position, writer, index));
        }
    }
}

} // verus!
