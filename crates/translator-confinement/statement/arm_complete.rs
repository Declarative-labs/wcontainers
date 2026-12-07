//! THE ROW LIST IS COMPLETE: every word to which the model's integer decode (`decoded_integer`, the integer family of
//! Arm's encoding index) gives an operation holds an integer row of arm_rows.rs, or is one of the encodings
//! [`outside_rows`] names; no word is both ([`lemma_integer_rows_complete`]). So a row dropped from the list, or a row
//! narrowed, leaves words of the decode in neither and fails the proof; a row listed twice fails arm_step.rs
//! `lemma_rows_apart`.
//!
//! The proof goes through the word's bits: [`class_bits`] is the decode's case analysis written over `w`'s fields
//! ([`lemma_decoded_class`] proves it the model's own), and arm_rows.rs `lemma_partition_bits` has the bit-vector solver
//! split it into the rows' words and [`outside_rows`].
//!
//! THE BRANCH ROWS ARE COMPLETE the same way ([`lemma_branch_rows_complete`]): every word to which the model's branch
//! decode (`decoded_branch`) gives a family holds a branch row, or is one of the encodings [`outside_branch_rows`] names.

use super::*;
use super::arm_step::*;
use super::arm_rows::*;
use super::model::word_bits;
use wcontainers_processor_architecture_arm64::integer::{decoded_data_processing, decoded_integer, one_source, two_source};
use wcontainers_processor_architecture_arm64::branch::decoded_branch;

