use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPointsTo};

verus! {

/// The identifier of one allocation of memory.
pub ghost struct MemoryAllocationIdentifier {
    pub location: vstd::resource::Loc,
    pub machine: wcontainers_machine_owned::MachineIdentifier,
    /// How many bytes the allocation has, which never changes.
    pub length: u64,
    /// The value of each byte before any write to it.
    pub initial_contents: Seq<u8>,
    /// Which memory write logs are this allocation's, which every writer log of it is in.
    pub write_logs: vstd::resource::Loc,
}

/// The identity of one serial stream of writes to memory: within it, every write happens strictly after the one before.
pub ghost struct MemoryWriterIdentifier(pub nat);

/// A proof primitive for tracking byte write operations to a buffer that may be written to in parallel, without forcing runtime coordination cost.
pub tracked struct MemoryWriteLogs {
    pub ghost allocation: MemoryAllocationIdentifier,
    pub tracked logs: GhostMapAuth<MemoryWriterIdentifier, WriterLogContents>,
    /// The number that the next new writer of the allocation is given.
    pub ghost next_writer: nat,
}

impl MemoryWriteLogs {
    pub open spec fn writes(self) -> Map<MemoryWriterIdentifier, Seq<MemoryWrite>> {
        self.logs@.map_values(|log: WriterLogContents| log.writes)
    }

    /// For each writer that has closed, how many writes every writer had made when it last closed.
    pub open spec fn counts_at_close(self) -> Map<
        MemoryWriterIdentifier,
        Map<MemoryWriterIdentifier, nat>,
    > {
        self.logs@.map_values(|log: WriterLogContents| log.counts_at_close)
    }

    /// The last thing the given memory writer wrote at the given position, if it wrote anything at all.
    pub open spec fn last_written_value(
        self,
        writer: MemoryWriterIdentifier,
        position: int,
    ) -> Option<u8> {
        let writes_to_byte = self.writes().index(writer).filter(
            is_write_to(self.allocation, position),
        );
        if !self.writes().contains_key(writer) || writes_to_byte.len() == 0 {
            None
        } else {
            Some(writes_to_byte.last().value)
        }
    }

    /// How many writes the other writer had made when the writer last closed.
    pub open spec fn count_at_close(
        self,
        writer: MemoryWriterIdentifier,
        other: MemoryWriterIdentifier,
    ) -> nat {
        if self.counts_at_close().index(writer).contains_key(other) {
            self.counts_at_close().index(writer).index(other)
        } else {
            0
        }
    }

    /// Whether the writer has closed at least once, from which on its counts have a count of its own writes.
    pub open spec fn has_closed(self, writer: MemoryWriterIdentifier) -> bool {
        &&& self.counts_at_close().contains_key(writer)
        &&& self.counts_at_close().index(writer).contains_key(writer)
    }

    /// Whether the writer has never closed, or has written since it last closed.
    pub open spec fn has_written_since_close(self, writer: MemoryWriterIdentifier) -> bool {
        ||| !self.has_closed(writer)
        ||| self.count_at_close(writer, writer) != self.writes().index(writer).len()
    }

    /// Whether the writer closed after its last write to the byte at the position, and another writer has written the byte since.
    pub open spec fn is_replaced(self, writer: MemoryWriterIdentifier, position: int) -> bool {
        &&& self.has_closed(writer)
        &&& last_value_written_to(
            self.writes().index(writer).skip(self.count_at_close(writer, writer) as int),
            self.allocation,
            position,
        ) is None
        &&& exists|other: MemoryWriterIdentifier|
            {
                &&& other != writer
                &&& self.writes().contains_key(other)
                &&& #[trigger] last_value_written_to(
                    self.writes().index(other).skip(self.count_at_close(writer, other) as int),
                    self.allocation,
                    position,
                ) is Some
            }
    }

    /// Whether the writer is closed with exactly this log and these counts.
    pub open spec fn has_closed_writer_log(
        self,
        writer: MemoryWriterIdentifier,
        closed: WriterLogContents,
    ) -> bool {
        &&& self.logs@.contains_key(writer)
        &&& self.logs@.index(writer) == closed
    }

    /// Whether no count recorded at a close is past the end of the log it counts, and every writer was given its identifier by these logs.
    pub open spec fn is_consistent(self) -> bool {
        &&& forall|writer: MemoryWriterIdentifier, other: MemoryWriterIdentifier|
            self.logs@.contains_key(writer) && #[trigger] self.logs@.index(
                writer,
            ).counts_at_close.contains_key(other) ==> {
                &&& self.logs@.contains_key(other)
                &&& self.logs@.index(writer).counts_at_close.index(other) <= self.logs@.index(
                    other,
                ).writes.len()
            }
        &&& forall|writer: MemoryWriterIdentifier| #[trigger]
            self.logs@.contains_key(writer) ==> writer.0 < self.next_writer
    }

    /// Makes the memory write logs of an allocation, which no writer has a log in yet, and which the allocation is given as its own.
    pub proof fn new(allocation: MemoryAllocationIdentifier) -> (tracked logs: Self)
        ensures
            logs.allocation == (MemoryAllocationIdentifier {
                write_logs: logs.logs.id(),
                ..allocation
            }),
            logs.logs@ == Map::<MemoryWriterIdentifier, WriterLogContents>::empty(),
            logs.is_consistent(),
    {
        let tracked (logs, _) = GhostMapAuth::new(Map::empty());
        let allocation = MemoryAllocationIdentifier { write_logs: logs.id(), ..allocation };
        MemoryWriteLogs { allocation, logs, next_writer: 0 }
    }

    /// Gives the allocation a new writer, with its own log that has no write in it and no close.
    pub proof fn add_writer(tracked &mut self) -> (tracked log: WriterLog)
        requires
            old(self).is_consistent(),
        ensures
            final(self).is_consistent(),
            final(self).allocation == old(self).allocation,
            final(self).logs.id() == old(self).logs.id(),
            !old(self).logs@.contains_key(log.writer()),
            final(self).logs@ == old(self).logs@.insert(
                log.writer(),
                WriterLogContents { writes: Seq::empty(), counts_at_close: Map::empty() },
            ),
            log.is_log_in(*final(self)),
            log.writes() == Seq::<MemoryWrite>::empty(),
            log.counts_at_close() == Map::<MemoryWriterIdentifier, nat>::empty(),
    {
        let writer = MemoryWriterIdentifier(self.next_writer);
        let tracked log = self.logs.insert(
            writer,
            WriterLogContents { writes: Seq::empty(), counts_at_close: Map::empty() },
        );
        self.next_writer = self.next_writer + 1;
        WriterLog { log }
    }
}

