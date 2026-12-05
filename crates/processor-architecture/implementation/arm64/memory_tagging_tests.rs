//! The memory tagging instructions against Arm's pseudocode: every case of `memory_tagging_cases.txt` was worked out by
//! a transcription of each instruction's pseudocode in Arm's ISA XML, at EL0 with SCTLR_EL1.ATA0 clear, apart from the
//! model and sharing none of its code, and each word was built from the instruction's encoding diagram there.
//! https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions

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
    Arm64, DataAccess, Exception, FaultStatus, InstructionFetch, LISTED_INSTRUCTIONS, User,
    ZERO_PROCESSOR,
};

/// A `pages` line, then one case per line: the instruction, its word, the choices of the behavior it holds for (`-`
/// for an instruction with none) and the planted bug (0 for none, the planted test's); the registers before, every other register zero; and what Arm's pseudocode changes,
/// `w=<address>:<bytes>` for the bytes it writes, and the exception it raises. All values hexadecimal.
const CASES: &str = include_str!("memory_tagging_cases.txt");
/// The page the word runs from.
const CODE: u64 = 1 << 12;
const PAGE: u64 = 1 << 12;

fn number(text: &str) -> u64 {
    u64::from_str_radix(text, 16).expect("hexadecimal")
}

/// Sets the register a `name=value` token names.
fn assign(processor: &mut Processor<()>, name: &str, value: u64) {
    match name {
        "sp" => processor.stack_pointer = value,
        "nzcv" => {
            processor.condition_flags = Nzcv {
                negative: value & 8 != 0,
                zero: value & 4 != 0,
                carry: value & 2 != 0,
                overflow: value & 1 != 0,
            };
        }
        _ => match name.split_at(1) {
            ("x", register) => {
                processor.general_purpose_registers
                    [register.parse::<usize>().expect("a register number")] = value;
            }
            _ => panic!("no register {name}"),
        },
    }
}

/// The exception an `abort=<status>,<r or w>,<address>` or `spalign` token names.
fn to_exception(token: &str) -> Exception {
    if token == "spalign" {
        return Exception::StackPointerAlignmentFault;
    }
    let what = token.strip_prefix("abort=").expect("an exception");
    let [status, access, address] = what.split(',').collect::<Vec<_>>()[..] else {
        panic!("status, access and address: {token}")
    };
    Exception::DataAbort {
        status: match status {
            "tl0" => FaultStatus::TranslationFaultLevel0,
            "tl3" => FaultStatus::TranslationFaultLevel3,
            "pl3" => FaultStatus::PermissionFaultLevel3,
            "align" => FaultStatus::AlignmentFault,
            _ => panic!("no status {status}"),
        },
        access: match access {
            "r" => AccessDirection::Read,
            "w" => AccessDirection::Write,
            _ => panic!("no access {access}"),
        },
        address: number(address),
    }
}

/// The choices of a behavior as the cases write them, `-` for one that has none.
fn to_choices<L>(behavior: &PreciseInstruction<L>) -> String {
    match behavior {
        PreciseInstruction::TagAccess { choices, .. } => format!(
            "sp={},far={},across={}",
            match choices.misaligned_stack_pointer {
                MisalignedStackPointer::Faults => "F",
                MisalignedStackPointer::Accesses => "A",
            },
            match choices.fault_address_tag {
                FaultAddressTag::KeepsTopByte => "K",
                FaultAddressTag::ClearsTopNibble => "C",
            },
            match choices.across_fault {
                None => "-",
                Some(StoreAcrossFault::WritesNothing) => "N",
                Some(StoreAcrossFault::WritesBytesBelowFault) => "B",
            }
        ),
        _ => String::from("-"),
    }
}

/// The memory a case runs against: the code page holding the word and each data page of the `pages` line.
fn to_memory(pages: &[(u64, DataAccess)], word: u32) -> Vec<MemoryDelta<'static, Arm64<User>>> {
    let mut memory = vec![
        MemoryDelta::PermissionAssignment {
            addresses: CODE..CODE + PAGE,
            permission: PagePermission::Mapped {
                data_access: DataAccess::ReadOnly,
                instruction_fetch: InstructionFetch::Allowed,
            },
        },
        MemoryDelta::ValueAssignment {
            start: CODE,
            bytes: Cow::Owned(word.to_le_bytes().to_vec()),
        },
    ];
    for &(page, data_access) in pages {
        memory.push(MemoryDelta::PermissionAssignment {
            addresses: page..page + PAGE,
            permission: PagePermission::Mapped {
                data_access,
                instruction_fetch: InstructionFetch::Forbidden,
            },
        });
    }
    memory
}

