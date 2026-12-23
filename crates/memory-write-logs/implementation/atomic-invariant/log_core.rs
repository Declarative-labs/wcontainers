// The kept write-log model of one allocation: the proven primitive with every open log's own events beside it, the log
// that stands for the memory writers with no log of their own, and the steps on it. Nothing here knows who a writer is;
// `allocation_logs.rs` asks the evidence and calls these steps.
use vstd::prelude::*;
use vstd::resource::map::GhostPersistentPointsTo;
use vstd::resource::Loc;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::writer_policy::*;

use crate::memory_allocation::*;

verus! {

/// The allocation with its writer policy, on which every holder of a fraction of its ownership agrees.
pub(crate) type PolicyData = MemoryAllocation;

/// The logs with one more event at the end of the writer's log.
pub(crate) open spec fn with_logged_event(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> WriterEventLogs {
    logs.insert(writer, WriterEventLog(logs.index(writer)@.push(event)))
}

/// Whether each write event of the later logs is the event at the same place in the earlier ones.
pub(crate) open spec fn adds_no_write(before: WriterEventLogs, after: WriterEventLogs) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(after, writer, index) && after.index(writer)@[index] is Write ==> has_event_at(
            before,
            writer,
            index,
        ) && before.index(writer)@[index] == after.index(writer)@[index]
}

/// Shows that checkpoints and a seal added twice are checkpoints and a seal added.
pub(crate) proof fn lemma_adds_only_checkpoints_twice(
    events: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
    longest: Seq<WriterEvent>,
)
    requires
        adds_only_checkpoints(events, longer),
        adds_only_checkpoints(longer, longest),
    ensures
        adds_only_checkpoints(events, longest),
{
    assert(longest.take(events.len() as int) =~= longer.take(events.len() as int)) by {
        assert forall|index: int| 0 <= index < events.len() implies longest.take(
            events.len() as int,
        )[index] == longer.take(events.len() as int)[index] by {
            assert(longest.take(longer.len() as int)[index] == longer[index]);
        }
    }
    assert forall|index: int|
        events.len() <= index < longest.len() implies #[trigger] longest[index] is Checkpoint
        || longest[index] is Seal by {
        if index < longer.len() {
            assert(longest.take(longer.len() as int)[index] == longer[index]);
        }
    }
}

/// Shows that one more checkpoint or seal in a writer's log adds only checkpoints and a seal to the logs.
pub(crate) proof fn lemma_with_checkpoint(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
)
    requires
        logs.contains_key(writer),
        event is Checkpoint || event is Seal,
    ensures
        adds_only_checkpoints_to_logs(logs, with_logged_event(logs, writer, event)),
{
    let after = with_logged_event(logs, writer, event);
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) implies after.contains_key(other) && adds_only_checkpoints(
        logs.index(other)@,
        after.index(other)@,
    ) by {
        let events = logs.index(other)@;
        if other == writer {
            assert(events.push(event).take(events.len() as int) =~= events);
        } else {
            assert(events.take(events.len() as int) =~= events);
        }
    }
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        after.contains_key(other) && !logs.contains_key(other) implies adds_only_checkpoints(
        Seq::empty(),
        after.index(other)@,
    ) by {
        assert(other == writer);
    }
}

/// Shows that logs with only checkpoints and a seal added twice have only checkpoints and a seal added.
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
    assert forall|writer: MemoryWriterIdentifier| #[trigger]
        after.contains_key(writer) && !before.contains_key(writer) implies adds_only_checkpoints(
        Seq::empty(),
        after.index(writer)@,
    ) by {
        if middle.contains_key(writer) {
            lemma_adds_only_checkpoints_twice(
                Seq::empty(),
                middle.index(writer)@,
                after.index(writer)@,
            );
        }
    }
}

/// Shows that logs with nothing added have only checkpoints added.
pub(crate) proof fn lemma_adds_nothing(logs: WriterEventLogs)
    ensures
        adds_only_checkpoints_to_logs(logs, logs),
        adds_no_write(logs, logs),
{
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) implies adds_only_checkpoints(
        logs.index(other)@,
        logs.index(other)@,
    ) by {
        assert(logs.index(other)@.take(logs.index(other)@.len() as int) =~= logs.index(other)@);
    }
}

/// Whether every event of the logs is under the epoch or an earlier one.
pub(crate) open spec fn events_are_at_or_before(logs: WriterEventLogs, epoch: nat) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, writer, index) ==> is_at_or_before_epoch(
            logs.index(writer)@[index],
            epoch,
        )
}

/// Whether the read at the index of the writer's log comes after the latest checkpoint of the log that is exempt.
pub(crate) open spec fn is_exempt(
    exempt: Option<(MemoryWriterIdentifier, int)>,
    writer: MemoryWriterIdentifier,
    index: int,
) -> bool {
    exempt is Some && exempt->Some_0.0 == writer && index > exempt->Some_0.1
}

/// Whether each read that fixes the byte has a value the byte had at first, or the value of a write to it, but for exempt reads.
pub(crate) open spec fn reads_are_justified_but_for(
    logs: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
    exempt: Option<(MemoryWriterIdentifier, int)>,
) -> bool {
    forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
        fixes_byte(logs, allocation, position, writer, index) && logs.index(writer)@[index] is Read
            && !is_exempt(exempt, writer, index) ==> {
            let read = logs.index(writer)@[index]->Read_0;
            allocation.policy_starting_values.index(position).contains(read.value) || is_written(
                logs,
                allocation,
                position,
                read.value,
            )
        }
}

/// Whether each read made with exclusive access that fixes a byte under the data's epoch is justified, but for exempt reads.
pub(crate) open spec fn exclusive_reads_are_justified(
    logs: WriterEventLogs,
    data: PolicyData,
    exempt: Option<(MemoryWriterIdentifier, int)>,
) -> bool {
    forall|position: nat| #[trigger] reads_are_justified_but_for(logs, data, position, exempt)
}

/// The checkpoint a log begins with by itself: after the counted events.
pub(crate) open spec fn begin_of_log(counts: WriterEventCounts, epoch: nat) -> WriterEvent {
    WriterEvent::Checkpoint { counts, policy_epoch: epoch }
}

/// The checkpoint after every event of every log.
pub(crate) open spec fn after_every_event(logs: WriterEventLogs, epoch: nat) -> WriterEvent {
    WriterEvent::Checkpoint { counts: lengths(logs), policy_epoch: epoch }
}

/// The checkpoint that counts what the log's latest checkpoint counted.
pub(crate) open spec fn after_latest_checkpoint(log: WriterEventLog, epoch: nat) -> WriterEvent {
    WriterEvent::Checkpoint { counts: log.counts(), policy_epoch: epoch }
}

/// Whether each checkpoint the later logs add outside the exempt logs is not exclusive and grows a count only in the own log, to a known seal.
#[verifier::opaque]
pub(crate) open spec fn adds_counted_checkpoints(
    before: WriterEventLogs,
    after: WriterEventLogs,
    exempt: Set<MemoryWriterIdentifier>,
    own: MemoryWriterIdentifier,
    known: WriterEventLogs,
) -> bool {
    forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, log, checkpoint) && !has_event_at(before, log, checkpoint)
            && !exempt.contains(log) ==> {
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

/// Whether every checkpoint of the later logs was in the earlier ones.
pub(crate) open spec fn adds_no_checkpoint(before: WriterEventLogs, after: WriterEventLogs) -> bool {
    forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, log, checkpoint) ==> has_event_at(before, log, checkpoint)
}

/// Shows that a checkpoint that is not exclusive stays so while every log only grows.
pub(crate) proof fn lemma_not_exclusive_stays(
    logs: WriterEventLogs,
    longer: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    checkpoint: int,
)
    requires
        logs_are_consistent(logs),
        adds_only_checkpoints_to_logs(logs, longer),
        is_checkpoint_at(logs, writer, checkpoint),
        !is_exclusive_checkpoint(logs, writer, checkpoint),
    ensures
        is_checkpoint_at(longer, writer, checkpoint),
        longer.index(writer)@[checkpoint] == logs.index(writer)@[checkpoint],
        !is_exclusive_checkpoint(longer, writer, checkpoint),
{
    // Another log that kept the checkpoint from being exclusive keeps it so: its first checkpoint is the same, and it is open or longer than counted.
    let counts = logs.index(writer)@[checkpoint]->Checkpoint_counts;
    let other = choose|other: MemoryWriterIdentifier|
        !({
            logs.contains_key(other) && other != writer ==> {
                ||| logs.index(other).is_sealed() && count(counts, other) == logs.index(other)@.len()
                ||| count(logs.index(other)@[0]->Checkpoint_counts, writer) > checkpoint
            }
        });
    let events = logs.index(writer)@;
    assert(longer.contains_key(writer));
    assert(longer.index(writer)@.take(events.len() as int) == events);
    assert(longer.index(writer)@[checkpoint] == longer.index(writer)@.take(
        events.len() as int,
    )[checkpoint]);
    assert(logs.contains_key(other) && other != writer);
    assert(longer.contains_key(other));
    let others = logs.index(other)@;
    let longest = longer.index(other)@;
    assert(is_checkpoint_at(logs, other, 0));
    assert(longest.take(others.len() as int) == others);
    assert(longest[0] == longest.take(others.len() as int)[0]);
    if count(counts, other) > 0 {
        assert(checkpoint_count(events[checkpoint], other) > 0);
    }
    if longer.index(other).is_sealed() && count(counts, other) == longest.len() {
        if longest.len() == others.len() {
            assert(longest =~= others);
        }
    }
}

/// Shows that logs that add no checkpoint follow the counting rule.
pub(crate) proof fn lemma_counted_checkpoints_none(
    logs: WriterEventLogs,
    after: WriterEventLogs,
    exempt: Set<MemoryWriterIdentifier>,
    own: MemoryWriterIdentifier,
    known: WriterEventLogs,
)
    requires
        adds_no_checkpoint(logs, after),
    ensures
        adds_counted_checkpoints(logs, after, exempt, own, known),
{
    reveal(adds_counted_checkpoints);
}

/// Shows that checkpoints added in two steps, each as the counting rule says, are added as it says.
pub(crate) proof fn lemma_counted_checkpoints_twice(
    logs: WriterEventLogs,
    middle: WriterEventLogs,
    after: WriterEventLogs,
    exempt: Set<MemoryWriterIdentifier>,
    own: MemoryWriterIdentifier,
    known: WriterEventLogs,
)
    requires
        adds_counted_checkpoints(logs, middle, exempt, own, known),
        adds_counted_checkpoints(middle, after, exempt, own, known),
        logs_are_consistent(middle),
        adds_only_checkpoints_to_logs(logs, middle),
        adds_only_checkpoints_to_logs(middle, after),
    ensures
        adds_counted_checkpoints(logs, after, exempt, own, known),
{
    reveal(adds_counted_checkpoints);
    assert forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, log, checkpoint) && !has_event_at(logs, log, checkpoint)
            && !exempt.contains(log) implies {
        &&& !is_exclusive_checkpoint(after, log, checkpoint)
        &&& forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(after.index(log)@[checkpoint], other) > count(
                WriterEventLog(after.index(log)@.take(checkpoint)).counts(),
                other,
            ) && checkpoint > 0 ==> log == own && known.contains_key(other) && checkpoint_count(
                after.index(log)@[checkpoint],
                other,
            ) == known.index(other)@.len()
    } by {
        if has_event_at(middle, log, checkpoint) {
            let events = middle.index(log)@;
            let longer = after.index(log)@;
            assert(longer.take(events.len() as int) == events);
            assert(longer[checkpoint] == longer.take(events.len() as int)[checkpoint]);
            assert(longer.take(checkpoint) =~= events.take(checkpoint));
            assert(is_checkpoint_at(middle, log, checkpoint));
            lemma_not_exclusive_stays(middle, after, log, checkpoint);
        }
    }
}

/// Shows that the counting rule with fewer exempt logs or less known holds with more of either, and for any own log when nothing is known.
pub(crate) proof fn lemma_counted_checkpoints_weaken(
    logs: WriterEventLogs,
    after: WriterEventLogs,
    exempt: Set<MemoryWriterIdentifier>,
    wider: Set<MemoryWriterIdentifier>,
    own: MemoryWriterIdentifier,
    other_own: MemoryWriterIdentifier,
    known: WriterEventLogs,
    more: WriterEventLogs,
)
    requires
        adds_counted_checkpoints(logs, after, exempt, own, known),
        exempt.subset_of(wider),
        known == WriterEventLogs::empty() || own == other_own,
        forall|other: MemoryWriterIdentifier| #[trigger]
            known.contains_key(other) ==> more.contains_key(other) && more.index(other)
                == known.index(other),
    ensures
        adds_counted_checkpoints(logs, after, wider, other_own, more),
{
    reveal(adds_counted_checkpoints);
}

/// Shows that an exempt log whose only added checkpoint is a first one that is not exclusive need not be exempt.
pub(crate) proof fn lemma_counted_checkpoints_discharge(
    logs: WriterEventLogs,
    after: WriterEventLogs,
    exempt: Set<MemoryWriterIdentifier>,
    log: MemoryWriterIdentifier,
    own: MemoryWriterIdentifier,
    known: WriterEventLogs,
)
    requires
        adds_counted_checkpoints(logs, after, exempt, own, known),
        forall|checkpoint: int| #[trigger]
            is_checkpoint_at(after, log, checkpoint) && !has_event_at(logs, log, checkpoint)
                ==> checkpoint == 0 && !is_exclusive_checkpoint(after, log, 0),
    ensures
        adds_counted_checkpoints(logs, after, exempt.remove(log), own, known),
{
    reveal(adds_counted_checkpoints);
    assert forall|other: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, other, checkpoint) && !has_event_at(logs, other, checkpoint)
            && !exempt.remove(log).contains(other) && other == log implies checkpoint == 0 by {}
}

