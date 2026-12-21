// What the slice saw happen to its bytes, beside the logs that record it: the moment each event was added, the latest
// write to each byte and the write each read returned. Rust lends the bytes exclusively, so the contents are the latest
// write's value, and a value no later fixing event follows is possible for every reader.
use vstd::prelude::*;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;

verus! {

/// The place of one event: the writer's log and the index in it.
pub(crate) type EventPlace = (MemoryWriterIdentifier, int);

/// What the slice saw happen to its bytes.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct ByteHistory {
    /// The moment each event of the logs was added.
    pub(crate) moments: spec_fn(MemoryWriterIdentifier, int) -> int,
    /// A moment later than every event's.
    pub(crate) now: int,
    /// The latest write to each byte, none while the byte has its first value.
    pub(crate) latest_write: spec_fn(int) -> Option<EventPlace>,
    /// The write whose value each read returned, none for a byte's first value.
    pub(crate) read_write: spec_fn(MemoryWriterIdentifier, int) -> Option<EventPlace>,
}

impl ByteHistory {
    /// The moment the event at the index of the writer's log was added.
    pub(crate) open spec fn moment(self, writer: MemoryWriterIdentifier, index: int) -> int {
        (self.moments)(writer, index)
    }
}

/// The read or the write that the event is, if it is one.
pub(crate) open spec fn access_of(event: WriterEvent) -> Option<ByteValue> {
    match event {
        WriterEvent::Write(write) => Some(write),
        WriterEvent::Read(read) => Some(read),
        _ => None,
    }
}

/// Whether the event at the index of the writer's log is a read or a write.
pub(crate) open spec fn is_access(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    has_event_at(logs, writer, index) && access_of(logs.index(writer)@[index]) is Some
}

/// The read or the write at the index of the writer's log.
pub(crate) open spec fn access_at(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
) -> ByteValue {
    access_of(logs.index(writer)@[index])->Some_0
}

/// Whether the event at the index of the writer's log is a write to the position.
pub(crate) open spec fn is_write_to(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
    position: int,
) -> bool {
    &&& has_event_at(logs, writer, index)
    &&& logs.index(writer)@[index] is Write
    &&& logs.index(writer)@[index]->Write_0.position == position
}

/// Whether the event at the index of the writer's log is a read.
pub(crate) open spec fn is_read(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    has_event_at(logs, writer, index) && logs.index(writer)@[index] is Read
}

/// The byte's value before any write to it.
pub(crate) open spec fn first_value(attachment: AllocationAttachmentFraction, position: int) -> u8 {
    attachment.ownership.allocation.identifier.initial_contents[position]
}

/// Whether the contents hold the value of the latest write to the byte, or its first value when there is none.
pub(crate) open spec fn holds_latest_write(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
    position: int,
) -> bool {
    match (history.latest_write)(position) {
        None => {
            &&& forall|writer: MemoryWriterIdentifier, index: int|
                !#[trigger] is_write_to(logs, writer, index, position)
            &&& contents[position] == first_value(attachment, position)
        },
        Some(latest) => {
            &&& is_write_to(logs, latest.0, latest.1, position)
            &&& access_at(logs, latest.0, latest.1).value == contents[position]
            &&& forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
                is_write_to(logs, writer, index, position) ==> history.moment(writer, index)
                    <= history.moment(latest.0, latest.1)
        },
    }
}

/// Whether the read returned the value of the latest write to its byte before it, or the byte's first value when there was none.
pub(crate) open spec fn read_latest_write(
    logs: WriterEventLogs,
    history: ByteHistory,
    attachment: AllocationAttachmentFraction,
    reader: MemoryWriterIdentifier,
    index: int,
) -> bool {
    let read = access_at(logs, reader, index);
    let position = read.position as int;
    match (history.read_write)(reader, index) {
        None => {
            &&& forall|writer: MemoryWriterIdentifier, written: int| #[trigger]
                is_write_to(logs, writer, written, position) ==> history.moment(reader, index)
                    < history.moment(writer, written)
            &&& read.value == first_value(attachment, position)
        },
        Some(write) => {
            &&& is_write_to(logs, write.0, write.1, position)
            &&& history.moment(write.0, write.1) < history.moment(reader, index)
            &&& access_at(logs, write.0, write.1).value == read.value
            &&& forall|writer: MemoryWriterIdentifier, written: int| #[trigger]
                is_write_to(logs, writer, written, position) && history.moment(writer, written)
                    < history.moment(reader, index) ==> history.moment(writer, written)
                    <= history.moment(write.0, write.1)
        },
    }
}

