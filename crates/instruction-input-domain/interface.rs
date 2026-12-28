#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};

verus! {

#[allow(reviewable::method_without_clause, reason = "the contract is not written yet")]
pub trait InstructionInputDomain<Architecture: ProcessorArchitecture>: Sized {
    /// The type of one input of an instruction, which does not depend on the types of its other inputs.
    type OperandType: Copy + Eq;

    type OperandValue: Copy;

    // VERUS: no `impl Trait` in a trait, so each returned iterator is a named type.
    type OperandTypes<'domain>: InfallibleIterator<Item = Self::OperandType> where Self: 'domain;

    type CriticalValues<'domain>: InfallibleIterator<Item = Self::OperandValue> where Self: 'domain;

    type CriticalStates<'domain>: InfallibleIterator<
        Item = Result<
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
            Self::BuildStateError,
        >,
    > where Self: 'domain;

    type BuildStateError;

    /// Returns the type of each of the instruction's operands, in the order of its signature.
    fn list_operand_types(&self, instruction: Architecture::Instruction) -> Self::OperandTypes<'_>
        no_unwind
    ;

    /// Returns the values of the type at which the behavior of an instruction can change.
    fn generate_critical_values(&self, operand_type: Self::OperandType) -> Self::CriticalValues<'_>
        no_unwind
    ;

    /// Returns an execution state in which the next instruction executed is the given instruction with the given operands.
    ///
    /// The operands are in the order of the instruction's signature.
    fn build_state(
        &self,
        instruction: Architecture::Instruction,
        operands: &[Self::OperandValue],
    ) -> Result<
        ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        Self::BuildStateError,
    >
        no_unwind
    ;

    /// Returns the state of every combination of the critical values of the instruction's operands.
    fn generate_critical_states(
        &self,
        instruction: Architecture::Instruction,
    ) -> Self::CriticalStates<'_>
        no_unwind
    ;
}

} // verus!