/// Shows that one more checkpoint that is not exclusive and grows no count, but the own log's to a known log's length, follows the counting rule.
pub(crate) proof fn lemma_counted_append(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
    exempt: Set<MemoryWriterIdentifier>,
    own: MemoryWriterIdentifier,
    known: WriterEventLogs,
)
    requires
        event is Checkpoint,
        !exempt.contains(writer) ==> !is_exclusive_checkpoint(
            appended(logs, writer, event),
            writer,
            if logs.contains_key(writer) {
                logs.index(writer)@.len() as int
            } else {
                0
            },
        ),
        !exempt.contains(writer) && logs.contains_key(writer) && logs.index(writer)@.len() > 0
            ==> forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > count(logs.index(writer).counts(), other) ==> writer
                == own && known.contains_key(other) && checkpoint_count(event, other) == known.index(
                other,
            )@.len(),
    ensures
        adds_counted_checkpoints(logs, appended(logs, writer, event), exempt, own, known),
{
    reveal(adds_counted_checkpoints);
    let after = appended(logs, writer, event);
    let before_events = if logs.contains_key(writer) {
        logs.index(writer)@
    } else {
        Seq::<WriterEvent>::empty()
    };
    assert(after.index(writer)@ == before_events.push(event));
    assert(after.index(writer)@.take(before_events.len() as int) =~= before_events);
    assert forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, log, checkpoint) && !has_event_at(logs, log, checkpoint)
            && !exempt.contains(log) implies log == writer && checkpoint == before_events.len() by {
        if log != writer {
            assert(after.index(log) == logs.index(log));
        }
    }
}

/// Shows that logs with only seals added after earlier ones add no checkpoint.
pub(crate) proof fn lemma_no_checkpoint_twice(
    logs: WriterEventLogs,
    middle: WriterEventLogs,
    after: WriterEventLogs,
)
    requires
        adds_no_checkpoint(logs, middle),
        adds_no_checkpoint(middle, after),
        adds_only_checkpoints_to_logs(middle, after),
    ensures
        adds_no_checkpoint(logs, after),
{
    assert forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
        is_checkpoint_at(after, log, checkpoint) implies has_event_at(logs, log, checkpoint) by {
        let events = middle.index(log)@;
        let longer = after.index(log)@;
        assert(has_event_at(middle, log, checkpoint));
        assert(longer.take(events.len() as int) == events);
        assert(longer[checkpoint] == longer.take(events.len() as int)[checkpoint]);
        assert(is_checkpoint_at(middle, log, checkpoint));
    }
}

/// Shows that a new log, begun beside an open participant or with exclusive access, adds only what the counting rule allows.
pub(crate) proof fn lemma_new_log_counted(
    at_first: WriterEventLogs,
    middle: WriterEventLogs,
    after: WriterEventLogs,
    participant: Option<MemoryWriterIdentifier>,
    began: bool,
    writer: MemoryWriterIdentifier,
    exclusive: bool,
    epoch: nat,
)
    requires
        logs_are_consistent(middle),
        adds_only_checkpoints_to_logs(at_first, middle),
        adds_only_checkpoints_to_logs(middle, after),
        adds_counted_checkpoints(
            at_first,
            middle,
            if began {
                set![participant->Some_0]
            } else {
                Set::empty()
            },
            identifier_of_no_writer(),
            Map::empty(),
        ),
        !middle.contains_key(writer),
        after == middle.insert(writer, after.index(writer)),
        !(exclusive && participant is None) ==> {
            &&& participant is Some
            &&& middle.contains_key(participant->Some_0)
            &&& !middle.index(participant->Some_0).is_sealed()
            &&& after.index(writer)@ == seq![
                begin_of_log(participant_counts(middle, participant, 0), epoch),
            ]
        },
        began ==> participant is Some && !at_first.contains_key(participant->Some_0)
            && middle.index(participant->Some_0)@.len() == 1,
    ensures
        adds_counted_checkpoints(
            at_first,
            after,
            if exclusive {
                set![writer]
            } else {
                Set::empty()
            },
            writer,
            Map::empty(),
        ),
{
    reveal(adds_counted_checkpoints);
    let exempt = if exclusive {
        set![writer]
    } else {
        Set::<MemoryWriterIdentifier>::empty()
    };
    let new_participant = if began {
        set![participant->Some_0]
    } else {
        Set::<MemoryWriterIdentifier>::empty()
    };
    lemma_counted_checkpoints_weaken(
        at_first,
        middle,
        new_participant,
        new_participant.union(exempt),
        identifier_of_no_writer(),
        writer,
        Map::empty(),
        Map::empty(),
    );
    if exclusive && participant is None {
        assert forall|log: MemoryWriterIdentifier, checkpoint: int| #[trigger]
            is_checkpoint_at(after, log, checkpoint) && !has_event_at(middle, log, checkpoint)
                && !new_participant.union(exempt).contains(log) implies false by {
            assert(after.index(log) == middle.index(log));
        }
    } else {
        let first = begin_of_log(participant_counts(middle, participant, 0), epoch);
        let other = participant->Some_0;
        assert(after == appended(middle, writer, first)) by {
            assert(seq![first] =~= Seq::<WriterEvent>::empty().push(first));
        }
        if !exclusive {
            // The participant is open and began before the new log, which it counts none of.
            assert(is_checkpoint_at(middle, other, 0));
            assert(count(middle.index(other)@[0]->Checkpoint_counts, writer) == 0) by {
                if checkpoint_count(middle.index(other)@[0], writer) > 0 {
                }
            }
            assert(!is_exclusive_checkpoint(after, writer, 0)) by {
                assert(after.contains_key(other) && other != writer);
                assert(after.index(other) == middle.index(other));
            }
        }
        lemma_counted_append(middle, writer, first, new_participant.union(exempt), writer, Map::empty());
    }
    lemma_counted_checkpoints_twice(
        at_first,
        middle,
        after,
        new_participant.union(exempt),
        writer,
        Map::empty(),
    );
    if began {
        // A participant that began here has only its first checkpoint, beside the new log, which counts none of it.
        let other = participant->Some_0;
        let first = begin_of_log(participant_counts(middle, participant, 0), epoch);
        assert(count(participant_counts(middle, participant, 0), other) == 0);
        assert(!is_exclusive_checkpoint(after, other, 0)) by {
            assert(after.contains_key(writer) && writer != other);
            assert(after.index(writer)@ == seq![first]);
            assert(after.index(writer)@[0] == first);
            assert(after.index(writer)@.last() == first);
        }
        assert forall|checkpoint: int| #[trigger]
            is_checkpoint_at(after, other, checkpoint) && !has_event_at(at_first, other, checkpoint)
                implies checkpoint == 0 && !is_exclusive_checkpoint(after, other, 0) by {
            assert(after.index(other) == middle.index(other));
        }
        lemma_counted_checkpoints_discharge(
            at_first,
            after,
            new_participant.union(exempt),
            other,
            writer,
            Map::empty(),
        );
        assert(new_participant.union(exempt).remove(other) =~= exempt);
    } else {
        assert(new_participant.union(exempt) =~= exempt);
    }
}

/// Shows that a checkpoint made with exclusive access, after a participant it then seals began, adds what the counting rule allows.
pub(crate) proof fn lemma_exclusive_checkpoint_counted(
    at_first: WriterEventLogs,
    begun: WriterEventLogs,
    middle: WriterEventLogs,
    after: WriterEventLogs,
    log: MemoryWriterIdentifier,
    participant: Option<MemoryWriterIdentifier>,
    first: WriterEvent,
    event: WriterEvent,
)
    requires
        logs_are_consistent(at_first),
        logs_are_consistent(begun),
        logs_are_consistent(middle),
        adds_only_checkpoints_to_logs(at_first, begun),
        adds_only_checkpoints_to_logs(begun, middle),
        adds_only_checkpoints_to_logs(middle, after),
        participant is None ==> begun == at_first,
        participant is Some ==> {
            &&& participant != Some(log)
            &&& !at_first.contains_key(participant->Some_0)
            &&& first is Checkpoint
            &&& begun == appended(at_first, participant->Some_0, first)
        },
        adds_no_checkpoint(begun, middle),
        event is Checkpoint,
        middle.contains_key(log),
        after == appended(middle, log, event),
        at_first.contains_key(log),
        !after.index(log).is_sealed(),
    ensures
        adds_counted_checkpoints(at_first, after, set![log], log, Map::empty()),
{
    let wide = if participant is Some {
        set![log, participant->Some_0]
    } else {
        set![log]
    };
    if participant is Some {
        lemma_counted_append(at_first, participant->Some_0, first, wide, log, Map::empty());
    } else {
        lemma_counted_checkpoints_none(at_first, begun, wide, log, Map::empty());
    }
    lemma_counted_checkpoints_none(begun, middle, wide, log, Map::empty());
    lemma_counted_append(middle, log, event, wide, log, Map::empty());
    lemma_counted_checkpoints_twice(at_first, begun, middle, wide, log, Map::empty());
    lemma_adds_only_checkpoints_to_logs_twice(at_first, begun, middle);
    lemma_counted_checkpoints_twice(at_first, middle, after, wide, log, Map::empty());
    if participant is Some {
        // The participant's only checkpoint is its first, beside the memory writer's open log, which began before it.
        let other = participant->Some_0;
        assert(is_checkpoint_at(at_first, log, 0));
        assert(count(at_first.index(log)@[0]->Checkpoint_counts, other) == 0) by {
            if checkpoint_count(at_first.index(log)@[0], other) > 0 {
            }
        }
        let events = at_first.index(log)@;
        let longer = after.index(log)@;
        assert(middle.index(log)@.take(begun.index(log)@.len() as int) == begun.index(log)@);
        assert(begun.index(log) == at_first.index(log));
        assert(longer.take(middle.index(log)@.len() as int) == middle.index(log)@) by {
            assert(longer == middle.index(log)@.push(event));
        }
        assert(longer[0] == events[0]) by {
            assert(longer[0] == longer.take(middle.index(log)@.len() as int)[0]);
            assert(middle.index(log)@[0] == middle.index(log)@.take(events.len() as int)[0]);
        }
        assert(!is_exclusive_checkpoint(after, other, 0)) by {
            assert(after.contains_key(log) && log != other);
        }
        assert forall|checkpoint: int| #[trigger]
            is_checkpoint_at(after, other, checkpoint) && !has_event_at(at_first, other, checkpoint)
                implies checkpoint == 0 && !is_exclusive_checkpoint(after, other, 0) by {
            assert(after.index(other) == middle.index(other));
            assert(is_checkpoint_at(middle, other, checkpoint));
            assert(has_event_at(begun, other, checkpoint));
            assert(begun.index(other)@ == seq![first]) by {
                assert(begun.index(other)@ =~= seq![first]);
            }
        }
        lemma_counted_checkpoints_discharge(at_first, after, wide, other, log, Map::empty());
        assert(wide.remove(other) =~= set![log]);
    } else {
        assert(wide =~= set![log]);
    }
}

/// Shows that a log begun as the counting rule says, then given a checkpoint as it says, adds what it allows with what its memory writer knows.
pub(crate) proof fn lemma_counted_checkpoints_after_begin(
    logs: WriterEventLogs,
    begun: WriterEventLogs,
    after: WriterEventLogs,
    exempt: Set<MemoryWriterIdentifier>,
    step_exempt: Set<MemoryWriterIdentifier>,
    own: MemoryWriterIdentifier,
    known: WriterEventLogs,
    step_known: WriterEventLogs,
)
    requires
        adds_counted_checkpoints(logs, begun, exempt, own, Map::empty()),
        adds_counted_checkpoints(begun, after, step_exempt, own, step_known),
        step_exempt.subset_of(exempt),
        step_known == WriterEventLogs::empty() || step_known == known,
        logs_are_consistent(begun),
        adds_only_checkpoints_to_logs(logs, begun),
        adds_only_checkpoints_to_logs(begun, after),
    ensures
        adds_counted_checkpoints(logs, after, exempt, own, known),
{
    lemma_counted_checkpoints_weaken(logs, begun, exempt, exempt, own, own, Map::empty(), known);
    lemma_counted_checkpoints_weaken(begun, after, step_exempt, exempt, own, own, step_known, known);
    lemma_counted_checkpoints_twice(logs, begun, after, exempt, own, known);
}

/// The checkpoint that counts what the log's latest checkpoint counted, and each known sealed log in full.
pub(crate) open spec fn after_latest_and_known(
    log: WriterEventLog,
    known: WriterEventLogs,
    epoch: nat,
) -> WriterEvent {
    WriterEvent::Checkpoint {
        counts: log.counts().union_prefer_right(lengths(known)),
        policy_epoch: epoch,
    }
}

/// Whether no checkpoint counts any event of the writer's log.
pub(crate) open spec fn is_uncounted(logs: WriterEventLogs, writer: MemoryWriterIdentifier) -> bool {
    forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, other, index) ==> checkpoint_count(logs.index(other)@[index], writer) == 0
}

/// The most events of the writer's log, at most the bound, that end where its latest checkpoint had exclusive access, or none.
pub(crate) open spec fn exclusive_prefix(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    bound: int,
) -> nat
    decreases bound,
{
    if bound <= 0 {
        0
    } else if follows_exclusive_checkpoint(logs, writer, bound) {
        bound as nat
    } else {
        exclusive_prefix(logs, writer, bound - 1)
    }
}

/// Shows that the exclusive prefix is at most the bound, ends where an exclusive checkpoint is latest, and is the most such events.
pub(crate) proof fn lemma_exclusive_prefix(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    bound: int,
)
    ensures
        bound >= 0 ==> exclusive_prefix(logs, writer, bound) <= bound,
        exclusive_prefix(logs, writer, bound) > 0 ==> follows_exclusive_checkpoint(
            logs,
            writer,
            exclusive_prefix(logs, writer, bound) as int,
        ),
        forall|counted: int|
            0 < counted <= bound && #[trigger] follows_exclusive_checkpoint(logs, writer, counted)
                ==> counted <= exclusive_prefix(logs, writer, bound),
    decreases bound,
{
    if bound > 0 && !follows_exclusive_checkpoint(logs, writer, bound) {
        lemma_exclusive_prefix(logs, writer, bound - 1);
    }
}

