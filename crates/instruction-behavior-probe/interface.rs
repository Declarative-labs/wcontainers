#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use vstd::prelude::*;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_distinguishing_state_generator::DistinguishingStateGenerator;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_processor_architecture::{
    ExecuteToSinkError, ExecutionState, MemoryDelta, ProcessorArchitecture, RelativeMachineState,
};

verus! {

/// The thing responsible for actually measuring what instructions do at runtime.
// VERUS: no type parameter on an associated type, so the source and the generator are parameters of the trait.
pub trait InstructionBehaviorProbe<
    Source: BehaviorSource,
    Generator: DistinguishingStateGenerator<Source::Architecture>,
> {
    /// Why the probe's own storage could not keep a state, a case or a recording.
    type MemorySinkError;

    /// The before state and the after state of each case of one recording.
    type Cases: InfallibleIterator<
        Item = (
            ExecutionState<Source::Architecture, Vec<MemoryDelta<'static, Source::Architecture>>>,
            ExecutionState<Source::Architecture, Vec<MemoryDelta<'static, Source::Architecture>>>,
        ),
    >;

    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type Recordings<'measured>: InfallibleIterator<
        Item = Result<
            Recording<Source::Architecture, Self::Cases>,
            ProbeError<
                Source::Architecture,
                Generator::Error,
                ExecuteToSinkError<Source::Error, Self::MemorySinkError>,
            >,
        >,
    > where Source: 'measured, Generator: 'measured;

    /// Returns the recording of every instruction, each made by running it on every state the generator gives for it.
    fn measure_instructions<'measured>(
        source: &'measured mut Source,
        generator: &'measured Generator,
    ) -> (recordings: Self::Recordings<'measured>)
        ensures
            instructions_of(recordings.remaining()).no_duplicates(),
            forall|instruction: <Source::Architecture as ProcessorArchitecture>::Instruction|
             #[trigger]
                instructions_of(recordings.remaining()).contains(instruction),
            forall|index: int|
                0 <= index < recordings.remaining().len() ==> (
                #[trigger] recordings.remaining()[index] matches Ok(recording) ==> {
                    &&& has_case_of_each_generated_state(recording, generator)
                    &&& are_executions_of_cases(
                        old(source).executions(),
                        final(source).executions(),
                        recording.cases.remaining(),
                    )
                }),
        no_unwind
    ;
}

/// What a behavior source did with one instruction on each state it was given.
#[derive(Serialize, Deserialize)]
#[verifier::external_derive]
pub struct Recording<Architecture: ProcessorArchitecture, Cases> {
    pub instruction: Architecture::Instruction,
    /// Each after holds the memory changes of its before followed by those the source made.
    pub cases: Cases,
}

/// What each core of one processor did with each instruction that was executed on it.
#[derive(Serialize, Deserialize)]
#[verifier::external_derive]
#[serde(bound(
    serialize = "ProcessorMetadata: Serialize, CoreMetadata: Serialize",
    deserialize = "ProcessorMetadata: Deserialize<'de>, CoreMetadata: Deserialize<'de>",
))]
pub struct ProcessorSample<Architecture: ProcessorArchitecture, ProcessorMetadata, CoreMetadata> {
    pub processor: ProcessorMetadata,
    /// One sample for each core of the processor.
    pub cores: Vec<CoreSample<Architecture, CoreMetadata>>,
}

/// What one core did with each instruction that was executed on it.
#[derive(Serialize, Deserialize)]
#[verifier::external_derive]
#[serde(bound(serialize = "CoreMetadata: Serialize", deserialize = "CoreMetadata: Deserialize<'de>"))]
pub struct CoreSample<Architecture: ProcessorArchitecture, CoreMetadata> {
    pub core: CoreMetadata,
    pub recordings: Vec<
        Recording<
            Architecture,
            Vec<
                (
                    ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
                    ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
                ),
            >,
        >,
    >,
}

/// Why one instruction could not be measured.
pub enum ProbeError<Architecture: ProcessorArchitecture, GenerationError, ExecutionError> {
    StateGenerationFailed { instruction: Architecture::Instruction, generation_error: GenerationError },
    ExecutionFailed {
        instruction: Architecture::Instruction,
        before: ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        error: ExecutionError,
    },
}

/// The instruction that each recording or error is of, in order.
pub open spec fn instructions_of<
    Architecture: ProcessorArchitecture,
    Cases,
    GenerationError,
    ExecutionError,
>(
    recordings: Seq<
        Result<Recording<Architecture, Cases>, ProbeError<Architecture, GenerationError, ExecutionError>>,
    >,
) -> Seq<Architecture::Instruction> {
    recordings.map_values(
        |
            recorded: Result<
                Recording<Architecture, Cases>,
                ProbeError<Architecture, GenerationError, ExecutionError>,
            >,
        |
            match recorded {
                Ok(recording) => recording.instruction,
                Err(ProbeError::StateGenerationFailed { instruction, .. }) => instruction,
                Err(ProbeError::ExecutionFailed { instruction, .. }) => instruction,
            },
    )
}

/// Whether the two machine states hold the same processor and the same assignments in the same order.
pub open spec fn are_same_states<Architecture: ProcessorArchitecture>(
    first: RelativeMachineState<Architecture>,
    second: RelativeMachineState<Architecture>,
) -> bool {
    &&& first.processor == second.processor
    &&& wcontainers_processor_architecture::are_same_assignments(
        first.memory_mutations,
        second.memory_mutations,
    )
}

/// Whether the recording has one case for each state of one iterator that the generator gives for its instruction, in order.
// VERUS: no reading of what an iterator will still produce in a specification that is not prophetic, so this one is.
#[verifier::prophetic]
pub open spec fn has_case_of_each_generated_state<
    'generator,
    Architecture: ProcessorArchitecture,
    Generator: DistinguishingStateGenerator<Architecture> + 'generator,
>(
    recording: Recording<
        Architecture,
        impl InfallibleIterator<
            Item = (
                ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
                ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
            ),
        >,
    >,
    generator: &'generator Generator,
) -> bool {
    exists|generated: (u64, Generator::States<'generator>)|
        #![trigger generated.1.remaining()]
        {
            &&& call_ensures(
                Generator::generate_states,
                (generator, recording.instruction),
                generated,
            )
            &&& recording.cases.remaining().len() == generated.1.remaining().len()
            &&& forall|index: int|
                0 <= index < generated.1.remaining().len() ==> (
                generated.1.remaining()[index] matches Ok(state) && are_same_states(
                    (#[trigger] recording.cases.remaining()[index]).0@,
                    state@,
                ))
        }
}

/// Whether the later executions have, after the earlier ones, one for each case in order and none between them, from its state before to its state after.
pub open spec fn are_executions_of_cases<Architecture: ProcessorArchitecture>(
    earlier: Seq<(RelativeMachineState<Architecture>, RelativeMachineState<Architecture>)>,
    later: Seq<(RelativeMachineState<Architecture>, RelativeMachineState<Architecture>)>,
    cases: Seq<
        (
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
            ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        ),
    >,
) -> bool {
    exists|first: int|
        #![trigger later.skip(first)]
        {
            &&& earlier.len() <= first <= later.len()
            &&& cases.len() <= later.skip(first).len()
            &&& forall|index: int|
                0 <= index < cases.len() ==> {
                    &&& are_same_states((#[trigger] cases[index]).0@, later.skip(first)[index].0)
                    &&& are_same_states(cases[index].1@, later.skip(first)[index].1)
                }
        }
}

} // verus!
