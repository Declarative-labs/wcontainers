//! The looks in the code, run: for each way and each loop shape, the translated words hold exactly the looks
//! `statement/statement.rs` `looks_at` names, and the words run by a chip model that shares no code with the
//! translator (the processor-architecture crate's ARM64, written from Arm's pseudocode) loop while the flag word is
//! clear and leave at the loop's look, to the exit of the loop's own guest address, once it is set.
//!
//! The flag word is byte 248 of the page x28 holds (way.rs `LOOK_AT`: the frame in process, the thread page in the
//! host process). An exit puts the entry slot of its guest address in x23 and branches there (`br x23`); the slot of
//! guest address `g` is `table | g << 2` (way.rs `slot`), and nothing is mapped at a slot here, so the run ends at the
//! fetch of the slot.

use std::borrow::Cow;
use std::cmp::Reverse;

use wcontainers_arm64::way::{Kept, SLOT_BITS};
use wcontainers_arm64::{Arm64 as Translating, Way};
use wcontainers_processor_architecture::{
    MemoryDelta, MemorySnapshot, ProcessorArchitecture, Simulator,
};
use wcontainers_processor_architecture_arm64::{
    Arm64, ConditionFlags, DataAccess, Exception, InstructionFetch, PagePermission, Processor,
    User, ZERO_PROCESSOR,
};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};

const GUEST: u64 = 0x40_1000;
const SLOT: u16 = 3;
/// Where the model holds the translated words and the page x28 names.
const CODE: u64 = 0x7000_0000;
const FLAG_PAGE: u64 = 0x7100_0000;
const PAGE_BYTES: u64 = 4096;
/// statement.rs `look_load`: `ldr x23, [x28, #248]`.
const LOOK: u32 = 0xf940_7f97;

/// The three ways that write looks, and the slot table each one's exits branch into (way.rs `slot_table`:
/// `PROCESS_SLOTS` = 2^46, and in process with the window's slot above it unless displaced).
const WAYS: [(&str, Way, u64); 3] = [
    (
        "window",
        Way::InProcess {
            slot: SLOT,
            displaced: false,
            kept: Kept::USUAL,
        },
        (1 << 46) | (SLOT as u64) << SLOT_BITS << 2,
    ),
    (
        "displaced",
        Way::InProcess {
            slot: SLOT,
            displaced: true,
            kept: Kept::USUAL,
        },
        1 << 46,
    ),
    ("process", Way::Process, 1 << 46),
];

fn translated(code: &[u32], look_ahead: LookAhead, way: &Way) -> Vec<u32> {
    let request = NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Translating>(&bytes, GUEST, &request, way, &())
        .unwrap_or_else(|| panic!("{code:08x?} translates"));
    out.bytes()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect()
}

/// The words where a look starts: the flag's load, then `cbnz x23` (statement.rs `looks_at`, written again here).
fn looks(words: &[u32]) -> Vec<usize> {
    (0..words.len())
        .filter(|&i| {
            words[i] == LOOK
                && words
                    .get(i + 1)
                    .is_some_and(|&w| w & 0xff00_001f == 0xb500_0017)
        })
        .collect()
}

/// A model chip: each listed instruction's fixed bits, those that fix most bits first, and its first known behavior.
type Chip = Vec<(
    u32,
    u32,
    Option<<Arm64<User> as ProcessorArchitecture>::PreciseInstruction>,
)>;

fn chip() -> Chip {
    let mut chip: Chip = Arm64::<User>::list_instructions()
        .map(|instruction| {
            let fixed = instruction.to_fixed_bits();
            let first = Arm64::<User>::list_known_behaviors(instruction).next();
            (fixed.mask, fixed.value, first)
        })
        .collect();
    chip.sort_by_key(|(mask, ..)| Reverse(mask.count_ones()));
    chip
}

