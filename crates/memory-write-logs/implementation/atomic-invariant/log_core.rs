// The kept write-log model of one allocation: the proven primitive with every open log's own entry beside it, and the
// steps on it. Nothing here knows who a writer is; `allocation_logs.rs` asks the evidence and calls these steps.
use vstd::prelude::*;
use vstd::resource::map::GhostPersistentPointsTo;
use vstd::resource::Loc;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::writer_policy::*;

use crate::memory_allocation::*;

verus! {

/// What every holder of a fraction of an allocation's ownership agrees on: the allocation and its writer policy.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct PolicyData {
    pub(crate) allocation: MemoryAllocationIdentifier,
    pub(crate) policy_epoch: nat,
    pub(crate) policy: WriterPolicy,
}

impl PolicyData {
    /// The byte at the position as it was when the policy began.
    pub(crate) open spec fn byte(self, position: nat) -> ByteUnderPolicy {
        ByteUnderPolicy {
            allocation: self.allocation,
            position,
            policy_epoch: self.policy_epoch,
            values: self.policy.policy_starting_values.index(position),
        }
    }
}

/// The logs with one more entry at the end of the writer's log.
pub(crate) open spec fn with_event(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
) -> WriterEventLogs {
    logs.insert(writer, WriterEventLog(logs.index(writer)@.push(entry)))
}

/// Whether each write entry of the later logs is the entry at the same place in the earlier ones.
pub(crate) open spec fn adds_no_write(before: WriterEventLogs, after: WriterEventLogs) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(after, writer, index) && after.index(writer)@[index] is Write ==> has_event_at(
            before,
            writer,
            index,
        ) && before.index(writer)@[index] == after.index(writer)@[index]
}

/// Whether the later logs have every log of the earlier ones, each with only checkpoints and a close added.
pub(crate) open spec fn adds_only_checkpoints_to_logs(
    before: WriterEventLogs,
    after: WriterEventLogs,
) -> bool {
    forall|writer: MemoryWriterIdentifier| #[trigger]
        before.contains_key(writer) ==> after.contains_key(writer) && adds_only_checkpoints(
            before.index(writer)@,
            after.index(writer)@,
        )
}

/// Shows that checkpoints and a close added twice are checkpoints and a close added.
pub(crate) proof fn lemma_adds_only_checkpoints_twice(
    entries: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
    longest: Seq<WriterEvent>,
)
    requires
        adds_only_checkpoints(entries, longer),
        adds_only_checkpoints(longer, longest),
    ensures
        adds_only_checkpoints(entries, longest),
{
    assert(longest.take(entries.len() as int) =~= longer.take(entries.len() as int)) by {
        assert forall|index: int| 0 <= index < entries.len() implies longest.take(
            entries.len() as int,
        )[index] == longer.take(entries.len() as int)[index] by {
            assert(longest.take(longer.len() as int)[index] == longer[index]);
        }
    }
    assert forall|index: int|
        entries.len() <= index < longest.len() implies #[trigger] longest[index] is Checkpoint
        || longest[index] is Close by {
        if index < longer.len() {
            assert(longest.take(longer.len() as int)[index] == longer[index]);
        }
    }
}

/// Shows that one more checkpoint or close in a writer's log adds only checkpoints and a close to the logs.
pub(crate) proof fn lemma_with_checkpoint(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
)
    requires
        logs.contains_key(writer),
        entry is Checkpoint || entry is Close,
    ensures
        adds_only_checkpoints_to_logs(logs, with_event(logs, writer, entry)),
{
    let after = with_event(logs, writer, entry);
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) implies after.contains_key(other) && adds_only_checkpoints(
        logs.index(other)@,
        after.index(other)@,
    ) by {
        let entries = logs.index(other)@;
        if other == writer {
            assert(entries.push(entry).take(entries.len() as int) =~= entries);
        } else {
            assert(entries.take(entries.len() as int) =~= entries);
        }
    }
}

/// Shows that logs with only checkpoints and a close added twice have only checkpoints and a close added.
pub(crate) proof fn lemma_adds_only_checkpoints_to_logs_twice(
    before: WriterEventLogs,
    middle: WriterEventLogs,
    after: WriterEventLogs,
)
    requires
        adds_only_checkpoints_to_logs(before, middle),
        adds_only_checkpoints_to_logs(middle, after),
    ensures
        adds_only_checkpoints_to_logs(before, after),
{
    assert forall|writer: MemoryWriterIdentifier| #[trigger]
        before.contains_key(writer) implies after.contains_key(writer) && adds_only_checkpoints(
        before.index(writer)@,
        after.index(writer)@,
    ) by {
        assert(middle.contains_key(writer));
        lemma_adds_only_checkpoints_twice(
            before.index(writer)@,
            middle.index(writer)@,
            after.index(writer)@,
        );
    }
}

