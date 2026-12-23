use vstd::prelude::*;
use vstd::resource::Loc;

use crate::allocation_ownership::AllocationAttachment;
use crate::writer_policy::*;

verus! {

pub ghost struct MemoryAllocationLoc(pub Loc);

pub ghost struct MemoryWriterLoc(pub Loc);

/// Identifies one turn, which any number of `Serial` allocations can name.
pub ghost struct AccessTurnLoc(pub Loc);

/// One turn among many, whose ownership a memory writer needs a fraction of to access the `Serial` allocations that name it.
pub tracked struct AccessTurn {}

/// The order in which the writers of an allocation may access it.
#[derive(Clone, Copy)]
pub enum AccessOrdering {
    /// Only one writer may access the allocation at a time.
    ///
    /// A writer signals that by having all of the turn's ownership.
    Serial { turn: Ghost<AccessTurnLoc> },
    /// Many writers may access the allocation in parallel.
    Parallel,
}

/// An immutable description of what defines a memory allocation.
pub ghost struct MemoryAllocationIdentifier {
    pub location: MemoryAllocationLoc,
    pub machine: wcontainers_machine_owned::MachineIdentifier,
    /// How many bytes the allocation has, which never changes.
    pub length: u64,
    /// The value of each byte before any write to it.
    pub initial_contents: Seq<u8>,
}

impl MemoryAllocationIdentifier {
    /// The possible values of each byte of a new allocation.
    pub open spec fn initial_values(self) -> IMap<nat, ISet<u8>> {
        IMap::new(
            |position: nat| position < self.length,
            |position: nat| ISet::empty().insert(self.initial_contents[position as int]),
        )
    }
}

pub ghost struct MemoryAllocation {
    pub identifier: MemoryAllocationIdentifier,
    /// How many times the writer policy has been replaced.
    pub policy_epoch: nat,
    /// The writer policy that is currently active.
    pub policy: WriterPolicy,
    /// The possible values of each byte when the writer policy became active.
    pub policy_starting_values: IMap<nat, ISet<u8>>,
}

/// The identity of one serial stream of writes to memory.
///
/// Within it, every write happens strictly after the one before.
pub ghost struct MemoryWriterIdentifier(pub nat);

/// A proof primitive for tracking byte write operations to an allocation that may be written to in parallel, without forcing runtime coordination cost.
pub trait MemoryWriteLogs: Sized {
    /// Every writer's log in these logs, open or sealed, as it is right now.
    spec fn logs(&self) -> WriterEventLogs;

    /// The location of the allocation that these logs belong to.
    spec fn allocation_location(&self) -> MemoryAllocationLoc;

    proof fn lemma_is_consistent(tracked &self)
        ensures
            logs_are_consistent(self.logs()),
    ;
}

/// The logs of all writers of one allocation.
pub type WriterEventLogs = Map<MemoryWriterIdentifier, WriterEventLog>;

/// The number of events of each writer's log at some instant in time.
pub type WriterEventCounts = Map<MemoryWriterIdentifier, nat>;

/// Whether each known log is the start of that writer's log in the logs, and all of it when the known log is sealed.
pub open spec fn logs_extend(logs: WriterEventLogs, known: WriterEventLogs) -> bool {
    forall|writer: MemoryWriterIdentifier| #[trigger]
        known.contains_key(writer) ==> {
            &&& logs.contains_key(writer)
            &&& known.index(writer)@.is_prefix_of(logs.index(writer)@)
            &&& known.index(writer).is_sealed() ==> logs.index(writer) == known.index(writer)
        }
}

/// One event of a writer in an allocation.
///
/// An "event" must encompass some activity that has finished by the time it is created.
pub ghost enum WriterEvent {
    Write(ByteValue),
    Read(ByteValue),
    /// The writer observed the states that all other writers on the same allocation are in.
    Checkpoint { counts: WriterEventCounts, policy_epoch: nat },
    /// The writer sealed its log, after which it may not produce any more events.
    Seal,
}

/// The events of one writer in an allocation, in order.
pub ghost struct WriterEventLog(pub Seq<WriterEvent>);

impl WriterEventLog {
    /// The events of the log, in order.
    pub open spec fn view(self) -> Seq<WriterEvent> {
        self.0
    }

    /// How many events of each log the latest checkpoint orders before the writer's later events.
    pub open spec fn counts(self) -> WriterEventCounts {
        if last_checkpoint(self@) >= 0 {
            self@[last_checkpoint(self@)]->Checkpoint_counts
        } else {
            Map::empty()
        }
    }

    /// Whether the writer sealed the log, after which nothing is added to it.
    pub open spec fn is_sealed(self) -> bool {
        self@.len() > 0 && self@.last() is Seal
    }
}

/// The index of the latest checkpoint in the events, or -1 when there is none.
pub open spec fn last_checkpoint(events: Seq<WriterEvent>) -> int
    decreases events.len(),
{
    if events.len() == 0 {
        -1
    } else if events.last() is Checkpoint {
        events.len() - 1
    } else {
        last_checkpoint(events.drop_last())
    }
}

/// How many events of the writer's log the counts name, none when they do not name it.
pub open spec fn count(counts: WriterEventCounts, writer: MemoryWriterIdentifier) -> nat {
    if counts.contains_key(writer) {
        counts.index(writer)
    } else {
        0
    }
}

/// How many events of the writer's log the event orders before itself, which only a checkpoint does.
pub open spec fn checkpoint_count(event: WriterEvent, writer: MemoryWriterIdentifier) -> nat {
    if event is Checkpoint {
        count(event->Checkpoint_counts, writer)
    } else {
        0
    }
}

/// Whether the rank puts every event after the earlier events of its log and after what its checkpoint counts, all below the bound.
pub open spec fn is_ranked(
    logs: WriterEventLogs,
    rank: spec_fn(MemoryWriterIdentifier, int) -> int,
    bound: int,
) -> bool {
    &&& forall|writer: MemoryWriterIdentifier, index: int|
        logs.contains_key(writer) && 0 <= index < logs.index(writer)@.len() ==> #[trigger] rank(
            writer,
            index,
        ) < bound
    &&& forall|writer: MemoryWriterIdentifier, earlier: int, later: int|
        logs.contains_key(writer) && 0 <= earlier < later < logs.index(writer)@.len()
            ==> #[trigger] rank(writer, earlier) < #[trigger] rank(writer, later)
    &&& forall|
        writer: MemoryWriterIdentifier,
        index: int,
        other: MemoryWriterIdentifier,
        counted: int,
    |
        #![trigger rank(other, counted), checkpoint_count(logs.index(writer)@[index], other)]
        logs.contains_key(writer) && 0 <= index < logs.index(writer)@.len() && 0 <= counted
            < checkpoint_count(logs.index(writer)@[index], other) ==> rank(other, counted) < rank(
            writer,
            index,
        )
}

