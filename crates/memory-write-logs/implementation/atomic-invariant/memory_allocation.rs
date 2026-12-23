use vstd::prelude::*;
use vstd::resource::map::{
    GhostMapAuth, GhostPersistentPointsTo, GhostPersistentSubmap, GhostPointsTo,
};
use vstd::resource::Loc;

pub(crate) use wcontainers_memory_write_logs::memory_allocation::*;

verus! {

/// Whether the longer events are the events with only writes and reads added after them.
pub(crate) open spec fn adds_only_accesses(
    events: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
) -> bool {
    &&& events.len() <= longer.len()
    &&& longer.take(events.len() as int) == events
    &&& forall|index: int|
        events.len() <= index < longer.len() ==> #[trigger] longer[index] is Write
            || longer[index] is Read
}

/// What is kept in the memory write logs: a writer's whole log, or the allocation's other identities.
// VERUS: the plain build keeps a proof-only type but erases the proof code that names it, so the unnamed cases are allowed.
#[allow(dead_code, reason = "only proof code names the cases, and the plain build has none")]
pub(crate) ghost enum KeptLog {
    /// The writer's log as it is right now.
    Whole(MemoryWriterIdentifier),
    /// The identities of what the allocation's logs themselves knows and of its assignments, which are kept once and never change.
    Identities(Loc, Loc),
}

/// The logs of every writer of one allocation as this crate keeps them, with the identities kept in them.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct TrackedMemoryWriteLogs {
    tracked logs: GhostMapAuth<KeptLog, WriterEventLog>,
    /// The writers that have a log, and the identifier that no writer has.
    ghost writers: Set<MemoryWriterIdentifier>,
    /// The number that the next new writer of the allocation is given.
    ghost next_writer: nat,
    /// The identities kept in these logs, once they are.
    ghost identities: Option<(Loc, Loc)>,
}

