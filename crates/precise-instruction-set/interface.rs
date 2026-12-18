#![no_std]

pub mod distinct_precise_instructions;

use vstd::prelude::*;
use wcontainers_processor_architecture::{
    InstructionBehavior, MemoryDelta, ProcessorArchitecture, ProcessorState, RelativeMachineState,
};

verus! {

/// One choice of behavior for every instruction of an architecture.
pub trait PreciseInstructionSet<Architecture: ProcessorArchitecture>: Sized where
    Architecture::PreciseInstruction: InstructionBehavior<Architecture>,
 {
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
            forall|index: int|
                0 <= index < measurements@.len() ==> (
                #[trigger] measurements@[index].1).instruction() == measurements@[index].0,
        ensures
            forall|index: int|
                0 <= index < measurements@.len() ==> set.pinned_behavior(
                    #[trigger] measurements@[index].0,
                ) == measurements@[index].1,
        no_unwind
    ;

    broadcast proof fn lemma_always_true(&self, instruction: Architecture::Instruction)
        ensures
            (#[trigger] self.pinned_behavior(instruction)).instruction() == instruction,
    ;

    fn to_precise(&self, instruction: Architecture::Instruction) -> (precise_instruction:
        Architecture::PreciseInstruction)
        ensures
            precise_instruction == self.pinned_behavior(instruction),
        no_unwind
    ;
}

/// The machine state after the next instruction.
pub open spec fn state_after<Architecture: ProcessorArchitecture>(
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    before: RelativeMachineState<Architecture>,
    // the required deltas to reconstruct the executable memory that contains the instruction that before is going to execute
    instruction_memory: Seq<MemoryDelta<'static, Architecture>>,
) -> RelativeMachineState<Architecture> where
    Architecture::PreciseInstruction: InstructionBehavior<Architecture>,
 {
    match wcontainers_processor_architecture::next_instruction(
        RelativeMachineState { processor: before.processor, memory_mutations: instruction_memory },
    ) {
        Ok((instruction, instruction_bytes)) => precise_instruction_set.pinned_behavior(
            instruction,
        ).behavior(before, instruction_bytes),
        Err(reason) => RelativeMachineState {
            processor: before.processor.as_if_no_instruction(reason),
            memory_mutations: before.memory_mutations,
        },
    }
}

/// The machine state after this many instructions, each read from the same instruction memory.
pub open spec fn state_after_instructions<Architecture: ProcessorArchitecture>(
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    before: RelativeMachineState<Architecture>,
    instruction_memory: Seq<MemoryDelta<'static, Architecture>>,
    count: nat,
) -> RelativeMachineState<Architecture> where
    Architecture::PreciseInstruction: InstructionBehavior<Architecture>,

    decreases count,
{
    if count == 0 {
        before
    } else {
        state_after_instructions(
            precise_instruction_set,
            state_after(precise_instruction_set, before, instruction_memory),
            instruction_memory,
            (count - 1) as nat,
        )
    }
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_precise_instruction_set_default {
    PreciseInstructionSet::lemma_always_true,
}

} // verus!
