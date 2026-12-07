#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;

verus! {

/// The calls Windows gives a thread to choose the processors of one group it may run on and to read the processor it runs on, as GetThreadGroupAffinity, SetThreadGroupAffinity and GetCurrentProcessorNumberEx name them.
pub trait Win32ThreadGroupAffinity: Sync {
    /// A processor group and a mask of the processors in it, as GROUP_AFFINITY holds them.
    type GroupAffinity: Send + PartialEq;

    type ThreadGroupAffinityError: Send;

    type SetThreadGroupAffinityError: Send;

    type GroupAffinityOfOneError: Send;

    type ActiveProcessorsError: Send;

    /// Reads the calling thread's processor group and the processors in it the thread may run on.
    fn thread_group_affinity(&self) -> Result<Self::GroupAffinity, Self::ThreadGroupAffinityError>;

    /// Lets the calling thread run on the processors of the affinity only.
    fn set_thread_group_affinity(&self, affinity: &Self::GroupAffinity) -> Result<
        (),
        Self::SetThreadGroupAffinityError,
    >;

    /// Makes the affinity that holds one processor, by its group and its number in the group.
    fn group_affinity_of_one(&self, group: u16, number: u8) -> Result<
        Self::GroupAffinity,
        Self::GroupAffinityOfOneError,
    >;

    /// Reads the group and the number of the processor the calling thread runs on now.
    fn current_processor(&self) -> (u16, u8);

    /// Lists each active processor by its group and number, with the identification the processor reports for itself.
    fn active_processors(&self) -> Result<Vec<(u16, u8, u64)>, Self::ActiveProcessorsError>;
}

} // verus!
