#![no_std]

use serde::Serialize;
use vstd::prelude::*;

use wcontainers_processor_architecture::{
    ExecuteToSinkError, MemoryDelta, MemorySnapshot, ProcessorArchitecture, RelativeMachineState,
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