/// What the log of one writer has in it: its writes in order, and how many writes every writer had made when it last closed.
pub ghost struct WriterLogContents {
    pub writes: Seq<MemoryWrite>,
    pub counts_at_close: Map<MemoryWriterIdentifier, nat>,
}

/// The log of one writer in the memory write logs of an allocation, which only the holder of this value adds to.
pub tracked struct WriterLog {
    pub tracked log: GhostPointsTo<MemoryWriterIdentifier, WriterLogContents>,
}

impl WriterLog {
    pub open spec fn writer(self) -> MemoryWriterIdentifier {
        self.log.key()
    }

    pub open spec fn writes(self) -> Seq<MemoryWrite> {
        self.log.value().writes
    }

    pub open spec fn counts_at_close(self) -> Map<MemoryWriterIdentifier, nat> {
        self.log.value().counts_at_close
    }

    pub open spec fn is_log_in(self, logs: MemoryWriteLogs) -> bool {
        self.log.id() == logs.logs.id()
    }

    /// Whether this is a log in the memory write logs of the allocation.
    pub open spec fn is_log_of(self, allocation: MemoryAllocationIdentifier) -> bool {
        self.log.id() == allocation.write_logs
    }

    /// Records the given write into the appropriately memory writer scoped log.
    pub proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        position: nat,
        value: u8,
    )
        requires
            old(self).is_log_in(*old(logs)),
            old(logs).is_consistent(),
        ensures
            final(logs).is_consistent(),
            final(self).is_log_in(*final(logs)),
            final(self).writer() == old(self).writer(),
            final(self).writes() == old(self).writes().push(
                MemoryWrite { allocation: old(logs).allocation, position, value },
            ),
            final(self).counts_at_close() == old(self).counts_at_close(),
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).next_writer == old(logs).next_writer,
            final(logs).logs@ == old(logs).logs@.insert(
                old(self).writer(),
                final(self).log.value(),
            ),
    {
        self.log.agree(&logs.logs);
        let longer = WriterLogContents {
            writes: self.log.value().writes.push(
                MemoryWrite { allocation: logs.allocation, position, value },
            ),
            counts_at_close: self.log.value().counts_at_close,
        };
        self.log.update(&mut logs.logs, longer);
        assert(logs.logs@ =~= old(logs).logs@.insert(old(self).log.key(), longer));
    }

    /// Records that the writer was closed, and what all other writers have done at the same instant of the close.
    pub proof fn observe_close(tracked &mut self, tracked logs: &mut MemoryWriteLogs)
        requires
            old(self).is_log_in(*old(logs)),
            old(logs).is_consistent(),
        ensures
            final(logs).is_consistent(),
            forall|other: MemoryWriterIdentifier|
                #![trigger final(logs).count_at_close(old(self).writer(), other)]
                old(logs).count_at_close(old(self).writer(), other) <= final(logs).count_at_close(
                    old(self).writer(),
                    other,
                ),
            final(self).is_log_in(*final(logs)),
            final(self).writer() == old(self).writer(),
            final(self).writes() == old(self).writes(),
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).next_writer == old(logs).next_writer,
            final(logs).writes() == old(logs).writes(),
            final(logs).logs@ == old(logs).logs@.insert(
                old(self).writer(),
                final(self).log.value(),
            ),
            final(self).counts_at_close() == if old(logs).has_written_since_close(
                old(self).writer(),
            ) {
                old(logs).writes().map_values(|writes: Seq<MemoryWrite>| writes.len())
            } else {
                old(self).counts_at_close()
            },
    {
        self.log.agree(&logs.logs);
        if logs.has_written_since_close(self.writer()) {
            let closed = WriterLogContents {
                writes: self.log.value().writes,
                counts_at_close: logs.writes().map_values(|writes: Seq<MemoryWrite>| writes.len()),
            };
            self.log.update(&mut logs.logs, closed);
            assert(logs.logs@ =~= old(logs).logs@.insert(old(self).log.key(), closed));
        } else {
            assert(logs.logs@ =~= old(logs).logs@.insert(old(self).log.key(), self.log.value()));
        }
        assert(logs.writes() =~= old(logs).writes());
    }

    /// Shows that the logs have exactly this log for the writer.
    pub proof fn lemma_is_the_log_of_its_writer(tracked &self, tracked logs: &MemoryWriteLogs)
        requires
            self.is_log_in(*logs),
        ensures
            logs.logs@.contains_key(self.writer()),
            logs.logs@.index(self.writer()) == self.log.value(),
            logs.writes().contains_key(self.writer()),
            logs.writes().index(self.writer()) == self.writes(),
    {
        self.log.agree(&logs.logs);
    }

    /// Shows that two logs in the same memory write logs are of two writers.
    pub proof fn lemma_logs_are_of_two_writers(tracked &mut self, tracked other: &Self)
        requires
            old(self).log.id() == other.log.id(),
        ensures
            final(self).log.id() == old(self).log.id(),
            final(self).log.value() == old(self).log.value(),
            final(self).writer() == old(self).writer(),
            final(self).writer() != other.writer(),
    {
        self.log.disjoint(&other.log);
    }
}

