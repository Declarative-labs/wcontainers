//! `Iterator` for `CriticalStates`, which builds the state of each combination as it is reached.

use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;
use wcontainers_processor_architecture::{ExecutionState, ProcessorArchitecture};

use crate::{CriticalStates, InstructionInputDomain};

verus! {

#[cfg(verus_keep_ghost)]
impl<Domain, Architecture> vstd::std_specs::iter::IteratorSpecImpl for CriticalStates<'_, Domain, Architecture>
where
    Domain: InstructionInputDomain<Architecture>,
    Architecture: ProcessorArchitecture,
{
    open spec fn obeys_prophetic_iter_laws(&self) -> bool {
        self.combinations.obeys_prophetic_iter_laws()
    }

    #[verifier::prophetic]
    open spec fn remaining(&self) -> Seq<ExecutionState<'static, Architecture>> {
        self.combinations.remaining().map_values(|operands: alloc::vec::Vec<Domain::OperandValue>| self.domain.state(self.instruction, operands@))
    }

    #[verifier::prophetic]
    open spec fn produces(&self) -> Seq<bool> {
        self.combinations.produces()
    }

    open spec fn decrease(&self) -> Option<nat> {
        self.combinations.decrease()
    }

    open spec fn peek(&self, index: int) -> Option<ExecutionState<'static, Architecture>> {
        None
    }
}

impl<Domain, Architecture> Iterator for CriticalStates<'_, Domain, Architecture>
where
    Domain: InstructionInputDomain<Architecture>,
    Architecture: ProcessorArchitecture,
{
    type Item = ExecutionState<'static, Architecture>;

    fn next(&mut self) -> Option<Self::Item> {
        let operands = self.combinations.next()?;
        Some(self.domain.build_state(self.instruction, &operands))
    }
}

} // verus!