/// Whether the history orders the events of the logs as they were added, and the contents and each read follow the latest write.
pub(crate) open spec fn keeps_contents(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
) -> bool {
    let allocation = attachment.ownership.allocation;
    &&& forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        is_access(logs, writer, index) ==> {
            let access = access_at(logs, writer, index);
            &&& access.attachment == attachment.identifier
            &&& access.policy_epoch == allocation.policy_epoch
            &&& access.position < contents.len()
        }
    &&& forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) ==> history.moment(writer, index) < history.now
    &&& forall|writer: MemoryWriterIdentifier, earlier: int, later: int|
        #![trigger history.moment(writer, earlier), history.moment(writer, later)]
        0 <= earlier < later && has_event_at(logs, writer, later) ==> history.moment(
            writer,
            earlier,
        ) <= history.moment(writer, later) && (is_access(logs, writer, later) ==> history.moment(
            writer,
            earlier,
        ) < history.moment(writer, later))
    &&& forall|
        checkpointer: MemoryWriterIdentifier,
        checkpoint: int,
        writer: MemoryWriterIdentifier,
        index: int,
    |
        #![trigger checkpoint_count(logs.index(checkpointer)@[checkpoint], writer), is_access(logs, writer, index)]
        has_event_at(logs, checkpointer, checkpoint) && is_access(logs, writer, index) && index
            < checkpoint_count(logs.index(checkpointer)@[checkpoint], writer) ==> history.moment(
            writer,
            index,
        ) < history.moment(checkpointer, checkpoint)
    &&& forall|one: MemoryWriterIdentifier, at: int, other: MemoryWriterIdentifier, later: int|
        #![trigger is_access(logs, one, at), is_access(logs, other, later)]
        is_access(logs, one, at) && is_access(logs, other, later) && (one != other || at != later)
            ==> history.moment(one, at) != history.moment(other, later)
    &&& forall|position: int|
        0 <= position < contents.len() ==> #[trigger] holds_latest_write(
            logs,
            history,
            contents,
            attachment,
            position,
        )
    &&& forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        is_read(logs, reader, index) ==> read_latest_write(logs, history, attachment, reader, index)
    &&& forall|position: int|
        0 <= position < contents.len() ==> #[trigger] allocation.policy_starting_values.index(
            position as nat,
        ).contains(first_value(attachment, position))
}

/// Shows that an event of the earlier logs is in the later ones, the same, when only checkpoints were added.
pub(crate) proof fn lemma_event_kept(
    before: WriterEventLogs,
    after: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
)
    requires
        adds_only_checkpoints_to_logs(before, after),
        has_event_at(before, writer, index),
    ensures
        has_event_at(after, writer, index),
        after.index(writer)@[index] == before.index(writer)@[index],
{
    let events = before.index(writer)@;
    let longer = after.index(writer)@;
    assert(after.contains_key(writer) && adds_only_checkpoints(events, longer));
    assert(longer.take(events.len() as int)[index] == longer[index]);
}

/// Shows that a read or a write of the later logs was in the earlier ones, when only checkpoints were added.
pub(crate) proof fn lemma_access_kept(
    before: WriterEventLogs,
    after: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
)
    requires
        adds_only_checkpoints_to_logs(before, after),
        has_event_at(after, writer, index),
        access_of(after.index(writer)@[index]) is Some,
    ensures
        has_event_at(before, writer, index),
{
    if before.contains_key(writer) {
        let events = before.index(writer)@;
        assert(adds_only_checkpoints(events, after.index(writer)@));
        if index >= events.len() {
            assert(after.index(writer)@[index] is Checkpoint || after.index(
                writer,
            )@[index] is Seal);
        }
    } else {
        assert(adds_only_checkpoints(Seq::empty(), after.index(writer)@));
        assert(after.index(writer)@[index] is Checkpoint || after.index(writer)@[index] is Seal);
    }
}