/// Whether the writer's log has an event at the index.
pub open spec fn has_event_at(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    logs.contains_key(writer) && 0 <= index < logs.index(writer)@.len()
}

/// Whether the event at the index of the writer's log is a checkpoint.
pub open spec fn is_checkpoint_at(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    has_event_at(logs, writer, index) && logs.index(writer)@[index] is Checkpoint
}

/// Whether the writer had exclusive access at its checkpoint at the index: every other log was sealed and counted by it, or began after it.
pub open spec fn is_exclusive_checkpoint(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    checkpoint: int,
) -> bool {
    let counts = logs.index(writer)@[checkpoint]->Checkpoint_counts;
    forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) && other != writer ==> {
            ||| logs.index(other).is_sealed() && count(counts, other) == logs.index(other)@.len()
            ||| count(logs.index(other)@[0]->Checkpoint_counts, writer) > checkpoint
        }
}

/// Whether the writer had exclusive access at its latest checkpoint before the index of its log.
pub open spec fn follows_exclusive_checkpoint(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    let checkpoint = last_checkpoint(logs.index(writer)@.take(index));
    checkpoint >= 0 && is_exclusive_checkpoint(logs, writer, checkpoint)
}

/// Whether the event is no write or read under a writer policy whose epoch is later than the number.
pub open spec fn is_at_or_before_epoch(event: WriterEvent, epoch: nat) -> bool {
    match event {
        WriterEvent::Write(write) => write.policy_epoch <= epoch,
        WriterEvent::Read(read) => read.policy_epoch <= epoch,
        _ => true,
    }
}

