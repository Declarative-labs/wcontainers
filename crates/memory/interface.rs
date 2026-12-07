#![no_std]

use vstd::prelude::*;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_volatile_bytes::SharedVolatileBytesMut;
#[allow(
    unused_imports,
    reason = "only specifications use it, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// The memory of a machine.
pub trait Memory: MachineOwned + Sync {
    /// The view of this machine's memory that each allocation is seen through.
    type View: SharedVolatileBytesMut;

    type AllocateError;

    /// Makes an allocation of `length` bytes of this machine's memory and returns a view of all of it.
    fn allocate(&self, length: u64) -> (allocated: Result<Self::View, Self::AllocateError>)
        ensures
            allocated matches Ok(view) ==> {
                let target = view.spec_view_target();

                &&& target.length == length
                &&& target.ownership.frac() == 1real
                &&& target.ownership@.machine == self.machine()
            },
    ;

    /// Ends the allocation of a view of this machine's memory that holds all of it.
    fn deallocate(&self, view: Self::View)
        requires
            view.spec_view_target().ownership@.machine == self.machine(),
            view.spec_view_target().ownership.frac() == 1real,
    ;
}

} // verus!
