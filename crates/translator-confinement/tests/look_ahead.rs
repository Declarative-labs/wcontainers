//! The look-ahead pieces of `statement/look_ahead.rs` are the ones the translator emits with bounded and full
//! look-ahead.
//!
//! - Each pin of that file is, byte for byte, what the translator emits for the guest code and look-ahead this file
//!   names for it.
//! - The same shapes, written here from the proofs' functions, are what it emits for lines, accesses followed by
//!   instructions of their part, counted loops and tested loops drawn over the registers named directly.

use wcontainers_arm64::encode::retarget;
use wcontainers_arm64::way::{Kept, SLOT_BITS};
use wcontainers_arm64::{Arm64, Way};
use wcontainers_guest_cpu::{HostCode, PIECE_BYTES_MOST, Stopping};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};

const LOOK_AHEAD: &str = include_str!("../statement/look_ahead.rs");

/// The guest registers the translator names as they are: every one but the withheld.
const DIRECT: [u32; 26] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 20, 21, 22, 25, 26, 27, 29, 30,
];
const GUEST: u64 = 0x40_1000;
const SLOT: u16 = 3;

fn translated(code: &[u32], look_ahead: LookAhead, displaced: bool) -> Vec<u32> {
    let request = NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let way = Way::InProcess {
        slot: SLOT,
        displaced,
        kept: Kept::USUAL,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &())
        .unwrap_or_else(|| panic!("{code:08x?} translates"));
    out.bytes()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect()
}

fn pins(text: &str) -> Vec<(String, Vec<u32>)> {
    text.lines()
        .filter(|line| line.starts_with("proof fn pin_"))
        .map(|line| {
            let name = line["proof fn ".len()..].split_once('(').expect("a name").0;
            let words = line.split_once("=~= seq![").expect("the words").1;
            let words = words.split_once(']').expect("their end").0;
            let words = words
                .split(',')
                .map(|w| {
                    let hex = w.trim().trim_end_matches("u32").replace('_', "");
                    u32::from_str_radix(hex.trim_start_matches("0x"), 16).expect("a word")
                })
                .collect();
            (name.to_owned(), words)
        })
        .collect()
}

/// `add x0, x0, #1; add x1, x1, #2; eor x2, x0, x1; br x30`.
const LINE: [u32; 4] = [0x9100_0400, 0x9100_0821, 0xca01_0002, 0xd61f_03c0];
/// `add x1, x1, #1; subs x0, x0, #1; b.ne .-8; br x30`.
const COUNTED: [u32; 4] = [0x9100_0421, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0];
/// `ldr x2, [x1]; add x2, x2, #1; str x2, [x1, #8]; br x30`.
const LOAD_ADD: [u32; 4] = [0xf940_0022, 0x9100_0442, 0xf900_0422, 0xd61f_03c0];
/// `ldr x2, [x1]; subs x0, x0, #1; b.ne .-8; br x30`.
const TESTED: [u32; 4] = [0xf940_0022, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0];

#[test]
fn every_pin_of_the_proofs_is_what_the_translator_emits() {
    let guests: [(&str, &[u32], LookAhead, bool); 4] = [
        ("pin_line_two_adds", &LINE, LookAhead::Bounded(2), false),
        ("pin_line_add_subs", &COUNTED, LookAhead::Bounded(2), false),
        ("pin_load_then_add", &LOAD_ADD, LookAhead::Bounded(2), false),
        ("pin_load_then_subs", &TESTED, LookAhead::Bounded(2), false),
    ];
    let all = pins(LOOK_AHEAD);
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, guests.map(|g| g.0));
    for ((name, words), (_, code, look_ahead, displaced)) in all.iter().zip(guests) {
        assert_eq!(&translated(code, look_ahead, displaced), words, "{name}");
    }
}

/// The entry slot of guest address `guest` (the proofs' `exit_slot`).
fn exit_slot(guest: u64, displaced: bool) -> u64 {
    let table = if displaced {
        1 << 46
    } else {
        (1 << 46) + (u64::from(SLOT) << SLOT_BITS) * 4
    };
    table + guest * 4
}

fn exit_words(slot: u64) -> Vec<u32> {
    let half = |k: u32| (((slot >> (16 * k)) & 0xffff) as u32) << 5;
    vec![
        0xd280_0017 + half(0),
        0xf2a0_0017 + half(1),
        0xf2c0_0017 + half(2),
        0xd61f_02e0,
    ]
}

