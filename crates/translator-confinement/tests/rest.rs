//! The pieces of `statement/rest.rs` and `statement/withheld_access.rs` are the ones the translator emits.
//!
//! - Each pin of those files (a `pin_*` line: the piece's function and arguments, and the words Verus computes it
//!   to) is, byte for byte, what the translator emits for the guest instruction this file names for it.
//! - The same shapes, written here from the proofs' functions, are what it emits for every register, offset and slot
//!   swept below, and every load and store naming a withheld register is a stand-in piece whose parameters meet the
//!   proof's hypotheses.

mod one_bit;

use one_bit::one_bit_apart;
use wcontainers_arm64::way::{Kept, SLOT_BITS};
use wcontainers_arm64::{Arm64, Way};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};

const REST: &str = include_str!("../statement/rest.rs");
const WITHHELD_ACCESS: &str = include_str!("../statement/withheld_access.rs");

/// The guest registers the translator names as they are: every one but the withheld.
const DIRECT: [u32; 26] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 20, 21, 22, 25, 26, 27, 29, 30,
];
const WITHHELD: [u32; 5] = [15, 18, 23, 24, 28];
const GUEST: u64 = 0x40_1000;

fn translated(word: u32, slot: u16, guest: u64, displaced: bool) -> Vec<u32> {
    let request = NativeRequest {
        look_ahead: LookAhead::None,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let way = Way::InProcess {
        slot,
        displaced,
        kept: Kept::USUAL,
    };
    let code = translate_instructions::<Arm64>(&word.to_le_bytes(), guest, &request, &way, &())
        .unwrap_or_else(|| panic!("{word:#010x} translates"));
    code.bytes()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect()
}

/// The pins of a file: each `pin_*` line's name and words.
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

/// The guest instruction of each pin, at slot 3 and `GUEST`, and whether the way is displaced.
const GUESTS: [(&str, u32, bool); 15] = [
    // stp q0, q1, [sp], #-32 and ldp q0, q1, [sp], #32
    ("pin_stack_pair_post_store", 0xacbf_07e0, false),
    ("pin_stack_pair_post_load", 0xacc1_07e0, false),
    // ldrb w0, [sp] and strb w0, [sp]
    ("pin_displaced_byte_load", 0x3940_03e0, true),
    ("pin_displaced_byte_store", 0x3900_03e0, true),
    // ldr x0, [x1, x2], str x0, [x1, x2], ldr w0, [x1, x2]
    ("pin_register_unscaled_load", 0xf862_6820, false),
    ("pin_register_unscaled_store", 0xf822_6820, false),
    ("pin_register_unscaled_word_displaced", 0xb862_6820, true),
    // ldr x0, .+0xffc
    ("pin_literal_crossing", 0x5800_7fe0, false),
    // ldr x15, [x1] both ways, ldr x0, [x15], str x24, [x1, #8] both ways, str x0, [x28], ldrb w23, [x0]
    ("pin_wide_stand_in_load_x15", 0xf940_002f, false),
    ("pin_wide_stand_in_load_x15_displaced", 0xf940_002f, true),
    ("pin_wide_stand_in_load_through_x15", 0xf940_01e0, false),
    ("pin_wide_stand_in_store_x24", 0xf900_0438, false),
    ("pin_wide_stand_in_store_x24_displaced", 0xf900_0438, true),
    ("pin_wide_stand_in_store_through_x28", 0xf900_0380, false),
    ("pin_byte_stand_in_load_w23", 0x3940_0017, false),
];

#[test]
fn every_pin_of_the_proofs_is_what_the_translator_emits() {
    let all = [pins(REST), pins(WITHHELD_ACCESS)].concat();
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    let expected: Vec<&str> = GUESTS.iter().map(|g| g.0).collect();
    assert_eq!(names, expected);
    for ((name, words), (_, guest, displaced)) in all.iter().zip(GUESTS) {
        assert_eq!(&translated(guest, 3, GUEST, displaced), words, "{name}");
    }
}

/// The entry slot of guest address `guest` (the proofs' `exit_slot`).
fn exit_slot(slot: u16, guest: u64, displaced: bool) -> u64 {
    let table = if displaced {
        1 << 46
    } else {
        (1 << 46) + (u64::from(slot) << SLOT_BITS) * 4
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

/// rest.rs `stack_pair_post`.
fn stack_pair_post(word: u32, store: bool, slot: u64) -> Vec<u32> {
    let probes = if store {
        vec![0x383f_02ff, 0x9100_7ef7, 0x383f_02ff, back(13)]
    } else {
        vec![0x3940_02ff, 0x3940_7eff, back(12)]
    };
    [
        vec![0x9100_7ff7, 0x927b_1af7, 0xb400_00d7, word],
        exit_words(slot),
        vec![
            0x9100_03f7,
            0x9240_0ef7,
            0xb400_0057,
            0xd420_00a0,
            0x9100_03f7,
        ],
        probes,
    ]
    .concat()
}

/// A floor call to call `code`'s entry (branch.rs `floor_call`): `str x30, [x28, #88]`, the entry 2^45 + 2^32 + 16 *
/// code moved into x30 (`movz x30, #16*code`, `movk x30, #0, lsl 16`, `movk x30, #0x2001, lsl 32`), `blr x30`.
fn floor_call(code: u32) -> Vec<u32> {
    vec![
        0xf900_2f9e,
        0xd280_001e + ((16 * code) << 5),
        0xf2a0_001e,
        0xf2c4_003e,
        0xd63f_03c0,
    ]
}

/// rest.rs `displaced_byte`.
fn displaced_byte(t: u32, store: bool, slot: u64) -> Vec<u32> {
    let cut = (if store { 0x3820_4b00 } else { 0x3860_4b00 }) + (23 << 16) + t;
    [
        vec![
            0x9100_03f7,
            0x9240_0ef7,
            0xb500_0017 + (9 << 5),
            0x9100_03f7,
            0xd360_deef,
            0xb500_000f + (7 << 5),
            cut,
        ],
        exit_words(slot),
        vec![0x1400_0004, 0xd260_030f, 0x397f_fdff, 0],
        floor_call(6),
        vec![0xf940_2f9e, back(9)],
    ]
    .concat()
}

/// rest.rs `register_unscaled`: `bytes` is 4 or 8.
fn register_unscaled(address: u32, access: u32, bytes: u32, store: bool, slot: u64) -> Vec<u32> {
    let k = bytes - 1;
    let and_page = if bytes == 8 { 0x927d_21ef } else { 0x927e_25ef };
    let probes = if store {
        vec![0x383f_01ff, 0x9100_01ef + (k << 10), 0x383f_01ff, back(13)]
    } else {
        vec![0x3940_01ff, 0x3940_01ff + (k << 10), back(12)]
    };
    [
        vec![
            address,
            0xd360_deef,
            0xb500_014f,
            0x8b37_4317,
            0x9100_02ef + (k << 10),
            and_page,
            0xb400_012f,
            access,
        ],
        exit_words(slot),
        vec![0xd260_030f, 0x397f_fdff, 0, 0xd280_000f, 0x8b2f_62ef],
        probes,
    ]
    .concat()
}

/// rest.rs `literal_crossing`.
fn literal_crossing(label: u64, load: u32, bytes: u32, slot: u64) -> Vec<u32> {
    let half = |k: u32| (((label >> (16 * k)) & 0xffff) as u32) << 5;
    [
        vec![
            0xd280_0017 + half(0),
            0xf2a0_0017 + half(1),
            0xf2c0_0017 + half(2),
            0x8b37_4317,
            0x3940_02ff,
            0x3940_02ff + ((bytes - 1) << 10),
            load,
        ],
        exit_words(slot),
    ]
    .concat()
}

#[test]
fn every_post_indexed_pair_through_the_stack_pointer_is_the_proof_s_piece() {
    let mut checked = 0;
    for imm7 in 0..128u32 {
        for store in [false, true] {
            // stp/ldp qT, qT2, [sp], #imm (opc 10, post-index): T 0, T2 1.
            let word =
                (if store { 0xac80_0000 } else { 0xacc0_0000 }) | imm7 << 15 | 1 << 10 | 31 << 5;
            for slot in [1, 3, 2047] {
                assert_eq!(
                    translated(word, slot, GUEST, false),
                    stack_pair_post(word, store, exit_slot(slot, GUEST + 4, false)),
                    "{word:#010x} slot {slot}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 128 * 2 * 3);
}

#[test]
fn every_displaced_byte_at_the_stack_pointer_is_the_proof_s_piece() {
    let mut checked = 0;
    for t in DIRECT.into_iter().chain([31]) {
        for store in [false, true] {
            let word = (if store { 0x3900_03e0 } else { 0x3940_03e0 }) | t;
            for slot in [1, 3, 2047] {
                assert_eq!(
                    translated(word, slot, GUEST, true),
                    displaced_byte(t, store, exit_slot(slot, GUEST + 4, true)),
                    "{word:#010x} slot {slot}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 27 * 2 * 3);
}

#[test]
fn every_unscaled_register_offset_access_is_the_proof_s_piece() {
    let mut checked = 0;
    // uxtw, lsl (uxtx), sxtw, sxtx, with S clear.
    for option in [2u32, 3, 6, 7] {
        for n in DIRECT {
            for m in [0, 9, 30] {
                for t in DIRECT.into_iter().chain([31]) {
                    for (bytes, size) in [(4u32, 0xb800_0000u32), (8, 0xf800_0000)] {
                        for store in [false, true] {
                            if !store && t == 31 {
                                continue;
                            }
                            let opc = if store { 0x0020_0800 } else { 0x0060_0800 };
                            let word = size | opc | m << 16 | option << 13 | n << 5 | t;
                            let address = 0x8b20_0017 | m << 16 | option << 13 | n << 5;
                            let access = (word & !(0x1f << 16 | 0x1f << 5)) | 31 << 16 | 23 << 5;
                            for displaced in [false, true] {
                                assert_eq!(
                                    translated(word, 3, GUEST, displaced),
                                    register_unscaled(
                                        address,
                                        access,
                                        bytes,
                                        store,
                                        exit_slot(3, GUEST + 4, displaced)
                                    ),
                                    "{word:#010x} displaced {displaced}"
                                );
                                checked += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 4 * 26 * 3 * (27 * 2 + 26 * 2) * 2);
}

#[test]
fn every_doubleword_literal_that_crosses_a_page_is_the_proof_s_piece() {
    let mut checked = 0;
    for page in [0x40_1000u64, 0x40_2000, 0xffe_f000] {
        // From the page's first word to its last, the literal its last word's 8 bytes.
        for guest in [page, page + 0x800, page + 0xff8] {
            let label = page + 0xffc;
            for t in DIRECT {
                let word = 0x5800_0000 | (((label - guest) / 4) as u32) << 5 | t;
                for displaced in [false, true] {
                    assert_eq!(
                        translated(word, 3, guest, displaced),
                        literal_crossing(
                            label,
                            0xf940_02e0 | t,
                            8,
                            exit_slot(3, guest + 4, displaced)
                        ),
                        "{word:#010x} at {guest:#x} displaced {displaced}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 3 * 3 * 26 * 2);
}

/// A word around a stand-in's access (withheld.rs `FrameAccess`): `ldr/str xT, [x28, #off]` or `mov xT, xN`. The
/// register it writes (none for a store); for an access, imm12's bits 5 to 11 (zero where its 8 bytes are inside the
/// frame's 256), for a move its source; whether it moves.
fn around(w: u32) -> Option<(Option<u32>, u32, bool)> {
    match w & 0xffc0_03e0 {
        0xf900_0380 => return Some((None, (w >> 15) & 0x7f, false)),
        0xf940_0380 => return Some((Some(w & 31), (w >> 15) & 0x7f, false)),
        _ => {}
    }
    (w & 0xffe0_ffe0 == 0xaa00_03e0).then_some((Some(w & 31), (w >> 16) & 31, true))
}

/// withheld.rs `frame_access_means`'s and withheld_access.rs `base_moved`'s hypotheses on the words before and after.
fn around_meets(words: &[u32]) -> bool {
    words.iter().all(|&w| match around(w) {
        Some((rt, past, false)) => rt != Some(28) && past == 0,
        Some((Some(rt), n, true)) => rt != 28 && rt < 31 && n < 31,
        _ => false,
    })
}

/// The hypotheses on the words around a stand-in's access at each bound, by Arm's encodings: a load or a store at the
/// frame's last word (`ldr x1, [x28, #248]` 0xf9407f81, `str x28, [x28, #248]` 0xf9007f9c) and `mov x30, x30`
/// (0xaa1e03fe) meet them; one past the frame (`str x1, [x28, #256]` 0xf9008381), a load into x28 (`ldr x28, [x28]`
/// 0xf940039c), a move into x28 (`mov x28, x0` 0xaa0003fc), into the zero register (`mov xzr, x0` 0xaa0003ff) or from
/// it (`mov x0, xzr` 0xaa1f03e0), and `add x0, x0, #1` (0x91000400), do not.
#[test]
fn the_words_around_meet_exactly_the_hypotheses() {
    for w in [0xf940_7f81, 0xf900_7f9c, 0xaa1e_03fe] {
        assert!(around_meets(&[w]), "{w:#x}");
    }
    for w in [
        0xf900_8381,
        0xf940_039c,
        0xaa00_03fc,
        0xaa00_03ff,
        0xaa1f_03e0,
        0x9100_0400,
    ] {
        assert!(!around_meets(&[w]), "{w:#x}");
    }
}
/// The words around by the fields they fix (withheld.rs `frame_word`: LDR and STR (immediate, unsigned offset), 64 bits,
/// bits 31 to 23 fixed, bit 22 load or store, imm12 in 21 to 10, Rn 28 in 9 to 5, Rt in 4 to 0; `move_word`: ORR
/// (shifted register), 64 bits, C6.2.255, bits 31 to 21 fixed, Rm in 20 to 16, imm6 in 15 to 10, Rn 31 in 9 to 5, Rd
/// in 4 to 0). From `ldr x1, [x28, #8]` (0xf940_0781) and `str x1, [x28, #8]` (0xf900_0781), one bit changed in bits
/// 31 to 23, in Rn or in imm12's bits 5 to 11 does not meet the hypotheses; in bit 22, imm12's bits 0 to 4 or Rt it
/// does. A load into x28 (0xf940_079c) does not; one into a register one bit from 28 does. From `mov x1, x2`
/// (0xaa02_03e1), one bit changed in bits 31 to 21 or 15 to 5 does not; in Rm or Rd it does. A move into x28
/// (0xaa02_03fc) does not; one into a register one bit from 28 does.
#[test]
fn the_words_around_refuse_each_fixed_field_changed() {
    for word in [0xf940_0781u32, 0xf900_0781] {
        assert!(around_meets(&[word]), "{word:#x}");
        for w in [
            one_bit_apart(word, 23, 31),
            one_bit_apart(word, 15, 21),
            one_bit_apart(word, 5, 9),
        ]
        .concat()
        {
            assert!(!around_meets(&[w]), "{w:#x}");
        }
        for w in [
            one_bit_apart(word, 22, 22),
            one_bit_apart(word, 10, 14),
            one_bit_apart(word, 0, 4),
        ]
        .concat()
        {
            assert!(around_meets(&[w]), "{w:#x}");
        }
    }
    let mov = 0xaa02_03e1u32;
    assert!(around_meets(&[mov]));
    for w in [one_bit_apart(mov, 21, 31), one_bit_apart(mov, 5, 15)].concat() {
        assert!(!around_meets(&[w]), "{w:#x}");
    }
    for w in [one_bit_apart(mov, 16, 20), one_bit_apart(mov, 0, 4)].concat() {
        assert!(around_meets(&[w]), "{w:#x}");
    }
    for into_28 in [0xf940_079cu32, 0xaa02_03fc] {
        assert!(!around_meets(&[into_28]), "{into_28:#x}");
        for w in one_bit_apart(into_28, 0, 4) {
            assert!(around_meets(&[w]), "{w:#x}");
        }
    }
}

/// rest.rs `literal_crossing`'s moves of the label into x23 for every bit of each half (MOVZ and MOVK: imm16 in bits
/// 20 to 5): a label of all ones, and one of a 1 in each half.
#[test]
fn the_literal_moves_carry_every_bit_of_each_half() {
    for (label, moves) in [
        (0xffff_ffff_ffff, [0xd29f_fff7, 0xf2bf_fff7, 0xf2df_fff7]),
        (0x0001_0001_0001, [0xd280_0037, 0xf2a0_0037, 0xf2c0_0037]),
    ] {
        assert_eq!(
            literal_crossing(label, 0xf940_02e0, 8, 0)[..3],
            moves,
            "{label:#x}"
        );
    }
}

fn base_moved(before: &[u32], bb: u32) -> bool {
    let rt = |w: u32| around(w).expect("a word around").0;
    if bb == 24 {
        return before.iter().all(|&w| rt(w) != Some(24));
    }
    let Some(j) = before
        .iter()
        .position(|&w| around(w) == Some((Some(bb), 24, true)))
    else {
        return false;
    };
    before[..j]
        .iter()
        .all(|&w| rt(w) != Some(24) && rt(w) != Some(bb))
        && before[j + 1..].iter().all(|&w| rt(w) != Some(bb))
}
fn stand_in_registers(n: u32, t: u32, store: bool, bb: u32, c: u32) -> bool {
    n < 31
        && n != 23
        && n != c
        && bb < 31
        && ![23, 28, c].contains(&bb)
        && c < 31
        && ![23, 24, 28].contains(&c)
        && t < 32
        && (store || t != 28)
}

/// withheld_access.rs `byte_stand_in` and `wide_stand_in`.
/// The access is (N, T, whether it stores, the offset), the registers (bb, c).
type Access = (u32, u32, bool, u32);

fn byte_stand_in(
    before: &[u32],
    (n, t, store, _): Access,
    (bb, c): (u32, u32),
    after: &[u32],
    slot: u64,
) -> Vec<u32> {
    let al = after.len() as u32;
    let cut = (if store { 0x3820_4800 } else { 0x3860_4800 }) | n << 16 | bb << 5 | t;
    [
        before.to_vec(),
        vec![
            0xd360_dc00 | n << 5 | c,
            0xb500_0000 | (al + 6) << 5 | c,
            cut,
        ],
        after.to_vec(),
        exit_words(slot),
        vec![0xd260_0000 | bb << 5 | c, 0x397f_fc1f | c << 5, 0],
    ]
    .concat()
}
fn wide_stand_in(
    before: &[u32],
    (n, t, store, off): Access,
    (bb, c): (u32, u32),
    after: &[u32],
    slot: u64,
) -> Vec<u32> {
    let al = after.len() as u32;
    let cbnz = 0xb500_0000 | (al + 9) << 5 | c;
    let access = (if store { 0xf900_02e0 } else { 0xf940_02e0 }) | (off / 8) << 10 | t;
    let probes = if store {
        vec![
            0x383f_001f | c << 5,
            0x9100_1c00 | c << 5 | c,
            0x383f_001f | c << 5,
            back(al + 17),
        ]
    } else {
        vec![0x3940_001f | c << 5, 0x3940_1c1f | c << 5, back(al + 16)]
    };
    [
        before.to_vec(),
        vec![
            0xd360_dc00 | n << 5 | c,
            cbnz,
            0x8b20_4017 | n << 16 | bb << 5,
            0x9240_0800 | n << 5 | c,
            cbnz,
            access,
        ],
        after.to_vec(),
        exit_words(slot),
        vec![
            0xd260_0000 | bb << 5 | c,
            0x397f_fc1f | c << 5,
            0,
            0x9100_02e0 | (off + 7) << 10 | c,
            0x927d_2000 | c << 5 | c,
            0xb400_0040 | c,
            back(al + 11),
            0xd280_0000 | off << 5 | c,
            0x8b20_62e0 | c << 16 | c,
        ],
        probes,
    ]
    .concat()
}

/// The stand-in piece a load or store's words are, read from them, with its parameters checked against the proof's
/// hypotheses: the words before, the core (whose check gives N and c, whose cut gives bb, whose access gives T and the
/// offset), the words after, then the whole piece rebuilt from the proof's shape must equal the words.
fn is_stand_in(words: &[u32], wide: bool, store: bool, exit: u64) -> Result<(), String> {
    let b = words
        .iter()
        .position(|&w| around(w).is_none())
        .ok_or("no core")?;
    let (before, rest) = words.split_at(b);
    let check = rest[0];
    if check & 0xffff_fc00 != 0xd360_dc00 {
        return Err(format!("no check at {b}: {check:#010x}"));
    }
    let (n, c) = ((check >> 5) & 31, check & 31);
    let (bb, t, off, core) = if wide {
        let (cut, access) = (rest[2], rest[5]);
        (
            (cut >> 5) & 31,
            access & 31,
            ((access >> 10) & 0xfff) * 8,
            6,
        )
    } else {
        let cut = rest[2];
        ((cut >> 5) & 31, cut & 31, 0, 3)
    };
    let al = rest[core..]
        .iter()
        .position(|&w| around(w).is_none())
        .ok_or("no exit")?;
    let after = &rest[core..core + al];
    if !(around_meets(before) && around_meets(after)) {
        return Err("a word around breaks the hypotheses".into());
    }
    if !base_moved(before, bb) {
        return Err(format!("the base does not reach x{bb}"));
    }
    if !stand_in_registers(n, t, store, bb, c) || (wide && off + 7 >= 4096) {
        return Err(format!("registers n {n} t {t} bb {bb} c {c} off {off}"));
    }
    let shape = if wide {
        wide_stand_in(before, (n, t, store, off), (bb, c), after, exit)
    } else {
        byte_stand_in(before, (n, t, store, 0), (bb, c), after, exit)
    };
    if shape == words {
        Ok(())
    } else {
        Err(format!("not the shape: {shape:08x?}"))
    }
}

#[test]
fn every_load_and_store_naming_a_withheld_register_is_a_stand_in_piece() {
    let mut checked = 0;
    let others = [0, 9, 30];
    for withheld in WITHHELD {
        for other in others {
            for (n, t) in [(withheld, other), (other, withheld), (withheld, withheld)] {
                for store in [false, true] {
                    // ldrb/strb wT, [xN] and ldr/str xT, [xN, #off].
                    let mut cases = vec![(
                        false,
                        (if store { 0x3900_0000 } else { 0x3940_0000 }) | n << 5 | t,
                    )];
                    for off in [0u32, 8, 256, 4088] {
                        let word = (if store { 0xf900_0000 } else { 0xf940_0000 })
                            | (off / 8) << 10
                            | n << 5
                            | t;
                        cases.push((true, word));
                    }
                    for (wide, word) in cases {
                        for displaced in [false, true] {
                            let words = translated(word, 3, GUEST, displaced);
                            if let Err(why) =
                                is_stand_in(&words, wide, store, exit_slot(3, GUEST + 4, displaced))
                            {
                                panic!("{word:#010x} displaced {displaced}: {why}: {words:08x?}");
                            }
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 5 * 3 * 3 * 2 * 5 * 2);
}

#[test]
fn a_plain_access_at_an_offset_is_the_stand_in_piece_with_nothing_around() {
    // The stand-in proof with no words around is the piece of an access naming no withheld register.
    let mut checked = 0;
    for n in DIRECT {
        for t in DIRECT.into_iter().chain([31]) {
            for store in [false, true] {
                if !store && t == 31 {
                    continue;
                }
                for off in [8u32, 4088] {
                    let word = (if store { 0xf900_0000 } else { 0xf940_0000 })
                        | (off / 8) << 10
                        | n << 5
                        | t;
                    for displaced in [false, true] {
                        assert_eq!(
                            translated(word, 3, GUEST, displaced),
                            wide_stand_in(
                                &[],
                                (n, t, store, off),
                                (24, 15),
                                &[],
                                exit_slot(3, GUEST + 4, displaced)
                            ),
                            "{word:#010x} displaced {displaced}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 26 * (27 + 26) * 2 * 2);
}

#[test]
fn a_literal_past_the_window_is_the_mark_and_never_a_load() {
    // A literal from 4 GiB up (within the 1 MiB a literal reaches) faults as the guest's load would: the piece starts
    // with the mark (carry.rs `outside_words`), never with a load cut into the window. What follows the mark (the way
    // to the next instruction) is never reached. A test that the window's top is 4 GiB and not 8.
    let mark = [0xd260_030f, 0x397f_fdff, 0];
    let mut checked = 0;
    for guest in [0xffff_f000u64, 0xfff0_0004, 0xffff_fffc] {
        for label in [0x1_0000_0000u64, 0x1_0000_0008, 0x1_0000_0ff8] {
            let Some(distance) = label.checked_sub(guest).filter(|&d| d < 1 << 20) else {
                continue;
            };
            for (opc, t) in [(0x5800_0000u32, 0u32), (0x1800_0000, 7), (0x9c00_0000, 1)] {
                let word = opc | ((distance / 4) as u32) << 5 | t;
                for displaced in [false, true] {
                    assert_eq!(
                        translated(word, 3, guest, displaced)[..3],
                        mark,
                        "{word:#010x} at {guest:#x} displaced {displaced}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 7 * 3 * 2);
}