impl TrackedMemoryWriteLogs {
    /// Whether the logs are consistent, each writer got its identifier here, and the allocation's own entry is there.
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& logs_are_consistent(self@)
        &&& self.writers.contains(identifier_of_no_writer())
        &&& forall|writer: MemoryWriterIdentifier|
            self.writers.contains(writer) <==> #[trigger] self.logs@.contains_key(
                KeptLog::Whole(writer),
            )
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.writers.contains(writer) ==> writer.0 < self.next_writer
        &&& forall|hand_overs: Loc, assignments: Loc| #[trigger]
            self.logs@.contains_key(KeptLog::Identities(hand_overs, assignments))
                ==> self.identities == Some((hand_overs, assignments))
    }

    /// The identity of these memory write logs, which every writer log in them has.
    pub(crate) closed spec fn id(self) -> Loc {
        self.logs.id()
    }

    /// Every writer's log, open or sealed, as it is right now.
    pub(crate) closed spec fn view(self) -> WriterEventLogs {
        Map::new(
            self.writers.remove(identifier_of_no_writer()),
            |writer: MemoryWriterIdentifier| self.logs@.index(KeptLog::Whole(writer)),
        )
    }

    /// The identifier that the next new writer is given.
    pub(crate) closed spec fn next_writer(self) -> MemoryWriterIdentifier {
        MemoryWriterIdentifier(self.next_writer)
    }

    /// The identities of what the allocation's logs themselves knows and of its assignments, once they are kept in these logs.
    pub(crate) closed spec fn identities(self) -> Option<(Loc, Loc)> {
        self.identities
    }

    /// Shows that the logs are consistent and have no log for the next new writer or under the identifier that no writer has.
    pub(crate) proof fn lemma_is_consistent(tracked &self)
        ensures
            logs_are_consistent(self@),
            !self@.contains_key(self.next_writer()),
            !self@.contains_key(identifier_of_no_writer()),
            self.next_writer() != identifier_of_no_writer(),
    {
        use_type_invariant(self);
    }

    /// Makes the memory write logs of an allocation, which no writer has a log in yet, and the allocation's own entry in them.
    pub(crate) proof fn new() -> (tracked logs: (Self, GhostPointsTo<KeptLog, WriterEventLog>))
        ensures
            logs.0@ == WriterEventLogs::empty(),
            logs.0.identities() is None,
            logs.1.id() == logs.0.id(),
            logs.1.key() == KeptLog::Whole(identifier_of_no_writer()),
    {
        let tracked (mut logs, _) = GhostMapAuth::new(Map::empty());
        let tracked own = logs.insert(
            KeptLog::Whole(identifier_of_no_writer()),
            WriterEventLog(Seq::empty()),
        );
        own.lemma_view();
        let made = TrackedMemoryWriteLogs {
            logs,
            writers: set![identifier_of_no_writer()],
            next_writer: 1,
            identities: None,
        };
        assert(made@ =~= WriterEventLogs::empty());
        assert(is_ranked(
            WriterEventLogs::empty(),
            |writer: MemoryWriterIdentifier, index: int| 0int,
            0int,
        ));
        (
            TrackedMemoryWriteLogs {
                logs,
                writers: set![identifier_of_no_writer()],
                next_writer: 1,
                identities: None,
            },
            own,
        )
    }

    /// Keeps the identities of what the allocation's logs themselves knows and of its assignments in these logs, once and for good.
    pub(crate) proof fn keep_identities(
        tracked &mut self,
        hand_overs: Loc,
        assignments: Loc,
    ) -> (tracked kept: GhostPersistentPointsTo<KeptLog, WriterEventLog>)
        requires
            old(self).identities() is None,
        ensures
            kept.id() == old(self).id(),
            kept.key() == KeptLog::Identities(hand_overs, assignments),
            final(self).id() == old(self).id(),
            final(self)@ == old(self)@,
            final(self).next_writer() == old(self).next_writer(),
            final(self).identities() == Some((hand_overs, assignments)),
    {
        let tracked (mut taken, _) = Self::new();
        vstd::modes::tracked_swap(self, &mut taken);
        use_type_invariant(&taken);
        let tracked TrackedMemoryWriteLogs { mut logs, writers, next_writer, identities: _ } =
            taken;
        let tracked kept = logs.insert(
            KeptLog::Identities(hand_overs, assignments),
            WriterEventLog(Seq::empty()),
        );
        kept.lemma_view();
        let tracked kept = kept.persist();
        kept.lemma_view();
        let after = TrackedMemoryWriteLogs {
            logs,
            writers,
            next_writer,
            identities: Some((hand_overs, assignments)),
        };
        assert(after@ =~= old(self)@);
        *self =
        TrackedMemoryWriteLogs {
            logs,
            writers,
            next_writer,
            identities: Some((hand_overs, assignments)),
        };
        kept
    }

    /// Shows that identities kept in these logs are the ones these logs have.
    pub(crate) proof fn lemma_identities_agree(
        tracked &self,
        tracked kept: &GhostPersistentPointsTo<KeptLog, WriterEventLog>,
    )
        requires
            kept.id() == self.id(),
            kept.key() is Identities,
        ensures
            self.identities() == Some((kept.key()->Identities_0, kept.key()->Identities_1)),
    {
        use_type_invariant(self);
        kept.agree(&self.logs);
    }

    /// Gives the allocation a new writer, whose log starts with the hand-over that started it.
    pub(crate) proof fn add_writer(tracked &mut self, event: WriterEvent) -> (tracked log:
        OpenWriterLog)
        requires
            may_append(old(self)@, old(self).next_writer(), event),
        ensures
            log.writer() == old(self).next_writer(),
            log.is_log_in(*final(self)),
            log.contents()@ == seq![event],
            final(self).id() == old(self).id(),
            final(self).identities() == old(self).identities(),
            final(self)@ == old(self)@.insert(log.writer(), log.contents()),
    {
        let tracked (mut taken, _) = Self::new();
        vstd::modes::tracked_swap(self, &mut taken);
        use_type_invariant(&taken);
        let tracked TrackedMemoryWriteLogs { mut logs, writers, next_writer, identities } = taken;
        let writer = MemoryWriterIdentifier(next_writer);
        let contents = WriterEventLog(seq![event]);
        lemma_append_keeps_consistent(old(self)@, writer, event);
        assert(Seq::<WriterEvent>::empty().push(event) =~= seq![event]);
        let tracked log = logs.insert(KeptLog::Whole(writer), contents);
        log.lemma_view();
        let after = TrackedMemoryWriteLogs {
            logs,
            writers: writers.insert(writer),
            next_writer: next_writer + 1,
            identities,
        };
        assert(after@ =~= old(self)@.insert(writer, contents));
        *self =
        TrackedMemoryWriteLogs {
            logs,
            writers: writers.insert(writer),
            next_writer: next_writer + 1,
            identities,
        };
        OpenWriterLog { log }
    }

    /// Returns the known logs of these logs that know no log yet, which sealed logs are added to.
    pub(crate) proof fn no_known_logs(tracked &self) -> (tracked known: KnownLogs)
        ensures
            known.id() == self.id(),
            known@ == WriterEventLogs::empty(),
    {
        let tracked known = KnownLogs { kept: self.logs.empty().persist(), sealed: Set::empty() };
        assert(known@ =~= WriterEventLogs::empty());
        known
    }

    /// Shows that each known log is that writer's whole log in these logs.
    pub(crate) proof fn lemma_known_logs_agree(tracked &self, tracked known: &KnownLogs)
        requires
            known.id() == self.id(),
        ensures
            logs_extend(self@, known@),
    {
        use_type_invariant(self);
        use_type_invariant(known);
        known.kept.agree(&self.logs);
        assert forall|writer: MemoryWriterIdentifier| #[trigger]
            known@.contains_key(writer) implies self@.contains_key(writer) && known@.index(
            writer,
        )@.is_prefix_of(self@.index(writer)@) && (known@.index(writer).is_sealed() ==> self@.index(
            writer,
        ) == known@.index(writer)) by {
            assert(self.logs@.contains_key(KeptLog::Whole(writer)));
        }
    }
}

/// What is known of the logs of one allocation: sealed logs in full.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct KnownLogs {
    tracked kept: GhostPersistentSubmap<KeptLog, WriterEventLog>,
    /// The writers whose sealed log is known in full.
    ghost sealed: Set<MemoryWriterIdentifier>,
}

