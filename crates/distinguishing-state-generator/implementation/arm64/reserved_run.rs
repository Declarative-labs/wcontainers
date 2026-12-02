//! A word a reserved operand value makes undefined decides the outcome whatever the rest of the state holds, so the
//! generator gives each such word in one state: every operand but the register numbers and the fields, which the word
//! holds, takes one value.

use std::collections::BTreeMap;

use wcontainers_distinguishing_state_generator::DistinguishingStateGenerator;
use wcontainers_distinguishing_state_generator_arm64::CriticalValueCut;
use wcontainers_instruction_input_domain::InstructionInputDomain;
use wcontainers_instruction_input_domain_arm64::{Arm64InputDomain, OperandType};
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

/// Whether the word holds the operand's value: a register number, or a field the word encodes.
const fn is_held_by_the_word(operand_type: OperandType) -> bool {
    matches!(
        operand_type,
        OperandType::RegisterNumber(_)
            | OperandType::VectorRegisterNumber(_)
            | OperandType::PredicateRegisterNumber(_)
            | OperandType::ScalableVectorNumber { .. }
            | OperandType::PredicateNumber(_)
            | OperandType::VectorListNumber(_)
            | OperandType::UnsignedImmediate(_)
            | OperandType::SignedImmediate(_)
            | OperandType::ShiftAmount { .. }
            | OperandType::BitmaskImmediate(_)
            | OperandType::ProgramCounterOffset(_)
            | OperandType::SplitImmediate(_)
            | OperandType::Pattern(_)
            | OperandType::EveryValue(_)
            | OperandType::Word(_)
    )
}

/// The rows with a reserved pattern and an operand the word does not hold.
const ROWS_WITH_AN_OPERAND_THE_WORD_DOES_NOT_HOLD: usize = 602;

/// Only an undefined word fixes the operands it does not hold: of every row with a reserved pattern and such an
/// operand, some word that matches no reserved pattern is in more than one state.
#[test]
fn a_word_no_reserved_pattern_matches_varies_the_operands_it_does_not_hold() {
    let generator = CriticalValueCut::default();
    let mut rows = 0;
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        let has_free = Arm64InputDomain
            .list_operand_types(instruction)
            .any(|operand_type| !is_held_by_the_word(operand_type));
        if record.reserved.is_empty() || !has_free {
            continue;
        }
        rows += 1;
        let mut states_of_word: BTreeMap<u32, usize> = BTreeMap::new();
        for state in generator.generate_states(instruction) {
            let Some(word) = to_word(&state) else {
                continue;
            };
            if !record
                .reserved
                .iter()
                .any(|pattern| pattern.is_matching(word))
            {
                *states_of_word.entry(word).or_default() += 1;
            }
        }
        assert!(
            states_of_word.values().any(|states| *states > 1),
            "{instruction:?}: each of the {} defined words is in one state",
            states_of_word.len()
        );
    }
    eprintln!("rows with a reserved pattern and an operand the word does not hold: {rows}");
    assert_eq!(rows, ROWS_WITH_AN_OPERAND_THE_WORD_DOES_NOT_HOLD);
}