/// Shows that the events up to any point past a checkpoint, with no checkpoint after it there, have it as their latest.
pub(crate) proof fn lemma_last_checkpoint_in_run(events: Seq<WriterEvent>, checkpoint: int, length: int)
    requires
        0 <= checkpoint < length <= events.len(),
        events[checkpoint] is Checkpoint,
        forall|index: int| checkpoint < index < length ==> !(#[trigger] events[index] is Checkpoint),
    ensures
        last_checkpoint(events.take(length)) == checkpoint,
    decreases length - checkpoint,
{
    let taken = events.take(length);
    assert(taken.drop_last() =~= events.take(length - 1));
    assert(taken.last() == events[length - 1]);
    if length - 1 > checkpoint {
        lemma_last_checkpoint_in_run(events, checkpoint, length - 1);
    }
}

/// Shows that the events through a read or write that follows an exclusive checkpoint still end where that checkpoint is latest.
pub(crate) proof fn lemma_access_keeps_following(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: int,
)
    requires
        has_event_at(logs, writer, index),
        !(logs.index(writer)@[index] is Checkpoint),
        follows_exclusive_checkpoint(logs, writer, index),
    ensures
        follows_exclusive_checkpoint(logs, writer, index + 1),
{
    let events = logs.index(writer)@;
    assert(events.take(index + 1).drop_last() =~= events.take(index));
    assert(events.take(index + 1).last() == events[index]);
}

/// What a log that begins beside others counts: each log up to where it last had exclusive access, the held one up to its checkpoint at the bound.
pub(crate) open spec fn participant_counts(
    logs: WriterEventLogs,
    held: Option<MemoryWriterIdentifier>,
    bound: int,
) -> WriterEventCounts {
    Map::new(
        logs.dom(),
        |writer: MemoryWriterIdentifier|
            exclusive_prefix(
                logs,
                writer,
                if held == Some(writer) {
                    bound
                } else {
                    logs.index(writer)@.len() as int
                },
            ),
    )
}

/// The log whose count the log standing for memory writers with no log stops at its latest checkpoint: the stale exclusive log.
pub(crate) open spec fn stale_log(
    exclusive: Option<MemoryWriterIdentifier>,
    stale: bool,
) -> Option<MemoryWriterIdentifier> {
    if stale {
        exclusive
    } else {
        None
    }
}

/// What the log standing for memory writers with no log counts when it begins.
pub(crate) open spec fn first_participant_counts(
    logs: WriterEventLogs,
    exclusive: Option<MemoryWriterIdentifier>,
    stale: bool,
) -> WriterEventCounts {
    participant_counts(
        logs,
        stale_log(exclusive, stale),
        last_checkpoint(logs.index(exclusive->Some_0)@),
    )
}

/// Shows that a new log may begin with what a log beside others counts, which stops the held log's checkpoint at the bound from having exclusive access.
pub(crate) proof fn lemma_participant_counts_may_begin(
    logs: WriterEventLogs,
    held: Option<MemoryWriterIdentifier>,
    bound: int,
    writer: MemoryWriterIdentifier,
    epoch: nat,
)
    requires
        logs_are_consistent(logs),
        !logs.contains_key(writer),
        events_are_at_or_before(logs, epoch),
        held is Some ==> is_checkpoint_at(logs, held->Some_0, bound),
        held is Some ==> forall|follower: MemoryWriterIdentifier, checkpoint: int|
            is_checkpoint_at(logs, follower, checkpoint) && follower != held->Some_0
                && #[trigger] checkpoint_count(logs.index(follower)@[checkpoint], held->Some_0) > 0
                && follows_exclusive_checkpoint(
                logs,
                held->Some_0,
                checkpoint_count(logs.index(follower)@[checkpoint], held->Some_0) as int,
            ) ==> checkpoint_count(logs.index(follower)@[checkpoint], held->Some_0) <= bound,
    ensures
        may_append(logs, writer, begin_of_log(participant_counts(logs, held, bound), epoch)),
        forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) ==> count(participant_counts(logs, held, bound), other)
                <= logs.index(other)@.len(),
        held is Some ==> count(participant_counts(logs, held, bound), held->Some_0) <= bound,
        held is Some ==> forall|index: int|
            bound < index <= logs.index(held->Some_0)@.len() ==> !#[trigger] follows_exclusive_checkpoint(
                appended(logs, writer, begin_of_log(participant_counts(logs, held, bound), epoch)),
                held->Some_0,
                index,
            ),
{
    let counts = participant_counts(logs, held, bound);
    let event = begin_of_log(counts, epoch);
    let after = appended(logs, writer, event);
    let limit = |other: MemoryWriterIdentifier|
        if held == Some(other) {
            bound
        } else {
            logs.index(other)@.len() as int
        };
    assert(Seq::<WriterEvent>::empty().push(event) =~= seq![event]);
    assert(after.index(writer)@ == seq![event]);
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) implies count(counts, other) == exclusive_prefix(
        logs,
        other,
        limit(other),
    ) && count(counts, other) <= limit(other) && limit(other) <= logs.index(other)@.len() && (
    count(counts, other) > 0 ==> follows_exclusive_checkpoint(
        logs,
        other,
        count(counts, other) as int,
    )) && forall|counted: int|
        0 < counted <= limit(other) && #[trigger] follows_exclusive_checkpoint(
            logs,
            other,
            counted,
        ) ==> counted <= count(counts, other) by {
        if held == Some(other) {
            assert(has_event_at(logs, other, bound));
        }
        lemma_exclusive_prefix(logs, other, limit(other));
    }
    // The counts name only events in the logs.
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        checkpoint_count(event, other) > 0 implies logs.contains_key(other) && checkpoint_count(
        event,
        other,
    ) <= logs.index(other)@.len() by {
        assert(counts.contains_key(other));
    }
    // The held log's checkpoint at the bound has a log begun before it that counts it no further.
    if held is Some {
        let other = held->Some_0;
        let events = logs.index(other)@;
        assert(count(counts, other) <= bound);
        assert forall|index: int|
            bound < index <= events.len() implies !#[trigger] follows_exclusive_checkpoint(
            after,
            other,
            index,
        ) by {
            assert(other != writer);
            assert(after.index(other) == logs.index(other));
            lemma_last_checkpoint_before(events, index);
            let before = last_checkpoint(events.take(index));
            if before < bound {
                assert(events[bound] is Checkpoint);
            }
            assert(after.contains_key(writer) && writer != other);
            assert(!after.index(writer).is_sealed());
            assert(after.index(writer)@[0] == event);
            assert(count(after.index(writer)@[0]->Checkpoint_counts, other) <= before);
        }
    }
    // Each read whose latest checkpoint the new log counts past is counted by it: an exclusive prefix ends at no read.
    assert(first_event(logs, writer, event) == event);
    assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, reader, index) && reader != writer && logs.index(reader)@[index] is Read
            && checkpoint_count(first_event(logs, writer, event), reader) > last_checkpoint(
            logs.index(reader)@.take(index),
        ) implies checkpoint_count(event, reader) > index by {
        let events = logs.index(reader)@;
        let counted = count(counts, reader) as int;
        let latest = last_checkpoint(events.take(index));
        assert(checkpoint_count(event, reader) == counted);
        lemma_last_checkpoint_before(events, index);
        assert(is_checkpoint_at(logs, reader, 0));
        if latest < 0 {
            assert(!(events[0] is Checkpoint));
        }
        if counted <= index {
            assert(counted > 0);
            assert(follows_exclusive_checkpoint(logs, reader, counted));
            lemma_last_checkpoint_in_run(events, latest, counted);
            lemma_last_checkpoint_in_run(events, latest, counted + 1);
            assert(follows_exclusive_checkpoint(logs, reader, counted + 1));
            if held == Some(reader) {
                assert(events[bound] is Checkpoint);
                if index > bound {
                    assert(bound <= latest);
                }
            }
            assert(counted + 1 <= limit(reader));
        }
    }
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, other, index) implies is_at_or_before_epoch(
        logs.index(other)@[index],
        event->Checkpoint_policy_epoch,
    ) by {}
    // Each count ends where an exclusive checkpoint is latest, which the new log keeps so.
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        checkpoint_count(event, other) > 0 && other != writer implies follows_exclusive_checkpoint(
        after,
        other,
        checkpoint_count(event, other) as int,
    ) by {
        assert(logs.contains_key(other));
        lemma_append_keeps_following_exclusive_checkpoint(
            logs,
            writer,
            event,
            other,
            checkpoint_count(event, other) as int,
        );
    }
    // Every count made before that ends where an exclusive checkpoint is latest is at most what the new log counts.
    assert forall|follower: MemoryWriterIdentifier, checkpoint: int, other: MemoryWriterIdentifier|
        is_checkpoint_at(logs, follower, checkpoint) && other != follower && #[trigger] checkpoint_count(
            logs.index(follower)@[checkpoint],
            other,
        ) > 0 && follows_exclusive_checkpoint(
            logs,
            other,
            checkpoint_count(logs.index(follower)@[checkpoint], other) as int,
        ) implies checkpoint_count(event, other) >= checkpoint_count(
        logs.index(follower)@[checkpoint],
        other,
    ) by {
        assert(has_event_at(logs, follower, checkpoint));
        assert(logs.contains_key(other) && checkpoint_count(
            logs.index(follower)@[checkpoint],
            other,
        ) <= logs.index(other)@.len());
    }
    assert(may_append(logs, writer, event));
}

/// Shows that a checkpoint that counts another log past one of that log's checkpoints is counted by it no further than that checkpoint.
pub(crate) proof fn lemma_counts_do_not_cross(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    checkpoint: int,
    other: MemoryWriterIdentifier,
    other_checkpoint: int,
)
    requires
        logs_are_consistent(logs),
        is_checkpoint_at(logs, writer, checkpoint),
        is_checkpoint_at(logs, other, other_checkpoint),
        checkpoint_count(logs.index(other)@[other_checkpoint], writer) > checkpoint,
    ensures
        checkpoint_count(logs.index(writer)@[checkpoint], other) <= other_checkpoint,
{
    let (rank, bound) = choose|rank: spec_fn(MemoryWriterIdentifier, int) -> int, bound: int|
        is_ranked(logs, rank, bound);
    assert(rank(writer, checkpoint) < rank(other, other_checkpoint));
    if checkpoint_count(logs.index(writer)@[checkpoint], other) > other_checkpoint {
        assert(rank(other, other_checkpoint) < rank(writer, checkpoint));
    }
}

/// Shows that the lengths have each log's length, and name only logs.
pub(crate) proof fn lemma_lengths(logs: WriterEventLogs)
    ensures
        lengths(logs).dom() == logs.dom(),
        forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) ==> lengths(logs).contains_key(other) && lengths(logs).index(
                other,
            ) == logs.index(other)@.len() && count(lengths(logs), other) == logs.index(
                other,
            )@.len(),
{
    assert(lengths(logs).dom() =~= logs.dom());
}

/// Shows that one more event that is no checkpoint of the log keeps whether the log's latest checkpoint was made with exclusive access.
pub(crate) proof fn lemma_append_keeps_latest_exclusive(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
    other: MemoryWriterIdentifier,
)
    requires
        logs_are_consistent(logs),
        may_append(logs, writer, event),
        logs.contains_key(other),
        !(other == writer && event is Checkpoint),
    ensures
        latest_is_exclusive(appended(logs, writer, event), other) ==> latest_is_exclusive(
            logs,
            other,
        ),
        logs.contains_key(writer) ==> latest_is_exclusive(appended(logs, writer, event), other)
            == latest_is_exclusive(logs, other),
{
    let after = appended(logs, writer, event);
    let events = logs.index(other)@;
    let length = events.len() as int;
    lemma_take_of_push(events, event, length);
    lemma_append_keeps_following_exclusive_checkpoint(logs, writer, event, other, length);
    if other == writer {
        let longer = after.index(other)@;
        assert(longer == events.push(event));
        lemma_take_of_push(longer, event, longer.len() as int);
        lemma_last_checkpoint(events, event);
        assert(longer.take(longer.len() as int) == longer);
        assert(last_checkpoint(longer) == last_checkpoint(events));
        if last_checkpoint(events) >= 0 {
            lemma_append_keeps_exclusive(logs, writer, event, other, last_checkpoint(events));
        }
    } else {
        assert(after.index(other) == logs.index(other));
    }
}

/// The kept write-log model of one allocation, with the events of each open log.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct LogCore {
    /// The write-log primitive that the write logs of the allocation are.
    pub(crate) tracked primitive: crate::KeptMemoryWriteLogs,
    /// The log of each writer whose log is open, kept here so that a log can end with no step of its memory writer.
    pub(crate) tracked open: Map<MemoryWriterIdentifier, crate::KeptWriterLog>,
    pub(crate) ghost data: PolicyData,
    /// The open log whose latest checkpoint was made with exclusive access, when there is one.
    pub(crate) ghost exclusive: Option<MemoryWriterIdentifier>,
    /// The open log that stands for the memory writers that have no log of their own, when there is one.
    pub(crate) ghost participant: Option<MemoryWriterIdentifier>,
    /// Whether the exclusive log has a read made since its latest checkpoint while its memory writer had no exclusive access.
    pub(crate) ghost stale: bool,
}

impl LogCore {
    /// Every writer's log, open or sealed, as it is right now.
    pub(crate) open spec fn logs(&self) -> WriterEventLogs {
        self.primitive.logs@
    }

    /// The identifiers of the logs that are open.
    pub(crate) open spec fn open_logs(&self) -> Set<MemoryWriterIdentifier> {
        self.open.dom()
    }

    /// The reads that need no justification: those after the latest checkpoint of an exclusive log with a stale read.
    pub(crate) open spec fn exempt(&self) -> Option<(MemoryWriterIdentifier, int)> {
        if self.stale && self.exclusive is Some {
            Some(
                (
                    self.exclusive->Some_0,
                    last_checkpoint(self.primitive.logs@.index(self.exclusive->Some_0)@),
                ),
            )
        } else {
            None
        }
    }

    /// What the model keeps true of the kept logs, but for the two statements about reads made with exclusive access.
    pub(crate) open spec fn is_well_formed_but_for_reads(&self) -> bool {
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(writer) ==> self.open.index(writer).log.is_log_in(
                self.primitive.logs,
            ) && self.open.index(writer).log.writer() == writer
                && self.primitive.logs@.contains_key(writer) && self.primitive.logs@.index(writer)
                == self.open.index(writer).log.contents() && !self.primitive.logs@.index(
                writer,
            ).is_sealed()
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.primitive.logs@.contains_key(writer) && !self.open.dom().contains(writer)
                ==> self.primitive.logs@.index(writer).is_sealed()
        &&& logs_are_consistent(self.primitive.logs@)
        &&& !self.primitive.logs@.contains_key(self.primitive.logs.next_writer())
    }

