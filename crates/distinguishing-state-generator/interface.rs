#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};

verus! {

pub trait DistinguishingStateGenerator<Architecture: ProcessorArchitecture> {
    type Error;

    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type States<'generator>: InfallibleIterator<
        Item = Result<
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
            Self::Error,
        >,
    > where Self: 'generator;

    /// Returns a set of execution states that can be used to distinguish between all possible behaviors of the given instruction.
    ///
    /// The states come with the count of them, so that a caller can calculate progress.
    fn generate_states(&self, instruction: Architecture::Instruction) -> (generated: (
        u64,
        Self::States<'_>,
    ))
        ensures
            ({
                let (state_count, states) = generated;
                &&& state_count == states.remaining().len()
                &&& states.remaining().len() > 0
                &&& forall|index: int|
                    0 <= index < states.remaining().len() ==> (
                    #[trigger] states.remaining()[index] matches Ok(state) ==> (
                    wcontainers_processor_architecture::next_instruction(state@) matches Ok(
                        (next, _),
                    ) && next == instruction))
            }),
        no_unwind
    ;
}

} // verus!
