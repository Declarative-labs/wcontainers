#![no_std]

use vstd::prelude::*;
use wcontainers_processor_architecture::{
    InstructionBehavior, NoInstruction, ProcessorArchitecture, RelativeMachineState,
};

verus! {

/// One choice of behavior for every instruction of an architecture.
pub trait PreciseInstructionSet<Architecture: ProcessorArchitecture>: Sized {
    spec fn pinned_behavior(
        &self,
        instruction: Architecture::Instruction,
    ) -> Architecture::PreciseInstruction;

    fn from_measurements(
        measurements: &[(Architecture::Instruction, Architecture::PreciseInstruction)],
    ) -> (set: Self)
        requires
            forall|first: int, second: int|
                0 <= first < second < measurements@.len() ==> measurements@[first].0
                    != measurements@[second].0,
        ensures
            forall|index: int|
                0 <= index < measurements@.len() ==> set.pinned_behavior(
                    #[trigger] measurements@[index].0,
                ) == measurements@[index].1,
        no_unwind
    ;

    fn to_precise(&self, instruction: Architecture::Instruction) -> (precise_instruction:
        Architecture::PreciseInstruction)
        ensures
            precise_instruction == self.pinned_behavior(instruction),
        no_unwind
    ;
}

/// The machine state after the next instruction, with the behavior that the set pins for it, or why there is no next instruction.
pub open spec fn state_after<
    Architecture: ProcessorArchitecture,
    PreciseSet: PreciseInstructionSet<Architecture>,
>(precise_instruction_set: PreciseSet, before: RelativeMachineState<Architecture>) -> Result<
    RelativeMachineState<Architecture>,
    NoInstruction,
> where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    match Architecture::next_instruction(before) {
        Ok(instruction) => Ok(
            precise_instruction_set.pinned_behavior(instruction).behavior(before),
        ),
        Err(reason) => Err(reason),
    }
}

} // verus!
