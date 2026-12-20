#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use core::convert::Infallible;

use serde::{Deserialize, Serialize};
use vstd::prelude::*;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_distinguishing_state_generator::DistinguishingStateGenerator;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_processor_architecture::{
    ExecutionState, MemoryDelta, PreciseInstructionSimulator, ProcessorArchitecture,
};

verus! {

/// The thing responsible for actually measuring what instructions do at runtime.
// VERUS: no type parameter on an associated type, so the source and the generator are parameters of the trait.
pub trait InstructionBehaviorProbe<
    Source: BehaviorSource,
    Generator: DistinguishingStateGenerator<Source::Architecture>,
> {
    /// The before state and the after state of each case of one recording.
    type Cases: InfallibleIterator<
        Item = (
            ExecutionState<Source::Architecture, Vec<MemoryDelta<'static, Source::Architecture>>>,
            ExecutionState<Source::Architecture, Vec<MemoryDelta<'static, Source::Architecture>>>,
        ),
    >;

    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type Measurements<'measured>: InfallibleIterator<
        Item = Result<
            Measurement<Source::Architecture, Self::Cases>,
            ProbeError<Source::Architecture, Source::Error>,
        >,
    > where Source: 'measured, Generator: 'measured;

    /// Returns the measurement of every instruction, each made by running it on every state the generator gives for it.
    fn measure_instructions<'measured>(
        source: &'measured mut Source,
        generator: &'measured Generator,
    ) -> (measurements: Self::Measurements<
        'measured,
    >) where
    // VERUS: no trait that refers back to itself, so the `PreciseInstructionSimulator` bound is stated here.

        <Source::Architecture as ProcessorArchitecture>::PreciseInstruction:
            PreciseInstructionSimulator<Source::Architecture, Error = Infallible>,

        ensures
            instructions_of(measurements.remaining()).no_duplicates(),
            forall|instruction: <Source::Architecture as ProcessorArchitecture>::Instruction|
             #[trigger]
                instructions_of(measurements.remaining()).contains(instruction),
        no_unwind
    ;
}

/// What a behavior source shows for one instruction.
pub enum Measurement<Architecture: ProcessorArchitecture, Cases> {
    /// The instruction shows exactly one known behavior.
    Known { instruction: Architecture::Instruction, behavior: Architecture::PreciseInstruction },
    /// The instruction shows no known behavior.
    Unknown(Recording<Architecture, Cases>),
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
pub enum ProbeError<Architecture: ProcessorArchitecture, ExecutionError> {
    /// No generated state tells these two known behaviors of the instruction apart.
    IndistinguishableBehaviors {
        instruction: Architecture::Instruction,
        first: Architecture::PreciseInstruction,
        second: Architecture::PreciseInstruction,
    },
    ExecutionFailed {
        instruction: Architecture::Instruction,
        before: ExecutionState<Architecture, Vec<MemoryDelta<'static, Architecture>>>,
        error: ExecutionError,
    },
}

/// The instruction that each measurement or error is of, in order.
pub open spec fn instructions_of<Architecture: ProcessorArchitecture, Cases, ExecutionError>(
    measurements: Seq<
        Result<Measurement<Architecture, Cases>, ProbeError<Architecture, ExecutionError>>,
    >,
) -> Seq<Architecture::Instruction> {
    measurements.map_values(
        |
            measured: Result<
                Measurement<Architecture, Cases>,
                ProbeError<Architecture, ExecutionError>,
            >,
        |
            match measured {
                Ok(Measurement::Known { instruction, .. }) => instruction,
                Ok(Measurement::Unknown(recording)) => recording.instruction,
                Err(ProbeError::IndistinguishableBehaviors { instruction, .. }) => instruction,
                Err(ProbeError::ExecutionFailed { instruction, .. }) => instruction,
            },
    )
}

} // verus!
