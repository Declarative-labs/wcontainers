//! The structure loads and stores against Arm's pseudocode: every case of `structure_cases.txt` was worked out by a
//! translation of each encoding's decode, shared decode and execute text in Arm's ISA XML, at EL0 with SCTLR_EL1.SA0
//! set or clear and TCR_EL1.TBI0 set, apart from the model and sharing none of its code.
//! https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions

use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, Simulator};

use super::*;
use crate::behavior::list_known_behaviors;
use crate::{
    AccessDirection, Arm64, DataAccess, Exception, FaultStatus, InstructionFetch,
    LISTED_INSTRUCTIONS, User, ZERO_PROCESSOR,
};

/// One `info` line for each instruction, then one case per line: the instruction, its word, the choices the case holds
/// for (`sp=F` a misaligned SP faults, `sp=A` it accesses, `tag=K` a fault address keeps its tag, `tag=C` it clears the
/// tag's top nibble, `af=N` a store across a fault writes nothing, `af=B` the bytes below it; `*` any) and the planted
/// bug (0 for none); the registers, the 128 bytes of memory before, every other register and byte zero, and `page=none`
/// or `page=ro` where the second data page has no entry or is read-only; and what Arm's pseudocode changes,
/// `w=<address>:<bytes>` for the bytes it writes, `abort=<r|w>:<t3|p3>:<address>` for a data abort, or the exception.
/// All values hexadecimal.
const CASES: &str = include_str!("structure_cases.txt");
/// The page the word runs from.
const CODE: u64 = 1 << 12;
/// The two read-write pages the cases' addresses lie in, the second of which a fault case takes away or makes
/// read-only.
const DATA: u64 = 0x1_0000;
const PAGE: u64 = 1 << 12;
const DATA_BYTES: u64 = 2 * PAGE;

fn number(text: &str) -> u64 {
    u64::from_str_radix(text, 16).expect("hexadecimal")
}

fn to_bytes(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks(2)
        .map(|pair| {
            u8::from_str_radix(core::str::from_utf8(pair).expect("text"), 16).expect("hexadecimal")
        })
        .collect()
}

/// Sets the register a `name=value` token names.
fn assign(processor: &mut Processor<()>, name: &str, value: &str) {
    match name.split_at(1) {
        _ if name == "sp" => processor.stack_pointer = number(value),
        ("x", register) => {
            processor.general_purpose_registers[register.parse::<usize>().expect("a number")] =
                number(value);
        }
        ("v", register) => {
            processor.vector_registers[register.parse::<usize>().expect("a number")] =
                u128::from_str_radix(value, 16).expect("hexadecimal");
        }
        _ => panic!("no register {name}"),
    }
}

/// The memory a case runs against: the code page holding the word, the data pages, and the bytes the case gives.
fn to_memory(word: u32, start: u64, bytes: Vec<u8>) -> Vec<MemoryDelta<'static, Arm64<User>>> {
    vec![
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
        MemoryDelta::PermissionAssignment {
            addresses: DATA..DATA + DATA_BYTES,
            permission: PagePermission::Mapped {
                data_access: DataAccess::ReadWrite,
                instruction_fetch: InstructionFetch::Forbidden,
            },
        },
        MemoryDelta::ValueAssignment {
            start,
            bytes: Cow::Owned(bytes),
        },
    ]
}

fn to_instruction(name: &str) -> Instruction<Infallible> {
    *LISTED_INSTRUCTIONS
        .iter()
        .find(|instruction| format!("{instruction:?}") == name)
        .expect("a listed instruction")
}

/// The structure behaviors of the instruction that make every choice the case names.
fn to_behaviors(
    instruction: Instruction<Infallible>,
    choice: &str,
) -> Vec<PreciseInstruction<Infallible>> {
    list_known_behaviors::<Infallible, Infallible>(instruction)
        .into_iter()
        .filter(|behavior| match behavior {
            PreciseInstruction::Structure { choices, .. } => {
                choice == "*"
                    || choice.split(',').all(|token| match token {
                        "sp=F" => {
                            choices.misaligned_stack_pointer == MisalignedStackPointer::Faults
                        }
                        "sp=A" => {
                            choices.misaligned_stack_pointer == MisalignedStackPointer::Accesses
                        }
                        "tag=K" => choices.fault_address_tag == FaultAddressTag::KeepsTopByte,
                        "tag=C" => choices.fault_address_tag == FaultAddressTag::ClearsTopNibble,
                        "af=N" => choices.across_fault == Some(StoreAcrossFault::WritesNothing),
                        "af=B" => {
                            choices.across_fault == Some(StoreAcrossFault::WritesBytesBelowFault)
                        }
                        _ => panic!("no choice {token}"),
                    })
            }
            _ => false,
        })
        .collect()
}

