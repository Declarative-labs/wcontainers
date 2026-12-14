#![no_std]

use vstd::prelude::*;
use wcontainers_processor_architecture::ProcessorArchitecture;

verus! {

/// One choice of behavior for every instruction of an architecture.
pub trait PreciseInstructionSet<Architecture: ProcessorArchitecture>: Sized {
    spec fn pinned_behavior(
        &self,
        instruction: Architecture::Instruction,
    ) -> Architecture::PreciseInstruction;

    fn from_measurements(
        measurements: &[(Architecture::Instruction, Architecture::PreciseInstruction)],
    ) -> Self
        no_unwind
    ;

    fn to_precise(&self, instruction: Architecture::Instruction) -> (precise_instruction:
        Architecture::PreciseInstruction)
        ensures
            precise_instruction == self.pinned_behavior(instruction),
        no_unwind
    ;
}

} // verus!
