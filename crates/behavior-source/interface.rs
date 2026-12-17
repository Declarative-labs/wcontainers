#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use vstd::prelude::*;

use wcontainers_processor_architecture::{
    ExecutionState, MemorySink, MemorySnapshot, ProcessorArchitecture, RelativeMachineState,
};

verus! {

/// Something whose behavior can be measured one instruction at a time, such as a live chip or a recording of one.
pub trait BehaviorSource {
    type Architecture: ProcessorArchitecture;

    #[allow(
        reviewable::explicit_shared_error,
        reason = "execute_single_instruction only runs execute_single_instruction_in_place and passes its error on unchanged"
    )]
    type Error;

    /// Every instruction this source has executed, as the machine state before it and the one after it, in order.
    spec fn executions(&self) -> Seq<
        (RelativeMachineState<Self::Architecture>, RelativeMachineState<Self::Architecture>),
    >;

    /// Executes exactly one instruction on the given processor + memory.
    ///
    /// Processor changes are written in place, memory changes are written through the hook.
    fn execute_single_instruction_in_place<Sink: MemorySink<Self::Architecture>>(
        &mut self,
        processor: &mut <Self::Architecture as ProcessorArchitecture>::ProcessorState,
        memory: MemorySnapshot<'_, '_, Self::Architecture>,
        mutation_hook: &mut Sink,
    ) -> (executed: Result<(), Self::Error>)
        ensures
            old(mutation_hook).received().is_prefix_of(final(mutation_hook).received()),
            match executed {
                Ok(()) => final(self).executions() == old(self).executions().push(
                    (
                        RelativeMachineState {
                            processor: *old(processor),
                            memory_mutations: memory.mutations@,
                        },
                        RelativeMachineState {
                            processor: *final(processor),
                            memory_mutations: memory.mutations@
                                + final(mutation_hook).received().skip(
                                old(mutation_hook).received().len() as int,
                            ),
                        },
                    ),
                ),
                Err(_) => final(self).executions() == old(self).executions(),
            },
    ;

    /// Executes exactly one instruction from the before state.
    fn execute_single_instruction<'memory>(
        &mut self,
        mut before: ExecutionState<'memory, Self::Architecture>,
    ) -> (executed: Result<ExecutionState<'memory, Self::Architecture>, Self::Error>)
        ensures
            match executed {
                Ok(after) => final(self).executions() == old(self).executions().push(
                    (
                        RelativeMachineState {
                            processor: before.processor,
                            memory_mutations: before.memory_mutations@,
                        },
                        RelativeMachineState {
                            processor: after.processor,
                            memory_mutations: after.memory_mutations@,
                        },
                    ),
                ),
                Err(_) => final(self).executions() == old(self).executions(),
            },
    {
        let ghost given = before.memory_mutations@;
        let mut mutations = Vec::new();
        self.execute_single_instruction_in_place(
            &mut before.processor,
            MemorySnapshot { mutations: before.memory_mutations.as_slice() },
            &mut mutations,
        )?;
        let ghost made = mutations@;
        assert(mutations.received().skip(0) =~= made);
        before.memory_mutations.append(&mut mutations);
        assert(before.memory_mutations@ =~= given + made);
        Ok(before)
    }
}

} // verus!
