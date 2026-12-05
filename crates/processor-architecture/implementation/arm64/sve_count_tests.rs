//! The SVE count instructions against Arm's pseudocode: every case of `sve_count_cases.txt` was worked out by a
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
use crate::sve::{GeneralValues, PredicateValues, VectorValues};
use crate::{
    Arm64, DataAccess, InstructionFetch, LISTED_INSTRUCTIONS, PagePermission, PreciseInstruction,
    User, ZERO_PROCESSOR,
};

/// One case per line: the instruction, its word and the planted bug (0 for none); the state before (the stack pointer,
/// the general and vector registers it names and `p=` P0 to P15, every other register zero); and what Arm's
/// pseudocode changes, or `undefined`. All values hexadecimal.
const CASES: &str = include_str!("sve_count_cases.txt");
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
        "sp" => processor.stack_pointer = number(value) as u64,
        _ => match name.split_at(1) {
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

/// Each case gives Arm's general, vector and stack pointer registers, and changes nothing else; a word the list marks
/// unallocated is undefined. Every instruction this file models has cases.
#[test]
fn each_count_instruction_gives_arms_state() {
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
    assert_eq!((checked, undefined), (4998, 59));
    for instruction in LISTED_INSTRUCTIONS {
        if to_count_instruction(instruction).is_some() {
            assert!(
                named.contains(format!("{instruction:?}").as_str()),
                "{instruction:?} has no case"
            );
        }
    }
    assert_eq!(named.len(), 84);
}

/// Each instruction's operands as Arm's encoding and pseudocode give them, one line each: the instruction; the registers
/// in the order of Arm's assembler syntax; the other operands, sorted. Worked out by the same transcription as the cases.
const OPERANDS: &str = include_str!("sve_count_operands.txt");

/// An operand as `sve_count_operands.txt` writes it, and whether it names a register.
fn to_text(operand: ScalableOperand) -> (String, bool) {
    let at = |field: Field| format!("@{}:{}", field.lowest_bit, field.width);
    match operand {
        ScalableOperand::Predicate { field, values } => {
            let values = match values {
                PredicateValues::Operand => "Operand",
                other => panic!("no count instruction reads a predicate as {other:?}"),
            };
            (format!("P{}:{values}", at(field)), true)
        }
        ScalableOperand::Vector {
            field,
            values,
            pair,
        } => {
            let values = match values {
                VectorValues::Data => "Data",
                VectorValues::Written => "Written",
                other => panic!("no count instruction reads a vector as {other:?}"),
            };
            (
                format!("Z{}:{values}{}", at(field), if pair { ":pair" } else { "" }),
                true,
            )
        }
        ScalableOperand::General {
            field,
            thirty_one,
            values,
        } => {
            let values = match values {
                None => "None",
                Some(GeneralValues::Plain) => "Plain",
                Some(GeneralValues::Saturating) => "Saturating",
                Some(other) => panic!("no count instruction reads a register as {other:?}"),
            };
            let thirty_one = match thirty_one {
                RegisterThirtyOne::ZeroRegister => "zr",
                RegisterThirtyOne::StackPointer => "sp",
            };
            (format!("X{}:{values}:{thirty_one}", at(field)), true)
        }
        ScalableOperand::ElementSize(field) => (format!("size{}", at(field)), false),
        ScalableOperand::Pattern(field) => (format!("pattern{}", at(field)), false),
        ScalableOperand::SignedImmediate(field) => (format!("simm{}", at(field)), false),
        ScalableOperand::UnsignedImmediate(field) => (format!("uimm{}", at(field)), false),
        other => panic!("no count instruction has {other:?}"),
    }
}

/// Each instruction's operands are Arm's: the fields of its registers, read or only written, and its size, pattern and
/// immediate fields; with the values `sve` documents for each: a predicate whose active elements are counted is
/// `Operand`, a vector only written `Written` and one stepped `Data`; a general register a saturating step reads
/// `Saturating`, any other read `Plain`, and one only written has none; register 31 is the stack pointer for ADDVL and
/// ADDPL and the zero register for every other.
#[test]
fn each_count_instruction_has_arms_operands() {
    let mut checked = 0;
    for line in OPERANDS.lines().filter(|line| !line.starts_with('#')) {
        let [name, registers, rest] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a line of three parts: {line}")
        };
        let instruction = *LISTED_INSTRUCTIONS
            .iter()
            .find(|instruction| format!("{instruction:?}") == name)
            .expect("a listed instruction");
        let model = to_count_instruction(instruction).expect("a count instruction");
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
    assert_eq!(checked, 84);
}
