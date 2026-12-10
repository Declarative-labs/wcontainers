//! The helpers more than one test file uses: one helper for each definition of the statement they stand in for (and
//! one for Arm's rule of a counted event). No test file writes its own copy. Each is tested here from the documented
//! encoding or the definition's text, with words written by hand, never from the helper's own constants.

use wcontainers_arm64::way::SLOT_BITS;

use super::one_bit::one_bit_apart;

/// copy.rs `exit_words`: `movz x23, #h0`, `movk x23, #h1, lsl #16`, `movk x23, #h2, lsl #32`, `br x23` (MOVZ and MOVK,
/// C6.2.239 and C6.2.238: hw in bits 22 to 21, imm16 in 20 to 5, Rd in 4 to 0).
pub fn exit_words(slot: u64) -> [u32; 4] {
    let half = |k: u32| (((slot >> (16 * k)) & 0xffff) as u32) << 5;
    [
        0xd280_0017 + half(0),
        0xf2a0_0017 + half(1),
        0xf2c0_0017 + half(2),
        0xd61f_02e0,
    ]
}

/// The exit's words for every bit of each half: an address of all ones, and one of a 1 in each half.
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

/// The entry slot of guest address `guest` (copy.rs `exit_slot`, statement.rs `slot_table`): 2^46 plus four bytes a
/// guest word, plus four times the base of slot `slot` (`slot << SLOT_BITS`) unless displaced.
pub fn exit_slot(slot: u16, guest: u64, displaced: bool) -> u64 {
    let table = if displaced {
        1 << 46
    } else {
        (1 << 46) + (u64::from(slot) << SLOT_BITS) * 4
    };
    table + guest * 4
}

/// The pins of withheld.rs at slot 3 (base 0x6_0000_0000) exit from 0x40_1000 to 0x4018_0100_4010 in the window and
/// to 0x4000_0100_4010 displaced (their words, which Verus computes); slot 1 (base 0x2_0000_0000) is 0x08_0000_0000
/// above the table, and guest address 0 is the table itself.
#[test]
fn the_exit_slot_is_the_pins_slot() {
    assert_eq!(exit_slot(3, 0x40_1004, false), 0x4018_0100_4010);
    assert_eq!(exit_slot(3, 0x40_1004, true), 0x4000_0100_4010);
    assert_eq!(exit_slot(1, 0, false), 0x4008_0000_0000);
    assert_eq!(exit_slot(1, 0, true), 0x4000_0000_0000);
}

/// statement.rs `FLOOR_PAGE`: 2^45 + 2^32.
pub const FLOOR_PAGE: u64 = 0x2001_0000_0000;

/// branch.rs `floor_entry`: the floor's entry of call `code`, 16 bytes each.
pub fn floor_entry(code: u64) -> u64 {
    FLOOR_PAGE + 16 * code
}

/// branch.rs `floor_call`: `str x30, [x28, #88]`, `movz x30, #h0`, `movk x30, #h1, lsl #16`, `movk x30, #h2, lsl
/// #32`, `blr x30`.
pub fn floor_call(entry: u64) -> [u32; 5] {
    let half = |k: u32| (((entry >> (16 * k)) & 0xffff) as u32) << 5;
    [
        0xf900_2f9e,
        0xd280_001e + half(0),
        0xf2a0_001e + half(1),
        0xf2c0_001e + half(2),
        0xd63f_03c0,
    ]
}