/// The history after a step that added only checkpoints and seals, which all have the moment `now`.
pub(crate) open spec fn after_checkpoint(before: WriterEventLogs, history: ByteHistory) -> ByteHistory {
    ByteHistory {
        moments: |writer: MemoryWriterIdentifier, index: int|
            if has_event_at(before, writer, index) {
                history.moment(writer, index)
            } else {
                history.now
            },
        now: history.now + 1,
        ..history
    }
}

/// Shows that a step that added only checkpoints and seals keeps the contents, with the added events at the moment `now`.
pub(crate) proof fn lemma_checkpoint_keeps_contents(
    before: WriterEventLogs,
    after: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
)
    requires
        keeps_contents(before, history, contents, attachment),
        adds_only_checkpoints_to_logs(before, after),
    ensures
        keeps_contents(after, after_checkpoint(before, history), contents, attachment),
{
    let later = after_checkpoint(before, history);
    assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        is_access(after, writer, index) implies is_access(before, writer, index) && after.index(
        writer,
    )@[index] == before.index(writer)@[index] && later.moment(writer, index) == history.moment(
        writer,
        index,
    ) by {
        lemma_access_kept(before, after, writer, index);
        lemma_event_kept(before, after, writer, index);
    }
    assert forall|writer: MemoryWriterIdentifier, index: int, position: int| #[trigger]
        is_write_to(after, writer, index, position) == is_write_to(
            before,
            writer,
            index,
            position,
        ) by {
        if is_write_to(after, writer, index, position) {
            assert(is_access(after, writer, index));
        }
        if is_write_to(before, writer, index, position) {
            lemma_event_kept(before, after, writer, index);
            assert(is_access(after, writer, index));
        }
    }
    assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        is_read(after, writer, index) == is_read(before, writer, index) by {
        if is_read(after, writer, index) {
            assert(is_access(after, writer, index));
        }
        if is_read(before, writer, index) {
            lemma_event_kept(before, after, writer, index);
            assert(is_access(after, writer, index));
        }
    }
    assert forall|writer: MemoryWriterIdentifier, earlier: int, later_index: int|
        #![trigger later.moment(writer, earlier), later.moment(writer, later_index)]
        0 <= earlier < later_index && has_event_at(after, writer, later_index) implies later.moment(
        writer,
        earlier,
    ) <= later.moment(writer, later_index) && (is_access(after, writer, later_index)
        ==> later.moment(writer, earlier) < later.moment(writer, later_index)) by {
        if has_event_at(before, writer, later_index) {
            assert(has_event_at(before, writer, earlier));
            lemma_event_kept(before, after, writer, later_index);
            if is_access(after, writer, later_index) {
                assert(is_access(before, writer, later_index));
            }
        } else {
            if is_access(after, writer, later_index) {
                assert(is_access(before, writer, later_index));
            }
        }
    }
    assert forall|
        checkpointer: MemoryWriterIdentifier,
        checkpoint: int,
        writer: MemoryWriterIdentifier,
        index: int,
    |
        #![trigger checkpoint_count(after.index(checkpointer)@[checkpoint], writer), is_access(after, writer, index)]
        has_event_at(after, checkpointer, checkpoint) && is_access(after, writer, index) && index
            < checkpoint_count(after.index(checkpointer)@[checkpoint], writer) implies later.moment(
        writer,
        index,
    ) < later.moment(checkpointer, checkpoint) by {
        assert(is_access(before, writer, index));
        if has_event_at(before, checkpointer, checkpoint) {
            lemma_event_kept(before, after, checkpointer, checkpoint);
            assert(checkpoint_count(before.index(checkpointer)@[checkpoint], writer)
                == checkpoint_count(after.index(checkpointer)@[checkpoint], writer));
        }
    }
    assert forall|
        one: MemoryWriterIdentifier,
        at: int,
        other: MemoryWriterIdentifier,
        at_later: int,
    |
        #![trigger is_access(after, one, at), is_access(after, other, at_later)]
        is_access(after, one, at) && is_access(after, other, at_later) && (one != other || at
            != at_later) implies later.moment(one, at) != later.moment(other, at_later) by {
        assert(is_access(before, one, at));
        assert(is_access(before, other, at_later));
    }
    assert forall|position: int|
        0 <= position < contents.len() implies #[trigger] holds_latest_write(
        after,
        later,
        contents,
        attachment,
        position,
    ) by {
        assert(holds_latest_write(before, history, contents, attachment, position));
        match (history.latest_write)(position) {
            None => {},
            Some(latest) => {
                assert(is_write_to(before, latest.0, latest.1, position));
                assert(is_write_to(after, latest.0, latest.1, position));
                assert(is_access(after, latest.0, latest.1));
                assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
                    is_write_to(after, writer, index, position) implies later.moment(writer, index)
                    <= later.moment(latest.0, latest.1) by {
                    assert(is_write_to(before, writer, index, position));
                    assert(is_access(after, writer, index));
                }
            },
        }
    }
    assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        is_read(after, reader, index) implies read_latest_write(
        after,
        later,
        attachment,
        reader,
        index,
    ) by {
        assert(is_read(before, reader, index));
        assert(read_latest_write(before, history, attachment, reader, index));
        assert(is_access(after, reader, index));
        let position = access_at(after, reader, index).position as int;
        match (history.read_write)(reader, index) {
            None => {
                assert forall|writer: MemoryWriterIdentifier, written: int| #[trigger]
                    is_write_to(after, writer, written, position) implies later.moment(
                    reader,
                    index,
                ) < later.moment(writer, written) by {
                    assert(is_write_to(before, writer, written, position));
                    assert(is_access(after, writer, written));
                }
            },
            Some(write) => {
                assert(is_write_to(before, write.0, write.1, position));
                assert(is_write_to(after, write.0, write.1, position));
                assert(is_access(after, write.0, write.1));
                assert forall|writer: MemoryWriterIdentifier, written: int| #[trigger]
                    is_write_to(after, writer, written, position) && later.moment(writer, written)
                        < later.moment(reader, index) implies later.moment(writer, written)
                    <= later.moment(write.0, write.1) by {
                    assert(is_write_to(before, writer, written, position));
                    assert(is_access(after, writer, written));
                }
            },
        }
    }
}

