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

    /// The value every byte of a new allocation starts with, or none when the memory promises no starting value.
    spec fn allocated_byte_expectation() -> Option<u8>;
}

} // verus!