/// The floor call's words for every bit of each half (an entry of all ones, and one of a 1 in each half), and the
/// call of code 7, entry 2^45 + 2^32 + 112: `movz x30, #112` (0xd2800e1e), `movk x30, #0, lsl #16` (0xf2a0001e),
/// `movk x30, #0x2001, lsl #32` (0xf2c4003e).
#[test]
fn the_floor_call_moves_carry_every_bit_of_each_half() {
    assert_eq!(
        floor_call(0xffff_ffff_ffff),
        [
            0xf900_2f9e,
            0xd29f_fffe,
            0xf2bf_fffe,
            0xf2df_fffe,
            0xd63f_03c0
        ]
    );
    assert_eq!(
        floor_call(0x0001_0001_0001),
        [
            0xf900_2f9e,
            0xd280_003e,
            0xf2a0_003e,
            0xf2c0_003e,
            0xd63f_03c0
        ]
    );
    assert_eq!(
        floor_call(floor_entry(7)),
        [
            0xf900_2f9e,
            0xd280_0e1e,
            0xf2a0_001e,
            0xf2c4_003e,
            0xd63f_03c0
        ]
    );
    assert_eq!(floor_entry(0), 0x2001_0000_0000);
    assert_eq!(floor_entry(255), 0x2001_0000_0ff0);
}

/// withheld_access.rs `b_back`, by words: `b` back by `words` words (C6.2.26: bits 31 to 26 000101, imm26 the
/// negative word count).
pub fn back(words: u32) -> u32 {
    0x1800_0000 - words
}

/// `b .-4` is 0x17ffffff, `b .-44` 0x17fffff5, and the farthest back, 2^25 words, 0x16000000.
#[test]
fn back_is_the_arm_encoding() {
    assert_eq!(
        [back(1), back(11), back(0x200_0000)],
        [0x17ff_ffff, 0x17ff_fff5, 0x1600_0000]
    );
}

/// branch.rs `resumes`: FloatBefore, FloatAfter and LastTarget, as the floor's entries number them.
pub fn resumes(code: i64) -> bool {
    code == 3 || code == 4 || code == 8
}

/// branch.rs `resumes` names entries 3, 4 and 8 and no other.
#[test]
fn resumes_names_entries_3_4_and_8() {
    let named: Vec<i64> = (-1..300).filter(|&c| resumes(c)).collect();
    assert_eq!(named, vec![3, 4, 8]);
}

/// compose.rs `add_x23_index`: `add x23, x23, xT, uxtx #2` (ADD (extended register), C6.2.4: option 011 in bits 15 to
/// 13, imm3 2 in 12 to 10, Rm in 20 to 16, Rn and Rd 23).
pub fn add_x23_index(t: i64) -> u32 {
    0x8b20_6af7 + ((t as u32) << 16)
}

/// `add x23, x23, x0, uxtx #2` is 0x8b206af7, with x31 0x8b3f6af7, with x1 0x8b216af7.
#[test]
fn add_x23_index_is_the_arm_encoding() {
    assert_eq!(
        [add_x23_index(0), add_x23_index(31), add_x23_index(1)],
        [0x8b20_6af7, 0x8b3f_6af7, 0x8b21_6af7]
    );
}

/// statement.rs `look_load`: `ldr x23, [x28, #248]`.
pub const LOOK: u32 = 0xf940_7f97;

/// statement.rs `looks_at`: for each word, whether a look in the code starts there: its load, then `cbnz x23`.
pub fn looks(words: &[u32]) -> Vec<bool> {
    (0..words.len())
        .map(|i| {
            words[i] == LOOK
                && words
                    .get(i + 1)
                    .is_some_and(|&w| w & 0xff00_001f == 0xb500_0017)
        })
        .collect()
}

