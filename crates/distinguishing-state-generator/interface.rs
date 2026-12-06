#![no_std]

use vstd::prelude::*;
use wcontainers_processor_architecture::{ExecutionState, ProcessorArchitecture};

verus! {

pub trait DistinguishingStateGenerator<Architecture: ProcessorArchitecture> {
    /// The states generated for the instruction, in order.
    spec fn states(&self, instruction: Architecture::Instruction) -> Seq<ExecutionState<'static, Architecture>>;

    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type States<'generator>: Iterator<Item = ExecutionState<'static, Architecture>>
    where
        Self: 'generator;

    /// Returns a set of execution states that can be used to distinguish between all possible behaviors of the given instruction.
    fn generate_states(
        &self,
        instruction: Architecture::Instruction,
    ) -> (states: Self::States<'_>)
        ensures
            vstd::std_specs::iter::IteratorSpec::obeys_prophetic_iter_laws(&states),
            vstd::std_specs::iter::IteratorSpec::remaining(&states) == self.states(instruction),
            vstd::std_specs::iter::IteratorSpec::decrease(&states) is Some,
    ;
}

} // verus!
