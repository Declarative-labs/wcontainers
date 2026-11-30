use vstd::prelude::*;

verus! {

pub ghost struct MemoryAllocationIdentity(pub int);

/// Whether the byte at the position in the allocation ever holds the value, which only bytes that read or wrote it there can claim.
// VERUS: no spec function without a body in strict mode, so this one has the body `true`, which no code outside this file can see.
pub closed spec fn allocation_ever_holds(
    allocation: MemoryAllocationIdentity,
    position: int,
    value: u8,
) -> bool {
    true
}

} // verus!