/// The logs with the event added at the end of the writer's log.
pub(crate) open spec fn with_added(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> WriterEventLogs {
    logs.insert(writer, WriterEventLog(logs.index(writer)@.push(event)))
}

/// The history after a read or a write added at the end of the writer's log at the moment `now`.
pub(crate) open spec fn after_access(
    logs: WriterEventLogs,
    history: ByteHistory,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> ByteHistory {
    let end = logs.index(writer)@.len() as int;
    let access = access_of(event)->Some_0;
    ByteHistory {
        moments: |other: MemoryWriterIdentifier, index: int|
            if other == writer && index == end {
                history.now
            } else {
                history.moment(other, index)
            },
        now: history.now + 1,
        latest_write: |position: int|
            if event is Write && position == access.position {
                Some((writer, end))
            } else {
                (history.latest_write)(position)
            },
        read_write: |other: MemoryWriterIdentifier, index: int|
            if event is Read && other == writer && index == end {
                (history.latest_write)(access.position as int)
            } else {
                (history.read_write)(other, index)
            },
    }
}

/// The contents after a read or a write: the written value in its byte after a write.
pub(crate) open spec fn contents_after(contents: Seq<u8>, event: WriterEvent) -> Seq<u8> {
    match event {
        WriterEvent::Write(write) => contents.update(write.position as int, write.value),
        _ => contents,
    }
}

/// Shows that a read of the value the contents hold, or a write, added at the end of a log keeps the contents.
pub(crate) proof fn lemma_access_keeps_contents(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
)
    requires
        keeps_contents(logs, history, contents, attachment),
        logs_are_consistent(logs),
        logs.contains_key(writer),
        access_of(event) is Some,
        access_of(event)->Some_0.attachment == attachment.identifier,
        access_of(event)->Some_0.policy_epoch == attachment.ownership.allocation.policy_epoch,
        access_of(event)->Some_0.position < contents.len(),
        event is Read ==> access_of(event)->Some_0.value == contents[access_of(
            event,
        )->Some_0.position as int],
    ensures
        keeps_contents(
            with_added(logs, writer, event),
            after_access(logs, history, writer, event),
            contents_after(contents, event),
            attachment,
        ),
{
    let after = with_added(logs, writer, event);
    let later = after_access(logs, history, writer, event);
    let written = contents_after(contents, event);
    let end = logs.index(writer)@.len() as int;
    let access = access_of(event)->Some_0;
    let at = access.position as int;
    assert forall|other: MemoryWriterIdentifier, index: int|
        has_event_at(logs, other, index) implies #[trigger] has_event_at(after, other, index)
        && after.index(other)@[index] == logs.index(other)@[index] && later.moment(other, index)
        == history.moment(other, index) by {
        if other == writer {
            assert(after.index(other)@ == logs.index(other)@.push(event));
        }
    }
    assert forall|other: MemoryWriterIdentifier, index: int|
        has_event_at(after, other, index) && !(other == writer && index
            == end) implies #[trigger] has_event_at(logs, other, index) by {
        if other == writer {
            assert(after.index(other)@ == logs.index(other)@.push(event));
        }
    }
    assert(after.index(writer)@ == logs.index(writer)@.push(event));
    assert(after.index(writer)@[end] == event);
    assert forall|other: MemoryWriterIdentifier, index: int, position: int| #[trigger]
        is_write_to(after, other, index, position) == (is_write_to(logs, other, index, position)
            || (other == writer && index == end && event is Write && position == at)) by {
        if has_event_at(logs, other, index) {
            assert(has_event_at(after, other, index));
        }
    }
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        is_read(after, other, index) == (is_read(logs, other, index) || (other == writer && index
            == end && event is Read)) by {
        if has_event_at(logs, other, index) {
            assert(has_event_at(after, other, index));
        }
    }
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        is_access(after, other, index) == (is_access(logs, other, index) || (other == writer
            && index == end)) by {
        if has_event_at(logs, other, index) {
            assert(has_event_at(after, other, index));
        }
    }
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        is_access(after, other, index) implies {
        let made = access_at(after, other, index);
        &&& made.attachment == attachment.identifier
        &&& made.policy_epoch == attachment.ownership.allocation.policy_epoch
        &&& made.position < written.len()
    } by {
        if is_access(logs, other, index) {
            assert(has_event_at(after, other, index));
        }
    }
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(after, other, index) implies later.moment(other, index) < later.now by {
        if !(other == writer && index == end) {
            assert(has_event_at(logs, other, index));
        }
    }
    assert forall|other: MemoryWriterIdentifier, earlier: int, later_index: int|
        #![trigger later.moment(other, earlier), later.moment(other, later_index)]
        0 <= earlier < later_index && has_event_at(after, other, later_index) implies later.moment(
        other,
        earlier,
    ) <= later.moment(other, later_index) && (is_access(after, other, later_index) ==> later.moment(
        other,
        earlier,
    ) < later.moment(other, later_index)) by {
        if other == writer && later_index == end {
            assert(has_event_at(logs, other, earlier));
        } else {
            assert(has_event_at(logs, other, later_index));
            assert(has_event_at(logs, other, earlier));
            assert(!(other == writer && earlier == end));
            if is_access(after, other, later_index) {
                assert(is_access(logs, other, later_index));
            }
        }
    }
    assert forall|
        checkpointer: MemoryWriterIdentifier,
        checkpoint: int,
        other: MemoryWriterIdentifier,
        index: int,
    |
        #![trigger checkpoint_count(after.index(checkpointer)@[checkpoint], other), is_access(after, other, index)]
        has_event_at(after, checkpointer, checkpoint) && is_access(after, other, index) && index
            < checkpoint_count(after.index(checkpointer)@[checkpoint], other) implies later.moment(
        other,
        index,
    ) < later.moment(checkpointer, checkpoint) by {
        if checkpointer == writer && checkpoint == end {
            assert(checkpoint_count(event, other) == 0);
        } else {
            assert(has_event_at(logs, checkpointer, checkpoint));
            assert(after.index(checkpointer)@[checkpoint] == logs.index(checkpointer)@[checkpoint]);
            if other == writer && index == end {
                assert(checkpoint_count(logs.index(checkpointer)@[checkpoint], other) > 0);
                assert(checkpoint_count(logs.index(checkpointer)@[checkpoint], other) <= logs.index(
                    other,
                )@.len());
            } else {
                assert(is_access(logs, other, index));
            }
        }
    }
    assert forall|
        one: MemoryWriterIdentifier,
        one_at: int,
        other: MemoryWriterIdentifier,
        other_at: int,
    |
        #![trigger is_access(after, one, one_at), is_access(after, other, other_at)]
        is_access(after, one, one_at) && is_access(after, other, other_at) && (one != other
            || one_at != other_at) implies later.moment(one, one_at) != later.moment(
        other,
        other_at,
    ) by {
        if !(one == writer && one_at == end) {
            assert(has_event_at(logs, one, one_at));
        }
        if !(other == writer && other_at == end) {
            assert(has_event_at(logs, other, other_at));
        }
    }
    assert forall|position: int|
        0 <= position < written.len() implies #[trigger] holds_latest_write(
        after,
        later,
        written,
        attachment,
        position,
    ) by {
        assert(holds_latest_write(logs, history, contents, attachment, position));
        if event is Write && position == at {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                is_write_to(after, other, index, position) implies later.moment(other, index)
                <= later.moment(writer, end) by {
                if !(other == writer && index == end) {
                    assert(has_event_at(logs, other, index));
                }
            }
        } else {
            match (history.latest_write)(position) {
                None => {},
                Some(latest) => {
                    assert(has_event_at(logs, latest.0, latest.1));
                    assert(is_write_to(after, latest.0, latest.1, position));
                    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                        is_write_to(after, other, index, position) implies later.moment(
                        other,
                        index,
                    ) <= later.moment(latest.0, latest.1) by {
                        assert(is_write_to(logs, other, index, position));
                    }
                },
            }
        }
    }
    assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        is_read(after, reader, index) implies read_latest_write(
        after,
        later,
        attachment,
        reader,
        index,
    ) by {
        if reader == writer && index == end {
            assert(event is Read);
            assert(holds_latest_write(logs, history, contents, attachment, at));
            match (history.latest_write)(at) {
                None => {
                    assert forall|other: MemoryWriterIdentifier, written_at: int| #[trigger]
                        is_write_to(after, other, written_at, at) implies later.moment(
                        reader,
                        index,
                    ) < later.moment(other, written_at) by {
                        assert(is_write_to(logs, other, written_at, at));
                    }
                },
                Some(latest) => {
                    assert(has_event_at(logs, latest.0, latest.1));
                    assert(is_write_to(after, latest.0, latest.1, at));
                    assert forall|other: MemoryWriterIdentifier, written_at: int| #[trigger]
                        is_write_to(after, other, written_at, at) && later.moment(other, written_at)
                            < later.moment(reader, index) implies later.moment(other, written_at)
                        <= later.moment(latest.0, latest.1) by {
                        assert(is_write_to(logs, other, written_at, at));
                    }
                },
            }
        } else {
            assert(is_read(logs, reader, index));
            assert(read_latest_write(logs, history, attachment, reader, index));
            assert(has_event_at(logs, reader, index));
            let position = access_at(after, reader, index).position as int;
            match (history.read_write)(reader, index) {
                None => {
                    assert forall|other: MemoryWriterIdentifier, written_at: int| #[trigger]
                        is_write_to(after, other, written_at, position) implies later.moment(
                        reader,
                        index,
                    ) < later.moment(other, written_at) by {
                        if !(other == writer && written_at == end) {
                            assert(is_write_to(logs, other, written_at, position));
                        }
                    }
                },
                Some(write) => {
                    assert(has_event_at(logs, write.0, write.1));
                    assert(is_write_to(after, write.0, write.1, position));
                    assert forall|other: MemoryWriterIdentifier, written_at: int| #[trigger]
                        is_write_to(after, other, written_at, position) && later.moment(
                            other,
                            written_at,
                        ) < later.moment(reader, index) implies later.moment(other, written_at)
                        <= later.moment(write.0, write.1) by {
                        if !(other == writer && written_at == end) {
                            assert(is_write_to(logs, other, written_at, position));
                        }
                    }
                },
            }
        }
    }
    assert forall|position: int|
        0 <= position
            < written.len() implies #[trigger] attachment.ownership.allocation.policy_starting_values.index(
    position as nat).contains(first_value(attachment, position)) by {
        assert(attachment.ownership.allocation.policy_starting_values.index(
            position as nat,
        ).contains(first_value(attachment, position)));
    }
}