/// Whether each checkpoint of a log that began after a checkpoint of another log counts every read that follows that checkpoint.
pub open spec fn later_logs_count_reads(logs: WriterEventLogs) -> bool {
    forall|
        reader: MemoryWriterIdentifier,
        index: int,
        writer: MemoryWriterIdentifier,
        checkpoint: int,
    | #[trigger]
        has_event_at(logs, reader, index) && #[trigger] is_checkpoint_at(logs, writer, checkpoint)
            && writer != reader && logs.index(reader)@[index] is Read && count(
            logs.index(writer)@[0]->Checkpoint_counts,
            reader,
        ) > last_checkpoint(logs.index(reader)@.take(index)) ==> checkpoint_count(
            logs.index(writer)@[checkpoint],
            reader,
        ) > index
}

/// Whether what each checkpoint counts, and its writer's earlier events, are under its policy epoch or earlier ones.
pub open spec fn checkpoints_follow_epochs(logs: WriterEventLogs) -> bool {
    forall|
        writer: MemoryWriterIdentifier,
        checkpoint: int,
        other: MemoryWriterIdentifier,
        index: int,
    | #[trigger]
        is_checkpoint_at(logs, writer, checkpoint) && #[trigger] has_event_at(logs, other, index)
            && (index < checkpoint_count(logs.index(writer)@[checkpoint], other) || (other == writer
            && index < checkpoint)) ==> is_at_or_before_epoch(
            logs.index(other)@[index],
            logs.index(writer)@[checkpoint]->Checkpoint_policy_epoch,
        )
}

/// Whether each checkpoint counts of another log events through that log's latest exclusive run, or all of it sealed when not its log's first.
pub open spec fn checkpoints_count_sealed_logs_or_exclusive_runs(logs: WriterEventLogs) -> bool {
    forall|writer: MemoryWriterIdentifier, checkpoint: int, other: MemoryWriterIdentifier|
        is_checkpoint_at(logs, writer, checkpoint) && other != writer
            && #[trigger] checkpoint_count(logs.index(writer)@[checkpoint], other) > 0 ==> {
            let counted = checkpoint_count(logs.index(writer)@[checkpoint], other);
            ||| checkpoint > 0 && logs.index(other).is_sealed() && counted == logs.index(
                other,
            )@.len()
            ||| follows_exclusive_checkpoint(logs, other, counted as int)
        }
}

/// Whether every log begins with a checkpoint, checkpoints count only events in the logs, and a rank orders all the events.
pub open spec fn logs_are_consistent(logs: WriterEventLogs) -> bool {
    &&& forall|writer: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(writer) ==> is_checkpoint_at(logs, writer, 0)
    &&& later_logs_count_reads(logs)
    &&& checkpoints_follow_epochs(logs)
    &&& checkpoints_count_sealed_logs_or_exclusive_runs(logs)
    &&& forall|writer: MemoryWriterIdentifier, index: int, other: MemoryWriterIdentifier|
        logs.contains_key(writer) && 0 <= index < logs.index(writer)@.len()
            && #[trigger] checkpoint_count(logs.index(writer)@[index], other) > 0
            ==> logs.contains_key(other) && checkpoint_count(logs.index(writer)@[index], other)
            <= logs.index(other)@.len()
    &&& exists|rank: spec_fn(MemoryWriterIdentifier, int) -> int, bound: int| #[trigger]
        is_ranked(logs, rank, bound)
}

