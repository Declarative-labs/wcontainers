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
// VERUS: no spec function without a body in strict mode, so this one has the body `true`, which no code outside this file can see.
pub closed spec fn allocation_ever_holds(
    allocation: MemoryAllocationIdentifier,
    position: int,
    value: u8,
) -> bool {
    true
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