/// Shows that an event that fixes the byte is a read or a write of it, which fixes the value it read or wrote.
pub(crate) proof fn lemma_fixing_is_access(
    logs: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
    writer: MemoryWriterIdentifier,
    index: int,
)
    requires
        fixes_byte(logs, allocation, position, writer, index),
    ensures
        is_access(logs, writer, index),
        access_at(logs, writer, index).position == position,
        fixed_value(logs, writer, index, allocation, position) == Some(
            access_at(logs, writer, index).value,
        ),
{
}

/// Shows that a write to the byte through the attachment fixes it to the written value.
pub(crate) proof fn lemma_write_fixes(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
    writer: MemoryWriterIdentifier,
    index: int,
    position: int,
)
    requires
        keeps_contents(logs, history, contents, attachment),
        attachment.owns_its_allocation(),
        attachment.identifier.coherence is Coherent,
        is_write_to(logs, writer, index, position),
    ensures
        fixes_byte(logs, attachment.ownership.allocation, position as nat, writer, index),
        fixed_value(logs, writer, index, attachment.ownership.allocation, position as nat) == Some(
            access_at(logs, writer, index).value,
        ),
{
    assert(is_access(logs, writer, index));
}

/// Shows that an event that happened before another was added at an earlier moment.
pub(crate) proof fn lemma_happens_before_is_earlier(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
    writer: MemoryWriterIdentifier,
    index: int,
    other: MemoryWriterIdentifier,
    later: int,
)
    requires
        keeps_contents(logs, history, contents, attachment),
        is_access(logs, writer, index),
        is_access(logs, other, later),
        happens_before(logs, writer, index, other, later),
    ensures
        history.moment(writer, index) < history.moment(other, later),
{
    if writer == other && index < later {
        assert(history.moment(writer, index) < history.moment(other, later));
    } else {
        let checkpoint = choose|checkpoint: int|
            0 <= checkpoint < later && #[trigger] checkpoint_count(
                logs.index(other)@[checkpoint],
                writer,
            ) > index;
        assert(has_event_at(logs, other, checkpoint));
        assert(history.moment(writer, index) < history.moment(other, checkpoint));
        assert(history.moment(other, checkpoint) < history.moment(other, later));
    }
}

