#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use serde::Serialize;
use vstd::prelude::*;
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_processor_architecture::{
    ExecuteToSinkError, ExecutionState, MemoryDelta, MemorySnapshot, ProcessorArchitecture,
    RelativeMachineState,
};
use wcontainers_sink::Sink;

verus! {

/// Something whose behavior can be measured one instruction at a time, such as a live chip or a recording of one.
pub trait BehaviorSource {
    type Architecture: ProcessorArchitecture;

    type Error;

    /// Information on the specifications of this source's processor, including human readable and non-human readable identification data.
    type ProcessorMetadata: Serialize;

    /// Information on the specifications of this source's core, including human readable and non-human readable identification data.
    type CoreMetadata: Serialize;

    /// Every instruction this source has executed, as the machine state before it and the one after it, in order.
    spec fn executions(&self) -> Seq<
        (RelativeMachineState<Self::Architecture>, RelativeMachineState<Self::Architecture>),
    >;

    spec fn processor_metadata(&self) -> Self::ProcessorMetadata;

    spec fn core_metadata(&self) -> Self::CoreMetadata;

    fn read_processor_metadata(&self) -> (processor_metadata: Self::ProcessorMetadata)
        ensures
            processor_metadata == self.processor_metadata(),
        no_unwind
    ;

    fn read_core_metadata(&self) -> (core_metadata: Self::CoreMetadata)
        ensures
            core_metadata == self.core_metadata(),
        no_unwind
    ;

    /// Executes exactly one instruction on the given processor + memory.
    ///
    /// Processor changes are written in place, memory changes are given to the memory sink.
    fn execute_single_instruction_in_place<SinkError>(
        &mut self,
        processor: &mut <Self::Architecture as ProcessorArchitecture>::ProcessorState,
        memory: MemorySnapshot<'_, '_, Self::Architecture>,
        memory_sink: &mut impl for <'delta>Sink<
            MemoryDelta<'delta, Self::Architecture>,
            Error = SinkError,
        >,
    ) -> (executed: Result<(), ExecuteToSinkError<Self::Error, SinkError>>)
        ensures
            old(memory_sink).received().is_prefix_of(final(memory_sink).received()),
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
                                + final(memory_sink).received().skip(
                                old(memory_sink).received().len() as int,
                            ),
                        },
                    ),
                ),
                Err(ExecuteToSinkError::Instruction(_)) => final(self).executions() == old(
                    self,
                ).executions(),
                Err(ExecuteToSinkError::MemorySink(_)) => {
                    &&& old(self).executions().is_prefix_of(final(self).executions())
                    &&& final(self).executions().len() <= old(self).executions().len() + 1
                },
            },
        no_unwind
    ;

    /// Executes exactly one instruction on each of the given states, in order, and gives the sink what each one did.
    ///
    /// Each state comes with the memory sink that its instruction's memory changes are given to.
    /// This does what `execute_single_instruction_in_place` does for each state in turn. An implementation overrides it only to be faster.
    fn execute_instruction_batch<SinkError, MemorySink>(
        &mut self,
        states: impl InfallibleIterator<
            Item = (
                ExecutionState<Self::Architecture, Vec<MemoryDelta<'static, Self::Architecture>>>,
                MemorySink,
            ),
        >,
        sample_sink: &mut impl Sink<
            InstructionExecutionSample<Self::Architecture, MemorySink, Self::Error>,
            Error = SinkError,
        >,
    ) -> (executed: Result<(), SinkError>) where
        MemorySink: for <'delta>Sink<MemoryDelta<'delta, Self::Architecture>, Error = SinkError>,

        requires
            forall|index: int|
                0 <= index < states.remaining().len() ==> (
                #[trigger] states.remaining()[index]).1.received().len() == 0,
        ensures
            old(sample_sink).received().is_prefix_of(final(sample_sink).received()),
            executed is Ok ==> {
                let received = final(sample_sink).received().skip(
                    old(sample_sink).received().len() as int,
                );
                &&& received.len() == states.remaining().len()
                &&& forall|index: int|
                    0 <= index < received.len() ==> (#[trigger] received[index]).before@
                        == states.remaining()[index].0@
                &&& final(self).executions() == old(self).executions() + executions_of(received)
            },
        no_unwind
    {
        let ghost given = states.remaining();
        let ghost received_before = sample_sink.received();
        let ghost executions_before = self.executions();
        let mut states_left = states;
        loop
            invariant
                received_before == old(sample_sink).received(),
                received_before.is_prefix_of(sample_sink.received()),
                sample_sink.received().len() + states_left.remaining().len()
                    == received_before.len() + given.len(),
                states_left.remaining() == given.skip(
                    sample_sink.received().len() - received_before.len(),
                ),
                forall|index: int|
                    0 <= index < given.len() ==> (#[trigger] given[index]).1.received().len() == 0,
                forall|index: int|
                    0 <= index < sample_sink.received().len() - received_before.len() ==> (
                    #[trigger] sample_sink.received()[received_before.len() + index]).before@
                        == given[index].0@,
                self.executions() == executions_before + executions_of(
                    sample_sink.received().skip(received_before.len() as int),
                ),
            ensures
                states_left.remaining().len() == 0,
            decreases states_left.maximum_remaining_count(),
        {
            let Some((state, mut memory_sink)) = states_left.next() else {
                break ;
            };
            let mut processor = InfallibleClone::clone(&state.processor);
            let outcome = match self.execute_single_instruction_in_place(
                &mut processor,
                MemorySnapshot { mutations: state.memory_mutations.as_slice() },
                &mut memory_sink,
            ) {
                Ok(()) => Ok(processor),
                Err(ExecuteToSinkError::Instruction(error)) => Err(error),
                Err(ExecuteToSinkError::MemorySink(error)) => {
                    return Err(error);
                },
            };
            let ghost earlier = sample_sink.received().skip(received_before.len() as int);
            let ghost memory_changes = memory_sink.received();
            match sample_sink.receive(
                InstructionExecutionSample { before: state, memory_sink, executed: outcome },
            ) {
                Ok(()) => {},
                Err(error) => {
                    return Err(error);
                },
            }
            proof {
                let now = sample_sink.received().skip(received_before.len() as int);
                assert(now.drop_last() =~= earlier);
                assert(now.last() == sample_sink.received().last());
                assert(memory_changes.skip(0) =~= memory_changes);
                assert(self.executions() =~= executions_before + executions_of(now));
            }
        }
        proof {
            let received = sample_sink.received().skip(received_before.len() as int);
            assert forall|index: int| 0 <= index < received.len() implies (
            #[trigger] received[index]).before@ == given[index].0@ by {
                assert(received[index] == sample_sink.received()[received_before.len() + index]);
            }
        }
        Ok(())
    }
}

/// What a behavior source did with one state.
pub struct InstructionExecutionSample<Architecture: ProcessorArchitecture, MemorySink, InstructionError> {
    pub before: ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
    /// The sink that came with the state, which now holds the memory changes that the instruction gave.
    pub memory_sink: MemorySink,
    /// The processor that the instruction left, or why it was not executed.
    pub executed: Result<Architecture::ProcessorState, InstructionError>,
}

/// The executions that a source has for what it gave a sink: one for each instruction that was executed, in order.
pub open spec fn executions_of<
    Architecture: ProcessorArchitecture,
    MemorySink: Sink<MemoryDelta<'static, Architecture>>,
    InstructionError,
>(received: Seq<InstructionExecutionSample<Architecture, MemorySink, InstructionError>>) -> Seq<
    (RelativeMachineState<Architecture>, RelativeMachineState<Architecture>),
>
    decreases received.len(),
{
    if received.len() == 0 {
        Seq::empty()
    } else {
        let last = received.last();
        let earlier = executions_of(received.drop_last());
        match last.executed {
            Ok(processor) => earlier.push(
                (
                    last.before@,
                    RelativeMachineState {
                        processor,
                        memory_mutations: last.before@.memory_mutations
                            + last.memory_sink.received(),
                    },
                ),
            ),
            Err(_) => earlier,
        }
    }
}

pub trait StandaloneBehaviorSource: BehaviorSource + Sized {
    type Config;

    type NewError;

    fn new(config: Self::Config) -> (made: Result<Self, Self::NewError>)
        ensures
            made matches Ok(source) ==> source.executions().len() == 0,
        no_unwind
    ;
}

} // verus!