impl KnownLogs {
    /// Whether the whole log of each known writer is kept, each kept whole log is sealed, and none is of the identifier that no writer has.
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& !self.sealed.contains(identifier_of_no_writer())
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.sealed.contains(writer) ==> self.kept@.contains_key(KeptLog::Whole(writer))
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.kept@.contains_key(KeptLog::Whole(writer)) ==> self.kept@.index(
                KeptLog::Whole(writer),
            ).is_sealed()
    }

    /// The identity of the memory write logs these are logs of.
    pub(crate) closed spec fn id(self) -> Loc {
        self.kept.id()
    }

    /// What is known of each writer's log, which is all of it.
    pub(crate) closed spec fn view(self) -> WriterEventLogs {
        Map::new(
            self.sealed,
            |writer: MemoryWriterIdentifier| self.kept@.index(KeptLog::Whole(writer)),
        )
    }

    /// Shows that every known log is sealed.
    pub(crate) proof fn lemma_knows_only_sealed_logs(tracked &self)
        ensures
            forall|writer: MemoryWriterIdentifier| #[trigger]
                self@.contains_key(writer) ==> self@.index(writer).is_sealed(),
    {
        use_type_invariant(self);
    }

    /// Returns a second copy of the known logs.
    pub(crate) proof fn duplicate(tracked &self) -> (tracked known: Self)
        ensures
            known.id() == self.id(),
            known@ == self@,
    {
        use_type_invariant(self);
        KnownLogs { kept: self.kept.duplicate(), sealed: self.sealed }
    }

    /// Adds a sealed log, which then is known in full.
    pub(crate) proof fn add_sealed(
        tracked &mut self,
        tracked sealed: GhostPersistentPointsTo<KeptLog, WriterEventLog>,
    )
        requires
            sealed.id() == old(self).id(),
            sealed.key() is Whole,
            sealed.key() != KeptLog::Whole(identifier_of_no_writer()),
            sealed.value().is_sealed(),
        ensures
            final(self).id() == old(self).id(),
            final(self)@ == old(self)@.insert(sealed.key()->Whole_0, sealed.value()),
    {
        use_type_invariant(&*self);
        sealed.lemma_view();
        self.kept.combine_points_to(sealed);
        self.sealed = self.sealed.insert(sealed.key()->Whole_0);
        assert(self@ =~= old(self)@.insert(sealed.key()->Whole_0, sealed.value()));
    }

    /// Returns the known logs with only the one sealed log of the writer.
    pub(crate) proof fn only(tracked &self, writer: MemoryWriterIdentifier) -> (tracked known: Self)
        requires
            self@.contains_key(writer),
        ensures
            known.id() == self.id(),
            known@ == Map::<MemoryWriterIdentifier, WriterEventLog>::empty().insert(
                writer,
                self@.index(writer),
            ),
    {
        use_type_invariant(self);
        let tracked known = KnownLogs { kept: self.kept.duplicate(), sealed: set![writer] };
        assert(known@ =~= Map::<MemoryWriterIdentifier, WriterEventLog>::empty().insert(
            writer,
            self@.index(writer),
        ));
        known
    }

    /// Adds every sealed log of the other known logs.
    pub(crate) proof fn add_sealed_logs(tracked &mut self, tracked other: Self)
        requires
            other.id() == old(self).id(),
        ensures
            final(self).id() == old(self).id(),
            final(self)@ == old(self)@.union_prefer_right(other@),
    {
        use_type_invariant(&*self);
        use_type_invariant(&other);
        let tracked KnownLogs { kept, sealed } = other;
        self.kept.combine(kept);
        self.sealed = self.sealed.union(sealed);
        assert(self@ =~= old(self)@.union_prefer_right(other@));
    }
}

