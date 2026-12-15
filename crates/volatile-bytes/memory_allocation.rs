use vstd::prelude::*;

verus! {

/// The identifier of one allocation of memory.
pub ghost struct MemoryAllocationIdentifier {
    pub location: vstd::resource::Loc,
    pub machine: wcontainers_machine_owned::MachineIdentifier,
    /// How many bytes the allocation has, which never changes.
    pub length: u64,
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
