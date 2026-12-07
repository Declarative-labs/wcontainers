#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;

verus! {

/// The calls Linux gives a thread to choose the CPUs it may run on and to read the CPU it runs on, as sched_setaffinity(2), sched_getaffinity(2) and sched_getcpu(3) name them.
pub trait LinuxCpuAffinity: Sync {
    /// A set of CPUs, by the numbers Linux gives them.
    type CpuSet: Send + PartialEq;

    type ThreadCpusError: Send;

    type SetThreadCpusError: Send;

    type CpuSetOfOneError: Send;

    type OnlineCpusError: Send;

    /// Reads the CPUs the calling thread may run on.
    fn thread_cpus(&self) -> Result<Self::CpuSet, Self::ThreadCpusError>;

    /// Lets the calling thread run on the CPUs of the set only.
    fn set_thread_cpus(&self, cpus: &Self::CpuSet) -> Result<(), Self::SetThreadCpusError>;

    /// Makes the set that holds one CPU.
    fn cpu_set_of_one(&self, cpu: u64) -> Result<Self::CpuSet, Self::CpuSetOfOneError>;

    /// Reads the CPU the calling thread runs on now.
    fn current_cpu(&self) -> u64;

    /// Lists each online CPU with the identification its processor reports for it.
    fn online_cpus(&self) -> Result<Vec<(u64, u64)>, Self::OnlineCpusError>;
}

} // verus!