/// Whether the counts name only entries that the logs have.
pub(crate) open spec fn counts_are_in(logs: WriterEventLogs, counts: WriterEventCounts) -> bool {
    forall|writer: MemoryWriterIdentifier| #[trigger]
        count(counts, writer) > 0 ==> logs.contains_key(writer) && count(counts, writer)
            <= logs.index(writer)@.len()
}

/// Whether the counts cover each read made alone.
pub(crate) open spec fn alone_reads_are_counted(
    logs: WriterEventLogs,
    counts: WriterEventCounts,
) -> bool {
    forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        is_whole_read_at(logs, reader, index) ==> count(counts, reader) > index
}

/// Whether every entry of the logs is under an epoch below the number.
pub(crate) open spec fn entries_are_before(logs: WriterEventLogs, issued: nat) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) ==> is_before_epoch(logs.index(writer)@[index], issued)
}

/// Whether each read made alone that fixes a byte under the data's epoch has a value the byte had then, or the value of a write.
pub(crate) open spec fn alone_reads_are_justified(logs: WriterEventLogs, data: PolicyData) -> bool {
    forall|position: nat| #[trigger] reads_are_justified(logs, data.byte(position))
}

/// The larger of the two counts for each writer.
pub(crate) open spec fn larger_counts(
    first: WriterEventCounts,
    second: WriterEventCounts,
) -> WriterEventCounts {
    Map::new(
        first.dom().union(second.dom()),
        |writer: MemoryWriterIdentifier|
            if count(first, writer) >= count(second, writer) {
                count(first, writer)
            } else {
                count(second, writer)
            },
    )
}

/// The checkpoint a log begins with by itself: after the counted entries, with less than the whole write access.
pub(crate) open spec fn begin_of_log(counts: WriterEventCounts, epoch: nat) -> WriterEvent {
    WriterEvent::Checkpoint { counts, fraction: 0.5real, issued: epoch + 1 }
}

/// The checkpoint that ends a writer's time alone: it counts what the log already followed, with less than the whole write access.
pub(crate) open spec fn end_of_alone(logs: WriterEventLogs, epoch: nat) -> WriterEvent {
    WriterEvent::Checkpoint { counts: lengths(logs), fraction: 0.5real, issued: epoch + 1 }
}

/// The checkpoint a writer's time alone begins with: after every entry of every log, with the whole write access.
pub(crate) open spec fn begin_of_alone(logs: WriterEventLogs, epoch: nat) -> WriterEvent {
    WriterEvent::Checkpoint { counts: lengths(logs), fraction: 1real, issued: epoch + 1 }
}

/// Shows what one more entry in a writer's log keeps.
pub(crate) proof fn lemma_with_entry(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
    counts: WriterEventCounts,
    issued: nat,
)
    requires
        logs.contains_key(writer),
    ensures
        counts_are_in(logs, counts) ==> counts_are_in(with_event(logs, writer, entry), counts),
        entries_are_before(logs, issued) && is_before_epoch(entry, issued) ==> entries_are_before(
            with_event(logs, writer, entry),
            issued,
        ),
        forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(with_event(logs, writer, entry), reader, index) ==> is_whole_read_at(
                logs,
                reader,
                index,
            ) || (reader == writer && index == logs.index(writer)@.len() && entry is Read
                && entry->Read_fraction == 1real),
        with_event(logs, writer, entry).index(writer).fraction() == if entry is Checkpoint {
            entry->Checkpoint_fraction
        } else {
            logs.index(writer).fraction()
        },
        with_event(logs, writer, entry).dom() == logs.dom(),
        forall|byte: ByteUnderPolicy, value: u8| #[trigger]
            is_written(logs, byte, value) ==> is_written(
                with_event(logs, writer, entry),
                byte,
                value,
            ),
        forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) ==> has_event_at(
                with_event(logs, writer, entry),
                other,
                index,
            ) && with_event(logs, writer, entry).index(other)@[index] == logs.index(other)@[index],
        forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(with_event(logs, writer, entry), other, index) ==> has_event_at(
                logs,
                other,
                index,
            ) || (other == writer && index == logs.index(writer)@.len()),
        !(entry is Write) ==> adds_no_write(logs, with_event(logs, writer, entry)),
{
    let after = with_event(logs, writer, entry);
    let entries = logs.index(writer)@;
    lemma_last_checkpoint(entries, entry);
    assert(after.dom() =~= logs.dom());
    if counts_are_in(logs, counts) {
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            count(counts, other) > 0 implies after.contains_key(other) && count(counts, other)
            <= after.index(other)@.len() by {}
    }
    if entries_are_before(logs, issued) && is_before_epoch(entry, issued) {
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies is_before_epoch(
            after.index(other)@[index],
            issued,
        ) by {
            if other == writer && index < entries.len() {
                assert(has_event_at(logs, other, index));
            } else if other != writer {
                assert(has_event_at(logs, other, index));
            }
        }
    }
    assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        is_whole_read_at(after, reader, index) implies is_whole_read_at(logs, reader, index) || (
    reader == writer && index == entries.len() && entry is Read && entry->Read_fraction
        == 1real) by {
        if reader == writer && index < entries.len() {
            assert(after.index(reader)@[index] == entries[index]);
        }
    }
    if last_checkpoint(entries) >= 0 {
        assert(entries.push(entry)[last_checkpoint(entries)] == entries[last_checkpoint(entries)]);
    }
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, other, index) implies has_event_at(after, other, index) && after.index(
        other,
    )@[index] == logs.index(other)@[index] by {}
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(after, other, index) implies has_event_at(logs, other, index) || (other
        == writer && index == entries.len()) by {}
    assert forall|byte: ByteUnderPolicy, value: u8| #[trigger]
        is_written(logs, byte, value) implies is_written(after, byte, value) by {
        let (other, index) = choose|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) && logs.index(other)@[index] is Write && fixed_value(
                logs.index(other)@[index],
                byte,
            ) == Some(value);
        assert(has_event_at(after, other, index));
    }
}