/// Shows that the latest checkpoint has no checkpoint after it, and that an added event moves it only when the event is one.
pub(crate) proof fn lemma_last_checkpoint(events: Seq<WriterEvent>, event: WriterEvent)
    ensures
        -1 <= last_checkpoint(events) < events.len(),
        last_checkpoint(events) >= 0 ==> events[last_checkpoint(events)] is Checkpoint,
        forall|index: int|
            last_checkpoint(events) < index < events.len() ==> !(
            #[trigger] events[index] is Checkpoint),
        last_checkpoint(events.push(event)) == if event is Checkpoint {
            events.len() as int
        } else {
            last_checkpoint(events)
        },
    decreases events.len(),
{
    assert(events.push(event).drop_last() =~= events);
    if events.len() > 0 {
        lemma_last_checkpoint(events.drop_last(), event);
        assert forall|index: int| last_checkpoint(events) < index < events.len() implies !(
        #[trigger] events[index] is Checkpoint) by {
            if index < events.len() - 1 {
                assert(events.drop_last()[index] == events[index]);
            }
        }
    }
}

/// Shows that a writer's latest checkpoint counts only events in the logs.
pub(crate) proof fn lemma_counts_are_bounded(logs: WriterEventLogs, writer: MemoryWriterIdentifier)
    requires
        logs_are_consistent(logs),
        logs.contains_key(writer),
    ensures
        forall|other: MemoryWriterIdentifier| #[trigger]
            count(logs.index(writer).counts(), other) > 0 ==> logs.contains_key(other) && count(
                logs.index(writer).counts(),
                other,
            ) <= logs.index(other)@.len(),
{
    let events = logs.index(writer)@;
    lemma_last_checkpoint(events, WriterEvent::Seal);
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        count(logs.index(writer).counts(), other) > 0 implies logs.contains_key(other) && count(
        logs.index(writer).counts(),
        other,
    ) <= logs.index(other)@.len() by {
        assert(checkpoint_count(events[last_checkpoint(events)], other) > 0);
    }
}

/// The logs with one more event at the end of the writer's log, which begins with it when the writer has no log.
pub(crate) open spec fn appended(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> WriterEventLogs {
    logs.insert(
        writer,
        WriterEventLog(
            if logs.contains_key(writer) {
                logs.index(writer)@
            } else {
                Seq::empty()
            }.push(event),
        ),
    )
}

/// Whether the writer's latest checkpoint was made with exclusive access, so that a read it makes now fixes its byte.
pub(crate) open spec fn latest_is_exclusive(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
) -> bool {
    follows_exclusive_checkpoint(logs, writer, logs.index(writer)@.len() as int)
}

/// Shows that the events before an index, at most the length, are the same with one more event at the end.
pub(crate) proof fn lemma_take_of_push(events: Seq<WriterEvent>, event: WriterEvent, index: int)
    requires
        0 <= index <= events.len(),
    ensures
        events.push(event).take(index) == events.take(index),
        events.take(events.len() as int) == events,
{
    assert(events.push(event).take(index) =~= events.take(index));
    assert(events.take(events.len() as int) =~= events);
}

/// Shows that the latest checkpoint before an index is a checkpoint before it, when there is one.
pub(crate) proof fn lemma_last_checkpoint_before(events: Seq<WriterEvent>, index: int)
    requires
        0 <= index <= events.len(),
    ensures
        -1 <= last_checkpoint(events.take(index)) < index,
        last_checkpoint(events.take(index)) >= 0 ==> events[last_checkpoint(
            events.take(index),
        )] is Checkpoint,
        forall|later: int|
            last_checkpoint(events.take(index)) < later < index ==> !(
            #[trigger] events[later] is Checkpoint),
{
    let taken = events.take(index);
    lemma_last_checkpoint(taken, WriterEvent::Seal);
    if last_checkpoint(taken) >= 0 {
        assert(taken[last_checkpoint(taken)] == events[last_checkpoint(taken)]);
    }
    assert forall|later: int| last_checkpoint(taken) < later < index implies !(
    #[trigger] events[later] is Checkpoint) by {
        assert(taken[later] == events[later]);
    }
}

/// Shows that one more event that may be added keeps whether a checkpoint was made with exclusive access, which only a new log may take away.
pub(crate) proof fn lemma_append_keeps_exclusive(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
    other: MemoryWriterIdentifier,
    checkpoint: int,
)
    requires
        logs_are_consistent(logs),
        logs.contains_key(writer) ==> !logs.index(writer).is_sealed(),
        is_checkpoint_at(logs, other, checkpoint),
    ensures
        is_checkpoint_at(appended(logs, writer, event), other, checkpoint),
        is_exclusive_checkpoint(appended(logs, writer, event), other, checkpoint)
            ==> is_exclusive_checkpoint(logs, other, checkpoint),
        logs.contains_key(writer) ==> is_exclusive_checkpoint(
            appended(logs, writer, event),
            other,
            checkpoint,
        ) == is_exclusive_checkpoint(logs, other, checkpoint),
        !logs.contains_key(writer) && checkpoint_count(event, other) > checkpoint
            ==> is_exclusive_checkpoint(appended(logs, writer, event), other, checkpoint)
            == is_exclusive_checkpoint(logs, other, checkpoint),
{
    let after = appended(logs, writer, event);
    let before = if logs.contains_key(writer) {
        logs.index(writer)@
    } else {
        Seq::<WriterEvent>::empty()
    };
    let counts = logs.index(other)@[checkpoint]->Checkpoint_counts;
    assert(after.index(other)@[checkpoint] == logs.index(other)@[checkpoint]);
    if logs.contains_key(writer) {
        assert(is_checkpoint_at(logs, writer, 0));
        assert(after.index(writer)@[0] == logs.index(writer)@[0]);
    }
    assert forall|third: MemoryWriterIdentifier|
        logs.contains_key(third) && third != other && #[trigger] count(counts, third)
            > 0 implies count(counts, third) <= logs.index(third)@.len() by {
        assert(checkpoint_count(logs.index(other)@[checkpoint], third) > 0);
    }
    if is_exclusive_checkpoint(after, other, checkpoint) {
        assert forall|third: MemoryWriterIdentifier| #[trigger]
            logs.contains_key(third) && third != other implies {
            ||| logs.index(third).is_sealed() && count(counts, third) == logs.index(third)@.len()
            ||| count(logs.index(third)@[0]->Checkpoint_counts, other) > checkpoint
        } by {
            assert(after.contains_key(third));
            if third == writer {
                if after.index(third).is_sealed() && count(counts, third) == after.index(
                    third,
                )@.len() {
                    assert(after.index(writer)@.last() == event);
                    assert(event is Seal);
                    assert(after.index(writer)@.len() == logs.index(writer)@.len() + 1);
                    assert(false);
                }
            }
        }
    }
    if logs.contains_key(writer) && is_exclusive_checkpoint(logs, other, checkpoint) {
        assert forall|third: MemoryWriterIdentifier| #[trigger]
            after.contains_key(third) && third != other implies {
            ||| after.index(third).is_sealed() && count(counts, third) == after.index(third)@.len()
            ||| count(after.index(third)@[0]->Checkpoint_counts, other) > checkpoint
        } by {
            assert(logs.contains_key(third));
            if third == writer {
                assert(!logs.index(writer).is_sealed());
            }
        }
    }
    if !logs.contains_key(writer) && checkpoint_count(event, other) > checkpoint
        && is_exclusive_checkpoint(logs, other, checkpoint) {
        assert forall|third: MemoryWriterIdentifier| #[trigger]
            after.contains_key(third) && third != other implies {
            ||| after.index(third).is_sealed() && count(counts, third) == after.index(third)@.len()
            ||| count(after.index(third)@[0]->Checkpoint_counts, other) > checkpoint
        } by {
            if third == writer {
                assert(after.index(writer)@[0] == event);
            } else {
                assert(logs.contains_key(third));
            }
        }
    }
}

/// Shows that one more event that may be added keeps whether an earlier event was made with exclusive access, which only a new log may take away.
pub(crate) proof fn lemma_append_keeps_following_exclusive_checkpoint(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
    other: MemoryWriterIdentifier,
    index: int,
)
    requires
        logs_are_consistent(logs),
        logs.contains_key(writer) ==> !logs.index(writer).is_sealed(),
        logs.contains_key(other),
        0 <= index <= logs.index(other)@.len(),
    ensures
        follows_exclusive_checkpoint(appended(logs, writer, event), other, index)
            ==> follows_exclusive_checkpoint(logs, other, index),
        logs.contains_key(writer) ==> follows_exclusive_checkpoint(
            appended(logs, writer, event),
            other,
            index,
        ) == follows_exclusive_checkpoint(logs, other, index),
        !logs.contains_key(writer) && checkpoint_count(event, other) >= index
            ==> follows_exclusive_checkpoint(appended(logs, writer, event), other, index)
            == follows_exclusive_checkpoint(logs, other, index),
{
    let after = appended(logs, writer, event);
    let events = logs.index(other)@;
    if other == writer {
        lemma_take_of_push(events, event, index);
    } else {
        assert(after.index(other) == logs.index(other));
    }
    assert(after.index(other)@.take(index) == events.take(index));
    let checkpoint = last_checkpoint(events.take(index));
    lemma_last_checkpoint_before(events, index);
    if checkpoint >= 0 {
        lemma_append_keeps_exclusive(logs, writer, event, other, checkpoint);
    }
}

/// Shows that one more event that may be added keeps whether each earlier event fixes a byte, and keeps every write.
pub(crate) proof fn lemma_append_keeps_fixed(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
)
    requires
        logs_are_consistent(logs),
        may_append(logs, writer, event),
    ensures
        forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) ==> has_event_at(
                appended(logs, writer, event),
                other,
                index,
            ) && appended(logs, writer, event).index(other)@[index] == logs.index(other)@[index],
        forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(appended(logs, writer, event), other, index) ==> has_event_at(
                logs,
                other,
                index,
            ) || (other == writer && index == if logs.contains_key(writer) {
                logs.index(writer)@.len() as int
            } else {
                0
            }),
        forall|
            other: MemoryWriterIdentifier,
            index: int,
            allocation: MemoryAllocation,
            position: nat,
        |
            has_event_at(logs, other, index) && (#[trigger] fixed_value(
                appended(logs, writer, event),
                other,
                index,
                allocation,
                position,
            )) is Some ==> fixed_value(logs, other, index, allocation, position) == fixed_value(
                appended(logs, writer, event),
                other,
                index,
                allocation,
                position,
            ),
        logs.contains_key(writer) ==> forall|
            other: MemoryWriterIdentifier,
            index: int,
            allocation: MemoryAllocation,
            position: nat,
        |
            has_event_at(logs, other, index) ==> #[trigger] fixed_value(
                appended(logs, writer, event),
                other,
                index,
                allocation,
                position,
            ) == fixed_value(logs, other, index, allocation, position),
        forall|allocation: MemoryAllocation, position: nat, value: u8| #[trigger]
            is_written(logs, allocation, position, value) ==> is_written(
                appended(logs, writer, event),
                allocation,
                position,
                value,
            ),
        !(event is Write) ==> forall|allocation: MemoryAllocation, position: nat, value: u8|
         #[trigger]
            is_written(appended(logs, writer, event), allocation, position, value) ==> is_written(
                logs,
                allocation,
                position,
                value,
            ),
{
    let after = appended(logs, writer, event);
    let length = if logs.contains_key(writer) {
        logs.index(writer)@.len() as int
    } else {
        0
    };
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, other, index) implies has_event_at(after, other, index) && after.index(
        other,
    )@[index] == logs.index(other)@[index] by {}
    assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(after, other, index) implies has_event_at(logs, other, index) || (other
        == writer && index == length) by {}
    assert forall|
        other: MemoryWriterIdentifier,
        index: int,
        allocation: MemoryAllocation,
        position: nat,
    |
        has_event_at(logs, other, index) && (#[trigger] fixed_value(
            after,
            other,
            index,
            allocation,
            position,
        )) is Some implies fixed_value(logs, other, index, allocation, position) == fixed_value(
        after,
        other,
        index,
        allocation,
        position,
    ) by {
        lemma_append_keeps_following_exclusive_checkpoint(logs, writer, event, other, index);
    }
    if logs.contains_key(writer) {
        assert forall|
            other: MemoryWriterIdentifier,
            index: int,
            allocation: MemoryAllocation,
            position: nat,
        |
            has_event_at(logs, other, index) implies #[trigger] fixed_value(
            after,
            other,
            index,
            allocation,
            position,
        ) == fixed_value(logs, other, index, allocation, position) by {
            lemma_append_keeps_following_exclusive_checkpoint(logs, writer, event, other, index);
        }
    }
    assert forall|allocation: MemoryAllocation, position: nat, value: u8| #[trigger]
        is_written(logs, allocation, position, value) implies is_written(
        after,
        allocation,
        position,
        value,
    ) by {
        let (other, index) = choose|other: MemoryWriterIdentifier, index: int| #[trigger]
            has_event_at(logs, other, index) && logs.index(other)@[index] is Write && fixed_value(
                logs,
                other,
                index,
                allocation,
                position,
            ) == Some(value);
        assert(has_event_at(after, other, index));
        assert(fixed_value(after, other, index, allocation, position) == Some(value));
    }
    if !(event is Write) {
        assert forall|allocation: MemoryAllocation, position: nat, value: u8| #[trigger]
            is_written(after, allocation, position, value) implies is_written(
            logs,
            allocation,
            position,
            value,
        ) by {
            let (other, index) = choose|other: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(after, other, index) && after.index(other)@[index] is Write
                    && fixed_value(after, other, index, allocation, position) == Some(value);
            assert(has_event_at(logs, other, index));
            assert(fixed_value(logs, other, index, allocation, position) == Some(value));
        }
    }
}