/// Returns an event that fixes the byte, added no earlier than the given one, after which no event that fixes it was added.
pub(crate) proof fn lemma_latest_fixing(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
    position: nat,
    writer: MemoryWriterIdentifier,
    index: int,
) -> (latest: EventPlace)
    requires
        keeps_contents(logs, history, contents, attachment),
        fixes_byte(logs, attachment.ownership.allocation, position, writer, index),
    ensures
        fixes_byte(logs, attachment.ownership.allocation, position, latest.0, latest.1),
        forall|other: MemoryWriterIdentifier, later: int| #[trigger]
            fixes_byte(logs, attachment.ownership.allocation, position, other, later)
                ==> history.moment(other, later) <= history.moment(latest.0, latest.1),
    decreases history.now - history.moment(writer, index),
{
    let allocation = attachment.ownership.allocation;
    assert(has_event_at(logs, writer, index));
    if exists|other: MemoryWriterIdentifier, later: int| #[trigger]
        fixes_byte(logs, allocation, position, other, later) && history.moment(other, later)
            > history.moment(writer, index) {
        let (other, later) = choose|other: MemoryWriterIdentifier, later: int| #[trigger]
            fixes_byte(logs, allocation, position, other, later) && history.moment(other, later)
                > history.moment(writer, index);
        assert(has_event_at(logs, other, later));
        lemma_latest_fixing(logs, history, contents, attachment, position, other, later)
    } else {
        (writer, index)
    }
}