/// Whether a write event of the logs fixes the byte to the value.
pub open spec fn is_written(
    logs: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
) -> bool {
    exists|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write && fixed_value(
            logs,
            writer,
            index,
            allocation,
            position,
        ) == Some(value)
}

/// The value that a write or a read of the byte through a coherent attachment wrote or read, none for any other event.
pub open spec fn accessed_value(
    event: WriterEvent,
    allocation: MemoryAllocation,
    position: nat,
) -> Option<u8> {
    let (accessed, is_access) = match event {
        WriterEvent::Write(write) => (write, true),
        WriterEvent::Read(read) => (read, true),
        _ => (arbitrary(), false),
    };
    if is_access && accessed.attachment.allocation == allocation.identifier && accessed.position
        == position && accessed.policy_epoch == allocation.policy_epoch
        && accessed.attachment.coherence is Coherent {
        Some(accessed.value)
    } else {
        None
    }
}

/// The value the event at the index of the writer's log fixes the byte to: a coherent write of it, or a coherent read of it made with exclusive access.
pub open spec fn fixed_value(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
    allocation: MemoryAllocation,
    position: nat,
) -> Option<u8> {
    if logs.index(writer)@[index] is Read && !follows_exclusive_checkpoint(logs, writer, index) {
        None
    } else {
        accessed_value(logs.index(writer)@[index], allocation, position)
    }
}

/// The value of the latest coherent write or read of the byte since the latest checkpoint, if there is one.
pub open spec fn last_fixed_value(
    events: Seq<WriterEvent>,
    allocation: MemoryAllocation,
    position: nat,
) -> Option<u8>
    decreases events.len(),
{
    if events.len() == 0 || events.last() is Checkpoint {
        None
    } else if accessed_value(events.last(), allocation, position) is Some {
        accessed_value(events.last(), allocation, position)
    } else {
        last_fixed_value(events.drop_last(), allocation, position)
    }
}

/// Whether the event at the index of the writer's log fixes the byte, under the byte's epoch.
pub open spec fn fixes_byte(
    logs: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    &&& logs.contains_key(writer)
    &&& 0 <= index < logs.index(writer)@.len()
    &&& fixed_value(logs, writer, index, allocation, position) is Some
}

/// Whether the event at the index of the writer's log happened before the event at the later index of the other log.
pub open spec fn happens_before(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
    other: MemoryWriterIdentifier,
    later: int,
) -> bool {
    ||| writer == other && index < later
    ||| exists|checkpoint: int|
        0 <= checkpoint < later && #[trigger] checkpoint_count(
            logs.index(other)@[checkpoint],
            writer,
        ) > index
}

/// How many events of each log the writer's next event follows: what its latest checkpoint counts, and its own events.
pub open spec fn followed(
    log: WriterEventLog,
    writer: MemoryWriterIdentifier,
) -> WriterEventCounts {
    log.counts().insert(writer, log@.len())
}

/// Whether an event that fixes the byte, happened after this one, and that the reader follows, replaces it.
pub open spec fn is_replaced(
    logs: WriterEventLogs,
    followed: WriterEventCounts,
    allocation: MemoryAllocation,
    position: nat,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    exists|other: MemoryWriterIdentifier, later: int| #[trigger]
        fixes_byte(logs, allocation, position, other, later) && happens_before(
            logs,
            writer,
            index,
            other,
            later,
        ) && later < count(followed, other)
}

/// Whether a reader that follows the counts may read the value: fixed by an event nothing replaced, or had at first if it follows no fixing event.
pub open spec fn is_possible_value(
    logs: WriterEventLogs,
    followed: WriterEventCounts,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
) -> bool {
    ||| exists|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(logs, allocation, position, writer, index) && fixed_value(
            logs,
            writer,
            index,
            allocation,
            position,
        ) == Some(value) && !is_replaced(logs, followed, allocation, position, writer, index)
    ||| allocation.policy_starting_values.index(position).contains(value) && forall|
        writer: MemoryWriterIdentifier,
        index: int,
    | #[trigger]
        fixes_byte(logs, allocation, position, writer, index) ==> index >= count(followed, writer)
}