/// Shows that adding an event that may be added keeps the logs consistent.
pub(crate) proof fn lemma_append_keeps_consistent(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
)
    requires
        logs_are_consistent(logs),
        may_append(logs, writer, event),
    ensures
        logs_are_consistent(appended(logs, writer, event)),
{
    let before = if logs.contains_key(writer) {
        logs.index(writer)@
    } else {
        Seq::<WriterEvent>::empty()
    };
    let after = appended(logs, writer, event);
    let length = before.len() as int;
    lemma_last_checkpoint(before, event);
    let (rank, bound) = choose|rank: spec_fn(MemoryWriterIdentifier, int) -> int, bound: int|
        is_ranked(logs, rank, bound);
    let longer_rank = |other: MemoryWriterIdentifier, index: int|
        if other == writer && index == length {
            bound
        } else {
            rank(other, index)
        };
    assert forall|other: MemoryWriterIdentifier, index: int|
        after.contains_key(other) && 0 <= index < after.index(
            other,
        )@.len() implies #[trigger] after.index(other)@[index] == if other == writer && index
        == length {
        event
    } else {
        logs.index(other)@[index]
    } by {}
    assert(is_ranked(after, longer_rank, bound + 1));
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        after.contains_key(other) implies is_checkpoint_at(after, other, 0) by {
        if other != writer || logs.contains_key(writer) {
            assert(is_checkpoint_at(logs, other, 0));
            assert(after.index(other)@[0] == logs.index(other)@[0]);
        } else {
            assert(after.index(other)@[0] == event);
        }
    }
    assert forall|
        reader: MemoryWriterIdentifier,
        index: int,
        other: MemoryWriterIdentifier,
        checkpoint: int,
    | #[trigger]
        has_event_at(after, reader, index) && #[trigger] is_checkpoint_at(after, other, checkpoint)
            && other != reader && after.index(reader)@[index] is Read && count(
            after.index(other)@[0]->Checkpoint_counts,
            reader,
        ) > last_checkpoint(after.index(reader)@.take(index)) implies checkpoint_count(
        after.index(other)@[checkpoint],
        reader,
    ) > index by {
        assert(after.index(other)@[checkpoint] is Checkpoint);
        if reader == writer && index == length {
            // A read comes after a latest checkpoint that no other log's first checkpoint passed.
            lemma_take_of_push(before, event, index);
            assert(after.index(reader)@.take(index) == logs.index(writer)@);
            assert(logs.contains_key(other) && other != writer);
            assert(after.index(other) == logs.index(other));
            assert(is_checkpoint_at(logs, other, 0));
            assert(checkpoint_count(logs.index(other)@[0], writer) <= last_checkpoint(
                logs.index(writer)@,
            ));
        } else {
            assert(has_event_at(logs, reader, index));
            assert(after.index(reader)@[index] == logs.index(reader)@[index]);
            if reader == writer {
                lemma_take_of_push(before, event, index);
            } else {
                assert(after.index(reader) == logs.index(reader));
            }
            assert(after.index(reader)@.take(index) == logs.index(reader)@.take(index));
            if other == writer && checkpoint == length {
                assert(after.index(writer)@[checkpoint] == event);
                if logs.contains_key(writer) {
                    assert(after.index(writer)@[0] == logs.index(writer)@[0]);
                } else {
                    assert(after.index(writer)@[0] == event);
                }
                assert(checkpoint_count(first_event(logs, writer, event), reader) > last_checkpoint(
                    logs.index(reader)@.take(index),
                ));
            } else {
                assert(is_checkpoint_at(logs, other, checkpoint));
                assert(after.index(other)@[checkpoint] == logs.index(other)@[checkpoint]);
                assert(is_checkpoint_at(logs, other, 0));
                assert(after.index(other)@[0] == logs.index(other)@[0]);
            }
        }
    }
    assert forall|
        follower: MemoryWriterIdentifier,
        checkpoint: int,
        other: MemoryWriterIdentifier,
        index: int,
    | #[trigger]
        is_checkpoint_at(after, follower, checkpoint) && #[trigger] has_event_at(
            after,
            other,
            index,
        ) && (index < checkpoint_count(after.index(follower)@[checkpoint], other) || (other
            == follower && index < checkpoint)) implies is_at_or_before_epoch(
        after.index(other)@[index],
        after.index(follower)@[checkpoint]->Checkpoint_policy_epoch,
    ) by {
        assert(after.index(follower)@[checkpoint] is Checkpoint);
        let counted = checkpoint_count(after.index(follower)@[checkpoint], other);
        if follower == writer && checkpoint == length {
            assert(counted == checkpoint_count(event, other));
        } else {
            assert(is_checkpoint_at(logs, follower, checkpoint));
            assert(counted == checkpoint_count(logs.index(follower)@[checkpoint], other));
        }
        assert(has_event_at(logs, other, index));
    }
    // A count made before keeps its sealed log, or its exclusive run, which a new log counts in full.
    assert forall|follower: MemoryWriterIdentifier, checkpoint: int, other: MemoryWriterIdentifier|
        is_checkpoint_at(after, follower, checkpoint) && other != follower && #[trigger] checkpoint_count(
            after.index(follower)@[checkpoint],
            other,
        ) > 0 implies {
        let counted = checkpoint_count(after.index(follower)@[checkpoint], other);
        ||| checkpoint > 0 && after.index(other).is_sealed() && counted == after.index(other)@.len()
        ||| follows_exclusive_checkpoint(after, other, counted as int)
    } by {
        let counted = checkpoint_count(after.index(follower)@[checkpoint], other);
        if !(follower == writer && checkpoint == length) {
            assert(is_checkpoint_at(logs, follower, checkpoint));
            assert(after.index(follower)@[checkpoint] == logs.index(follower)@[checkpoint]);
            assert(checkpoint_count(logs.index(follower)@[checkpoint], other) == counted);
            assert(logs.contains_key(other) && counted <= logs.index(other)@.len());
            if checkpoint > 0 && logs.index(other).is_sealed() && counted == logs.index(
                other,
            )@.len() {
                assert(other != writer || !logs.contains_key(writer));
                assert(after.index(other) == logs.index(other));
            } else {
                assert(follows_exclusive_checkpoint(logs, other, counted as int));
                lemma_append_keeps_following_exclusive_checkpoint(
                    logs,
                    writer,
                    event,
                    other,
                    counted as int,
                );
                if !logs.contains_key(writer) {
                    assert(checkpoint_count(event, other) >= counted);
                }
            }
        } else {
            assert(after.index(writer)@[length] == event);
            if logs.contains_key(writer) {
                assert(is_checkpoint_at(logs, writer, 0));
            }
        }
    }
}

