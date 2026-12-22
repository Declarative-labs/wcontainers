#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_instruction_behavior_probe::Recording;
use wcontainers_processor_architecture::{
    ExecutionState, InstructionBehavior, MemoryDelta, ProcessorArchitecture,
};

verus! {

/// The thing responsible for telling which known behavior of its instruction a recording is of.
pub trait InstructionBehaviorClassifier<Architecture: ProcessorArchitecture> where
    Architecture::PreciseInstruction: InstructionBehavior<Architecture>,
 {
    fn classify_recording(
        recording: Recording<
            Architecture,
            impl InfallibleIterator<
                Item = (
                    ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
                    ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
                ),
            >,
        >,
    ) -> (classified: Result<Measurement<Architecture>, IndistinguishableBehaviors<Architecture>>)
        requires
            forall|index: int|
                0 <= index < recording.cases.remaining().len() ==> (
                wcontainers_processor_architecture::next_instruction(
                    (#[trigger] recording.cases.remaining()[index]).0@,
                ) matches Ok((next, _)) && next == recording.instruction),
        ensures
            match classified {
                Ok(Measurement::Known { instruction, behavior }) => {
                    &&& instruction == recording.instruction
                    &&& Architecture::known_behaviors(instruction).contains(behavior)
                    &&& forall|known: Architecture::PreciseInstruction| #[trigger]
                        Architecture::known_behaviors(instruction).contains(known) ==> (
                        agrees_with_each_case(known, recording.cases.remaining()) <==> known
                            == behavior)
                },
                // A recording with no case is of no known behavior, and a probe gives none: a generator gives at least one state.
                Ok(Measurement::Unknown { instruction }) => {
                    &&& instruction == recording.instruction
                    &&& forall|known: Architecture::PreciseInstruction| #[trigger]
                        Architecture::known_behaviors(instruction).contains(known)
                            ==> !agrees_with_each_case(known, recording.cases.remaining())
                },
                Err(IndistinguishableBehaviors { instruction, first, second }) => {
                    &&& instruction == recording.instruction
                    &&& first != second
                    &&& Architecture::known_behaviors(instruction).contains(first)
                    &&& Architecture::known_behaviors(instruction).contains(second)
                    &&& agrees_with_each_case(first, recording.cases.remaining())
                    &&& agrees_with_each_case(second, recording.cases.remaining())
                },
            },
        no_unwind
    ;
}

/// The known behavior of its instruction that one recording is of, or that it is of none.
pub enum Measurement<Architecture: ProcessorArchitecture> {
    /// Exactly this known behavior agrees with every case.
    Known { instruction: Architecture::Instruction, behavior: Architecture::PreciseInstruction },
    /// No known behavior agrees with every case.
    Unknown { instruction: Architecture::Instruction },
}

#[derive(Debug, Error)]
#[verifier::external_derive]
#[error("no case of the recording tells two known behaviors of its instruction apart")]
pub struct IndistinguishableBehaviors<Architecture: ProcessorArchitecture> {
    pub instruction: Architecture::Instruction,
    pub first: Architecture::PreciseInstruction,
    pub second: Architecture::PreciseInstruction,
}

/// Whether there is a case and the behavior agrees with each of the cases.
pub open spec fn agrees_with_each_case<Architecture: ProcessorArchitecture>(
    behavior: Architecture::PreciseInstruction,
    cases: Seq<
        (
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        ),
    >,
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    &&& cases.len() > 0
    &&& forall|index: int|
        0 <= index < cases.len() ==> agrees_with_case(behavior, #[trigger] cases[index])
}

/// Whether the behavior, from the state before of the case, expects the processor of its state after and leaves the memory of its state after.
pub open spec fn agrees_with_case<Architecture: ProcessorArchitecture>(
    behavior: Architecture::PreciseInstruction,
    case: (
        ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
    ),
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    match wcontainers_processor_architecture::next_instruction(case.0@) {
        Ok((_, instruction_bytes)) => {
            &&& Architecture::is_expected(
                case.1.processor,
                behavior.processor_state_expectation(case.0@, instruction_bytes),
            )
            &&& leave_same_memory(
                behavior.behavior(case.0@, instruction_bytes).memory_mutations,
                case.1.memory_mutations@,
            )
        },
        Err(_) => false,
    }
}

/// Whether the two lists of memory changes leave every address the same byte, which is zero where no change assigns one, and the same permission.
pub open spec fn leave_same_memory<Architecture: ProcessorArchitecture>(
    first: Seq<MemoryDelta<'static, Architecture>>,
    second: Seq<MemoryDelta<'static, Architecture>>,
) -> bool {
    forall|address: u64|
        {
            &&& (match #[trigger] wcontainers_processor_architecture::byte_at(first, address) {
                Some(byte) => byte,
                None => u8::MIN,
            }) == (match wcontainers_processor_architecture::byte_at(second, address) {
                Some(byte) => byte,
                None => u8::MIN,
            })
            &&& wcontainers_processor_architecture::permission_at(first, address)
                == wcontainers_processor_architecture::permission_at(second, address)
        }
}

} // verus!