/// The value of the last of the writes to the byte at the position, if one of them is to it.
pub open spec fn last_value_written_to(
    writes: Seq<MemoryWrite>,
    allocation: MemoryAllocationIdentifier,
    position: int,
) -> Option<u8> {
    let writes_to_byte = writes.filter(is_write_to(allocation, position));
    if writes_to_byte.len() == 0 {
        None
    } else {
        Some(writes_to_byte.last().value)
    }
}

/// Whether the byte may have the value: a writer's last write to it that no later write replaced, or its initial value if no writer has written it.
pub open spec fn is_possible_value(logs: MemoryWriteLogs, position: int, value: u8) -> bool {
    ||| exists|writer: MemoryWriterIdentifier| #[trigger]
        logs.last_written_value(writer, position) == Some(value) && !logs.is_replaced(
            writer,
            position,
        )
    ||| logs.allocation.initial_contents[position] == value && forall|
        writer: MemoryWriterIdentifier,
    | #[trigger]
        logs.last_written_value(writer, position) is None
}

/// Whether the memory write logs of the allocation were these at one moment, which only a read of the allocation can claim.
// VERUS: no spec function without a body in strict mode, so this one has the body `true`, which no code outside this file can see.
pub closed spec fn allocation_logs_were(
    allocation: MemoryAllocationIdentifier,
    logs: MemoryWriteLogs,
) -> bool {
    true
}

