use vstd::prelude::*;

use crate::memory_allocation::{MemoryAllocationIdentifier, MemoryWrite, WriterLog};

verus! {

/// The writer logs of one serial stream of writes: all its writes in order, and its writer log in each allocation it has a log in.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
#[allow(reviewable::interface_item, reason = "Verus refuses a statement that is always true of a type with a public field")]
pub tracked struct WriterLogs {
    ghost write_log_sequence: Seq<MemoryWrite>,
    tracked logs: Map<MemoryAllocationIdentifier, WriterLog>,
}

impl WriterLogs {
    /// Whether each writer log is of its allocation and has exactly the stream's writes to it, and the stream has written to no other allocation.
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        forall|allocation: MemoryAllocationIdentifier|
            #![trigger self.logs.contains_key(allocation)]
            #![trigger crate::memory_allocation::writes_to_allocation(self.write_log_sequence, allocation)]
            if self.logs.contains_key(allocation) {
                &&& self.logs.index(allocation).is_log_of(allocation)
                &&& self.logs.index(allocation).writes()
                    == crate::memory_allocation::writes_to_allocation(
                    self.write_log_sequence,
                    allocation,
                )
            } else {
                crate::memory_allocation::writes_to_allocation(
                    self.write_log_sequence,
                    allocation,
                ).len() == 0
            }
    }

    /// Every write of the stream to any allocation, in chronological order.
    pub closed spec fn write_log_sequence(self) -> Seq<MemoryWrite> {
        self.write_log_sequence
    }

    /// The stream's identifier in each allocation it has a log in.
    pub closed spec fn identifiers(self) -> Map<
        MemoryAllocationIdentifier,
        crate::memory_allocation::MemoryWriterIdentifier,
    > {
        self.logs.map_values(|log: WriterLog| log.writer())
    }

    /// Makes the writer logs of a stream that has written nothing and has no log in any allocation.
    pub proof fn new() -> (tracked writer_logs: Self)
        ensures
            writer_logs.write_log_sequence() == Seq::<MemoryWrite>::empty(),
            writer_logs.identifiers() == Map::<
                MemoryAllocationIdentifier,
                crate::memory_allocation::MemoryWriterIdentifier,
            >::empty(),
    {
        let tracked writer_logs = WriterLogs {
            write_log_sequence: Seq::empty(),
            logs: Map::tracked_empty(),
        };
        assert(writer_logs.identifiers() =~= Map::<
            MemoryAllocationIdentifier,
            crate::memory_allocation::MemoryWriterIdentifier,
        >::empty());
        writer_logs
    }

    /// Lends the stream's writer log in an allocation, which is of that allocation and has exactly the stream's writes to it.
    pub proof fn borrow_log(tracked &self, allocation: MemoryAllocationIdentifier) -> (tracked log:
        &WriterLog)
        requires
            self.identifiers().contains_key(allocation),
        ensures
            log.is_log_of(allocation),
            log.writer() == self.identifiers().index(allocation),
            log.writes() == crate::memory_allocation::writes_to_allocation(
                self.write_log_sequence(),
                allocation,
            ),
    {
        use_type_invariant(self);
        self.logs.tracked_borrow(allocation)
    }

    /// Shows that the stream has written nothing to an allocation it has no log in.
    pub proof fn lemma_writes_only_where_it_has_a_log(
        tracked &self,
        allocation: MemoryAllocationIdentifier,
    )
        requires
            !self.identifiers().contains_key(allocation),
        ensures
            crate::memory_allocation::writes_to_allocation(
                self.write_log_sequence(),
                allocation,
            ).len() == 0,
    {
        use_type_invariant(self);
    }

    /// Gives the stream a new writer in the allocation, with a log that has no write in it.
    pub proof fn add_log(
        tracked &mut self,
        tracked logs: &mut crate::memory_allocation::MemoryWriteLogs,
    )
        requires
            !old(self).identifiers().contains_key(old(logs).allocation),
            old(logs).is_consistent(),
            old(logs).logs.id() == old(logs).allocation.write_logs,
        ensures
            final(self).write_log_sequence() == old(self).write_log_sequence(),
            final(self).identifiers().contains_key(old(logs).allocation),
            final(self).identifiers().remove(old(logs).allocation) == old(self).identifiers(),
            !old(logs).logs@.contains_key(final(self).identifiers().index(old(logs).allocation)),
            final(logs).is_consistent(),
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).logs@ == old(logs).logs@.insert(
                final(self).identifiers().index(old(logs).allocation),
                crate::memory_allocation::WriterLogContents {
                    writes: Seq::empty(),
                    counts_at_close: Map::empty(),
                },
            ),
    {
        let allocation = logs.allocation;
        let tracked mut taken = WriterLogs::new();
        vstd::modes::tracked_swap(self, &mut taken);
        use_type_invariant(&taken);
        let tracked WriterLogs { write_log_sequence, logs: mut writer_logs } = taken;
        assert(!writer_logs.contains_key(allocation));
        let tracked log = logs.add_writer();
        assert(log.is_log_of(allocation));
        assert(crate::memory_allocation::writes_to_allocation(write_log_sequence, allocation)
            =~= Seq::<MemoryWrite>::empty());
        writer_logs.tracked_insert(allocation, log);
        *self = WriterLogs { write_log_sequence, logs: writer_logs };
        assert(self.identifiers().remove(allocation) =~= old(self).identifiers());
    }

    /// Records the given write of the stream, in its writer log in the allocation and among all its writes.
    pub proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut crate::memory_allocation::MemoryWriteLogs,
        position: nat,
        value: u8,
    )
        requires
            old(self).identifiers().contains_key(old(logs).allocation),
            old(logs).is_consistent(),
            old(logs).logs.id() == old(logs).allocation.write_logs,
        ensures
            final(self).identifiers() == old(self).identifiers(),
            final(self).write_log_sequence() == old(self).write_log_sequence().push(
                MemoryWrite { allocation: old(logs).allocation, position, value },
            ),
            final(logs).is_consistent(),
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).next_writer == old(logs).next_writer,
            final(logs).writes() == old(logs).writes().insert(
                old(self).identifiers().index(old(logs).allocation),
                crate::memory_allocation::writes_to_allocation(
                    final(self).write_log_sequence(),
                    old(logs).allocation,
                ),
            ),
            final(logs).counts_at_close() == old(logs).counts_at_close(),
    {
        let allocation = logs.allocation;
        let write = MemoryWrite { allocation, position, value };
        let tracked mut taken = WriterLogs::new();
        vstd::modes::tracked_swap(self, &mut taken);
        use_type_invariant(&taken);
        let tracked WriterLogs { write_log_sequence: before, logs: mut writer_logs } = taken;
        let tracked mut log = writer_logs.tracked_remove(allocation);
        log.lemma_is_the_log_of_its_writer(logs);
        log.observe_write(logs, position, value);
        writer_logs.tracked_insert(allocation, log);
        let longer = before.push(write);
        assert forall|other: MemoryAllocationIdentifier|
            #![trigger crate::memory_allocation::writes_to_allocation(longer, other)]
            crate::memory_allocation::writes_to_allocation(longer, other) == if other
                == allocation {
                crate::memory_allocation::writes_to_allocation(before, other).push(write)
            } else {
                crate::memory_allocation::writes_to_allocation(before, other)
            } by {
            let to_other = |candidate: MemoryWrite| candidate.allocation == other;
            assert(before.push(write) =~= before + seq![write]);
            Seq::filter_distributes_over_add(before, seq![write], to_other);
            reveal_with_fuel(Seq::filter, 2);
            if other == allocation {
                assert(seq![write].filter(to_other) =~= seq![write]);
                assert(before.filter(to_other) + seq![write] =~= before.filter(to_other).push(
                    write,
                ));
            } else {
                assert(seq![write].filter(to_other) =~= Seq::<MemoryWrite>::empty());
                assert(before.filter(to_other) + Seq::<MemoryWrite>::empty() =~= before.filter(
                    to_other,
                ));
            }
        }
        *self = WriterLogs { write_log_sequence: longer, logs: writer_logs };
        assert(self.identifiers() =~= old(self).identifiers());
        assert(logs.writes() =~= old(logs).writes().insert(
            old(self).identifiers().index(allocation),
            crate::memory_allocation::writes_to_allocation(self.write_log_sequence, allocation),
        ));
        assert(logs.counts_at_close() =~= old(logs).counts_at_close());
    }

    /// Records that the stream's writer in the allocation was closed, as its writer log's own `observe_close` does.
    pub proof fn observe_close(
        tracked &mut self,
        tracked logs: &mut crate::memory_allocation::MemoryWriteLogs,
    )
        requires
            old(self).identifiers().contains_key(old(logs).allocation),
            old(logs).is_consistent(),
            old(logs).logs.id() == old(logs).allocation.write_logs,
        ensures
            final(self).identifiers() == old(self).identifiers(),
            final(self).write_log_sequence() == old(self).write_log_sequence(),
            final(logs).is_consistent(),
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).next_writer == old(logs).next_writer,
            final(logs).writes() == old(logs).writes(),
    {
        let allocation = logs.allocation;
        let tracked mut taken = WriterLogs::new();
        vstd::modes::tracked_swap(self, &mut taken);
        use_type_invariant(&taken);
        let tracked WriterLogs { write_log_sequence, logs: mut writer_logs } = taken;
        let tracked mut log = writer_logs.tracked_remove(allocation);
        log.observe_close(logs);
        writer_logs.tracked_insert(allocation, log);
        *self = WriterLogs { write_log_sequence, logs: writer_logs };
        assert(self.identifiers() =~= old(self).identifiers());
    }
}

/// One serial stream of writes to memory: what one logical core stored under it has landed before another logical core writes under it.
pub struct MemoryWriter {
    pub writer_logs: Tracked<WriterLogs>,
}

} // verus!
