use vstd::prelude::*;

use crate::memory_allocation::*;

verus! {

/// The current writer policy of an allocation, which defines what behavior can occur at runtime.
pub ghost struct WriterPolicy {
    /// Whether the write may be made while this policy is active.
    pub allows: spec_fn(ByteValue) -> bool,
    pub access_ordering: AccessOrdering,
}

} // verus!