/// Shows that writes and reads added after a log keep its latest checkpoint, and keep it open.
pub(crate) proof fn lemma_accesses_keep_checkpoint(log: WriterEventLog, longer: WriterEventLog)
    requires
        adds_only_accesses(log@, longer@),
    ensures
        last_checkpoint(longer@) == last_checkpoint(log@),
        longer.counts() == log.counts(),
        !log.is_sealed() ==> !longer.is_sealed(),
    decreases longer@.len(),
{
    let (events, length) = (longer@, log@.len() as int);
    lemma_last_checkpoint(log@, WriterEvent::Seal);
    if events.len() == length {
        assert(events =~= events.take(length));
    } else {
        let shorter = WriterEventLog(events.drop_last());
        assert(shorter@.take(length) =~= events.take(length));
        assert forall|index: int|
            length <= index < shorter@.len() implies #[trigger] shorter@[index] is Write
            || shorter@[index] is Read by {
            assert(shorter@[index] == events[index]);
        }
        lemma_accesses_keep_checkpoint(log, shorter);
        lemma_last_checkpoint(shorter@, events.last());
        assert(shorter@.push(events.last()) =~= events);
        assert(events[events.len() - 1] is Write || events[events.len() - 1] is Read);
        let checkpoint = last_checkpoint(log@);
        if checkpoint >= 0 {
            assert(events.take(length)[checkpoint] == events[checkpoint]);
        }
    }
}

