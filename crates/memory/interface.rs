#![no_std]

pub mod allocation_log;

use vstd::prelude::*;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_volatile_bytes::SharedVolatileBytesMut;

verus! {

/// The memory of a machine.
pub trait Memory: MachineOwned + Sync {
    /// The view of this machine's memory that each allocation is seen through.
    type View: SharedVolatileBytesMut;

    type AllocateError;
}

} // verus!
