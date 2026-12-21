use vstd::prelude::*;
use vstd::resource::map::{
    GhostMapAuth, GhostPersistentPointsTo, GhostPersistentSubmap, GhostPointsTo,
};
use vstd::resource::Loc;

pub(crate) use wcontainers_memory_write_logs::memory_allocation::*;

verus! {

/// Whether the longer entries are the entries with only writes and reads added after them.
pub(crate) open spec fn adds_only_accesses(
    entries: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
) -> bool {
    &&& entries.len() <= longer.len()
    &&& longer.take(entries.len() as int) == entries
    &&& forall|index: int|
        entries.len() <= index < longer.len() ==> #[trigger] longer[index] is Write
            || longer[index] is Read
}

/// What is kept in the memory write logs: a writer's whole log, the start of it that a hand-over counted, or the allocation's other identities.
// VERUS: the plain build keeps a proof-only type but erases the proof code that names it, so the unnamed cases are allowed.
#[allow(dead_code, reason = "only proof code names the cases, and the plain build has none")]
pub(crate) ghost enum KeptLog {
    /// The writer's log as it is right now.
    Whole(MemoryWriterIdentifier),
    /// The entries of the writer's log before the index, which never change.
    Start(MemoryWriterIdentifier, nat),
    /// The identities of what the allocation's logs themselves knows and of its assignments, which are kept once and never change.
    Identities(Loc, Loc),
}

/// Whether the log is the entries before the index of the writer's log in the logs, which has an entry there, and does not end with the close.
pub(crate) open spec fn is_start_of_log(
    start: WriterEventLog,
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    index: nat,
) -> bool {
    &&& logs.contains_key(writer) && index < logs.index(writer)@.len()
    &&& start@ == logs.index(writer)@.take(index as int)
    &&& !start.is_closed()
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
    /// Whether the logs are consistent, each writer got its identifier here, the allocation's own entry is there, and each kept start is one.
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
        &&& forall|writer: MemoryWriterIdentifier, index: nat| #[trigger]
            self.logs@.contains_key(KeptLog::Start(writer, index)) ==> is_start_of_log(
                self.logs@.index(KeptLog::Start(writer, index)),
                self@,
                writer,
                index,
            )
        &&& forall|hand_overs: Loc, assignments: Loc| #[trigger]
            self.logs@.contains_key(KeptLog::Identities(hand_overs, assignments))
                ==> self.identities == Some((hand_overs, assignments))
    }

    /// The identity of these memory write logs, which every writer log in them has.
    pub(crate) closed spec fn id(self) -> Loc {
        self.logs.id()
    }

    /// Every writer's log, open or closed, as it is right now.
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

    /// Whether the entries of the writer's log before the index are kept as a start of it.
    pub(crate) closed spec fn has_start(self, writer: MemoryWriterIdentifier, index: nat) -> bool {
        self.logs@.contains_key(KeptLog::Start(writer, index))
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
    pub(crate) proof fn add_writer(tracked &mut self, entry: WriterEvent) -> (tracked log:
        OpenWriterLog)
        requires
            may_append(old(self)@, old(self).next_writer(), entry),
        ensures
            log.writer() == old(self).next_writer(),
            log.is_log_in(*final(self)),
            log.contents()@ == seq![entry],
            final(self).id() == old(self).id(),
            final(self).identities() == old(self).identities(),
            final(self)@ == old(self)@.insert(log.writer(), log.contents()),
    {
        let tracked (mut taken, _) = Self::new();
        vstd::modes::tracked_swap(self, &mut taken);
        use_type_invariant(&taken);
        let tracked TrackedMemoryWriteLogs { mut logs, writers, next_writer, identities } = taken;
        let writer = MemoryWriterIdentifier(next_writer);
        let contents = WriterEventLog(seq![entry]);
        lemma_append_keeps_consistent(old(self)@, writer, entry);
        assert(Seq::<WriterEvent>::empty().push(entry) =~= seq![entry]);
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

    /// Returns the known logs of these logs that know no log yet, which closed logs and kept starts are added to.
    pub(crate) proof fn no_known_logs(tracked &self) -> (tracked known: KnownLogs)
        ensures
            known.id() == self.id(),
            known@ == WriterEventLogs::empty(),
            known.has_no_start(),
    {
        let tracked known = KnownLogs {
            kept: self.logs.empty().persist(),
            closed: Set::empty(),
            counted: Map::empty(),
        };
        assert(known@ =~= WriterEventLogs::empty());
        known
    }

    /// Shows that each known log is the start of that writer's log in these logs, and all of it when it is closed.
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
        )@.is_prefix_of(self@.index(writer)@) && (known@.index(writer).is_closed() ==> self@.index(
            writer,
        ) == known@.index(writer)) by {
            if known.closed.contains(writer) {
                assert(self.logs@.contains_key(KeptLog::Whole(writer)));
            } else {
                assert(self.logs@.contains_key(
                    KeptLog::Start(writer, known.counted.index(writer)),
                ));
            }
        }
    }
}

