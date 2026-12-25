#![no_std]

use vstd::prelude::*;

verus! {

/// A set of invariants of which a proof can have only one open at a time.
#[derive(Clone, Copy)]
pub ghost enum InvariantNamespace {
    /// The namespace of vstd's atomics, which must stay first because vstd numbers it 0.
    VstdAtomics,
    MemoryWriteLogs,
    AllocationAccounting,
    SchedulerLog,
}

} // verus!
