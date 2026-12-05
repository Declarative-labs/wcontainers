//! The SVE predicate instructions against Arm's pseudocode: every case of `sve_predicate_cases.txt` was worked out by a
//! transcription of each instruction's pseudocode in Arm's ISA XML at a 128-bit vector length, apart from the model and
//! sharing none of its code, and each word was built from the instruction's encoding diagram there.
//! https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions

use alloc::borrow::Cow;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, Simulator};

use super::*;
use crate::{
    Arm64, DataAccess, InstructionFetch, LISTED_INSTRUCTIONS, PagePermission, PreciseInstruction,
    User, ZERO_PROCESSOR,
};

/// One case per line: the instruction, its word and the planted bug (0 for none); the state before (`p=` P0 to P15,
/// then FFR, NZCV and the general and vector registers it names, every other register zero); and what Arm's
/// pseudocode changes, or `undefined`. All values hexadecimal.
const CASES: &str = include_str!("sve_predicate_cases.txt");
/// The page the word runs from.
const CODE: u64 = 1 << 12;

/// Sets the register a `name=value` token names.
fn assign(processor: &mut Processor<()>, token: &str) {
    let (name, value) = token.split_once('=').expect("name=value");
    let number = |text: &str| u128::from_str_radix(text, 16).expect("hexadecimal");
    let index = |text: &str| text.parse::<usize>().expect("a register number");
    match name {
        "p" => {
            for (register, value) in value.split(',').enumerate() {
                processor.predicate_registers[register] = number(value) as u16;
            }
        }
        "ffr" => processor.first_fault_register = number(value) as u16,
        "nzcv" => {
            let flags = number(value);
            processor.condition_flags = Nzcv {
                negative: flags & 8 != 0,
                zero: flags & 4 != 0,
                carry: flags & 2 != 0,
                overflow: flags & 1 != 0,
            };
        }
        _ => match name.split_at(1) {
            ("p", register) => {
                processor.predicate_registers[index(register)] = number(value) as u16
            }
            ("x", register) => {
                processor.general_purpose_registers[index(register)] = number(value) as u64;
            }
            ("z", register) => processor.vector_registers[index(register)] = number(value),
            _ => panic!("no register {name}"),
        },
    }
}

/// The processor after the word runs on the state.
fn run(instruction: Instruction<Infallible>, word: u32, before: &Processor<()>) -> Processor<()> {
    let Some(scalable) = crate::sve::to_scalable_instruction(instruction) else {
        panic!("{instruction:?} is an SVE instruction")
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
    let behavior = PreciseInstruction::Scalable {
        instruction,
        operation: scalable.operation,
        trapped: None,
    };
    let Ok(after) = behavior.simulate_state(state);
    after.processor.processor
}

/// Each case gives Arm's predicates, FFR, NZCV and count, and changes nothing else; a word the list marks unallocated
/// is undefined. Every instruction this file models has cases.
#[test]
fn each_predicate_instruction_gives_arms_state() {
    let mut failures: Vec<String> = Vec::new();
    let mut named = BTreeSet::new();
    let mut checked = 0;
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
            .for_each(|token| assign(&mut processor, token));
        let got = run(instruction, word, &processor);
        let right = if after == "undefined" {
            got.exception == Some(Exception::UndefinedInstruction) && got.program_counter == CODE
        } else {
            processor.program_counter = CODE + 4;
            after
                .split(' ')
                .filter(|token| *token != "none")
                .for_each(|token| assign(&mut processor, token));
            got == processor
        };
        if !right {
            failures.push(format!("{line}\n  model: {got:?}"));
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
    assert_eq!(checked, 2841);
    for instruction in LISTED_INSTRUCTIONS {
        if to_predicate_instruction(instruction).is_some() {
            assert!(
                named.contains(format!("{instruction:?}").as_str()),
                "{instruction:?} has no case"
            );
        }
    }
    assert_eq!(named.len(), 86);
}