/// What is known of the logs of one allocation: closed logs in full, and the starts of logs that a hand-over counted.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct KnownLogs {
    tracked kept: GhostPersistentSubmap<KeptLog, WriterEventLog>,
    /// The writers whose closed log is known in full.
    ghost closed: Set<MemoryWriterIdentifier>,
    /// The index that the known start of each writer's log goes up to.
    ghost counted: Map<MemoryWriterIdentifier, nat>,
}

impl KnownLogs {
    /// Whether the whole log of each closed writer is kept, and none of them is the identifier that no writer has.
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& !self.closed.contains(identifier_of_no_writer())
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.closed.contains(writer) ==> self.kept@.contains_key(KeptLog::Whole(writer))
    }

    /// The identity of the memory write logs these are logs of.
    pub(crate) closed spec fn id(self) -> Loc {
        self.kept.id()
    }

    /// What is known of each writer's log: all of it when it is closed, else its start as the latest hand-over that gave it counted it.
    pub(crate) closed spec fn view(self) -> WriterEventLogs {
        Map::new(
            self.closed.union(
                self.counted.dom().filter(
                    |writer: MemoryWriterIdentifier|
                        self.kept@.contains_key(KeptLog::Start(writer, self.counted.index(writer))),
                ),
            ),
            |writer: MemoryWriterIdentifier|
                if self.closed.contains(writer) {
                    self.kept@.index(KeptLog::Whole(writer))
                } else {
                    self.kept@.index(KeptLog::Start(writer, self.counted.index(writer)))
                },
        )
    }

    /// Whether every known log is a closed log in full.
    pub(crate) closed spec fn has_no_start(self) -> bool {
        forall|kept: KeptLog| #[trigger] self.kept@.contains_key(kept) ==> kept is Whole
    }

    /// Whether the writer's closed log is known in full.
    pub(crate) closed spec fn has_whole(self, writer: MemoryWriterIdentifier) -> bool {
        self.closed.contains(writer)
    }

    /// Returns a second copy of the known logs.
    pub(crate) proof fn duplicate(tracked &self) -> (tracked known: Self)
        ensures
            known.id() == self.id(),
            known@ == self@,
            known.has_no_start() == self.has_no_start(),
    {
        use_type_invariant(self);
        KnownLogs { kept: self.kept.duplicate(), closed: self.closed, counted: self.counted }
    }

    /// Adds a closed log, which then is known in full.
    pub(crate) proof fn add_closed(
        tracked &mut self,
        tracked closed: GhostPersistentPointsTo<KeptLog, WriterEventLog>,
    )
        requires
            closed.id() == old(self).id(),
            closed.key() is Whole,
            closed.key() != KeptLog::Whole(identifier_of_no_writer()),
        ensures
            final(self).id() == old(self).id(),
            final(self)@ == old(self)@.insert(closed.key()->Whole_0, closed.value()),
            old(self).has_no_start() ==> final(self).has_no_start(),
    {
        use_type_invariant(&*self);
        closed.lemma_view();
        self.kept.combine_points_to(closed);
        self.closed = self.closed.insert(closed.key()->Whole_0);
        assert(self@ =~= old(self)@.insert(closed.key()->Whole_0, closed.value()));
    }

    /// Adds the kept start of a log that is not known in full, which replaces an earlier start of it.
    pub(crate) proof fn add_start(
        tracked &mut self,
        tracked start: GhostPersistentPointsTo<KeptLog, WriterEventLog>,
    )
        requires
            start.id() == old(self).id(),
            start.key() is Start,
            !old(self).has_whole(start.key()->Start_0),
        ensures
            final(self).id() == old(self).id(),
            final(self)@ == old(self)@.insert(start.key()->Start_0, start.value()),
    {
        use_type_invariant(&*self);
        let (writer, index) = (start.key()->Start_0, start.key()->Start_1);
        start.lemma_view();
        self.kept.combine_points_to(start);
        self.counted = self.counted.insert(writer, index);
        assert(self@ =~= old(self)@.insert(writer, start.value()));
    }

    /// Adds every closed log of the other known logs, which know no start.
    pub(crate) proof fn add_closed_logs(tracked &mut self, tracked other: Self)
        requires
            other.id() == old(self).id(),
            other.has_no_start(),
        ensures
            final(self).id() == old(self).id(),
            final(self)@ == old(self)@.union_prefer_right(other@),
    {
        use_type_invariant(&*self);
        use_type_invariant(&other);
        let tracked KnownLogs { kept, closed, counted: _ } = other;
        self.kept.combine(kept);
        self.closed = self.closed.union(closed);
        assert(self@ =~= old(self)@.union_prefer_right(other@));
    }
}

