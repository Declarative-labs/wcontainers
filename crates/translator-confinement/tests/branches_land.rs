//! Where the branches the translator writes land, each stated from the Arm ARM's encodings and the documented layout,
//! or by running the words on a chip model that shares no code with the translator (the processor-architecture
//! crate's ARM64, written from Arm's pseudocode):
//!
//! - the test of a loop's aligned bases (carry.rs `test_aligned_bases`): each earlier base's `cbnz` lands past the last
//!   base's branch, and that `cbz` on the copy's look;
//! - a tail's test (carry.rs `Tail`): an access the form must have aligned, and an exclusive load through the stack
//!   pointer or another register, go to the Misaligned call exactly when the address is not aligned;
//! - an exclusive store's branches (carry.rs `exclusive`): a pair stored after its load succeeds, with status 0;
//! - each exit (`HostCode::exits`): the word a loader links, and the offset field it rewrites;
//! - the words a loader fills (carry.rs `link_words`) and a jump table's (carry.rs `known_jump`).

use std::borrow::Cow;
use std::cmp::Reverse;

use wcontainers_arm64::carry::link_words;
use wcontainers_arm64::mirror::{
    LAST_TARGET_BRANCH, LAST_TARGET_CALL, LAST_TARGET_MISSED, LAST_TARGET_TEST, SLOT_MOVES,
};
use wcontainers_arm64::way::{Kept, SLOT_BITS};
use wcontainers_arm64::{Arm64 as Translating, Way};
use wcontainers_guest_cpu::position::{Fixup, Held, Relocated, Span};
use wcontainers_processor_architecture::{
    MemoryDelta, MemorySnapshot, ProcessorArchitecture, Simulator,
};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, Exception, InstructionFetch, PagePermission, Processor, User, ZERO_PROCESSOR,
};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};

const GUEST: u64 = 0x40_1000;
const SLOT: u16 = 3;
/// Where the model holds the translated words and the page x28 names.
const CODE: u64 = 0x7000_0000;
const PAGE_X28: u64 = 0x7100_0000;
const PAGE_BYTES: u64 = 4096;
/// A page of guest data, at this guest address.
const DATA: u64 = 0x3000;
/// statement.rs `look_load`: `ldr x23, [x28, #248]`.
const LOOK: u32 = 0xf940_7f97;
/// The window of slot 3 (way.rs `SLOT_BITS`).
const WINDOW: u64 = (SLOT as u64) << SLOT_BITS;
/// The floor's entries (way.rs `PROCESS_ENTRIES`, `IN_PROCESS_ENTRIES`, `PROCESS_ENTRY_BYTES`) and the Misaligned
/// call's code (guest-cpu `InsideCall`: Exit, Answer, FloatBefore, FloatAfter, Trap, Misaligned).
const PROCESS_ENTRIES: u64 = (1 << 45) + 16;
const IN_PROCESS_ENTRIES: u64 = (1 << 45) + (1 << 32) + 16;
const MISALIGNED: u64 = 5;

const WINDOW_WAY: Way = Way::InProcess {
    slot: SLOT,
    displaced: false,
    kept: Kept::USUAL,
};
const DISPLACED_WAY: Way = Way::InProcess {
    slot: SLOT,
    displaced: true,
    kept: Kept::USUAL,
};

/// The slot table each way's exits branch into (way.rs `slot_table`: 2^46, with the window's slot above it in process
/// unless displaced), and where a guest address is in memory (its window's in process).
fn table(way: &Way) -> u64 {
    match way {
        Way::InProcess {
            displaced: false, ..
        } => (1 << 46) | WINDOW << 2,
        _ => 1 << 46,
    }
}

fn host(way: &Way, guest: u64) -> u64 {
    match way {
        Way::InProcess { .. } => WINDOW + guest,
        _ => guest,
    }
}

fn entry(way: &Way, call: u64) -> u64 {
    match way {
        Way::InProcess { .. } => IN_PROCESS_ENTRIES + 16 * call,
        _ => PROCESS_ENTRIES + 16 * call,
    }
}

struct Translated {
    words: Vec<u32>,
    exits: Vec<wcontainers_guest_cpu::position::DirectExit>,
    tables: Vec<wcontainers_guest_cpu::BranchTable>,
    spans: Vec<wcontainers_guest_cpu::position::Span>,
}

fn translated(code: &[u32], look_ahead: LookAhead, way: &Way) -> Translated {
    let request = NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Translating>(&bytes, GUEST, &request, way, &())
        .unwrap_or_else(|| panic!("{code:08x?} translates"));
    Translated {
        words: out
            .bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect(),
        exits: out.code().exits.clone(),
        tables: out.code().tables.clone(),
        spans: out.code().spans.clone(),
    }
}

/// The word index a branch at word `at` lands on (Arm ARM: `b`, `b.cond`, `cbz`, `cbnz`, `tbz`, `tbnz`), if it is one.
fn lands(words: &[u32], at: usize) -> Option<i64> {
    let w = words[at];
    let signed = |field: u32, bits: u32| i64::from(((field << (32 - bits)) as i32) >> (32 - bits));
    let by = match w {
        w if w & 0x7c00_0000 == 0x1400_0000 => signed(w & 0x03ff_ffff, 26),
        w if w & 0xff00_0010 == 0x5400_0000 || w & 0x7e00_0000 == 0x3400_0000 => {
            signed(w >> 5 & 0x7_ffff, 19)
        }
        w if w & 0x7e00_0000 == 0x3600_0000 => signed(w >> 5 & 0x3fff, 14),
        _ => return None,
    };
    Some(at as i64 + by)
}

/// `and x<rd>, x<rn>, #(2^ones - 1)` (Arm ARM, AND immediate: N 1, immr 0, imms ones - 1).
fn and_low(rd: u32, rn: u32, ones: u32) -> u32 {
    0x9240_0000 | (ones - 1) << 10 | rn << 5 | rd
}

/// `cbz` (`nonzero` false) or `cbnz x<rt>` by `words` words.
fn compare_branch(nonzero: bool, rt: u32, words: i64) -> u32 {
    0xb400_0000 | u32::from(nonzero) << 24 | ((words as u32) & 0x7_ffff) << 5 | rt
}

/// `ldr x<rt>, [x<rn>, x0, lsl #3]` (Arm ARM, LDR register: option 011, S 1).
fn load_indexed(rt: u32, rn: u32) -> u32 {
    0xf860_7800 | rn << 5 | rt
}