/// The second data page as a case's `page=` names it: no entry, or read-only.
fn to_second_page(page: &str) -> MemoryDelta<'static, Arm64<User>> {
    let permission = match page {
        "none" => PagePermission::Unmapped,
        "ro" => PagePermission::Mapped {
            data_access: DataAccess::ReadOnly,
            instruction_fetch: InstructionFetch::Forbidden,
        },
        _ => panic!("no page {page}"),
    };
    MemoryDelta::PermissionAssignment {
        addresses: DATA + PAGE..DATA + 2 * PAGE,
        permission,
    }
}

/// The data abort an `abort=<r|w>:<t3|p3>:<address>` names.
fn to_data_abort(value: &str) -> Exception {
    let [access, status, address] = value.split(':').collect::<Vec<_>>()[..] else {
        panic!("access:status:address: {value}")
    };
    Exception::DataAbort {
        status: match status {
            "t3" => FaultStatus::TranslationFaultLevel3,
            "p3" => FaultStatus::PermissionFaultLevel3,
            _ => panic!("no fault {status}"),
        },
        access: match access {
            "r" => AccessDirection::Read,
            "w" => AccessDirection::Write,
            _ => panic!("no access {access}"),
        },
        address: number(address),
    }
}

/// Each case gives Arm's registers, bytes written and exception, for every behavior of the choice it names, and changes
/// nothing else; every structure instruction has cases.
#[test]
fn each_structure_instruction_gives_arms_state() {
    let mut failures: Vec<String> = Vec::new();
    let mut named = BTreeSet::new();
    let (mut checked, mut raised, mut wrote) = (0, 0, 0);
    for line in CASES
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("info "))
    {
        let [head, before, after] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a case of three parts: {line}")
        };
        let [name, word, choice, bug] = head.split(' ').collect::<Vec<_>>()[..] else {
            panic!("instruction, word, choice and bug: {line}")
        };
        if bug != "0" {
            continue;
        }
        let instruction = to_instruction(name);
        let word = u32::from_str_radix(word, 16).expect("hexadecimal");
        let mut processor = Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        };
        let mut memory = None;
        let mut second_page = None;
        for token in before.split(' ') {
            let (name, value) = token.split_once('=').expect("name=value");
            if name == "m" {
                let (start, bytes) = value.split_once(':').expect("address:bytes");
                memory = Some(to_memory(word, number(start), to_bytes(bytes)));
            } else if name == "page" {
                second_page = Some(to_second_page(value));
            } else {
                assign(&mut processor, name, value);
            }
        }
        let mut memory = memory.expect("the memory before");
        memory.extend(second_page);
        let mut expected = processor.clone();
        let mut written: BTreeMap<u64, u8> = BTreeMap::new();
        match after {
            "undefined" => expected.exception = Some(Exception::UndefinedInstruction),
            "spalign" => expected.exception = Some(Exception::StackPointerAlignmentFault),
            _ => {
                expected.program_counter = CODE + 4;
                for token in after.split(' ').filter(|token| *token != "none") {
                    let (name, value) = token.split_once('=').expect("name=value");
                    if name == "abort" {
                        // A faulting instruction does not complete: no register changes.
                        expected.program_counter = CODE;
                        expected.exception = Some(to_data_abort(value));
                    } else if name == "w" {
                        let (start, bytes) = value.split_once(':').expect("address:bytes");
                        for (index, byte) in to_bytes(bytes).into_iter().enumerate() {
                            written.insert(number(start) + index as u64, byte);
                        }
                    } else {
                        assign(&mut expected, name, value);
                    }
                }
            }
        }
        raised += usize::from(expected.exception.is_some());
        wrote += usize::from(!written.is_empty());
        let behaviors = to_behaviors(instruction, choice);
        if behaviors.is_empty() {
            failures.push(format!("{line}\n  no behavior holds this choice"));
        }
        for behavior in behaviors {
            let state: ExecutionState<'static, Arm64<User>> = ExecutionState {
                processor: processor.clone(),
                memory_mutations: memory.clone(),
            };
            let Ok(got) = behavior.simulate_state(state);
            let mut got_written: BTreeMap<u64, u8> = BTreeMap::new();
            let mut other_changes = 0;
            for change in &got.memory_mutations[memory.len()..] {
                match change {
                    MemoryDelta::ValueAssignment { start, bytes } => {
                        for (index, byte) in bytes.iter().enumerate() {
                            got_written.insert(start + index as u64, *byte);
                        }
                    }
                    _ => other_changes += 1,
                }
            }
            if got.processor.processor != expected
                || got_written != written
                || other_changes != 0
                || got.memory_mutations[..memory.len()] != memory[..]
            {
                failures.push(format!(
                    "{line}\n  {behavior:?}: {:?}\n  written: {got_written:x?}",
                    got.processor.processor
                ));
            }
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
    assert_eq!((checked, raised, wrote), (3103, 1023, 1222));
    assert_eq!(named.len(), 150);
}

