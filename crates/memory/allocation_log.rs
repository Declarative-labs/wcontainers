use vstd::prelude::*;
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;

verus! {

/// One allocation of a machine's memory that a logical core made or ended.
pub ghost enum MemoryAllocationChange {
    Allocated(MemoryAllocationIdentifier),
    Deallocated(MemoryAllocationIdentifier),
}

/// The log of the allocations one logical core made and ended, which only allocating and deallocating add to.
pub tracked struct MemoryAllocationLog(
    #[allow(dead_code, reason = "only Verus reads a ghost field")]
    ghost Seq<MemoryAllocationChange>,
);

/// The changes in the log, in chronological order.
pub closed spec fn allocation_log_as_sequence(log: MemoryAllocationLog) -> Seq<
    MemoryAllocationChange,
> {
    log.0
}

} // verus!