/// Shows that the latest checkpoint has no checkpoint after it, and that an added entry moves it only when the entry is one.
pub(crate) proof fn lemma_last_checkpoint(entries: Seq<WriterEvent>, entry: WriterEvent)
    ensures
        -1 <= last_checkpoint(entries) < entries.len(),
        last_checkpoint(entries) >= 0 ==> entries[last_checkpoint(entries)] is Checkpoint,
        forall|index: int|
            last_checkpoint(entries) < index < entries.len() ==> !(
            #[trigger] entries[index] is Checkpoint),
        last_checkpoint(entries.push(entry)) == if entry is Checkpoint {
            entries.len() as int
        } else {
            last_checkpoint(entries)
        },
    decreases entries.len(),
{
    assert(entries.push(entry).drop_last() =~= entries);
    if entries.len() > 0 {
        lemma_last_checkpoint(entries.drop_last(), entry);
        assert forall|index: int| last_checkpoint(entries) < index < entries.len() implies !(
        #[trigger] entries[index] is Checkpoint) by {
            if index < entries.len() - 1 {
                assert(entries.drop_last()[index] == entries[index]);
            }
        }
    }
}

/// Shows that a writer's latest checkpoint counts only entries in the logs.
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
    let entries = logs.index(writer)@;
    lemma_last_checkpoint(entries, WriterEvent::Close);
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        count(logs.index(writer).counts(), other) > 0 implies logs.contains_key(other) && count(
        logs.index(writer).counts(),
        other,
    ) <= logs.index(other)@.len() by {
        assert(checkpoint_count(entries[last_checkpoint(entries)], other) > 0);
    }
}

/// Shows that adding an entry that may be added keeps the logs consistent.
pub(crate) proof fn lemma_append_keeps_consistent(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
)
    requires
        logs_are_consistent(logs),
        may_append(logs, writer, entry),
    ensures
        logs_are_consistent(
            logs.insert(
                writer,
                WriterEventLog(
                    if logs.contains_key(writer) {
                        logs.index(writer)@
                    } else {
                        Seq::empty()
                    }.push(entry),
                ),
            ),
        ),
{
    let before = if logs.contains_key(writer) {
        logs.index(writer)@
    } else {
        Seq::<WriterEvent>::empty()
    };
    let after = logs.insert(writer, WriterEventLog(before.push(entry)));
    let length = before.len() as int;
    lemma_last_checkpoint(before, entry);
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
        entry
    } else {
        logs.index(other)@[index]
    } by {}
    assert(is_ranked(after, longer_rank, bound + 1));
    assert forall|alone: MemoryWriterIdentifier, other: MemoryWriterIdentifier|
        #![trigger after.index(alone).fraction(), after.contains_key(other)]
        after.contains_key(alone) && !after.index(alone).is_closed() && after.index(
            alone,
        ).fraction() == 1real && after.contains_key(other) && other != alone implies after.index(
        other,
    ).is_closed() && count(after.index(alone).counts(), other) == after.index(other)@.len() by {
        if alone != writer {
            if logs.contains_key(writer) {
                assert(logs.index(writer).is_closed());
            }
        } else if entry is Checkpoint {
            assert(before.push(entry)[length] == entry);
        } else if !(entry is Close) {
            assert(logs.index(writer).fraction() == 1real);
        }
    }
    assert forall|other: MemoryWriterIdentifier| #[trigger]
        after.contains_key(other) implies is_checkpoint_at(after, other, 0) by {
        if other != writer || logs.contains_key(writer) {
            assert(is_checkpoint_at(logs, other, 0));
            assert(after.index(other)@[0] == logs.index(other)@[0]);
        } else {
            assert(after.index(other)@[0] == entry);
        }
    }
    assert forall|
        reader: MemoryWriterIdentifier,
        index: int,
        other: MemoryWriterIdentifier,
        checkpoint: int,
    | #[trigger]
        is_whole_read_at(after, reader, index) && #[trigger] is_checkpoint_at(
            after,
            other,
            checkpoint,
        ) && other != reader && !after.index(other).is_closed() implies checkpoint_count(
        after.index(other)@[checkpoint],
        reader,
    ) > index by {
        assert(after.index(reader)@[index] is Read);
        assert(after.index(other)@[checkpoint] is Checkpoint);
        if reader == writer && index == length {
            assert(logs.index(writer).fraction() == 1real && logs.contains_key(other));
        } else {
            assert(is_whole_read_at(logs, reader, index));
            if !(other == writer && checkpoint == length) {
                assert(is_checkpoint_at(logs, other, checkpoint));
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
            == follower && index < checkpoint)) implies is_before_epoch(
        after.index(other)@[index],
        after.index(follower)@[checkpoint]->Checkpoint_issued,
    ) by {
        assert(after.index(follower)@[checkpoint] is Checkpoint);
        let counted = checkpoint_count(after.index(follower)@[checkpoint], other);
        if follower == writer && checkpoint == length {
            assert(counted == checkpoint_count(entry, other));
        } else {
            assert(is_checkpoint_at(logs, follower, checkpoint));
            assert(counted == checkpoint_count(logs.index(follower)@[checkpoint], other));
        }
        assert(has_event_at(logs, other, index));
    }
}