/// One open writer's own entry of the logs as this crate keeps it, which nobody else adds to.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct OpenWriterLog {
    tracked log: GhostPointsTo<KeptLog, WriterEventLog>,
}

impl OpenWriterLog {
    /// Whether the log is a writer's whole log, which is open, and is not the allocation's own entry.
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& self.log.key() is Whole && self.log.key() != KeptLog::Whole(identifier_of_no_writer())
        &&& !self.log.value().is_sealed()
    }

    /// The writer whose log this is.
    pub(crate) closed spec fn writer(self) -> MemoryWriterIdentifier {
        self.log.key()->Whole_0
    }

    /// Everything that happened in the writer's log, in order.
    pub(crate) closed spec fn contents(self) -> WriterEventLog {
        self.log.value()
    }

    /// The identity of the memory write logs this log is in.
    pub(crate) closed spec fn id(self) -> Loc {
        self.log.id()
    }

    pub(crate) open spec fn is_log_in(self, logs: TrackedMemoryWriteLogs) -> bool {
        self.id() == logs.id()
    }

    /// Whether this is a log in the memory write logs with the given identity.
    pub(crate) open spec fn is_log_of(self, write_logs: Loc) -> bool {
        self.id() == write_logs
    }

    /// Whether this log is the earlier one with the event added, and the logs are the earlier ones with this whole log as the writer's.
    pub(crate) open spec fn has_added(
        self,
        logs: TrackedMemoryWriteLogs,
        before: OpenWriterLog,
        logs_before: TrackedMemoryWriteLogs,
        event: WriterEvent,
    ) -> bool {
        &&& self.is_log_in(logs) && self.writer() == before.writer()
        &&& self.contents() == WriterEventLog(before.contents()@.push(event))
        &&& logs.id() == logs_before.id() && logs.next_writer() == logs_before.next_writer()
        &&& logs.identities() == logs_before.identities()
        &&& logs@ == logs_before@.insert(self.writer(), self.contents())
    }

    /// Adds an event that may be added and is not the seal to the end of the log, in the memory write logs.
    pub(crate) proof fn append(
        tracked &mut self,
        tracked logs: &mut TrackedMemoryWriteLogs,
        event: WriterEvent,
    )
        requires
            old(self).is_log_in(*old(logs)),
            !(event is Seal),
            may_append(old(logs)@, old(self).writer(), event),
        ensures
            final(self).has_added(*final(logs), *old(self), *old(logs), event),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        use_type_invariant(&*logs);
        use_type_invariant(&*self);
        let writer = self.writer();
        lemma_append_keeps_consistent(logs@, writer, event);
        let longer = WriterEventLog(self.log.value()@.push(event));
        assert(longer@.last() == event && !longer.is_sealed());
        let after = logs.logs@.union_prefer_right(map![KeptLog::Whole(writer) => longer]);
        assert(Map::new(
            logs.writers.remove(identifier_of_no_writer()),
            |other: MemoryWriterIdentifier| after.index(KeptLog::Whole(other)),
        ) =~= logs@.insert(writer, longer));
        self.log.update(&mut logs.logs, longer);
    }

    /// Records the given write into the appropriately memory writer scoped log.
    pub(crate) proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut TrackedMemoryWriteLogs,
        write: ByteValue,
    )
        requires
            old(self).is_log_in(*old(logs)),
        ensures
            final(self).has_added(*final(logs), *old(self), *old(logs), WriterEvent::Write(write)),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        self.append(logs, WriterEvent::Write(write));
    }

    /// Records the writer's read of the value, which may come only after a latest checkpoint that no other log passed.
    pub(crate) proof fn observe_read(
        tracked &mut self,
        tracked logs: &mut TrackedMemoryWriteLogs,
        read: ByteValue,
    )
        requires
            old(self).is_log_in(*old(logs)),
            latest_is_unpassed(old(logs)@, old(self).writer()),
        ensures
            final(self).has_added(*final(logs), *old(self), *old(logs), WriterEvent::Read(read)),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        self.append(logs, WriterEvent::Read(read));
    }

    /// Seals the writer's log, which as a sealed log of the memory write logs never changes again.
    pub(crate) proof fn observe_seal(
        tracked self,
        tracked logs: &mut TrackedMemoryWriteLogs,
    ) -> (tracked sealed: GhostPersistentPointsTo<KeptLog, WriterEventLog>)
        requires
            self.is_log_in(*old(logs)),
        ensures
            sealed.id() == old(logs).id(),
            sealed@ == (
                KeptLog::Whole(self.writer()),
                WriterEventLog(self.contents()@.push(WriterEvent::Seal)),
            ),
            self.writer() != identifier_of_no_writer(),
            final(logs).id() == old(logs).id(),
            final(logs).next_writer() == old(logs).next_writer(),
            final(logs).identities() == old(logs).identities(),
            final(logs)@ == old(logs)@.insert(self.writer(), sealed@.1),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        let (writer, events) = (self.writer(), self.contents()@);
        lemma_last_checkpoint(events, WriterEvent::Seal);
        lemma_append_keeps_consistent(logs@, writer, WriterEvent::Seal);
        let sealed = WriterEventLog(events.push(WriterEvent::Seal));
        use_type_invariant(&*logs);
        use_type_invariant(&self);
        let tracked OpenWriterLog { mut log } = self;
        let after = logs.logs@.union_prefer_right(map![KeptLog::Whole(writer) => sealed]);
        assert(Map::new(
            logs.writers.remove(identifier_of_no_writer()),
            |other: MemoryWriterIdentifier| after.index(KeptLog::Whole(other)),
        ) =~= logs@.insert(writer, sealed));
        log.update(&mut logs.logs, sealed);
        let tracked sealed = log.persist();
        sealed.lemma_view();
        sealed
    }

    /// Shows that the logs have exactly this log for the writer, which is open, and are consistent.
    pub(crate) proof fn lemma_is_the_log_of_its_writer(
        tracked &self,
        tracked logs: &TrackedMemoryWriteLogs,
    )
        requires
            self.is_log_in(*logs),
        ensures
            logs@.contains_key(self.writer()),
            logs@.index(self.writer()) == self.contents(),
            !self.contents().is_sealed(),
            self.writer() != identifier_of_no_writer(),
            logs_are_consistent(logs@),
    {
        use_type_invariant(self);
        use_type_invariant(logs);
        self.log.agree(&logs.logs);
    }

    /// Shows that two logs in the same memory write logs are of two writers.
    pub(crate) proof fn lemma_logs_are_of_two_writers(tracked &mut self, tracked other: &Self)
        requires
            old(self).id() == other.id(),
        ensures
            final(self).id() == old(self).id(),
            final(self).contents() == old(self).contents(),
            final(self).writer() == old(self).writer(),
            final(self).writer() != other.writer(),
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        self.log.disjoint(&other.log);
    }
}