/// Whether the value was possible for the byte at one moment, when the memory write logs had exactly these logs for the writer and the closed writers.
pub open spec fn allocation_holds_possible_value(
    allocation: MemoryAllocationIdentifier,
    position: int,
    value: u8,
    writer: MemoryWriterIdentifier,
    write_log: Seq<MemoryWrite>,
    closed_writer_logs: Map<MemoryWriterIdentifier, WriterLogContents>,
) -> bool {
    exists|logs: MemoryWriteLogs|
        {
            &&& #[trigger] allocation_logs_were(allocation, logs)
            &&& logs.allocation == allocation
            &&& logs.logs.id() == allocation.write_logs
            &&& logs.is_consistent()
            &&& logs.writes().contains_key(writer)
            &&& logs.writes().index(writer) == write_log
            &&& forall|closed_writer: MemoryWriterIdentifier| #[trigger]
                closed_writer_logs.contains_key(closed_writer) ==> logs.has_closed_writer_log(
                    closed_writer,
                    closed_writer_logs.index(closed_writer),
                )
            &&& is_possible_value(logs, position, value)
        }
}

/// Whether the byte at the position in the allocation ever holds the value, which only bytes that read or wrote it there can claim.
pub open spec fn allocation_ever_holds(
    allocation: MemoryAllocationIdentifier,
    position: int,
    value: u8,
) -> bool {
    exists|writes: Seq<MemoryWrite>| #[trigger] allocation_read(allocation, position, value, writes)
}

/// Whether the byte had the value at a moment when the reader's writes to it were the log's, which only its reads and writes can claim.
pub open spec fn allocation_holds_since_last_write(
    allocation: MemoryAllocationIdentifier,
    position: int,
    value: u8,
    write_log: Seq<MemoryWrite>,
) -> bool {
    allocation_read(
        allocation,
        position,
        value,
        write_log.filter(is_write_to(allocation, position)),
    )
}

/// Whether the byte had the value when the reader's writes to it were exactly these, which only its reads and writes can claim.
// VERUS: no spec function without a body in strict mode, so this one has the body `true`, which no code outside this file can see.
pub closed spec fn allocation_read(
    allocation: MemoryAllocationIdentifier,
    position: int,
    value: u8,
    writes: Seq<MemoryWrite>,
) -> bool {
    true
}

