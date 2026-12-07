#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;

verus! {

/// The calls Windows gives a thread to choose and read its processors: GetThreadGroupAffinity, SetThreadGroupAffinity, GetCurrentProcessorNumberEx.
pub trait Win32ThreadGroupAffinity: Sync {
    /// A processor group and a mask of processors in it, as GROUP_AFFINITY holds them.
    type GroupAffinity: Send + PartialEq;

    type ThreadGroupAffinityError: Send;

    type SetThreadGroupAffinityError: Send;

    type GroupAffinityOfOneError: Send;

    type ActiveProcessorsError: Send;

    /// Reads the calling thread's group and the processors in it the thread may run on.
    fn thread_group_affinity(&self) -> Result<Self::GroupAffinity, Self::ThreadGroupAffinityError>;

    /// Lets the calling thread run on the processors of the affinity only.
    fn set_thread_group_affinity(&self, affinity: &Self::GroupAffinity) -> Result<
        (),
        Self::SetThreadGroupAffinityError,
    >;

    /// Makes the affinity that holds one processor, by its group and number.
    fn group_affinity_of_one(&self, group: u16, number: u8) -> Result<
        Self::GroupAffinity,
        Self::GroupAffinityOfOneError,
    >;

    /// Reads the group and number of the processor the calling thread runs on.
    fn current_processor(&self) -> (u16, u8);

    /// Lists each active processor by group and number, with the identification it reports.
    fn active_processors(&self) -> Result<Vec<(u16, u8, u64)>, Self::ActiveProcessorsError>;
}

} // verus!
