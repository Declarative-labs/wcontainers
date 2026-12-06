#![no_std]

extern crate alloc;

use alloc::vec::{self, Vec};

// VERUS: `multi_cartesian_product` runs in a trusted function, so `Itertools` is imported there.
use itertools::MultiProduct;
use vstd::prelude::*;
use wcontainers_processor_architecture::{ExecutionState, ProcessorArchitecture};

// `Iterator` for `CriticalStates`, with its specification.
mod critical_states;
mod trusted;
#[cfg(test)]
mod trusted_tests;

use trusted::map_multi_cartesian_product;

verus! {

pub trait InstructionInputDomain<Architecture: ProcessorArchitecture>: Sized {
    /// The type of one input of an instruction, which does not depend on the types of its other inputs.
    type OperandType: Copy + Eq;
    type OperandValue: Copy;
    // VERUS: no `impl Trait` in a trait, so each returned iterator is a named type.
    type OperandTypes<'domain>: Iterator<Item = Self::OperandType>
    where
        Self: 'domain;
    type CriticalValues<'domain>: Iterator<Item = Self::OperandValue>
    where
        Self: 'domain;

    /// The type of each of the instruction's operands, in the order of its signature.
    spec fn operand_types(&self, instruction: Architecture::Instruction) -> Seq<Self::OperandType>;

    /// The values of the type at which the behavior of an instruction can change.
    spec fn critical_values(&self, operand_type: Self::OperandType) -> Seq<Self::OperandValue>;

    /// The execution state built for the instruction with the operands.
    spec fn state(
        &self,
        instruction: Architecture::Instruction,
        operands: Seq<Self::OperandValue>,
    ) -> ExecutionState<'static, Architecture>;

    /// Returns the type of each of the instruction's operands, in the order of its signature.
    fn list_operand_types(&self, instruction: Architecture::Instruction) -> (operand_types: Self::OperandTypes<'_>)
        ensures
            vstd::std_specs::iter::IteratorSpec::obeys_prophetic_iter_laws(&operand_types),
            vstd::std_specs::iter::IteratorSpec::remaining(&operand_types) == self.operand_types(instruction),
            vstd::std_specs::iter::IteratorSpec::produces(&operand_types) == Seq::new(vstd::std_specs::iter::IteratorSpec::remaining(&operand_types).len(), |index: int| true),
    ;

    /// Returns the values of the type at which the behavior of an instruction can change.
    fn generate_critical_values(&self, operand_type: Self::OperandType)
    -> (critical_values: Self::CriticalValues<'_>)
        ensures
            vstd::std_specs::iter::IteratorSpec::obeys_prophetic_iter_laws(&critical_values),
            vstd::std_specs::iter::IteratorSpec::remaining(&critical_values) == self.critical_values(operand_type),
            vstd::std_specs::iter::IteratorSpec::produces(&critical_values) == Seq::new(vstd::std_specs::iter::IteratorSpec::remaining(&critical_values).len(), |index: int| true),
    ;

    /// Returns an execution state in which the next instruction executed is the given instruction with the given operands.
    ///
    /// The operands are in the order of the instruction's signature.
    fn build_state(
        &self,
        instruction: Architecture::Instruction,
        operands: &[Self::OperandValue],
    ) -> (state: ExecutionState<'static, Architecture>)
        ensures
            state == self.state(instruction, operands@),
    ;

    /// Returns the state of every combination of the critical values of the instruction's operands.
    fn generate_critical_states(
        &self,
        instruction: Architecture::Instruction,
    ) -> (critical_states: CriticalStates<'_, Self, Architecture>)
        ensures
            critical_states.domain == self,
            critical_states.instruction == instruction,
            vstd::std_specs::iter::IteratorSpec::obeys_prophetic_iter_laws(&critical_states.combinations),
            vstd::std_specs::iter::IteratorSpec::remaining(&critical_states.combinations).map_values(|operands: Vec<Self::OperandValue>| operands@)
                == trusted::product(self.operand_types(instruction).map_values(|operand_type| self.critical_values(operand_type))),
    {
        CriticalStates {
            domain: self,
            instruction,
            // VERUS: no specification of a provided method of `Itertools`, and no proof through a `map` of an iterator
            // of an associated type, so the `map` and `multi_cartesian_product` run in one trusted function.
            combinations: map_multi_cartesian_product(
                self.list_operand_types(instruction),
                |operand_type| -> (values: Vec<Self::OperandValue>)
                    ensures
                        values@ == self.critical_values(operand_type),
                {
                    self.generate_critical_values(operand_type)
                        .collect::<Vec<_>>()
                },
                Ghost(|operand_type| self.critical_values(operand_type)),
            ),
        }
    }
}

/// The state of every combination of the critical values of an instruction's operands.
// VERUS: no name for an iterator built from closures, so the states are built by a type of the interface.
pub struct CriticalStates<'domain, Domain, Architecture>
where
    Domain: InstructionInputDomain<Architecture>,
    Architecture: ProcessorArchitecture,
{
    pub domain: &'domain Domain,
    pub instruction: Architecture::Instruction,
    pub combinations: MultiProduct<vec::IntoIter<Domain::OperandValue>>,
}

} // verus!