/// The identifier that no writer's log has.
pub(crate) open spec fn identifier_of_no_writer() -> MemoryWriterIdentifier {
    MemoryWriterIdentifier(0)
}

/// How many events each log has.
pub(crate) open spec fn lengths(logs: WriterEventLogs) -> WriterEventCounts {
    logs.map_values(|log: WriterEventLog| log@.len())
}

/// Whether the count of the other log's events is all of it sealed, or ends where that log's latest checkpoint had exclusive access.
pub(crate) open spec fn is_handed_count(
    logs: WriterEventLogs,
    other: MemoryWriterIdentifier,
    counted: nat,
) -> bool {
    ||| logs.index(other).is_sealed() && counted == logs.index(other)@.len()
    ||| follows_exclusive_checkpoint(logs, other, counted as int)
}

/// The first checkpoint of the writer's log once the event is added: the event itself when it begins the log.
pub(crate) open spec fn first_event(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> WriterEvent {
    if logs.contains_key(writer) {
        logs.index(writer)@[0]
    } else {
        event
    }
}

/// Whether the checkpoint may be appended: it counts the reads it must, no later epoch, and of other logs only what the counting rule allows.
pub(crate) open spec fn checkpoint_may_follow(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> bool {
    &&& forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, reader, index) && reader != writer && logs.index(reader)@[index] is Read
            && checkpoint_count(first_event(logs, writer, event), reader) > last_checkpoint(
            logs.index(reader)@.take(index),
        ) ==> checkpoint_count(event, reader) > index
    &&& forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, other, index) ==> is_at_or_before_epoch(
            logs.index(other)@[index],
            event->Checkpoint_policy_epoch,
        )
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        checkpoint_count(event, other) > 0 && other != writer ==> is_handed_count(
            appended(logs, writer, event),
            other,
            checkpoint_count(event, other),
        ) && (logs.contains_key(writer) || follows_exclusive_checkpoint(
            appended(logs, writer, event),
            other,
            checkpoint_count(event, other) as int,
        ))
    &&& !logs.contains_key(writer) ==> forall|
        follower: MemoryWriterIdentifier,
        checkpoint: int,
        other: MemoryWriterIdentifier,
    |
        is_checkpoint_at(logs, follower, checkpoint) && other != follower && #[trigger] checkpoint_count(
            logs.index(follower)@[checkpoint],
            other,
        ) > 0 && follows_exclusive_checkpoint(
            logs,
            other,
            checkpoint_count(logs.index(follower)@[checkpoint], other) as int,
        ) ==> checkpoint_count(event, other) >= checkpoint_count(
            logs.index(follower)@[checkpoint],
            other,
        )
}

/// Whether no other log's first checkpoint counts the writer's log past its latest checkpoint, so that the writer may read after it.
pub(crate) open spec fn latest_is_unpassed(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
) -> bool {
    forall|other: MemoryWriterIdentifier| #[trigger]
        logs.contains_key(other) && other != writer ==> checkpoint_count(
            logs.index(other)@[0],
            writer,
        ) <= last_checkpoint(logs.index(writer)@)
}

/// Whether the event may end the writer's open log or begin a new log, and a read comes after a latest checkpoint no other log passed.
pub(crate) open spec fn may_append(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    event: WriterEvent,
) -> bool {
    &&& event is Checkpoint ==> checkpoint_may_follow(logs, writer, event)
    &&& event is Read ==> logs.contains_key(writer) && latest_is_unpassed(logs, writer)
    &&& logs.contains_key(writer) ==> !logs.index(writer).is_sealed()
    &&& !logs.contains_key(writer) ==> event is Checkpoint
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        checkpoint_count(event, other) > 0 ==> logs.contains_key(other) && checkpoint_count(
            event,
            other,
        ) <= logs.index(other)@.len()
}

/// Whether logs that the allocation reaches, where another open writer's log may be longer than at the load, allow the read.
pub(crate) open spec fn read_was_possible(
    policy: spec_fn(ByteValue) -> bool,
    reader: MemoryWriterIdentifier,
    reader_log: WriterEventLog,
    known: WriterEventLogs,
    allocation: MemoryAllocation,
    position: nat,
    value: u8,
) -> bool {
    exists|logs: WriterEventLogs| #[trigger]
        logs_allow_read(logs, policy, reader, reader_log, known, allocation, position, value)
}

} // verus!