/// statement.rs `looks_at` by hand-written words: `ldr x23, [x28, #248]` (0xf9407f97) then `cbnz x23, .+24`
/// (0xb50000d7) starts a look; the load before `cbz x23` (0xb40000d7) or `add x0, x0, #1` (0x91000400), `cbnz x23`
/// after another word, and the load last, do not. By the fields it fixes: the load whole, and of `cbnz x23` (C6.2.47:
/// sf, 011010 and op in bits 31 to 24, imm19 in 23 to 5, Rt in 4 to 0) all but imm19: with any one bit of the load
/// changed, or one of the `cbnz`'s bits 31 to 24 (`cbnz w23` 0x3500_00d7, `cbz x23`) or of its Rt (`cbnz x22`
/// 0xb500_00d6), there is no look; with one bit of imm19 changed there is.
#[test]
fn a_look_is_the_flags_load_then_cbnz_x23() {
    assert_eq!(
        looks(&[0x9100_0400, 0xf940_7f97, 0xb500_00d7]),
        [false, true, false]
    );
    assert_eq!(looks(&[0xf940_7f97, 0xb400_00d7]), [false, false]);
    assert_eq!(looks(&[0xf940_7f97, 0x9100_0400]), [false, false]);
    assert_eq!(looks(&[0x9100_0400, 0xb500_00d7]), [false, false]);
    assert_eq!(looks(&[0xf940_7f97]), [false]);
    let (load, cbnz) = (0xf940_7f97u32, 0xb500_00d7u32);
    for w in one_bit_apart(load, 0, 31) {
        assert_eq!(looks(&[w, cbnz]), [false, false], "{w:#x}");
    }
    for w in [
        one_bit_apart(cbnz, 24, 31),
        one_bit_apart(cbnz, 0, 4),
        vec![0x3500_00d7, 0xb500_00d6],
    ]
    .concat()
    {
        assert_eq!(looks(&[load, w]), [false, false], "{w:#x}");
    }
    for w in one_bit_apart(cbnz, 5, 23) {
        assert_eq!(looks(&[load, w]), [true, false], "{w:#x}");
    }
}

/// A word around a stand-in's access or instruction (withheld.rs `FrameAccess`): `ldr/str xT, [x28, #off]` or `mov
/// xT, xN`. The register it writes (none for a store); for an access, imm12's bits 5 to 11 (zero where its 8 bytes are
/// inside the frame's 256), for a move its source; whether it moves.
pub fn around(w: u32) -> Option<(Option<u32>, u32, bool)> {
    match w & 0xffc0_03e0 {
        0xf900_0380 => return Some((None, (w >> 15) & 0x7f, false)),
        0xf940_0380 => return Some((Some(w & 31), (w >> 15) & 0x7f, false)),
        _ => {}
    }
    (w & 0xffe0_ffe0 == 0xaa00_03e0).then_some((Some(w & 31), (w >> 16) & 31, true))
}

/// withheld.rs `frame_access_means` on each word: an access inside the frame's 256 bytes loading no x28, or a move
/// into neither x28 nor the zero register and from no zero register (`f.rt < 31 && f.off < 31`).
pub fn around_meets(words: &[u32]) -> bool {
    words.iter().all(|&w| match around(w) {
        Some((rt, past, false)) => rt != Some(28) && past == 0,
        Some((Some(rt), n, true)) => rt != 28 && rt < 31 && n < 31,
        _ => false,
    })
}

/// withheld.rs `frame_access_means` at each bound, by Arm's encodings: a load or a store at the frame's last word
/// (`ldr x1, [x28, #248]` 0xf9407f81, `str x28, [x28, #248]` 0xf9007f9c), `mov x30, x30` (0xaa1e03fe) and the empty
/// sequence meet it; one past the frame (`str x1, [x28, #256]` 0xf9008381), a load into x28 (`ldr x28, [x28]`
/// 0xf940039c), a move into x28 (`mov x28, x0` 0xaa0003fc), into the zero register (`mov xzr, x0` 0xaa0003ff, `mov
/// xzr, x24` 0xaa1803ff) or from it (`mov x0, xzr` 0xaa1f03e0, `mov x29, xzr` 0xaa1f03fd), and `add x0, x0, #1`
/// (0x91000400), do not, alone or after a word that meets it.
#[test]
fn the_words_around_meet_exactly_the_hypotheses() {
    assert!(around_meets(&[]));
    for w in [0xf940_7f81, 0xf900_7f9c, 0xaa1e_03fe] {
        assert!(around_meets(&[w]), "{w:#x}");
    }
    for w in [
        0xf900_8381,
        0xf940_039c,
        0xaa00_03fc,
        0xaa00_03ff,
        0xaa18_03ff,
        0xaa1f_03e0,
        0xaa1f_03fd,
        0x9100_0400,
    ] {
        assert!(!around_meets(&[w]), "{w:#x}");
        assert!(!around_meets(&[0xaa1e_03fe, w]), "{w:#x} second");
    }
}