/// Shows that the value the contents hold is possible for any reader of the byte, and that every read that fixes it is justified.
pub(crate) proof fn lemma_contents_are_possible(
    logs: WriterEventLogs,
    history: ByteHistory,
    contents: Seq<u8>,
    attachment: AllocationAttachmentFraction,
    position: int,
    followed: WriterEventCounts,
)
    requires
        keeps_contents(logs, history, contents, attachment),
        attachment.owns_its_allocation(),
        attachment.identifier.coherence is Coherent,
        0 <= position < contents.len(),
    ensures
        is_possible_value(
            logs,
            followed,
            attachment.ownership.allocation,
            position as nat,
            contents[position],
        ),
        reads_are_justified(logs, attachment.ownership.allocation, position as nat),
{
    let allocation = attachment.ownership.allocation;
    let byte = position as nat;
    assert(holds_latest_write(logs, history, contents, attachment, position));
    assert(allocation.policy_starting_values.index(byte).contains(
        first_value(attachment, position),
    ));
    assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(logs, allocation, byte, writer, index) && logs.index(
            writer,
        )@[index] is Read implies {
        let read = logs.index(writer)@[index]->Read_0;
        allocation.policy_starting_values.index(byte).contains(read.value) || is_written(
            logs,
            allocation,
            byte,
            read.value,
        )
    } by {
        lemma_fixing_is_access(logs, allocation, byte, writer, index);
        assert(is_read(logs, writer, index));
        assert(read_latest_write(logs, history, attachment, writer, index));
        match (history.read_write)(writer, index) {
            None => {},
            Some(write) => {
                lemma_write_fixes(logs, history, contents, attachment, write.0, write.1, position);
            },
        }
    }
    if exists|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(logs, allocation, byte, writer, index) {
        let (writer, index) = choose|writer: MemoryWriterIdentifier, index: int| #[trigger]
            fixes_byte(logs, allocation, byte, writer, index);
        let latest = lemma_latest_fixing(logs, history, contents, attachment, byte, writer, index);
        lemma_fixing_is_access(logs, allocation, byte, latest.0, latest.1);
        let value = access_at(logs, latest.0, latest.1).value;
        if logs.index(latest.0)@[latest.1] is Write {
            assert(is_write_to(logs, latest.0, latest.1, position));
            let last = (history.latest_write)(position)->Some_0;
            lemma_write_fixes(logs, history, contents, attachment, last.0, last.1, position);
            assert(last == latest) by {
                if last != latest {
                    assert(is_access(logs, last.0, last.1));
                }
            }
        } else {
            assert(is_read(logs, latest.0, latest.1));
            assert(read_latest_write(logs, history, attachment, latest.0, latest.1));
            match (history.read_write)(latest.0, latest.1) {
                None => {
                    if (history.latest_write)(position) is Some {
                        let last = (history.latest_write)(position)->Some_0;
                        lemma_write_fixes(
                            logs,
                            history,
                            contents,
                            attachment,
                            last.0,
                            last.1,
                            position,
                        );
                    }
                },
                Some(write) => {
                    let last = (history.latest_write)(position)->Some_0;
                    lemma_write_fixes(
                        logs,
                        history,
                        contents,
                        attachment,
                        last.0,
                        last.1,
                        position,
                    );
                    assert(is_access(logs, last.0, last.1));
                    assert(history.moment(last.0, last.1) != history.moment(latest.0, latest.1));
                    assert(history.moment(last.0, last.1) <= history.moment(write.0, write.1));
                    assert(last == write) by {
                        if last != write {
                            assert(is_access(logs, write.0, write.1));
                        }
                    }
                },
            }
        }
        assert(value == contents[position]);
        assert(!is_replaced(logs, followed, allocation, byte, latest.0, latest.1)) by {
            if is_replaced(logs, followed, allocation, byte, latest.0, latest.1) {
                let (other, later) = choose|other: MemoryWriterIdentifier, later: int| #[trigger]
                    fixes_byte(logs, allocation, byte, other, later) && happens_before(
                        logs,
                        latest.0,
                        latest.1,
                        other,
                        later,
                    ) && later < count(followed, other);
                lemma_fixing_is_access(logs, allocation, byte, other, later);
                lemma_happens_before_is_earlier(
                    logs,
                    history,
                    contents,
                    attachment,
                    latest.0,
                    latest.1,
                    other,
                    later,
                );
            }
        }
    } else {
        if (history.latest_write)(position) is Some {
            let last = (history.latest_write)(position)->Some_0;
            lemma_write_fixes(logs, history, contents, attachment, last.0, last.1, position);
        }
    }
}

} // verus!