/// The test before a loop whose bases are each found aligned to 8 by one test (carry.rs `test_aligned_bases`): after
/// the loop's look, `and x23, xB, #7` for each base in the order of the loop's loads, each but the last followed by
/// `cbnz x23` to the word after the last base's branch (the loop as made without the test), the last by `cbz x23`,
/// taken when every base is aligned, to the copy of the loop, which starts with its own look. A base the loop's way
/// withholds is named through a stand-in and is not tested: in a loop that names every register, so that its part
/// stands in for u and the base, a load through x15 (u, way.rs `Kept::USUAL`) leaves only x1's test.
#[test]
fn each_base_s_test_lands_past_the_last_and_the_last_on_the_copy_s_look() {
    // ldr x<k+10>, [x<base>, x0, lsl #3] for each base, then `adds`, then subs x0, x0, #1; b.ne the first load.
    let looped = |bases: &[u32], adds: &[u32]| {
        let mut code: Vec<u32> = (bases.iter().enumerate())
            .map(|(k, &b)| load_indexed(10 + k as u32, b))
            .collect();
        code.extend(adds.iter().map(|&r| 0x9100_0400 | (r << 5) | r));
        code.push(0xf100_0400);
        let back = -(code.len() as i64);
        code.push(0x5400_0001 | ((back as u32) & 0x7_ffff) << 5);
        code
    };
    let mut cases = Vec::new();
    for way in [WINDOW_WAY, Way::Process] {
        for bases in [vec![1u32, 2], vec![1, 2, 5]] {
            cases.push((way, looped(&bases, &[]), bases));
        }
    }
    let others: Vec<u32> = (2..31)
        .filter(|r| ![10, 11, 15, 18, 23, 28].contains(r))
        .collect();
    cases.push((WINDOW_WAY, looped(&[15, 1], &others), vec![1]));
    for (way, code, tested) in cases {
        let t = translated(&code, LookAhead::Full, &way);
        let what = format!("{way:?} tested {tested:?}: {:08x?}", t.words);
        let words = &t.words;
        // The loop's look, then the test.
        assert_eq!(words[0], LOOK, "{what}");
        let n = tested.len();
        let after = 2 + 2 * n;
        for (k, &b) in tested.iter().enumerate() {
            let at = 2 + 2 * k;
            assert_eq!(words[at], and_low(23, b, 3), "{what}: base {k}'s test");
            if k + 1 < n {
                let by = (after - (at + 1)) as i64;
                assert_eq!(
                    words[at + 1],
                    compare_branch(true, 23, by),
                    "{what}: base {k}"
                );
                assert_eq!(lands(words, at + 1), Some(after as i64), "{what}: base {k}");
            } else {
                assert_eq!(words[at + 1] & 0xff00_001f, 0xb400_0017, "{what}: cbz x23");
                let copy = lands(words, at + 1).expect("a branch") as usize;
                assert!(copy > after, "{what}: the copy is after the loop");
                assert_eq!(words[copy], LOOK, "{what}: the copy starts with its look");
                assert_eq!(
                    words[copy + 1] & 0xff00_001f,
                    0xb500_0017,
                    "{what}: cbnz x23"
                );
            }
        }
    }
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

fn page(
    at: u64,
    data_access: DataAccess,
    fetch: InstructionFetch,
    bytes: Vec<u8>,
) -> [MemoryDelta<'static, Arm64<User>>; 2] {
    [
        MemoryDelta::PermissionAssignment {
            addresses: at..at + (bytes.len() as u64).div_ceil(PAGE_BYTES) * PAGE_BYTES,
            permission: PagePermission::Mapped {
                data_access,
                instruction_fetch: fetch,
            },
        },
        MemoryDelta::ValueAssignment {
            start: at,
            bytes: Cow::Owned(bytes),
        },
    ]
}

/// The bytes the memory holds at `at`: the last value written to each.
fn bytes_at<const N: usize>(memory: &[MemoryDelta<'static, Arm64<User>>], at: u64) -> [u8; N] {
    let mut bytes = [0u8; N];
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
    bytes
}

/// Where a run of a piece ended: the address of the fetch that faulted (an exit's slot or a floor entry, neither
/// mapped here), the processor and the memory then.
struct Ran {
    left_at: u64,
    processor: Processor<()>,
    memory: Vec<MemoryDelta<'static, Arm64<User>>>,
}

/// Runs `words` from their first on the model, x28 naming a page of its own and the guest's data page mapped at its
/// host address, from the registers `x` and stack pointer `sp`, to the first fetch that faults.
fn run(way: &Way, words: &[u32], x: [u64; 31], sp: u64, data: [u8; 64]) -> Ran {
    let chip = chip();
    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut data_page = vec![0u8; PAGE_BYTES as usize];
    data_page[..64].copy_from_slice(&data);
    let mut memory: Vec<MemoryDelta<'static, Arm64<User>>> = Vec::new();
    memory.extend(page(
        CODE,
        DataAccess::ReadOnly,
        InstructionFetch::Allowed,
        code,
    ));
    memory.extend(page(
        PAGE_X28,
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        vec![0; PAGE_BYTES as usize],
    ));
    memory.extend(page(
        host(way, DATA),
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        data_page,
    ));
    let mut processor = Processor {
        program_counter: CODE,
        stack_pointer: sp,
        ..ZERO_PROCESSOR
    };
    processor.general_purpose_registers = x;
    processor.general_purpose_registers[28] = PAGE_X28;
    if matches!(way, Way::InProcess { .. }) {
        processor.general_purpose_registers[24] = WINDOW;
    }
    let end = CODE + 4 * words.len() as u64;
    for _ in 0..10_000 {
        let at = processor.program_counter;
        let word = if (CODE..end).contains(&at) {
            u32::from_le_bytes(bytes_at::<4>(&memory, at))
        } else {
            // A fetch outside the words, which the model faults at its first instruction's fetch.
            0xd420_0000
        };
        let precise = chip
            .iter()
            .find(|(mask, value, _)| word & mask == *value)
            .and_then(|(.., first)| *first)
            .unwrap_or_else(|| panic!("the model knows a behavior of {word:#010x} at {at:#x}"));
        let mut changes: Vec<MemoryDelta<'_, Arm64<User>>> = Vec::new();
        let snapshot = MemorySnapshot {
            mutations: memory.as_slice(),
        };
        let Ok(after) = precise.simulate(&processor, snapshot, &mut changes);
        processor = after.processor;
        memory.extend(changes.into_iter().map(MemoryDelta::into_owned));
        match processor.exception.take() {
            None => {}
            Some(Exception::InstructionAbort { address, .. }) => {
                return Ran {
                    left_at: address,
                    processor,
                    memory,
                };
            }
            Some(other) => panic!("{word:#010x} at {at:#x} raised {other:?}"),
        }
    }
    panic!("the piece leaves within 10000 words");
}

/// A load the form must have aligned, and an exclusive load, through x1 or the stack pointer: aligned, the run loads
/// the doubleword and leaves to the next guest instruction's slot; one word off, it leaves at the floor's Misaligned
/// entry with nothing loaded (carry.rs `access`, `exclusive`; Arm ARM: LDAR, LDXR fault on an unaligned address).
#[test]
fn an_access_that_must_be_aligned_goes_to_the_misaligned_call_exactly_when_it_is_not() {
    const LDAR_X1: u32 = 0xc8df_fc20; // ldar x0, [x1]
    const LDXR_X1: u32 = 0xc85f_7c20; // ldxr x0, [x1]
    const LDXR_SP: u32 = 0xc85f_7fe0; // ldxr x0, [sp]
    let mut data = [0u8; 64];
    for (k, b) in data.iter_mut().enumerate() {
        *b = 0x40 + k as u8;
    }
    let value = |offset: usize| u64::from_le_bytes(data[offset..offset + 8].try_into().expect("8"));
    for way in [WINDOW_WAY, DISPLACED_WAY, Way::Process] {
        for (name, word, through_sp) in [
            ("ldar x0, [x1]", LDAR_X1, false),
            ("ldxr x0, [x1]", LDXR_X1, false),
            ("ldxr x0, [sp]", LDXR_SP, true),
        ] {
            let t = translated(&[word], LookAhead::None, &way);
            // The stack pointer is the guest's own when displaced or in the process way, else its host address.
            let stack = |guest: u64| match way {
                Way::InProcess {
                    displaced: false, ..
                } => host(&way, guest),
                _ => guest,
            };
            for (offset, aligned) in [(16usize, true), (8, !through_sp), (20, false)] {
                let mut x = [0u64; 31];
                x[0] = 0x1111;
                x[1] = DATA + offset as u64;
                let ran = run(&way, &t.words, x, stack(DATA + offset as u64), data);
                let what = format!("{way:?} {name} at {offset}: {:08x?}", t.words);
                if aligned {
                    assert_eq!(ran.left_at, table(&way) | (GUEST + 4) << 2, "{what}");
                    assert_eq!(
                        ran.processor.general_purpose_registers[0],
                        value(offset),
                        "{what}"
                    );
                } else {
                    assert_eq!(ran.left_at, entry(&way, MISALIGNED), "{what}");
                    assert_eq!(ran.processor.general_purpose_registers[0], 0x1111, "{what}");
                }
            }
        }
    }
}

/// An exclusive pair loaded, then stored with `stxp w4, ..., [x1]`, from the doublewords 0xaaaa..01 and 0xbbbb..02 at
/// x1 (Arm ARM, LDXP and STXP; memory.rs, the loads' meanings: rt the first element, then rt2 the second, so one
/// register named twice gets the second; a 32-bit pair splits the first doubleword), and no load pair it writes names
/// one register twice. The store succeeds, status 0, and
/// writes its pair; after `str x7, [x1, #8]` between them the pair no longer holds what was loaded and the store writes
/// nothing, status 1 (carry.rs `exclusive`). Every general register the way leaves the guest but x2, x3 and x4 keeps its
/// value (the registers the sequence borrows are given back).
#[test]
fn a_pair_stored_after_its_load_is_written_with_status_0_and_not_once_changed() {
    const STXP: u32 = 0xc824_1825; // stxp w4, x5, x6, [x1]
    const STR_X7: u32 = 0xf900_0427; // str x7, [x1, #8]
    let (low, high) = (0xaaaa_0000_0000_0001u64, 0xbbbb_0000_0000_0002u64);
    let mut data = [0u8; 64];
    data[..8].copy_from_slice(&low.to_le_bytes());
    data[8..16].copy_from_slice(&high.to_le_bytes());
    let mut x = [0u64; 31];
    for (k, r) in x.iter_mut().enumerate() {
        *r = 0x1000_0000 * k as u64 + 0x11;
    }
    x[1] = DATA;
    x[5] = 0x5555_0000_0000_0005;
    x[6] = 0x6666_0000_0000_0006;
    x[7] = 0x7777_0000_0000_0007;
    // Name, words, x2 and x3 after, status, the two doublewords after; the guest's x15 and x24 are 0 in process (their
    // words of the page are clear).
    type Case = (&'static str, Vec<u32>, (u64, u64), u64, (u64, u64));
    let cases: Vec<(Case, bool)> = vec![
        (
            (
                "ldxp x2, x3",
                vec![0xc87f_0c22, STXP],
                (low, high),
                0,
                (x[5], x[6]),
            ),
            false,
        ),
        (
            (
                "changed",
                vec![0xc87f_0c22, STR_X7, STXP],
                (low, high),
                1,
                (low, x[7]),
            ),
            false,
        ),
        (
            (
                "ldxp w2, w3; stxp w4, w5, w6",
                vec![0x887f_0c22, 0x8824_1825],
                (low & 0xffff_ffff, low >> 32),
                0,
                ((x[6] & 0xffff_ffff) << 32 | x[5] & 0xffff_ffff, high),
            ),
            false,
        ),
        (
            (
                "ldxp x2, x2",
                vec![0xc87f_0822, STXP],
                (high, x[3]),
                0,
                (x[5], x[6]),
            ),
            false,
        ),
        (
            (
                "ldxp xzr, xzr",
                vec![0xc87f_7c3f, STXP],
                (x[2], x[3]),
                0,
                (x[5], x[6]),
            ),
            false,
        ),
        (
            (
                "ldxp xzr, x3",
                vec![0xc87f_0c3f, STXP],
                (x[2], high),
                0,
                (x[5], x[6]),
            ),
            false,
        ),
        (
            (
                "stxp w4, x15, x24",
                vec![0xc87f_0c22, 0xc824_602f],
                (low, high),
                0,
                (0, 0),
            ),
            true,
        ),
    ];
    for way in [WINDOW_WAY, DISPLACED_WAY, Way::Process] {
        let in_process = matches!(way, Way::InProcess { .. });
        for ((name, code, (x2, x3), status, (first, second)), withheld_only) in &cases {
            if *withheld_only && !in_process {
                continue;
            }
            let t = translated(code, LookAhead::Bounded(3), &way);
            let what = format!("{way:?} {name}: {:08x?}", t.words);
            // Arm ARM, LDP: a load pair naming one register twice is CONSTRAINED UNPREDICTABLE, so none is written.
            for &w in &t.words {
                let pair = w >> 27 & 0b111 == 0b101 && w >> 25 & 1 == 0 && w >> 22 & 1 == 1;
                assert!(!pair || w & 0x1f != w >> 10 & 0x1f, "{what}: {w:#010x}");
            }
            let ran = run(&way, &t.words, x, host(&way, DATA + 0x800), data);
            let r = ran.processor.general_purpose_registers;
            let next = GUEST + 4 * code.len() as u64;
            assert_eq!(ran.left_at, table(&way) | next << 2, "{what}");
            assert_eq!((r[2], r[3]), (*x2, *x3), "{what}");
            assert_eq!(r[4], *status, "{what}: status");
            let at =
                |offset| u64::from_le_bytes(bytes_at::<8>(&ran.memory, host(&way, DATA + offset)));
            assert_eq!((at(0), at(8)), (*first, *second), "{what}");
            let kept: &[usize] = if in_process {
                &[2, 3, 4, 15, 18, 23, 24, 28]
            } else {
                &[2, 3, 4, 18, 23, 28]
            };
            for k in (0..31).filter(|k| !kept.contains(k)) {
                assert_eq!(r[k], x[k], "{what}: x{k}");
            }
        }
    }
}

/// The offset field of a branch the loader rewrites (Arm ARM): imm26 of `b`, imm19 of `b.cond`, `cbz` and `cbnz`,
/// imm14 of `tbz` and `tbnz`.
fn offset_field(word: u32) -> Option<u32> {
    match word {
        w if w & 0xfc00_0000 == 0x1400_0000 => Some(0x03ff_ffff),
        w if w & 0xff00_0010 == 0x5400_0000 || w & 0x7e00_0000 == 0x3400_0000 => Some(0x00ff_ffe0),
        w if w & 0x7e00_0000 == 0x3600_0000 => Some(0x0007_ffe0),
        _ => None,
    }
}

/// Every exit a piece hands the loader (`HostCode::exits`) names the word the loader links: an exit with no field to
/// rewrite starts at the `movz x23` that begins building its target's slot, which `movk x23` twice and `br x23` follow
/// (carry.rs `exit`; its settling and its leaving the piece before it, which only linking within the piece skips); an
/// exit with a field is the branch itself, and the field is that branch's offset field.
#[test]
fn every_exit_names_the_word_a_loader_links_and_its_branch_s_field() {
    let named: Vec<u32> = (4..31).filter(|r| ![18, 23, 28].contains(r)).collect();
    let mut behind = vec![0xb400_0002 | ((1 + named.len() as u32) << 5)];
    behind.extend(named.iter().map(|&r| 0x9100_0400 | (r << 5) | r));
    let counted = [
        0xf100_0400,
        0x5400_0060,
        0x9100_0421,
        0x17ff_fffd,
        0x9100_0442,
    ];
    behind.extend(counted);
    let pieces: Vec<(&str, Vec<u32>, LookAhead)> = vec![
        ("cbz", vec![0xb400_0040], LookAhead::None),
        ("cbnz", vec![0xb500_0040], LookAhead::None),
        ("tbz", vec![0x3600_0040], LookAhead::None),
        ("tbnz", vec![0x3700_0040], LookAhead::None),
        ("b.eq", vec![0x5400_0040], LookAhead::None),
        ("b", vec![0x1400_0040], LookAhead::None),
        ("bl", vec![0x9400_0040], LookAhead::None),
        ("add", vec![0x9100_0400], LookAhead::None),
        (
            "countdown",
            vec![0xf100_0400, 0x54ff_ffe1],
            LookAhead::Bounded(16),
        ),
        ("left forward", counted.to_vec(), LookAhead::Full),
        ("behind", behind, LookAhead::Full),
        ("two loops", TWO_LOOPS.to_vec(), LookAhead::Full),
        ("two loops behind", two_loops_behind(), LookAhead::Full),
        (
            "two loops behind, bounded",
            two_loops_behind(),
            LookAhead::Bounded(64),
        ),
        ("moved loop", moved_loop(), LookAhead::Full),
    ];
    for way in [WINDOW_WAY, DISPLACED_WAY, Way::Process] {
        for (name, code, look_ahead) in &pieces {
            let t = translated(code, *look_ahead, &way);
            let what = format!("{way:?} {name}: {:08x?}", t.words);
            assert!(!t.exits.is_empty(), "{what}: leaves through an exit");
            exit_words_are_whole(&what, &t.words);
            for e in &t.exits {
                let at = e.start as usize / 4;
                let w = &t.words;
                match e.retarget {
                    None => {
                        let slot = table(&way) | e.target << 2;
                        let imm = |k: u32| (slot >> (16 * k) & 0xffff) as u32;
                        let moves = [
                            0xd280_0017 | imm(0) << 5,
                            0xf2a0_0017 | imm(1) << 5,
                            0xf2c0_0017 | imm(2) << 5,
                            0xd61f_02e0,
                        ];
                        assert_eq!(w[at..at + 4], moves, "{what}: exit {e:?}");
                    }
                    Some(field) => {
                        assert_eq!(Some(field), offset_field(w[at]), "{what}: exit {e:?}");
                    }
                }
            }
        }
    }
}

/// The words a loader fills (carry.rs `link_words`; mirror.rs, a return's last target): a direct branch with no offset
/// and its imm26; the slot's jump `br x23`; an empty slot's `udf #0`; each slot move `movk x23, #0, lsl #16k` and its
/// imm16; the last target's first move `movz x23, #0` and its imm16; the test once the last target is made, `cbnz
/// x23` from its word to the jump past the call; and the direct branch from its word to that jump too.
#[test]
fn the_words_a_loader_fills_are_the_arm_encodings_of_the_documented_layout() {
    let l = link_words();
    assert_eq!(l.branch, (0x1400_0000, 0x03ff_ffff));
    assert_eq!(l.jump, 0xd61f_02e0);
    assert_eq!(l.empty, 0);
    assert_eq!(SLOT_MOVES, 3);
    for (k, &(word, field)) in l.moves.iter().enumerate() {
        assert_eq!(
            (word, field),
            (0xf280_0017 | (k as u32) << 21, 0x001f_ffe0),
            "move {k}"
        );
    }
    assert_eq!(l.last_target_first, (0xd280_0017, 0x001f_ffe0));
    assert_eq!(
        (
            LAST_TARGET_TEST,
            LAST_TARGET_BRANCH,
            LAST_TARGET_CALL,
            LAST_TARGET_MISSED
        ),
        (4, 5, 6, 7)
    );
    // cbnz x23 by 3 words, b by 2 words.
    assert_eq!(l.last_target_test, 0xb500_0077);
    assert_eq!(l.last_target_branch, 0x1400_0002);
    // In a return's piece, before linking: the test goes to the call, the branch to the jump past it.
    let t = translated(&[0xd65f_03c0], LookAhead::None, &WINDOW_WAY);
    let first = (t.words.iter())
        .position(|&w| w & 0xffe0_001f == 0xd280_0017)
        .expect("the last target's first move");
    assert_eq!(
        lands(&t.words, first + LAST_TARGET_TEST),
        Some((first + LAST_TARGET_CALL) as i64)
    );
    assert_eq!(
        lands(&t.words, first + LAST_TARGET_BRANCH),
        Some((first + LAST_TARGET_MISSED) as i64)
    );
}

/// A jump through a table of known targets (`adr x1, base; ldrb w2, [x3]; add x4, x1, x2, lsl #2; br x4`, carry.rs
/// `known_jump`): the `adr x23` lands on the table's first word, which the branch table names; each of its 256 entries
/// is `b` to the word after the table, where the jump through the target's slot starts, and the field the loader
/// rewrites is imm26. Run with the byte 7, the piece leaves at the slot of `base + 7 * 4`.
#[test]
fn a_jump_table_s_words_land_where_its_layout_says() {
    let code = [0x1000_0801, 0x3940_0062, 0x8b02_0824, 0xd61f_0080];
    let base = GUEST + 0x100;
    for way in [WINDOW_WAY, Way::Process] {
        let t = translated(&code, LookAhead::Bounded(4), &way);
        let what = format!("{way:?}: {:08x?}", t.words);
        let [jumps] = t.tables[..] else {
            panic!("{what}: one table");
        };
        assert_eq!(
            (jumps.base, jumps.entries, jumps.shift),
            (base, 256, 2),
            "{what}"
        );
        assert_eq!(jumps.retarget, 0x03ff_ffff, "{what}");
        let start = jumps.start as usize / 4;
        // adr x23 (Arm ARM: op 0, immlo, 10000, immhi, Rd 23) three words before the table: add, br, then the table.
        let adr = t.words[start - 3];
        assert_eq!(adr & 0x9f00_001f, 0x1000_0017, "{what}");
        let by = i64::from(((adr >> 5 & 0x7_ffff) << 2 | (adr >> 29 & 3)) as i32) << 43 >> 43;
        assert_eq!((start - 3) as i64 * 4 + by, start as i64 * 4, "{what}: adr");
        for k in 0..256 {
            assert_eq!(
                lands(&t.words, start + k),
                Some((start + 256) as i64),
                "{what}: entry {k}"
            );
        }
        let mut x = [0u64; 31];
        x[3] = DATA;
        let mut data = [0u8; 64];
        data[0] = 7;
        let ran = run(&way, &t.words, x, host(&way, DATA + 0x800), data);
        assert_eq!(ran.left_at, table(&way) | (base + 7 * 4) << 2, "{what}");
    }
}

/// The same jump behind `add x15, x15, #1; add x24, x24, #1`: the piece names u's and the base's registers, so it keeps
/// them in others (way.rs `for_piece`), and a table's branches, exits that would leave without giving them back, are not
/// written (carry.rs `known_jump`): the piece has no branch table, and run with the byte 7 it still leaves at the slot
/// of `base + 7 * 4`.
#[test]
fn a_piece_that_keeps_u_and_the_base_elsewhere_writes_no_jump_table() {
    let code = [
        0x9100_05ef, // add x15, x15, #1
        0x9100_0718, // add x24, x24, #1
        0x1000_0801, // adr x1, .+0x100
        0x3940_0062, // ldrb w2, [x3]
        0x8b02_0824, // add x4, x1, x2, lsl #2
        0xd61f_0080, // br x4
    ];
    let base = GUEST + 8 + 0x100;
    let t = translated(&code, LookAhead::Bounded(6), &WINDOW_WAY);
    let what = format!("{:08x?}", t.words);
    assert_eq!(t.tables, [], "{what}");
    let mut x = [0u64; 31];
    x[3] = DATA;
    let mut data = [0u8; 64];
    data[0] = 7;
    let ran = run(
        &WINDOW_WAY,
        &t.words,
        x,
        host(&WINDOW_WAY, DATA + 0x800),
        data,
    );
    assert_eq!(
        ran.left_at,
        table(&WINDOW_WAY) | (base + 7 * 4) << 2,
        "{what}"
    );
}

/// The jump table's rule (carry.rs `known_targets`): `br xN` where xN was last written by `add xN, xB, xE` (shifted
/// left or extended), xB a constant guest address, and xE, no other register, last written by a one-byte load into xE
/// itself, with nothing after the add writing xE; the table's index is signed only where the add sign-extends from the
/// byte's own bits. Each case below breaks one part of the rule, or names the extension, and states whether a table is
/// made and, where it is, whether its index is signed (window way, so x15 is withheld).
#[test]
fn a_jump_table_is_made_exactly_for_the_shape_its_rule_names() {
    const ADR: u32 = 0x1000_0801; // adr x1, .+0x100
    const LDRB: u32 = 0x3940_0062; // ldrb w2, [x3]
    const ADD: u32 = 0x8b02_0824; // add x4, x1, x2, lsl #2
    const BR: u32 = 0xd61f_0080; // br x4
    let cases: [(&str, &[u32], Option<bool>); 12] = [
        ("the rule's shape", &[ADR, LDRB, ADD, BR], Some(false)),
        ("sxtb", &[ADR, LDRB, 0x8b22_8824, BR], Some(true)),
        ("sxth", &[ADR, LDRB, 0x8b22_a824, BR], Some(false)),
        ("uxtb", &[ADR, LDRB, 0x8b22_0824, BR], Some(false)),
        (
            "index is the target",
            &[ADR, 0x3940_0064, 0x8b04_0824, BR],
            None,
        ),
        (
            "target withheld",
            &[ADR, LDRB, 0x8b02_082f, 0xd61f_01e0],
            None,
        ),
        ("index withheld", &[ADR, 0x3940_006f, 0x8b0f_0824, BR], None),
        (
            "index written after the add",
            &[ADR, LDRB, ADD, 0x9100_0442, BR],
            None,
        ),
        (
            "index written back by its load",
            &[ADR, 0x3840_1442, ADD, BR],
            None,
        ),
        (
            "index written back by a load into another",
            &[ADR, 0x3840_1445, ADD, BR],
            None,
        ),
        ("a half-word load", &[ADR, 0x7940_0062, ADD, BR], None),
        ("no add", &[ADR, LDRB, BR], None),
    ];
    for (name, code, signed) in cases {
        let t = translated(code, LookAhead::Bounded(8), &WINDOW_WAY);
        let what = format!("{name}: {:08x?}", t.words);
        assert_eq!(t.tables.first().map(|j| j.signed), signed, "{what}");
    }
}

/// looks_run.rs `TWO_LOOPS`: a loop whose part P most likely goes on to the inner loop Q, so Q's event is counted ahead
/// by P's add and P's branch back to T, linked within the piece, settles the count first.
const TWO_LOOPS: [u32; 9] = [
    0x9100_0421,
    0x9100_0463,
    0x9100_0484,
    0x9100_04c6,
    0xf100_0400,
    0x54ff_ff60,
    0xf100_04a5,
    0x54ff_ffa1,
    0x9100_0442,
];

/// [`TWO_LOOPS`] behind `cbz x2` and an add of each register from x7 up but x18, x23 and x28, so that the loops are parts
/// of another way, which keeps u and the base elsewhere and gives them back when it leaves (carry.rs `leave_words`).
fn two_loops_behind() -> Vec<u32> {
    let named: Vec<u32> = (7..31).filter(|r| ![18, 23, 28].contains(r)).collect();
    let mut code = vec![0xb400_0002 | ((1 + named.len() as u32) << 5)];
    code.extend(named.iter().map(|&r| 0x9100_0400 | (r << 5) | r));
    code.extend(TWO_LOOPS);
    code
}

/// Whether `word` stores to the words after the page that keep u's and the base's guest values (way.rs
/// `IN_PROCESS_WITHHELD_AT`, x28 + 128 to 152): `str xN, [x28, #imm]` with imm 128 to 152.
fn stores_kept(word: u32) -> bool {
    word & 0xffc0_03e0 == 0xf900_0380 && (16..20).contains(&(word >> 10 & 0xfff))
}

/// An exit's words are written whole where linking within the piece does not replace them (carry.rs `exit`,
/// `leave_words`; `HostCode::for_within`, which links past the exit's settling but before its leaving): each `movz x23`
/// that starts a target's address is followed by its `movk x23, lsl #16` and `movk x23, lsl #32`, and a branch never
/// directly follows a store of u's or the base's guest value (linking within lands on the store, not past it).
fn exit_words_are_whole(what: &str, words: &[u32]) {
    for (k, &w) in words.iter().enumerate() {
        if w & 0xffe0_001f == 0xd280_0017 {
            assert_eq!(
                words[k + 1] & 0xffe0_001f,
                0xf2a0_0017,
                "{what}: word {k}'s movk lsl 16"
            );
            assert_eq!(
                words[k + 2] & 0xffe0_001f,
                0xf2c0_0017,
                "{what}: word {k}'s movk lsl 32"
            );
        }
        if stores_kept(w) {
            assert!(
                lands(words, k + 1).is_none(),
                "{what}: a branch after word {k}, {w:#010x}"
            );
        }
    }
}

/// looks_run.rs `moved_loop`: a loop whose part keeps u and the base elsewhere, so its branch back, linked within the
/// piece, skips the words that give them back.
fn moved_loop() -> Vec<u32> {
    let named: Vec<u32> = (4..31).filter(|r| ![18, 23, 28].contains(r)).collect();
    let mut code = vec![0xf100_0442];
    code.extend(named.iter().map(|&r| 0x9100_0400 | (r << 5) | r));
    let back = -(code.len() as i64);
    code.push(0x5400_0001 | ((back as u32) & 0x7_ffff) << 5);
    code.push(0x9100_0400);
    code
}

/// Whether `word` is a load or store (Arm ARM: op0 x1x0) whose base register is x28, the register page.
fn uses_the_page(word: u32) -> bool {
    word >> 25 & 0b101 == 0b100 && word >> 5 & 0x1f == 28
}

/// The piece of looks_run.rs `a_branch_into_a_loop_of_another_way_runs_as_the_guest_code`: parts that name every
/// register but x1, x2, x3, x18, x23 and x28 stand in for u and the base, and the loop `add x24, x24, #1; ldrb w3, [x1],
/// #1; subs x0, x0, #1; b.ne` is written for a way of its own (way.rs `for_parts`, which takes the piece's loops), one
/// that keeps the base where the loop names nothing: no word of its turn, from its look to its branch back, but the
/// look reads or writes the register page.
#[test]
fn a_loop_whose_piece_stands_in_is_written_for_a_way_of_its_own() {
    let named: Vec<u32> = (4..31).filter(|r| ![18, 23, 28].contains(r)).collect();
    let mut code = vec![0xb400_0002 | ((1 + named.len() as u32) << 5)];
    code.extend(named.iter().map(|&r| 0x9100_0400 | (r << 5) | r));
    code.extend([0x9100_0718, 0x3840_1423, 0xf100_0400, 0x54ff_ffa1]);
    for look_ahead in [LookAhead::Bounded(64), LookAhead::Full] {
        let t = translated(&code, look_ahead, &WINDOW_WAY);
        let words = &t.words;
        let what = format!("{look_ahead:?}: {words:08x?}");
        // The loop's branch back: a `b.ne` that lands on a look.
        let (look, back) = (0..words.len())
            .filter(|&k| words[k] & 0xff00_001f == 0x5400_0001)
            .find_map(|k| {
                let j = lands(words, k)? as usize;
                (words[j] == LOOK).then_some((j, k))
            })
            .unwrap_or_else(|| panic!("{what}: a b.ne back to a look"));
        for (k, &w) in words.iter().enumerate().take(back).skip(look + 2) {
            assert!(
                !uses_the_page(w),
                "{what}: word {k} of the turn uses the page"
            );
        }
    }
}

/// `add x1, x1, #1; add x3, x3, #1`, then a loop that names every register but x1, x3, x18, x23 and x28 (`subs x2, x2,
/// #1`, an add of x0 and of each of x4 up, `b.ne` back): the piece as a whole names every register, so its first part
/// stands in for u and the base, and the loop's part keeps u in x3 and the base in x1 (way.rs `for_parts`) and is
/// entered from the first part by falling through. At each of the loop's instructions in the main line the position map says where the guest's
/// registers are (carry.rs `entered`): x3's and x1's values in the words after the page that keep them (way.rs
/// `IN_PROCESS_WITHHELD_AT` 128, then x15's, the base's, x3's and x1's words: 144 and 152), and x15's and x24's in
/// their own registers.
#[test]
fn a_part_entered_from_another_way_says_where_the_guest_s_registers_are() {
    let named: Vec<u32> = (0..31)
        .filter(|r| ![1, 2, 3, 18, 23, 28].contains(r))
        .collect();
    let mut code = vec![0x9100_0421, 0x9100_0463, 0xf100_0442];
    code.extend(named.iter().map(|&r| 0x9100_0400 | (r << 5) | r));
    let back = -(code.len() as i64 - 2);
    code.push(0x5400_0001 | ((back as u32) & 0x7_ffff) << 5);
    let t = translated(&code, LookAhead::Full, &WINDOW_WAY);
    let what = format!("{:08x?}", t.words);
    let held = [
        (3, Held::Page(144)),
        (1, Held::Page(152)),
        (15, Held::Register(15)),
        (24, Held::Register(24)),
    ];
    for r in (4..31).filter(|r| ![15, 18, 23, 24, 28].contains(r)) {
        let add = 0x9100_0400 | (r << 5) | r;
        let at = t
            .words
            .iter()
            .position(|&w| w == add)
            .expect("the loop's add");
        let span = (t.spans.iter())
            .rfind(|s| s.start as usize <= 4 * at)
            .expect("a span");
        for (guest, place) in held {
            assert!(
                span.relocated.contains(&Relocated { guest, held: place }),
                "{what}: add x{r} at word {at}: x{guest} held at {place:?}, the span {span:?}"
            );
        }
    }
}

/// The span at the `blr x30` of the floor call whose entry is `entry`: the call out of line (carry.rs `process_call`)
/// moves the entry into x30 with `movz x30` and two `movk x30`, then `blr x30`.
fn call_span(t: &Translated, entry: u64) -> &Span {
    let movz = 0xd280_001e | ((entry & 0xffff) as u32) << 5;
    let k = (0..t.words.len() - 3)
        .find(|&k| t.words[k] == movz && t.words[k + 3] == 0xd63f_03c0)
        .unwrap_or_else(|| panic!("a call of {entry:#x} in {:08x?}", t.words));
    (t.spans.iter())
        .rfind(|s| s.start as usize <= 4 * (k + 3))
        .expect("a span")
}

/// A floor call keeps the guest's x30 in the register page's word for it (offset 88, carry.rs `LINK_SLOT`) while x30
/// calls, and says so at the call, except where a pending fix-up gives x30 its whole value, which it then takes over
/// what the call leaves (carry.rs `process_call`); a guest register held elsewhere stays where it is. `ldar x0, [x1]`
/// calls Misaligned with x30 the guest's own; `blr x5` builds x30 (committed) and then calls LastTarget, x30 the
/// guest's new value; `blr x30` calls Unreachable out of line (a target past the reach) with the fix-up of x30 to the
/// return address pending; `ldar x0, [x15]` after an add of every other register (window: x15 is u, and the piece,
/// naming every register, stands in for it) stands x1 in for x15, saving x1 in the page's first saved word (offset 24),
/// and calls Misaligned.
#[test]
fn a_floor_call_says_where_the_guest_s_x30_is() {
    const MISALIGNED_CALL: u64 = 5;
    const UNREACHABLE_CALL: u64 = 6;
    const LAST_TARGET_CALL: u64 = 7;
    let in_page = Relocated {
        guest: 30,
        held: Held::Page(88),
    };
    for way in [WINDOW_WAY, Way::Process] {
        let t = translated(&[0xc8df_fc20], LookAhead::None, &way);
        let span = call_span(&t, entry(&way, MISALIGNED_CALL));
        assert_eq!(span.relocated, [in_page], "{way:?} ldar x0, [x1]: {span:?}");
        let t = translated(&[0xd63f_00a0], LookAhead::None, &way);
        let span = call_span(&t, entry(&way, LAST_TARGET_CALL));
        assert_eq!(span.relocated, [in_page], "{way:?} blr x5: {span:?}");
        assert_eq!(span.fixups, [], "{way:?} blr x5: {span:?}");
        let t = translated(&[0xd63f_03c0], LookAhead::None, &way);
        let span = call_span(&t, entry(&way, UNREACHABLE_CALL));
        assert_eq!(span.relocated, [], "{way:?} blr x30: {span:?}");
        let fixup = Fixup::Address {
            register: 30,
            value: GUEST + 4,
        };
        assert_eq!(span.fixups, [fixup], "{way:?} blr x30: {span:?}");
    }
    let mut code: Vec<u32> = (1..31)
        .filter(|r| ![15, 18, 23, 28].contains(r))
        .map(|r| 0x9100_0400 | (r << 5) | r)
        .collect();
    code.push(0xc8df_fde0);
    let t = translated(&code, LookAhead::Bounded(64), &WINDOW_WAY);
    let span = call_span(&t, entry(&WINDOW_WAY, MISALIGNED_CALL));
    let mut relocated = span.relocated.clone();
    relocated.sort_by_key(|r| r.guest);
    let stand_in = [
        Relocated {
            guest: 1,
            held: Held::Page(24),
        },
        Relocated {
            guest: 15,
            held: Held::Register(1),
        },
        in_page,
    ];
    assert_eq!(relocated, stand_in, "ldar x0, [x15]: {span:?}");
}

/// `ldxp x2, x3, [sp]; stxp w4, x5, x6, [sp]`: through the stack pointer, in each way's own reading of it (in process
/// the window's host address, displaced and in the process way the guest's), the pair is loaded and stored, status 0
/// (carry.rs `exclusive`).
#[test]
fn a_pair_through_the_stack_pointer_is_stored_with_status_0() {
    let (low, high) = (0xaaaa_0000_0000_0001u64, 0xbbbb_0000_0000_0002u64);
    let mut data = [0u8; 64];
    data[..8].copy_from_slice(&low.to_le_bytes());
    data[8..16].copy_from_slice(&high.to_le_bytes());
    let mut x = [0u64; 31];
    x[5] = 0x5555_0000_0000_0005;
    x[6] = 0x6666_0000_0000_0006;
    for way in [WINDOW_WAY, DISPLACED_WAY, Way::Process] {
        let sp = match way {
            Way::InProcess {
                displaced: false, ..
            } => host(&way, DATA),
            _ => DATA,
        };
        let t = translated(&[0xc87f_0fe2, 0xc824_1be5], LookAhead::Bounded(2), &way);
        let ran = run(&way, &t.words, x, sp, data);
        let what = format!("{way:?}: {:08x?}", t.words);
        let r = ran.processor.general_purpose_registers;
        assert_eq!(ran.left_at, table(&way) | (GUEST + 8) << 2, "{what}");
        assert_eq!((r[2], r[3], r[4]), (low, high, 0), "{what}");
        let at = |offset| u64::from_le_bytes(bytes_at::<8>(&ran.memory, host(&way, DATA + offset)));
        assert_eq!((at(0), at(8)), (x[5], x[6]), "{what}");
    }
}

/// `ldxr x0, [x1]` at the data page's last doubleword: an exclusive load of one doubleword reads nothing past it (Arm
/// ARM, LDXR; carry.rs `exclusive` remembers a second doubleword for a pair alone), so the run loads 0 and goes on.
#[test]
fn an_exclusive_doubleword_at_a_page_s_end_reads_nothing_past_it() {
    for way in [WINDOW_WAY, Way::Process] {
        let t = translated(&[0xc85f_7c20], LookAhead::None, &way);
        let mut x = [0u64; 31];
        x[0] = 0x1111;
        x[1] = DATA + PAGE_BYTES - 8;
        let ran = run(&way, &t.words, x, host(&way, DATA + 0x800), [0; 64]);
        let what = format!("{way:?}: {:08x?}", t.words);
        assert_eq!(ran.left_at, table(&way) | (GUEST + 4) << 2, "{what}");
        assert_eq!(ran.processor.general_purpose_registers[0], 0, "{what}");
    }
}

/// A vector load pair into one register (process way: the collision route; carry.rs `pair_into_one`), from x1 at
/// the data page: the register gets the first element alone, of its size, at the address the form names (the offset
/// added first, before or after the access by its index form), and a written back base moves by the offset; the stack
/// pointer, one word off its alignment here, is not this access's base and is not checked.
#[test]
fn a_vector_pair_into_one_register_loads_its_first_element() {
    let mut data = [0u8; 64];
    for (k, b) in data.iter_mut().enumerate() {
        *b = 0x80 + k as u8;
    }
    let element = |at: usize, bytes: usize| {
        let mut v = [0u8; 16];
        v[..bytes].copy_from_slice(&data[at..at + bytes]);
        u128::from_le_bytes(v)
    };
    // Name, word, the element's offset and bytes, x1's step.
    let cases: [(&str, u32, usize, usize, u64); 7] = [
        ("ldp q0, q0, [x1, #32]", 0xad41_0020, 32, 16, 0),
        ("ldp q0, q0, [x1, #32]!", 0xadc1_0020, 32, 16, 32),
        ("ldp q0, q0, [x1], #32", 0xacc1_0020, 0, 16, 32),
        ("ldp d0, d0, [x1, #16]", 0x6d41_0020, 16, 8, 0),
        ("ldp d0, d0, [x1, #16]!", 0x6dc1_0020, 16, 8, 16),
        ("ldp d0, d0, [x1], #16", 0x6cc1_0020, 0, 8, 16),
        ("ldp s0, s0, [x1, #8]", 0x2d41_0020, 8, 4, 0),
    ];
    for (name, word, at, bytes, step) in cases {
        let t = translated(&[word], LookAhead::None, &Way::Process);
        let mut x = [0u64; 31];
        x[1] = DATA;
        let ran = run(&Way::Process, &t.words, x, DATA + 0x808, data);
        let what = format!("{name}: {:08x?}", t.words);
        assert_eq!(
            ran.left_at,
            table(&Way::Process) | (GUEST + 4) << 2,
            "{what}"
        );
        assert_eq!(
            ran.processor.vector_registers[0],
            element(at, bytes),
            "{what}"
        );
        assert_eq!(
            ran.processor.general_purpose_registers[1],
            DATA + step,
            "{what}"
        );
    }
}

/// Only a one-element load or store of more than one byte, at its base's alignment, through a base the loop does not
/// write, has its base tested once before the loop (carry.rs `aligned_bases`): in a loop with `ldp x10, x11, [x5]` (a
/// pair), `ldrb w13, [x6, x0]` (one byte), `ldar x14, [x7]` (a form that must be aligned, which tests its own) and `ldr
/// x12, [x1, x0, lsl #3]`, only x1 is tested: after the look, `and x23, x1, #7` and the `cbz x23` to the copy.
#[test]
fn only_a_one_element_access_of_more_than_a_byte_has_its_base_tested_before_its_loop() {
    let mut code = vec![
        0xa940_2caa, // ldp x10, x11, [x5]
        0x3860_68cd, // ldrb w13, [x6, x0]
        0xc8df_fcee, // ldar x14, [x7]
        load_indexed(12, 1),
        0xf100_0400, // subs x0, x0, #1
    ];
    let back = -(code.len() as i64);
    code.push(0x5400_0001 | ((back as u32) & 0x7_ffff) << 5); // b.ne the ldp
    for way in [WINDOW_WAY, Way::Process] {
        let t = translated(&code, LookAhead::Full, &way);
        let what = format!("{way:?}: {:08x?}", t.words);
        assert_eq!(t.words[0], LOOK, "{what}");
        assert_eq!(t.words[2], and_low(23, 1, 3), "{what}: x1's test");
        assert_eq!(t.words[3] & 0xff00_001f, 0xb400_0017, "{what}: cbz x23");
        let copy = lands(&t.words, 3).expect("a branch") as usize;
        assert_eq!(t.words[copy], LOOK, "{what}: the copy starts with its look");
    }
}

/// A withheld register named by an instruction that needs no t of its own is stood in for by t (carry.rs
/// `uses_scratch`, `carry`): in the machine and process ways, `add x18, x18, #1` is `ldr x23, [x28]` (x18's guest value,
/// register page word 0), `add x23, x23, #1`, `str x23, [x28]`. In process every route may need t, so the lowest free
/// register, x0, stands in, its own value kept in the page's first saved word (byte 24) around it.
#[test]
fn a_withheld_register_is_stood_in_for_by_t_where_the_route_needs_no_t() {
    let code = [0x9100_0652]; // add x18, x18, #1
    for way in [Way::Machine, Way::Process] {
        let t = translated(&code, LookAhead::None, &way);
        assert_eq!(
            t.words[..3],
            [0xf940_0397, 0x9100_06f7, 0xf900_0397],
            "{way:?}: {:08x?}",
            t.words
        );
    }
    let t = translated(&code, LookAhead::None, &WINDOW_WAY);
    assert_eq!(
        t.words[..5],
        [
            0xf900_0f80,
            0xf940_0380,
            0x9100_0400,
            0xf900_0380,
            0xf940_0f80
        ],
        "{:08x?}",
        t.words
    );
}

/// The slow path a page test is counted as (guest-cpu `NativeReason`): in front of a load or store of more than 16
/// bytes, an access that may cross a page; of 16 bytes or fewer, a host-model result routed; a one-byte access, and a
/// form that must be aligned (no aligned access crosses a page), need no page test.
#[test]
fn a_page_test_is_counted_by_the_access_s_size() {
    use wcontainers_guest_cpu::position::NativeReason;
    let request = NativeRequest {
        look_ahead: LookAhead::None,
        exact_replay: true,
        stop: false,
        step: false,
    };
    for (name, word, crossing, routed) in [
        ("ldr x0, [x1]", 0xf940_0020u32, 0, 1),
        ("ldr q0, [x1]", 0x3dc0_0020, 0, 1),
        ("ld1 {v0.16b-v2.16b}, [x1]", 0x4c40_6020, 1, 0),
        ("ldrb w0, [x1]", 0x3940_0020, 0, 0),
        ("ldar x0, [x1]", 0xc8df_fc20, 0, 0),
        ("ld1 {v0.b}[0], [sp], x2", 0x0dc2_03e0, 0, 0),
    ] {
        for way in [Way::Machine, Way::Process, WINDOW_WAY] {
            let out = translate_instructions::<Translating>(
                &word.to_le_bytes(),
                GUEST,
                &request,
                &way,
                &(),
            )
            .expect("translates");
            let sites = |r| out.code().sites_of(r);
            assert_eq!(
                (
                    sites(NativeReason::AccessMayCrossPage),
                    sites(NativeReason::HostModelResultRouted)
                ),
                (crossing, routed),
                "{name} {way:?}"
            );
        }
    }
}

/// The guest pages between which the machine way's code moves by its address places alone (carry.rs `movable`): from
/// `adrp`'s reach, 2^32 bytes (Arm ARM: 2^20 pages of 4 KiB either way), up to the slots' reach, 2^45, less a `b`'s
/// reach, 2^27 bytes (Arm ARM: imm26 words either way), less a page; the process way's reach is 2^44.
#[test]
fn code_moves_between_the_pages_adrp_and_b_reach_from() {
    use wcontainers_arm64::carry::movable;
    assert_eq!(movable(Way::Machine), 1 << 32..(1 << 45) - (1 << 27) - 4096);
    assert_eq!(movable(Way::Process), 1 << 32..(1 << 44) - (1 << 27) - 4096);
}

/// A call through a register other than x30 builds x30 once, before its last target's compare, so that its hit is one
/// direct branch (carry.rs `jump`): `blr x5` writes one `movz x30` of its return address's low half; `blr x30`, whose
/// target x30 holds, builds it once too, after the slot. (The process ways' floor calls build their entries in x30 too,
/// other values.)
#[test]
fn a_call_through_a_register_builds_its_return_address_once() {
    // movz x30, #0x1004: the low half of GUEST + 4 (Arm ARM, MOVZ: sf 1, hw 0, imm16, Rd 30).
    let low_half = 0xd280_001e | ((GUEST + 4) as u32 & 0xffff) << 5;
    for (name, word) in [("blr x5", 0xd63f_00a0u32), ("blr x30", 0xd63f_03c0)] {
        for way in [Way::Machine, Way::Process, WINDOW_WAY] {
            let t = translated(&[word], LookAhead::None, &way);
            let built = t.words.iter().filter(|&&w| w == low_half).count();
            assert_eq!(built, 1, "{name} {way:?}: {:08x?}", t.words);
        }
    }
}

/// A piece that names every general register but x29 names nearly all, so in process it keeps u and the base where they
/// usually are, in x15 and x24 (way.rs `for_piece`: each of the two it names goes to the highest register it names none
/// of, other than the link register, and only x29 is free for the two; carry.rs `named_registers`, every register it
/// names counted): `add xr, xr, #1` of each register the window way does not withhold (all but x15, x18, x23, x24 and
/// x28) is then copied as it is, none paying a stand-in.
#[test]
fn a_piece_naming_all_but_one_register_keeps_u_and_the_base_where_they_usually_are() {
    let named: Vec<u32> = (0..31).filter(|&r| r != 29).collect();
    let code: Vec<u32> = named.iter().map(|&r| 0x9100_0400 | r << 5 | r).collect();
    let t = translated(&code, LookAhead::Full, &WINDOW_WAY);
    for &r in named.iter().filter(|r| ![15, 18, 23, 24, 28].contains(*r)) {
        let word = 0x9100_0400 | r << 5 | r;
        assert!(t.words.contains(&word), "x{r}: {:08x?}", t.words);
    }
}

/// Whether a host word is a load Arm leaves open by its registers (CONSTRAINED UNPREDICTABLE: a chip may raise
/// UNDEFINED, skip the access or load an unknown value): a load pair, general or vector, of any index form (Arm ARM,
/// load/store register pair: bits 29 to 27 101, bit 25 0, L bit 22 set) naming one register twice; a general one
/// written back (index bits 24 and 23 01 or 11) whose base, not the stack pointer, is one of its registers; and a load
/// of one general register, immediate pre- or post-indexed (bits 29 to 27 111, V 0, bit 24 0, bit 21 0, bits 11 and 10
/// 01 or 11, opc not 00), whose base, not the stack pointer, is its register.
fn open_load(w: u32) -> bool {
    let (rt, rn, rt2) = (w & 31, w >> 5 & 31, w >> 10 & 31);
    let pair = w >> 27 & 0b111 == 0b101 && w >> 25 & 1 == 0 && w >> 22 & 1 == 1;
    let vector = w >> 26 & 1 == 1;
    let pair_written_back = matches!(w >> 23 & 0b11, 0b01 | 0b11);
    let single = w >> 27 & 0b111 == 0b111
        && w >> 26 & 1 == 0
        && w >> 24 & 1 == 0
        && w >> 21 & 1 == 0
        && w >> 10 & 1 == 1
        && w >> 22 & 0b11 != 0;
    (pair && rt == rt2)
        || (pair && !vector && pair_written_back && rn != 31 && (rn == rt || rn == rt2))
        || (single && rn != 31 && rn == rt)
}

/// The predicate above, on words whose verdict the Arm ARM gives: open, `ldp xzr, xzr, [x23], #16`, `ldp x1, x1, [x2]`,
/// `ldp q0, q0, [x1]`, `ldp x1, x2, [x1, #16]!`, `ldnp x3, x3, [x4]`, `ldr x1, [x1], #8`; not open, `ldp x1, x2, [x3]`,
/// `ldp x1, x2, [x1]` (no write back), `ldp xzr, x1, [sp], #16`, `ldr x1, [x1, #8]`, `str x1, [x1], #8` (a store),
/// `ldr x1, [sp], #8`.
#[test]
fn a_load_is_open_by_its_registers_as_the_arm_arm_has_it() {
    for w in [
        0xa8c1_7eff,
        0xa940_0441,
        0xad40_0020,
        0xa9c1_0821,
        0xa840_0c83,
        0xf840_8421,
    ] {
        assert!(open_load(w), "{w:#010x}");
    }
    for w in [
        0xa940_0861,
        0xa940_0821,
        0xa8c1_07ff,
        0xf940_0421,
        0xf800_8421,
        0xf840_87e1,
    ] {
        assert!(!open_load(w), "{w:#010x}");
    }
}

/// No load the translator writes is open by its registers ([`open_load`]), whatever load the guest's is: each guest load
/// pair into one register (the zero register too, of each size, signed, not temporal, vector, at an offset, pre- and
/// post-indexed, through x1 and the stack pointer), each whose written back base is one of its registers, and each load
/// of one register into its written back base, in every way (carry.rs `into_one`, `pair_into_one`, `collision`,
/// `access_in_process`).
#[test]
fn no_load_the_translator_writes_names_one_register_twice() {
    let guest = [
        0xa8c1_7c3f, // ldp xzr, xzr, [x1], #16
        0xa9c1_7c3f, // ldp xzr, xzr, [x1, #16]!
        0xa940_7c3f, // ldp xzr, xzr, [x1]
        0x28c1_7c3f, // ldp wzr, wzr, [x1], #8
        0x68c1_7c3f, // ldpsw xzr, xzr, [x1], #8
        0xa841_7c3f, // ldnp xzr, xzr, [x1, #16]
        0xa8c1_7fff, // ldp xzr, xzr, [sp], #16
        0xa9ff_7fff, // ldp xzr, xzr, [sp, #-16]!
        0xa8c1_1425, // ldp x5, x5, [x1], #16
        0x6941_1425, // ldpsw x5, x5, [x1, #8]
        0xa8c1_0421, // ldp x1, x1, [x1], #16
        0xa8c1_0422, // ldp x2, x1, [x1], #16
        0xa8c1_0821, // ldp x1, x2, [x1], #16
        0xacc1_0020, // ldp q0, q0, [x1], #32
        0xacc1_03e0, // ldp q0, q0, [sp], #32
        0xf840_8421, // ldr x1, [x1], #8
        0xf840_8c21, // ldr x1, [x1, #8]!
        0x3881_0421, // ldrsb x1, [x1], #16
        0xa8c1_5ef7, // ldp x23, x23, [x23], #16
        0xa8c1_7e5f, // ldp xzr, xzr, [x18], #16
    ];
    for way in [Way::Machine, Way::Process, WINDOW_WAY, DISPLACED_WAY] {
        for word in guest {
            let t = translated(&[word], LookAhead::None, &way);
            for &w in &t.words {
                assert!(
                    !open_load(w),
                    "{way:?} {word:#010x}: {w:#010x} in {:08x?}",
                    t.words
                );
            }
        }
    }
}
