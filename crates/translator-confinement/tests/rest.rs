//! The pieces of `statement/rest.rs` and `statement/withheld_access.rs` are the ones the translator emits.
//!
//! - Each pin of those files (a `pin_*` line: the piece's function and arguments, and the words Verus computes it
//!   to) is, byte for byte, what the translator emits for the guest instruction this file names for it.
//! - The same shapes, written here from the proofs' functions, are what it emits for every register, offset and slot
//!   swept below, and every load and store naming a withheld register is a stand-in piece whose parameters meet the
//!   proof's hypotheses.

mod one_bit;
mod shapes;

use one_bit::one_bit_apart;
use shapes::{around, around_meets, back, exit_slot, exit_words, floor_call, floor_entry};
use wcontainers_arm64::way::Kept;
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

/// rest.rs `stack_pair_post`.
fn stack_pair_post(word: u32, store: bool, slot: u64) -> Vec<u32> {
    let probes = if store {
        vec![0x383f_02ff, 0x9100_7ef7, 0x383f_02ff, back(13)]
    } else {
        vec![0x3940_02ff, 0x3940_7eff, back(12)]
    };
    [
        vec![0x9100_7ff7, 0x927b_1af7, 0xb400_00d7, word],
        exit_words(slot).to_vec(),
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
        exit_words(slot).to_vec(),
        vec![0x1400_0004, 0xd260_030f, 0x397f_fdff, 0],
        floor_call(floor_entry(6)).to_vec(),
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
        exit_words(slot).to_vec(),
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
        exit_words(slot).to_vec(),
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

/// withheld_access.rs `base_moved` over the words before (each a word around): for the base x24, no word before
/// writes x24; else one word `j` is `mov xbb, x24`, no word before it writes x24 or `bb`, and none after it writes
/// `bb`.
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

/// withheld_access.rs `base_moved` at each of its conjuncts, by Arm's encodings (`str x29, [x28, #152]` 0xf9004f9d,
/// `str x24, [x28, #136]` 0xf9004798, `ldr x24, [x28, #136]` 0xf9404798, `ldr x29, [x28, #152]` 0xf9404f9d, `mov x29,
/// x24` 0xaa1803fd, `mov x30, x24` 0xaa1803fe, `mov x29, x1` 0xaa0103fd, `mov x24, x29` 0xaa1d03f8). The base x24:
/// kept by no words, by stores, not by a load into x24 or a move into it. The base moved to x29: by the move alone, or
/// with stores before and x24 written after (the pin `wide_stand_in_store_x24`'s words); not with no move, a move from
/// x1, a move into x30, x24 or x29 written before the move, x29 written after it, or the move twice.
#[test]
fn the_base_reaches_its_register_exactly_as_base_moved_says() {
    let (str29, str24, ldr24, ldr29) = (0xf900_4f9d, 0xf900_4798, 0xf940_4798, 0xf940_4f9d);
    let (mov29, mov30, mov29_1, mov24_29) = (0xaa18_03fd, 0xaa18_03fe, 0xaa01_03fd, 0xaa1d_03f8);
    for (before, holds) in [
        (vec![], true),
        (vec![str29, str24], true),
        (vec![ldr24], false),
        (vec![str29, ldr24], false),
        (vec![mov24_29], false),
    ] {
        assert_eq!(base_moved(&before, 24), holds, "x24 {before:08x?}");
    }
    for (before, holds) in [
        (vec![mov29], true),
        (vec![str29, mov29, ldr24], true),
        (vec![str24, mov29, mov24_29], true),
        (vec![], false),
        (vec![str29], false),
        (vec![mov29_1], false),
        (vec![mov30], false),
        (vec![ldr24, mov29], false),
        (vec![ldr29, mov29], false),
        (vec![mov29, ldr29], false),
        (vec![mov29, mov29], false),
    ] {
        assert_eq!(base_moved(&before, 29), holds, "x29 {before:08x?}");
    }
}

/// withheld_access.rs `stand_in_registers`: the registers `c` and `bb` apart and neither x23 nor x28 (`c` not x24
/// either), the address register `n` neither x23 nor `c`, each below 31, a load into any register but x28.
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

/// withheld_access.rs `stand_in_registers` at each conjunct, from x1, a load into x0, the base x24 and the check x15:
/// refused with `n` 31, 23 or 15 (`c`); `bb` 31, 23, 28 or 15; `c` 31, 23, 24 (the base then x29) or 28; T 32; a load
/// into x28. Taken with a store of x28, a load into the zero register, and `n`, `bb` or `c` 30.
#[test]
fn the_stand_in_registers_are_exactly_the_definition_s() {
    assert!(stand_in_registers(1, 0, false, 24, 15));
    for (n, t, store, bb, c) in [
        (31, 0, false, 24, 15),
        (23, 0, false, 24, 15),
        (15, 0, false, 24, 15),
        (1, 0, false, 31, 15),
        (1, 0, false, 23, 15),
        (1, 0, false, 28, 15),
        (1, 0, false, 15, 15),
        (1, 0, false, 24, 31),
        (1, 0, false, 24, 23),
        (1, 0, false, 29, 24),
        (1, 0, false, 24, 28),
        (1, 32, true, 24, 15),
        (1, 28, false, 24, 15),
    ] {
        assert!(
            !stand_in_registers(n, t, store, bb, c),
            "n {n} t {t} store {store} bb {bb} c {c}"
        );
    }
    for (n, t, store, bb, c) in [
        (1, 28, true, 24, 15),
        (1, 31, false, 24, 15),
        (30, 0, false, 24, 15),
        (1, 0, false, 30, 15),
        (1, 0, false, 24, 30),
    ] {
        assert!(
            stand_in_registers(n, t, store, bb, c),
            "n {n} t {t} store {store} bb {bb} c {c}"
        );
    }
}

/// withheld_access.rs `byte_stand_in` and `wide_stand_in`: the access is (N, T, whether it stores) and for the
/// doubleword the offset, the registers (bb, c).
type Access = (u32, u32, bool, u32);

fn byte_stand_in(
    before: &[u32],
    (n, t, store): (u32, u32, bool),
    (bb, c): (u32, u32),
    after: &[u32],
    slot: u64,
) -> Vec<u32> {
    let al = after.len() as u32;
    let cut = (if store { 0x3820_4800 } else { 0x3860_4800 }) + (n << 16) + (bb << 5) + t;
    [
        before.to_vec(),
        vec![
            0xd360_dc00 + (n << 5) + c,
            0xb500_0000 + ((al + 6) << 5) + c,
            cut,
        ],
        after.to_vec(),
        exit_words(slot).to_vec(),
        vec![0xd260_0000 + (bb << 5) + c, 0x397f_fc1f + (c << 5), 0],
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
    let cbnz = 0xb500_0000 + ((al + 9) << 5) + c;
    let access = (if store { 0xf900_02e0 } else { 0xf940_02e0 }) + ((off / 8) << 10) + t;
    let probes = if store {
        vec![
            0x383f_001f + (c << 5),
            0x9100_1c00 + (c << 5) + c,
            0x383f_001f + (c << 5),
            back(al + 17),
        ]
    } else {
        vec![
            0x3940_001f + (c << 5),
            0x3940_1c1f + (c << 5),
            back(al + 16),
        ]
    };
    [
        before.to_vec(),
        vec![
            0xd360_dc00 + (n << 5) + c,
            cbnz,
            0x8b20_4017 + (n << 16) + (bb << 5),
            0x9240_0800 + (n << 5) + c,
            cbnz,
            access,
        ],
        after.to_vec(),
        exit_words(slot).to_vec(),
        vec![
            0xd260_0000 + (bb << 5) + c,
            0x397f_fc1f + (c << 5),
            0,
            0x9100_02e0 + ((off + 7) << 10) + c,
            0x927d_2000 + (c << 5) + c,
            0xb400_0040 + c,
            back(al + 11),
            0xd280_0000 + (off << 5) + c,
            0x8b20_62e0 + (c << 16) + c,
        ],
        probes,
    ]
    .concat()
}

/// Why [`is_stand_in`] refuses words: no word that is not a word around, no check where the core starts, no exit after
/// the words after, a word around that breaks withheld.rs's hypotheses, a base that does not reach its register, the
/// registers, the offset, or the words are not the proof's shape for what they name.
#[derive(Debug, PartialEq)]
enum Refusal {
    NoCore,
    NoCheck,
    NoExit,
    Around,
    Base,
    Registers,
    Offset,
    Shape,
}

/// The stand-in piece a load or store's words are, read from them, with its parameters checked against the proof's
/// hypotheses: the words before, the core (whose check gives N and c, whose cut gives bb, whose access gives T and the
/// offset), the words after, then the whole piece rebuilt from the proof's shape must equal the words.
fn is_stand_in(words: &[u32], wide: bool, store: bool, exit: u64) -> Result<(), Refusal> {
    let b = words
        .iter()
        .position(|&w| around(w).is_none())
        .ok_or(Refusal::NoCore)?;
    let (before, rest) = words.split_at(b);
    let check = rest[0];
    if check & 0xffff_fc00 != 0xd360_dc00 {
        return Err(Refusal::NoCheck);
    }
    let (n, c) = ((check >> 5) & 31, check & 31);
    // The doubleword's access, word 5 of the core, names T and imm12; the byte's cut, word 2, names T.
    let (bb, t, imm12, core) = if wide {
        let (cut, access) = (rest[2], rest[5]);
        (
            (cut >> 5) & 31,
            access & 31,
            Some((access >> 10) & 0xfff),
            6,
        )
    } else {
        let cut = rest[2];
        ((cut >> 5) & 31, cut & 31, None, 3)
    };
    let al = rest[core..]
        .iter()
        .position(|&w| around(w).is_none())
        .ok_or(Refusal::NoExit)?;
    let after = &rest[core..core + al];
    if !(around_meets(before) && around_meets(after)) {
        return Err(Refusal::Around);
    }
    if !base_moved(before, bb) {
        return Err(Refusal::Base);
    }
    if !stand_in_registers(n, t, store, bb, c) {
        return Err(Refusal::Registers);
    }
    // `off + 7 < 4096` with `off` eight times imm12: imm12 below 512.
    if imm12.is_some_and(|i| i >= 512) {
        return Err(Refusal::Offset);
    }
    let shape = match imm12 {
        Some(i) => wide_stand_in(before, (n, t, store, i * 8), (bb, c), after, exit),
        None => byte_stand_in(before, (n, t, store), (bb, c), after, exit),
    };
    if shape == words {
        Ok(())
    } else {
        Err(Refusal::Shape)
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
                                panic!("{word:#010x} displaced {displaced}: {why:?}: {words:08x?}");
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

/// [`is_stand_in`] at each hypothesis of withheld_access.rs's stand-in proofs, with the refusal each gives. The pins
/// `wide_stand_in_store_x24` (`str x24, [x1, #8]`: N 1, T 24, bb 29, c 15) and `byte_stand_in_load_w23` (`ldrb w23,
/// [x0]` stood in by w1: N 0, T 1, bb 24, c 15), their words as Verus computes them, are stand-in pieces. Each is
/// refused with one word changed so that a hypothesis breaks: a word before or after one past the frame (`ldr x24, [x28,
/// #256]` 0xf9408398, `str x24, [x28, #256]` 0xf9008398); the base not moved (`mov x29, x1` 0xaa0103fd) or the moved
/// base written again (`ldr x29, [x28, #152]` 0xf9404f9d); the byte cut's load into x28 (`ldrb w28, [x24, w0, uxtw]`
/// 0x38604b1c); the check register x23 (each word naming c: `ubfx x23, x0, #32, #24` 0xd360dc17, `cbnz x23, .+32`
/// 0xb5000117, `eor x23, x24, #2^32` 0xd2600317, `ldrb wzr, [x23, #4095]` 0x397ffeff); the check (`ubfx`, UBFM: bits 31
/// to 10 fixed) with one bit changed; the store read as a load; a word of the exit changed. With every word a word
/// around there is no core, and with the byte piece cut before its exit no exit. The doubleword piece at offset 4088
/// is taken and at 4096, 8192 and 16384 refused (`off + 7 < 4096`; imm12's bits 9, 10 and 11). Pieces of the proof's shape with nothing around and the base x24
/// are taken for N 28, T 2 and c 8 (each field's other bits) and refused for N 23; with `mov x30, x24` (0xaa1803fe)
/// before, bb 30 is taken in both pieces.
#[test]
fn a_stand_in_piece_is_refused_at_each_hypothesis_broken() {
    let all = pins(WITHHELD_ACCESS);
    let pin = |name: &str| {
        all.iter()
            .find(|(n, _)| n == name)
            .expect("the pin")
            .1
            .clone()
    };
    let exit = exit_slot(3, GUEST + 4, false);
    let wide = pin("pin_wide_stand_in_store_x24");
    let byte = pin("pin_byte_stand_in_load_w23");
    assert_eq!(is_stand_in(&wide, true, true, exit), Ok(()));
    assert_eq!(is_stand_in(&byte, false, false, exit), Ok(()));
    let changed = |words: &[u32], at: &[(usize, u32)]| {
        let mut words = words.to_vec();
        for &(k, w) in at {
            words[k] = w;
        }
        words
    };
    for (at, refusal) in [
        (vec![(2, 0xf940_8398)], Refusal::Around),
        (vec![(9, 0xf900_8398)], Refusal::Around),
        (vec![(1, 0xaa01_03fd)], Refusal::Base),
        (vec![(2, 0xf940_4f9d)], Refusal::Base),
        (vec![(13, 0xf2a0_2037)], Refusal::Shape),
    ] {
        let words = changed(&wide, &at);
        assert_eq!(
            is_stand_in(&words, true, true, exit),
            Err(refusal),
            "{at:x?}"
        );
    }
    for w in one_bit_apart(wide[3], 10, 31) {
        let words = changed(&wide, &[(3, w)]);
        assert_eq!(
            is_stand_in(&words, true, true, exit),
            Err(Refusal::NoCheck),
            "{w:#x}"
        );
    }
    assert_eq!(is_stand_in(&wide, true, false, exit), Err(Refusal::Shape));
    for at in [
        vec![(4, 0x3860_4b1c)],
        vec![
            (2, 0xd360_dc17),
            (3, 0xb500_0117),
            (11, 0xd260_0317),
            (12, 0x397f_feff),
        ],
    ] {
        let words = changed(&byte, &at);
        assert_eq!(
            is_stand_in(&words, false, false, exit),
            Err(Refusal::Registers),
            "{at:x?}"
        );
    }
    let frame = [0xf900_4f9d, 0xaa18_03fd, 0xf940_4798, 0xf900_4798];
    assert_eq!(is_stand_in(&frame, true, true, exit), Err(Refusal::NoCore));
    assert_eq!(
        is_stand_in(&byte[..7], false, false, exit),
        Err(Refusal::NoExit)
    );
    let (before, after) = (&wide[..3], &wide[9..12]);
    let at = |off: u32| wide_stand_in(before, (1, 24, true, off), (29, 15), after, exit);
    assert_eq!(is_stand_in(&at(4088), true, true, exit), Ok(()));
    for off in [4096, 8192, 16384] {
        assert_eq!(
            is_stand_in(&at(off), true, true, exit),
            Err(Refusal::Offset),
            "{off}"
        );
    }
    let bare = |(n, t, bb, c): (u32, u32, u32, u32)| {
        (
            wide_stand_in(&[], (n, t, false, 8), (bb, c), &[], exit),
            byte_stand_in(&[], (n, t, false), (bb, c), &[], exit),
        )
    };
    for (registers, holds) in [
        ((28, 2, 24, 8), Ok(())),
        ((23, 2, 24, 8), Err(Refusal::Registers)),
    ] {
        let (wide, byte) = bare(registers);
        assert_eq!(
            is_stand_in(&wide, true, false, exit),
            holds,
            "{registers:?}"
        );
        assert_eq!(
            is_stand_in(&byte, false, false, exit),
            holds,
            "{registers:?}"
        );
    }
    let moved = [0xaa18_03fe];
    let bb30 = wide_stand_in(&moved, (28, 2, false, 8), (30, 8), &[], exit);
    assert_eq!(is_stand_in(&bb30, true, false, exit), Ok(()));
    let bb30 = byte_stand_in(&moved, (28, 2, false), (30, 8), &[], exit);
    assert_eq!(is_stand_in(&bb30, false, false, exit), Ok(()));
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
