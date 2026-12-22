#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_instruction_operand_domain::InstructionOperandDomain;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};

verus! {

/// A generator for the state of every combination of critical operand values, for each instruction in the given ProcessorArchitecture's instruction set.
///
/// Implementations of this should build upon `InstructionOperandDomain`.
pub trait InstructionInputDomain<Architecture: ProcessorArchitecture>: Sized {
    /// The operand domain whose critical values the states are the combinations of.
    type OperandDomain: InstructionOperandDomain<Architecture>;

    /// The state of every combination of the critical values of an instruction's operands.
    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type CriticalStates<'domain>: InfallibleIterator<
        Item = Result<
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
            <Self::OperandDomain as InstructionOperandDomain<Architecture>>::Error,
        >,
    > where Self: 'domain;

    spec fn operand_domain(&self) -> Self::OperandDomain;

    /// Returns the state of every combination of the critical values of the instruction's operands.
    ///
    /// The states come with the count of them, so that a caller can say how far through them it is.
    fn generate_critical_states(&self, instruction: Architecture::Instruction) -> (generated: (
        u64,
        Self::CriticalStates<'_>,
    ))
        ensures
            ({
                let (state_count, critical_states) = generated;
                &&& state_count == critical_states.remaining().len()
                &&& critical_states.remaining().len() > 0
                &&& critical_states.remaining().len() == critical_combinations(
                    self.operand_domain(),
                    instruction,
                ).len()
                &&& forall|index: int|
                    0 <= index < critical_states.remaining().len() ==> (
                    #[trigger] critical_states.remaining()[index] matches Ok(state) ==> {
                        &&& state@.processor == self.operand_domain().built_state(
                            instruction,
                            critical_combinations(self.operand_domain(), instruction)[index],
                        ).processor
                        &&& wcontainers_processor_architecture::are_same_assignments(
                            state@.memory_mutations,
                            self.operand_domain().built_state(
                                instruction,
                                critical_combinations(self.operand_domain(), instruction)[index],
                            ).memory_mutations,
                        )
                        &&& wcontainers_processor_architecture::next_instruction(state@) matches Ok(
                            (next, _),
                        ) && next == instruction
                    })
            }),
        no_unwind
    ;
}

/// Every combination of the critical values of the instruction's operands, in order, the value of the last operand changing first.
pub open spec fn critical_combinations<
    Architecture: ProcessorArchitecture,
    OperandDomain: InstructionOperandDomain<Architecture>,
>(operand_domain: OperandDomain, instruction: Architecture::Instruction) -> Seq<
    Seq<OperandDomain::OperandValue>,
> {
    every_combination(
        operand_domain.operand_types(instruction).map_values(
            |operand_type: OperandDomain::OperandType| operand_domain.critical_values(operand_type),
        ),
    )
}

/// Every way to take one value from each list, in order, the value of the last list changing first.
pub open spec fn every_combination<Value>(lists: Seq<Seq<Value>>) -> Seq<Seq<Value>>
    decreases lists.len(),
{
    if lists.len() == 0 {
        seq![Seq::empty()]
    } else {
        let rest = every_combination(lists.drop_first());
        Seq::new(
            lists.first().len() * rest.len(),
            |index: int|
                seq![lists.first()[index / rest.len() as int]] + rest[index % rest.len() as int],
        )
    }
}

} // verus!