/// Shows that an entry that is no read made alone keeps the reads made alone justified.
pub(crate) proof fn lemma_entry_keeps_reads_justified(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
    data: PolicyData,
)
    requires
        logs.contains_key(writer),
        alone_reads_are_justified(logs, data),
        entry is Read ==> forall|position: nat|
            (#[trigger] fixed_value(entry, data.byte(position))) is Some ==> data.byte(
                position,
            ).values.contains(entry->Read_byte.value) || is_written(
                logs,
                data.byte(position),
                entry->Read_byte.value,
            ),
    ensures
        alone_reads_are_justified(with_event(logs, writer, entry), data),
{
    let after = with_event(logs, writer, entry);
    lemma_with_entry(logs, writer, entry, Map::empty(), 0);
    assert forall|position: nat| #[trigger] reads_are_justified(after, data.byte(position)) by {
        let byte = data.byte(position);
        assert(reads_are_justified(logs, byte));
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            fixes_byte(after, byte, other, index) && after.index(other)@[index] is Read implies {
            let read = after.index(other)@[index]->Read_byte;
            byte.values.contains(read.value) || is_written(after, byte, read.value)
        } by {
            let read = after.index(other)@[index]->Read_byte;
            if other == writer && index == logs.index(writer)@.len() {
                assert(after.index(other)@[index] == entry);
                assert(fixed_value(entry, byte) is Some);
            } else {
                assert(has_event_at(logs, other, index));
                assert(after.index(other)@[index] == logs.index(other)@[index]);
                assert(fixes_byte(logs, byte, other, index));
            }
        }
    }
}

/// The kept write-log model of one allocation, with the entry of each open log.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct LogCore {
    /// The write-log primitive that the write logs of the allocation are.
    pub(crate) tracked primitive: crate::KeptMemoryWriteLogs,
    /// The log of each writer whose log is open, kept here so that a log can end with no step of its memory writer.
    pub(crate) tracked open: Map<MemoryWriterIdentifier, crate::KeptWriterLog>,
    /// How many entries of each log the last step made alone came after.
    pub(crate) ghost whole_counts: WriterEventCounts,
    pub(crate) ghost data: PolicyData,
}

impl LogCore {
    /// Every writer's log, open or closed, as it is right now.
    pub(crate) open spec fn logs(&self) -> WriterEventLogs {
        self.primitive.logs@
    }

    /// The identifiers of the logs that are open.
    pub(crate) open spec fn open_logs(&self) -> Set<MemoryWriterIdentifier> {
        self.open.dom()
    }

    /// What the model keeps true of the kept logs, but for the two statements about reads made alone.
    pub(crate) open spec fn is_well_formed_but_for_reads(&self) -> bool {
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(writer) ==> self.open.index(writer).log.is_log_in(
                self.primitive.logs,
            ) && self.open.index(writer).log.writer() == writer
                && self.primitive.logs@.contains_key(writer) && self.primitive.logs@.index(writer)
                == self.open.index(writer).log.contents() && !self.primitive.logs@.index(
                writer,
            ).is_closed()
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.primitive.logs@.contains_key(writer) && !self.open.dom().contains(writer)
                ==> self.primitive.logs@.index(writer).is_closed()
        &&& logs_are_consistent(self.primitive.logs@)
        &&& !self.primitive.logs@.contains_key(self.primitive.logs.next_writer())
    }

