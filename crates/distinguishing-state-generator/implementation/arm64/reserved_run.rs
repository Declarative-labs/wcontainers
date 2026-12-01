//! A word a reserved operand value makes undefined decides the outcome whatever the rest of the state holds, so the
//! generator gives each such word in one state: every operand but the register numbers and the fields, which the word
//! holds, takes one value.

use std::collections::BTreeMap;

use wcontainers_distinguishing_state_generator::DistinguishingStateGenerator;
use wcontainers_distinguishing_state_generator_arm64::CriticalValueCut;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{Arm64, User};

/// The rows of `list/a64-instructions.tsv` with at least one reserved pattern.
const ROWS_WITH_RESERVED_PATTERNS: usize = 869;

/// The byte the state's memory holds at the address, written last by its value assignments; none where none writes it.
fn to_byte(state: &ExecutionState<'_, Arm64<User>>, address: u64) -> Option<u8> {
    state
        .memory_mutations
        .iter()
        .rev()
        .find_map(|mutation| match mutation {
            MemoryDelta::ValueAssignment { start, bytes } => {
                let offset = usize::try_from(address.checked_sub(*start)?).ok()?;
                bytes.get(offset).copied()
            }
            _ => None,
        })
}

/// The word the state holds at its program counter, little-endian.
fn to_word(state: &ExecutionState<'_, Arm64<User>>) -> Option<u32> {
    let program_counter = state.processor.program_counter;
    let mut word = 0;
    for offset in 0..4 {
        word |= u32::from(to_byte(state, program_counter.wrapping_add(offset))?) << (8 * offset);
    }
    Some(word)
}

#[test]
fn every_reserved_word_is_in_one_state() {
    let generator = CriticalValueCut::default();
    let mut rows = 0;
    let mut reserved_words = 0;
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        if record.reserved.is_empty() {
            continue;
        }
        rows += 1;
        let mut states_of_word: BTreeMap<u32, usize> = BTreeMap::new();
        for state in generator.generate_states(instruction) {
            let Some(word) = to_word(&state) else {
                continue;
            };
            if record
                .reserved
                .iter()
                .any(|pattern| pattern.is_matching(word))
            {
                *states_of_word.entry(word).or_default() += 1;
            }
        }
        reserved_words += states_of_word.len();
        for (word, states) in states_of_word {
            assert_eq!(states, 1, "{instruction:?}: the reserved word {word:#010x}");
        }
    }
    assert_eq!(rows, ROWS_WITH_RESERVED_PATTERNS);
    assert!(reserved_words > 0);
}
