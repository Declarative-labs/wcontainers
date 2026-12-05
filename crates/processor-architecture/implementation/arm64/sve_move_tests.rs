//! The SVE move instructions against Arm's pseudocode: every case of `sve_move_cases.txt` was worked out by running each
//! instruction's decode and execute pseudocode from Arm's ISA XML at a 128-bit vector length, through a translation of
//! its ASL apart from the model and sharing none of its code, and each word was built from the instruction's encoding
//! diagram there.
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

/// One case per line: the instruction, its word and the planted bug (0 for none); the registers it names before (`zN`,
/// `pN`, `xN` and `sp`), every other register zero; and the registers Arm's pseudocode writes, or `undefined`. All
/// values hexadecimal.
const CASES: &str = include_str!("sve_move_cases.txt");
/// The page the word runs from.
const CODE: u64 = 1 << 12;

/// Sets the register a `name=value` token names.
fn assign(processor: &mut Processor<()>, token: &str) {
    let (name, value) = token.split_once('=').expect("name=value");
    let value = u128::from_str_radix(value, 16).expect("hexadecimal");
    if name == "sp" {
        processor.stack_pointer = value as u64;
        return;
    }
    let (kind, number) = name.split_at(1);
    let number = number.parse::<usize>().expect("a register number");
    match kind {
        "z" => processor.vector_registers[number] = value,
        "p" => processor.predicate_registers[number] = value as u16,
        "x" => processor.general_purpose_registers[number] = value as u64,
        _ => panic!("no register {name}"),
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

/// Each case gives Arm's registers, and changes nothing else; a word the list marks unallocated, or whose decode Arm's
/// pseudocode leaves undefined, is undefined. Every instruction this file models has cases.
#[test]
fn each_move_instruction_gives_arms_state() {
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
            after
                .split(' ')
                .filter(|token| *token != "none")
                .for_each(|token| assign(&mut processor, token));
            got == processor
        };
        if !right {
            failures.push(format!("{line}\n  model: {got:x?}"));
        }
        named.insert(name);
        checked += 1;
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} cases differ, the first:\n{}",
        failures.len(),
        failures[..failures.len().min(8)].join("\n")
    );
    assert_eq!((checked, undefined), (2866, 83));
    for instruction in LISTED_INSTRUCTIONS {
        if to_move_instruction(instruction).is_some() {
            assert!(
                named.contains(format!("{instruction:?}").as_str()),
                "{instruction:?} has no case"
            );
        }
    }
    assert_eq!(named.len(), 46);
}

/// Each instruction's operands as Arm's encoding, assembler syntax and pseudocode give them, one line each: the
/// instruction; its registers in syntax order, each once; the other operands, sorted. Worked out by the same
/// transcription as the cases.
const OPERANDS: &str = include_str!("sve_move_operands.txt");

/// An operand as `sve_move_operands.txt` writes it, and whether it names a register.
fn to_text(operand: ScalableOperand) -> (String, bool) {
    let at = |field: Field| format!("@{}:{}", field.lowest_bit, field.width);
    match operand {
        ScalableOperand::Vector {
            field,
            values,
            pair,
        } => {
            // A register whose elements are element indexes takes the values around each element size.
            let access = match values {
                VectorValues::Written => "written",
                VectorValues::ShiftAmounts => "read:index",
                _ => "read",
            };
            (
                format!("Z{}:{access}{}", at(field), if pair { ":pair" } else { "" }),
                true,
            )
        }
        ScalableOperand::Predicate { field, .. } => (format!("P{}:read", at(field)), true),
        ScalableOperand::General {
            field,
            thirty_one,
            values,
        } => {
            let access = if values.is_none() { "written" } else { "read" };
            let thirty_one = match thirty_one {
                RegisterThirtyOne::ZeroRegister => "zr",
                RegisterThirtyOne::StackPointer => "sp",
            };
            (format!("X{}:{access}:{thirty_one}", at(field)), true)
        }
        ScalableOperand::ElementSize(field) => (format!("size{}", at(field)), false),
        ScalableOperand::SplitImmediate(fields) => (
            format!(
                "imm@{}",
                fields
                    .iter()
                    .map(|field| format!("{}:{}", field.lowest_bit, field.width))
                    .collect::<Vec<_>>()
                    .join("+")
            ),
            false,
        ),
        other => panic!("no move instruction has {other:?}"),
    }
}

/// Each instruction's operands are Arm's: each register's field, once, in syntax order, whether the instruction only
/// writes it, whether its elements are element indexes, whether it is a pair, and what register 31 of a
/// general-purpose one is; the size field; and each
/// immediate's fields from the most significant.
#[test]
fn each_move_instruction_has_arms_operands() {
    let mut checked = 0;
    for line in OPERANDS.lines().filter(|line| !line.starts_with('#')) {
        let [name, registers, rest] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a line of three parts: {line}")
        };
        let instruction = *LISTED_INSTRUCTIONS
            .iter()
            .find(|instruction| format!("{instruction:?}") == name)
            .expect("a listed instruction");
        let model = to_move_instruction(instruction).expect("a move instruction");
        let (mut model_registers, mut model_rest) = (Vec::new(), Vec::new());
        for operand in model.operands {
            match to_text(*operand) {
                (text, true) => model_registers.push(text),
                (text, false) => model_rest.push(text),
            }
        }
        model_rest.sort();
        assert_eq!(model_registers.join(","), registers.trim(), "{name}");
        assert_eq!(model_rest.join(","), rest.trim(), "{name}");
        checked += 1;
    }
    assert_eq!(checked, 46);
}
