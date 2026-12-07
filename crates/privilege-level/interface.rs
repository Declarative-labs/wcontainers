#![no_std]

use vstd::prelude::*;

verus! {

/// The stateful parts and instructions of a processor that one privilege level has beyond the unprivileged ones.
///
/// Unprivileged instructions are expected to behave alike at every level.
pub trait PrivilegeLevel {
    /// The stateful parts of the processor that only this level has.
    type PrivilegedProcessorSubset: Clone + Eq;
    /// The instructions that this level adds.
    type PrivilegedInstruction: Copy + Eq;
    /// Those instructions, each with a pinned behavior.
    type PrecisePrivilegedInstruction: Copy + Eq;
    // VERUS: no `impl Trait` in a trait.
    type SpecificInstructions: Iterator<Item = Self::PrivilegedInstruction>;

    /// `==` on the instructions this level adds holds exactly for the same value.
    proof fn equality_is_identity()
        ensures
            vstd::laws_eq::obeys_concrete_eq::<Self::PrivilegedInstruction>(),
    ;

    /// A clone of this level's stateful parts is the same value.
    proof fn clone_is_identity()
        ensures
            vstd::pervasive::obeys_clone_eq::<Self::PrivilegedProcessorSubset>(),
    ;

    /// Returns the set of instructions this level adds.
    fn list_specific_instructions() -> Self::SpecificInstructions;
}

} // verus!
