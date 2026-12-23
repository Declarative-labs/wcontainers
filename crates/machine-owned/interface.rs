#![no_std]

use vstd::prelude::*;

verus! {

/// Something that belongs to exactly one machine.
pub trait MachineOwned {
    spec fn machine(&self) -> MachineIdentifier;
}

/// The unique identifier for a "machine", which is presumed to own its associated hardware exclusively.
///
/// We cannot verify that ownership exclusivity, so that property is a trusted assumption that implementations must uphold.
pub ghost struct MachineIdentifier(pub vstd::tokens::InstanceId);

/// The number that identifies one logical core of a machine, which exec code passes as a `u64` of the same value.
pub type CoreIndex = nat;

} // verus!