/// Each case gives Arm's registers, flags, bytes written and exception for its behavior, and changes nothing else; every
/// behavior the model lists for a memory tagging instruction has cases, and every case a behavior.
#[test]
fn each_memory_tagging_instruction_gives_arms_state() {
    let mut lines = CASES.lines().filter(|line| !line.starts_with('#'));
    let pages: Vec<(u64, DataAccess)> = lines
        .next()
        .and_then(|line| line.strip_prefix("pages "))
        .expect("a pages line")
        .split(' ')
        .map(|page| {
            let (address, access) = page.split_once(':').expect("address:access");
            let access = match access {
                "rw" => DataAccess::ReadWrite,
                "r" => DataAccess::ReadOnly,
                "x" => DataAccess::Forbidden,
                _ => panic!("no access {access}"),
            };
            (number(address), access)
        })
        .collect();
    let mut failures: Vec<String> = Vec::new();
    let mut named = BTreeSet::new();
    let mut held: BTreeSet<(String, String)> = BTreeSet::new();
    let (mut checked, mut raised, mut wrote) = (0, 0, 0);
    for line in lines {
        let [head, before, after] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a case of three parts: {line}")
        };
        let [name, word, choices, bug] = head.split(' ').collect::<Vec<_>>()[..] else {
            panic!("instruction, word, choices and bug: {line}")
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
        for token in before.split(' ').filter(|token| *token != "none") {
            let (register, value) = token.split_once('=').expect("name=value");
            assign(&mut processor, register, number(value));
        }
        let mut expected = processor.clone();
        let mut written: BTreeMap<u64, u8> = BTreeMap::new();
        let mut exception = None;
        for token in after.split(' ').filter(|token| *token != "none") {
            if token == "spalign" || token.starts_with("abort=") {
                exception = Some(to_exception(token));
            } else if let Some(bytes) = token.strip_prefix("w=") {
                let (start, bytes) = bytes.split_once(':').expect("address:bytes");
                for (index, pair) in bytes.as_bytes().chunks(2).enumerate() {
                    let byte = u8::from_str_radix(core::str::from_utf8(pair).expect("text"), 16)
                        .expect("hexadecimal");
                    written.insert(number(start) + index as u64, byte);
                }
            } else {
                let (register, value) = token.split_once('=').expect("name=value");
                assign(&mut expected, register, number(value));
            }
        }
        match exception {
            Some(exception) => {
                expected.exception = Some(exception);
                raised += 1;
            }
            None => expected.program_counter = CODE + 4,
        }
        wrote += usize::from(!written.is_empty());
        let behaviors: Vec<_> = list_known_behaviors::<Infallible, Infallible>(instruction)
            .into_iter()
            .filter(|behavior| {
                matches!(
                    behavior,
                    PreciseInstruction::TagAccess { .. } | PreciseInstruction::Documented(_)
                )
            })
            .filter(|behavior| to_choices(behavior) == choices)
            .collect();
        let [behavior] = &behaviors[..] else {
            failures.push(format!(
                "{line}\n  {} behaviors hold these choices",
                behaviors.len()
            ));
            continue;
        };
        held.insert((String::from(name), String::from(choices)));
        let memory = to_memory(&pages, word);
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
                "{line}\n  model: {:?}\n  written: {got_written:x?}",
                got.processor.processor
            ));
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
    assert_eq!((checked, raised, wrote), (5840, 3824, 636));
    for instruction in LISTED_INSTRUCTIONS {
        if TagAccessInstruction::new(instruction).is_some()
            || to_tag_operation(instruction).is_some()
        {
            assert!(
                named.contains(format!("{instruction:?}").as_str()),
                "{instruction:?} has no case"
            );
            for behavior in list_known_behaviors::<Infallible, Infallible>(instruction) {
                if matches!(
                    behavior,
                    PreciseInstruction::TagAccess { .. } | PreciseInstruction::Documented(_)
                ) {
                    assert!(
                        held.contains(&(format!("{instruction:?}"), to_choices(&behavior))),
                        "{instruction:?} {} has no case",
                        to_choices(&behavior)
                    );
                }
            }
        }
    }
    assert_eq!(named.len(), 22);
}

/// Each instruction's fields as Arm's encoding diagram gives them, one line each, and for a register what register 31
/// is, from the list's operand column. Worked out by the same transcription as the cases.
const OPERANDS: &str = include_str!("memory_tagging_operands.txt");