/// Shows that writes and reads added after a log keep its latest checkpoint, and keep it open.
pub(crate) proof fn lemma_accesses_keep_checkpoint(log: WriterEventLog, longer: WriterEventLog)
    requires
        adds_only_accesses(log@, longer@),
    ensures
        last_checkpoint(longer@) == last_checkpoint(log@),
        longer.counts() == log.counts(),
        longer.fraction() == log.fraction(),
        !log.is_closed() ==> !longer.is_closed(),
    decreases longer@.len(),
{
    let (entries, length) = (longer@, log@.len() as int);
    lemma_last_checkpoint(log@, WriterEvent::Close);
    if entries.len() == length {
        assert(entries =~= entries.take(length));
    } else {
        let shorter = WriterEventLog(entries.drop_last());
        assert(shorter@.take(length) =~= entries.take(length));
        assert forall|index: int|
            length <= index < shorter@.len() implies #[trigger] shorter@[index] is Write
            || shorter@[index] is Read by {
            assert(shorter@[index] == entries[index]);
        }
        lemma_accesses_keep_checkpoint(log, shorter);
        lemma_last_checkpoint(shorter@, entries.last());
        assert(shorter@.push(entries.last()) =~= entries);
        assert(entries[entries.len() - 1] is Write || entries[entries.len() - 1] is Read);
        let checkpoint = last_checkpoint(log@);
        if checkpoint >= 0 {
            assert(entries.take(length)[checkpoint] == entries[checkpoint]);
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
        &&& !self.log.value().is_closed()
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

    /// Whether this log is the earlier one with the entry added, and the logs are the earlier ones with this whole log as the writer's.
    pub(crate) open spec fn has_added(
        self,
        logs: TrackedMemoryWriteLogs,
        before: OpenWriterLog,
        logs_before: TrackedMemoryWriteLogs,
        entry: WriterEvent,
    ) -> bool {
        &&& self.is_log_in(logs) && self.writer() == before.writer()
        &&& self.contents() == WriterEventLog(before.contents()@.push(entry))
        &&& logs.id() == logs_before.id() && logs.next_writer() == logs_before.next_writer()
        &&& logs.identities() == logs_before.identities()
        &&& logs@ == logs_before@.insert(self.writer(), self.contents())
    }

    /// Adds an entry that may be added and is not the close to the end of the log, in the memory write logs.
    pub(crate) proof fn append(
        tracked &mut self,
        tracked logs: &mut TrackedMemoryWriteLogs,
        entry: WriterEvent,
    )
        requires
            old(self).is_log_in(*old(logs)),
            !(entry is Close),
            may_append(old(logs)@, old(self).writer(), entry),
        ensures
            final(self).has_added(*final(logs), *old(self), *old(logs), entry),
            forall|writer: MemoryWriterIdentifier, index: nat|
                final(logs).has_start(writer, index) == old(logs).has_start(writer, index),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        use_type_invariant(&*logs);
        use_type_invariant(&*self);
        let writer = self.writer();
        lemma_append_keeps_consistent(logs@, writer, entry);
        let longer = WriterEventLog(self.log.value()@.push(entry));
        assert(longer@.last() == entry && !longer.is_closed());
        let after = logs.logs@.union_prefer_right(map![KeptLog::Whole(writer) => longer]);
        assert(Map::new(
            logs.writers.remove(identifier_of_no_writer()),
            |other: MemoryWriterIdentifier| after.index(KeptLog::Whole(other)),
        ) =~= logs@.insert(writer, longer));
        assert forall|other: MemoryWriterIdentifier, index: nat| #[trigger]
            after.contains_key(KeptLog::Start(other, index)) implies is_start_of_log(
            after.index(KeptLog::Start(other, index)),
            logs@.insert(writer, longer),
            other,
            index,
        ) by {
            assert(logs.logs@.contains_key(KeptLog::Start(other, index)));
            if other == writer {
                assert(longer@.take(index as int) =~= self.log.value()@.take(index as int));
            }
        }
        self.log.update(&mut logs.logs, longer);
    }

    /// Adds a checkpoint that may be added to the end of the log, and keeps the log as it was before it as a start of the log.
    pub(crate) proof fn append_keeping_start(
        tracked &mut self,
        tracked logs: &mut TrackedMemoryWriteLogs,
        entry: WriterEvent,
    ) -> (tracked start: GhostPersistentPointsTo<KeptLog, WriterEventLog>)
        requires
            old(self).is_log_in(*old(logs)),
            entry is Checkpoint,
            may_append(old(logs)@, old(self).writer(), entry),
        ensures
            final(self).has_added(*final(logs), *old(self), *old(logs), entry),
            start.id() == old(logs).id(),
            start@ == (
                KeptLog::Start(old(self).writer(), old(self).contents()@.len()),
                old(self).contents(),
            ),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        use_type_invariant(&*logs);
        use_type_invariant(&*self);
        let (writer, before) = (self.writer(), self.log.value());
        let index = before@.len();
        let kept = KeptLog::Start(writer, index);
        assert(!logs.has_start(writer, index));
        self.append(logs, entry);
        use_type_invariant(&*logs);
        let longer = self.log.value();
        assert(longer@.take(index as int) =~= before@);
        assert(Map::new(
            logs.writers.remove(identifier_of_no_writer()),
            |other: MemoryWriterIdentifier|
                logs.logs@.insert(kept, before).index(KeptLog::Whole(other)),
        ) =~= logs@);
        let tracked start = logs.logs.insert(kept, before);
        start.lemma_view();
        let tracked start = start.persist();
        start.lemma_view();
        start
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

    /// Records the writer's read of the value, with its fraction then, after a non-coherent write or not.
    pub(crate) proof fn observe_read(
        tracked &mut self,
        tracked logs: &mut TrackedMemoryWriteLogs,
        read: ByteValue,
        after_non_coherent_write: bool,
    )
        requires
            old(self).is_log_in(*old(logs)),
        ensures
            final(self).has_added(
                *final(logs),
                *old(self),
                *old(logs),
                WriterEvent::Read {
                    byte: read,
                    fraction: old(self).contents().fraction(),
                    after_non_coherent_write,
                },
            ),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        let entry = WriterEvent::Read {
            byte: read,
            fraction: self.contents().fraction(),
            after_non_coherent_write,
        };
        self.append(logs, entry);
    }

    /// Records that the writer was closed, after which its log, a closed log of the memory write logs, never changes again.
    pub(crate) proof fn observe_close(
        tracked self,
        tracked logs: &mut TrackedMemoryWriteLogs,
    ) -> (tracked closed: GhostPersistentPointsTo<KeptLog, WriterEventLog>)
        requires
            self.is_log_in(*old(logs)),
        ensures
            closed.id() == old(logs).id(),
            closed@ == (
                KeptLog::Whole(self.writer()),
                WriterEventLog(self.contents()@.push(WriterEvent::Close)),
            ),
            self.writer() != identifier_of_no_writer(),
            final(logs).id() == old(logs).id(),
            final(logs).next_writer() == old(logs).next_writer(),
            final(logs).identities() == old(logs).identities(),
            final(logs)@ == old(logs)@.insert(self.writer(), closed@.1),
    {
        self.lemma_is_the_log_of_its_writer(&*logs);
        let (writer, entries) = (self.writer(), self.contents()@);
        lemma_last_checkpoint(entries, WriterEvent::Close);
        lemma_append_keeps_consistent(logs@, writer, WriterEvent::Close);
        let closed = WriterEventLog(entries.push(WriterEvent::Close));
        use_type_invariant(&*logs);
        use_type_invariant(&self);
        let tracked OpenWriterLog { mut log } = self;
        let after = logs.logs@.union_prefer_right(map![KeptLog::Whole(writer) => closed]);
        assert(Map::new(
            logs.writers.remove(identifier_of_no_writer()),
            |other: MemoryWriterIdentifier| after.index(KeptLog::Whole(other)),
        ) =~= logs@.insert(writer, closed));
        assert forall|other: MemoryWriterIdentifier, index: nat| #[trigger]
            after.contains_key(KeptLog::Start(other, index)) implies is_start_of_log(
            after.index(KeptLog::Start(other, index)),
            logs@.insert(writer, closed),
            other,
            index,
        ) by {
            assert(logs.logs@.contains_key(KeptLog::Start(other, index)));
            if other == writer {
                assert(closed@.take(index as int) =~= entries.take(index as int));
            }
        }
        log.update(&mut logs.logs, closed);
        let tracked closed = log.persist();
        closed.lemma_view();
        closed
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
            !self.contents().is_closed(),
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

    /// Shows that the known logs do not know this log, which is open, as a closed log in full.
    pub(crate) proof fn lemma_is_not_known_closed(tracked &mut self, tracked known: &KnownLogs)
        requires
            old(self).id() == known.id(),
        ensures
            final(self).id() == old(self).id(),
            final(self).contents() == old(self).contents(),
            final(self).writer() == old(self).writer(),
            !known.has_whole(final(self).writer()),
    {
        use_type_invariant(&*self);
        use_type_invariant(known);
        self.log.disjoint_persistent_submap(&known.kept);
    }
}

/// The identifier that no writer's log has.
pub(crate) open spec fn identifier_of_no_writer() -> MemoryWriterIdentifier {
    MemoryWriterIdentifier(0)
}

/// How many entries each log has.
pub(crate) open spec fn lengths(logs: WriterEventLogs) -> WriterEventCounts {
    logs.map_values(|log: WriterEventLog| log@.len())
}

/// Whether the checkpoint counts every whole-fraction read of another writer, and has a number that no epoch in the logs has reached.
pub(crate) open spec fn checkpoint_may_follow(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
) -> bool {
    &&& forall|reader: MemoryWriterIdentifier, index: int| #[trigger]
        is_whole_read_at(logs, reader, index) && reader != writer ==> checkpoint_count(
            entry,
            reader,
        ) > index
    &&& forall|other: MemoryWriterIdentifier, index: int| #[trigger]
        has_event_at(logs, other, index) ==> is_before_epoch(
            logs.index(other)@[index],
            entry->Checkpoint_issued,
        )
}

/// Whether the entry may end the writer's open log, or begin a new writer's log while no open writer has the whole fraction.
pub(crate) open spec fn may_append(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    entry: WriterEvent,
) -> bool {
    &&& entry is Checkpoint ==> checkpoint_may_follow(logs, writer, entry)
    &&& entry is Read ==> logs.contains_key(writer) && entry->Read_fraction == logs.index(
        writer,
    ).fraction()
    &&& logs.contains_key(writer) ==> !logs.index(writer).is_closed()
    &&& !logs.contains_key(writer) ==> entry is Checkpoint && forall|other: MemoryWriterIdentifier|
     #[trigger]
        logs.contains_key(other) && !logs.index(other).is_closed() ==> logs.index(other).fraction()
            != 1real
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        checkpoint_count(entry, other) > 0 ==> logs.contains_key(other) && checkpoint_count(
            entry,
            other,
        ) <= logs.index(other)@.len()
    &&& entry is Checkpoint && entry->Checkpoint_fraction == 1real ==> forall|
        other: MemoryWriterIdentifier,
    | #[trigger]
        logs.contains_key(other) && other != writer ==> logs.index(other).is_closed() && count(
            entry->Checkpoint_counts,
            other,
        ) == logs.index(other)@.len()
}

/// Whether logs that the allocation reaches, where another open writer's log may be longer than at the load, allow the read.
pub(crate) open spec fn read_was_possible(
    policy: spec_fn(ByteValue) -> bool,
    reader: MemoryWriterIdentifier,
    reader_log: WriterEventLog,
    known: WriterEventLogs,
    byte: ByteUnderPolicy,
    value: u8,
) -> bool {
    exists|logs: WriterEventLogs| #[trigger]
        logs_allow_read(logs, policy, reader, reader_log, known, byte, value)
}

} // verus!