/// The memory a run starts from: the words, readable and executable, and the page x28 names, its flag word clear.
fn memory_of(words: &[u32]) -> Vec<MemoryDelta<'static, Arm64<User>>> {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let code_pages = (bytes.len() as u64).div_ceil(PAGE_BYTES) * PAGE_BYTES;
    vec![
        MemoryDelta::PermissionAssignment {
            addresses: CODE..CODE + code_pages,
            permission: PagePermission::Mapped {
                data_access: DataAccess::ReadOnly,
                instruction_fetch: InstructionFetch::Allowed,
            },
        },
        MemoryDelta::PermissionAssignment {
            addresses: FLAG_PAGE..FLAG_PAGE + PAGE_BYTES,
            permission: PagePermission::Mapped {
                data_access: DataAccess::ReadWrite,
                instruction_fetch: InstructionFetch::Forbidden,
            },
        },
        MemoryDelta::ValueAssignment {
            start: CODE,
            bytes: Cow::Owned(bytes),
        },
        MemoryDelta::ValueAssignment {
            start: FLAG_PAGE,
            bytes: Cow::Owned(vec![0; PAGE_BYTES as usize]),
        },
    ]
}

/// The flag word set, as the executor sets it when its interrupter is used.
fn set_flag(memory: &mut Vec<MemoryDelta<'static, Arm64<User>>>) {
    memory.push(MemoryDelta::ValueAssignment {
        start: FLAG_PAGE + 248,
        bytes: Cow::Owned(1u64.to_le_bytes().to_vec()),
    });
}

/// Runs the word at the program counter, as its first known behavior simulates it; the exception it raised, if any.
fn step(
    chip: &Chip,
    processor: &mut Processor<()>,
    memory: &mut Vec<MemoryDelta<'static, Arm64<User>>>,
) -> Option<Exception> {
    let at = processor.program_counter;
    let word = (CODE..CODE + PAGE_BYTES * 4)
        .contains(&at)
        .then(|| fetch(memory, at));
    let precise = match word {
        Some(word) => chip
            .iter()
            .find(|(mask, value, _)| word & mask == *value)
            .and_then(|(.., first)| *first)
            .unwrap_or_else(|| panic!("the model knows a behavior of {word:#010x} at {at:#x}")),
        // A fetch outside the words: a branch, which the model faults at its first instruction's fetch.
        None => chip
            .iter()
            .find(|(mask, value, _)| 0xd420_0000 & mask == *value)
            .and_then(|(.., first)| *first)
            .expect("brk"),
    };
    let mut changes: Vec<MemoryDelta<'_, Arm64<User>>> = Vec::new();
    let snapshot = MemorySnapshot {
        mutations: memory.as_slice(),
    };
    let Ok(after) = precise.simulate(processor, snapshot, &mut changes);
    *processor = after.processor;
    memory.extend(changes.into_iter().map(MemoryDelta::into_owned));
    processor.exception.take()
}