/// Each structure instruction's facts as Arm's encoding diagram and shared decode give them (the `info` lines): a store
/// where L is 0, a register offset where Rm is not 11111, the registers of its list (rpt times selem), and the bits of S
/// and size that select the arrangement or lane.
#[test]
fn each_structure_instruction_has_arms_encoding_facts() {
    let mut checked = 0;
    for line in CASES.lines().filter(|line| line.starts_with("info ")) {
        let [_, name, store, offset, registers, index] = line.split(' ').collect::<Vec<_>>()[..]
        else {
            panic!("an info line of six parts: {line}")
        };
        let instruction = StructureInstruction::new(to_instruction(name)).expect("a structure");
        let index = match index.strip_prefix("index=").expect("index=") {
            "-" => None,
            field => {
                let (lowest, width) = field.split_once(':').expect("lowest:width");
                Some(Field::new(
                    lowest.parse().expect("a number"),
                    width.parse().expect("a number"),
                ))
            }
        };
        assert_eq!(
            (
                format!("store={}", u8::from(instruction.is_store())),
                format!("regoffset={}", u8::from(instruction.has_register_offset())),
                format!("registers={}", instruction.to_register_count()),
                instruction.to_index_field(),
            ),
            (
                String::from(store),
                String::from(offset),
                String::from(registers),
                index
            ),
            "{name}"
        );
        checked += 1;
    }
    assert_eq!(checked, 150);
    let structures = LISTED_INSTRUCTIONS
        .iter()
        .filter(|instruction| StructureInstruction::new(**instruction).is_some())
        .count();
    assert_eq!(structures, 150);
}

/// Each structure instruction's behaviors are every combination of its choices: a misaligned SP faults or accesses, a
/// fault address keeps its top byte or clears its top nibble, and a store of more than one byte writes nothing or the
/// bytes below a fault (a store of one byte, ST1 of one byte lane, cannot lie across one).
#[test]
fn each_structure_instruction_lists_every_combination_of_its_choices() {
    for line in CASES.lines().filter(|line| line.starts_with("info ")) {
        let name = line.split(' ').nth(1).expect("a name");
        let store = line.contains(" store=1 ");
        let one_byte = name.starts_with("St1I8");
        let mut combinations: BTreeSet<String> = BTreeSet::new();
        for behavior in to_behaviors(to_instruction(name), "*") {
            let PreciseInstruction::Structure { choices, .. } = behavior else {
                unreachable!("only structure behaviors are kept")
            };
            combinations.insert(format!("{choices:?}"));
        }
        let across: &[Option<StoreAcrossFault>] = if store && !one_byte {
            &[
                Some(StoreAcrossFault::WritesNothing),
                Some(StoreAcrossFault::WritesBytesBelowFault),
            ]
        } else {
            &[None]
        };
        let mut expected = BTreeSet::new();
        for misaligned_stack_pointer in [
            MisalignedStackPointer::Faults,
            MisalignedStackPointer::Accesses,
        ] {
            for fault_address_tag in [
                FaultAddressTag::KeepsTopByte,
                FaultAddressTag::ClearsTopNibble,
            ] {
                for across_fault in across {
                    expected.insert(format!(
                        "{:?}",
                        StructureChoices {
                            misaligned_stack_pointer,
                            across_fault: *across_fault,
                            fault_address_tag,
                        }
                    ));
                }
            }
        }
        assert_eq!(combinations, expected, "{name}");
    }
}

/// Text is the same exactly when it has the same bytes: equal, differing in the first or the last byte, or one a prefix
/// of the other.
#[test]
fn text_is_the_same_only_byte_for_byte() {
    assert_eq!(
        [
            is_same_text("FEAT_AdvSIMD", "FEAT_AdvSIMD"),
            is_same_text("", ""),
            is_same_text("FEAT_AdvSIMD", "GEAT_AdvSIMD"),
            is_same_text("FEAT_AdvSIMD", "FEAT_AdvSIME"),
            is_same_text("FEAT_AdvSIMD", "FEAT_AdvSIM"),
            is_same_text("FEAT_AdvSIM", "FEAT_AdvSIMD"),
        ],
        [true, true, false, false, false, false]
    );
}

/// A structure behavior is applied only to a word of its instruction: its decode leaves out the checks the list's fixed
/// bits make, so the Simulator refuses a word that lacks one of them.
#[test]
#[should_panic(expected = "which is no encoding of its instruction")]
fn a_structure_behavior_refuses_a_word_of_another_instruction() {
    let instruction = to_instruction("Ld1Four");
    let fixed = instruction.to_record().expect("listed").fixed_bits;
    let word = fixed.value ^ (1 << fixed.mask.trailing_zeros());
    let behavior = to_behaviors(instruction, "*")[0];
    let state = ExecutionState {
        processor: Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        },
        memory_mutations: to_memory(word, DATA, Vec::new()),
    };
    let _ = behavior.simulate_state(state);
}