/// Whether each read that fixes the byte has a value the byte had at first, or the value of a write to it.
pub open spec fn reads_are_justified(
    logs: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(logs, allocation, position, writer, index) && logs.index(writer)@[index] is Read
            ==> {
            let read = logs.index(writer)@[index]->Read_0;
            allocation.policy_starting_values.index(position).contains(read.value) || is_written(
                logs,
                allocation,
                position,
                read.value,
            )
        }
}

/// Whether the logs are consistent and the policy allows each of their writes made under the epoch.
pub open spec fn logs_keep_policy(
    logs: WriterEventLogs,
    allows: spec_fn(ByteValue) -> bool,
    epoch: nat,
) -> bool {
    &&& logs_are_consistent(logs)
    &&& forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write ==> {
            let write = logs.index(writer)@[index]->Write_0;
            write.policy_epoch == epoch ==> allows(write)
        }
}

/// Whether one of the writes in the logs made under the epoch was made through non-coherent bytes.
pub open spec fn has_non_coherent_write(logs: WriterEventLogs, epoch: nat) -> bool {
    exists|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write && {
            let write = logs.index(writer)@[index]->Write_0;
            write.policy_epoch == epoch && write.attachment.coherence is NonCoherent
        }
}

/// Whether every write in the logs, under any epoch, was made through coherent bytes.
pub open spec fn has_only_coherent_writes(logs: WriterEventLogs) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) && logs.index(writer)@[index] is Write ==> logs.index(
            writer,
        )@[index]->Write_0.attachment.coherence is Coherent
}

/// Whether the logs keep the policy, extend what the reader knows, and allow the value or have a non-coherent write under its epoch.
pub open spec fn logs_allow_read(
    logs: WriterEventLogs,
    policy: spec_fn(ByteValue) -> bool,
    reader: MemoryWriterIdentifier,
    reader_log: WriterEventLog,
    known: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
) -> bool {
    &&& logs_keep_policy(logs, policy, allocation.policy_epoch)
    &&& logs.contains_key(reader) && logs.index(reader) == reader_log
    &&& logs_extend(logs, known)
    &&& has_non_coherent_write(logs, allocation.policy_epoch) || (reads_are_justified(
        logs,
        allocation,
        position,
    ) && is_possible_value(logs, followed(reader_log, reader), allocation, position, value))
}

/// Whether the longer events are the events with only checkpoints and a seal added after them.
pub open spec fn adds_only_checkpoints(events: Seq<WriterEvent>, longer: Seq<WriterEvent>) -> bool {
    &&& events.len() <= longer.len()
    &&& longer.take(events.len() as int) == events
    &&& forall|index: int|
        events.len() <= index < longer.len() ==> #[trigger] longer[index] is Checkpoint
            || longer[index] is Seal
}

/// Whether the later logs have every log of the earlier ones with only checkpoints and a seal added, and new logs with only those.
pub open spec fn adds_only_checkpoints_to_logs(
    before: WriterEventLogs,
    after: WriterEventLogs,
) -> bool {
    &&& forall|writer: MemoryWriterIdentifier| #[trigger]
        before.contains_key(writer) ==> after.contains_key(writer) && adds_only_checkpoints(
            before.index(writer)@,
            after.index(writer)@,
        )
    &&& forall|writer: MemoryWriterIdentifier| #[trigger]
        after.contains_key(writer) && !before.contains_key(writer) ==> adds_only_checkpoints(
            Seq::empty(),
            after.index(writer)@,
        )
}

/// A representation of a single byte value that was written or read at some point in time.
pub ghost struct ByteValue {
    /// The allocation's policy epoch when the value was written or read.
    pub policy_epoch: nat,
    pub position: nat,
    pub value: u8,
    /// The attachment that the value was written or read through.
    pub attachment: AllocationAttachment,
    /// The identity of the memory writer that wrote or read the value.
    pub memory_writer: MemoryWriterLoc,
}

} // verus!
