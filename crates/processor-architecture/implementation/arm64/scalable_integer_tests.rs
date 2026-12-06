//! The SVE2 integer instructions against Arm's pseudocode: every case of `scalable_integer_cases.txt` was worked out by
//! running each instruction's decode and execute pseudocode from Arm's ISA XML at a 128-bit vector length, through a
//! translation of its ASL apart from the model and sharing none of its code, and each word was built from the
//! instruction's encoding diagram there.
//! https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions

use alloc::borrow::Cow;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::convert::Infallible;

use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, Simulator};

use super::*;
use crate::behavior::list_known_behaviors;
use crate::encoding::Field;
use crate::{
    Arm64, DataAccess, Instruction, InstructionFetch, LISTED_INSTRUCTIONS, PagePermission,
    PreciseInstruction, User, ZERO_PROCESSOR,
};

/// One case per line: the instruction, its word and the planted bug (0 for none); the vector registers it names before,
/// every other register zero; and the register Arm's pseudocode writes, or `undefined`. All values hexadecimal.
const CASES: &str = include_str!("scalable_integer_cases.txt");
/// The page the word runs from.
const CODE: u64 = 1 << 12;

/// Sets the vector register a `zN=value` token names.
fn assign(processor: &mut Processor<()>, token: &str) {
    let (name, value) = token.split_once('=').expect("name=value");
    let register = name
        .strip_prefix('z')
        .and_then(|number| number.parse::<usize>().ok())
        .expect("a vector register");
    processor.vector_registers[register] = u128::from_str_radix(value, 16).expect("hexadecimal");
}

/// The processor after the word runs on the state, by the one behavior the model lists for the instruction on a chip
/// that has it.
fn run(instruction: Instruction<Infallible>, word: u32, before: &Processor<()>) -> Processor<()> {
    let behaviors: Vec<PreciseInstruction<Infallible>> =
        list_known_behaviors::<Infallible, Infallible>(instruction)
            .into_iter()
            .filter(|behavior| !matches!(behavior, PreciseInstruction::Unimplemented(_)))
            .collect();
    let [behavior] = &behaviors[..] else {
        panic!("{instruction:?} has {} behaviors", behaviors.len())
    };
    let state: ExecutionState<'static, Arm64<User>> = ExecutionState {
        processor: before.clone(),
        memory_mutations: vec![
            MemoryDelta::PermissionAssignment {
                addresses: CODE..CODE + (1 << 12),
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
            MemoryDelta::ValueAssignment {
                start: CODE,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
        ],
    };
    let Ok(after) = behavior.simulate_state(state);
    after.processor.processor
}

/// Each case gives Arm's vector register, and changes nothing else; a word whose size the instruction leaves
/// unallocated is undefined, and `is_unallocated` says so of exactly those words. Every instruction this file models
/// has cases.
#[test]
fn each_integer_instruction_gives_arms_state() {
    let mut failures: Vec<String> = Vec::new();
    let mut named = BTreeSet::new();
    let mut checked = 0;
    let mut undefined = 0;
    for line in CASES.lines().filter(|line| !line.starts_with('#')) {
        let [head, before, after] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a case of three parts: {line}")
        };
        let [name, word, bug] = head.split(' ').collect::<Vec<_>>()[..] else {
            panic!("instruction, word and bug: {line}")
        };
        if bug != "0" {
            continue;
        }
        let instruction = *LISTED_INSTRUCTIONS
            .iter()
            .find(|instruction| format!("{instruction:?}") == name)
            .expect("a listed instruction");
        let word = u32::from_str_radix(word, 16).expect("hexadecimal");
        let mut processor = Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        };
        before
            .split(' ')
            .filter(|token| *token != "none")
            .for_each(|token| assign(&mut processor, token));
        let got = run(instruction, word, &processor);
        let right = if after == "undefined" {
            undefined += 1;
            got == Processor {
                exception: Some(Exception::UndefinedInstruction),
                ..processor
            }
        } else {
            processor.program_counter = CODE + 4;
            assign(&mut processor, after);
            got == processor
        };
        if !right {
            failures.push(format!("{line}\n  model: {:x?}", got.vector_registers));
        }
        if crate::scalable::is_unallocated(instruction, word) != (after == "undefined") {
            failures.push(format!("{line}\n  is_unallocated disagrees"));
        }
        named.insert(name);
        checked += 1;
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} cases differ, the first:\n{}",
        failures.len(),
        failures[..failures.len().min(12)].join("\n")
    );
    assert_eq!((checked, undefined), (3274, 660));
    for instruction in LISTED_INSTRUCTIONS {
        if integer_form_table!(instruction).is_some() {
            assert!(
                named.contains(format!("{instruction:?}").as_str()),
                "{instruction:?} has no case"
            );
        }
    }
    assert_eq!(named.len(), 57);
}

/// Each instruction's operands as Arm's encoding and pseudocode give them, one line each: the instruction; its size
/// field, if any, then its vector registers in the order of Arm's assembler syntax, each read, written or both.
/// Worked out by the same transcription as the cases.
const OPERANDS: &str = include_str!("scalable_integer_operands.txt");

/// An operand as `scalable_integer_operands.txt` writes it, its register's name left out.
fn to_text(operand: ScalableOperand) -> String {
    let at = |field: Field| format!("@{}:{}", field.lowest_bit, field.width);
    match operand {
        ScalableOperand::ElementSize(field) => format!("size{}", at(field)),
        ScalableOperand::VectorDestination(field) => format!("Z{}:written", at(field)),
        ScalableOperand::VectorSourceDestination(field) => format!("Z{}:both", at(field)),
        ScalableOperand::VectorSource {
            number,
            registers: 1,
        } => format!("Z{}:read", at(number)),
        other => panic!("no integer instruction has {other:?}"),
    }
}

/// Each instruction's operands are Arm's: its size field where it has one, and each vector register's field, in
/// syntax order, as the pseudocode reads it, writes it or both.
#[test]
fn each_integer_instruction_has_arms_operands() {
    let mut checked = 0;
    for line in OPERANDS.lines().filter(|line| !line.starts_with('#')) {
        let (name, operands) = line.split_once(" | ").expect("a line of two parts");
        let instruction = *LISTED_INSTRUCTIONS
            .iter()
            .find(|instruction| format!("{instruction:?}") == name)
            .expect("a listed instruction");
        let form = integer_form_table!(instruction).expect("an integer instruction");
        let model: Vec<String> = list_integer_operands(form)
            .iter()
            .map(|operand| to_text(*operand))
            .collect();
        let arm: Vec<String> = operands
            .split(',')
            .map(|operand| match operand.split_once('@') {
                Some((register, at)) if register.starts_with('Z') => format!("Z@{at}"),
                _ => String::from(operand),
            })
            .collect();
        assert_eq!(model, arm, "{name}");
        checked += 1;
    }
    assert_eq!(checked, 57);
}