    /// Whether the exclusive log, when there is one, is the only open log and its latest checkpoint counts every other log sealed.
    pub(crate) open spec fn exclusive_is_kept(&self) -> bool {
        &&& self.stale ==> self.exclusive is Some
        &&& self.participant is Some ==> self.open.dom().contains(self.participant->Some_0)
            && self.exclusive is None
        &&& self.participant is Some ==> is_uncounted(self.primitive.logs@, self.participant->Some_0)
        &&& self.exclusive is Some ==> {
            let writer = self.exclusive->Some_0;
            let logs = self.primitive.logs@;
            &&& self.open.dom() == set![writer]
            &&& last_checkpoint(logs.index(writer)@) >= 0
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                logs.contains_key(other) && other != writer ==> logs.index(other).is_sealed()
                    && count(logs.index(writer).counts(), other) == logs.index(other)@.len()
        }
    }

    /// What the model keeps true of the kept logs, while the log standing for memory writers with no log may be missing.
    pub(crate) open spec fn is_kept_but_for_participant(&self) -> bool {
        &&& self.is_well_formed_but_for_reads()
        &&& events_are_at_or_before(self.primitive.logs@, self.data.policy_epoch)
        &&& logs_keep_policy(self.primitive.logs@, self.data.policy.allows, self.data.policy_epoch)
        &&& exclusive_reads_are_justified(self.primitive.logs@, self.data, self.exempt())
        &&& self.exclusive_is_kept()
    }

    /// Whether, when no log has exclusive access, the log standing for memory writers with no log is open and no other open log's checkpoint was exclusive.
    pub(crate) open spec fn participant_is_kept(&self) -> bool {
        self.exclusive is None && self.open.dom() != Set::<MemoryWriterIdentifier>::empty() ==> {
            &&& self.participant is Some
            &&& forall|writer: MemoryWriterIdentifier| #[trigger]
                self.open.dom().contains(writer) && writer != self.participant->Some_0
                    ==> !latest_is_exclusive(self.primitive.logs@, writer)
        }
    }

    /// What the model keeps true of the kept logs.
    pub(crate) open spec fn is_well_formed(&self) -> bool {
        &&& self.is_kept_but_for_participant()
        &&& self.participant_is_kept()
    }

    /// Makes the kept logs of a new allocation, with no log and the given policy.
    pub(crate) proof fn new(data: PolicyData) -> (tracked core: Self)
        ensures
            core.is_well_formed(),
            core.logs() == WriterEventLogs::empty(),
            core.open_logs() == Set::<MemoryWriterIdentifier>::empty(),
            core.data == data,
            core.exclusive is None,
            core.participant is None,
    {
        let tracked (logs, _) = TrackedMemoryWriteLogs::new();
        logs.lemma_is_consistent();
        let tracked made = LogCore {
            primitive: crate::KeptMemoryWriteLogs { logs },
            open: Map::tracked_empty(),
            data,
            exclusive: None,
            participant: None,
            stale: false,
        };
        assert(made.open.dom() =~= Set::<MemoryWriterIdentifier>::empty());
        assert(events_are_at_or_before(made.primitive.logs@, data.policy_epoch));
        assert forall|position: nat| #[trigger]
            reads_are_justified_but_for(made.primitive.logs@, data, position, None) by {}
        made
    }

    /// Adds an event that may be added to an open log, and says what the model keeps true by itself.
    proof fn append(tracked &mut self, writer: MemoryWriterIdentifier, event: WriterEvent)
        requires
            old(self).is_well_formed_but_for_reads(),
            old(self).open.dom().contains(writer),
            !(event is Seal),
            may_append(old(self).primitive.logs@, writer, event),
        ensures
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                event,
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            final(self).is_well_formed_but_for_reads(),
    {
        let tracked crate::KeptWriterLog { log: mut log } = self.open.tracked_remove(writer);
        log.append(&mut self.primitive.logs, event);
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
            && !self.primitive.logs@.index(other).is_sealed() by {
            if other != writer {
                assert(old(self).open.dom().contains(other));
                assert(self.open.index(other) == old(self).open.index(other));
            }
        }
    }

    /// Shows that one more event in an open log keeps the model, when a read made with exclusive access among them has a justified value.
    proof fn lemma_append_keeps_model(
        tracked &self,
        old_core: LogCore,
        writer: MemoryWriterIdentifier,
        event: WriterEvent,
    )
        requires
            old_core.is_kept_but_for_participant(),
            old_core.open.dom().contains(writer),
            may_append(old_core.primitive.logs@, writer, event),
            self.is_well_formed_but_for_reads(),
            self.primitive.logs@ == with_logged_event(old_core.primitive.logs@, writer, event),
            self.open.dom() == old_core.open.dom(),
            self.data == old_core.data,
            self.exclusive == old_core.exclusive,
            self.participant == old_core.participant,
            event is Write ==> event->Write_0.policy_epoch == self.data.policy_epoch && (
            self.data.policy.allows)(event->Write_0),
            event is Read ==> event->Read_0.policy_epoch == self.data.policy_epoch,
            event is Checkpoint ==> event->Checkpoint_policy_epoch == self.data.policy_epoch,
            !(event is Seal),
            // A read made with exclusive access that is not exempt has a justified value.
            event is Read && latest_is_exclusive(old_core.primitive.logs@, writer) && !is_exempt(
                self.exempt(),
                writer,
                old_core.primitive.logs@.index(writer)@.len() as int,
            ) ==> forall|position: nat|
                (#[trigger] accessed_value(event, self.data, position)) is Some
                    ==> self.data.policy_starting_values.index(position).contains(
                    event->Read_0.value,
                ) || is_written(old_core.primitive.logs@, self.data, position, event->Read_0.value),
            // Whatever was exempt stays exempt.
            forall|other: MemoryWriterIdentifier, index: int|
                is_exempt(old_core.exempt(), other, index) && has_event_at(
                    old_core.primitive.logs@,
                    other,
                    index,
                ) ==> #[trigger] is_exempt(self.exempt(), other, index),
            self.stale ==> self.exclusive is Some,
            event is Checkpoint ==> self.exclusive != Some(writer),
            self.participant is Some ==> checkpoint_count(event, self.participant->Some_0) == 0,
        ensures
            self.is_kept_but_for_participant(),
            old_core.participant_is_kept() && !(event is Checkpoint) ==> self.participant_is_kept(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old_core.open.dom().contains(other) && !(other == writer && event is Checkpoint)
                    ==> latest_is_exclusive(self.primitive.logs@, other) == latest_is_exclusive(
                    old_core.primitive.logs@,
                    other,
                ),
    {
        let logs = old_core.primitive.logs@;
        let after = self.primitive.logs@;
        assert(appended(logs, writer, event) == after);
        lemma_append_keeps_fixed(logs, writer, event);
        let length = logs.index(writer)@.len() as int;
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies is_at_or_before_epoch(
            after.index(other)@[index],
            self.data.policy_epoch,
        ) by {
            if has_event_at(logs, other, index) {
            } else {
                assert(other == writer && index == length);
            }
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) && after.index(other)@[index] is Write implies {
            let write = after.index(other)@[index]->Write_0;
            write.policy_epoch == self.data.policy_epoch ==> (self.data.policy.allows)(write)
        } by {
            if has_event_at(logs, other, index) {
            } else {
                assert(other == writer && index == length);
            }
        }
        // Nothing counts the log standing for memory writers with no log.
        if self.participant is Some {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(after, other, index) implies checkpoint_count(
                after.index(other)@[index],
                self.participant->Some_0,
            ) == 0 by {
                if !has_event_at(logs, other, index) {
                    assert(other == writer && index == length);
                }
            }
        }
        // The exclusive log keeps every other log sealed and counted, and its latest checkpoint.
        if self.exclusive is Some {
            let exclusive = self.exclusive->Some_0;
            assert(old_core.open.dom() == set![exclusive]);
            assert(writer == exclusive);
            lemma_last_checkpoint(logs.index(writer)@, event);
            assert(!(event is Checkpoint));
            assert(after.index(writer).counts() == logs.index(writer).counts());
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                after.contains_key(other) && other != exclusive implies after.index(
                other,
            ).is_sealed() && count(after.index(exclusive).counts(), other) == after.index(
                other,
            )@.len() by {
                assert(logs.contains_key(other));
            }
        }
        // Each read that fixes a byte now fixed it before, but for the new read.

        assert forall|position: nat| #[trigger]
            reads_are_justified_but_for(after, self.data, position, self.exempt()) by {
            assert(reads_are_justified_but_for(logs, self.data, position, old_core.exempt()));
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(after, self.data, position, other, index) && after.index(
                    other,
                )@[index] is Read && !is_exempt(self.exempt(), other, index) implies {
                let read = after.index(other)@[index]->Read_0;
                self.data.policy_starting_values.index(position).contains(read.value) || is_written(
                    after,
                    self.data,
                    position,
                    read.value,
                )
            } by {
                let read = after.index(other)@[index]->Read_0;
                if has_event_at(logs, other, index) {
                    assert(fixed_value(logs, other, index, self.data, position) == fixed_value(
                        after,
                        other,
                        index,
                        self.data,
                        position,
                    ));
                    assert(fixes_byte(logs, self.data, position, other, index));
                    assert(!is_exempt(old_core.exempt(), other, index));
                    if is_written(logs, self.data, position, read.value) {
                    }
                } else {
                    assert(other == writer && index == length);
                    assert(after.index(writer)@[length] == event);
                    lemma_append_keeps_following_exclusive_checkpoint(
                        logs,
                        writer,
                        event,
                        writer,
                        length,
                    );
                    lemma_take_of_push(logs.index(writer)@, event, length);
                    assert(follows_exclusive_checkpoint(logs, writer, length));
                    assert(accessed_value(event, self.data, position) is Some);
                    if is_written(logs, self.data, position, read.value) {
                    }
                }
            }
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            old_core.open.dom().contains(other) && !(other == writer
                && event is Checkpoint) implies latest_is_exclusive(after, other)
            == latest_is_exclusive(logs, other) by {
            lemma_append_keeps_latest_exclusive(logs, writer, event, other);
        }
        if old_core.participant_is_kept() && !(event is Checkpoint) && self.exclusive is None
            && self.open.dom() != Set::<MemoryWriterIdentifier>::empty() {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.open.dom().contains(other) && other
                    != self.participant->Some_0 implies !latest_is_exclusive(after, other) by {
                lemma_append_keeps_latest_exclusive(logs, writer, event, other);
            }
        }
    }

    /// Adds a checkpoint that may be added to an open log that has no exclusive access, and keeps everything the model keeps true.
    proof fn append_checkpoint(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        event: WriterEvent,
    )
        requires
            old(self).is_kept_but_for_participant(),
            old(self).open.dom().contains(writer),
            old(self).exclusive != Some(writer),
            event is Checkpoint,
            event->Checkpoint_policy_epoch == old(self).data.policy_epoch,
            may_append(old(self).primitive.logs@, writer, event),
            old(self).participant is Some ==> checkpoint_count(event, old(self).participant->Some_0)
                == 0,
        ensures
            final(self).is_kept_but_for_participant(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                event,
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) && other != writer ==> latest_is_exclusive(
                    final(self).primitive.logs@,
                    other,
                ) == latest_is_exclusive(old(self).primitive.logs@, other),
    {
        let ghost old_core = *old(self);
        lemma_with_checkpoint(self.primitive.logs@, writer, event);
        let logs = self.primitive.logs@;
        self.append(writer, event);
        assert(self.exempt() == old_core.exempt()) by {
            if old_core.exclusive is Some {
                assert(old_core.exclusive->Some_0 != writer);
                assert(old_core.open.dom() == set![old_core.exclusive->Some_0]);
            }
        }
        self.lemma_append_keeps_model(old_core, writer, event);
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(self.primitive.logs@, other, index) && self.primitive.logs@.index(
                other,
            )@[index] is Write implies has_event_at(logs, other, index) && logs.index(other)@[index]
            == self.primitive.logs@.index(other)@[index] by {
            lemma_append_keeps_fixed(logs, writer, event);
        }
    }

    /// Begins a log by its first checkpoint, which counts the given events, and says what the model keeps true by itself.
    proof fn add_log(tracked &mut self, event: WriterEvent) -> (writer: MemoryWriterIdentifier)
        requires
            old(self).is_well_formed_but_for_reads(),
            event is Checkpoint,
            may_append(old(self).primitive.logs@, old(self).primitive.logs.next_writer(), event),
        ensures
            writer == old(self).primitive.logs.next_writer(),
            !old(self).primitive.logs@.contains_key(writer),
            final(self).primitive.logs@ == old(self).primitive.logs@.insert(
                writer,
                WriterEventLog(seq![event]),
            ),
            final(self).primitive.logs@ == appended(old(self).primitive.logs@, writer, event),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom().insert(writer),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            final(self).is_well_formed_but_for_reads(),
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) && !latest_is_exclusive(
                    old(self).primitive.logs@,
                    other,
                ) ==> !latest_is_exclusive(final(self).primitive.logs@, other),
    {
        let logs = self.primitive.logs@;
        let writer = self.primitive.logs.next_writer();
        let tracked log = self.primitive.logs.add_writer(event);
        log.lemma_is_the_log_of_its_writer(&self.primitive.logs);
        self.primitive.logs.lemma_is_consistent();
        self.open.tracked_insert(writer, crate::KeptWriterLog { log });
        let after = self.primitive.logs@;
        assert(Seq::<WriterEvent>::empty().push(event) =~= seq![event]);
        assert(after == appended(logs, writer, event));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies self.open.index(other).log.is_log_in(
            self.primitive.logs,
        ) && self.open.index(other).log.writer() == other && after.contains_key(other)
            && after.index(other) == self.open.index(other).log.contents() && !after.index(
            other,
        ).is_sealed() by {
            if other != writer {
                assert(old(self).open.dom().contains(other));
                assert(self.open.index(other) == old(self).open.index(other));
            }
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) implies after.contains_key(other) && adds_only_checkpoints(
            logs.index(other)@,
            after.index(other)@,
        ) by {
            assert(logs.index(other)@.take(logs.index(other)@.len() as int) =~= logs.index(other)@);
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) && after.index(
                other,
            )@[index] is Write implies has_event_at(logs, other, index) && logs.index(other)@[index]
            == after.index(other)@[index] by {
            assert(other != writer);
        }
        assert(seq![event].take(0) =~= Seq::<WriterEvent>::empty());
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            old(self).open.dom().contains(other) && !latest_is_exclusive(
                logs,
                other,
            ) implies !latest_is_exclusive(after, other) by {
            lemma_append_keeps_latest_exclusive(logs, writer, event, other);
        }
        writer
    }

    /// Shows that a new log that counts every read made with exclusive access keeps the reads made with exclusive access counted and justified.
    proof fn lemma_new_log_keeps_reads(
        tracked &self,
        old_core: LogCore,
        writer: MemoryWriterIdentifier,
        event: WriterEvent,
    )
        requires
            old_core.is_kept_but_for_participant(),
            !old_core.primitive.logs@.contains_key(writer),
            may_append(old_core.primitive.logs@, writer, event),
            event is Checkpoint,
            event->Checkpoint_policy_epoch == old_core.data.policy_epoch,
            self.primitive.logs@ == appended(old_core.primitive.logs@, writer, event),
            self.data == old_core.data,
            // Each exempt read stops fixing its byte.
            forall|other: MemoryWriterIdentifier, index: int|
                is_exempt(old_core.exempt(), other, index) && has_event_at(
                    old_core.primitive.logs@,
                    other,
                    index,
                ) ==> !#[trigger] follows_exclusive_checkpoint(self.primitive.logs@, other, index),
        ensures
            events_are_at_or_before(self.primitive.logs@, self.data.policy_epoch),
            logs_keep_policy(self.primitive.logs@, self.data.policy.allows, self.data.policy_epoch),
            exclusive_reads_are_justified(self.primitive.logs@, self.data, None),
    {
        let logs = old_core.primitive.logs@;
        let after = self.primitive.logs@;
        lemma_append_keeps_fixed(logs, writer, event);
        lemma_append_keeps_consistent(logs, writer, event);
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies is_at_or_before_epoch(
            after.index(other)@[index],
            self.data.policy_epoch,
        ) by {
            if other != writer {
                assert(has_event_at(logs, other, index));
            }
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) && after.index(other)@[index] is Write implies {
            let write = after.index(other)@[index]->Write_0;
            write.policy_epoch == self.data.policy_epoch ==> (self.data.policy.allows)(write)
        } by {
            assert(other != writer);
            assert(has_event_at(logs, other, index));
        }
        assert forall|position: nat| #[trigger]
            reads_are_justified_but_for(after, self.data, position, None) by {
            assert(reads_are_justified_but_for(logs, self.data, position, old_core.exempt()));
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(after, self.data, position, other, index) && after.index(
                    other,
                )@[index] is Read && !is_exempt(None, other, index) implies {
                let read = after.index(other)@[index]->Read_0;
                self.data.policy_starting_values.index(position).contains(read.value) || is_written(
                    after,
                    self.data,
                    position,
                    read.value,
                )
            } by {
                let read = after.index(other)@[index]->Read_0;
                assert(other != writer);
                assert(has_event_at(logs, other, index));
                assert(fixed_value(logs, other, index, self.data, position) == fixed_value(
                    after,
                    other,
                    index,
                    self.data,
                    position,
                ));
                assert(follows_exclusive_checkpoint(after, other, index));
                assert(!is_exempt(old_core.exempt(), other, index));
                assert(fixes_byte(logs, self.data, position, other, index));
                if is_written(logs, self.data, position, read.value) {
                }
            }
        }
    }

    /// Begins the log that stands for the memory writers with no log of their own, which ends the exclusive log's exclusive time as of its latest checkpoint.
    pub(crate) proof fn begin_participant(tracked &mut self) -> (participant:
        MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
            old(self).participant is None,
        ensures
            final(self).is_kept_but_for_participant(),
            old(self).exclusive is None || old(self).stale ==> final(self).participant_is_kept(),
            old(self).exclusive is Some && !old(self).stale ==> forall|
                other: MemoryWriterIdentifier,
            | #[trigger]
                final(self).open.dom().contains(other) && other != participant && Some(other)
                    != old(self).exclusive ==> !latest_is_exclusive(
                    final(self).primitive.logs@,
                    other,
                ),
            participant == old(self).primitive.logs.next_writer(),
            !old(self).primitive.logs@.contains_key(participant),
            final(self).primitive.logs@ == old(self).primitive.logs@.insert(
                participant,
                WriterEventLog(
                    seq![
                        begin_of_log(
                            first_participant_counts(
                                old(self).primitive.logs@,
                                old(self).exclusive,
                                old(self).stale,
                            ),
                            old(self).data.policy_epoch,
                        ),
                    ],
                ),
            ),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom().insert(participant),
            final(self).data == old(self).data,
            final(self).exclusive is None,
            final(self).participant == Some(participant),
            !final(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).primitive.logs@.contains_key(other) ==> count(
                    first_participant_counts(old(self).primitive.logs@, old(self).exclusive, old(self).stale),
                    other,
                ) <= old(self).primitive.logs@.index(other)@.len(),
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let exclusive = self.exclusive;
        let stale = self.stale;
        let held = stale_log(exclusive, stale);
        let bound = last_checkpoint(logs.index(exclusive->Some_0)@);
        let counts = first_participant_counts(logs, exclusive, stale);
        let event = begin_of_log(counts, self.data.policy_epoch);
        let writer = self.primitive.logs.next_writer();
        let after = appended(logs, writer, event);
        assert(self.open.dom() == Set::<MemoryWriterIdentifier>::empty() || exclusive is Some) by {
            if exclusive is None && self.open.dom() != Set::<MemoryWriterIdentifier>::empty() {
                assert(self.participant is Some);
            }
        }
        self.primitive.logs.lemma_is_consistent();
        if exclusive is Some {
            let other = exclusive->Some_0;
            assert(self.open.dom().contains(other));
            assert(logs.contains_key(other));
            lemma_last_checkpoint(logs.index(other)@, WriterEvent::Seal);
            assert(is_checkpoint_at(logs, other, 0));
            assert(bound >= 0);
            assert(is_checkpoint_at(logs, other, bound));
            // Every other log is sealed and counted in full by the exclusive log's latest checkpoint, so it counted that log no further.
            assert forall|follower: MemoryWriterIdentifier, checkpoint: int|
                is_checkpoint_at(logs, follower, checkpoint) && follower != other
                    && #[trigger] checkpoint_count(logs.index(follower)@[checkpoint], other) > 0
                    && follows_exclusive_checkpoint(
                    logs,
                    other,
                    checkpoint_count(logs.index(follower)@[checkpoint], other) as int,
                ) implies checkpoint_count(logs.index(follower)@[checkpoint], other) <= bound by {
                assert(logs.contains_key(follower));
                assert(!self.open.dom().contains(follower));
                assert(checkpoint_count(logs.index(other)@[bound], follower) == logs.index(
                    follower,
                )@.len());
                lemma_counts_do_not_cross(logs, follower, checkpoint, other, bound);
            }
        }
        assert(!logs.contains_key(writer));
        lemma_participant_counts_may_begin(logs, held, bound, writer, self.data.policy_epoch);
        assert(Seq::<WriterEvent>::empty().push(event) =~= seq![event]);
        // No checkpoint counts the new log.
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies checkpoint_count(
            after.index(other)@[index],
            writer,
        ) == 0 by {
            if other != writer {
                assert(after.index(other) == logs.index(other));
                assert(has_event_at(logs, other, index));
                if checkpoint_count(logs.index(other)@[index], writer) > 0 {
                    assert(logs.contains_key(writer));
                }
            } else {
                assert(index == 0);
                assert(!counts.contains_key(writer));
            }
        }
        let participant = self.add_log(event);
        self.exclusive = None;
        self.participant = Some(participant);
        self.stale = false;
        assert forall|other: MemoryWriterIdentifier, index: int|
            is_exempt(old_core.exempt(), other, index) && has_event_at(
                logs,
                other,
                index,
            ) implies !#[trigger] follows_exclusive_checkpoint(
            self.primitive.logs@,
            other,
            index,
        ) by {}
        self.lemma_new_log_keeps_reads(old_core, writer, event);
        assert(self.exempt() is None);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) && other != participant && (exclusive is None || stale
                || Some(other) != exclusive) implies !latest_is_exclusive(
            self.primitive.logs@,
            other,
        ) by {
            assert(exclusive == Some(other));
            lemma_last_checkpoint(logs.index(other)@, WriterEvent::Seal);
            assert(!follows_exclusive_checkpoint(after, other, logs.index(other)@.len() as int));
        }
        participant
    }

