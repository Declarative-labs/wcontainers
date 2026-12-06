//! The SVE floating-point instructions against Arm's pseudocode: every case of `scalable_floating_point_cases.txt` was
//! worked out by running each instruction's decode and execute pseudocode from Arm's ISA XML at a 128-bit vector
//! length, through a translation of its ASL and a transcription of Arm's shared floating-point functions with exact
//! rationals, apart from the model and sharing none of its code, and each word was built from the instruction's
//! encoding diagram there.
//! https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions
//! https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float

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
use crate::floating_point::{FloatingPointOperation, Rounding};
use crate::{
    Arm64, DataAccess, Instruction, InstructionFetch, LISTED_INSTRUCTIONS, PagePermission,
    PreciseInstruction, User, ZERO_PROCESSOR,
};

/// One case per line: the instruction, its word and the planted bug (0 for none); FPCR, FPSR and the registers it
/// names before, every other register zero; and the register Arm's pseudocode writes with FPSR after, or `undefined`.
/// All values hexadecimal.
const CASES: &str = include_str!("scalable_floating_point_cases.txt");
/// The page the word runs from.
const CODE: u64 = 1 << 12;

/// Sets what a `name=value` token names: FPCR, FPSR, a Z register or a predicate.
fn assign(processor: &mut Processor<()>, token: &str) {
    let (name, value) = token.split_once('=').expect("name=value");
    let value = u128::from_str_radix(value, 16).expect("hexadecimal");
    let index = |text: &str| text.parse::<usize>().expect("a register number");
    match name {
        "fpcr" => processor.floating_point_control = value as u64,
        "fpsr" => processor.floating_point_status = value as u64,
        _ => match name.split_at(1) {
            ("z", register) => processor.vector_registers[index(register)] = value,
            ("p", register) => processor.predicate_registers[index(register)] = value as u16,
            _ => panic!("no register {name}"),
        },
    }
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

/// Each case gives Arm's register and FPSR, and changes nothing else; a word whose size the instruction leaves
/// unallocated, or which is another instruction the Neoverse V2 lacks, is undefined, and `is_unallocated` says so of
/// exactly those words. Every instruction this file models has cases.
#[test]
fn each_floating_point_instruction_gives_arms_state() {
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
                .for_each(|token| assign(&mut processor, token));
            got == processor
        };
        if !right {
            failures.push(format!(
                "{line}\n  model: {:x?} {:x?} fpsr={:x}",
                got.vector_registers, got.predicate_registers, got.floating_point_status
            ));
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
    assert_eq!((checked, undefined), (4619, 224));
    for instruction in LISTED_INSTRUCTIONS {
        if floating_point_form_table!(instruction).is_some() {
            assert!(
                named.contains(format!("{instruction:?}").as_str()),
                "{instruction:?} has no case"
            );
        }
    }
    assert_eq!(named.len(), 90);
}

/// Each instruction's operands as Arm's encoding and pseudocode give them, one line each: the instruction; its
/// registers in the order of Arm's assembler syntax, each read, written or both; then its size field and immediate bit,
/// if any, and how it reads FPCR. Worked out by the same transcription as the cases.
const OPERANDS: &str = include_str!("scalable_floating_point_operands.txt");

/// An operand as `scalable_floating_point_operands.txt` writes it, in its part of the line: a register (0), the size,
/// the immediate or FPCR (1).
fn to_text(operand: ScalableOperand) -> (usize, String) {
    let at = |field: Field| format!("@{}:{}", field.lowest_bit, field.width);
    match operand {
        ScalableOperand::ElementSize(field) => (1, format!("size{}", at(field))),
        ScalableOperand::ImmediateChoice(field) => (1, format!("i1{}", at(field))),
        ScalableOperand::FloatingPointControl { conversion: true } => {
            (1, String::from("fpcr:conversion"))
        }
        ScalableOperand::FloatingPointControl { conversion: false } => (1, String::from("fpcr")),
        ScalableOperand::VectorDestination(field) => (0, format!("Z{}:written", at(field))),
        ScalableOperand::VectorSourceDestination(field) => (0, format!("Z{}:both", at(field))),
        // Read, and written too where it is the destination's field, as the operand's description says.
        ScalableOperand::FloatingPointSource { number, .. } => (
            0,
            format!(
                "Z{}:{}",
                at(number),
                if number == ZD { "both" } else { "read" }
            ),
        ),
        ScalableOperand::ConvertedSource(field) => (0, format!("Z{}:read", at(field))),
        ScalableOperand::PredicateSource(field) => (0, format!("P{}:read", at(field))),
        ScalableOperand::PredicateDestination(field) => (0, format!("P{}:written", at(field))),
        other => panic!("no floating-point instruction has {other:?}"),
    }
}

/// Each instruction's operands are Arm's: its registers' fields in syntax order, as the pseudocode reads them, writes
/// them or both; its size field and immediate bit where it has them; and FPCR, read as a conversion between precisions
/// reads it only by FCVT.
#[test]
fn each_floating_point_instruction_has_arms_operands() {
    let mut checked = 0;
    for line in OPERANDS.lines().filter(|line| !line.starts_with('#')) {
        let [name, registers, rest] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a line of three parts: {line}")
        };
        let instruction = *LISTED_INSTRUCTIONS
            .iter()
            .find(|instruction| format!("{instruction:?}") == name)
            .expect("a listed instruction");
        let form = floating_point_form_table!(instruction).expect("a floating-point instruction");
        let mut model: [Vec<String>; 2] = [Vec::new(), Vec::new()];
        for operand in list_floating_point_operands(form) {
            let (part, text) = to_text(*operand);
            model[part].push(text);
        }
        let arm: [Vec<String>; 2] = [registers, rest].map(|part| {
            part.split(',')
                .filter(|operand| !operand.is_empty())
                .map(String::from)
                .collect()
        });
        assert_eq!(model, arm, "{name}");
        checked += 1;
    }
    assert_eq!(checked, 90);
}