/// The exit's words for every bit of each half (copy.rs `exit_words`; MOVZ and MOVK: imm16 in bits 20 to 5): an
/// address of all ones, and one of a 1 in each half.
#[test]
fn the_exit_moves_carry_every_bit_of_each_half() {
    assert_eq!(
        exit_words(0xffff_ffff_ffff),
        [0xd29f_fff7, 0xf2bf_fff7, 0xf2df_fff7, 0xd61f_02e0]
    );
    assert_eq!(
        exit_words(0x0001_0001_0001),
        [0xd280_0037, 0xf2a0_0037, 0xf2c0_0037, 0xd61f_02e0]
    );
}

/// `b` back by `words` words (C6.2.26: imm26 the negative word count).
fn back(words: u32) -> u32 {
    0x1800_0000 - words
}

/// look_ahead.rs `line`.
fn line(words: &[u32], slot: u64) -> Vec<u32> {
    [words.to_vec(), exit_words(slot)].concat()
}

/// withheld_access.rs `wide_stand_in` with no words before, x24 the base and x15 the check, and register-only words
/// after: an access then the rest of its part.
fn load_store_then(n: u32, t: u32, store: bool, off: u32, after: &[u32], slot: u64) -> Vec<u32> {
    let al = after.len() as u32;
    let cbnz = 0xb500_000f + ((al + 9) << 5);
    let access = (if store { 0xf900_02e0 } else { 0xf940_02e0 }) | (off / 8) << 10 | t;
    let probes = if store {
        vec![0x383f_01ff, 0x9100_1def, 0x383f_01ff, back(al + 17)]
    } else {
        vec![0x3940_01ff, 0x3940_1dff, back(al + 16)]
    };
    [
        vec![
            0xd360_dc0f | n << 5,
            cbnz,
            0x8b20_4317 | n << 16,
            0x9240_080f | n << 5,
            cbnz,
            access,
        ],
        after.to_vec(),
        exit_words(slot),
        vec![
            0xd260_030f,
            0x397f_fdff,
            0,
            0x9100_02ef + ((off + 7) << 10),
            0x927d_21ef,
            0xb400_004f,
            back(al + 11),
            0xd280_000f | off << 5,
            0x8b2f_62ef,
        ],
        probes,
    ]
    .concat()
}

/// A register-only instruction (Arm ARM, add/subtract immediate, logical shifted register, move wide) writing `d`
/// from `n` and `m`, by `kind`.
fn integer(kind: u32, d: u32, n: u32, m: u32) -> u32 {
    match kind % 5 {
        0 => 0x9100_0000 | (m & 0xff) << 10 | n << 5 | d,
        1 => 0xd100_0000 | (m & 0xff) << 10 | n << 5 | d,
        2 => 0xca00_0000 | m << 16 | n << 5 | d,
        3 => 0xaa00_0000 | m << 16 | n << 5 | d,
        _ => 0xd280_0000 | (n << 8 | m) << 5 | d,
    }
}

fn register(rng: &mut fastrand::Rng) -> u32 {
    DIRECT[rng.usize(..DIRECT.len())]
}

#[test]
fn every_line_is_the_proof_s_line_with_bounded_and_full_look_ahead() {
    let mut rng = fastrand::Rng::with_seed(0x11_4e);
    let mut checked = 0;
    for k in 1..=8usize {
        for _ in 0..40 {
            let words: Vec<u32> = (0..k)
                .map(|_| {
                    integer(
                        rng.u32(..),
                        register(&mut rng),
                        register(&mut rng),
                        register(&mut rng),
                    )
                })
                .collect();
            for displaced in [false, true] {
                let slot = exit_slot(GUEST + 4 * k as u64, displaced);
                // Bounded to the line inside longer code, and the whole line with full look-ahead.
                let longer = [words.clone(), vec![0xd61f_03c0]].concat();
                assert_eq!(
                    translated(&longer, LookAhead::Bounded(k as u32), displaced),
                    line(&words, slot),
                    "{words:08x?} bounded displaced {displaced}"
                );
                assert_eq!(
                    translated(&words, LookAhead::Full, displaced),
                    line(&words, slot),
                    "{words:08x?} full displaced {displaced}"
                );
                checked += 2;
            }
        }
    }
    assert_eq!(checked, 8 * 40 * 2 * 2);
}

