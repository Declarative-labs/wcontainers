use vstd::prelude::*;
use wcontainers_processor_architecture::{InstructionBehavior, ProcessorArchitecture};

verus! {

/// A precise instruction set that maps 1:1 to an instruction set of the same length.
pub struct DistinctPreciseInstructions<'instructions, Architecture: ProcessorArchitecture>(
    &'instructions [(Architecture::Instruction, Architecture::PreciseInstruction)],
) where Architecture::PreciseInstruction: InstructionBehavior<Architecture>;

// VERUS: a type invariant is a function in an impl block, and its struct cannot have a public field, so the type is made and read here.
impl<'instructions, Architecture: ProcessorArchitecture> DistinctPreciseInstructions<
    'instructions,
    Architecture,
> where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    /// Whether each precise instruction is a behavior of the instruction beside it, and no two instructions are the same.
    pub open spec fn are_distinct(
        measurements: Seq<(Architecture::Instruction, Architecture::PreciseInstruction)>,
    ) -> bool {
        &&& forall|index: int|
            0 <= index < measurements.len() ==> (#[trigger] measurements[index]).1.instruction()
                == measurements[index].0
        &&& forall|first: int, second: int|
            0 <= first < second < measurements.len() ==> (#[trigger] measurements[first]).0 != (
            #[trigger] measurements[second]).0
    }

    #[verifier::type_invariant]
    spec fn is_distinct(self) -> bool {
        Self::are_distinct(self.0@)
    }

    pub fn new(
        measurements: &'instructions [(
            Architecture::Instruction,
            Architecture::PreciseInstruction,
        )],
    ) -> (made: Self)
        requires
            Self::are_distinct(measurements@),
        ensures
            made@ == measurements@.map_values(
                |measurement: (Architecture::Instruction, Architecture::PreciseInstruction)|
                    measurement.1,
            ),
        no_unwind
    {
        DistinctPreciseInstructions(measurements)
    }

    pub fn as_slice(&self) -> (measurements: &'instructions [(
        Architecture::Instruction,
        Architecture::PreciseInstruction,
    )])
        ensures
            measurements@.map_values(
                |measurement: (Architecture::Instruction, Architecture::PreciseInstruction)|
                    measurement.1,
            ) == self@,
            Self::are_distinct(measurements@),
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        self.0
    }
}

impl<Architecture: ProcessorArchitecture> View for DistinctPreciseInstructions<
    '_,
    Architecture,
> where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    type V = Seq<Architecture::PreciseInstruction>;

    closed spec fn view(&self) -> Seq<Architecture::PreciseInstruction> {
        self.0@.map_values(
            |measurement: (Architecture::Instruction, Architecture::PreciseInstruction)|
                measurement.1,
        )
    }
}

} // verus!
