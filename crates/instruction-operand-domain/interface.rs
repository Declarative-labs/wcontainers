#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_processor_architecture::{
    ExecutionState, MemoryDelta, ProcessorArchitecture, RelativeMachineState,
};

verus! {

/// A model of the operands of an architecture's instructions.
///
/// An operand is one input of an instruction whose type does not depend on the types of its other inputs.
pub trait InstructionOperandDomain<Architecture: ProcessorArchitecture>: Sized {
    type OperandType: Copy + Eq;

    type OperandValue: Copy;

    type Error;

    // VERUS: no `impl Trait` in a trait, so each returned iterator is a named type.
    type OperandTypes<'domain>: InfallibleIterator<Item = Self::OperandType> where Self: 'domain;

    type CriticalValues<'domain>: InfallibleIterator<Item = Self::OperandValue> where Self: 'domain;

    /// The type of each of the instruction's operands, in the order of its signature.
    spec fn operand_types(&self, instruction: Architecture::Instruction) -> Seq<Self::OperandType>;

    /// The values of the type at which the behavior of an instruction can change.
    spec fn critical_values(&self, operand_type: Self::OperandType) -> Seq<Self::OperandValue>;

    /// The machine state in which the next instruction executed is the given instruction with the given operands.
    spec fn built_state(
        &self,
        instruction: Architecture::Instruction,
        operands: Seq<Self::OperandValue>,
    ) -> RelativeMachineState<Architecture>;

    /// Returns the type of each of the instruction's operands, in the order of its signature.
    fn list_operand_types(&self, instruction: Architecture::Instruction) -> (operand_types:
        Self::OperandTypes<'_>)
        ensures
            operand_types.remaining() == self.operand_types(instruction),
        no_unwind
    ;

    /// Returns the values of the type at which the behavior of an instruction can change.
    fn generate_critical_values(&self, operand_type: Self::OperandType) -> (critical_values:
        Self::CriticalValues<'_>)
        ensures
            critical_values.remaining() == self.critical_values(operand_type),
            critical_values.remaining().len() > 0,
        no_unwind
    ;

    /// Returns an execution state in which the next instruction executed is the given instruction with the given operands.
    ///
    /// The operands are in the order of the instruction's signature.
    fn build_state(
        &self,
        instruction: Architecture::Instruction,
        operands: &[Self::OperandValue],
    ) -> (built: Result<
        ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        Self::Error,
    >)
        ensures
            built matches Ok(state) ==> {
                &&& state@.processor == self.built_state(instruction, operands@).processor
                &&& wcontainers_processor_architecture::are_same_assignments(
                    state@.memory_mutations,
                    self.built_state(instruction, operands@).memory_mutations,
                )
                &&& wcontainers_processor_architecture::next_instruction(state@) matches Ok(
                    (next, _),
                ) && next == instruction
            },
        no_unwind
    ;
}

} // verus!