#[test]
fn every_access_followed_by_its_part_is_the_stand_in_piece_with_those_words_after() {
    let mut rng = fastrand::Rng::with_seed(0xacce55);
    let mut checked = 0;
    for j in 0..=4usize {
        for n in DIRECT {
            for store in [false, true] {
                let t = register(&mut rng);
                let off = [0u32, 8, 4088][rng.usize(..3)];
                let access =
                    (if store { 0xf900_0000 } else { 0xf940_0000 }) | (off / 8) << 10 | n << 5 | t;
                let after: Vec<u32> = (0..j)
                    .map(|_| {
                        integer(
                            rng.u32(..),
                            register(&mut rng),
                            register(&mut rng),
                            register(&mut rng),
                        )
                    })
                    .collect();
                let code = [vec![access], after.clone(), vec![0xd61f_03c0]].concat();
                for displaced in [false, true] {
                    let slot = exit_slot(GUEST + 4 * (j as u64 + 1), displaced);
                    assert_eq!(
                        translated(&code, LookAhead::Bounded(j as u32 + 1), displaced),
                        load_store_then(n, t, store, off, &after, slot),
                        "{code:08x?} displaced {displaced}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 5 * 26 * 2 * 2);
}

/// A piece whose branch inside it cannot reach its place is made again of half as many instructions, until every
/// branch reaches (native.rs `translate_native_request`): `tbz x0, #0` over 8000 loads to a `ret`, with full
/// look-ahead. The host `tbz` reaches 32 KiB; each load is more than one host word, so the whole piece (8002
/// instructions), and its halves of 4001 and 2000 (whose `tbz` goes to an exit after them) are too long, and the
/// piece of 1000 is made.
#[test]
fn a_piece_too_long_for_its_branches_is_made_shorter() {
    let mut code = vec![0x3600_0000 | (8001 << 5)];
    code.extend([0xf940_0022u32; 8000]);
    code.push(0xd65f_03c0);
    for displaced in [false, true] {
        let request = NativeRequest {
            look_ahead: LookAhead::Full,
            exact_replay: true,
            stop: false,
            step: false,
        };
        let way = Way::InProcess {
            slot: SLOT,
            displaced,
            kept: Kept::USUAL,
        };
        let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
        let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &())
            .expect("the piece is made");
        let guests: std::collections::BTreeSet<u64> =
            out.code().spans.iter().map(|s| s.guest).collect();
        assert_eq!(guests.len(), 1000, "displaced {displaced}");
        assert_eq!(guests.first(), Some(&GUEST));
        assert_eq!(guests.last(), Some(&(GUEST + 4 * 999)));
        // It is the piece of look-ahead bounded at 1000, word for word.
        let bounded = NativeRequest {
            look_ahead: LookAhead::Bounded(1000),
            ..request
        };
        let shorter = translate_instructions::<Arm64>(&bytes, GUEST, &bounded, &way, &())
            .expect("the piece of 1000 is made");
        assert_eq!(out.bytes(), shorter.bytes(), "displaced {displaced}");
    }
}

/// The piece that `translate_instructions` makes with full look-ahead of `code`: how many guest instructions it
/// holds and its bytes, each way; and that it is, word for word, the piece of look-ahead bounded at that many.
fn made(code: &[u32], displaced: bool) -> (usize, usize) {
    let request = NativeRequest {
        look_ahead: LookAhead::Full,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let way = Way::InProcess {
        slot: SLOT,
        displaced,
        kept: Kept::USUAL,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &())
        .expect("the piece is made");
    let guests: std::collections::BTreeSet<u64> =
        out.code().spans.iter().map(|s| s.guest).collect();
    let n = guests.len();
    assert_eq!(guests.first(), Some(&GUEST));
    assert_eq!(
        guests.last(),
        Some(&(GUEST + 4 * (guests.len() as u64 - 1)))
    );
    let bounded = NativeRequest {
        look_ahead: LookAhead::Bounded(u32::try_from(n).expect("a count")),
        ..request
    };
    let shorter = translate_instructions::<Arm64>(&bytes, GUEST, &bounded, &way, &())
        .expect("the shorter piece is made");
    assert_eq!(out.bytes(), shorter.bytes(), "displaced {displaced}");
    (n, out.bytes().len())
}

/// A piece's code is too long once it holds more than its cap (`PIECE_BYTES_MOST`, 192 KiB) and not before.
#[test]
fn a_piece_is_too_long_past_its_cap_and_not_at_it() {
    assert_eq!(PIECE_BYTES_MOST, 192 << 10);
    let mut code = HostCode::new();
    code.start(GUEST, false, Stopping::Plain);
    let nop = 0xd503_201fu32.to_le_bytes();
    for _ in 0..PIECE_BYTES_MOST / 4 {
        code.push(&nop);
    }
    assert_eq!(code.offset(), PIECE_BYTES_MOST);
    assert!(code.reaches());
    code.push(&nop);
    assert!(!code.reaches());
}

/// Once a piece is too long, none of its code out of line is placed (`HostCode::finish`); before, all of it is.
#[test]
fn no_code_out_of_line_is_placed_once_a_piece_is_too_long() {
    for too_long in [false, true] {
        let mut code = HostCode::new();
        code.start(GUEST, false, Stopping::Plain);
        code.push(&[0; 4]);
        code.defer(|code| code.push(&[1; 4]));
        code.defer(|code| code.push(&[2; 4]));
        if too_long {
            code.too_far();
        }
        code.finish();
        let placed: &[u8] = if too_long {
            &[0; 4]
        } else {
            &[0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2]
        };
        assert_eq!(code.bytes, placed, "too long {too_long}");
    }
}

/// No piece's code is ever longer than five times its cap, 960 KiB, within what `cbz` and `b.cond` span: the
/// translator writes no more of a piece once it is too long, and `HostCode::push` refuses to go on past that.
#[test]
#[should_panic(expected = "the translator writes no more of a piece once it is too long")]
fn no_piece_s_code_is_longer_than_five_times_its_cap() {
    let mut code = HostCode::new();
    code.start(GUEST, false, Stopping::Plain);
    let nop = 0xd503_201fu32.to_le_bytes();
    for _ in 0..5 * PIECE_BYTES_MOST / 4 {
        code.push(&nop);
    }
    assert_eq!(code.offset(), 5 * PIECE_BYTES_MOST);
    code.push(&nop);
}

/// A piece whose code passes its cap is made again with half as many instructions, until it fits. `svc #0` is a call
/// into the floor: one `b` in line and 7 words out of line (carry.rs `process_call`), 32 bytes. Of 39999 of them and a
/// `ret`, the pieces of 40000, 20000 and 10000 instructions pass the 196608 bytes; the piece of 5000 is made.
#[test]
fn a_piece_over_its_cap_is_made_shorter() {
    let mut code = vec![0xd400_0001u32; 39_999];
    code.push(0xd65f_03c0);
    for displaced in [false, true] {
        let (n, bytes) = made(&code, displaced);
        assert_eq!(n, 5000, "displaced {displaced}, {bytes} bytes");
        assert!(bytes <= PIECE_BYTES_MOST, "{bytes}");
    }
}

/// A main line past the cap stops being written: 50000 loads (`ldr x2, [x1]`: 6 words in line and 12 out of line,
/// 72 bytes) and a `ret` are 1.2 MB in line alone; the pieces of 50001, 25000, 12500, 6250 and 3125 instructions pass
/// the cap, and the piece of 1562 is made.
#[test]
fn a_main_line_past_the_cap_is_made_shorter() {
    let mut code = vec![0xf940_0022u32; 50_000];
    code.push(0xd65f_03c0);
    for displaced in [false, true] {
        let (n, bytes) = made(&code, displaced);
        assert_eq!(n, 1562, "displaced {displaced}, {bytes} bytes");
        assert!(bytes <= PIECE_BYTES_MOST, "{bytes}");
    }
}

/// A loop whose copy would be written more than 1 MiB after its test (the test's `cbz` then could not reach it; the
/// translator stopped on "a piece's own copy is near" before the cap): `ldr x2, [x1]` 15000 times, `subs x0, x0, #1`,
/// `b.ne` back to the first load, `ret`. The pieces of 15003, 7501 and 3750 instructions pass the cap; the piece of
/// 1875 is made.
#[test]
fn a_loop_whose_copy_is_far_is_made_shorter() {
    let mut code = vec![0xf940_0022u32; 15_000];
    code.push(0xf100_0400);
    code.push(0x5400_0001 | ((15_001u32.wrapping_neg() & 0x7_ffff) << 5));
    code.push(0xd65f_03c0);
    for displaced in [false, true] {
        let (n, bytes) = made(&code, displaced);
        assert_eq!(n, 1875, "displaced {displaced}, {bytes} bytes");
        assert!(bytes <= PIECE_BYTES_MOST, "{bytes}");
    }
}

/// Every branch the translator writes inside a piece but `tbz` and `tbnz` reaches across five times the cap, the most a
/// piece's code holds, either way (Arm ARM: `b` imm26 words, `cbz`, `cbnz` and `b.cond` imm19 words, `tbz` imm14): so
/// the branches carry.rs expects to reach do, and only a `tbz` or `tbnz` may make a piece too long.
#[test]
fn every_branch_but_a_bit_test_reaches_across_a_piece() {
    let most = i64::try_from(5 * PIECE_BYTES_MOST).expect("an offset");
    // `b`, `cbz x0`, `cbnz x15`, `b.ne`; then a `cbz` past its span, and `tbz x0, #0` (0x3600_0000) past and within.
    for word in [0x1400_0000, 0xb400_0000, 0xb500_000f, 0x5400_0001] {
        for offset in [-most, most] {
            assert!(retarget(word, offset).is_ok(), "{word:#x} by {offset}");
        }
    }
    assert!(retarget(0xb400_0000, 1 << 20).is_err());
    assert!(retarget(0x3600_0000, 1 << 15).is_err());
    assert!(retarget(0x3600_0000, (1 << 15) - 4).is_ok());
}