/// Whether a write is to the byte at the position in the allocation.
pub open spec fn is_write_to(allocation: MemoryAllocationIdentifier, position: int) -> spec_fn(
    MemoryWrite,
) -> bool {
    |write: MemoryWrite| write.allocation == allocation && write.position == position
}

/// The writes of the log that are to the allocation, in order.
pub open spec fn writes_to_allocation(
    write_log: Seq<MemoryWrite>,
    allocation: MemoryAllocationIdentifier,
) -> Seq<MemoryWrite> {
    write_log.filter(|write: MemoryWrite| write.allocation == allocation)
}

/// Shows that a log narrowed to an allocation keeps every write to each of the allocation's bytes.
pub broadcast proof fn lemma_writes_to_allocation_keep_writes_to_byte(
    write_log: Seq<MemoryWrite>,
    allocation: MemoryAllocationIdentifier,
    position: int,
)
    ensures
        #[trigger] writes_to_allocation(write_log, allocation).filter(
            is_write_to(allocation, position),
        ) == write_log.filter(is_write_to(allocation, position)),
    decreases write_log.len(),
{
    reveal(Seq::filter);
    if write_log.len() > 0 {
        let rest = write_log.drop_last();
        let last = write_log.last();
        let to_allocation = |write: MemoryWrite| write.allocation == allocation;
        lemma_writes_to_allocation_keep_writes_to_byte(rest, allocation, position);
        if to_allocation(last) {
            assert(rest.filter(to_allocation).push(last).drop_last() =~= rest.filter(
                to_allocation,
            ));
        }
    }
}

/// Shows that writes to other bytes are not among the writes to this byte.
pub proof fn lemma_other_bytes_are_filtered_out(
    allocation: MemoryAllocationIdentifier,
    position: int,
    write_log: Seq<MemoryWrite>,
    longer: Seq<MemoryWrite>,
)
    requires
        write_log.is_prefix_of(longer),
        forall|index: int|
            write_log.len() <= index < longer.len() ==> (#[trigger] longer[index]).allocation
                != allocation || longer[index].position != position,
    ensures
        longer.filter(is_write_to(allocation, position)) == write_log.filter(
            is_write_to(allocation, position),
        ),
{
    let added = longer.skip(write_log.len() as int);
    let pred = is_write_to(allocation, position);
    assert(longer =~= write_log + added);
    Seq::filter_distributes_over_add(write_log, added, pred);
    if added.filter(pred).len() > 0 {
        assert(added.filter(pred).contains(added.filter(pred)[0]));
        added.lemma_filter_pred(pred, 0);
        added.lemma_filter_contains_rev(pred, added.filter(pred)[0]);
        let index = choose|index: int|
            0 <= index < added.len() && added[index] == added.filter(pred)[0];
        assert(longer[write_log.len() + index] == added[index]);
    }
    assert(added.filter(pred) =~= Seq::<MemoryWrite>::empty());
    assert(write_log.filter(pred) + added.filter(pred) =~= write_log.filter(pred));
}

/// Shows that what was read from a byte still holds after writes to other bytes.
pub proof fn lemma_read_holds_after_writes_to_other_bytes(
    allocation: MemoryAllocationIdentifier,
    position: int,
    value: u8,
    write_log: Seq<MemoryWrite>,
    longer: Seq<MemoryWrite>,
)
    requires
        allocation_holds_since_last_write(allocation, position, value, write_log),
        write_log.is_prefix_of(longer),
        forall|index: int|
            write_log.len() <= index < longer.len() ==> (#[trigger] longer[index]).allocation
                != allocation || longer[index].position != position,
    ensures
        allocation_holds_since_last_write(allocation, position, value, longer),
{
    lemma_other_bytes_are_filtered_out(allocation, position, write_log, longer);
}

/// A representation of a single byte that was written at some point in time.
pub ghost struct MemoryWrite {
    pub allocation: MemoryAllocationIdentifier,
    pub position: nat,
    pub value: u8,
}

} // verus!
