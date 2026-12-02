//! The step relation's own executable reference, `step_reference`, run on what a chip did. Wherever it states a step,
//! the state it gives must be the state the chip gave: through the recorded instruction alone, through every other
//! listed instruction the word decodes as (the relation admits any of them), and through the whole list.

use std::collections::BTreeMap;
use std::convert::Infallible;

use wcontainers_behavior_source_recording::Recording;
use wcontainers_processor_architecture::ExecutionState;
use wcontainers_processor_architecture_arm64::step::{fetch, step_reference, step_word};
use wcontainers_processor_architecture_arm64::{
    Arm64, Instruction, InstructionClass, LISTED_INSTRUCTIONS, User,
};

/// What the reference did with a recording's cases.
#[derive(Default, Debug)]
pub struct Stepped {
    pub cases: usize,
    /// The cases the reference steps with the recorded instruction alone as its table, by the instruction's class.
    pub by_class: BTreeMap<InstructionClass, usize>,
    /// Of those, the cases whose fetch faulted.
    pub fetch_faults: usize,
    /// The other listed instructions a recorded word decodes as whose step the reference states.
    pub other_decodings: usize,
    /// The cases the reference steps with the whole list as its table.
    pub by_list: usize,
}

impl Stepped {
    pub fn stepped(&self) -> usize {
        self.by_class.values().sum()
    }
}

/// The state the reference gives from the state before, where it states a step; a state it does not step is left as
/// it was.
fn to_reference_after(
    before: &ExecutionState<'static, Arm64<User>>,
    stepped: bool,
    processor: Processor,
) -> Option<ExecutionState<'static, Arm64<User>>> {
    if !stepped {
        assert!(processor == before.processor, "a state not stepped changed");
        return None;
    }
    Some(ExecutionState {
        processor,
        memory_mutations: before.memory_mutations.clone(),
    })
}

type Processor = wcontainers_processor_architecture_arm64::Processor<()>;

/// Checks that wherever the reference states a step of a recorded state, it gives the state the chip gave, memory
/// unchanged included; returns what it stepped.
pub fn check_recording(recording: &Recording) -> Stepped {
    let mut stepped = Stepped::default();
    for (instruction, before, after) in recording.cases() {
        stepped.cases += 1;
        let agrees =
            |table: &[Instruction<Infallible>],
             reference: Option<ExecutionState<'static, Arm64<User>>>| {
                if let Some(reference) = &reference {
                    assert!(
                        reference == after,
                        "{instruction:?} at {:#x}, table {:?}: the reference gives {:?}, the chip {:?}",
                        before.processor.program_counter,
                        &table[..table.len().min(2)],
                        reference.processor,
                        after.processor
                    );
                }
                reference.is_some()
            };
        let mut processor = before.processor.clone();
        let alone = [instruction];
        let is_stepped = step_reference(&mut processor, &before.memory_mutations, &alone);
        if agrees(&alone, to_reference_after(before, is_stepped, processor)) {
            let Some(class) = instruction.to_record().map(|record| record.class) else {
                panic!("{instruction:?} is recorded but not listed");
            };
            *stepped.by_class.entry(class).or_default() += 1;
        }
        let mut processor = before.processor.clone();
        let is_stepped = step_reference(
            &mut processor,
            &before.memory_mutations,
            &LISTED_INSTRUCTIONS,
        );
        stepped.by_list += usize::from(agrees(
            &LISTED_INSTRUCTIONS,
            to_reference_after(before, is_stepped, processor),
        ));
        let Ok(word) = fetch(&before.memory_mutations, before.processor.program_counter) else {
            stepped.fetch_faults += 1;
            continue;
        };
        for other in LISTED_INSTRUCTIONS {
            if other == instruction
                || other
                    .to_record()
                    .is_none_or(|record| !record.fixed_bits.is_matching(word))
            {
                continue;
            }
            let mut processor = before.processor.clone();
            let is_stepped = step_word(&mut processor, word, &[other]);
            stepped.other_decodings += usize::from(agrees(
                &[other],
                to_reference_after(before, is_stepped, processor),
            ));
        }
    }
    stepped
}