    /// Begins the log of a memory writer beside the log standing for memory writers with no log: its first checkpoint counts each log's exclusive runs.
    pub(crate) proof fn begin_log(tracked &mut self) -> (writer: MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
            old(self).exclusive is None,
            old(self).participant is Some,
        ensures
            final(self).is_well_formed(),
            writer == old(self).primitive.logs.next_writer(),
            !old(self).primitive.logs@.contains_key(writer),
            final(self).primitive.logs@ == old(self).primitive.logs@.insert(
                writer,
                WriterEventLog(
                    seq![
                        begin_of_log(
                            participant_counts(old(self).primitive.logs@, old(self).participant, 0),
                            old(self).data.policy_epoch,
                        ),
                    ],
                ),
            ),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom().insert(writer),
            final(self).data == old(self).data,
            final(self).exclusive is None,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).primitive.logs@.contains_key(other) ==> count(
                    participant_counts(old(self).primitive.logs@, old(self).participant, 0),
                    other,
                ) <= old(self).primitive.logs@.index(other)@.len(),
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let writer = self.primitive.logs.next_writer();
        let counts = participant_counts(logs, self.participant, 0);
        let event = begin_of_log(counts, self.data.policy_epoch);
        let after = appended(logs, writer, event);
        let participant = self.participant->Some_0;
        assert(Seq::<WriterEvent>::empty().push(event) =~= seq![event]);
        self.primitive.logs.lemma_is_consistent();
        assert(self.open.dom().contains(participant));
        assert(is_checkpoint_at(logs, participant, 0));
        lemma_participant_counts_may_begin(logs, self.participant, 0, writer, self.data.policy_epoch);
        // The new log counts nothing of the log standing for memory writers with no log, as no log does.
        assert(count(counts, participant) == 0);
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies checkpoint_count(
            after.index(other)@[index],
            participant,
        ) == 0 by {
            if other != writer {
                assert(after.index(other) == logs.index(other));
                assert(has_event_at(logs, other, index));
            } else {
                assert(index == 0);
            }
        }
        // The participant's first checkpoint counts no event of the new log, which therefore has no exclusive access.
        assert(count(logs.index(participant)@[0]->Checkpoint_counts, writer) == 0) by {
            assert(is_checkpoint_at(logs, participant, 0));
            if checkpoint_count(logs.index(participant)@[0], writer) > 0 {
                assert(logs.contains_key(writer));
            }
        }
        let made = self.add_log(event);
        assert(self.exempt() is None);
        self.lemma_new_log_keeps_reads(old_core, writer, event);
        assert(self.participant_is_kept()) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.open.dom().contains(other) && other
                    != participant implies !latest_is_exclusive(self.primitive.logs@, other) by {
                if other == writer {
                    let events = self.primitive.logs@.index(writer)@;
                    assert(events == seq![event]);
                    lemma_take_of_push(Seq::<WriterEvent>::empty(), event, 0);
                    assert(events.take(1) =~= events);
                    lemma_last_checkpoint(Seq::<WriterEvent>::empty(), event);
                    assert(last_checkpoint(events) == 0);
                    assert(self.primitive.logs@.contains_key(participant));
                    assert(self.primitive.logs@.index(participant) == logs.index(participant));
                    assert(!self.primitive.logs@.index(participant).is_sealed());
                } else {
                    assert(old_core.open.dom().contains(other));
                }
            }
        }
        made
    }

    /// Begins the log of a memory writer while no log is open: its first checkpoint counts each log's exclusive runs, its second every log in full.
    pub(crate) proof fn begin_log_exclusive(tracked &mut self) -> (writer: MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
            old(self).open.dom() == Set::<MemoryWriterIdentifier>::empty(),
        ensures
            final(self).is_well_formed(),
            writer == old(self).primitive.logs.next_writer(),
            !old(self).primitive.logs@.contains_key(writer),
            final(self).primitive.logs@ == old(self).primitive.logs@.insert(
                writer,
                final(self).primitive.logs@.index(writer),
            ),
            final(self).primitive.logs@.index(writer)@.len() == 2,
            final(self).primitive.logs@.index(writer)@[0] is Checkpoint,
            final(self).primitive.logs@.index(writer)@[1] is Checkpoint,
            forall|other: MemoryWriterIdentifier| #[trigger]
                count(final(self).primitive.logs@.index(writer).counts(), other) == if other
                    == writer {
                    1
                } else if old(self).primitive.logs@.contains_key(other) {
                    old(self).primitive.logs@.index(other)@.len()
                } else {
                    0
                },
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == set![writer],
            final(self).data == old(self).data,
            final(self).exclusive == Some(writer),
            final(self).participant is None,
            !final(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let writer = self.primitive.logs.next_writer();
        let event = begin_of_log(participant_counts(logs, None, 0), self.data.policy_epoch);
        self.primitive.logs.lemma_is_consistent();
        assert(self.exclusive is None) by {
            if self.exclusive is Some {
                assert(self.open.dom().contains(self.exclusive->Some_0));
            }
        }
        assert(self.participant is None) by {
            if self.participant is Some {
                assert(self.open.dom().contains(self.participant->Some_0));
            }
        }
        lemma_participant_counts_may_begin(logs, None, 0, writer, self.data.policy_epoch);
        let made = self.add_log(event);
        self.lemma_new_log_keeps_reads(old_core, writer, event);
        assert(self.open.dom() =~= set![writer]);
        let middle = self.primitive.logs@;
        assert(self.exempt() is None);
        // The second checkpoint counts every log in full, which every other log is sealed for.
        self.begin_exclusive(writer);
        lemma_adds_only_checkpoints_to_logs_twice(logs, middle, self.primitive.logs@);
        let first = seq![event];
        let second = after_every_event(middle, self.data.policy_epoch);
        assert(middle.index(writer)@ == first);
        assert(self.primitive.logs@.index(writer)@ == first.push(second));
        lemma_last_checkpoint(first, second);
        lemma_lengths(middle);
        assert(self.primitive.logs@ =~= logs.insert(writer, self.primitive.logs@.index(writer)));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            count(self.primitive.logs@.index(writer).counts(), other) == if other == writer {
                1
            } else if logs.contains_key(other) {
                logs.index(other)@.len()
            } else {
                0
            } by {
            if other != writer && logs.contains_key(other) {
                assert(middle.index(other) == logs.index(other));
            }
        }
        made
    }

    /// Begins the log of a memory writer at its first access: exclusive when no log is open, else beside the log standing for memory writers with no log.
    pub(crate) proof fn begin_own(tracked &mut self, exclusive: bool) -> (writer:
        MemoryWriterIdentifier)
        requires
            old(self).is_well_formed(),
        ensures
            final(self).is_well_formed(),
            !old(self).primitive.logs@.contains_key(writer),
            final(self).primitive.logs@.contains_key(writer),
            final(self).primitive.logs@.index(writer)@.len() > 0,
            adds_only_checkpoints(Seq::empty(), final(self).primitive.logs@.index(writer)@),
            final(self).open.dom().contains(writer),
            final(self).participant != Some(writer),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).data == old(self).data,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).primitive.logs@.contains_key(other) ==> other == writer || old(
                    self,
                ).primitive.logs@.contains_key(other) || final(self).participant == Some(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).open.dom().contains(other) ==> other == writer || old(
                    self,
                ).open.dom().contains(other) || final(self).participant == Some(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) ==> final(self).open.dom().contains(other),
            final(self).participant is Some && final(self).participant != old(self).participant
                ==> !old(self).primitive.logs@.contains_key(final(self).participant->Some_0),
            old(self).participant is Some ==> final(self).participant == old(self).participant,
            old(self).exclusive is Some ==> final(self).primitive.logs@.index(
                old(self).exclusive->Some_0,
            )@.len() > old(self).primitive.logs@.index(old(self).exclusive->Some_0)@.len(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).primitive.logs@.contains_key(other) && old(self).exclusive != Some(other)
                    ==> final(self).primitive.logs@.index(other) == old(
                    self,
                ).primitive.logs@.index(other),
            !exclusive ==> final(self).exclusive is None,
            final(self).exclusive is None || final(self).exclusive == Some(writer),
            !final(self).stale,
            old(self).primitive.logs@ == WriterEventLogs::empty() && exclusive
                ==> final(self).exclusive == Some(writer),
            old(self).primitive.logs@ == WriterEventLogs::empty() ==> forall|
                other: MemoryWriterIdentifier,
            |
                other != writer ==> #[trigger] count(
                    final(self).primitive.logs@.index(writer).counts(),
                    other,
                ) == 0,
            adds_counted_checkpoints(
                old(self).primitive.logs@,
                final(self).primitive.logs@,
                if exclusive {
                    set![writer]
                } else {
                    Set::empty()
                },
                writer,
                Map::empty(),
            ),
    {
        let ghost at_first = self.primitive.logs@;
        let ghost old_participant = self.participant;
        let nobody = identifier_of_no_writer();
        lemma_adds_nothing(at_first);
        self.primitive.logs.lemma_is_consistent();
        if at_first == WriterEventLogs::empty() {
            if self.exclusive is Some {
                assert(self.open.dom().contains(self.exclusive->Some_0));
            }
            if self.participant is Some {
                assert(self.open.dom().contains(self.participant->Some_0));
            }
        }
        // The exclusive log's exclusive time ends: the log standing for memory writers with no log begins before its latest checkpoint, and it gets one more.

        if self.exclusive is Some {
            let other = self.exclusive->Some_0;
            assert(self.open.dom().contains(other));
            assert(at_first.contains_key(other));
            let first = begin_of_log(
                first_participant_counts(at_first, self.exclusive, self.stale),
                self.data.policy_epoch,
            );
            self.begin_participant();
            let ghost begun = self.primitive.logs@;
            let participant = self.participant->Some_0;
            self.primitive.logs.lemma_is_consistent();
            assert(begun == appended(at_first, participant, first)) by {
                assert(seq![first] =~= Seq::<WriterEvent>::empty().push(first));
            }
            lemma_counted_append(at_first, participant, first, set![participant], nobody, Map::empty());
            self.end_exclusive(other);
            lemma_adds_only_checkpoints_to_logs_twice(at_first, begun, self.primitive.logs@);
            // The checkpoint that ends the exclusive time has the participant beside it, and counts what the latest did.
            let ended = after_latest_checkpoint(begun.index(other), self.data.policy_epoch);
            lemma_last_checkpoint(begun.index(other)@, ended);
            assert(self.primitive.logs@ == appended(begun, other, ended));
            assert(is_checkpoint_at(begun, participant, 0));
            assert(count(begun.index(participant)@[0]->Checkpoint_counts, other) <= begun.index(
                other,
            )@.len()) by {
                if checkpoint_count(begun.index(participant)@[0], other) > 0 {
                }
            }
            assert(!is_exclusive_checkpoint(
                self.primitive.logs@,
                other,
                begun.index(other)@.len() as int,
            )) by {
                assert(self.primitive.logs@.contains_key(participant) && participant != other);
                assert(self.primitive.logs@.index(participant) == begun.index(participant));
                assert(self.open.dom().contains(participant));
            }
            lemma_counted_append(begun, other, ended, set![participant], nobody, Map::empty());
            lemma_counted_checkpoints_twice(
                at_first,
                begun,
                self.primitive.logs@,
                set![participant],
                nobody,
                Map::empty(),
            );
            assert(self.primitive.logs@.index(participant) == begun.index(participant));
        } else if !exclusive && self.participant is None {
            let first = begin_of_log(
                first_participant_counts(at_first, self.exclusive, self.stale),
                self.data.policy_epoch,
            );
            self.begin_participant();
            let participant = self.participant->Some_0;
            assert(self.primitive.logs@ == appended(at_first, participant, first)) by {
                assert(seq![first] =~= Seq::<WriterEvent>::empty().push(first));
            }
            lemma_counted_append(at_first, participant, first, set![participant], nobody, Map::empty());
        } else {
            lemma_counted_checkpoints_none(at_first, at_first, Set::empty(), nobody, Map::empty());
        }
        let ghost middle = self.primitive.logs@;
        let ghost middle_core = *self;
        let ghost new_participant = if middle_core.participant != old_participant {
            set![middle_core.participant->Some_0]
        } else {
            Set::empty()
        };
        assert(adds_counted_checkpoints(at_first, middle, new_participant, nobody, Map::empty()));
        self.primitive.logs.lemma_is_consistent();
        // The first checkpoint counts each log up to where it had exclusive access; one with exclusive access then counts every log.
        let writer = if exclusive && self.participant is None {
            self.begin_log_exclusive()
        } else {
            self.begin_log()
        };
        lemma_adds_only_checkpoints_to_logs_twice(at_first, middle, self.primitive.logs@);
        let events = self.primitive.logs@.index(writer)@;
        assert(adds_only_checkpoints(Seq::empty(), events)) by {
            assert(events.take(0) =~= Seq::<WriterEvent>::empty());
        }
        assert(!at_first.contains_key(writer)) by {
            if at_first.contains_key(writer) {
                assert(middle.contains_key(writer));
            }
        }
        if middle_core.participant is Some {
            assert(middle.contains_key(middle_core.participant->Some_0));
        }
        if at_first == WriterEventLogs::empty() {
            assert forall|other: MemoryWriterIdentifier|
                other != writer implies #[trigger] count(
                self.primitive.logs@.index(writer).counts(),
                other,
            ) == 0 by {
                if middle_core.participant is Some {
                    // Only the log standing for memory writers with no log began, and the new log counts nothing of it.
                    let participant = middle_core.participant->Some_0;
                    let first_event = begin_of_log(
                        participant_counts(middle, middle_core.participant, 0),
                        self.data.policy_epoch,
                    );
                    assert(events == seq![first_event]);
                    lemma_last_checkpoint(Seq::<WriterEvent>::empty(), first_event);
                    assert(Seq::<WriterEvent>::empty().push(first_event) =~= events);
                    assert(middle =~= at_first.insert(participant, middle.index(participant)));
                }
            }
        }
        // Every checkpoint added has an open log beside it that began before it, but the new log's own with exclusive access.
        if middle_core.participant is Some {
            let participant = middle_core.participant->Some_0;
            assert(middle_core.open.dom().contains(participant));
            assert(middle.contains_key(participant) && !middle.index(participant).is_sealed());
        }
        if middle_core.participant != old_participant {
            assert(middle.index(middle_core.participant->Some_0)@.len() == 1);
        }
        lemma_new_log_counted(
            at_first,
            middle,
            self.primitive.logs@,
            middle_core.participant,
            middle_core.participant != old_participant,
            writer,
            exclusive,
            self.data.policy_epoch,
        );
        // Only the exclusive log gained an event; the participant and the new log are new.
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            at_first.contains_key(other) && old(self).exclusive != Some(
                other,
            ) implies self.primitive.logs@.index(other) == at_first.index(other) by {
            assert(middle.contains_key(other));
            assert(middle.index(other) == at_first.index(other));
            assert(other != writer);
        }
        writer
    }

    /// Seals a log with no step of its memory writer, and returns the evidence that the sealed log never changes again.
    pub(crate) proof fn seal_log(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
    ) -> (tracked sealed: GhostPersistentPointsTo<KeptLog, WriterEventLog>)
        requires
            old(self).is_kept_but_for_participant(),
            old(self).open.dom().contains(writer),
            old(self).exclusive != Some(writer),
        ensures
            final(self).is_kept_but_for_participant(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Seal,
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom().remove(writer),
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            final(self).primitive.logs@.dom() == old(self).primitive.logs@.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == if old(self).participant == Some(writer) {
                None
            } else {
                old(self).participant
            },
            final(self).stale == old(self).stale,
            sealed.id() == old(self).primitive.logs.id(),
            sealed@ == (KeptLog::Whole(writer), final(self).primitive.logs@.index(writer)),
            writer != identifier_of_no_writer(),
            adds_no_checkpoint(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).open.dom().contains(other) ==> latest_is_exclusive(
                    final(self).primitive.logs@,
                    other,
                ) == latest_is_exclusive(old(self).primitive.logs@, other),
    {
        lemma_with_checkpoint(self.primitive.logs@, writer, WriterEvent::Seal);
        let logs = self.primitive.logs@;
        let after_logs = with_logged_event(logs, writer, WriterEvent::Seal);
        assert(old(self).primitive.logs@.contains_key(writer));
        assert(after_logs.dom() =~= logs.dom());
        assert(self.exclusive is None) by {
            if self.exclusive is Some {
                assert(self.open.dom() == set![self.exclusive->Some_0]);
            }
        }
        assert(may_append(logs, writer, WriterEvent::Seal));
        assert(appended(logs, writer, WriterEvent::Seal) == after_logs);
        lemma_append_keeps_fixed(logs, writer, WriterEvent::Seal);
        let tracked crate::KeptWriterLog { log } = self.open.tracked_remove(writer);
        let tracked sealed = log.observe_seal(&mut self.primitive.logs);
        self.primitive.logs.lemma_is_consistent();
        if self.participant == Some(writer) {
            self.participant = None;
        }
        let after = self.primitive.logs@;
        assert(after == after_logs);
        assert(after.index(writer).is_sealed());
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies self.open.index(other).log.is_log_in(
            self.primitive.logs,
        ) && self.open.index(other).log.writer() == other && after.contains_key(other)
            && after.index(other) == self.open.index(other).log.contents() && !after.index(
            other,
        ).is_sealed() by {
            assert(old(self).open.dom().contains(other));
            assert(self.open.index(other) == old(self).open.index(other));
        }
        if self.participant is Some {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(after, other, index) implies checkpoint_count(
                after.index(other)@[index],
                self.participant->Some_0,
            ) == 0 by {
                if has_event_at(logs, other, index) {
                } else {
                    assert(other == writer);
                }
            }
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) implies is_at_or_before_epoch(
            after.index(other)@[index],
            self.data.policy_epoch,
        ) by {
            if has_event_at(logs, other, index) {
            } else {
                assert(other == writer);
            }
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(after, other, index) && after.index(other)@[index] is Write implies {
            let write = after.index(other)@[index]->Write_0;
            write.policy_epoch == self.data.policy_epoch ==> (self.data.policy.allows)(write)
        } by {
            assert(has_event_at(logs, other, index));
        }
        assert forall|position: nat| #[trigger]
            reads_are_justified_but_for(after, self.data, position, self.exempt()) by {
            assert(self.exempt() is None && old(self).exempt() is None);
            assert(reads_are_justified_but_for(logs, self.data, position, None));
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(after, self.data, position, other, index) && after.index(
                    other,
                )@[index] is Read && !is_exempt(None, other, index) implies {
                let read = after.index(other)@[index]->Read_0;
                self.data.policy_starting_values.index(position).contains(read.value) || is_written(
                    after,
                    self.data,
                    position,
                    read.value,
                )
            } by {
                let read = after.index(other)@[index]->Read_0;
                assert(has_event_at(logs, other, index));
                assert(fixes_byte(logs, self.data, position, other, index));
                if is_written(logs, self.data, position, read.value) {
                }
            }
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.open.dom().contains(other) implies latest_is_exclusive(after, other)
            == latest_is_exclusive(logs, other) by {
            lemma_append_keeps_latest_exclusive(logs, writer, WriterEvent::Seal, other);
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            is_checkpoint_at(after, other, index) implies has_event_at(logs, other, index) by {
            if other == writer {
                assert(after.index(writer)@ == logs.index(writer)@.push(WriterEvent::Seal));
            }
        }
        sealed
    }

    /// Seals every open log but one, and makes each of them a known sealed log.
    pub(crate) proof fn seal_other_logs(
        tracked &mut self,
        keep: MemoryWriterIdentifier,
        tracked known: &mut KnownLogs,
        tracked sealed_logs: &mut KnownLogs,
    )
        requires
            old(self).is_kept_but_for_participant(),
            old(self).open.dom().contains(keep),
            old(self).participant != Some(keep),
            old(self).exclusive is None || old(self).exclusive == Some(keep),
            old(known).id() == old(self).primitive.logs.id(),
            old(sealed_logs).id() == old(self).primitive.logs.id(),
        ensures
            final(sealed_logs).id() == old(sealed_logs).id(),
            (forall|other: MemoryWriterIdentifier| #[trigger]
                old(sealed_logs)@.contains_key(other) ==> old(sealed_logs)@.index(
                    other,
                ).is_sealed()) ==> (forall|other: MemoryWriterIdentifier| #[trigger]
                final(sealed_logs)@.contains_key(other) ==> final(sealed_logs)@.index(
                    other,
                ).is_sealed()),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(sealed_logs)@.contains_key(other) ==> final(sealed_logs)@.contains_key(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) && other != keep
                    ==> final(sealed_logs)@.contains_key(other),
            final(self).is_kept_but_for_participant(),
            final(self).open.dom() == set![keep],
            final(self).primitive.logs@.contains_key(keep),
            final(self).primitive.logs@.index(keep) == old(self).primitive.logs@.index(keep),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_checkpoint(old(self).primitive.logs@, final(self).primitive.logs@),
            final(self).primitive.logs@.dom() == old(self).primitive.logs@.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant is None,
            final(self).stale == old(self).stale,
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
            assert(self.exclusive != Some(other)) by {
                if self.exclusive is Some {
                    assert(self.open.dom() == set![self.exclusive->Some_0]);
                }
            }
            let tracked sealed = self.seal_log(other);
            let ghost before = known@;
            let ghost all_before = sealed_logs@;
            assert(self.primitive.logs@.index(other).is_sealed());
            sealed_logs.add_sealed(sealed.duplicate());
            let ghost all_middle = sealed_logs@;
            assert(all_middle == all_before.insert(other, self.primitive.logs@.index(other)));
            known.add_sealed(sealed);
            let ghost middle = known@;
            let ghost still_open = self.open.dom();
            assert(middle == before.insert(other, self.primitive.logs@.index(other)));
            assert(self.open.dom().len() < old(self).open.dom().len());
            let ghost sealed_one = self.primitive.logs@;
            self.seal_other_logs(keep, known, sealed_logs);
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                all_before.contains_key(log) implies sealed_logs@.contains_key(log) by {
                assert(all_middle.contains_key(log));
            }
            assert forall|log: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(log) && log != keep implies sealed_logs@.contains_key(
                log,
            ) by {
                if log == other {
                    assert(all_middle.contains_key(log));
                } else {
                    assert(still_open.contains(log));
                }
            }
            if forall|log: MemoryWriterIdentifier| #[trigger]
                all_before.contains_key(log) ==> all_before.index(log).is_sealed() {
                assert forall|log: MemoryWriterIdentifier| #[trigger]
                    all_middle.contains_key(log) implies all_middle.index(log).is_sealed() by {
                    if log != other {
                        assert(all_before.contains_key(log));
                    }
                }
            }
            lemma_adds_only_checkpoints_to_logs_twice(
                old(self).primitive.logs@,
                sealed_one,
                self.primitive.logs@,
            );
            lemma_no_checkpoint_twice(old(self).primitive.logs@, sealed_one, self.primitive.logs@);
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
            lemma_adds_nothing(self.primitive.logs@);
            assert(self.open.dom() =~= set![keep]);
            if self.participant is Some {
                assert(self.open.dom().contains(self.participant->Some_0));
                assert(false);
            }
        }
    }

    /// Begins a writer's exclusive time: its log gets a checkpoint that counts every log in full.
    pub(crate) proof fn begin_exclusive(tracked &mut self, writer: MemoryWriterIdentifier)
        requires
            old(self).is_kept_but_for_participant(),
            old(self).open.dom() == set![writer],
            old(self).participant is None,
            !old(self).stale,
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                after_every_event(old(self).primitive.logs@, old(self).data.policy_epoch),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == Some(writer),
            final(self).participant is None,
            !final(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let event = after_every_event(logs, self.data.policy_epoch);
        assert(self.open.dom().contains(writer));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > 0 implies logs.contains_key(other) && checkpoint_count(
            event,
            other,
        ) <= logs.index(other)@.len() by {}
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, reader, index) && reader != writer && logs.index(reader)@[index] is Read
                && checkpoint_count(first_event(logs, writer, event), reader) > last_checkpoint(
                logs.index(reader)@.take(index),
            ) implies checkpoint_count(event, reader) > index by {
            lemma_lengths(logs);
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) implies is_at_or_before_epoch(
            logs.index(other)@[index],
            event->Checkpoint_policy_epoch,
        ) by {}
        // Every other log is sealed, and the checkpoint counts each in full.
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > 0 && other != writer implies is_handed_count(
            appended(logs, writer, event),
            other,
            checkpoint_count(event, other),
        ) by {
            lemma_lengths(logs);
            assert(!self.open.dom().contains(other));
            assert(appended(logs, writer, event).index(other) == logs.index(other));
        }
        assert(may_append(logs, writer, event));
        // Before the exclusive checkpoint is added, the model holds with no log with exclusive access.
        let ghost saved_exclusive = self.exclusive;
        self.exclusive = None;
        assert(self.exempt() is None && old_core.exempt() is None);
        self.append_checkpoint(writer, event);
        self.exclusive = Some(writer);
        let after = self.primitive.logs@;
        lemma_last_checkpoint(logs.index(writer)@, event);
        assert(after.index(writer).counts() == lengths(logs));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            after.contains_key(other) && other != writer implies after.index(other).is_sealed()
            && count(after.index(writer).counts(), other) == after.index(other)@.len() by {
            assert(!self.open.dom().contains(other));
            assert(logs.contains_key(other));
            assert(after.index(other) == logs.index(other));
        }
        assert(self.exempt() is None);
    }

    /// Ends the exclusive log's exclusive time beside the log standing for memory writers with no log, with a checkpoint that counts what its latest did.
    pub(crate) proof fn end_exclusive(tracked &mut self, writer: MemoryWriterIdentifier)
        requires
            old(self).is_kept_but_for_participant(),
            old(self).open.dom().contains(writer),
            old(self).exclusive is None,
            old(self).participant is Some,
            old(self).participant != Some(writer),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) && other != old(self).participant->Some_0
                    && other != writer ==> !latest_is_exclusive(old(self).primitive.logs@, other),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                after_latest_checkpoint(
                    old(self).primitive.logs@.index(writer),
                    old(self).data.policy_epoch,
                ),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive is None,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let logs = self.primitive.logs@;
        let event = after_latest_checkpoint(logs.index(writer), self.data.policy_epoch);
        let participant = self.participant->Some_0;
        let latest = last_checkpoint(logs.index(writer)@);
        self.primitive.logs.lemma_is_consistent();
        assert(logs.contains_key(writer));
        lemma_last_checkpoint(logs.index(writer)@, WriterEvent::Seal);
        assert(is_checkpoint_at(logs, writer, 0));
        assert(is_checkpoint_at(logs, writer, latest));
        assert(checkpoint_count(event, participant) == 0) by {
            assert(has_event_at(logs, writer, latest));
        }
        lemma_counts_are_bounded(logs, writer);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > 0 implies logs.contains_key(other) && checkpoint_count(
            event,
            other,
        ) <= logs.index(other)@.len() by {}
        // The latest checkpoint counts every read its log's first checkpoint passed the run of.
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, reader, index) && reader != writer && logs.index(reader)@[index] is Read
                && checkpoint_count(first_event(logs, writer, event), reader) > last_checkpoint(
                logs.index(reader)@.take(index),
            ) implies checkpoint_count(event, reader) > index by {
            assert(first_event(logs, writer, event) == logs.index(writer)@[0]);
            assert(is_checkpoint_at(logs, writer, latest));
            assert(checkpoint_count(logs.index(writer)@[latest], reader) > index);
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) implies is_at_or_before_epoch(
            logs.index(other)@[index],
            event->Checkpoint_policy_epoch,
        ) by {}
        // What the latest checkpoint counted it may count again.
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > 0 && other != writer implies is_handed_count(
            appended(logs, writer, event),
            other,
            checkpoint_count(event, other),
        ) by {
            let counted = checkpoint_count(event, other);
            assert(checkpoint_count(logs.index(writer)@[latest], other) == counted);
            assert(is_handed_count(logs, other, counted));
            assert(appended(logs, writer, event).index(other) == logs.index(other));
            lemma_append_keeps_following_exclusive_checkpoint(
                logs,
                writer,
                event,
                other,
                counted as int,
            );
        }
        assert(may_append(logs, writer, event));
        let length = logs.index(writer)@.len();
        // The participant began before the new checkpoint and is open, so the checkpoint is not made with exclusive access.
        assert(count(logs.index(participant)@[0]->Checkpoint_counts, writer) <= length) by {
            assert(is_checkpoint_at(logs, participant, 0));
        }
        self.append_checkpoint(writer, event);
        let after = self.primitive.logs@;
        assert(self.participant_is_kept()) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.open.dom().contains(other) && other
                    != participant implies !latest_is_exclusive(after, other) by {
                if other == writer {
                    let events = after.index(writer)@;
                    lemma_last_checkpoint(logs.index(writer)@, event);
                    lemma_take_of_push(logs.index(writer)@, event, length as int);
                    assert(events.take(events.len() as int) =~= events);
                    assert(last_checkpoint(events) == length);
                    assert(after.index(participant) == logs.index(participant));
                    assert(!after.index(participant).is_sealed());
                    assert(after.contains_key(participant));
                }
            }
        }
    }

    /// Adds a checkpoint beside the participant that counts what the log's latest did, and each known sealed log in full.
    pub(crate) proof fn append_known(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        known: WriterEventLogs,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            old(self).exclusive is None,
            old(self).participant is Some,
            old(self).participant != Some(writer),
            logs_extend(old(self).primitive.logs@, known),
            forall|other: MemoryWriterIdentifier| #[trigger]
                known.contains_key(other) ==> known.index(other).is_sealed(),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                after_latest_and_known(
                    old(self).primitive.logs@.index(writer),
                    known,
                    old(self).data.policy_epoch,
                ),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive is None,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let logs = self.primitive.logs@;
        let event = after_latest_and_known(logs.index(writer), known, self.data.policy_epoch);
        let participant = self.participant->Some_0;
        let latest = last_checkpoint(logs.index(writer)@);
        self.primitive.logs.lemma_is_consistent();
        lemma_lengths(known);
        assert(logs.contains_key(writer));
        lemma_last_checkpoint(logs.index(writer)@, WriterEvent::Seal);
        assert(is_checkpoint_at(logs, writer, 0));
        assert(is_checkpoint_at(logs, writer, latest));
        // Each known log is a sealed log of the logs, so neither the open log nor the participant's.
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            known.contains_key(other) implies logs.contains_key(other) && logs.index(other)
            == known.index(other) && other != writer && other != participant by {
            assert(self.open.dom().contains(participant));
        }
        assert forall|other: MemoryWriterIdentifier|
            #[trigger] checkpoint_count(event, other) == if known.contains_key(other) {
                known.index(other)@.len()
            } else {
                checkpoint_count(logs.index(writer)@[latest], other)
            } by {}
        assert(checkpoint_count(event, participant) == 0) by {
            assert(has_event_at(logs, writer, latest));
        }
        lemma_counts_are_bounded(logs, writer);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > 0 implies logs.contains_key(other) && checkpoint_count(
            event,
            other,
        ) <= logs.index(other)@.len() by {
            if !known.contains_key(other) {
                assert(checkpoint_count(logs.index(writer)@[latest], other) > 0);
            }
        }
        // The latest checkpoint counts every read its log's first checkpoint passed the run of, and a known log is counted in full.
        assert forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, reader, index) && reader != writer && logs.index(reader)@[index] is Read
                && checkpoint_count(first_event(logs, writer, event), reader) > last_checkpoint(
                logs.index(reader)@.take(index),
            ) implies checkpoint_count(event, reader) > index by {
            assert(first_event(logs, writer, event) == logs.index(writer)@[0]);
            assert(checkpoint_count(logs.index(writer)@[latest], reader) > index);
        }
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) implies is_at_or_before_epoch(
            logs.index(other)@[index],
            event->Checkpoint_policy_epoch,
        ) by {}
        // What the latest checkpoint counted it may count again, and a known log is sealed and counted in full.
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            checkpoint_count(event, other) > 0 && other != writer implies is_handed_count(
            appended(logs, writer, event),
            other,
            checkpoint_count(event, other),
        ) by {
            let counted = checkpoint_count(event, other);
            assert(appended(logs, writer, event).index(other) == logs.index(other));
            if !known.contains_key(other) {
                assert(checkpoint_count(logs.index(writer)@[latest], other) == counted);
                lemma_append_keeps_following_exclusive_checkpoint(
                    logs,
                    writer,
                    event,
                    other,
                    counted as int,
                );
            }
        }
        assert(may_append(logs, writer, event));
        let length = logs.index(writer)@.len();
        // The participant began before the new checkpoint and is open, so the checkpoint is not made with exclusive access.
        assert(count(logs.index(participant)@[0]->Checkpoint_counts, writer) <= length) by {
            assert(is_checkpoint_at(logs, participant, 0));
        }
        self.append_checkpoint(writer, event);
        let after = self.primitive.logs@;
        assert(self.participant_is_kept()) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.open.dom().contains(other) && other
                    != participant implies !latest_is_exclusive(after, other) by {
                if other == writer {
                    let events = after.index(writer)@;
                    lemma_last_checkpoint(logs.index(writer)@, event);
                    lemma_take_of_push(logs.index(writer)@, event, length as int);
                    assert(events.take(events.len() as int) =~= events);
                    assert(last_checkpoint(events) == length);
                    assert(after.index(participant) == logs.index(participant));
                    assert(!after.index(participant).is_sealed());
                    assert(after.contains_key(participant));
                }
            }
        }
    }

    /// Makes a checkpoint of an open log beside others: its exclusive time ends if it had one, and it counts each known sealed log in full.
    pub(crate) proof fn checkpoint_beside(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        known: WriterEventLogs,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            old(self).participant != Some(writer),
            old(self).exclusive is Some ==> old(self).exclusive == Some(writer),
            logs_extend(old(self).primitive.logs@, known),
            forall|other: MemoryWriterIdentifier| #[trigger]
                known.contains_key(other) ==> known.index(other).is_sealed(),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).data == old(self).data,
            final(self).exclusive is None,
            final(self).participant is Some,
            final(self).participant != Some(writer),
            old(self).participant is Some ==> final(self).participant == old(self).participant,
            final(self).participant != old(self).participant ==> !old(
                self,
            ).primitive.logs@.contains_key(final(self).participant->Some_0),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).open.dom().contains(other) ==> old(self).open.dom().contains(other)
                    || final(self).participant == Some(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).open.dom().contains(other) ==> final(self).open.dom().contains(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).primitive.logs@.contains_key(other) ==> old(
                    self,
                ).primitive.logs@.contains_key(other) || final(self).participant == Some(other),
            adds_only_checkpoints_to_logs(old(self).primitive.logs@, final(self).primitive.logs@),
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).primitive.logs@.contains_key(other) && other != writer
                    ==> final(self).primitive.logs@.index(other) == old(
                    self,
                ).primitive.logs@.index(other),
            final(self).primitive.logs@.index(writer)@.last() is Checkpoint,
            forall|other: MemoryWriterIdentifier| #[trigger]
                count(final(self).primitive.logs@.index(writer).counts(), other) == if known.contains_key(
                    other,
                ) {
                    known.index(other)@.len()
                } else {
                    count(old(self).primitive.logs@.index(writer).counts(), other)
                },
            adds_counted_checkpoints(
                old(self).primitive.logs@,
                final(self).primitive.logs@,
                Set::empty(),
                writer,
                known,
            ),
    {
        let ghost at_first = self.primitive.logs@;
        self.primitive.logs.lemma_is_consistent();
        lemma_adds_nothing(at_first);
        lemma_counted_checkpoints_none(at_first, at_first, Set::empty(), writer, known);
        assert(is_checkpoint_at(at_first, writer, 0));
        if self.exclusive is Some {
            let first = begin_of_log(
                first_participant_counts(at_first, self.exclusive, self.stale),
                self.data.policy_epoch,
            );
            self.begin_participant();
            let ghost begun = self.primitive.logs@;
            let participant = self.participant->Some_0;
            self.primitive.logs.lemma_is_consistent();
            // The participant's first checkpoint has the memory writer's open log beside it, which counts none of it.
            assert(begun == appended(at_first, participant, first)) by {
                assert(seq![first] =~= Seq::<WriterEvent>::empty().push(first));
            }
            assert(count(at_first.index(writer)@[0]->Checkpoint_counts, participant) == 0) by {
                if checkpoint_count(at_first.index(writer)@[0], participant) > 0 {
                    assert(at_first.contains_key(participant));
                }
            }
            assert(!is_exclusive_checkpoint(begun, participant, 0)) by {
                assert(begun.contains_key(writer) && writer != participant);
                assert(begun.index(writer) == at_first.index(writer));
                assert(!begun.index(writer).is_sealed());
            }
            lemma_counted_append(at_first, participant, first, Set::empty(), writer, known);
            self.end_exclusive(writer);
            lemma_adds_only_checkpoints_to_logs_twice(at_first, begun, self.primitive.logs@);
            // The checkpoint that ends the exclusive time counts what the latest did, beside the participant.
            let ended = after_latest_checkpoint(begun.index(writer), self.data.policy_epoch);
            lemma_last_checkpoint(begun.index(writer)@, ended);
            assert(self.primitive.logs@.index(writer)@ == begun.index(writer)@.push(ended));
            assert(begun.index(writer) == at_first.index(writer));
            assert(self.primitive.logs@ == appended(begun, writer, ended));
            assert(is_checkpoint_at(begun, participant, 0));
            assert(count(begun.index(participant)@[0]->Checkpoint_counts, writer) <= begun.index(
                writer,
            )@.len()) by {
                if checkpoint_count(begun.index(participant)@[0], writer) > 0 {
                }
            }
            assert(!is_exclusive_checkpoint(
                self.primitive.logs@,
                writer,
                begun.index(writer)@.len() as int,
            )) by {
                assert(self.primitive.logs@.contains_key(participant) && participant != writer);
                assert(self.primitive.logs@.index(participant) == begun.index(participant));
                assert(self.open.dom().contains(participant));
            }
            lemma_counted_append(begun, writer, ended, Set::empty(), writer, known);
            lemma_counted_checkpoints_twice(
                at_first,
                begun,
                self.primitive.logs@,
                Set::empty(),
                writer,
                known,
            );
        }
        assert(self.primitive.logs@.index(writer).counts() == at_first.index(writer).counts());
        assert(self.participant is Some) by {
            assert(self.open.dom().contains(writer));
        }
        assert(self.participant != Some(writer)) by {
            if self.participant == Some(writer) && old(self).participant != Some(writer) {
                assert(at_first.contains_key(writer));
            }
        }
        let ghost middle = self.primitive.logs@;
        assert(logs_extend(middle, known)) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                known.contains_key(other) implies middle.contains_key(other)
                && known.index(other)@.is_prefix_of(middle.index(other)@) && (known.index(
                other,
            ).is_sealed() ==> middle.index(other) == known.index(other)) by {
                assert(at_first.contains_key(other));
                assert(at_first.index(other) == known.index(other));
                assert(at_first.index(other).is_sealed());
                assert(!at_first.index(writer).is_sealed());
                assert(other != writer);
                assert(middle.index(other) == at_first.index(other));
            }
        }
        let event = after_latest_and_known(middle.index(writer), known, self.data.policy_epoch);
        let participant = self.participant->Some_0;
        self.primitive.logs.lemma_is_consistent();
        assert(is_checkpoint_at(middle, participant, 0)) by {
            assert(self.open.dom().contains(participant));
        }
        assert(count(middle.index(participant)@[0]->Checkpoint_counts, writer) <= middle.index(
            writer,
        )@.len()) by {
            if checkpoint_count(middle.index(participant)@[0], writer) > 0 {
            }
        }
        self.append_known(writer, known);
        lemma_adds_only_checkpoints_to_logs_twice(at_first, middle, self.primitive.logs@);
        lemma_lengths(known);
        lemma_last_checkpoint(middle.index(writer)@, event);
        assert(self.primitive.logs@.index(writer)@ == middle.index(writer)@.push(event));
        // The new checkpoint has the participant beside it, and grows only counts of known sealed logs, to their length.
        assert(self.primitive.logs@ == appended(middle, writer, event));
        assert(!is_exclusive_checkpoint(
            self.primitive.logs@,
            writer,
            middle.index(writer)@.len() as int,
        )) by {
            assert(self.primitive.logs@.contains_key(participant) && participant != writer);
            assert(self.primitive.logs@.index(participant) == middle.index(participant));
            assert(self.open.dom().contains(participant));
        }
        lemma_counted_append(middle, writer, event, Set::empty(), writer, known);
        lemma_counted_checkpoints_twice(
            at_first,
            middle,
            self.primitive.logs@,
            Set::empty(),
            writer,
            known,
        );
        // Only the memory writer's log gained events; the participant, when it began here, is new.
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            at_first.contains_key(other) && other != writer implies self.primitive.logs@.index(other)
            == at_first.index(other) by {
            assert(middle.index(other) == at_first.index(other));
        }
    }

    /// Shows that no other log's first checkpoint counts an open log past its latest checkpoint, unless that checkpoint began an exclusive time.
    pub(crate) proof fn lemma_latest_is_unpassed(tracked &self, writer: MemoryWriterIdentifier)
        requires
            self.is_well_formed(),
            self.open.dom().contains(writer),
            self.participant != Some(writer),
        ensures
            latest_is_unpassed(self.primitive.logs@, writer),
    {
        let logs = self.primitive.logs@;
        let events = logs.index(writer)@;
        let latest = last_checkpoint(events);
        self.primitive.logs.lemma_is_consistent();
        lemma_last_checkpoint(events, WriterEvent::Seal);
        assert(is_checkpoint_at(logs, writer, 0));
        if latest < 0 {
            assert(!(events[0] is Checkpoint));
        }
        assert(is_checkpoint_at(logs, writer, latest));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(other) && other != writer implies checkpoint_count(
            logs.index(other)@[0],
            writer,
        ) <= latest by {
            assert(is_checkpoint_at(logs, other, 0));
            let counted = checkpoint_count(logs.index(other)@[0], writer) as int;
            if self.exclusive == Some(writer) {
                // Every other log is sealed and counted in full by the latest checkpoint, so it began before it.
                assert(checkpoint_count(logs.index(writer)@[latest], other) > 0);
                lemma_counts_do_not_cross(logs, other, 0, writer, latest);
            } else if counted > latest {
                // A first checkpoint counts only an exclusive run, and the latest checkpoint of this log has no exclusive access.
                assert(self.exclusive is None) by {
                    if self.exclusive is Some {
                        assert(self.open.dom() == set![self.exclusive->Some_0]);
                    }
                }
                assert(!latest_is_exclusive(logs, writer));
                assert(counted <= events.len());
                assert(follows_exclusive_checkpoint(logs, writer, counted));
                lemma_last_checkpoint_in_run(events, latest, counted);
                assert(events.take(events.len() as int) =~= events);
                assert(follows_exclusive_checkpoint(logs, writer, events.len() as int));
            }
        }
    }

    /// Adds a write to an open log that is not the participant's, as the policy allows it.
    pub(crate) proof fn write(tracked &mut self, writer: MemoryWriterIdentifier, write: ByteValue)
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            old(self).participant != Some(writer),
            write.policy_epoch == old(self).data.policy_epoch,
            (old(self).data.policy.allows)(write),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Write(write),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let event = WriterEvent::Write(write);
        assert(may_append(logs, writer, event));
        self.append(writer, event);
        assert(self.exempt() == old_core.exempt()) by {
            if old_core.exclusive is Some {
                lemma_last_checkpoint(logs.index(writer)@, event);
            }
        }
        assert(appended(logs, writer, event) == self.primitive.logs@);
        lemma_append_keeps_fixed(logs, writer, event);
        self.lemma_append_keeps_model(old_core, writer, event);
    }

    /// Adds a read made with exclusive access, after no non-coherent write, whose value the logs justify.
    pub(crate) proof fn read_exclusive(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        read: ByteValue,
    )
        requires
            old(self).is_well_formed(),
            old(self).exclusive == Some(writer),
            !old(self).stale,
            read.policy_epoch == old(self).data.policy_epoch,
            forall|position: nat|
                (#[trigger] accessed_value(
                    WriterEvent::Read(read),
                    old(self).data,
                    position,
                )) is Some ==> old(self).data.policy_starting_values.index(position).contains(
                    read.value,
                ) || is_written(old(self).primitive.logs@, old(self).data, position, read.value),
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Read(read),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            !final(self).stale,
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let event = WriterEvent::Read(read);
        assert(old_core.open.dom() == set![writer]);
        assert(self.open.dom().contains(writer));
        assert(logs.contains_key(writer));
        self.lemma_latest_is_unpassed(writer);
        assert(may_append(logs, writer, event));
        self.append(writer, event);
        assert(self.exempt() is None && old_core.exempt() is None);
        self.lemma_append_keeps_model(old_core, writer, event);
    }

    /// Adds a read made by the memory writer of the exclusive log while it has no exclusive access, which needs no justification from here on.
    pub(crate) proof fn read_stale(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        read: ByteValue,
    )
        requires
            old(self).is_well_formed(),
            old(self).exclusive == Some(writer),
            read.policy_epoch == old(self).data.policy_epoch,
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Read(read),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale,
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let event = WriterEvent::Read(read);
        assert(old_core.open.dom() == set![writer]);
        assert(self.open.dom().contains(writer));
        assert(logs.contains_key(writer));
        self.lemma_latest_is_unpassed(writer);
        assert(may_append(logs, writer, event));
        self.append(writer, event);
        self.stale = true;
        lemma_last_checkpoint(logs.index(writer)@, event);
        assert(last_checkpoint(self.primitive.logs@.index(writer)@) == last_checkpoint(
            logs.index(writer)@,
        ));
        assert(is_exempt(self.exempt(), writer, logs.index(writer)@.len() as int)) by {
            lemma_last_checkpoint(logs.index(writer)@, WriterEvent::Seal);
        }
        self.lemma_append_keeps_model(old_core, writer, event);
    }

    /// Adds a read beside the log standing for memory writers with no log, which is not made with exclusive access.
    pub(crate) proof fn read_beside(
        tracked &mut self,
        writer: MemoryWriterIdentifier,
        read: ByteValue,
    )
        requires
            old(self).is_well_formed(),
            old(self).open.dom().contains(writer),
            old(self).exclusive is None,
            old(self).participant is Some,
            old(self).participant != Some(writer),
            read.policy_epoch == old(self).data.policy_epoch,
        ensures
            final(self).is_well_formed(),
            final(self).primitive.logs@ == with_logged_event(
                old(self).primitive.logs@,
                writer,
                WriterEvent::Read(read),
            ),
            final(self).primitive.logs.next_writer() == old(self).primitive.logs.next_writer(),
            final(self).primitive.logs.id() == old(self).primitive.logs.id(),
            final(self).open.dom() == old(self).open.dom(),
            final(self).data == old(self).data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
            adds_no_write(old(self).primitive.logs@, final(self).primitive.logs@),
    {
        let ghost old_core = *self;
        let logs = self.primitive.logs@;
        let event = WriterEvent::Read(read);
        assert(!latest_is_exclusive(logs, writer));
        self.lemma_latest_is_unpassed(writer);
        assert(may_append(logs, writer, event));
        self.append(writer, event);
        assert(appended(logs, writer, event) == self.primitive.logs@);
        lemma_append_keeps_fixed(logs, writer, event);
        self.lemma_append_keeps_model(old_core, writer, event);
        assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(self.primitive.logs@, other, index) && self.primitive.logs@.index(
                other,
            )@[index] is Write implies has_event_at(logs, other, index) && logs.index(other)@[index]
            == self.primitive.logs@.index(other)@[index] by {}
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
            final(self).data == data,
            final(self).exclusive == old(self).exclusive,
            final(self).participant == old(self).participant,
            final(self).stale == old(self).stale,
    {
        self.data = data;
        assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(self.primitive.logs@, writer, index) implies is_at_or_before_epoch(
            self.primitive.logs@.index(writer)@[index],
            data.policy_epoch,
        ) by {
            assert(is_at_or_before_epoch(
                self.primitive.logs@.index(writer)@[index],
                (data.policy_epoch - 1) as nat,
            ));
        }
        assert forall|position: nat| #[trigger]
            reads_are_justified_but_for(self.primitive.logs@, data, position, self.exempt()) by {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                fixes_byte(self.primitive.logs@, data, position, other, index) implies false by {
                assert(has_event_at(self.primitive.logs@, other, index));
                assert(is_at_or_before_epoch(
                    self.primitive.logs@.index(other)@[index],
                    (data.policy_epoch - 1) as nat,
                ));
            }
        }
        assert forall|writer: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(self.primitive.logs@, writer, index) && self.primitive.logs@.index(
                writer,
            )@[index] is Write implies {
            let write = self.primitive.logs@.index(writer)@[index]->Write_0;
            write.policy_epoch == data.policy_epoch ==> (data.policy.allows)(write)
        } by {
            assert(is_at_or_before_epoch(
                self.primitive.logs@.index(writer)@[index],
                (data.policy_epoch - 1) as nat,
            ));
        }
    }
}

} // verus!