/// The word the memory holds at `at`: the last value written there.
fn fetch(memory: &[MemoryDelta<'static, Arm64<User>>], at: u64) -> u32 {
    let mut bytes = [0u8; 4];
    for delta in memory {
        if let MemoryDelta::ValueAssignment {
            start,
            bytes: value,
        } = delta
        {
            for (k, byte) in bytes.iter_mut().enumerate() {
                let address = at + k as u64;
                if (*start..*start + value.len() as u64).contains(&address) {
                    *byte = value[(address - start) as usize];
                }
            }
        }
    }
    u32::from_le_bytes(bytes)
}

/// One loop shape: the guest words, the look-ahead, what the guest registers start with so that it loops, and the
/// most guest instructions a turn begins.
struct Shape {
    name: &'static str,
    code: &'static [u32],
    look_ahead: LookAhead,
    x0: u64,
    flags: ConditionFlags,
    turn: u64,
}

const SHAPES: [Shape; 6] = [
    Shape {
        name: "b .",
        code: &[0x1400_0000],
        look_ahead: LookAhead::None,
        x0: 0,
        flags: ConditionFlags::empty(),
        turn: 1,
    },
    Shape {
        name: "cbnz x0, .",
        code: &[0xb500_0000],
        look_ahead: LookAhead::None,
        x0: 1,
        flags: ConditionFlags::empty(),
        turn: 1,
    },
    Shape {
        name: "tbz x0, #0, .",
        code: &[0x3600_0000],
        look_ahead: LookAhead::None,
        x0: 0,
        flags: ConditionFlags::empty(),
        turn: 1,
    },
    Shape {
        name: "b.ne .",
        code: &[0x5400_0001],
        look_ahead: LookAhead::None,
        x0: 0,
        flags: ConditionFlags::empty(),
        turn: 1,
    },
    Shape {
        name: "subs x0, x0, #1; b.ne .-4",
        code: &[0xf100_0400, 0x54ff_ffe1],
        look_ahead: LookAhead::Bounded(16),
        x0: 1 << 40,
        flags: ConditionFlags::empty(),
        turn: 2,
    },
    Shape {
        name: "bl .",
        code: &[0x9400_0000],
        look_ahead: LookAhead::Full,
        x0: 0,
        flags: ConditionFlags::empty(),
        turn: 1,
    },
];

/// The processor a run of the piece starts with: at its first word, x28 naming the flag's page.
fn start(shape: &Shape) -> Processor<()> {
    let mut processor = Processor {
        program_counter: CODE,
        condition_flags: shape.flags,
        ..ZERO_PROCESSOR
    };
    processor.general_purpose_registers[0] = shape.x0;
    processor.general_purpose_registers[28] = FLAG_PAGE;
    processor
}

/// How many words the model runs with the flag clear, and the most it may run once the flag is set before it leaves.
const CLEAR_STEPS: u64 = 400;
const LEAVE_STEPS: u64 = 64;

#[test]
fn every_loop_of_every_way_holds_one_look_and_leaves_there_once_the_flag_is_set() {
    let chip = chip();
    for (way_name, way, table) in WAYS {
        for shape in &SHAPES {
            let what = format!("{way_name} {}", shape.name);
            let words = translated(shape.code, shape.look_ahead, &way);
            // One look, at the piece's first word, where the loop's part starts.
            assert_eq!(looks(&words), vec![0], "{what}: {words:08x?}");
            // Flag clear: the words loop, passing the look again and again, and never leave.
            let mut processor = start(shape);
            let mut memory = memory_of(&words);
            let mut looked = 0;
            for _ in 0..CLEAR_STEPS {
                if processor.program_counter == CODE {
                    looked += 1;
                }
                let raised = step(&chip, &mut processor, &mut memory);
                assert_eq!(raised, None, "{what}: the loop runs with the flag clear");
                assert!(
                    (CODE..CODE + 4 * words.len() as u64).contains(&processor.program_counter),
                    "{what}: the loop stays in the piece"
                );
            }
            assert!(
                looked >= 20,
                "{what}: the loop passed its look {looked} times"
            );
            // Flag set at each point of a turn: the run leaves within the next turn, at the slot of the loop's own
            // guest address, having begun no guest instruction past that turn.
            for set_at in 0..40 {
                let mut processor = start(shape);
                let mut memory = memory_of(&words);
                for _ in 0..set_at {
                    assert_eq!(step(&chip, &mut processor, &mut memory), None);
                }
                let x0_at_set = processor.general_purpose_registers[0];
                set_flag(&mut memory);
                let mut left = None;
                for taken in 1..=LEAVE_STEPS {
                    if let Some(raised) = step(&chip, &mut processor, &mut memory) {
                        left = Some((taken, raised));
                        break;
                    }
                }
                let Some((_, raised)) = left else {
                    panic!("{what}: flag set after {set_at} words, still running");
                };
                let slot = table | GUEST << 2;
                assert!(
                    matches!(raised, Exception::InstructionAbort { address, .. } if address == slot),
                    "{what}: flag set after {set_at}: left with {raised:?}, not at the slot {slot:#x}"
                );
                assert_eq!(processor.general_purpose_registers[23], slot, "{what}");
                // The countdown subtracts once a turn: at most one more turn ran after the flag was set.
                if shape.turn == 2 {
                    let x0 = processor.general_purpose_registers[0];
                    assert!(
                        x0_at_set - x0 <= 1,
                        "{what}: {} turns after the flag",
                        x0_at_set - x0
                    );
                }
            }
        }
    }
}