    /// What the model keeps true of the kept logs.
    pub(crate) open spec fn is_well_formed(&self) -> bool {
        &&& self.is_well_formed_but_for_reads()
        &&& counts_are_in(self.primitive.logs@, self.whole_counts)
        &&& alone_reads_are_counted(self.primitive.logs@, self.whole_counts)
        &&& entries_are_before(self.primitive.logs@, self.data.policy_epoch + 1)
        &&& logs_keep_policy(self.primitive.logs@, self.data.policy.allows, self.data.policy_epoch)
        &&& alone_reads_are_justified(self.primitive.logs@, self.data)
    }

    /// Makes the kept logs of a new allocation, with no log and the given policy.
    pub(crate) proof fn new(data: PolicyData) -> (tracked core: Self)
        ensures
            core.is_well_formed(),
            core.logs() == WriterEventLogs::empty(),
            core.open_logs() == Set::<MemoryWriterIdentifier>::empty(),
            core.data == data,
            core.whole_counts == WriterEventCounts::empty(),
    {
        let tracked (logs, _) = TrackedMemoryWriteLogs::new();
        logs.lemma_is_consistent();
        let tracked made = LogCore {
            primitive: crate::KeptMemoryWriteLogs { logs },
            open: Map::tracked_empty(),
            whole_counts: Map::empty(),
            data,
        };
        assert(made.open.dom() =~= Set::<MemoryWriterIdentifier>::empty());
        assert(entries_are_before(made.primitive.logs@, data.policy_epoch + 1));
        assert forall|position: nat| #[trigger]
            reads_are_justified(made.primitive.logs@, data.byte(position)) by {}
        made
    }

    /// Adds an entry that may be added to an open log, and says what the model keeps true by itself.
    proof fn append(tracked &mut self, writer: MemoryWriterIdentifier, entry: WriterEvent)
        requires
            old(self).is_well_formed_but_for_reads(),
            old(self).open.dom().contains(writer),
            !(entry is Close),
            may_append(old(self).primitive.logs@, writer, entry),
        ensures
            final(self).primitive.logs@ == with_event(old(self).primitive.logs@, writer, entry),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            final(self).is_well_formed_but_for_reads(),
    {
        let tracked crate::KeptWriterLog { log: mut log } = self.open.tracked_remove(writer);
        log.append(&mut self.primitive.logs, entry);
        log.lemma_is_the_log_of_its_writer(&self.primitive.logs);
        self.open.tracked_insert(writer, crate::KeptWriterLog { log });
        assert(self.open.dom() =~= old(self).open.dom());
        self.primitive.logs.lemma_is_consistent();
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies self.open.index(other).log.is_log_in(
            self.primitive.logs,
        ) && self.open.index(other).log.writer() == other && self.primitive.logs@.contains_key(
            other,
        ) && self.primitive.logs@.index(other) == self.open.index(other).log.contents()
            && !self.primitive.logs@.index(other).is_closed() by {
            if other != writer {
                assert(old(self).open.dom().contains(other));
                assert(self.open.index(other) == old(self).open.index(other));
            }
        }
    }

    /// Adds a checkpoint that may be added to an open log, and keeps everything the model keeps true.
    proof fn append_checkpoint(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        entry: WriterEvent,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            entry is Checkpoint,
            entry->Checkpoint_issued == old(self).data.policy_epoch + 1,
            may_append(old(self).primitive.logs@, writer, entry),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_event(old(self).primitive.logs@, writer, entry),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            final(self).primitive.logs@.index(writer).fraction() == entry->Checkpoint_fraction,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        lemma_with_checkpoint(self.primitive.logs@, writer, entry);
        let logs = self.primitive.logs@;
        lemma_with_entry(
            logs,
            writer,
            entry,
            self.whole_counts,
            (self.data.policy_epoch + 1) as nat,
        );
        lemma_entry_keeps_reads_justified(logs, writer, entry, self.data);
        self.append(writer, entry);
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(self.primitive.logs@, reader, index) implies count(
            self.whole_counts,
            reader,
        ) > index by {
            assert(is_whole_read_at(logs, reader, index));
        }
    }