verus! {

/// THE ENCODINGS OF THE INTEGER DECODE NO ROW HOLDS, from the Arm ARM's decode of each instruction:
/// - Logical (immediate): `if sf == '0' && N != '0' then UNDEFINED`.
/// - Move wide (immediate) MOVN, MOVZ, MOVK: `if sf == '0' && hw<1> == '1' then UNDEFINED`.
/// - Bitfield SBFM, BFM, UBFM: `if sf == '1' && N != '1' then UNDEFINED; if sf == '0' && N != '0' ... then UNDEFINED`.
/// - Extract: `if N != sf then UNDEFINED; if sf == '0' && imms<5> == '1' then UNDEFINED`.
/// - CRC32 and CRC32C: `if sf == '1' && sz != '11' then UNDEFINED; if sf == '0' && sz == '11' then UNDEFINED`.
/// - Data-processing (3 source), SMADDL, SMSUBL, SMULH, UMADDL, UMSUBL, UMULH: 64 bits only (the encoding index's
///   sf 0 with op31 001, 010, 101, 110 is unallocated).
/// - The PSTATE flag writes CFINV, XAFLAG, AXFLAG (MSR (immediate), op2 000, 001, 010): allocated, but not rows: the
///   model's list gives their words to MSR (immediate) as well, so the list's order between the two is the model's.
pub open spec fn outside_rows(w: u32) -> bool {
                w & 0x9fc0_0000u32 == 0x1240_0000u32
                || w & 0xffc0_0000u32 == 0x12c0_0000u32 || w & 0xffc0_0000u32 == 0x52c0_0000u32
                || w & 0xffc0_0000u32 == 0x72c0_0000u32
                || w & 0xffc0_0000u32 == 0x1340_0000u32 || w & 0xffc0_0000u32 == 0x3340_0000u32
                || w & 0xffc0_0000u32 == 0x5340_0000u32 || w & 0xffc0_0000u32 == 0x9300_0000u32
                || w & 0xffc0_0000u32 == 0xb300_0000u32 || w & 0xffc0_0000u32 == 0xd300_0000u32
                || w & 0xffe0_8000u32 == 0x1380_8000u32 || w & 0xffe0_0000u32 == 0x13c0_0000u32
                || w & 0xffe0_0000u32 == 0x9380_0000u32
                || w & 0xffe0_fc00u32 == 0x1ac0_4c00u32 || w & 0xffe0_fc00u32 == 0x1ac0_5c00u32
                || w & 0xffe0_fc00u32 == 0x9ac0_4000u32 || w & 0xffe0_fc00u32 == 0x9ac0_4400u32
                || w & 0xffe0_fc00u32 == 0x9ac0_4800u32 || w & 0xffe0_fc00u32 == 0x9ac0_5000u32
                || w & 0xffe0_fc00u32 == 0x9ac0_5400u32 || w & 0xffe0_fc00u32 == 0x9ac0_5800u32
                || w & 0xffe0_0000u32 == 0x1b20_0000u32 || w & 0xffe0_8000u32 == 0x1b40_0000u32
                || w & 0xffe0_0000u32 == 0x1ba0_0000u32 || w & 0xffe0_8000u32 == 0x1bc0_0000u32
                || w & 0xffff_f0ffu32 == 0xd500_401fu32 || w & 0xffff_f0ffu32 == 0xd500_403fu32
                || w & 0xffff_f0ffu32 == 0xd500_405fu32
}

/// THE MODEL'S INTEGER DECODE OVER THE WORD'S FIELDS: integer.rs `decoded_integer` and `decoded_data_processing`, case
/// by case in their order (op0<28:25>; add/subtract (immediate); logical (immediate); move wide; bitfield; extract;
/// logical (shifted register); add/subtract (shifted and extended register); 2 source; 1 source; with carry, RMIF and
/// SETF; conditional compare; conditional select; 3 source; the PSTATE flag writes), true where it gives an operation.
pub open spec fn class_bits(w: u32) -> bool {
                ((w >> 26u32) & 7u32 == 4u32 || (w >> 25u32) & 7u32 == 5u32 || (w >> 26u32) & 7u32 == 5u32) && (
                (w >> 23u32) & 63u32 == 0x22u32 || (!((w >> 23u32) & 63u32 == 0x22u32) && (
                (w >> 23u32) & 63u32 == 0x24u32 || (!((w >> 23u32) & 63u32 == 0x24u32) && (
                ((w >> 23u32) & 63u32 == 0x25u32 && ((w >> 29u32) & 3u32 == 0u32 || (w >> 29u32) & 3u32 == 2u32
                    || (w >> 29u32) & 3u32 == 3u32)) || (!((w >> 23u32) & 63u32 == 0x25u32) && (
                ((w >> 23u32) & 63u32 == 0x26u32 && ((w >> 29u32) & 3u32 == 0u32 || (w >> 29u32) & 3u32 == 1u32
                    || (w >> 29u32) & 3u32 == 2u32)) || (!((w >> 23u32) & 63u32 == 0x26u32) && (
                ((w >> 23u32) & 63u32 == 0x27u32 && (w >> 29u32) & 3u32 == 0u32 && (w >> 21u32) & 1u32 == 0u32)
                || (!((w >> 23u32) & 63u32 == 0x27u32 && (w >> 29u32) & 3u32 == 0u32 && (w >> 21u32) & 1u32 == 0u32) && (
                (w >> 24u32) & 31u32 == 0x0au32 || (!((w >> 24u32) & 31u32 == 0x0au32) && (
                ((w >> 24u32) & 31u32 == 0x0bu32 && ((w >> 21u32) & 1u32 == 0u32 || ((w >> 21u32) & 1u32 == 1u32
                    && (w >> 22u32) & 3u32 == 0u32)))
                || (!((w >> 24u32) & 31u32 == 0x0bu32 && ((w >> 21u32) & 1u32 == 0u32 || ((w >> 21u32) & 1u32 == 1u32
                    && (w >> 22u32) & 3u32 == 0u32))) && (
                ((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 0u32
                    && ((w >> 10u32) & 63u32 == 2u32 || (w >> 10u32) & 63u32 == 3u32
                        || (8u32 <= (w >> 10u32) & 63u32 && (w >> 10u32) & 63u32 <= 11u32)
                        || (16u32 <= (w >> 10u32) & 63u32 && (w >> 10u32) & 63u32 <= 23u32)))
                || (!((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 0u32) && (
                ((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 1u32 && (w >> 29u32) & 1u32 == 0u32
                    && (w >> 16u32) & 31u32 == 0u32
                    && ((w >> 10u32) & 63u32 <= 2u32 || (w >> 10u32) & 63u32 == 4u32 || (w >> 10u32) & 63u32 == 5u32
                        || ((w >> 10u32) & 63u32 == 3u32 && (w >> 31u32) & 1u32 == 1u32)))
                || (!((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 1u32 && (w >> 29u32) & 1u32 == 0u32
                    && (w >> 16u32) & 31u32 == 0u32) && (
                ((w >> 21u32) & 255u32 == 0xd0u32 && (
                    ((w >> 31u32) & 1u32 == 1u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 1u32
                        && (w >> 10u32) & 31u32 == 1u32 && (w >> 4u32) & 1u32 == 0u32)
                    || ((w >> 31u32) & 1u32 == 0u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 1u32
                        && (w >> 15u32) & 63u32 == 0u32 && (w >> 10u32) & 15u32 == 2u32 && (w >> 0u32) & 31u32 == 13u32)
                    || (w >> 10u32) & 63u32 == 0u32))
                || (!((w >> 21u32) & 255u32 == 0xd0u32) && (
                ((w >> 21u32) & 255u32 == 0xd2u32 && (w >> 29u32) & 1u32 == 1u32 && (w >> 10u32) & 1u32 == 0u32
                    && (w >> 4u32) & 1u32 == 0u32)
                || (!((w >> 21u32) & 255u32 == 0xd2u32 && (w >> 29u32) & 1u32 == 1u32 && (w >> 10u32) & 1u32 == 0u32
                    && (w >> 4u32) & 1u32 == 0u32) && (
                ((w >> 21u32) & 255u32 == 0xd4u32 && (w >> 29u32) & 1u32 == 0u32 && (w >> 10u32) & 3u32 <= 1u32)
                || (!((w >> 21u32) & 255u32 == 0xd4u32 && (w >> 29u32) & 1u32 == 0u32) && (
                ((w >> 24u32) & 31u32 == 0x1bu32 && (w >> 29u32) & 3u32 == 0u32 && (
                    ((w >> 21u32) & 7u32 == 0u32) || ((w >> 21u32) & 7u32 == 1u32)
                    || ((w >> 21u32) & 7u32 == 2u32 && (w >> 15u32) & 1u32 == 0u32) || ((w >> 21u32) & 7u32 == 5u32)
                    || ((w >> 21u32) & 7u32 == 6u32 && (w >> 15u32) & 1u32 == 0u32)))
                || (!((w >> 24u32) & 31u32 == 0x1bu32 && (w >> 29u32) & 3u32 == 0u32) && (
                (w >> 12u32) & 0xf_ffffu32 == 0xd_5004u32 && (w >> 0u32) & 31u32 == 31u32
                    && ((w >> 5u32) & 7u32 == 0u32 || (w >> 5u32) & 7u32 == 1u32 || (w >> 5u32) & 7u32 == 2u32)
                )))))))))))))))))))))))))))
}

/// `<high:low>` of the word, as the model's `FixedBits::field` and `holds` read it from the word's own bits.
proof fn lemma_field_is(w: u32, high: nat, low: nat, l: u32, sh: u32, ones: u32)
    requires
        low <= high < 32,
        l == low,
        sh == 31 + low - high,
        ones == u32::MAX >> sh,
    ensures
        word_bits(w).field(high, low) == Some(((w >> l) & ones) as nat),
        forall|v: nat| #[trigger] word_bits(w).holds(high, low, v) == (((w >> l) & ones) as nat == v),
{
    assert((0xffff_ffffu32 >> l) & ones == ones) by (bit_vector)
        requires
            ones == u32::MAX >> sh,
            l <= sh,
            sh < 32;
}

/// [`class_bits`] IS THE MODEL'S INTEGER DECODE: it gives the word's own bits an operation exactly where the formula
/// holds.
pub proof fn lemma_decoded_class(w: u32)
    ensures
        (decoded_integer(word_bits(w)) is Some) == class_bits(w),
{
    reveal(decoded_integer);
    assert(u32::MAX >> 29u32 == 7u32 && u32::MAX >> 26u32 == 63u32 && u32::MAX >> 30u32 == 3u32 && u32::MAX >> 31u32 == 1u32
        && u32::MAX >> 27u32 == 31u32 && u32::MAX >> 24u32 == 255u32 && u32::MAX >> 28u32 == 15u32
        && u32::MAX >> 12u32 == 0xf_ffffu32) by (bit_vector);
    let f = word_bits(w);
    lemma_field_is(w, 28, 26, 26, 29, 7);
    lemma_field_is(w, 27, 25, 25, 29, 7);
    lemma_field_is(w, 31, 31, 31, 31, 1);
    lemma_field_is(w, 30, 30, 30, 31, 1);
    lemma_field_is(w, 29, 29, 29, 31, 1);
    lemma_field_is(w, 30, 29, 29, 30, 3);
    lemma_field_is(w, 28, 21, 21, 24, 255);
    lemma_field_is(w, 28, 23, 23, 26, 63);
    lemma_field_is(w, 21, 21, 21, 31, 1);
    lemma_field_is(w, 28, 24, 24, 27, 31);
    lemma_field_is(w, 23, 22, 22, 30, 3);
    lemma_field_is(w, 15, 10, 10, 26, 63);
    lemma_field_is(w, 20, 16, 16, 27, 31);
    lemma_field_is(w, 14, 10, 10, 27, 31);
    lemma_field_is(w, 4, 4, 4, 31, 1);
    lemma_field_is(w, 20, 15, 15, 26, 63);
    lemma_field_is(w, 13, 10, 10, 28, 15);
    lemma_field_is(w, 4, 0, 0, 27, 31);
    lemma_field_is(w, 14, 14, 14, 31, 1);
    lemma_field_is(w, 10, 10, 10, 31, 1);
    lemma_field_is(w, 11, 10, 10, 30, 3);
    lemma_field_is(w, 23, 21, 21, 29, 7);
    lemma_field_is(w, 15, 15, 15, 31, 1);
    lemma_field_is(w, 31, 12, 12, 12, 0xf_ffff);
    lemma_field_is(w, 7, 5, 5, 29, 7);
    // The fields the decode compares, named as the formula reads them.
    let (op0a, op0b) = ((w >> 26u32) & 7u32, (w >> 25u32) & 7u32);
    let (sf, op, s, opc) = ((w >> 31u32) & 1u32, (w >> 30u32) & 1u32, (w >> 29u32) & 1u32, (w >> 29u32) & 3u32);
    let (c6, c5, register) = ((w >> 23u32) & 63u32, (w >> 24u32) & 31u32, (w >> 21u32) & 255u32);
    let opcode = (w >> 10u32) & 63u32;
    assert(f.field(31, 31) == Some(sf as nat) && f.field(30, 30) == Some(op as nat) && f.field(29, 29) == Some(s as nat)
        && f.field(30, 29) == Some(opc as nat) && f.field(28, 21) == Some(register as nat)
        && f.field(15, 10) == Some(opcode as nat));
    let gate = op0a == 4u32 || op0b == 5u32 || op0a == 5u32;
    assert((f.holds(28, 26, 0b100) || f.holds(27, 25, 0b101) || f.holds(28, 26, 0b101)) == gate);
    let data = decoded_data_processing(f);
    assert((decoded_integer(f) is Some) == (gate && data is Some));
    // The decode's cases in its order, each against the formula's.
    if c6 == 0x22u32 {
        assert(f.holds(28, 23, 0b10_0010));
        assert(data is Some);
    } else if c6 == 0x24u32 {
        assert(!f.holds(28, 23, 0b10_0010) && f.holds(28, 23, 0b10_0100));
        assert(data is Some);
    } else if c6 == 0x25u32 {
        assert(!f.holds(28, 23, 0b10_0010) && !f.holds(28, 23, 0b10_0100) && f.holds(28, 23, 0b10_0101));
        assert((data is Some) == (opc == 0u32 || opc == 2u32 || opc == 3u32));
    } else if c6 == 0x26u32 {
        assert(!f.holds(28, 23, 0b10_0101) && f.holds(28, 23, 0b10_0110));
        assert((data is Some) == (opc == 0u32 || opc == 1u32 || opc == 2u32));
    } else {
        assert(!f.holds(28, 23, 0b10_0010) && !f.holds(28, 23, 0b10_0100) && !f.holds(28, 23, 0b10_0101)
            && !f.holds(28, 23, 0b10_0110));
        let extract = c6 == 0x27u32 && opc == 0u32 && (w >> 21u32) & 1u32 == 0u32;
        assert((f.holds(28, 23, 0b10_0111) && f.holds(30, 29, 0) && f.holds(21, 21, 0)) == extract);
        if extract {
            assert(data is Some);
        } else if c5 == 0x0au32 {
            assert(f.holds(28, 24, 0b0_1010));
            assert(data is Some);
        } else {
            assert(!f.holds(28, 24, 0b0_1010));
            let shifted = c5 == 0x0bu32 && ((w >> 21u32) & 1u32 == 0u32 || ((w >> 21u32) & 1u32 == 1u32
                && (w >> 22u32) & 3u32 == 0u32));
            assert((f.holds(28, 24, 0b0_1011) && (f.holds(21, 21, 0) || (f.holds(21, 21, 1) && f.holds(23, 22, 0)))) == shifted);
            if shifted {
                assert(data is Some);
            } else {
                lemma_decoded_register_classes(w);
            }
        }
    }
}

/// The decode's register cases (2 source to the flag writes), once the earlier cases are passed.
proof fn lemma_decoded_register_classes(w: u32)
    requires
        !((w >> 23u32) & 63u32 == 0x22u32) && !((w >> 23u32) & 63u32 == 0x24u32) && !((w >> 23u32) & 63u32 == 0x25u32)
            && !((w >> 23u32) & 63u32 == 0x26u32),
        !((w >> 23u32) & 63u32 == 0x27u32 && (w >> 29u32) & 3u32 == 0u32 && (w >> 21u32) & 1u32 == 0u32),
        !((w >> 24u32) & 31u32 == 0x0au32),
        !((w >> 24u32) & 31u32 == 0x0bu32 && ((w >> 21u32) & 1u32 == 0u32 || ((w >> 21u32) & 1u32 == 1u32
            && (w >> 22u32) & 3u32 == 0u32))),
    ensures
        (decoded_data_processing(word_bits(w)) is Some) == (
                ((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 0u32
                    && ((w >> 10u32) & 63u32 == 2u32 || (w >> 10u32) & 63u32 == 3u32
                        || (8u32 <= (w >> 10u32) & 63u32 && (w >> 10u32) & 63u32 <= 11u32)
                        || (16u32 <= (w >> 10u32) & 63u32 && (w >> 10u32) & 63u32 <= 23u32)))
                || (!((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 0u32) && (
                ((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 1u32 && (w >> 29u32) & 1u32 == 0u32
                    && (w >> 16u32) & 31u32 == 0u32
                    && ((w >> 10u32) & 63u32 <= 2u32 || (w >> 10u32) & 63u32 == 4u32 || (w >> 10u32) & 63u32 == 5u32
                        || ((w >> 10u32) & 63u32 == 3u32 && (w >> 31u32) & 1u32 == 1u32)))
                || (!((w >> 21u32) & 255u32 == 0xd6u32 && (w >> 30u32) & 1u32 == 1u32 && (w >> 29u32) & 1u32 == 0u32
                    && (w >> 16u32) & 31u32 == 0u32) && (
                ((w >> 21u32) & 255u32 == 0xd0u32 && (
                    ((w >> 31u32) & 1u32 == 1u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 1u32
                        && (w >> 10u32) & 31u32 == 1u32 && (w >> 4u32) & 1u32 == 0u32)
                    || ((w >> 31u32) & 1u32 == 0u32 && (w >> 30u32) & 1u32 == 0u32 && (w >> 29u32) & 1u32 == 1u32
                        && (w >> 15u32) & 63u32 == 0u32 && (w >> 10u32) & 15u32 == 2u32 && (w >> 0u32) & 31u32 == 13u32)
                    || (w >> 10u32) & 63u32 == 0u32))
                || (!((w >> 21u32) & 255u32 == 0xd0u32) && (
                ((w >> 21u32) & 255u32 == 0xd2u32 && (w >> 29u32) & 1u32 == 1u32 && (w >> 10u32) & 1u32 == 0u32
                    && (w >> 4u32) & 1u32 == 0u32)
                || (!((w >> 21u32) & 255u32 == 0xd2u32 && (w >> 29u32) & 1u32 == 1u32 && (w >> 10u32) & 1u32 == 0u32
                    && (w >> 4u32) & 1u32 == 0u32) && (
                ((w >> 21u32) & 255u32 == 0xd4u32 && (w >> 29u32) & 1u32 == 0u32 && (w >> 10u32) & 3u32 <= 1u32)
                || (!((w >> 21u32) & 255u32 == 0xd4u32 && (w >> 29u32) & 1u32 == 0u32) && (
                ((w >> 24u32) & 31u32 == 0x1bu32 && (w >> 29u32) & 3u32 == 0u32 && (
                    ((w >> 21u32) & 7u32 == 0u32) || ((w >> 21u32) & 7u32 == 1u32)
                    || ((w >> 21u32) & 7u32 == 2u32 && (w >> 15u32) & 1u32 == 0u32) || ((w >> 21u32) & 7u32 == 5u32)
                    || ((w >> 21u32) & 7u32 == 6u32 && (w >> 15u32) & 1u32 == 0u32)))
                || (!((w >> 24u32) & 31u32 == 0x1bu32 && (w >> 29u32) & 3u32 == 0u32) && (
                (w >> 12u32) & 0xf_ffffu32 == 0xd_5004u32 && (w >> 0u32) & 31u32 == 31u32
                    && ((w >> 5u32) & 7u32 == 0u32 || (w >> 5u32) & 7u32 == 1u32 || (w >> 5u32) & 7u32 == 2u32)
                ))))))))))))),
{
    assert(u32::MAX >> 29u32 == 7u32 && u32::MAX >> 26u32 == 63u32 && u32::MAX >> 30u32 == 3u32 && u32::MAX >> 31u32 == 1u32
        && u32::MAX >> 27u32 == 31u32 && u32::MAX >> 24u32 == 255u32 && u32::MAX >> 28u32 == 15u32
        && u32::MAX >> 12u32 == 0xf_ffffu32) by (bit_vector);
    let f = word_bits(w);
    lemma_field_is(w, 31, 31, 31, 31, 1);
    lemma_field_is(w, 30, 30, 30, 31, 1);
    lemma_field_is(w, 29, 29, 29, 31, 1);
    lemma_field_is(w, 30, 29, 29, 30, 3);
    lemma_field_is(w, 28, 21, 21, 24, 255);
    lemma_field_is(w, 28, 23, 23, 26, 63);
    lemma_field_is(w, 21, 21, 21, 31, 1);
    lemma_field_is(w, 28, 24, 24, 27, 31);
    lemma_field_is(w, 23, 22, 22, 30, 3);
    lemma_field_is(w, 15, 10, 10, 26, 63);
    lemma_field_is(w, 20, 16, 16, 27, 31);
    lemma_field_is(w, 14, 10, 10, 27, 31);
    lemma_field_is(w, 4, 4, 4, 31, 1);
    lemma_field_is(w, 20, 15, 15, 26, 63);
    lemma_field_is(w, 13, 10, 10, 28, 15);
    lemma_field_is(w, 4, 0, 0, 27, 31);
    lemma_field_is(w, 14, 14, 14, 31, 1);
    lemma_field_is(w, 10, 10, 10, 31, 1);
    lemma_field_is(w, 11, 10, 10, 30, 3);
    lemma_field_is(w, 23, 21, 21, 29, 7);
    lemma_field_is(w, 15, 15, 15, 31, 1);
    lemma_field_is(w, 31, 12, 12, 12, 0xf_ffff);
    lemma_field_is(w, 7, 5, 5, 29, 7);
    let (sf, op, s) = ((w >> 31u32) & 1u32, (w >> 30u32) & 1u32, (w >> 29u32) & 1u32);
    let (register, opcode) = ((w >> 21u32) & 255u32, (w >> 10u32) & 63u32);
    let data = decoded_data_processing(f);
    assert(f.field(31, 31) == Some(sf as nat) && f.field(30, 30) == Some(op as nat) && f.field(29, 29) == Some(s as nat)
        && f.field(28, 21) == Some(register as nat) && f.field(15, 10) == Some(opcode as nat));
    assert(!f.holds(28, 23, 0b10_0010) && !f.holds(28, 23, 0b10_0100) && !f.holds(28, 23, 0b10_0101)
        && !f.holds(28, 23, 0b10_0110));
    assert(!(f.holds(28, 23, 0b10_0111) && f.holds(30, 29, 0) && f.holds(21, 21, 0)));
    assert(!f.holds(28, 24, 0b0_1010));
    assert(!(f.holds(28, 24, 0b0_1011) && (f.holds(21, 21, 0) || (f.holds(21, 21, 1) && f.holds(23, 22, 0)))));
    if register == 0xd6u32 && op == 0u32 && s == 0u32 {
        assert(data == two_source(opcode as nat));
        assert((two_source(opcode as nat) is Some) == (opcode == 2u32 || opcode == 3u32 || (8u32 <= opcode && opcode <= 11u32)
            || (16u32 <= opcode && opcode <= 23u32)));
    } else if register == 0xd6u32 && op == 1u32 && s == 0u32 && (w >> 16u32) & 31u32 == 0u32 {
        assert(f.holds(20, 16, 0));
        assert(data == one_source(opcode as nat, sf as nat));
        assert((one_source(opcode as nat, sf as nat) is Some) == (opcode <= 2u32 || opcode == 4u32 || opcode == 5u32
            || (opcode == 3u32 && sf == 1u32)));
    } else if register == 0xd0u32 {
        assert(f.holds(14, 10, 0b0_0001) == ((w >> 10u32) & 31u32 == 1u32));
        assert(f.holds(13, 10, 0b0010) == ((w >> 10u32) & 15u32 == 2u32));
        assert(f.holds(20, 15, 0) == ((w >> 15u32) & 63u32 == 0u32));
        assert(f.holds(4, 0, 0b0_1101) == ((w >> 0u32) & 31u32 == 13u32));
        assert(f.holds(15, 10, 0) == (opcode == 0u32));
        assert(f.holds(4, 4, 0) == ((w >> 4u32) & 1u32 == 0u32));
        assert(f.field(14, 14) is Some);
        assert((data is Some) == ((sf == 1u32 && op == 0u32 && s == 1u32 && (w >> 10u32) & 31u32 == 1u32 && (w >> 4u32) & 1u32 == 0u32)
            || (sf == 0u32 && op == 0u32 && s == 1u32 && (w >> 15u32) & 63u32 == 0u32 && (w >> 10u32) & 15u32 == 2u32
                && (w >> 0u32) & 31u32 == 13u32) || opcode == 0u32));
    } else if register == 0xd2u32 && s == 1u32 && (w >> 10u32) & 1u32 == 0u32 && (w >> 4u32) & 1u32 == 0u32 {
        assert(f.holds(10, 10, 0) && f.holds(4, 4, 0));
        assert(data is Some);
    } else if register == 0xd4u32 && s == 0u32 {
        assert(f.field(11, 10) == Some(((w >> 10u32) & 3u32) as nat));
        assert((data is Some) == ((w >> 10u32) & 3u32 <= 1u32));
    } else {
        assert(!(register == 0xd2u32 && s == 1u32 && f.holds(10, 10, 0) && f.holds(4, 4, 0)));
        if (w >> 24u32) & 31u32 == 0x1bu32 && (w >> 29u32) & 3u32 == 0u32 {
            assert(f.holds(28, 24, 0b1_1011) && f.holds(30, 29, 0));
            assert(f.field(23, 21) == Some(((w >> 21u32) & 7u32) as nat) && f.field(15, 15) == Some(((w >> 15u32) & 1u32) as nat));
            assert((w >> 15u32) & 1u32 <= 1u32) by (bit_vector);
            assert((data is Some) == ((w >> 21u32) & 7u32 == 0u32 || (w >> 21u32) & 7u32 == 1u32
                || ((w >> 21u32) & 7u32 == 2u32 && (w >> 15u32) & 1u32 == 0u32) || (w >> 21u32) & 7u32 == 5u32
                || ((w >> 21u32) & 7u32 == 6u32 && (w >> 15u32) & 1u32 == 0u32)));
        } else {
            assert(!(f.holds(28, 24, 0b1_1011) && f.holds(30, 29, 0)));
            assert(f.holds(31, 12, 0b1101_0101_0000_0000_0100) == ((w >> 12u32) & 0xf_ffffu32 == 0xd_5004u32));
            assert(f.holds(4, 0, 0b1_1111) == ((w >> 0u32) & 31u32 == 31u32));
            assert(f.holds(7, 5, 0) == ((w >> 5u32) & 7u32 == 0u32) && f.holds(7, 5, 1) == ((w >> 5u32) & 7u32 == 1u32)
                && f.holds(7, 5, 2) == ((w >> 5u32) & 7u32 == 2u32));
            assert((data is Some) == ((w >> 12u32) & 0xf_ffffu32 == 0xd_5004u32 && (w >> 0u32) & 31u32 == 31u32
                && ((w >> 5u32) & 7u32 == 0u32 || (w >> 5u32) & 7u32 == 1u32 || (w >> 5u32) & 7u32 == 2u32)));
        }
    }
}

/// THE INTEGER ROWS ARE COMPLETE: the words to which the model's integer decode gives an operation are exactly the words
/// holding an integer row and the words [`outside_rows`] names, and no word is both.
pub proof fn lemma_integer_rows_complete(w: u32)
    ensures
        (decoded_integer(word_bits(w)) is Some) == (is_integer_row_word(w) || outside_rows(w)),
        !(is_integer_row_word(w) && outside_rows(w)),
{
    lemma_decoded_class(w);
    lemma_integer_row_bits(w);
    lemma_partition_bits(w);
}

/// Every word of the decode that is no row's is UNDEFINED in the Arm ARM or a PSTATE flag write: `movn w0, #0, lsl #32`
/// (sf 0 with hw<1> 1) and `cfinv` are words of the decode outside the rows; `umulh x0, x1, x2` is a row's.
proof fn lemma_complete_examples()
    ensures
        outside_rows(MOVN_W0_HW_2) && !is_integer_row_word(MOVN_W0_HW_2),
        outside_rows(0xd500_401fu32) && !is_integer_row_word(0xd500_401fu32),
        is_integer_row_word(0x9bc2_7c20u32) && !outside_rows(0x9bc2_7c20u32),
{
    lemma_integer_rows_complete(MOVN_W0_HW_2);
    lemma_integer_rows_complete(0xd500_401fu32);
    lemma_integer_rows_complete(0x9bc2_7c20u32);
    lemma_decoded_class(MOVN_W0_HW_2);
    lemma_decoded_class(0xd500_401fu32);
    lemma_decoded_class(0x9bc2_7c20u32);
    assert(class_bits(MOVN_W0_HW_2) && outside_rows(MOVN_W0_HW_2)) by (compute_only);
    assert(class_bits(0xd500_401fu32) && outside_rows(0xd500_401fu32)) by (compute_only);
    assert(class_bits(0x9bc2_7c20u32) && !outside_rows(0x9bc2_7c20u32)) by (compute_only);
}

/// THE ENCODINGS OF THE BRANCH DECODE NO ROW HOLDS: ADR and ADRP (PC-relative addressing, which the decode gives the
/// branch family, but which no row of the statement's list steps), and the pointer-authenticated register branches
/// BRAAZ, BRABZ, BLRAAZ, BLRABZ, RETAA, RETAB, BRAA, BRAB, BLRAA and BLRAB (FEAT_PAuth; the model's list gives each its
/// own variant).
pub open spec fn outside_branch_rows(w: u32) -> bool {
                w & 0x9f00_0000u32 == 0x1000_0000u32 || w & 0x9f00_0000u32 == 0x9000_0000u32
                || w & 0xffff_f81fu32 == 0xd61f_081fu32 || w & 0xffff_f81fu32 == 0xd63f_081fu32
                || w & 0xffff_fbffu32 == 0xd65f_0bffu32
                || w & 0xffff_f800u32 == 0xd71f_0800u32 || w & 0xffff_f800u32 == 0xd73f_0800u32
}

/// THE MODEL'S BRANCH DECODE OVER THE WORD'S FIELDS: branch.rs `decoded_branch` and `decoded_branch_or_address`, case by
/// case (op0; PC-relative addressing; unconditional branch (immediate); B.cond; compare and branch; test and branch;
/// the register branches by opc, op3 and op4), true where it gives a family.
pub open spec fn branch_class_bits(w: u32) -> bool {
                ((w >> 26u32) & 7u32 == 5u32 || (w >> 24u32) & 31u32 == 16u32) && (
                (w >> 24u32) & 31u32 == 16u32
                || (w >> 26u32) & 31u32 == 5u32
                || ((w >> 24u32) & 255u32 == 0x54u32 && (w >> 4u32) & 1u32 == 0u32)
                || (w >> 25u32) & 63u32 == 0x1au32 || (w >> 25u32) & 63u32 == 0x1bu32
                || ((w >> 25u32) & 127u32 == 0x6bu32 && (w >> 16u32) & 31u32 == 31u32 && (
                    (((w >> 21u32) & 15u32 == 0u32 || (w >> 21u32) & 15u32 == 1u32 || (w >> 21u32) & 15u32 == 2u32)
                        && (w >> 10u32) & 63u32 == 0u32 && w & 31u32 == 0u32)
                    || (((w >> 21u32) & 15u32 == 0u32 || (w >> 21u32) & 15u32 == 1u32)
                        && ((w >> 10u32) & 63u32 == 2u32 || (w >> 10u32) & 63u32 == 3u32) && w & 31u32 == 31u32)
                    || (((w >> 21u32) & 15u32 == 8u32 || (w >> 21u32) & 15u32 == 9u32)
                        && ((w >> 10u32) & 63u32 == 2u32 || (w >> 10u32) & 63u32 == 3u32))
                    || ((w >> 21u32) & 15u32 == 2u32 && ((w >> 10u32) & 63u32 == 2u32 || (w >> 10u32) & 63u32 == 3u32)
                        && w & 31u32 == 31u32 && (w >> 5u32) & 31u32 == 31u32))))
}

/// [`branch_class_bits`] IS THE MODEL'S BRANCH DECODE: it gives the word's own bits a family exactly where the formula
/// holds.
pub proof fn lemma_decoded_branch_class(w: u32)
    ensures
        (decoded_branch(word_bits(w)) is Some) == branch_class_bits(w),
{
    reveal(decoded_branch);
    assert(u32::MAX >> 29u32 == 7u32 && u32::MAX >> 27u32 == 31u32 && u32::MAX >> 31u32 == 1u32 && u32::MAX >> 26u32 == 63u32
        && u32::MAX >> 24u32 == 255u32 && u32::MAX >> 25u32 == 127u32 && u32::MAX >> 28u32 == 15u32) by (bit_vector);
    lemma_field_is(w, 28, 26, 26, 29, 7);
    lemma_field_is(w, 28, 24, 24, 27, 31);
    lemma_field_is(w, 31, 31, 31, 31, 1);
    lemma_field_is(w, 30, 26, 26, 27, 31);
    lemma_field_is(w, 30, 25, 25, 26, 63);
    lemma_field_is(w, 31, 24, 24, 24, 255);
    lemma_field_is(w, 4, 4, 4, 31, 1);
    lemma_field_is(w, 24, 24, 24, 31, 1);
    lemma_field_is(w, 31, 25, 25, 25, 127);
    lemma_field_is(w, 24, 21, 21, 28, 15);
    lemma_field_is(w, 20, 16, 16, 27, 31);
    lemma_field_is(w, 15, 10, 10, 26, 63);
    lemma_field_is(w, 4, 0, 0, 27, 31);
    lemma_field_is(w, 9, 5, 5, 27, 31);
    assert((w >> 0u32) & 31u32 == w & 31u32) by (bit_vector);
    assert(((w >> 26u32) & 31u32 == 5u32 && ((w >> 31u32) & 1u32 == 0u32 || (w >> 31u32) & 1u32 == 1u32))
        == ((w >> 26u32) & 31u32 == 5u32)) by (bit_vector);
    assert(((w >> 24u32) & 31u32 == 16u32 && ((w >> 31u32) & 1u32 == 0u32 || (w >> 31u32) & 1u32 == 1u32))
        == ((w >> 24u32) & 31u32 == 16u32)) by (bit_vector);
    assert((((w >> 25u32) & 63u32 == 0x1au32 || (w >> 25u32) & 63u32 == 0x1bu32) && ((w >> 24u32) & 1u32 == 0u32
        || (w >> 24u32) & 1u32 == 1u32)) == ((w >> 25u32) & 63u32 == 0x1au32 || (w >> 25u32) & 63u32 == 0x1bu32))
        by (bit_vector);
}

/// A word holding a branch row's fixed bits.
pub open spec fn is_branch_row_word(w: u32) -> bool {
    exists|k: int| 0 <= k < row_count() && row_is_branch(k) && w & row_fixed(k).mask == row_fixed(k).value
}

/// THE BRANCH ROWS ARE COMPLETE: the words to which the model's branch decode gives a family are exactly the words
/// holding a branch row and the words [`outside_branch_rows`] names, and no word is both.
pub proof fn lemma_branch_rows_complete(w: u32)
    ensures
        (decoded_branch(word_bits(w)) is Some) == (is_branch_row_word(w) || outside_branch_rows(w)),
        !(is_branch_row_word(w) && outside_branch_rows(w)),
{
    lemma_decoded_branch_class(w);
    lemma_branch_row_bits(w);
    lemma_branch_partition_bits(w);
}

/// `adr x0, .` and `braaz x1` are words of the branch decode outside the rows; `tbnz x3, #40, .+8` is a row's.
proof fn lemma_branch_complete_examples()
    ensures
        outside_branch_rows(0x1000_0000u32) && !is_branch_row_word(0x1000_0000u32),
        outside_branch_rows(0xd61f_083fu32) && !is_branch_row_word(0xd61f_083fu32),
        is_branch_row_word(0xb740_0043u32) && !outside_branch_rows(0xb740_0043u32),
{
    lemma_branch_rows_complete(0x1000_0000u32);
    lemma_branch_rows_complete(0xd61f_083fu32);
    lemma_branch_rows_complete(0xb740_0043u32);
    lemma_decoded_branch_class(0x1000_0000u32);
    lemma_decoded_branch_class(0xd61f_083fu32);
    lemma_decoded_branch_class(0xb740_0043u32);
    assert(branch_class_bits(0x1000_0000u32) && outside_branch_rows(0x1000_0000u32)) by (compute_only);
    assert(branch_class_bits(0xd61f_083fu32) && outside_branch_rows(0xd61f_083fu32)) by (compute_only);
    assert(branch_class_bits(0xb740_0043u32) && !outside_branch_rows(0xb740_0043u32)) by (compute_only);
}

} // verus!
