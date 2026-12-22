use vstd::prelude::*;
use wcontainers_core_account::CoreAccount;
use wcontainers_memory_write_logs::memory_allocation::MemoryAllocationIdentifier;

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

/// How many of the changes made the allocation, less how many ended it.
pub open spec fn allocation_count_change(
    changes: Seq<MemoryAllocationChange>,
    allocation: MemoryAllocationIdentifier,
) -> int
    decreases changes.len(),
{
    if changes.len() == 0 {
        0
    } else {
        let last = changes.last();
        allocation_count_change(changes.drop_last(), allocation) + if last
            == MemoryAllocationChange::Allocated(allocation) {
            1int
        } else if last == MemoryAllocationChange::Deallocated(allocation) {
            -1int
        } else {
            0int
        }
    }
}

/// Whether the later log extends the earlier one and the share change of each allocation is the count its added changes made.
pub open spec fn accounts_for_allocations(
    earlier: Seq<MemoryAllocationChange>,
    later: Seq<MemoryAllocationChange>,
    share_change: spec_fn(MemoryAllocationIdentifier) -> real,
) -> bool {
    &&& earlier.is_prefix_of(later)
    &&& forall|allocation: MemoryAllocationIdentifier| #[trigger]
        share_change(allocation) == allocation_count_change(
            later.skip(earlier.len() as int),
            allocation,
        ) as real
}

/// The fraction of the allocation that the logical core made and has not accounted for in an address space.
pub open spec fn fraction_not_accounted_for(
    allocation_log: Seq<MemoryAllocationChange>,
    account: impl CoreAccount,
    allocation: MemoryAllocationIdentifier,
) -> real {
    allocation_count_change(allocation_log, allocation) as real - account.fraction_placed(
        allocation,
    )
}

/// Whether the logical core has accounted in address spaces for every allocation it made or ended.
pub open spec fn has_accounted_for_all(
    allocation_log: Seq<MemoryAllocationChange>,
    account: impl CoreAccount,
) -> bool {
    forall|allocation: MemoryAllocationIdentifier|
        #![trigger fraction_not_accounted_for(allocation_log, account, allocation)]
        #![trigger account.fraction_placed(allocation)]
        fraction_not_accounted_for(allocation_log, account, allocation) == 0real
}

} // verus!