    /// Ends a writer's time alone with a checkpoint in its log, made by whoever steps next in the allocation.
    pub(crate) proof fn end_alone(tracked &mut self, writer: MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            old(self).primitive.logs@.index(writer).fraction() == 1real,
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_event(
                old(self).primitive.logs@,
                writer,
                end_of_alone(old(self).primitive.logs@, old(self).data.policy_epoch),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).open.dom().contains(other) ==> final(self).primitive.logs@.index(
                    other,
                ).fraction() != 1real,
    {
        let logs = self.primitive.logs@;
        let entry = end_of_alone(logs, self.data.policy_epoch);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(entry, other) > 0 implies logs.contains_key(other) && checkpoint_count(
            entry,
            other,
        ) <= logs.index(other)@.len() by {}
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(logs, reader, index) && reader != writer implies checkpoint_count(
            entry,
            reader,
        ) > index by {}
        assert(may_append(logs, writer, entry));
        self.append_checkpoint(writer, entry);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies self.primitive.logs@.index(other).fraction()
            != 1real by {
            if other != writer {
                // The writer was alone, so the consistent logs had every other log closed.
                assert(logs.contains_key(other) && !logs.index(other).is_closed());
                assert(logs.index(writer).fraction() == 1real && logs.contains_key(other));
            }
        }
    }

    /// Begins a log by itself: its first entry is a checkpoint that counts the given entries, made in the step of its memory writer's first access.
    pub(crate) proof fn begin_log(tracked &mut self, counts: WriterEventCounts) -> (writer:
        MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
            counts_are_in(old(self).primitive.logs@, counts),
            forall|other: MemoryWriterIdentifier| #[trigger]
                count(counts, other) >= count(old(self).whole_counts, other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) ==> old(self).primitive.logs@.index(
                    other,
                ).fraction() != 1real,
        ensures
            final(self).is_well_formed(),
            writer == old(self).primitive.logs.next_writer(),
            !old(self).primitive.logs@.contains_key(writer),
            final(self).primitive.logs@ == old(self).primitive.logs@.insert(
                writer,
                WriterEventLog(seq![begin_of_log(counts, old(self).data.policy_epoch)]),
            ),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom().insert(writer),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            final(self).primitive.logs@.index(writer).fraction() == 0.5real,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).open.dom().contains(other) ==> final(self).primitive.logs@.index(
                    other,
                ).fraction() != 1real,
    {
        let logs = self.primitive.logs@;
        let writer = self.primitive.logs.next_writer();
        let entry = begin_of_log(counts, self.data.policy_epoch);
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(logs, reader, index) && reader != writer implies checkpoint_count(
            entry,
            reader,
        ) > index by {
            assert(count(counts, reader) >= count(self.whole_counts, reader));
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(entry, other) > 0 implies logs.contains_key(other) && checkpoint_count(
            entry,
            other,
        ) <= logs.index(other)@.len() by {
            assert(count(counts, other) > 0);
        }
        assert(may_append(logs, writer, entry));
        let tracked log = self.primitive.logs.add_writer(entry);
        log.lemma_is_the_log_of_its_writer(&self.primitive.logs);
        self.primitive.logs.lemma_is_consistent();
        self.open.tracked_insert(writer, crate::KeptWriterLog { log });
        let after = self.primitive.logs@;
        lemma_last_checkpoint(Seq::<WriterEvent>::empty(), entry);
        assert(Seq::<WriterEvent>::empty().push(entry) =~= seq![entry]);
        assert(after.index(writer).fraction() == 0.5real);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies self.open.index(other).log.is_log_in(
            self.primitive.logs,
        ) && self.open.index(other).log.writer() == other && after.contains_key(other)
            && after.index(other) == self.open.index(other).log.contents() && !after.index(
            other,
        ).is_closed() by {
            if other != writer {
                assert(old(self).open.dom().contains(other));
                assert(self.open.index(other) == old(self).open.index(other));
            }
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies is_before_epoch(
            after.index(other)@[index],
            (self.data.policy_epoch + 1) as nat,
        ) by {
            if other != writer {
                assert(has_event_at(logs, other, index));
            }
        }
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(after, reader, index) implies count(self.whole_counts, reader)
            > index by {
            assert(reader != writer);
            assert(is_whole_read_at(logs, reader, index));
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) && after.index(
                other,
            )@[index] is Write implies has_event_at(logs, other, index) by {
            assert(other != writer);
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            count(self.whole_counts, other) > 0 implies after.contains_key(other) && count(
            self.whole_counts,
            other,
        ) <= after.index(other)@.len() by {}
        assert forall|position: nat| #[trigger]
            reads_are_justified(after, self.data.byte(position)) by {
            let byte = self.data.byte(position);
            assert(reads_are_justified(logs, byte));
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(after, byte, other, index) && after.index(
                    other,
                )@[index] is Read implies {
                let read = after.index(other)@[index]->Read_byte;
                byte.values.contains(read.value) || is_written(after, byte, read.value)
            } by {
                assert(other != writer);
                assert(fixes_byte(logs, byte, other, index));
                let read = logs.index(other)@[index]->Read_byte;
                if is_written(logs, byte, read.value) {
                    let (from, at) = choose|from: MemoryWriterIdentifier, at: int| #[trigger]
                        has_event_at(logs, from, at) && logs.index(from)@[at] is Write
                            && fixed_value(logs.index(from)@[at], byte) == Some(read.value);
                    assert(has_event_at(after, from, at));
                }
            }
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) implies after.contains_key(other) && adds_only_checkpoints(
            logs.index(other)@,
            after.index(other)@,
        ) by {
            assert(logs.index(other)@.take(logs.index(other)@.len() as int) =~= logs.index(other)@);
        }
        writer
    }

    /// Ends a log with no step of its memory writer, and returns the evidence that the closed log never changes again.
    pub(crate) proof fn end_log(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
    ) -> (tracked closed: GhostPersistentPointsTo<KeptLog, WriterEventLog>)
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Close,
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom().remove(writer),
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            final(self).primitive.logs@.dom() == old(self).primitive.logs@.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            closed.id() == old(self).primitive.logs.id(),
            closed@ == (KeptLog::Whole(writer), final(self).primitive.logs@.index(writer)),
            writer != identifier_of_no_writer(),
    {
        lemma_with_checkpoint(self.primitive.logs@, writer, WriterEvent::Close);
        let logs = self.primitive.logs@;
        lemma_with_entry(
            logs,
            writer,
            WriterEvent::Close,
            self.whole_counts,
            (self.data.policy_epoch + 1) as nat,
        );
        lemma_entry_keeps_reads_justified(logs, writer, WriterEvent::Close, self.data);
        assert(old(self).primitive.logs@.contains_key(writer));
        assert(with_event(logs, writer, WriterEvent::Close).dom() =~= logs.dom());
        let tracked crate::KeptWriterLog { log } = self.open.tracked_remove(writer);
        let tracked closed = log.observe_close(&mut self.primitive.logs);
        self.primitive.logs.lemma_is_consistent();
        let after = self.primitive.logs@;
        assert(after.index(writer).is_closed());
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies self.open.index(other).log.is_log_in(
            self.primitive.logs,
        ) && self.open.index(other).log.writer() == other && after.contains_key(other)
            && after.index(other) == self.open.index(other).log.contents() && !after.index(
            other,
        ).is_closed() by {
            assert(old(self).open.dom().contains(other));
            assert(self.open.index(other) == old(self).open.index(other));
        }
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(after, reader, index) implies count(self.whole_counts, reader)
            > index by {
            assert(is_whole_read_at(logs, reader, index));
        }
        closed
    }

    /// Ends every open log but one, and makes each of them a known closed log.
    pub(crate) proof fn end_other_logs(
        tracked &mut self,
        keep: MemoryWriterIdentifier,
        tracked known: &mut KnownLogs,
        tracked closed_logs: &mut KnownLogs,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(keep),
            old(known).id() == old(self).primitive.logs.id(),
            old(closed_logs).id() == old(self).primitive.logs.id(),
        ensures
            final(closed_logs).id() == old(closed_logs).id(),
            old(closed_logs).has_no_start() ==> final(closed_logs).has_no_start(),
            (forall|other: MemoryWriterIdentifier| #[trigger]
                old(closed_logs)@.contains_key(other) ==> old(closed_logs)@.index(
                    other,
                ).is_closed()) ==> (forall|other: MemoryWriterIdentifier| #[trigger]
                final(closed_logs)@.contains_key(other) ==> final(closed_logs)@.index(
                    other,
                ).is_closed()),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(closed_logs)@.contains_key(other) ==> final(closed_logs)@.contains_key(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) && other != keep
                    ==> final(closed_logs)@.contains_key(other),
            final(self).is_well_formed(),
            final(self).open.dom() == set![keep],
            final(self).primitive.logs@.contains_key(keep),
            final(self).primitive.logs@.index(keep) == old(self).primitive.logs@.index(keep),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            final(self).primitive.logs@.dom() == old(self).primitive.logs@.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            final(known).id() == old(known).id(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(known)@.contains_key(other) ==> final(known)@.contains_key(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) && other != keep
                    ==> final(known)@.contains_key(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(known)@.contains_key(other) ==> old(known)@.contains_key(other)
                    || final(self).primitive.logs@.contains_key(other),
        decreases old(self).open.dom().len(),
    {
        if exists|other: MemoryWriterIdentifier| self.open.dom().contains(other) && other != keep {
            let other = choose|other: MemoryWriterIdentifier|
                self.open.dom().contains(other) && other != keep;
            let tracked closed = self.end_log(other);
            let ghost before = known@;
            let ghost all_before = closed_logs@;
            closed_logs.add_closed(closed.duplicate());
            let ghost all_middle = closed_logs@;
            assert(all_middle == all_before.insert(other, self.primitive.logs@.index(other)));
            assert(self.primitive.logs@.index(other).is_closed());
            known.add_closed(closed);
            let ghost middle = known@;
            let ghost still_open = self.open.dom();
            assert(middle == before.insert(other, self.primitive.logs@.index(other)));
            assert(self.open.dom().len() < old(self).open.dom().len());
            let ghost closed_one = self.primitive.logs@;
            self.end_other_logs(keep, known, closed_logs);
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                all_before.contains_key(log) implies closed_logs@.contains_key(log) by {
                assert(all_middle.contains_key(log));
            }
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(log) && log != keep implies closed_logs@.contains_key(
                log,
            ) by {
                if log == other {
                    assert(all_middle.contains_key(log));
                } else {
                    assert(still_open.contains(log));
                }
            }
            if forall|log: MemoryWriterIdentifier| #[trigger]
                all_before.contains_key(log) ==> all_before.index(log).is_closed() {
                assert forall|log: MemoryWriterIdentifier| #[trigger]
                    all_middle.contains_key(log) implies all_middle.index(log).is_closed() by {
                    if log != other {
                        assert(all_before.contains_key(log));
                    }
                }
            }
            lemma_adds_only_checkpoints_to_logs_twice(
                old(self).primitive.logs@,
                closed_one,
                self.primitive.logs@,
            );
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                before.contains_key(log) implies known@.contains_key(log) by {
                assert(middle.contains_key(log));
            }
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(log) && log != keep implies known@.contains_key(
                log,
            ) by {
                if log == other {
                    assert(middle.contains_key(log));
                } else {
                    assert(still_open.contains(log));
                }
            }
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                known@.contains_key(log) implies before.contains_key(log)
                || self.primitive.logs@.contains_key(log) by {
                if middle.contains_key(log) && log != other {
                    assert(before.contains_key(log));
                }
            }
        } else {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.primitive.logs@.contains_key(other) implies adds_only_checkpoints(
                self.primitive.logs@.index(other)@,
                self.primitive.logs@.index(other)@,
            ) by {
                assert(self.primitive.logs@.index(other)@.take(
                    self.primitive.logs@.index(other)@.len() as int,
                ) =~= self.primitive.logs@.index(other)@);
            }
            assert(self.open.dom() =~= set![keep]);
        }
    }

    /// Begins a writer's time alone: its log gets a checkpoint that counts every log in full, with the whole write access.
    pub(crate) proof fn begin_alone(tracked &mut self, writer: MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
            old(self).open.dom() == set![writer],
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_event(
                old(self).primitive.logs@,
                writer,
                begin_of_alone(old(self).primitive.logs@, old(self).data.policy_epoch),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == old(self).data,
            final(self).primitive.logs@.index(writer).fraction() == 1real,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let logs = self.primitive.logs@;
        let entry = begin_of_alone(logs, self.data.policy_epoch);
        assert(self.open.dom().contains(writer));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(entry, other) > 0 implies logs.contains_key(other) && checkpoint_count(
            entry,
            other,
        ) <= logs.index(other)@.len() by {}
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(logs, reader, index) && reader != writer implies checkpoint_count(
            entry,
            reader,
        ) > index by {}
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) && other != writer implies logs.index(other).is_closed()
            && count(entry->Checkpoint_counts, other) == logs.index(other)@.len() by {
            assert(!self.open.dom().contains(other));
        }
        assert(may_append(logs, writer, entry));
        self.append_checkpoint(writer, entry);
    }

    /// Adds a write to an open log, as the policy allows it; a write made alone is counted by every log that begins later.
    pub(crate) proof fn write(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        write: ByteValue,
        alone: bool,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            write.policy_epoch == old(self).data.policy_epoch,
            (old(self).data.policy.allows)(write),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Write(write),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == if alone {
                lengths(final(self).primitive.logs@)
            } else {
                old(self).whole_counts
            },
            final(self).data == old(self).data,
            final(self).primitive.logs@.index(writer).fraction() == old(self).primitive.logs@.index(
                writer,
            ).fraction(),
    {
        let logs = self.primitive.logs@;
        let entry = WriterEvent::Write(write);
        assert(may_append(logs, writer, entry));
        lemma_with_entry(
            logs,
            writer,
            entry,
            self.whole_counts,
            (self.data.policy_epoch + 1) as nat,
        );
        lemma_entry_keeps_reads_justified(logs, writer, entry, self.data);
        self.append(writer, entry);
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            is_whole_read_at(self.primitive.logs@, reader, index) implies count(
            self.whole_counts,
            reader,
        ) > index by {
            assert(is_whole_read_at(logs, reader, index));
        }
        if alone {
            self.count_every_entry();
        }
    }

    /// Adds a read to an open log, with the log's fraction of the write access; a read made alone is counted by every log that begins later.
    pub(crate) proof fn read(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        read: ByteValue,
        after_non_coherent_write: bool,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            read.policy_epoch == old(self).data.policy_epoch,
            old(self).primitive.logs@.index(writer).fraction() == 1real ==> forall|position: nat|
                (#[trigger] fixed_value(
                    WriterEvent::Read { byte: read, fraction: 1real, after_non_coherent_write },
                    old(self).data.byte(position),
                )) is Some ==> old(self).data.byte(position).values.contains(read.value)
                    || is_written(
                    old(self).primitive.logs@,
                    old(self).data.byte(position),
                    read.value,
                ),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Read {
                    byte: read,
                    fraction: old(self).primitive.logs@.index(writer).fraction(),
                    after_non_coherent_write,
                },
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == if old(self).primitive.logs@.index(writer).fraction()
                == 1real {
                lengths(final(self).primitive.logs@)
            } else {
                old(self).whole_counts
            },
            final(self).data == old(self).data,
            final(self).primitive.logs@.index(writer).fraction() == old(self).primitive.logs@.index(
                writer,
            ).fraction(),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let logs = self.primitive.logs@;
        let fraction = logs.index(writer).fraction();
        let entry = WriterEvent::Read { byte: read, fraction, after_non_coherent_write };
        assert(may_append(logs, writer, entry));
        lemma_with_entry(
            logs,
            writer,
            entry,
            self.whole_counts,
            (self.data.policy_epoch + 1) as nat,
        );
        assert forall|position: nat|
            (#[trigger] fixed_value(
                entry,
                self.data.byte(position),
            )) is Some implies self.data.byte(position).values.contains(read.value) || is_written(
            logs,
            self.data.byte(position),
            read.value,
        ) by {
            assert(fraction == 1real);
            assert(fixed_value(
                WriterEvent::Read { byte: read, fraction: 1real, after_non_coherent_write },
                self.data.byte(position),
            ) is Some);
        }
        lemma_entry_keeps_reads_justified(logs, writer, entry, self.data);
        self.append(writer, entry);
        if fraction == 1real {
            self.count_every_entry();
        } else {
            assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
                is_whole_read_at(self.primitive.logs@, reader, index) implies count(
                self.whole_counts,
                reader,
            ) > index by {
                assert(is_whole_read_at(logs, reader, index));
            }
        }
    }

    /// Has every log that begins later come after every entry there is now: only a step made alone does this.
    proof fn count_every_entry(tracked &mut self)
        requires
            old(self).is_well_formed_but_for_reads(),
            entries_are_before(old(self).primitive.logs@, old(self).data.policy_epoch + 1),
            logs_keep_policy(
                old(self).primitive.logs@,
                old(self).data.policy.allows,
                old(self).data.policy_epoch,
            ),
            alone_reads_are_justified(old(self).primitive.logs@, old(self).data),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == old(self).primitive.logs@,
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == lengths(old(self).primitive.logs@),
            final(self).data == old(self).data,
    {
        self.whole_counts = lengths(self.primitive.logs@);
    }

    /// MOMENT: the policy is replaced; earlier writes are under an earlier epoch.
    pub(crate) proof fn replace_policy(tracked &mut self, data: PolicyData)
        requires
            old(self).is_well_formed(),
            data.policy_epoch == old(self).data.policy_epoch + 1,
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == old(self).primitive.logs@,
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).whole_counts == old(self).whole_counts,
            final(self).data == data,
    {
        self.data = data;
        assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(self.primitive.logs@, writer, index) implies is_before_epoch(
            self.primitive.logs@.index(writer)@[index],
            (data.policy_epoch + 1) as nat,
        ) by {
            assert(is_before_epoch(self.primitive.logs@.index(writer)@[index], data.policy_epoch));
        }
        assert forall|position: nat| #[trigger]
            reads_are_justified(self.primitive.logs@, data.byte(position)) by {
            let byte = data.byte(position);
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(self.primitive.logs@, byte, other, index) implies false by {
                assert(has_event_at(self.primitive.logs@, other, index));
                assert(is_before_epoch(
                    self.primitive.logs@.index(other)@[index],
                    data.policy_epoch,
                ));
            }
        }
    }
}

} // verus!