/// The cases reach every field of every instruction at its edges: each register field at 31 and at another register, and
/// each immediate at its least, its greatest, and its signed least and greatest; and every word the cases hold has the
/// fixed bits of its instruction.
#[test]
fn the_cases_reach_every_field_of_each_instruction_at_its_edges() {
    let mut words: BTreeMap<&str, BTreeSet<u32>> = BTreeMap::new();
    for line in CASES
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("pages "))
    {
        let mut parts = line.split(' ');
        let (name, word) = (parts.next().expect("a name"), parts.next().expect("a word"));
        words
            .entry(name)
            .or_default()
            .insert(u32::from_str_radix(word, 16).expect("hexadecimal"));
    }
    let mut checked = 0;
    for line in OPERANDS.lines().filter(|line| !line.starts_with('#')) {
        let (name, fields) = line.split_once(" | ").expect("a line of two parts");
        let instruction = *LISTED_INSTRUCTIONS
            .iter()
            .find(|instruction| format!("{instruction:?}") == name)
            .expect("a listed instruction");
        let fixed = instruction.to_record().expect("listed").fixed_bits;
        let words = &words[name];
        assert!(
            words.iter().all(|word| word & fixed.mask == fixed.value),
            "{name}"
        );
        for field in fields.split(',') {
            let (what, at) = field.split_once('@').expect("name@lowest:width");
            let mut at = at.split(':');
            let lowest: u32 = at.next().expect("lowest").parse().expect("a number");
            let width: u32 = at.next().expect("width").parse().expect("a number");
            let field = Field::new(lowest, width);
            let values: BTreeSet<u32> = words.iter().map(|word| field.read(*word)).collect();
            let greatest = (1 << width) - 1;
            let edges: &[u32] = if what.starts_with('R') {
                &[31, 0]
            } else {
                &[0, greatest, 1 << (width - 1), (1 << (width - 1)) - 1]
            };
            for edge in edges {
                assert!(values.contains(edge), "{name} {what} never {edge}");
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 22);
}

/// The tag accesses are the instructions the cases give choices, LDG, STG, STZG, ST2G, STZ2G and STGP, and the
/// operations that reach no memory the others; a tag access writes data where Arm's pseudocode stores to memory (STZG,
/// STZ2G and STGP), is a pair for STGP alone, and reaches 16 bytes, or 32 for ST2G and STZ2G, at the base plus its
/// scaled signed offset, or at the base for a post-index. Its behaviors are each combination of the choices it has.
#[test]
fn each_tag_access_has_arms_layout_and_its_choices() {
    let (mut with_choices, mut without) = (BTreeSet::new(), BTreeSet::new());
    for line in CASES
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("pages "))
    {
        let [name, _, choices, _] = line
            .split(" | ")
            .next()
            .expect("a head")
            .split(' ')
            .collect::<Vec<_>>()[..]
        else {
            panic!("instruction, word and choices: {line}")
        };
        if choices == "-" {
            without.insert(name)
        } else {
            with_choices.insert(name)
        };
    }
    let mut accesses = 0;
    for instruction in LISTED_INSTRUCTIONS {
        let name = format!("{instruction:?}");
        assert_eq!(
            to_tag_operation(instruction).is_some(),
            without.contains(name.as_str()),
            "{name}"
        );
        let Some(access) = TagAccessInstruction::new(instruction) else {
            assert!(
                !with_choices.contains(name.as_str()),
                "{name} is a tag access"
            );
            continue;
        };
        assert!(
            with_choices.contains(name.as_str()),
            "{name} is no tag access"
        );
        accesses += 1;
        assert_eq!(access.instruction(), instruction);
        let pair = name.starts_with("Stgp");
        let two = name.starts_with("St2g") || name.starts_with("Stz2g");
        let writes = name.starts_with("Stz") || pair;
        assert_eq!(access.writes_data(), writes, "{name}");
        assert_eq!(access.is_pair(), pair, "{name}");
        // Offsets: the least, the greatest, and -1 and +1, in granules of 16 bytes.
        let (lowest, width) = if pair { (15, 7) } else { (12, 9) };
        for (field, granules) in [
            (1u32 << (width - 1), -(1i64 << (width - 1))),
            ((1 << (width - 1)) - 1, (1 << (width - 1)) - 1),
            ((1 << width) - 1, -1),
            (1, 1),
            (0, 0),
        ] {
            let fixed = instruction.to_record().expect("listed").fixed_bits;
            let word = fixed.value | (field << lowest);
            let layout = access.to_access_layout(word);
            assert_eq!(layout.bytes, if two { 32 } else { 16 }, "{name}");
            let offset = if name.contains("PostIndex") {
                0
            } else {
                (granules * 16) as u64
            };
            assert_eq!(layout.offset, offset, "{name} {field:#x}");
        }
        let behaviors = crate::memory_tagging::list_tag_access_behaviors(access);
        let choices: BTreeSet<String> = behaviors.iter().map(to_choices).collect();
        assert_eq!(behaviors.len(), choices.len(), "{name}");
        let across: &[&str] = if name.starts_with("Stz2g") {
            &["N", "B"]
        } else {
            &["-"]
        };
        let mut expected = BTreeSet::new();
        for sp in ["F", "A"] {
            for far in ["K", "C"] {
                for across in across {
                    expected.insert(format!("sp={sp},far={far},across={across}"));
                }
            }
        }
        assert_eq!(choices, expected, "{name}");
    }
    assert_eq!(accesses, 16);
}
