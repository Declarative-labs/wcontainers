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
}

/// Who writes to memory.
pub ghost enum MemoryWriter {
    LogicalCore(nat),
    /// A device writing via [DMA](https://en.wikipedia.org/wiki/Direct_memory_access).
    Device(nat),
}

/// A proof primitive for tracking byte write operations to a buffer that may be written to in parallel, without forcing runtime coordination cost.
pub tracked struct MemoryWriteLogs {
    pub ghost allocation: MemoryAllocationIdentifier,
    pub tracked logs: GhostMapAuth<MemoryWriter, Seq<MemoryWrite>>,
    /// For each writer that has closed, how many writes every writer had made when it last closed.
    pub ghost counts_at_close: Map<MemoryWriter, Map<MemoryWriter, nat>>,
}

impl MemoryWriteLogs {
    pub open spec fn writes(self) -> Map<MemoryWriter, Seq<MemoryWrite>> {
        self.logs@
    }

    /// The last thing the given MemoryWriter wrote at the given position, if it wrote anything at all.
    pub open spec fn last_written_value(self, writer: MemoryWriter, position: int) -> Option<u8> {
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
    pub open spec fn count_at_close(self, writer: MemoryWriter, other: MemoryWriter) -> nat {
        if self.counts_at_close.index(writer).contains_key(other) {
            self.counts_at_close.index(writer).index(other)
        } else {
            0
        }
    }

    /// Whether the writer has never closed, or has written since it last closed.
    pub open spec fn has_written_since_close(self, writer: MemoryWriter) -> bool {
        ||| !self.counts_at_close.contains_key(writer)
        ||| self.count_at_close(writer, writer) != self.writes().index(writer).len()
    }

    /// Whether the writer closed after its last write to the byte at the position, and another writer has written the byte since.
    pub open spec fn is_replaced(self, writer: MemoryWriter, position: int) -> bool {
        &&& self.counts_at_close.contains_key(writer)
        &&& last_value_written_to(
            self.writes().index(writer).skip(self.count_at_close(writer, writer) as int),
            self.allocation,
            position,
        ) is None
        &&& exists|other: MemoryWriter|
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

    /// Makes the logs of an allocation that no writer has a log in yet.
    pub proof fn new(allocation: MemoryAllocationIdentifier) -> (tracked logs: Self)
        ensures
            logs.allocation == allocation,
            logs.writes() == Map::<MemoryWriter, Seq<MemoryWrite>>::empty(),
            logs.counts_at_close == Map::<MemoryWriter, Map<MemoryWriter, nat>>::empty(),
    {
        let tracked (logs, _) = GhostMapAuth::new(Map::empty());
        MemoryWriteLogs { allocation, logs, counts_at_close: Map::empty() }
    }

    /// Gives a writer that has no log yet its own log, with no write in it.
    pub proof fn add_writer(tracked &mut self, writer: MemoryWriter) -> (tracked log: WriterLog)
        requires
            !old(self).writes().contains_key(writer),
        ensures
            final(self).allocation == old(self).allocation,
            final(self).logs.id() == old(self).logs.id(),
            final(self).counts_at_close == old(self).counts_at_close,
            final(self).writes() == old(self).writes().insert(writer, Seq::empty()),
            log.is_log_in(*final(self)),
            log.writer() == writer,
            log.writes() == Seq::<MemoryWrite>::empty(),
    {
        let tracked log = self.logs.insert(writer, Seq::empty());
        WriterLog { log }
    }
}

/// The log of one writer in the memory write logs of an allocation, which only the holder of this value adds to.
pub tracked struct WriterLog {
    pub tracked log: GhostPointsTo<MemoryWriter, Seq<MemoryWrite>>,
}

impl WriterLog {
    pub open spec fn writer(self) -> MemoryWriter {
        self.log.key()
    }

    pub open spec fn writes(self) -> Seq<MemoryWrite> {
        self.log.value()
    }

    pub open spec fn is_log_in(self, logs: MemoryWriteLogs) -> bool {
        self.log.id() == logs.logs.id()
    }

    /// Records the given write into the appropriately MemoryWriter scoped log.
    pub proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        position: nat,
        value: u8,
    )
        requires
            old(self).is_log_in(*old(logs)),
        ensures
            final(self).is_log_in(*final(logs)),
            final(self).writer() == old(self).writer(),
            final(self).writes() == old(self).writes().push(
                MemoryWrite { allocation: old(logs).allocation, position, value },
            ),
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).counts_at_close == old(logs).counts_at_close,
            final(logs).writes() == old(logs).writes().insert(
                old(self).writer(),
                final(self).writes(),
            ),
    {
        self.log.agree(&logs.logs);
        let longer = self.log.value().push(
            MemoryWrite { allocation: logs.allocation, position, value },
        );
        self.log.update(&mut logs.logs, longer);
        assert(logs.logs@ =~= old(logs).logs@.insert(old(self).log.key(), longer));
    }

    /// Records that the writer was closed, and what all other writers have done at the same instant of the close.
    pub proof fn observe_close(tracked &self, tracked logs: &mut MemoryWriteLogs)
        requires
            self.is_log_in(*old(logs)),
        ensures
            final(logs).allocation == old(logs).allocation,
            final(logs).logs.id() == old(logs).logs.id(),
            final(logs).writes() == old(logs).writes(),
            final(logs).counts_at_close == if old(logs).has_written_since_close(self.writer()) {
                old(logs).counts_at_close.insert(
                    self.writer(),
                    old(logs).writes().map_values(|writes: Seq<MemoryWrite>| writes.len()),
                )
            } else {
                old(logs).counts_at_close
            },
    {
        if logs.has_written_since_close(self.writer()) {
            logs.counts_at_close = logs.counts_at_close.insert(
                self.writer(),
                logs.writes().map_values(|writes: Seq<MemoryWrite>| writes.len()),
            );
        }
    }

    /// Shows that the logs have exactly this log for the writer.
    pub proof fn lemma_is_the_log_of_its_writer(tracked &self, tracked logs: &MemoryWriteLogs)
        requires
            self.is_log_in(*logs),
        ensures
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
            final(self).writer() == old(self).writer(),
            final(self).writes() == old(self).writes(),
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
    ||| exists|writer: MemoryWriter| #[trigger]
        logs.last_written_value(writer, position) == Some(value) && !logs.is_replaced(
            writer,
            position,
        )
    ||| logs.allocation.initial_contents[position] == value && forall|writer: MemoryWriter|
     #[trigger]
        logs.last_written_value(writer, position) is None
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

/// The log of the writes made through one view of an allocation, which only a write adds to.
pub tracked struct MemoryWriteLog(
    #[allow(dead_code, reason = "only Verus reads a ghost field")]
    ghost Seq<MemoryWrite>,
);

/// The writes in the log, in order.
pub closed spec fn write_log_as_sequence(log: MemoryWriteLog) -> Seq<MemoryWrite> {
    log.0
}

} // verus!
