// The proofs about plain logs: what consistent logs imply for the values a read may return.
use vstd::prelude::*;
use wcontainers_memory_write_logs::memory_allocation::*;

use crate::memory_allocation::*;

verus! {

/// Shows that a rank puts an entry before every entry it happened before.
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

/// Shows that when the reader follows a fixing entry that every other fixing entry happened before, only its value is possible.
pub(crate) proof fn lemma_only_possible_value(
    logs: WriterEventLogs,
    followed: WriterEventCounts,
    byte: ByteUnderPolicy,
    writer: MemoryWriterIdentifier,
    index: int,
)
    requires
        logs_are_consistent(logs),
        fixes_byte(logs, byte, writer, index),
        index < count(followed, writer),
        forall|other: MemoryWriterIdentifier, other_index: int| #[trigger]
            fixes_byte(logs, byte, other, other_index) && (other != writer || other_index != index)
                ==> happens_before(logs, other, other_index, writer, index),
    ensures
        forall|value: u8|
            is_possible_value(logs, followed, byte, value) <==> Some(value) == fixed_value(
                logs.index(writer)@[index],
                byte,
            ),
{
    if is_replaced(logs, followed, byte, writer, index) {
        let (other, later) = choose|other: MemoryWriterIdentifier, later: int| #[trigger]
            fixes_byte(logs, byte, other, later) && happens_before(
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
        fixes_byte(logs, byte, other, other_index) && (other != writer || other_index
            != index) implies is_replaced(logs, followed, byte, other, other_index) by {}
}

/// Shows that an open reader with the whole fraction reads exactly its last entry fixing the byte, when no checkpoint came after it.
pub(crate) proof fn lemma_alone_reads_its_last_value(
    logs: WriterEventLogs,
    reader: MemoryWriterIdentifier,
    byte: ByteUnderPolicy,
    index: int,
)
    requires
        logs_are_consistent(logs),
        logs.contains_key(reader),
        !logs.index(reader).is_closed(),
        logs.index(reader).fraction() == 1real,
        fixes_byte(logs, byte, reader, index),
        forall|later: int|
            index < later < logs.index(reader)@.len() ==> !(#[trigger] logs.index(
                reader,
            )@[later] is Checkpoint) && fixed_value(logs.index(reader)@[later], byte) is None,
    ensures
        forall|value: u8|
            is_possible_value(logs, followed(logs.index(reader), reader), byte, value) <==> Some(
                value,
            ) == fixed_value(logs.index(reader)@[index], byte),
{
    let entries = logs.index(reader)@;
    lemma_last_checkpoint(entries, WriterEvent::Close);
    let checkpoint = last_checkpoint(entries);
    assert(checkpoint < index);
    assert forall|other: MemoryWriterIdentifier, other_index: int| #[trigger]
        fixes_byte(logs, byte, other, other_index) && (other != reader || other_index
            != index) implies happens_before(logs, other, other_index, reader, index) by {
        if other != reader {
            assert(checkpoint_count(entries[checkpoint], other) == logs.index(other)@.len());
        }
    }
    lemma_only_possible_value(logs, followed(logs.index(reader), reader), byte, reader, index);
}

/// Shows that a possible value of a byte is one it had when its policy began, or the value of a write to it, when each read that fixes it is justified.
pub(crate) proof fn lemma_possible_value_is_first_or_written(
    logs: WriterEventLogs,
    followed: WriterEventCounts,
    byte: ByteUnderPolicy,
    value: u8,
)
    requires
        reads_are_justified(logs, byte),
        is_possible_value(logs, followed, byte, value),
    ensures
        byte.values.contains(value) || is_written(logs, byte, value),
{
    if !byte.values.contains(value) {
        let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
            fixes_byte(logs, byte, writer, index) && fixed_value(logs.index(writer)@[index], byte)
                == Some(value);
        assert(has_event_at(logs, writer, index));
        if logs.index(writer)@[index] is Read {
            assert(fixes_byte(logs, byte, writer, index));
        }
    }
}

} // verus!