/// What `around` reads, by Arm's encodings: `str x1, [x28, #8]` (0xf9000781) writes nothing, imm12's bits 5 to 11
/// are 0; `ldr x30, [x28, #32760]` (0xf97fff9e) writes x30, bits 5 to 11 all ones (0x7f); `mov x29, x24` (0xaa1803fd)
/// writes x29 from x24; `ldr x1, [x27, #8]` (0xf9400761) and `add x0, x0, #1` are no word around.
#[test]
fn around_reads_the_fields_of_each_word() {
    assert_eq!(around(0xf900_0781), Some((None, 0, false)));
    assert_eq!(around(0xf97f_ff9e), Some((Some(30), 0x7f, false)));
    assert_eq!(around(0xaa18_03fd), Some((Some(29), 24, true)));
    assert_eq!(around(0xf940_0761), None);
    assert_eq!(around(0x9100_0400), None);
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

/// Whether the guest word at `at` is an event the count counts, from the Arm ARM's encodings: `bl`, `blr`, `br`, `ret`,
/// and `b`, `b.cond`, `cbz`, `cbnz`, `tbz` and `tbnz` whose target is at or below `at`.
pub fn is_event(word: u32, at: u64) -> bool {
    let signed =
        |field: u32, bits: u32| i64::from(((field << (32 - bits)) as i32) >> (32 - bits)) * 4;
    let back = |by: i64| at.wrapping_add_signed(by) <= at;
    match word {
        w if w & 0xfc00_0000 == 0x9400_0000 => true,
        w if w & 0xffff_fc1f == 0xd63f_0000 || w & 0xffff_fc1f == 0xd61f_0000 => true,
        w if w & 0xffff_fc1f == 0xd65f_0000 => true,
        w if w & 0xfc00_0000 == 0x1400_0000 => back(signed(w & 0x03ff_ffff, 26)),
        w if w & 0xff00_0010 == 0x5400_0000 || w & 0x7e00_0000 == 0x3400_0000 => {
            back(signed(w >> 5 & 0x7_ffff, 19))
        }
        w if w & 0x7e00_0000 == 0x3600_0000 => back(signed(w >> 5 & 0x3fff, 14)),
        _ => false,
    }
}

/// [`is_event`] at the targets that tell its rule from its neighbours: a branch to its own word counts, to the next
/// does not; `b` forward by 2 to the 24th words (bit 24 of imm26 set, bit 25 clear) from 0x10000000 does not; `b` back
/// 2 words from address 8 reaches address 0 and counts; `b.eq` and `tbz` back one word count, forward one do not.
#[test]
fn an_event_is_a_branch_to_its_own_word_or_below() {
    for (word, at, event) in [
        (0x1400_0000, 0x40_1000, true),
        (0x1400_0001, 0x40_1000, false),
        (0x1500_0000, 0x1000_0000, false),
        (0x17ff_ffff, 0x40_1000, true),
        (0x17ff_fffe, 8, true),
        (0x54ff_ffe0, 0x40_1000, true),
        (0x5400_0020, 0x40_1000, false),
        (0x3607_ffe0, 0x40_1000, true),
        (0x3600_0020, 0x40_1000, false),
        (0x9400_0001, 0x40_1000, true),
    ] {
        assert_eq!(is_event(word, at), event, "{word:#010x} at {at:#x}");
    }
}
