//! EVERY ACCESS MEANING IS MET BY ARM'S MODEL, IN BOTH ITS WAYS: an access meaning (meaning.rs `accesses`,
//! `accesses_writing_back`; compose.rs `touches`, `stack_touches`, `loads_byte`; displaced.rs `through_x23_means`;
//! stack.rs `stack_means`; process_compose.rs `goes_on`) allows two outcomes, the access completing with the run going
//! on at the next word, and a fault ending the run. A witness that only ever ends the run would leave the first unshown.
//! Here the model's step ([`model_access`], access_model.rs: Arm's decode, the operands from the encoding diagrams, the
//! model's `accessed_outcome`) in a window of memory meets each one, and its facts at each word say exactly when it
//! completes (every byte in the window) and when it ends the run (one byte outside), so each witness meets both ways.
//!
//! WHAT IT FOUND: compose.rs `stack_touches` said a stack access ending outside the window always faults. Under TBI0 an
//! address whose top byte is not zero (bit 55 clear) reaches the same byte as the address without it, so no memory map
//! with the window mapped meets that for every stack pointer. The clause now holds for an access whose bytes are below
//! 2^56, which every access the proofs use it for is (the window is below 2^44).
//!
//! EACH MEANING, ITS WAYS, AND THE WITNESS OF EACH WAY (the plants of run 24 make each way false in turn):
//! - `accesses`, `accesses_writing_back`, `touches`, `through_x23_means`, `stack_means`, `goes_on`: completes (pc + 4)
//!   or ended. Both: every [`model_access`] word, each with a `both_ways_*` lemma.
//! - `stack_touches`: completes with the stack pointer moved, or ended; with `faults`, ended outside the window. Both,
//!   and the fault: `ldr x1, [sp], #16` and `ldr wzr, [sp]` in the window of the block ([`the_model_meets_stack_touches`]).
//! - `loads_byte`: ended, or the byte below 256: `ldrb w2, [x3, w1, uxtw]`, every byte value of the window's memory.
//! - `resume_means` and `process_resume_means`: the floor's answer ends the run, or returns: the floor toys (x0 odd or
//!   even).
//! - `goes_either`: to the target or on: met.rs `either_step`; `meant`'s and `process_meant`'s `Either` and `Branch`: the
//!   hand-written step (met.rs `hand_branch_blocks_can_hold`) and Arm's model (model.rs), each binding in both
//!   directions.
//! - `store`, `link`, `sp`, `moves`, `back` and `around_means`'s two kinds: met.rs, each flag both ways.
//!
//! EACH FRAME TERM AND GUARD, AND THE WITNESS WHERE ONLY IT LETS THE STEP DO WHAT IT DOES (the terms are read from the
//! meanings' text; run 25 plants drop each one, and each witness then fails):
//! - a second register `rt2`: a pair of two general registers, `ldp x1, x2`, which loads x1 and x2 ([`pair_values`]):
//!   `touches` (through x3), `through_x23_means` (through x23), `stack_means` and `stack_touches` (through sp).
//! - a written-back base: `touches`'s `rb` and `accesses_writing_back`'s: `ldp x1, x2, [x3, #16]!`,
//!   `ldp x1, x2, [x3], #16`, `ldr x1, [x3], #8`, `ldr x2, [x23, #8]!`; `through_x23_means`'s x23: `ldr x2, [x23, #8]!`,
//!   `ldr x2, [x23], #8`, `ldp x1, x2, [x23, #16]!`, `ldp x1, x2, [x23], #16`; the stack pointer, which `stack_means`
//!   leaves free and `stack_touches` moves by `moves`: `ldp x1, x2, [sp, #16]!`, `ldp x1, x2, [sp], #16`,
//!   `ldr x1, [sp], #16`.
//! - `stack_touches`'s `faults`: a memory mapped beyond the block's window, where `ldr x1, [sp, #8]` completes above it
//!   ([`the_model_meets_stack_touches_unfaulting`]).
//! - `rt`, `0 <= r < 31` and `m.x.len() == 31`: every load witness.
//! - a pair's offset below its base (imm7 signed): `ldp x1, x2, [x3, #-16]` in `touches` and [`pair_values`].
//! - the register-only meanings' `rd` (compose.rs `keeps_but`, copy.rs `copied_means`): register_model.rs, where Arm's
//!   model writes it.
//!
//! THE LOADED VALUES AND THE MARKS (run 28): [`pair_values`], [`pair_with_zero_values`] (`ldp x1, xzr, [x3, #16]!`)
//! and [`single_values`] state what Arm's LDP and LDR load, through access_model.rs `lemma_pair_values` and
//! `lemma_load_value`, which need access_shape's written-back-base condition register by register;
//! [`store_of_base_values`] is the written-back store of its own base that access_shape lets in; [`pair_marks_agree`]
//! checks the table's Read and Written marks of a pair load and a pair store against what their steps do.

use super::*;
use super::meaning::*;
use super::model::*;
use super::compose::*;
use super::access::*;
use super::stack::*;
use super::displaced::*;
use super::withheld_access::*;
use super::copy::*;
use super::indexed::*;
use super::branch::*;
use super::access_model::*;
use wcontainers_processor_architecture_arm64::Processor;
use core::convert::Infallible;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::load_store::{
    Alignment, AtomicOperation, LoadStoreOperation, Transfer, decoded_load_store, little_endian, operands_addressed,
};
use wcontainers_processor_architecture_arm64::operand::{Indexing, Operand, OperandAccess, RegisterWidth, Signedness};
use super::process_compose::goes_on;

verus! {

/// THE MODEL'S STEP of every word [`operands_of`] names, from the processor at the machine, in the window from `lo` up
/// to `hi`.
pub closed spec fn model_access(lo: int, hi: int, m: Machine, w: u32) -> Stepped {
    access_step(window_memory(lo, hi), processor_at(m), m, w, operands_of(w), decoded_load_store(word_bits(w))->Some_0)
}

/// The machine's registers are the model's.
proof fn lemma_operands_read(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        at(processor_at(m), m),
{
    lemma_processor_at(m);
}

/// The low 32 bits.
proof fn lemma_low_word(v: u64)
    ensures
        v & 0xffff_ffffu64 == v as int % 0x1_0000_0000,
{
    assert(v & 0xffff_ffffu64 == v % 0x1_0000_0000u64) by (bit_vector);
}

/// The operands of each load, store or atomic word a witness names, from the Arm ARM's encoding diagrams; none for
/// any other word.
pub open spec fn operands_of(w: u32) -> Seq<Operand> {
    if w == 0x38614b02 {
        register_offset_operands(RegisterWidth::Bits32, true)
    } else if w == 0x38774b02 {
        register_offset_operands(RegisterWidth::Bits32, true)
    } else if w == 0xf94002e2 {
        unsigned_offset(RegisterWidth::Bits64, true, 3)
    } else if w == 0xf8408ee2 {
        nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex)
    } else if w == 0xf8401ee2 {
        nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex)
    } else if w == 0x39401dff {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x397ffc9f {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x3940009f {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x39401c9f {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x397ffdff {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x394001ff {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x394002ff {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x39407eff {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0xb94003ff {
        unsigned_offset(RegisterWidth::Bits32, true, 2)
    } else if w == 0xb85fc3ff {
        nine_bit_offset(RegisterWidth::Bits32, true, Indexing::Offset)
    } else if w == 0xf9002f9e {
        unsigned_offset(RegisterWidth::Bits64, false, 3)
    } else if w == 0xad0007e0 {
        quad_pair_operands(false)
    } else if w == 0x383f01ff {
        atomic_operands()
    } else if w == 0x383f02ff {
        atomic_operands()
    } else if w == 0x383f009f {
        atomic_operands()
    } else if w == 0x38214b02 {
        register_offset_operands(RegisterWidth::Bits32, false)
    } else if w == 0x38374b02 {
        register_offset_operands(RegisterWidth::Bits32, false)
    } else if w == 0xf90002e2 {
        unsigned_offset(RegisterWidth::Bits64, false, 3)
    } else if w == 0xf8008ee2 {
        nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex)
    } else if w == 0xf8001ee2 {
        nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex)
    } else if w == 0xf9400441 {
        unsigned_offset(RegisterWidth::Bits64, true, 3)
    } else if w == 0xb8614864 {
        register_offset_operands(RegisterWidth::Bits32, true)
    } else if w == 0xf94007e1 {
        unsigned_offset(RegisterWidth::Bits64, true, 3)
    } else if w == 0xf84107e1 {
        nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex)
    } else if w == 0xf94002e1 {
        unsigned_offset(RegisterWidth::Bits64, true, 3)
    } else if w == 0xf9400041 {
        unsigned_offset(RegisterWidth::Bits64, true, 3)
    } else if w == 0x38614862 {
        register_offset_operands(RegisterWidth::Bits32, true)
    } else if w == 0x397ffc5f {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x3940005f {
        unsigned_offset(RegisterWidth::Bits32, true, 0)
    } else if w == 0x383f005f {
        atomic_operands()
    } else if w == 0xf9400b81 {
        unsigned_offset(RegisterWidth::Bits64, true, 3)
    } else if w == 0xa9410861 {
        pair_operands(true, Indexing::Offset)
    } else if w == 0xa9c10861 {
        pair_operands(true, Indexing::PreIndex)
    } else if w == 0xa8c10861 {
        pair_operands(true, Indexing::PostIndex)
    } else if w == 0xa97f0861 {
        pair_operands(true, Indexing::Offset)
    } else if w == 0xa9410ae1 {
        pair_operands(true, Indexing::Offset)
    } else if w == 0xa9c10ae1 {
        pair_operands(true, Indexing::PreIndex)
    } else if w == 0xa8c10ae1 {
        pair_operands(true, Indexing::PostIndex)
    } else if w == 0xa9410be1 {
        pair_operands(true, Indexing::Offset)
    } else if w == 0xa9c10be1 {
        pair_operands(true, Indexing::PreIndex)
    } else if w == 0xa8c10be1 {
        pair_operands(true, Indexing::PostIndex)
    } else if w == 0xa9810be1 {
        pair_operands(false, Indexing::PreIndex)
    } else if w == 0xa9c17c61 {
        pair_operands(true, Indexing::PreIndex)
    } else if w == 0xf8008c21 {
        nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex)
    } else if w == 0xf8408461 {
        nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex)
    } else if w == 0xf84086e2 {
        nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex)
    } else {
        Seq::empty()
    }
}

/// The words by name.
pub proof fn lemma_access_words()
    ensures
        cut_byte(1u32, 2u32, false) == 0x38614b02u32,
        cut_byte(23u32, 2u32, false) == 0x38774b02u32,
        wide_word(2u32, false) == 0xf94002e2u32,
        indexed_word(2u32, false, true, 8) == 0xf8408ee2u32,
        indexed_word(2u32, false, true, 1) == 0xf8401ee2u32,
        PROBE_LOAD_LAST == 0x39401dffu32,
        mark_load_c(4) == 0x397ffc9fu32,
        probe_load_c(4, 0) == 0x3940009fu32,
        probe_load_c(4, 7) == 0x39401c9fu32,
        LDRB_MARK == 0x397ffdffu32,
        PROBE_LOAD_FIRST == 0x394001ffu32,
        PROBE_LOAD_X23 == 0x394002ffu32,
        PROBE_LOAD_X23_31 == 0x39407effu32,
        PROBE_SP == 0xb94003ffu32,
        PROBE_SP_BELOW == 0xb85fc3ffu32,
        STR_X30_FRAME == 0xf9002f9eu32,
        PROBE_STORE == 0x383f01ffu32,
        PROBE_STORE_X23 == 0x383f02ffu32,
        probe_store_c(4) == 0x383f009fu32,
        cut_byte(1u32, 2u32, true) == 0x38214b02u32,
        cut_byte(23u32, 2u32, true) == 0x38374b02u32,
        wide_word(2u32, true) == 0xf90002e2u32,
        indexed_word(2u32, true, true, 8) == 0xf8008ee2u32,
        indexed_word(2u32, true, true, 1) == 0xf8001ee2u32,
        mark_load_c(2) == 0x397ffc5fu32,
        probe_load_c(2, 0) == 0x3940005fu32,
        probe_store_c(2) == 0x383f005fu32,
{
    assert(cut_byte(1u32, 2u32, false) == 0x38614b02u32) by (compute);
    assert(cut_byte(23u32, 2u32, false) == 0x38774b02u32) by (compute);
    assert(wide_word(2u32, false) == 0xf94002e2u32) by (compute);
    assert(indexed_word(2u32, false, true, 8) == 0xf8408ee2u32) by (compute);
    assert(indexed_word(2u32, false, true, 1) == 0xf8401ee2u32) by (compute);
    assert(PROBE_LOAD_LAST == 0x39401dffu32) by (compute);
    assert(mark_load_c(4) == 0x397ffc9fu32) by (compute);
    assert(probe_load_c(4, 0) == 0x3940009fu32) by (compute);
    assert(probe_load_c(4, 7) == 0x39401c9fu32) by (compute);
    assert(LDRB_MARK == 0x397ffdffu32) by (compute);
    assert(PROBE_LOAD_FIRST == 0x394001ffu32) by (compute);
    assert(PROBE_LOAD_X23 == 0x394002ffu32) by (compute);
    assert(PROBE_LOAD_X23_31 == 0x39407effu32) by (compute);
    assert(PROBE_SP == 0xb94003ffu32) by (compute);
    assert(PROBE_SP_BELOW == 0xb85fc3ffu32) by (compute);
    assert(STR_X30_FRAME == 0xf9002f9eu32) by (compute);
    assert(PROBE_STORE == 0x383f01ffu32) by (compute);
    assert(PROBE_STORE_X23 == 0x383f02ffu32) by (compute);
    assert(probe_store_c(4) == 0x383f009fu32) by (compute);
    assert(cut_byte(1u32, 2u32, true) == 0x38214b02u32) by (compute);
    assert(cut_byte(23u32, 2u32, true) == 0x38374b02u32) by (compute);
    assert(wide_word(2u32, true) == 0xf90002e2u32) by (compute);
    assert(indexed_word(2u32, true, true, 8) == 0xf8008ee2u32) by (compute);
    assert(indexed_word(2u32, true, true, 1) == 0xf8001ee2u32) by (compute);
    assert(mark_load_c(2) == 0x397ffc5fu32) by (compute);
    assert(probe_load_c(2, 0) == 0x3940005fu32) by (compute);
    assert(probe_store_c(2) == 0x383f005fu32) by (compute);
}

/// cut_byte(1u32, 2u32, false): Arm's decode.
proof fn lemma_decode_cut_byte_1()
    ensures
        decoded_load_store(word_bits(0x38614b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x38614b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// cut_byte(1u32, 2u32, false): the operands the model reads, one operand at a time.
proof fn lemma_operands_cut_byte_1(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38614b02u32, register_offset_operands(RegisterWidth::Bits32, true), 1)
            == Some((seq![(2u32, RegisterWidth::Bits32)], false, Some((24u32, Indexing::Offset)), (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38614b02u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x38614b02u32, 0, 5, 0x1f, 2);
    assert((0x38614b02u64 >> 5u64) & 0x1fu64 == 24u64) by (bit_vector);
    lemma_field(0x38614b02u32, 5, 5, 0x1f, 24);
    assert((0x38614b02u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0x38614b02u32, 16, 5, 0x1f, 1);
    assert((0x38614b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614b02u32, 15, 1, 0x1, 0);
    assert((0x38614b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614b02u32, 13, 1, 0x1, 0);
    assert((0x38614b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614b02u32, 12, 1, 0x1, 0);
    let ops = register_offset_operands(RegisterWidth::Bits32, true);
    lemma_no_operand(p, 0x38614b02u32, 1);
    lemma_push_operand(p, 0x38614b02u32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x38614b02u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) });
    lemma_offset_cut_byte_1(p);
    lemma_last_operand(p, 0x38614b02u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// cut_byte(1u32, 2u32, false): its offset, read alone.
proof fn lemma_offset_cut_byte_1(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38614b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38614b02u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0x38614b02u32, 16, 5, 0x1f, 1);
    assert((0x38614b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614b02u32, 15, 1, 0x1, 0);
    assert((0x38614b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614b02u32, 13, 1, 0x1, 0);
    assert((0x38614b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614b02u32, 12, 1, 0x1, 0);
    assert(seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x38614b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000)))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT cut_byte(1u32, 2u32, false), in the window from `lo` up to `hi`.
pub proof fn lemma_model_cut_byte_1(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x38614b02u32);
            &&& s.accesses == seq![((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& !s.after.ended ==> s.after.x[2] < 256
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x38614b02u32);
        &&& s.accesses == seq![((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& !s.after.ended ==> s.after.x[2] < 256
    } by {
        lemma_decode_cut_byte_1();
        assert(operands_of(0x38614b02u32) == register_offset_operands(RegisterWidth::Bits32, true));
        lemma_operands_read(m);
        lemma_operands_cut_byte_1(processor_at(m));
        lemma_access(lo, hi, m, 0x38614b02u32, register_offset_operands(RegisterWidth::Bits32, true), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits32)], false, 24u32, Indexing::Offset, (m.x[1] as int % 0x1_0000_0000));
        lemma_low_word(m.x[1]);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[24] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// cut_byte(23u32, 2u32, false): Arm's decode.
proof fn lemma_decode_cut_byte_23()
    ensures
        decoded_load_store(word_bits(0x38774b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x38774b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// cut_byte(23u32, 2u32, false): the operands the model reads, one operand at a time.
proof fn lemma_operands_cut_byte_23(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38774b02u32, register_offset_operands(RegisterWidth::Bits32, true), 1)
            == Some((seq![(2u32, RegisterWidth::Bits32)], false, Some((24u32, Indexing::Offset)), (p.general_purpose_registers@[23] as int % 0x1_0000_0000))),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38774b02u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x38774b02u32, 0, 5, 0x1f, 2);
    assert((0x38774b02u64 >> 5u64) & 0x1fu64 == 24u64) by (bit_vector);
    lemma_field(0x38774b02u32, 5, 5, 0x1f, 24);
    assert((0x38774b02u64 >> 16u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x38774b02u32, 16, 5, 0x1f, 23);
    assert((0x38774b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38774b02u32, 15, 1, 0x1, 0);
    assert((0x38774b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38774b02u32, 13, 1, 0x1, 0);
    assert((0x38774b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38774b02u32, 12, 1, 0x1, 0);
    let ops = register_offset_operands(RegisterWidth::Bits32, true);
    lemma_no_operand(p, 0x38774b02u32, 1);
    lemma_push_operand(p, 0x38774b02u32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x38774b02u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) });
    lemma_offset_cut_byte_23(p);
    lemma_last_operand(p, 0x38774b02u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// cut_byte(23u32, 2u32, false): its offset, read alone.
proof fn lemma_offset_cut_byte_23(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38774b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[23] as int % 0x1_0000_0000))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38774b02u64 >> 16u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x38774b02u32, 16, 5, 0x1f, 23);
    assert((0x38774b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38774b02u32, 15, 1, 0x1, 0);
    assert((0x38774b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38774b02u32, 13, 1, 0x1, 0);
    assert((0x38774b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38774b02u32, 12, 1, 0x1, 0);
    assert(seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x38774b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[23] as int % 0x1_0000_0000)))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT cut_byte(23u32, 2u32, false), in the window from `lo` up to `hi`.
pub proof fn lemma_model_cut_byte_23(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x38774b02u32);
            &&& s.accesses == seq![((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& !s.after.ended ==> s.after.x[2] < 256
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x38774b02u32);
        &&& s.accesses == seq![((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& !s.after.ended ==> s.after.x[2] < 256
    } by {
        lemma_decode_cut_byte_23();
        assert(operands_of(0x38774b02u32) == register_offset_operands(RegisterWidth::Bits32, true));
        lemma_operands_read(m);
        lemma_operands_cut_byte_23(processor_at(m));
        lemma_access(lo, hi, m, 0x38774b02u32, register_offset_operands(RegisterWidth::Bits32, true), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits32)], false, 24u32, Indexing::Offset, (m.x[23] as int % 0x1_0000_0000));
        lemma_low_word(m.x[23]);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[24] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// wide_word(2u32, false): Arm's decode.
proof fn lemma_decode_wide_word()
    ensures
        decoded_load_store(word_bits(0xf94002e2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf94002e2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// wide_word(2u32, false): the operands the model reads, one operand at a time.
proof fn lemma_operands_wide_word(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf94002e2u32, unsigned_offset(RegisterWidth::Bits64, true, 3), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf94002e2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf94002e2u32, 0, 5, 0x1f, 2);
    assert((0xf94002e2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf94002e2u32, 5, 5, 0x1f, 23);
    assert((0xf94002e2u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf94002e2u32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits64, true, 3);
    lemma_no_operand(p, 0xf94002e2u32, 8);
    lemma_push_operand(p, 0xf94002e2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf94002e2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_wide_word(p);
    lemma_last_operand(p, 0xf94002e2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// wide_word(2u32, false): its offset, read alone.
proof fn lemma_offset_wide_word(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf94002e2u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf94002e2u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf94002e2u32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf94002e2u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT wide_word(2u32, false), in the window from `lo` up to `hi`.
pub proof fn lemma_model_wide_word(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf94002e2u32);
            &&& s.accesses == seq![((m.x[23] as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf94002e2u32);
        &&& s.accesses == seq![((m.x[23] as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_wide_word();
        assert(operands_of(0xf94002e2u32) == unsigned_offset(RegisterWidth::Bits64, true, 3));
        lemma_operands_read(m);
        lemma_operands_wide_word(processor_at(m));
        lemma_access(lo, hi, m, 0xf94002e2u32, unsigned_offset(RegisterWidth::Bits64, true, 3), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// indexed_word(2u32, false, true, 8): Arm's decode.
proof fn lemma_decode_indexed_8()
    ensures
        decoded_load_store(word_bits(0xf8408ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf8408ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// indexed_word(2u32, false, true, 8): the operands the model reads, one operand at a time.
proof fn lemma_operands_indexed_8(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8408ee2u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PreIndex)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8408ee2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf8408ee2u32, 0, 5, 0x1f, 2);
    assert((0xf8408ee2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf8408ee2u32, 5, 5, 0x1f, 23);
    assert((0xf8408ee2u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8408ee2u32, 12, 9, 0x1ff, 8);
    let ops = nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex);
    lemma_no_operand(p, 0xf8408ee2u32, 8);
    lemma_push_operand(p, 0xf8408ee2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf8408ee2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_indexed_8(p);
    lemma_last_operand(p, 0xf8408ee2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// indexed_word(2u32, false, true, 8): its offset, read alone.
proof fn lemma_offset_indexed_8(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8408ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8408ee2u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8408ee2u32, 12, 9, 0x1ff, 8);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf8408ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT indexed_word(2u32, false, true, 8), in the window from `lo` up to `hi`.
pub proof fn lemma_model_indexed_8(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf8408ee2u32);
            &&& s.accesses == seq![((m.x[23] + 8) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 8) % two_to_64() && (m.x[23] + 8) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 8) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf8408ee2u32);
        &&& s.accesses == seq![((m.x[23] + 8) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 8) % two_to_64() && (m.x[23] + 8) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 8) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_indexed_8();
        assert(operands_of(0xf8408ee2u32) == nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_indexed_8(processor_at(m));
        lemma_access(lo, hi, m, 0xf8408ee2u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PreIndex, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// indexed_word(2u32, false, true, 1): Arm's decode.
proof fn lemma_decode_indexed_1()
    ensures
        decoded_load_store(word_bits(0xf8401ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf8401ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// indexed_word(2u32, false, true, 1): the operands the model reads, one operand at a time.
proof fn lemma_operands_indexed_1(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8401ee2u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PreIndex)), 1)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8401ee2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf8401ee2u32, 0, 5, 0x1f, 2);
    assert((0xf8401ee2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf8401ee2u32, 5, 5, 0x1f, 23);
    assert((0xf8401ee2u64 >> 12u64) & 0x1ffu64 == 1u64) by (bit_vector);
    lemma_field(0xf8401ee2u32, 12, 9, 0x1ff, 1);
    let ops = nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex);
    lemma_no_operand(p, 0xf8401ee2u32, 8);
    lemma_push_operand(p, 0xf8401ee2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf8401ee2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_indexed_1(p);
    lemma_last_operand(p, 0xf8401ee2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// indexed_word(2u32, false, true, 1): its offset, read alone.
proof fn lemma_offset_indexed_1(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8401ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 1)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8401ee2u64 >> 12u64) & 0x1ffu64 == 1u64) by (bit_vector);
    lemma_field(0xf8401ee2u32, 12, 9, 0x1ff, 1);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf8401ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 1))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT indexed_word(2u32, false, true, 1), in the window from `lo` up to `hi`.
pub proof fn lemma_model_indexed_1(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf8401ee2u32);
            &&& s.accesses == seq![((m.x[23] + 1) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 1) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 1) % two_to_64() && (m.x[23] + 1) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 1) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf8401ee2u32);
        &&& s.accesses == seq![((m.x[23] + 1) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 1) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 1) % two_to_64() && (m.x[23] + 1) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 1) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_indexed_1();
        assert(operands_of(0xf8401ee2u32) == nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_indexed_1(processor_at(m));
        lemma_access(lo, hi, m, 0xf8401ee2u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PreIndex, 1);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_LOAD_LAST: Arm's decode.
proof fn lemma_decode_probe_load_last()
    ensures
        decoded_load_store(word_bits(0x39401dffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x39401dffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// PROBE_LOAD_LAST: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_last(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x39401dffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((15u32, Indexing::Offset)), 7)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x39401dffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x39401dffu32, 0, 5, 0x1f, 31);
    assert((0x39401dffu64 >> 5u64) & 0x1fu64 == 15u64) by (bit_vector);
    lemma_field(0x39401dffu32, 5, 5, 0x1f, 15);
    assert((0x39401dffu64 >> 10u64) & 0xfffu64 == 7u64) by (bit_vector);
    lemma_field(0x39401dffu32, 10, 12, 0xfff, 7);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x39401dffu32, 1);
    lemma_push_operand(p, 0x39401dffu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x39401dffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_last(p);
    lemma_last_operand(p, 0x39401dffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// PROBE_LOAD_LAST: its offset, read alone.
proof fn lemma_offset_probe_load_last(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x39401dffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 7)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x39401dffu64 >> 10u64) & 0xfffu64 == 7u64) by (bit_vector);
    lemma_field(0x39401dffu32, 10, 12, 0xfff, 7);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x39401dffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 7))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT PROBE_LOAD_LAST, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_last(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x39401dffu32);
            &&& s.accesses == seq![((m.x[15] + 7) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[15] + 7) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] + 7) % two_to_64() && (m.x[15] + 7) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x39401dffu32);
        &&& s.accesses == seq![((m.x[15] + 7) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[15] + 7) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] + 7) % two_to_64() && (m.x[15] + 7) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_last();
        assert(operands_of(0x39401dffu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_last(processor_at(m));
        lemma_access(lo, hi, m, 0x39401dffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 15u32, Indexing::Offset, 7);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[15] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// mark_load_c(4): Arm's decode.
proof fn lemma_decode_mark_load_4()
    ensures
        decoded_load_store(word_bits(0x397ffc9fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x397ffc9fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// mark_load_c(4): the operands the model reads, one operand at a time.
proof fn lemma_operands_mark_load_4(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x397ffc9fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((4u32, Indexing::Offset)), 4095)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x397ffc9fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x397ffc9fu32, 0, 5, 0x1f, 31);
    assert((0x397ffc9fu64 >> 5u64) & 0x1fu64 == 4u64) by (bit_vector);
    lemma_field(0x397ffc9fu32, 5, 5, 0x1f, 4);
    assert((0x397ffc9fu64 >> 10u64) & 0xfffu64 == 4095u64) by (bit_vector);
    lemma_field(0x397ffc9fu32, 10, 12, 0xfff, 4095);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x397ffc9fu32, 1);
    lemma_push_operand(p, 0x397ffc9fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x397ffc9fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_mark_load_4(p);
    lemma_last_operand(p, 0x397ffc9fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// mark_load_c(4): its offset, read alone.
proof fn lemma_offset_mark_load_4(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x397ffc9fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 4095)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x397ffc9fu64 >> 10u64) & 0xfffu64 == 4095u64) by (bit_vector);
    lemma_field(0x397ffc9fu32, 10, 12, 0xfff, 4095);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x397ffc9fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 4095))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT mark_load_c(4), in the window from `lo` up to `hi`.
pub proof fn lemma_model_mark_load_4(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x397ffc9fu32);
            &&& s.accesses == seq![((m.x[4] + 4095) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[4] + 4095) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] + 4095) % two_to_64() && (m.x[4] + 4095) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x397ffc9fu32);
        &&& s.accesses == seq![((m.x[4] + 4095) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[4] + 4095) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] + 4095) % two_to_64() && (m.x[4] + 4095) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_mark_load_4();
        assert(operands_of(0x397ffc9fu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_mark_load_4(processor_at(m));
        lemma_access(lo, hi, m, 0x397ffc9fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 4u32, Indexing::Offset, 4095);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[4] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// probe_load_c(4, 0): Arm's decode.
proof fn lemma_decode_probe_load_4_0()
    ensures
        decoded_load_store(word_bits(0x3940009fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x3940009fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// probe_load_c(4, 0): the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_4_0(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x3940009fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((4u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x3940009fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x3940009fu32, 0, 5, 0x1f, 31);
    assert((0x3940009fu64 >> 5u64) & 0x1fu64 == 4u64) by (bit_vector);
    lemma_field(0x3940009fu32, 5, 5, 0x1f, 4);
    assert((0x3940009fu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x3940009fu32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x3940009fu32, 1);
    lemma_push_operand(p, 0x3940009fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x3940009fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_4_0(p);
    lemma_last_operand(p, 0x3940009fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// probe_load_c(4, 0): its offset, read alone.
proof fn lemma_offset_probe_load_4_0(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x3940009fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x3940009fu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x3940009fu32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x3940009fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT probe_load_c(4, 0), in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_4_0(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x3940009fu32);
            &&& s.accesses == seq![((m.x[4] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[4] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] as int) && (m.x[4] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x3940009fu32);
        &&& s.accesses == seq![((m.x[4] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[4] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] as int) && (m.x[4] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_4_0();
        assert(operands_of(0x3940009fu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_4_0(processor_at(m));
        lemma_access(lo, hi, m, 0x3940009fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 4u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[4] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// probe_load_c(4, 7): Arm's decode.
proof fn lemma_decode_probe_load_4_7()
    ensures
        decoded_load_store(word_bits(0x39401c9fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x39401c9fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// probe_load_c(4, 7): the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_4_7(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x39401c9fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((4u32, Indexing::Offset)), 7)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x39401c9fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x39401c9fu32, 0, 5, 0x1f, 31);
    assert((0x39401c9fu64 >> 5u64) & 0x1fu64 == 4u64) by (bit_vector);
    lemma_field(0x39401c9fu32, 5, 5, 0x1f, 4);
    assert((0x39401c9fu64 >> 10u64) & 0xfffu64 == 7u64) by (bit_vector);
    lemma_field(0x39401c9fu32, 10, 12, 0xfff, 7);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x39401c9fu32, 1);
    lemma_push_operand(p, 0x39401c9fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x39401c9fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_4_7(p);
    lemma_last_operand(p, 0x39401c9fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// probe_load_c(4, 7): its offset, read alone.
proof fn lemma_offset_probe_load_4_7(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x39401c9fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 7)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x39401c9fu64 >> 10u64) & 0xfffu64 == 7u64) by (bit_vector);
    lemma_field(0x39401c9fu32, 10, 12, 0xfff, 7);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x39401c9fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 7))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT probe_load_c(4, 7), in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_4_7(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x39401c9fu32);
            &&& s.accesses == seq![((m.x[4] + 7) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[4] + 7) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] + 7) % two_to_64() && (m.x[4] + 7) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x39401c9fu32);
        &&& s.accesses == seq![((m.x[4] + 7) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[4] + 7) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] + 7) % two_to_64() && (m.x[4] + 7) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_4_7();
        assert(operands_of(0x39401c9fu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_4_7(processor_at(m));
        lemma_access(lo, hi, m, 0x39401c9fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 4u32, Indexing::Offset, 7);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[4] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// LDRB_MARK: Arm's decode.
proof fn lemma_decode_ldrb_mark()
    ensures
        decoded_load_store(word_bits(0x397ffdffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x397ffdffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// LDRB_MARK: the operands the model reads, one operand at a time.
proof fn lemma_operands_ldrb_mark(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x397ffdffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((15u32, Indexing::Offset)), 4095)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x397ffdffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x397ffdffu32, 0, 5, 0x1f, 31);
    assert((0x397ffdffu64 >> 5u64) & 0x1fu64 == 15u64) by (bit_vector);
    lemma_field(0x397ffdffu32, 5, 5, 0x1f, 15);
    assert((0x397ffdffu64 >> 10u64) & 0xfffu64 == 4095u64) by (bit_vector);
    lemma_field(0x397ffdffu32, 10, 12, 0xfff, 4095);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x397ffdffu32, 1);
    lemma_push_operand(p, 0x397ffdffu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x397ffdffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_ldrb_mark(p);
    lemma_last_operand(p, 0x397ffdffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// LDRB_MARK: its offset, read alone.
proof fn lemma_offset_ldrb_mark(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x397ffdffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 4095)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x397ffdffu64 >> 10u64) & 0xfffu64 == 4095u64) by (bit_vector);
    lemma_field(0x397ffdffu32, 10, 12, 0xfff, 4095);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x397ffdffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 4095))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT LDRB_MARK, in the window from `lo` up to `hi`.
pub proof fn lemma_model_ldrb_mark(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x397ffdffu32);
            &&& s.accesses == seq![((m.x[15] + 4095) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[15] + 4095) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] + 4095) % two_to_64() && (m.x[15] + 4095) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x397ffdffu32);
        &&& s.accesses == seq![((m.x[15] + 4095) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[15] + 4095) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] + 4095) % two_to_64() && (m.x[15] + 4095) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_ldrb_mark();
        assert(operands_of(0x397ffdffu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_ldrb_mark(processor_at(m));
        lemma_access(lo, hi, m, 0x397ffdffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 15u32, Indexing::Offset, 4095);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[15] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_LOAD_FIRST: Arm's decode.
proof fn lemma_decode_probe_load_first()
    ensures
        decoded_load_store(word_bits(0x394001ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x394001ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// PROBE_LOAD_FIRST: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_first(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x394001ffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((15u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x394001ffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x394001ffu32, 0, 5, 0x1f, 31);
    assert((0x394001ffu64 >> 5u64) & 0x1fu64 == 15u64) by (bit_vector);
    lemma_field(0x394001ffu32, 5, 5, 0x1f, 15);
    assert((0x394001ffu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x394001ffu32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x394001ffu32, 1);
    lemma_push_operand(p, 0x394001ffu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x394001ffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_first(p);
    lemma_last_operand(p, 0x394001ffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// PROBE_LOAD_FIRST: its offset, read alone.
proof fn lemma_offset_probe_load_first(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x394001ffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x394001ffu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x394001ffu32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x394001ffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT PROBE_LOAD_FIRST, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_first(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x394001ffu32);
            &&& s.accesses == seq![((m.x[15] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[15] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] as int) && (m.x[15] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x394001ffu32);
        &&& s.accesses == seq![((m.x[15] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[15] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] as int) && (m.x[15] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_first();
        assert(operands_of(0x394001ffu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_first(processor_at(m));
        lemma_access(lo, hi, m, 0x394001ffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 15u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[15] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_LOAD_X23: Arm's decode.
proof fn lemma_decode_probe_load_x23()
    ensures
        decoded_load_store(word_bits(0x394002ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x394002ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// PROBE_LOAD_X23: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x394002ffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((23u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x394002ffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x394002ffu32, 0, 5, 0x1f, 31);
    assert((0x394002ffu64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x394002ffu32, 5, 5, 0x1f, 23);
    assert((0x394002ffu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x394002ffu32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x394002ffu32, 1);
    lemma_push_operand(p, 0x394002ffu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x394002ffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_x23(p);
    lemma_last_operand(p, 0x394002ffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// PROBE_LOAD_X23: its offset, read alone.
proof fn lemma_offset_probe_load_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x394002ffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x394002ffu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x394002ffu32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x394002ffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT PROBE_LOAD_X23, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_x23(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x394002ffu32);
            &&& s.accesses == seq![((m.x[23] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x394002ffu32);
        &&& s.accesses == seq![((m.x[23] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_x23();
        assert(operands_of(0x394002ffu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_x23(processor_at(m));
        lemma_access(lo, hi, m, 0x394002ffu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 23u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_LOAD_X23_31: Arm's decode.
proof fn lemma_decode_probe_load_x23_31()
    ensures
        decoded_load_store(word_bits(0x39407effu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x39407effu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// PROBE_LOAD_X23_31: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_x23_31(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x39407effu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((23u32, Indexing::Offset)), 31)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x39407effu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x39407effu32, 0, 5, 0x1f, 31);
    assert((0x39407effu64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x39407effu32, 5, 5, 0x1f, 23);
    assert((0x39407effu64 >> 10u64) & 0xfffu64 == 31u64) by (bit_vector);
    lemma_field(0x39407effu32, 10, 12, 0xfff, 31);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x39407effu32, 1);
    lemma_push_operand(p, 0x39407effu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x39407effu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_x23_31(p);
    lemma_last_operand(p, 0x39407effu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// PROBE_LOAD_X23_31: its offset, read alone.
proof fn lemma_offset_probe_load_x23_31(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x39407effu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 31)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x39407effu64 >> 10u64) & 0xfffu64 == 31u64) by (bit_vector);
    lemma_field(0x39407effu32, 10, 12, 0xfff, 31);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x39407effu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 31))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT PROBE_LOAD_X23_31, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_x23_31(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x39407effu32);
            &&& s.accesses == seq![((m.x[23] + 31) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 31) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 31) % two_to_64() && (m.x[23] + 31) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x39407effu32);
        &&& s.accesses == seq![((m.x[23] + 31) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 31) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 31) % two_to_64() && (m.x[23] + 31) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_x23_31();
        assert(operands_of(0x39407effu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_x23_31(processor_at(m));
        lemma_access(lo, hi, m, 0x39407effu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 23u32, Indexing::Offset, 31);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_SP: Arm's decode.
proof fn lemma_decode_probe_sp()
    ensures
        decoded_load_store(word_bits(0xb94003ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xb94003ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked })) by (compute_only);
}

/// PROBE_SP: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_sp(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xb94003ffu32, unsigned_offset(RegisterWidth::Bits32, true, 2), 4)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((31u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xb94003ffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xb94003ffu32, 0, 5, 0x1f, 31);
    assert((0xb94003ffu64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xb94003ffu32, 5, 5, 0x1f, 31);
    assert((0xb94003ffu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xb94003ffu32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 2);
    lemma_no_operand(p, 0xb94003ffu32, 4);
    lemma_push_operand(p, 0xb94003ffu32, Seq::<Operand>::empty(), ops[0], 4);
    lemma_push_operand(p, 0xb94003ffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 4);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 2 });
    lemma_offset_probe_sp(p);
    lemma_last_operand(p, 0xb94003ffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 4);
}

/// PROBE_SP: its offset, read alone.
proof fn lemma_offset_probe_sp(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xb94003ffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 2 }], 4)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xb94003ffu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xb94003ffu32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 2 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xb94003ffu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 2 }], 4)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT PROBE_SP, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_sp(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xb94003ffu32);
            &&& s.accesses == seq![((m.sp as int), 4nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp as int) + 4 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 4 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xb94003ffu32);
        &&& s.accesses == seq![((m.sp as int), 4nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp as int) + 4 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 4 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_sp();
        assert(operands_of(0xb94003ffu32) == unsigned_offset(RegisterWidth::Bits32, true, 2));
        lemma_operands_read(m);
        lemma_operands_probe_sp(processor_at(m));
        lemma_access(lo, hi, m, 0xb94003ffu32, unsigned_offset(RegisterWidth::Bits32, true, 2), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 31u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_SP_BELOW: Arm's decode.
proof fn lemma_decode_probe_sp_below()
    ensures
        decoded_load_store(word_bits(0xb85fc3ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xb85fc3ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked })) by (compute_only);
}

/// PROBE_SP_BELOW: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_sp_below(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xb85fc3ffu32, nine_bit_offset(RegisterWidth::Bits32, true, Indexing::Offset), 4)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((31u32, Indexing::Offset)), 18446744073709551612)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xb85fc3ffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xb85fc3ffu32, 0, 5, 0x1f, 31);
    assert((0xb85fc3ffu64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xb85fc3ffu32, 5, 5, 0x1f, 31);
    assert((0xb85fc3ffu64 >> 12u64) & 0x1ffu64 == 508u64) by (bit_vector);
    lemma_field(0xb85fc3ffu32, 12, 9, 0x1ff, 508);
    let ops = nine_bit_offset(RegisterWidth::Bits32, true, Indexing::Offset);
    lemma_no_operand(p, 0xb85fc3ffu32, 4);
    lemma_push_operand(p, 0xb85fc3ffu32, Seq::<Operand>::empty(), ops[0], 4);
    lemma_push_operand(p, 0xb85fc3ffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 4);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_probe_sp_below(p);
    lemma_last_operand(p, 0xb85fc3ffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 4);
}

/// PROBE_SP_BELOW: its offset, read alone.
proof fn lemma_offset_probe_sp_below(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xb85fc3ffu32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 4)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 18446744073709551612)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xb85fc3ffu64 >> 12u64) & 0x1ffu64 == 508u64) by (bit_vector);
    lemma_field(0xb85fc3ffu32, 12, 9, 0x1ff, 508);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xb85fc3ffu32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 4)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 18446744073709551612))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT PROBE_SP_BELOW, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_sp_below(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xb85fc3ffu32);
            &&& s.accesses == seq![((m.sp + -4) % two_to_64(), 4nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp + -4) % two_to_64() + 4 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + -4) % two_to_64() && (m.sp + -4) % two_to_64() + 4 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xb85fc3ffu32);
        &&& s.accesses == seq![((m.sp + -4) % two_to_64(), 4nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp + -4) % two_to_64() + 4 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + -4) % two_to_64() && (m.sp + -4) % two_to_64() + 4 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_sp_below();
        assert(operands_of(0xb85fc3ffu32) == nine_bit_offset(RegisterWidth::Bits32, true, Indexing::Offset));
        lemma_operands_read(m);
        lemma_operands_probe_sp_below(processor_at(m));
        lemma_access(lo, hi, m, 0xb85fc3ffu32, nine_bit_offset(RegisterWidth::Bits32, true, Indexing::Offset), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 31u32, Indexing::Offset, 18446744073709551612);
        vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(m.sp + -4, two_to_64());
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// STR_X30_FRAME: Arm's decode.
proof fn lemma_decode_str_x30_frame()
    ensures
        decoded_load_store(word_bits(0xf9002f9eu32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf9002f9eu32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// STR_X30_FRAME: the operands the model reads, one operand at a time.
proof fn lemma_operands_str_x30_frame(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9002f9eu32, unsigned_offset(RegisterWidth::Bits64, false, 3), 8)
            == Some((seq![(30u32, RegisterWidth::Bits64)], false, Some((28u32, Indexing::Offset)), 88)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9002f9eu64 >> 0u64) & 0x1fu64 == 30u64) by (bit_vector);
    lemma_field(0xf9002f9eu32, 0, 5, 0x1f, 30);
    assert((0xf9002f9eu64 >> 5u64) & 0x1fu64 == 28u64) by (bit_vector);
    lemma_field(0xf9002f9eu32, 5, 5, 0x1f, 28);
    assert((0xf9002f9eu64 >> 10u64) & 0xfffu64 == 11u64) by (bit_vector);
    lemma_field(0xf9002f9eu32, 10, 12, 0xfff, 11);
    let ops = unsigned_offset(RegisterWidth::Bits64, false, 3);
    lemma_no_operand(p, 0xf9002f9eu32, 8);
    lemma_push_operand(p, 0xf9002f9eu32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf9002f9eu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_str_x30_frame(p);
    lemma_last_operand(p, 0xf9002f9eu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// STR_X30_FRAME: its offset, read alone.
proof fn lemma_offset_str_x30_frame(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9002f9eu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 88)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9002f9eu64 >> 10u64) & 0xfffu64 == 11u64) by (bit_vector);
    lemma_field(0xf9002f9eu32, 10, 12, 0xfff, 11);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf9002f9eu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 88))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT STR_X30_FRAME, in the window from `lo` up to `hi`.
pub proof fn lemma_model_str_x30_frame(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf9002f9eu32);
            &&& s.accesses == seq![((m.x[28] + 88) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[28] + 88) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[28] + 88) % two_to_64() && (m.x[28] + 88) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[28] + 0) % two_to_64() == m.x[28] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf9002f9eu32);
        &&& s.accesses == seq![((m.x[28] + 88) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[28] + 88) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[28] + 88) % two_to_64() && (m.x[28] + 88) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[28] + 0) % two_to_64() == m.x[28] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_str_x30_frame();
        assert(operands_of(0xf9002f9eu32) == unsigned_offset(RegisterWidth::Bits64, false, 3));
        lemma_operands_read(m);
        lemma_operands_str_x30_frame(processor_at(m));
        lemma_access(lo, hi, m, 0xf9002f9eu32, unsigned_offset(RegisterWidth::Bits64, false, 3), LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }, seq![(30u32, RegisterWidth::Bits64)], false, 28u32, Indexing::Offset, 88);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[28] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// quad_pair: Arm's decode.
proof fn lemma_decode_quad_pair()
    ensures
        decoded_load_store(word_bits(0xad0007e0u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 16, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xad0007e0u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 16, alignment: Alignment::Unchecked })) by (compute_only);
}

/// quad_pair: the operands the model reads, one operand at a time.
proof fn lemma_operands_quad_pair(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xad0007e0u32, quad_pair_operands(false), 16)
            == Some((seq![(0u32, RegisterWidth::Bits64), (1u32, RegisterWidth::Bits64)], true, Some((31u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xad0007e0u64 >> 0u64) & 0x1fu64 == 0u64) by (bit_vector);
    lemma_field(0xad0007e0u32, 0, 5, 0x1f, 0);
    assert((0xad0007e0u64 >> 10u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xad0007e0u32, 10, 5, 0x1f, 1);
    assert((0xad0007e0u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xad0007e0u32, 5, 5, 0x1f, 31);
    assert((0xad0007e0u64 >> 15u64) & 0x7fu64 == 0u64) by (bit_vector);
    lemma_field(0xad0007e0u32, 15, 7, 0x7f, 0);
    let ops = quad_pair_operands(false);
    lemma_no_operand(p, 0xad0007e0u32, 16);
    lemma_push_operand(p, 0xad0007e0u32, Seq::<Operand>::empty(), ops[0], 16);
    lemma_push_operand(p, 0xad0007e0u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 16);
    lemma_push_operand(p, 0xad0007e0u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 16);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 4 });
    lemma_offset_quad_pair(p);
    lemma_last_operand(p, 0xad0007e0u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 16);
}

/// quad_pair: its offset, read alone.
proof fn lemma_offset_quad_pair(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xad0007e0u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 4 }], 16)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xad0007e0u64 >> 15u64) & 0x7fu64 == 0u64) by (bit_vector);
    lemma_field(0xad0007e0u32, 15, 7, 0x7f, 0);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 4 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xad0007e0u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 4 }], 16)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT quad_pair, in the window from `lo` up to `hi`.
pub proof fn lemma_model_quad_pair(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xad0007e0u32);
            &&& s.accesses == seq![((m.sp as int), 32nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp as int) + 32 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 32 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xad0007e0u32);
        &&& s.accesses == seq![((m.sp as int), 32nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp as int) + 32 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 32 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_quad_pair();
        assert(operands_of(0xad0007e0u32) == quad_pair_operands(false));
        lemma_operands_read(m);
        lemma_operands_quad_pair(processor_at(m));
        lemma_access(lo, hi, m, 0xad0007e0u32, quad_pair_operands(false), LoadStoreOperation { transfer: Transfer::Store, bytes: 16, alignment: Alignment::Unchecked }, seq![(0u32, RegisterWidth::Bits64), (1u32, RegisterWidth::Bits64)], true, 31u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_STORE: Arm's decode.
proof fn lemma_decode_probe_store()
    ensures
        decoded_load_store(word_bits(0x383f01ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x383f01ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes })) by (compute_only);
}

/// PROBE_STORE: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x383f01ffu32, atomic_operands(), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, Some((15u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x383f01ffu64 >> 16u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f01ffu32, 16, 5, 0x1f, 31);
    assert((0x383f01ffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f01ffu32, 0, 5, 0x1f, 31);
    assert((0x383f01ffu64 >> 5u64) & 0x1fu64 == 15u64) by (bit_vector);
    lemma_field(0x383f01ffu32, 5, 5, 0x1f, 15);
    let ops = atomic_operands();
    lemma_no_operand(p, 0x383f01ffu32, 1);
    lemma_push_operand(p, 0x383f01ffu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x383f01ffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    lemma_push_operand(p, 0x383f01ffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
}

/// THE MODEL AT PROBE_STORE, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x383f01ffu32);
            &&& s.accesses == seq![((m.x[15] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[15] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] as int) && (m.x[15] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x383f01ffu32);
        &&& s.accesses == seq![((m.x[15] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[15] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[15] as int) && (m.x[15] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[15] + 0) % two_to_64() == m.x[15] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_store();
        assert(operands_of(0x383f01ffu32) == atomic_operands());
        lemma_operands_read(m);
        lemma_operands_probe_store(processor_at(m));
        lemma_access(lo, hi, m, 0x383f01ffu32, atomic_operands(), LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }, seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, 15u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[15] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// PROBE_STORE_X23: Arm's decode.
proof fn lemma_decode_probe_store_x23()
    ensures
        decoded_load_store(word_bits(0x383f02ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x383f02ffu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes })) by (compute_only);
}

/// PROBE_STORE_X23: the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_store_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x383f02ffu32, atomic_operands(), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, Some((23u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x383f02ffu64 >> 16u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f02ffu32, 16, 5, 0x1f, 31);
    assert((0x383f02ffu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f02ffu32, 0, 5, 0x1f, 31);
    assert((0x383f02ffu64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x383f02ffu32, 5, 5, 0x1f, 23);
    let ops = atomic_operands();
    lemma_no_operand(p, 0x383f02ffu32, 1);
    lemma_push_operand(p, 0x383f02ffu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x383f02ffu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    lemma_push_operand(p, 0x383f02ffu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
}

/// THE MODEL AT PROBE_STORE_X23, in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_store_x23(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x383f02ffu32);
            &&& s.accesses == seq![((m.x[23] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x383f02ffu32);
        &&& s.accesses == seq![((m.x[23] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_store_x23();
        assert(operands_of(0x383f02ffu32) == atomic_operands());
        lemma_operands_read(m);
        lemma_operands_probe_store_x23(processor_at(m));
        lemma_access(lo, hi, m, 0x383f02ffu32, atomic_operands(), LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }, seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, 23u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// probe_store_c(4): Arm's decode.
proof fn lemma_decode_probe_store_4()
    ensures
        decoded_load_store(word_bits(0x383f009fu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x383f009fu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes })) by (compute_only);
}

/// probe_store_c(4): the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_store_4(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x383f009fu32, atomic_operands(), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, Some((4u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x383f009fu64 >> 16u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f009fu32, 16, 5, 0x1f, 31);
    assert((0x383f009fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f009fu32, 0, 5, 0x1f, 31);
    assert((0x383f009fu64 >> 5u64) & 0x1fu64 == 4u64) by (bit_vector);
    lemma_field(0x383f009fu32, 5, 5, 0x1f, 4);
    let ops = atomic_operands();
    lemma_no_operand(p, 0x383f009fu32, 1);
    lemma_push_operand(p, 0x383f009fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x383f009fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    lemma_push_operand(p, 0x383f009fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
}

/// THE MODEL AT probe_store_c(4), in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_store_4(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x383f009fu32);
            &&& s.accesses == seq![((m.x[4] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[4] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] as int) && (m.x[4] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x383f009fu32);
        &&& s.accesses == seq![((m.x[4] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[4] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[4] as int) && (m.x[4] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[4] + 0) % two_to_64() == m.x[4] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_store_4();
        assert(operands_of(0x383f009fu32) == atomic_operands());
        lemma_operands_read(m);
        lemma_operands_probe_store_4(processor_at(m));
        lemma_access(lo, hi, m, 0x383f009fu32, atomic_operands(), LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }, seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, 4u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[4] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// cut_byte(1u32, 2u32, true): Arm's decode.
proof fn lemma_decode_cut_byte_store()
    ensures
        decoded_load_store(word_bits(0x38214b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x38214b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// cut_byte(1u32, 2u32, true): the operands the model reads, one operand at a time.
proof fn lemma_operands_cut_byte_store(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38214b02u32, register_offset_operands(RegisterWidth::Bits32, false), 1)
            == Some((seq![(2u32, RegisterWidth::Bits32)], false, Some((24u32, Indexing::Offset)), (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38214b02u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x38214b02u32, 0, 5, 0x1f, 2);
    assert((0x38214b02u64 >> 5u64) & 0x1fu64 == 24u64) by (bit_vector);
    lemma_field(0x38214b02u32, 5, 5, 0x1f, 24);
    assert((0x38214b02u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0x38214b02u32, 16, 5, 0x1f, 1);
    assert((0x38214b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38214b02u32, 15, 1, 0x1, 0);
    assert((0x38214b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38214b02u32, 13, 1, 0x1, 0);
    assert((0x38214b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38214b02u32, 12, 1, 0x1, 0);
    let ops = register_offset_operands(RegisterWidth::Bits32, false);
    lemma_no_operand(p, 0x38214b02u32, 1);
    lemma_push_operand(p, 0x38214b02u32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x38214b02u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) });
    lemma_offset_cut_byte_store(p);
    lemma_last_operand(p, 0x38214b02u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// cut_byte(1u32, 2u32, true): its offset, read alone.
proof fn lemma_offset_cut_byte_store(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38214b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38214b02u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0x38214b02u32, 16, 5, 0x1f, 1);
    assert((0x38214b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38214b02u32, 15, 1, 0x1, 0);
    assert((0x38214b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38214b02u32, 13, 1, 0x1, 0);
    assert((0x38214b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38214b02u32, 12, 1, 0x1, 0);
    assert(seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x38214b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000)))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT cut_byte(1u32, 2u32, true), in the window from `lo` up to `hi`.
pub proof fn lemma_model_cut_byte_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x38214b02u32);
            &&& s.accesses == seq![((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x38214b02u32);
        &&& s.accesses == seq![((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_cut_byte_store();
        assert(operands_of(0x38214b02u32) == register_offset_operands(RegisterWidth::Bits32, false));
        lemma_operands_read(m);
        lemma_operands_cut_byte_store(processor_at(m));
        lemma_access(lo, hi, m, 0x38214b02u32, register_offset_operands(RegisterWidth::Bits32, false), LoadStoreOperation { transfer: Transfer::Store, bytes: 1, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits32)], false, 24u32, Indexing::Offset, (m.x[1] as int % 0x1_0000_0000));
        lemma_low_word(m.x[1]);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[24] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// cut_byte(23u32, 2u32, true): Arm's decode.
proof fn lemma_decode_cut_byte_23_store()
    ensures
        decoded_load_store(word_bits(0x38374b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x38374b02u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// cut_byte(23u32, 2u32, true): the operands the model reads, one operand at a time.
proof fn lemma_operands_cut_byte_23_store(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38374b02u32, register_offset_operands(RegisterWidth::Bits32, false), 1)
            == Some((seq![(2u32, RegisterWidth::Bits32)], false, Some((24u32, Indexing::Offset)), (p.general_purpose_registers@[23] as int % 0x1_0000_0000))),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38374b02u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x38374b02u32, 0, 5, 0x1f, 2);
    assert((0x38374b02u64 >> 5u64) & 0x1fu64 == 24u64) by (bit_vector);
    lemma_field(0x38374b02u32, 5, 5, 0x1f, 24);
    assert((0x38374b02u64 >> 16u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x38374b02u32, 16, 5, 0x1f, 23);
    assert((0x38374b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38374b02u32, 15, 1, 0x1, 0);
    assert((0x38374b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38374b02u32, 13, 1, 0x1, 0);
    assert((0x38374b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38374b02u32, 12, 1, 0x1, 0);
    let ops = register_offset_operands(RegisterWidth::Bits32, false);
    lemma_no_operand(p, 0x38374b02u32, 1);
    lemma_push_operand(p, 0x38374b02u32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x38374b02u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) });
    lemma_offset_cut_byte_23_store(p);
    lemma_last_operand(p, 0x38374b02u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// cut_byte(23u32, 2u32, true): its offset, read alone.
proof fn lemma_offset_cut_byte_23_store(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38374b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[23] as int % 0x1_0000_0000))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38374b02u64 >> 16u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0x38374b02u32, 16, 5, 0x1f, 23);
    assert((0x38374b02u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38374b02u32, 15, 1, 0x1, 0);
    assert((0x38374b02u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38374b02u32, 13, 1, 0x1, 0);
    assert((0x38374b02u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38374b02u32, 12, 1, 0x1, 0);
    assert(seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x38374b02u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[23] as int % 0x1_0000_0000)))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT cut_byte(23u32, 2u32, true), in the window from `lo` up to `hi`.
pub proof fn lemma_model_cut_byte_23_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x38374b02u32);
            &&& s.accesses == seq![((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x38374b02u32);
        &&& s.accesses == seq![((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() && (m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[24] + 0) % two_to_64() == m.x[24] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_cut_byte_23_store();
        assert(operands_of(0x38374b02u32) == register_offset_operands(RegisterWidth::Bits32, false));
        lemma_operands_read(m);
        lemma_operands_cut_byte_23_store(processor_at(m));
        lemma_access(lo, hi, m, 0x38374b02u32, register_offset_operands(RegisterWidth::Bits32, false), LoadStoreOperation { transfer: Transfer::Store, bytes: 1, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits32)], false, 24u32, Indexing::Offset, (m.x[23] as int % 0x1_0000_0000));
        lemma_low_word(m.x[23]);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[24] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// wide_word(2u32, true): Arm's decode.
proof fn lemma_decode_wide_word_store()
    ensures
        decoded_load_store(word_bits(0xf90002e2u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf90002e2u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// wide_word(2u32, true): the operands the model reads, one operand at a time.
proof fn lemma_operands_wide_word_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf90002e2u32, unsigned_offset(RegisterWidth::Bits64, false, 3), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf90002e2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf90002e2u32, 0, 5, 0x1f, 2);
    assert((0xf90002e2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf90002e2u32, 5, 5, 0x1f, 23);
    assert((0xf90002e2u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf90002e2u32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits64, false, 3);
    lemma_no_operand(p, 0xf90002e2u32, 8);
    lemma_push_operand(p, 0xf90002e2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf90002e2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_wide_word_store(p);
    lemma_last_operand(p, 0xf90002e2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// wide_word(2u32, true): its offset, read alone.
proof fn lemma_offset_wide_word_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf90002e2u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf90002e2u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf90002e2u32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf90002e2u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT wide_word(2u32, true), in the window from `lo` up to `hi`.
pub proof fn lemma_model_wide_word_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf90002e2u32);
            &&& s.accesses == seq![((m.x[23] as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf90002e2u32);
        &&& s.accesses == seq![((m.x[23] as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_wide_word_store();
        assert(operands_of(0xf90002e2u32) == unsigned_offset(RegisterWidth::Bits64, false, 3));
        lemma_operands_read(m);
        lemma_operands_wide_word_store(processor_at(m));
        lemma_access(lo, hi, m, 0xf90002e2u32, unsigned_offset(RegisterWidth::Bits64, false, 3), LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// indexed_word(2u32, true, true, 8): Arm's decode.
proof fn lemma_decode_indexed_8_store()
    ensures
        decoded_load_store(word_bits(0xf8008ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf8008ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// indexed_word(2u32, true, true, 8): the operands the model reads, one operand at a time.
proof fn lemma_operands_indexed_8_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8008ee2u32, nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PreIndex)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8008ee2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf8008ee2u32, 0, 5, 0x1f, 2);
    assert((0xf8008ee2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf8008ee2u32, 5, 5, 0x1f, 23);
    assert((0xf8008ee2u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8008ee2u32, 12, 9, 0x1ff, 8);
    let ops = nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex);
    lemma_no_operand(p, 0xf8008ee2u32, 8);
    lemma_push_operand(p, 0xf8008ee2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf8008ee2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_indexed_8_store(p);
    lemma_last_operand(p, 0xf8008ee2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// indexed_word(2u32, true, true, 8): its offset, read alone.
proof fn lemma_offset_indexed_8_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8008ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8008ee2u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8008ee2u32, 12, 9, 0x1ff, 8);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf8008ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT indexed_word(2u32, true, true, 8), in the window from `lo` up to `hi`.
pub proof fn lemma_model_indexed_8_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf8008ee2u32);
            &&& s.accesses == seq![((m.x[23] + 8) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 8) % two_to_64() && (m.x[23] + 8) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 8) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf8008ee2u32);
        &&& s.accesses == seq![((m.x[23] + 8) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 8) % two_to_64() && (m.x[23] + 8) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 8) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_indexed_8_store();
        assert(operands_of(0xf8008ee2u32) == nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_indexed_8_store(processor_at(m));
        lemma_access(lo, hi, m, 0xf8008ee2u32, nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PreIndex, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// indexed_word(2u32, true, true, 1): Arm's decode.
proof fn lemma_decode_indexed_1_store()
    ensures
        decoded_load_store(word_bits(0xf8001ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf8001ee2u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// indexed_word(2u32, true, true, 1): the operands the model reads, one operand at a time.
proof fn lemma_operands_indexed_1_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8001ee2u32, nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PreIndex)), 1)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8001ee2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf8001ee2u32, 0, 5, 0x1f, 2);
    assert((0xf8001ee2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf8001ee2u32, 5, 5, 0x1f, 23);
    assert((0xf8001ee2u64 >> 12u64) & 0x1ffu64 == 1u64) by (bit_vector);
    lemma_field(0xf8001ee2u32, 12, 9, 0x1ff, 1);
    let ops = nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex);
    lemma_no_operand(p, 0xf8001ee2u32, 8);
    lemma_push_operand(p, 0xf8001ee2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf8001ee2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_indexed_1_store(p);
    lemma_last_operand(p, 0xf8001ee2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// indexed_word(2u32, true, true, 1): its offset, read alone.
proof fn lemma_offset_indexed_1_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8001ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 1)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8001ee2u64 >> 12u64) & 0x1ffu64 == 1u64) by (bit_vector);
    lemma_field(0xf8001ee2u32, 12, 9, 0x1ff, 1);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf8001ee2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 1))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT indexed_word(2u32, true, true, 1), in the window from `lo` up to `hi`.
pub proof fn lemma_model_indexed_1_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf8001ee2u32);
            &&& s.accesses == seq![((m.x[23] + 1) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 1) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 1) % two_to_64() && (m.x[23] + 1) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 1) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf8001ee2u32);
        &&& s.accesses == seq![((m.x[23] + 1) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 1) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 1) % two_to_64() && (m.x[23] + 1) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 1) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_indexed_1_store();
        assert(operands_of(0xf8001ee2u32) == nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_indexed_1_store(processor_at(m));
        lemma_access(lo, hi, m, 0xf8001ee2u32, nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PreIndex, 1);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// through: Arm's decode.
proof fn lemma_decode_through()
    ensures
        decoded_load_store(word_bits(0xf9400441u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf9400441u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// through: the operands the model reads, one operand at a time.
proof fn lemma_operands_through(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9400441u32, unsigned_offset(RegisterWidth::Bits64, true, 3), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((2u32, Indexing::Offset)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9400441u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf9400441u32, 0, 5, 0x1f, 1);
    assert((0xf9400441u64 >> 5u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf9400441u32, 5, 5, 0x1f, 2);
    assert((0xf9400441u64 >> 10u64) & 0xfffu64 == 1u64) by (bit_vector);
    lemma_field(0xf9400441u32, 10, 12, 0xfff, 1);
    let ops = unsigned_offset(RegisterWidth::Bits64, true, 3);
    lemma_no_operand(p, 0xf9400441u32, 8);
    lemma_push_operand(p, 0xf9400441u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf9400441u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_through(p);
    lemma_last_operand(p, 0xf9400441u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// through: its offset, read alone.
proof fn lemma_offset_through(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9400441u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9400441u64 >> 10u64) & 0xfffu64 == 1u64) by (bit_vector);
    lemma_field(0xf9400441u32, 10, 12, 0xfff, 1);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf9400441u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT through, in the window from `lo` up to `hi`.
pub proof fn lemma_model_through(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf9400441u32);
            &&& s.accesses == seq![((m.x[2] + 8) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[2] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] + 8) % two_to_64() && (m.x[2] + 8) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf9400441u32);
        &&& s.accesses == seq![((m.x[2] + 8) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[2] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] + 8) % two_to_64() && (m.x[2] + 8) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_through();
        assert(operands_of(0xf9400441u32) == unsigned_offset(RegisterWidth::Bits64, true, 3));
        lemma_operands_read(m);
        lemma_operands_through(processor_at(m));
        lemma_access(lo, hi, m, 0xf9400441u32, unsigned_offset(RegisterWidth::Bits64, true, 3), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 2u32, Indexing::Offset, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// own: Arm's decode.
proof fn lemma_decode_own()
    ensures
        decoded_load_store(word_bits(0xb8614864u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xb8614864u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked })) by (compute_only);
}

/// own: the operands the model reads, one operand at a time.
proof fn lemma_operands_own(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0xb8614864u32, register_offset_operands(RegisterWidth::Bits32, true), 4)
            == Some((seq![(4u32, RegisterWidth::Bits32)], false, Some((3u32, Indexing::Offset)), (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xb8614864u64 >> 0u64) & 0x1fu64 == 4u64) by (bit_vector);
    lemma_field(0xb8614864u32, 0, 5, 0x1f, 4);
    assert((0xb8614864u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xb8614864u32, 5, 5, 0x1f, 3);
    assert((0xb8614864u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xb8614864u32, 16, 5, 0x1f, 1);
    assert((0xb8614864u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0xb8614864u32, 15, 1, 0x1, 0);
    assert((0xb8614864u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0xb8614864u32, 13, 1, 0x1, 0);
    assert((0xb8614864u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0xb8614864u32, 12, 1, 0x1, 0);
    let ops = register_offset_operands(RegisterWidth::Bits32, true);
    lemma_no_operand(p, 0xb8614864u32, 4);
    lemma_push_operand(p, 0xb8614864u32, Seq::<Operand>::empty(), ops[0], 4);
    lemma_push_operand(p, 0xb8614864u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 4);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) });
    lemma_offset_own(p);
    lemma_last_operand(p, 0xb8614864u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 4);
}

/// own: its offset, read alone.
proof fn lemma_offset_own(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0xb8614864u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 4)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xb8614864u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xb8614864u32, 16, 5, 0x1f, 1);
    assert((0xb8614864u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0xb8614864u32, 15, 1, 0x1, 0);
    assert((0xb8614864u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0xb8614864u32, 13, 1, 0x1, 0);
    assert((0xb8614864u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0xb8614864u32, 12, 1, 0x1, 0);
    assert(seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xb8614864u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 4)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000)))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT own, in the window from `lo` up to `hi`.
pub proof fn lemma_model_own(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xb8614864u32);
            &&& s.accesses == seq![((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 4nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 4 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 4 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 4 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xb8614864u32);
        &&& s.accesses == seq![((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 4nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 4 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 4 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 4 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_own();
        assert(operands_of(0xb8614864u32) == register_offset_operands(RegisterWidth::Bits32, true));
        lemma_operands_read(m);
        lemma_operands_own(processor_at(m));
        lemma_access(lo, hi, m, 0xb8614864u32, register_offset_operands(RegisterWidth::Bits32, true), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 4, alignment: Alignment::Unchecked }, seq![(4u32, RegisterWidth::Bits32)], false, 3u32, Indexing::Offset, (m.x[1] as int % 0x1_0000_0000));
        lemma_low_word(m.x[1]);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// stack_8: Arm's decode.
proof fn lemma_decode_stack_8()
    ensures
        decoded_load_store(word_bits(0xf94007e1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf94007e1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// stack_8: the operands the model reads, one operand at a time.
proof fn lemma_operands_stack_8(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf94007e1u32, unsigned_offset(RegisterWidth::Bits64, true, 3), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((31u32, Indexing::Offset)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf94007e1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf94007e1u32, 0, 5, 0x1f, 1);
    assert((0xf94007e1u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xf94007e1u32, 5, 5, 0x1f, 31);
    assert((0xf94007e1u64 >> 10u64) & 0xfffu64 == 1u64) by (bit_vector);
    lemma_field(0xf94007e1u32, 10, 12, 0xfff, 1);
    let ops = unsigned_offset(RegisterWidth::Bits64, true, 3);
    lemma_no_operand(p, 0xf94007e1u32, 8);
    lemma_push_operand(p, 0xf94007e1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf94007e1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_stack_8(p);
    lemma_last_operand(p, 0xf94007e1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// stack_8: its offset, read alone.
proof fn lemma_offset_stack_8(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf94007e1u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf94007e1u64 >> 10u64) & 0xfffu64 == 1u64) by (bit_vector);
    lemma_field(0xf94007e1u32, 10, 12, 0xfff, 1);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf94007e1u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT stack_8, in the window from `lo` up to `hi`.
pub proof fn lemma_model_stack_8(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf94007e1u32);
            &&& s.accesses == seq![((m.sp + 8) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 8) % two_to_64() && (m.sp + 8) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf94007e1u32);
        &&& s.accesses == seq![((m.sp + 8) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 8) % two_to_64() && (m.sp + 8) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_stack_8();
        assert(operands_of(0xf94007e1u32) == unsigned_offset(RegisterWidth::Bits64, true, 3));
        lemma_operands_read(m);
        lemma_operands_stack_8(processor_at(m));
        lemma_access(lo, hi, m, 0xf94007e1u32, unsigned_offset(RegisterWidth::Bits64, true, 3), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 31u32, Indexing::Offset, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// stack_post: Arm's decode.
proof fn lemma_decode_stack_post()
    ensures
        decoded_load_store(word_bits(0xf84107e1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf84107e1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// stack_post: the operands the model reads, one operand at a time.
proof fn lemma_operands_stack_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf84107e1u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((31u32, Indexing::PostIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf84107e1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf84107e1u32, 0, 5, 0x1f, 1);
    assert((0xf84107e1u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xf84107e1u32, 5, 5, 0x1f, 31);
    assert((0xf84107e1u64 >> 12u64) & 0x1ffu64 == 16u64) by (bit_vector);
    lemma_field(0xf84107e1u32, 12, 9, 0x1ff, 16);
    let ops = nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex);
    lemma_no_operand(p, 0xf84107e1u32, 8);
    lemma_push_operand(p, 0xf84107e1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf84107e1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_stack_post(p);
    lemma_last_operand(p, 0xf84107e1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// stack_post: its offset, read alone.
proof fn lemma_offset_stack_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf84107e1u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf84107e1u64 >> 12u64) & 0x1ffu64 == 16u64) by (bit_vector);
    lemma_field(0xf84107e1u32, 12, 9, 0x1ff, 16);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf84107e1u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT stack_post, in the window from `lo` up to `hi`.
pub proof fn lemma_model_stack_post(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf84107e1u32);
            &&& s.accesses == seq![((m.sp as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 8 <= hi))
            &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf84107e1u32);
        &&& s.accesses == seq![((m.sp as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 8 <= hi))
        &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_stack_post();
        assert(operands_of(0xf84107e1u32) == nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex));
        lemma_operands_read(m);
        lemma_operands_stack_post(processor_at(m));
        lemma_access(lo, hi, m, 0xf84107e1u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 31u32, Indexing::PostIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// via_x23: Arm's decode.
proof fn lemma_decode_via_x23()
    ensures
        decoded_load_store(word_bits(0xf94002e1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf94002e1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// via_x23: the operands the model reads, one operand at a time.
proof fn lemma_operands_via_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf94002e1u32, unsigned_offset(RegisterWidth::Bits64, true, 3), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf94002e1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf94002e1u32, 0, 5, 0x1f, 1);
    assert((0xf94002e1u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf94002e1u32, 5, 5, 0x1f, 23);
    assert((0xf94002e1u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf94002e1u32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits64, true, 3);
    lemma_no_operand(p, 0xf94002e1u32, 8);
    lemma_push_operand(p, 0xf94002e1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf94002e1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_via_x23(p);
    lemma_last_operand(p, 0xf94002e1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// via_x23: its offset, read alone.
proof fn lemma_offset_via_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf94002e1u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf94002e1u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf94002e1u32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf94002e1u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT via_x23, in the window from `lo` up to `hi`.
pub proof fn lemma_model_via_x23(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf94002e1u32);
            &&& s.accesses == seq![((m.x[23] as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf94002e1u32);
        &&& s.accesses == seq![((m.x[23] as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_via_x23();
        assert(operands_of(0xf94002e1u32) == unsigned_offset(RegisterWidth::Bits64, true, 3));
        lemma_operands_read(m);
        lemma_operands_via_x23(processor_at(m));
        lemma_access(lo, hi, m, 0xf94002e1u32, unsigned_offset(RegisterWidth::Bits64, true, 3), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 23u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// shift_x2: Arm's decode.
proof fn lemma_decode_shift_x2()
    ensures
        decoded_load_store(word_bits(0xf9400041u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf9400041u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// shift_x2: the operands the model reads, one operand at a time.
proof fn lemma_operands_shift_x2(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9400041u32, unsigned_offset(RegisterWidth::Bits64, true, 3), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((2u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9400041u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf9400041u32, 0, 5, 0x1f, 1);
    assert((0xf9400041u64 >> 5u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf9400041u32, 5, 5, 0x1f, 2);
    assert((0xf9400041u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf9400041u32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits64, true, 3);
    lemma_no_operand(p, 0xf9400041u32, 8);
    lemma_push_operand(p, 0xf9400041u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf9400041u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_shift_x2(p);
    lemma_last_operand(p, 0xf9400041u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// shift_x2: its offset, read alone.
proof fn lemma_offset_shift_x2(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9400041u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9400041u64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0xf9400041u32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf9400041u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT shift_x2, in the window from `lo` up to `hi`.
pub proof fn lemma_model_shift_x2(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf9400041u32);
            &&& s.accesses == seq![((m.x[2] as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[2] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] as int) && (m.x[2] as int) + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf9400041u32);
        &&& s.accesses == seq![((m.x[2] as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[2] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] as int) && (m.x[2] as int) + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_shift_x2();
        assert(operands_of(0xf9400041u32) == unsigned_offset(RegisterWidth::Bits64, true, 3));
        lemma_operands_read(m);
        lemma_operands_shift_x2(processor_at(m));
        lemma_access(lo, hi, m, 0xf9400041u32, unsigned_offset(RegisterWidth::Bits64, true, 3), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 2u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// switch_byte: Arm's decode.
proof fn lemma_decode_switch_byte()
    ensures
        decoded_load_store(word_bits(0x38614862u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x38614862u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// switch_byte: the operands the model reads, one operand at a time.
proof fn lemma_operands_switch_byte(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38614862u32, register_offset_operands(RegisterWidth::Bits32, true), 1)
            == Some((seq![(2u32, RegisterWidth::Bits32)], false, Some((3u32, Indexing::Offset)), (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38614862u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x38614862u32, 0, 5, 0x1f, 2);
    assert((0x38614862u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0x38614862u32, 5, 5, 0x1f, 3);
    assert((0x38614862u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0x38614862u32, 16, 5, 0x1f, 1);
    assert((0x38614862u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614862u32, 15, 1, 0x1, 0);
    assert((0x38614862u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614862u32, 13, 1, 0x1, 0);
    assert((0x38614862u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614862u32, 12, 1, 0x1, 0);
    let ops = register_offset_operands(RegisterWidth::Bits32, true);
    lemma_no_operand(p, 0x38614862u32, 1);
    lemma_push_operand(p, 0x38614862u32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x38614862u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) });
    lemma_offset_switch_byte(p);
    lemma_last_operand(p, 0x38614862u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// switch_byte: its offset, read alone.
proof fn lemma_offset_switch_byte(p: Processor<Infallible>)
    requires
        p.general_purpose_registers@.len() == 31,
    ensures
        operands_addressed(p, 0x38614862u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x38614862u64 >> 16u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0x38614862u32, 16, 5, 0x1f, 1);
    assert((0x38614862u64 >> 15u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614862u32, 15, 1, 0x1, 0);
    assert((0x38614862u64 >> 13u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614862u32, 13, 1, 0x1, 0);
    assert((0x38614862u64 >> 12u64) & 0x1u64 == 0u64) by (bit_vector);
    lemma_field(0x38614862u32, 12, 1, 0x1, 0);
    assert(seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x38614862u32, seq![Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, (p.general_purpose_registers@[1] as int % 0x1_0000_0000)))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT switch_byte, in the window from `lo` up to `hi`.
pub proof fn lemma_model_switch_byte(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x38614862u32);
            &&& s.accesses == seq![((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& !s.after.ended ==> s.after.x[2] < 256
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x38614862u32);
        &&& s.accesses == seq![((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() && (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& !s.after.ended ==> s.after.x[2] < 256
    } by {
        lemma_decode_switch_byte();
        assert(operands_of(0x38614862u32) == register_offset_operands(RegisterWidth::Bits32, true));
        lemma_operands_read(m);
        lemma_operands_switch_byte(processor_at(m));
        lemma_access(lo, hi, m, 0x38614862u32, register_offset_operands(RegisterWidth::Bits32, true), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits32)], false, 3u32, Indexing::Offset, (m.x[1] as int % 0x1_0000_0000));
        lemma_low_word(m.x[1]);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// mark_load_c(2): Arm's decode.
proof fn lemma_decode_mark_load_2()
    ensures
        decoded_load_store(word_bits(0x397ffc5fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x397ffc5fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// mark_load_c(2): the operands the model reads, one operand at a time.
proof fn lemma_operands_mark_load_2(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x397ffc5fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((2u32, Indexing::Offset)), 4095)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x397ffc5fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x397ffc5fu32, 0, 5, 0x1f, 31);
    assert((0x397ffc5fu64 >> 5u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x397ffc5fu32, 5, 5, 0x1f, 2);
    assert((0x397ffc5fu64 >> 10u64) & 0xfffu64 == 4095u64) by (bit_vector);
    lemma_field(0x397ffc5fu32, 10, 12, 0xfff, 4095);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x397ffc5fu32, 1);
    lemma_push_operand(p, 0x397ffc5fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x397ffc5fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_mark_load_2(p);
    lemma_last_operand(p, 0x397ffc5fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// mark_load_c(2): its offset, read alone.
proof fn lemma_offset_mark_load_2(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x397ffc5fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 4095)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x397ffc5fu64 >> 10u64) & 0xfffu64 == 4095u64) by (bit_vector);
    lemma_field(0x397ffc5fu32, 10, 12, 0xfff, 4095);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x397ffc5fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 4095))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT mark_load_c(2), in the window from `lo` up to `hi`.
pub proof fn lemma_model_mark_load_2(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x397ffc5fu32);
            &&& s.accesses == seq![((m.x[2] + 4095) % two_to_64(), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[2] + 4095) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] + 4095) % two_to_64() && (m.x[2] + 4095) % two_to_64() + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x397ffc5fu32);
        &&& s.accesses == seq![((m.x[2] + 4095) % two_to_64(), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[2] + 4095) % two_to_64() + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] + 4095) % two_to_64() && (m.x[2] + 4095) % two_to_64() + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_mark_load_2();
        assert(operands_of(0x397ffc5fu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_mark_load_2(processor_at(m));
        lemma_access(lo, hi, m, 0x397ffc5fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 2u32, Indexing::Offset, 4095);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// probe_load_c(2, 0): Arm's decode.
proof fn lemma_decode_probe_load_2_0()
    ensures
        decoded_load_store(word_bits(0x3940005fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x3940005fu32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked })) by (compute_only);
}

/// probe_load_c(2, 0): the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_load_2_0(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x3940005fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32)], false, Some((2u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x3940005fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x3940005fu32, 0, 5, 0x1f, 31);
    assert((0x3940005fu64 >> 5u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x3940005fu32, 5, 5, 0x1f, 2);
    assert((0x3940005fu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x3940005fu32, 10, 12, 0xfff, 0);
    let ops = unsigned_offset(RegisterWidth::Bits32, true, 0);
    lemma_no_operand(p, 0x3940005fu32, 1);
    lemma_push_operand(p, 0x3940005fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x3940005fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 });
    lemma_offset_probe_load_2_0(p);
    lemma_last_operand(p, 0x3940005fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
}

/// probe_load_c(2, 0): its offset, read alone.
proof fn lemma_offset_probe_load_2_0(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x3940005fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x3940005fu64 >> 10u64) & 0xfffu64 == 0u64) by (bit_vector);
    lemma_field(0x3940005fu32, 10, 12, 0xfff, 0);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0x3940005fu32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 0 }], 1)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT probe_load_c(2, 0), in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_load_2_0(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x3940005fu32);
            &&& s.accesses == seq![((m.x[2] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[2] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] as int) && (m.x[2] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x3940005fu32);
        &&& s.accesses == seq![((m.x[2] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[2] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] as int) && (m.x[2] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_load_2_0();
        assert(operands_of(0x3940005fu32) == unsigned_offset(RegisterWidth::Bits32, true, 0));
        lemma_operands_read(m);
        lemma_operands_probe_load_2_0(processor_at(m));
        lemma_access(lo, hi, m, 0x3940005fu32, unsigned_offset(RegisterWidth::Bits32, true, 0), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 1, alignment: Alignment::Unchecked }, seq![(31u32, RegisterWidth::Bits32)], false, 2u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// probe_store_c(2): Arm's decode.
proof fn lemma_decode_probe_store_2()
    ensures
        decoded_load_store(word_bits(0x383f005fu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0x383f005fu32)) == Some(LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes })) by (compute_only);
}

/// probe_store_c(2): the operands the model reads, one operand at a time.
proof fn lemma_operands_probe_store_2(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0x383f005fu32, atomic_operands(), 1)
            == Some((seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, Some((2u32, Indexing::Offset)), 0)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0x383f005fu64 >> 16u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f005fu32, 16, 5, 0x1f, 31);
    assert((0x383f005fu64 >> 0u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0x383f005fu32, 0, 5, 0x1f, 31);
    assert((0x383f005fu64 >> 5u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0x383f005fu32, 5, 5, 0x1f, 2);
    let ops = atomic_operands();
    lemma_no_operand(p, 0x383f005fu32, 1);
    lemma_push_operand(p, 0x383f005fu32, Seq::<Operand>::empty(), ops[0], 1);
    lemma_push_operand(p, 0x383f005fu32, Seq::<Operand>::empty().push(ops[0]), ops[1], 1);
    lemma_push_operand(p, 0x383f005fu32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 1);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
}

/// THE MODEL AT probe_store_c(2), in the window from `lo` up to `hi`.
pub proof fn lemma_model_probe_store_2(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0x383f005fu32);
            &&& s.accesses == seq![((m.x[2] as int), 1nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[2] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] as int) && (m.x[2] as int) + 1 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0x383f005fu32);
        &&& s.accesses == seq![((m.x[2] as int), 1nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[2] as int) + 1 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[2] as int) && (m.x[2] as int) + 1 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[2] + 0) % two_to_64() == m.x[2] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_probe_store_2();
        assert(operands_of(0x383f005fu32) == atomic_operands());
        lemma_operands_read(m);
        lemma_operands_probe_store_2(processor_at(m));
        lemma_access(lo, hi, m, 0x383f005fu32, atomic_operands(), LoadStoreOperation { transfer: Transfer::Atomic(AtomicOperation::Add), bytes: 1, alignment: Alignment::WithinSixteenBytes }, seq![(31u32, RegisterWidth::Bits32), (31u32, RegisterWidth::Bits32)], false, 2u32, Indexing::Offset, 0);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// frame_16: Arm's decode.
proof fn lemma_decode_frame_16()
    ensures
        decoded_load_store(word_bits(0xf9400b81u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf9400b81u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// frame_16: the operands the model reads, one operand at a time.
proof fn lemma_operands_frame_16(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9400b81u32, unsigned_offset(RegisterWidth::Bits64, true, 3), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((28u32, Indexing::Offset)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9400b81u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf9400b81u32, 0, 5, 0x1f, 1);
    assert((0xf9400b81u64 >> 5u64) & 0x1fu64 == 28u64) by (bit_vector);
    lemma_field(0xf9400b81u32, 5, 5, 0x1f, 28);
    assert((0xf9400b81u64 >> 10u64) & 0xfffu64 == 2u64) by (bit_vector);
    lemma_field(0xf9400b81u32, 10, 12, 0xfff, 2);
    let ops = unsigned_offset(RegisterWidth::Bits64, true, 3);
    lemma_no_operand(p, 0xf9400b81u32, 8);
    lemma_push_operand(p, 0xf9400b81u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf9400b81u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 });
    lemma_offset_frame_16(p);
    lemma_last_operand(p, 0xf9400b81u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// frame_16: its offset, read alone.
proof fn lemma_offset_frame_16(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf9400b81u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf9400b81u64 >> 10u64) & 0xfffu64 == 2u64) by (bit_vector);
    lemma_field(0xf9400b81u32, 10, 12, 0xfff, 2);
    assert(seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf9400b81u32, seq![Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT frame_16, in the window from `lo` up to `hi`.
pub proof fn lemma_model_frame_16(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf9400b81u32);
            &&& s.accesses == seq![((m.x[28] + 16) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[28] + 16) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[28] + 16) % two_to_64() && (m.x[28] + 16) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[28] + 0) % two_to_64() == m.x[28] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf9400b81u32);
        &&& s.accesses == seq![((m.x[28] + 16) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[28] + 16) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[28] + 16) % two_to_64() && (m.x[28] + 16) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[28] + 0) % two_to_64() == m.x[28] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_frame_16();
        assert(operands_of(0xf9400b81u32) == unsigned_offset(RegisterWidth::Bits64, true, 3));
        lemma_operands_read(m);
        lemma_operands_frame_16(processor_at(m));
        lemma_access(lo, hi, m, 0xf9400b81u32, unsigned_offset(RegisterWidth::Bits64, true, 3), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 28u32, Indexing::Offset, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[28] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x3: Arm's decode.
proof fn lemma_decode_pair_x3()
    ensures
        decoded_load_store(word_bits(0xa9410861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9410861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x3: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x3(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9410861u32, pair_operands(true, Indexing::Offset), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((3u32, Indexing::Offset)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9410861u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9410861u32, 0, 5, 0x1f, 1);
    assert((0xa9410861u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410861u32, 10, 5, 0x1f, 2);
    assert((0xa9410861u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xa9410861u32, 5, 5, 0x1f, 3);
    assert((0xa9410861u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410861u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::Offset);
    lemma_no_operand(p, 0xa9410861u32, 8);
    lemma_push_operand(p, 0xa9410861u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9410861u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9410861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x3(p);
    lemma_last_operand(p, 0xa9410861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x3: its offset, read alone.
proof fn lemma_offset_pair_x3(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9410861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9410861u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410861u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9410861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x3, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x3(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9410861u32);
            &&& s.accesses == seq![((m.x[3] + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + 16) % two_to_64() && (m.x[3] + 16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9410861u32);
        &&& s.accesses == seq![((m.x[3] + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + 16) % two_to_64() && (m.x[3] + 16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x3();
        assert(operands_of(0xa9410861u32) == pair_operands(true, Indexing::Offset));
        lemma_operands_read(m);
        lemma_operands_pair_x3(processor_at(m));
        lemma_access(lo, hi, m, 0xa9410861u32, pair_operands(true, Indexing::Offset), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 3u32, Indexing::Offset, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x3_pre: Arm's decode.
proof fn lemma_decode_pair_x3_pre()
    ensures
        decoded_load_store(word_bits(0xa9c10861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9c10861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x3_pre: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x3_pre(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c10861u32, pair_operands(true, Indexing::PreIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((3u32, Indexing::PreIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10861u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 0, 5, 0x1f, 1);
    assert((0xa9c10861u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 10, 5, 0x1f, 2);
    assert((0xa9c10861u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 5, 5, 0x1f, 3);
    assert((0xa9c10861u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PreIndex);
    lemma_no_operand(p, 0xa9c10861u32, 8);
    lemma_push_operand(p, 0xa9c10861u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9c10861u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9c10861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x3_pre(p);
    lemma_last_operand(p, 0xa9c10861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x3_pre: its offset, read alone.
proof fn lemma_offset_pair_x3_pre(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c10861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10861u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9c10861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x3_pre, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x3_pre(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9c10861u32);
            &&& s.accesses == seq![((m.x[3] + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 3 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + 16) % two_to_64() && (m.x[3] + 16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 16) % two_to_64()
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9c10861u32);
        &&& s.accesses == seq![((m.x[3] + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 3 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + 16) % two_to_64() && (m.x[3] + 16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 16) % two_to_64()
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x3_pre();
        assert(operands_of(0xa9c10861u32) == pair_operands(true, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_pair_x3_pre(processor_at(m));
        lemma_access(lo, hi, m, 0xa9c10861u32, pair_operands(true, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 3u32, Indexing::PreIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x3_post: Arm's decode.
proof fn lemma_decode_pair_x3_post()
    ensures
        decoded_load_store(word_bits(0xa8c10861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa8c10861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x3_post: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x3_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa8c10861u32, pair_operands(true, Indexing::PostIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((3u32, Indexing::PostIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa8c10861u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa8c10861u32, 0, 5, 0x1f, 1);
    assert((0xa8c10861u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10861u32, 10, 5, 0x1f, 2);
    assert((0xa8c10861u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xa8c10861u32, 5, 5, 0x1f, 3);
    assert((0xa8c10861u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10861u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PostIndex);
    lemma_no_operand(p, 0xa8c10861u32, 8);
    lemma_push_operand(p, 0xa8c10861u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa8c10861u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa8c10861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x3_post(p);
    lemma_last_operand(p, 0xa8c10861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x3_post: its offset, read alone.
proof fn lemma_offset_pair_x3_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa8c10861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa8c10861u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10861u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa8c10861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x3_post, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x3_post(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa8c10861u32);
            &&& s.accesses == seq![((m.x[3] as int), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 3 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] as int) + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] as int) && (m.x[3] as int) + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 16) % two_to_64()
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa8c10861u32);
        &&& s.accesses == seq![((m.x[3] as int), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 3 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] as int) + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] as int) && (m.x[3] as int) + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 16) % two_to_64()
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x3_post();
        assert(operands_of(0xa8c10861u32) == pair_operands(true, Indexing::PostIndex));
        lemma_operands_read(m);
        lemma_operands_pair_x3_post(processor_at(m));
        lemma_access(lo, hi, m, 0xa8c10861u32, pair_operands(true, Indexing::PostIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 3u32, Indexing::PostIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x3_below: Arm's decode.
proof fn lemma_decode_pair_x3_below()
    ensures
        decoded_load_store(word_bits(0xa97f0861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa97f0861u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x3_below: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x3_below(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa97f0861u32, pair_operands(true, Indexing::Offset), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((3u32, Indexing::Offset)), 18446744073709551600)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa97f0861u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa97f0861u32, 0, 5, 0x1f, 1);
    assert((0xa97f0861u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa97f0861u32, 10, 5, 0x1f, 2);
    assert((0xa97f0861u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xa97f0861u32, 5, 5, 0x1f, 3);
    assert((0xa97f0861u64 >> 15u64) & 0x7fu64 == 126u64) by (bit_vector);
    lemma_field(0xa97f0861u32, 15, 7, 0x7f, 126);
    let ops = pair_operands(true, Indexing::Offset);
    lemma_no_operand(p, 0xa97f0861u32, 8);
    lemma_push_operand(p, 0xa97f0861u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa97f0861u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa97f0861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x3_below(p);
    lemma_last_operand(p, 0xa97f0861u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x3_below: its offset, read alone.
proof fn lemma_offset_pair_x3_below(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa97f0861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 18446744073709551600)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa97f0861u64 >> 15u64) & 0x7fu64 == 126u64) by (bit_vector);
    lemma_field(0xa97f0861u32, 15, 7, 0x7f, 126);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa97f0861u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 18446744073709551600))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x3_below, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x3_below(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa97f0861u32);
            &&& s.accesses == seq![((m.x[3] + -16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] + -16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + -16) % two_to_64() && (m.x[3] + -16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa97f0861u32);
        &&& s.accesses == seq![((m.x[3] + -16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] + -16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + -16) % two_to_64() && (m.x[3] + -16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x3_below();
        assert(operands_of(0xa97f0861u32) == pair_operands(true, Indexing::Offset));
        lemma_operands_read(m);
        lemma_operands_pair_x3_below(processor_at(m));
        lemma_access(lo, hi, m, 0xa97f0861u32, pair_operands(true, Indexing::Offset), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 3u32, Indexing::Offset, 18446744073709551600);
        vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(m.x[3] + -16, two_to_64());
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x23: Arm's decode.
proof fn lemma_decode_pair_x23()
    ensures
        decoded_load_store(word_bits(0xa9410ae1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9410ae1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x23: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9410ae1u32, pair_operands(true, Indexing::Offset), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::Offset)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9410ae1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9410ae1u32, 0, 5, 0x1f, 1);
    assert((0xa9410ae1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410ae1u32, 10, 5, 0x1f, 2);
    assert((0xa9410ae1u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xa9410ae1u32, 5, 5, 0x1f, 23);
    assert((0xa9410ae1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410ae1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::Offset);
    lemma_no_operand(p, 0xa9410ae1u32, 8);
    lemma_push_operand(p, 0xa9410ae1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9410ae1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9410ae1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x23(p);
    lemma_last_operand(p, 0xa9410ae1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x23: its offset, read alone.
proof fn lemma_offset_pair_x23(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9410ae1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9410ae1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410ae1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9410ae1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x23, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x23(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9410ae1u32);
            &&& s.accesses == seq![((m.x[23] + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 16) % two_to_64() && (m.x[23] + 16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9410ae1u32);
        &&& s.accesses == seq![((m.x[23] + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 16) % two_to_64() && (m.x[23] + 16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x23();
        assert(operands_of(0xa9410ae1u32) == pair_operands(true, Indexing::Offset));
        lemma_operands_read(m);
        lemma_operands_pair_x23(processor_at(m));
        lemma_access(lo, hi, m, 0xa9410ae1u32, pair_operands(true, Indexing::Offset), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::Offset, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x23_pre: Arm's decode.
proof fn lemma_decode_pair_x23_pre()
    ensures
        decoded_load_store(word_bits(0xa9c10ae1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9c10ae1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x23_pre: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x23_pre(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c10ae1u32, pair_operands(true, Indexing::PreIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PreIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10ae1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9c10ae1u32, 0, 5, 0x1f, 1);
    assert((0xa9c10ae1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10ae1u32, 10, 5, 0x1f, 2);
    assert((0xa9c10ae1u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xa9c10ae1u32, 5, 5, 0x1f, 23);
    assert((0xa9c10ae1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10ae1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PreIndex);
    lemma_no_operand(p, 0xa9c10ae1u32, 8);
    lemma_push_operand(p, 0xa9c10ae1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9c10ae1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9c10ae1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x23_pre(p);
    lemma_last_operand(p, 0xa9c10ae1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x23_pre: its offset, read alone.
proof fn lemma_offset_pair_x23_pre(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c10ae1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10ae1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10ae1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9c10ae1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x23_pre, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x23_pre(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9c10ae1u32);
            &&& s.accesses == seq![((m.x[23] + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 16) % two_to_64() && (m.x[23] + 16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 16) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9c10ae1u32);
        &&& s.accesses == seq![((m.x[23] + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] + 16) % two_to_64() && (m.x[23] + 16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 16) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x23_pre();
        assert(operands_of(0xa9c10ae1u32) == pair_operands(true, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_pair_x23_pre(processor_at(m));
        lemma_access(lo, hi, m, 0xa9c10ae1u32, pair_operands(true, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PreIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x23_post: Arm's decode.
proof fn lemma_decode_pair_x23_post()
    ensures
        decoded_load_store(word_bits(0xa8c10ae1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa8c10ae1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x23_post: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x23_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa8c10ae1u32, pair_operands(true, Indexing::PostIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PostIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa8c10ae1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa8c10ae1u32, 0, 5, 0x1f, 1);
    assert((0xa8c10ae1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10ae1u32, 10, 5, 0x1f, 2);
    assert((0xa8c10ae1u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xa8c10ae1u32, 5, 5, 0x1f, 23);
    assert((0xa8c10ae1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10ae1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PostIndex);
    lemma_no_operand(p, 0xa8c10ae1u32, 8);
    lemma_push_operand(p, 0xa8c10ae1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa8c10ae1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa8c10ae1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x23_post(p);
    lemma_last_operand(p, 0xa8c10ae1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x23_post: its offset, read alone.
proof fn lemma_offset_pair_x23_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa8c10ae1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa8c10ae1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10ae1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa8c10ae1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x23_post, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x23_post(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa8c10ae1u32);
            &&& s.accesses == seq![((m.x[23] as int), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 16) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa8c10ae1u32);
        &&& s.accesses == seq![((m.x[23] as int), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 16) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x23_post();
        assert(operands_of(0xa8c10ae1u32) == pair_operands(true, Indexing::PostIndex));
        lemma_operands_read(m);
        lemma_operands_pair_x23_post(processor_at(m));
        lemma_access(lo, hi, m, 0xa8c10ae1u32, pair_operands(true, Indexing::PostIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PostIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_sp: Arm's decode.
proof fn lemma_decode_pair_sp()
    ensures
        decoded_load_store(word_bits(0xa9410be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9410be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_sp: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_sp(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9410be1u32, pair_operands(true, Indexing::Offset), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((31u32, Indexing::Offset)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9410be1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9410be1u32, 0, 5, 0x1f, 1);
    assert((0xa9410be1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410be1u32, 10, 5, 0x1f, 2);
    assert((0xa9410be1u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xa9410be1u32, 5, 5, 0x1f, 31);
    assert((0xa9410be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410be1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::Offset);
    lemma_no_operand(p, 0xa9410be1u32, 8);
    lemma_push_operand(p, 0xa9410be1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9410be1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9410be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_sp(p);
    lemma_last_operand(p, 0xa9410be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_sp: its offset, read alone.
proof fn lemma_offset_pair_sp(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9410be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9410be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9410be1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9410be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_sp, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_sp(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9410be1u32);
            &&& s.accesses == seq![((m.sp + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 16) % two_to_64() && (m.sp + 16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9410be1u32);
        &&& s.accesses == seq![((m.sp + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 16) % two_to_64() && (m.sp + 16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_sp();
        assert(operands_of(0xa9410be1u32) == pair_operands(true, Indexing::Offset));
        lemma_operands_read(m);
        lemma_operands_pair_sp(processor_at(m));
        lemma_access(lo, hi, m, 0xa9410be1u32, pair_operands(true, Indexing::Offset), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 31u32, Indexing::Offset, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_sp_pre: Arm's decode.
proof fn lemma_decode_pair_sp_pre()
    ensures
        decoded_load_store(word_bits(0xa9c10be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9c10be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_sp_pre: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_sp_pre(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c10be1u32, pair_operands(true, Indexing::PreIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((31u32, Indexing::PreIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10be1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9c10be1u32, 0, 5, 0x1f, 1);
    assert((0xa9c10be1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10be1u32, 10, 5, 0x1f, 2);
    assert((0xa9c10be1u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xa9c10be1u32, 5, 5, 0x1f, 31);
    assert((0xa9c10be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10be1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PreIndex);
    lemma_no_operand(p, 0xa9c10be1u32, 8);
    lemma_push_operand(p, 0xa9c10be1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9c10be1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9c10be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_sp_pre(p);
    lemma_last_operand(p, 0xa9c10be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_sp_pre: its offset, read alone.
proof fn lemma_offset_pair_sp_pre(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c10be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10be1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9c10be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_sp_pre, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_sp_pre(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9c10be1u32);
            &&& s.accesses == seq![((m.sp + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 16) % two_to_64() && (m.sp + 16) % two_to_64() + 16 <= hi))
            &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9c10be1u32);
        &&& s.accesses == seq![((m.sp + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 16) % two_to_64() && (m.sp + 16) % two_to_64() + 16 <= hi))
        &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_sp_pre();
        assert(operands_of(0xa9c10be1u32) == pair_operands(true, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_pair_sp_pre(processor_at(m));
        lemma_access(lo, hi, m, 0xa9c10be1u32, pair_operands(true, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 31u32, Indexing::PreIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_sp_post: Arm's decode.
proof fn lemma_decode_pair_sp_post()
    ensures
        decoded_load_store(word_bits(0xa8c10be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa8c10be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_sp_post: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_sp_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa8c10be1u32, pair_operands(true, Indexing::PostIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((31u32, Indexing::PostIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa8c10be1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa8c10be1u32, 0, 5, 0x1f, 1);
    assert((0xa8c10be1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10be1u32, 10, 5, 0x1f, 2);
    assert((0xa8c10be1u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xa8c10be1u32, 5, 5, 0x1f, 31);
    assert((0xa8c10be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10be1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PostIndex);
    lemma_no_operand(p, 0xa8c10be1u32, 8);
    lemma_push_operand(p, 0xa8c10be1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa8c10be1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa8c10be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_sp_post(p);
    lemma_last_operand(p, 0xa8c10be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_sp_post: its offset, read alone.
proof fn lemma_offset_pair_sp_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa8c10be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa8c10be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa8c10be1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa8c10be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_sp_post, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_sp_post(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa8c10be1u32);
            &&& s.accesses == seq![((m.sp as int), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp as int) + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 16 <= hi))
            &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa8c10be1u32);
        &&& s.accesses == seq![((m.sp as int), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 2 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp as int) + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp as int) && (m.sp as int) + 16 <= hi))
        &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_sp_post();
        assert(operands_of(0xa8c10be1u32) == pair_operands(true, Indexing::PostIndex));
        lemma_operands_read(m);
        lemma_operands_pair_sp_post(processor_at(m));
        lemma_access(lo, hi, m, 0xa8c10be1u32, pair_operands(true, Indexing::PostIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 31u32, Indexing::PostIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_sp_pre_store: Arm's decode.
proof fn lemma_decode_pair_sp_pre_store()
    ensures
        decoded_load_store(word_bits(0xa9810be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9810be1u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_sp_pre_store: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_sp_pre_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9810be1u32, pair_operands(false, Indexing::PreIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, Some((31u32, Indexing::PreIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9810be1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 0, 5, 0x1f, 1);
    assert((0xa9810be1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 10, 5, 0x1f, 2);
    assert((0xa9810be1u64 >> 5u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 5, 5, 0x1f, 31);
    assert((0xa9810be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(false, Indexing::PreIndex);
    lemma_no_operand(p, 0xa9810be1u32, 8);
    lemma_push_operand(p, 0xa9810be1u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9810be1u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9810be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_sp_pre_store(p);
    lemma_last_operand(p, 0xa9810be1u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_sp_pre_store: its offset, read alone.
proof fn lemma_offset_pair_sp_pre_store(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9810be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9810be1u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9810be1u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_sp_pre_store, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_sp_pre_store(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9810be1u32);
            &&& s.accesses == seq![((m.sp + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.sp + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 16) % two_to_64() && (m.sp + 16) % two_to_64() + 16 <= hi))
            &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
            &&& (m.sp + 0) % two_to_64() == m.sp as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9810be1u32);
        &&& s.accesses == seq![((m.sp + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.sp + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.sp + 16) % two_to_64() && (m.sp + 16) % two_to_64() + 16 <= hi))
        &&& s.after.ended || s.after.sp as int == (m.sp + 16) % two_to_64()
        &&& (m.sp + 0) % two_to_64() == m.sp as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_sp_pre_store();
        assert(operands_of(0xa9810be1u32) == pair_operands(false, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_pair_sp_pre_store(processor_at(m));
        lemma_access(lo, hi, m, 0xa9810be1u32, pair_operands(false, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], false, 31u32, Indexing::PreIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// pair_x3_pre_xzr: Arm's decode.
proof fn lemma_decode_pair_x3_pre_xzr()
    ensures
        decoded_load_store(word_bits(0xa9c17c61u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xa9c17c61u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// pair_x3_pre_xzr: the operands the model reads, one operand at a time.
proof fn lemma_operands_pair_x3_pre_xzr(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c17c61u32, pair_operands(true, Indexing::PreIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64), (31u32, RegisterWidth::Bits64)], false, Some((3u32, Indexing::PreIndex)), 16)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c17c61u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9c17c61u32, 0, 5, 0x1f, 1);
    assert((0xa9c17c61u64 >> 10u64) & 0x1fu64 == 31u64) by (bit_vector);
    lemma_field(0xa9c17c61u32, 10, 5, 0x1f, 31);
    assert((0xa9c17c61u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xa9c17c61u32, 5, 5, 0x1f, 3);
    assert((0xa9c17c61u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c17c61u32, 15, 7, 0x7f, 2);
    let ops = pair_operands(true, Indexing::PreIndex);
    lemma_no_operand(p, 0xa9c17c61u32, 8);
    lemma_push_operand(p, 0xa9c17c61u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xa9c17c61u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    lemma_push_operand(p, 0xa9c17c61u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]).push(ops[3]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops[3] == Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 });
    lemma_offset_pair_x3_pre_xzr(p);
    lemma_last_operand(p, 0xa9c17c61u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]), ops[3], 8);
}

/// pair_x3_pre_xzr: its offset, read alone.
proof fn lemma_offset_pair_x3_pre_xzr(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xa9c17c61u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c17c61u64 >> 15u64) & 0x7fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c17c61u32, 15, 7, 0x7f, 2);
    assert(seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xa9c17c61u32, seq![Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 16))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT pair_x3_pre_xzr, in the window from `lo` up to `hi`.
pub proof fn lemma_model_pair_x3_pre_xzr(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xa9c17c61u32);
            &&& s.accesses == seq![((m.x[3] + 16) % two_to_64(), 16nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 31 && r != 3 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + 16) % two_to_64() && (m.x[3] + 16) % two_to_64() + 16 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 16) % two_to_64()
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xa9c17c61u32);
        &&& s.accesses == seq![((m.x[3] + 16) % two_to_64(), 16nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 31 && r != 3 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] + 16) % two_to_64() + 16 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] + 16) % two_to_64() && (m.x[3] + 16) % two_to_64() + 16 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 16) % two_to_64()
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_pair_x3_pre_xzr();
        assert(operands_of(0xa9c17c61u32) == pair_operands(true, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_pair_x3_pre_xzr(processor_at(m));
        lemma_access(lo, hi, m, 0xa9c17c61u32, pair_operands(true, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64), (31u32, RegisterWidth::Bits64)], false, 3u32, Indexing::PreIndex, 16);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// store_of_base: Arm's decode.
proof fn lemma_decode_store_of_base()
    ensures
        decoded_load_store(word_bits(0xf8008c21u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf8008c21u32)) == Some(LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// store_of_base: the operands the model reads, one operand at a time.
proof fn lemma_operands_store_of_base(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8008c21u32, nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((1u32, Indexing::PreIndex)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8008c21u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf8008c21u32, 0, 5, 0x1f, 1);
    assert((0xf8008c21u64 >> 5u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf8008c21u32, 5, 5, 0x1f, 1);
    assert((0xf8008c21u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8008c21u32, 12, 9, 0x1ff, 8);
    let ops = nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex);
    lemma_no_operand(p, 0xf8008c21u32, 8);
    lemma_push_operand(p, 0xf8008c21u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf8008c21u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_store_of_base(p);
    lemma_last_operand(p, 0xf8008c21u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// store_of_base: its offset, read alone.
proof fn lemma_offset_store_of_base(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8008c21u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8008c21u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8008c21u32, 12, 9, 0x1ff, 8);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf8008c21u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT store_of_base, in the window from `lo` up to `hi`.
pub proof fn lemma_model_store_of_base(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf8008c21u32);
            &&& s.accesses == seq![((m.x[1] + 8) % two_to_64(), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[1] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[1] + 8) % two_to_64() && (m.x[1] + 8) % two_to_64() + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[1] as int == (m.x[1] + 8) % two_to_64()
            &&& (m.x[1] + 0) % two_to_64() == m.x[1] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf8008c21u32);
        &&& s.accesses == seq![((m.x[1] + 8) % two_to_64(), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[1] + 8) % two_to_64() + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[1] + 8) % two_to_64() && (m.x[1] + 8) % two_to_64() + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[1] as int == (m.x[1] + 8) % two_to_64()
        &&& (m.x[1] + 0) % two_to_64() == m.x[1] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_store_of_base();
        assert(operands_of(0xf8008c21u32) == nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex));
        lemma_operands_read(m);
        lemma_operands_store_of_base(processor_at(m));
        lemma_access(lo, hi, m, 0xf8008c21u32, nine_bit_offset(RegisterWidth::Bits64, false, Indexing::PreIndex), LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 1u32, Indexing::PreIndex, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[1] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// ldr_x3_post: Arm's decode.
proof fn lemma_decode_ldr_x3_post()
    ensures
        decoded_load_store(word_bits(0xf8408461u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf8408461u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// ldr_x3_post: the operands the model reads, one operand at a time.
proof fn lemma_operands_ldr_x3_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8408461u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex), 8)
            == Some((seq![(1u32, RegisterWidth::Bits64)], false, Some((3u32, Indexing::PostIndex)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8408461u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xf8408461u32, 0, 5, 0x1f, 1);
    assert((0xf8408461u64 >> 5u64) & 0x1fu64 == 3u64) by (bit_vector);
    lemma_field(0xf8408461u32, 5, 5, 0x1f, 3);
    assert((0xf8408461u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8408461u32, 12, 9, 0x1ff, 8);
    let ops = nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex);
    lemma_no_operand(p, 0xf8408461u32, 8);
    lemma_push_operand(p, 0xf8408461u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf8408461u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_ldr_x3_post(p);
    lemma_last_operand(p, 0xf8408461u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// ldr_x3_post: its offset, read alone.
proof fn lemma_offset_ldr_x3_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf8408461u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf8408461u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf8408461u32, 12, 9, 0x1ff, 8);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf8408461u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT ldr_x3_post, in the window from `lo` up to `hi`.
pub proof fn lemma_model_ldr_x3_post(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf8408461u32);
            &&& s.accesses == seq![((m.x[3] as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 3 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[3] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] as int) && (m.x[3] as int) + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 8) % two_to_64()
            &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf8408461u32);
        &&& s.accesses == seq![((m.x[3] as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 && r != 3 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[3] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[3] as int) && (m.x[3] as int) + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[3] as int == (m.x[3] + 8) % two_to_64()
        &&& (m.x[3] + 0) % two_to_64() == m.x[3] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_ldr_x3_post();
        assert(operands_of(0xf8408461u32) == nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex));
        lemma_operands_read(m);
        lemma_operands_ldr_x3_post(processor_at(m));
        lemma_access(lo, hi, m, 0xf8408461u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(1u32, RegisterWidth::Bits64)], false, 3u32, Indexing::PostIndex, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[3] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

/// ldr_x23_post: Arm's decode.
proof fn lemma_decode_ldr_x23_post()
    ensures
        decoded_load_store(word_bits(0xf84086e2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }),
{
    reveal(decoded_load_store);
    assert(decoded_load_store(word_bits(0xf84086e2u32)) == Some(LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked })) by (compute_only);
}

/// ldr_x23_post: the operands the model reads, one operand at a time.
proof fn lemma_operands_ldr_x23_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf84086e2u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex), 8)
            == Some((seq![(2u32, RegisterWidth::Bits64)], false, Some((23u32, Indexing::PostIndex)), 8)),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf84086e2u64 >> 0u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xf84086e2u32, 0, 5, 0x1f, 2);
    assert((0xf84086e2u64 >> 5u64) & 0x1fu64 == 23u64) by (bit_vector);
    lemma_field(0xf84086e2u32, 5, 5, 0x1f, 23);
    assert((0xf84086e2u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf84086e2u32, 12, 9, 0x1ff, 8);
    let ops = nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex);
    lemma_no_operand(p, 0xf84086e2u32, 8);
    lemma_push_operand(p, 0xf84086e2u32, Seq::<Operand>::empty(), ops[0], 8);
    lemma_push_operand(p, 0xf84086e2u32, Seq::<Operand>::empty().push(ops[0]), ops[1], 8);
    assert(ops =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]).push(ops[2]));
    assert(ops.drop_last() =~= Seq::<Operand>::empty().push(ops[0]).push(ops[1]));
    assert(ops[2] == Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 });
    lemma_offset_ldr_x23_post(p);
    lemma_last_operand(p, 0xf84086e2u32, Seq::<Operand>::empty().push(ops[0]).push(ops[1]), ops[2], 8);
}

/// ldr_x23_post: its offset, read alone.
proof fn lemma_offset_ldr_x23_post(p: Processor<Infallible>)
    ensures
        operands_addressed(p, 0xf84086e2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xf84086e2u64 >> 12u64) & 0x1ffu64 == 8u64) by (bit_vector);
    lemma_field(0xf84086e2u32, 12, 9, 0x1ff, 8);
    assert(seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }].drop_last() =~= Seq::<Operand>::empty());
    assert(operands_addressed(p, 0xf84086e2u32, seq![Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 }], 8)
        == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 8))) by {
        reveal_with_fuel(operands_addressed, 2);
    }
}

/// THE MODEL AT ldr_x23_post, in the window from `lo` up to `hi`.
pub proof fn lemma_model_ldr_x23_post(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        forall|m: Machine| m.x.len() == 31 ==> {
            let s = #[trigger] model_access(lo, hi, m, 0xf84086e2u32);
            &&& s.accesses == seq![((m.x[23] as int), 8nat)]
            &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& forall|r: int| 0 <= r < 31 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
            &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
            &&& s.after.sp == m.sp
            &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 8) % two_to_64()
            &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
            &&& (m.sp + 0) % two_to_64() == m.sp as int
        },
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] model_access(lo, hi, m, 0xf84086e2u32);
        &&& s.accesses == seq![((m.x[23] as int), 8nat)]
        &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 2 && r != 23 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
        &&& (m.x[23] as int) + 8 <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= (m.x[23] as int) && (m.x[23] as int) + 8 <= hi))
        &&& s.after.sp == m.sp
        &&& s.after.ended || s.after.x[23] as int == (m.x[23] + 8) % two_to_64()
        &&& (m.x[23] + 0) % two_to_64() == m.x[23] as int
        &&& (m.sp + 0) % two_to_64() == m.sp as int
    } by {
        lemma_decode_ldr_x23_post();
        assert(operands_of(0xf84086e2u32) == nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex));
        lemma_operands_read(m);
        lemma_operands_ldr_x23_post(processor_at(m));
        lemma_access(lo, hi, m, 0xf84086e2u32, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex), LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked }, seq![(2u32, RegisterWidth::Bits64)], false, 23u32, Indexing::PostIndex, 8);
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[23] as nat, two_to_64() as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(m.sp as nat, two_to_64() as nat);
    }
}

pub const QUAD_PAIR: u32 = 0xad0007e0;
pub const THROUGH: u32 = 0xf9400441;
pub const OWN: u32 = 0xb8614864;
pub const STACK_8: u32 = 0xf94007e1;
pub const STACK_POST: u32 = 0xf84107e1;
pub const VIA_X23: u32 = 0xf94002e1;
pub const SHIFT_X2: u32 = 0xf9400041;
pub const SWITCH_BYTE: u32 = 0x38614862;
pub const FRAME_16: u32 = 0xf9400b81;
pub const PAIR_X3: u32 = 0xa9410861;
pub const PAIR_X3_PRE: u32 = 0xa9c10861;
pub const PAIR_X3_POST: u32 = 0xa8c10861;
pub const PAIR_X3_BELOW: u32 = 0xa97f0861;
pub const PAIR_X23: u32 = 0xa9410ae1;
pub const PAIR_X23_PRE: u32 = 0xa9c10ae1;
pub const PAIR_X23_POST: u32 = 0xa8c10ae1;
pub const PAIR_SP: u32 = 0xa9410be1;
pub const PAIR_SP_PRE: u32 = 0xa9c10be1;
pub const PAIR_SP_POST: u32 = 0xa8c10be1;
pub const PAIR_SP_PRE_STORE: u32 = 0xa9810be1;
pub const PAIR_X3_PRE_XZR: u32 = 0xa9c17c61;
pub const STORE_OF_BASE: u32 = 0xf8008c21;
pub const LDR_X3_POST: u32 = 0xf8408461;
pub const LDR_X23_POST: u32 = 0xf84086e2;

/// cut_byte(1u32, 2u32, false) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_cut_byte_1()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38614b02u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38614b02u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x38614b02u32).after.ended,
{
    lemma_model_cut_byte_1(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(0x200001000u64 & 0xffff_ffffu64 == 0x1000u64 && 0x300001000u64 & 0xffff_ffffu64 == 0x1000u64) by (bit_vector);
    assert(machine_at(0x200001000).x[24] == 0x200001000u64 && machine_at(0x300001000).x[24] == 0x300001000u64);
    assert(machine_at(0x200001000).x[1] == 0x200001000u64 && machine_at(0x300001000).x[1] == 0x300001000u64);
}

/// cut_byte(23u32, 2u32, false) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_cut_byte_23()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38774b02u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38774b02u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x38774b02u32).after.ended,
{
    lemma_model_cut_byte_23(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(0x200001000u64 & 0xffff_ffffu64 == 0x1000u64 && 0x300001000u64 & 0xffff_ffffu64 == 0x1000u64) by (bit_vector);
    assert(machine_at(0x200001000).x[24] == 0x200001000u64 && machine_at(0x300001000).x[24] == 0x300001000u64);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// wide_word(2u32, false) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_wide_word()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf94002e2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf94002e2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf94002e2u32).after.ended,
{
    lemma_model_wide_word(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// indexed_word(2u32, false, true, 8) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_indexed_8()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8408ee2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8408ee2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf8408ee2u32).after.ended,
{
    lemma_model_indexed_8(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// indexed_word(2u32, false, true, 1) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_indexed_1()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8401ee2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8401ee2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf8401ee2u32).after.ended,
{
    lemma_model_indexed_1(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// PROBE_LOAD_LAST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_last()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x39401dffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x39401dffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x39401dffu32).after.ended,
{
    lemma_model_probe_load_last(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[15] == 0x200001000u64 && machine_at(0x300001000).x[15] == 0x300001000u64);
}

/// mark_load_c(4) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_mark_load_4()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x397ffc9fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x397ffc9fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x397ffc9fu32).after.ended,
{
    lemma_model_mark_load_4(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[4] == 0x200001000u64 && machine_at(0x300001000).x[4] == 0x300001000u64);
}

/// probe_load_c(4, 0) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_4_0()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x3940009fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x3940009fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x3940009fu32).after.ended,
{
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[4] == 0x200001000u64 && machine_at(0x300001000).x[4] == 0x300001000u64);
}

/// probe_load_c(4, 7) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_4_7()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x39401c9fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x39401c9fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x39401c9fu32).after.ended,
{
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[4] == 0x200001000u64 && machine_at(0x300001000).x[4] == 0x300001000u64);
}

/// LDRB_MARK BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_ldrb_mark()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x397ffdffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x397ffdffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x397ffdffu32).after.ended,
{
    lemma_model_ldrb_mark(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[15] == 0x200001000u64 && machine_at(0x300001000).x[15] == 0x300001000u64);
}

/// PROBE_LOAD_FIRST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_first()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x394001ffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x394001ffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x394001ffu32).after.ended,
{
    lemma_model_probe_load_first(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[15] == 0x200001000u64 && machine_at(0x300001000).x[15] == 0x300001000u64);
}

/// PROBE_LOAD_X23 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_x23()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x394002ffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x394002ffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x394002ffu32).after.ended,
{
    lemma_model_probe_load_x23(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// PROBE_LOAD_X23_31 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_x23_31()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x39407effu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x39407effu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x39407effu32).after.ended,
{
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// PROBE_SP BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_sp()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xb94003ffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xb94003ffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xb94003ffu32).after.ended,
{
    lemma_model_probe_sp(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// PROBE_SP_BELOW BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_sp_below()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xb85fc3ffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xb85fc3ffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xb85fc3ffu32).after.ended,
{
    lemma_model_probe_sp_below(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// STR_X30_FRAME BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_str_x30_frame()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9002f9eu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9002f9eu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf9002f9eu32).after.ended,
{
    lemma_model_str_x30_frame(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[28] == 0x200001000u64 && machine_at(0x300001000).x[28] == 0x300001000u64);
}

/// QUAD_PAIR BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_quad_pair()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xad0007e0u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xad0007e0u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xad0007e0u32).after.ended,
{
    lemma_model_quad_pair(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// PROBE_STORE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f01ffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f01ffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x383f01ffu32).after.ended,
{
    lemma_model_probe_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[15] == 0x200001000u64 && machine_at(0x300001000).x[15] == 0x300001000u64);
}

/// PROBE_STORE_X23 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_store_x23()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f02ffu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f02ffu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x383f02ffu32).after.ended,
{
    lemma_model_probe_store_x23(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// probe_store_c(4) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_store_4()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f009fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f009fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x383f009fu32).after.ended,
{
    lemma_model_probe_store_4(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[4] == 0x200001000u64 && machine_at(0x300001000).x[4] == 0x300001000u64);
}

/// cut_byte(1u32, 2u32, true) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_cut_byte_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38214b02u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38214b02u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x38214b02u32).after.ended,
{
    lemma_model_cut_byte_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(0x200001000u64 & 0xffff_ffffu64 == 0x1000u64 && 0x300001000u64 & 0xffff_ffffu64 == 0x1000u64) by (bit_vector);
    assert(machine_at(0x200001000).x[24] == 0x200001000u64 && machine_at(0x300001000).x[24] == 0x300001000u64);
    assert(machine_at(0x200001000).x[1] == 0x200001000u64 && machine_at(0x300001000).x[1] == 0x300001000u64);
}

/// cut_byte(23u32, 2u32, true) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_cut_byte_23_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38374b02u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38374b02u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x38374b02u32).after.ended,
{
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(0x200001000u64 & 0xffff_ffffu64 == 0x1000u64 && 0x300001000u64 & 0xffff_ffffu64 == 0x1000u64) by (bit_vector);
    assert(machine_at(0x200001000).x[24] == 0x200001000u64 && machine_at(0x300001000).x[24] == 0x300001000u64);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// wide_word(2u32, true) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_wide_word_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf90002e2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf90002e2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf90002e2u32).after.ended,
{
    lemma_model_wide_word_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// indexed_word(2u32, true, true, 8) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_indexed_8_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8008ee2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8008ee2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf8008ee2u32).after.ended,
{
    lemma_model_indexed_8_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// indexed_word(2u32, true, true, 1) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_indexed_1_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8001ee2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8001ee2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf8001ee2u32).after.ended,
{
    lemma_model_indexed_1_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// THROUGH BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_through()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9400441u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9400441u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf9400441u32).after.ended,
{
    lemma_model_through(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[2] == 0x200001000u64 && machine_at(0x300001000).x[2] == 0x300001000u64);
}

/// OWN BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_own()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xb8614864u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xb8614864u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xb8614864u32).after.ended,
{
    lemma_model_own(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(0x200001000u64 & 0xffff_ffffu64 == 0x1000u64 && 0x300001000u64 & 0xffff_ffffu64 == 0x1000u64) by (bit_vector);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
    assert(machine_at(0x200001000).x[1] == 0x200001000u64 && machine_at(0x300001000).x[1] == 0x300001000u64);
}

/// STACK_8 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_stack_8()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf94007e1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf94007e1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf94007e1u32).after.ended,
{
    lemma_model_stack_8(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// STACK_POST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_stack_post()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf84107e1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf84107e1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf84107e1u32).after.ended,
{
    lemma_model_stack_post(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// VIA_X23 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_via_x23()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf94002e1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf94002e1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf94002e1u32).after.ended,
{
    lemma_model_via_x23(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// SHIFT_X2 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_shift_x2()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9400041u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9400041u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf9400041u32).after.ended,
{
    lemma_model_shift_x2(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[2] == 0x200001000u64 && machine_at(0x300001000).x[2] == 0x300001000u64);
}

/// SWITCH_BYTE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_switch_byte()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38614862u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x38614862u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x38614862u32).after.ended,
{
    lemma_model_switch_byte(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(0x200001000u64 & 0xffff_ffffu64 == 0x1000u64 && 0x300001000u64 & 0xffff_ffffu64 == 0x1000u64) by (bit_vector);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
    assert(machine_at(0x200001000).x[1] == 0x200001000u64 && machine_at(0x300001000).x[1] == 0x300001000u64);
}

/// mark_load_c(2) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_mark_load_2()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x397ffc5fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x397ffc5fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x397ffc5fu32).after.ended,
{
    lemma_model_mark_load_2(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[2] == 0x200001000u64 && machine_at(0x300001000).x[2] == 0x300001000u64);
}

/// probe_load_c(2, 0) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_load_2_0()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x3940005fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x3940005fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x3940005fu32).after.ended,
{
    lemma_model_probe_load_2_0(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[2] == 0x200001000u64 && machine_at(0x300001000).x[2] == 0x300001000u64);
}

/// probe_store_c(2) BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_probe_store_2()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f005fu32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0x383f005fu32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0x383f005fu32).after.ended,
{
    lemma_model_probe_store_2(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[2] == 0x200001000u64 && machine_at(0x300001000).x[2] == 0x300001000u64);
}

/// FRAME_16 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_frame_16()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9400b81u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf9400b81u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf9400b81u32).after.ended,
{
    lemma_model_frame_16(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[28] == 0x200001000u64 && machine_at(0x300001000).x[28] == 0x300001000u64);
}

/// PAIR_X3 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x3()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9410861u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9410861u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9410861u32).after.ended,
{
    lemma_model_pair_x3(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
}

/// PAIR_X3_PRE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x3_pre()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c10861u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c10861u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9c10861u32).after.ended,
{
    lemma_model_pair_x3_pre(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
}

/// PAIR_X3_POST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x3_post()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa8c10861u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa8c10861u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa8c10861u32).after.ended,
{
    lemma_model_pair_x3_post(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
}

/// PAIR_X3_BELOW BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x3_below()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa97f0861u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa97f0861u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa97f0861u32).after.ended,
{
    lemma_model_pair_x3_below(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
}

/// PAIR_X23 BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x23()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9410ae1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9410ae1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9410ae1u32).after.ended,
{
    lemma_model_pair_x23(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// PAIR_X23_PRE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x23_pre()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c10ae1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c10ae1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9c10ae1u32).after.ended,
{
    lemma_model_pair_x23_pre(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// PAIR_X23_POST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x23_post()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa8c10ae1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa8c10ae1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa8c10ae1u32).after.ended,
{
    lemma_model_pair_x23_post(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// PAIR_SP BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_sp()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9410be1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9410be1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9410be1u32).after.ended,
{
    lemma_model_pair_sp(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// PAIR_SP_PRE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_sp_pre()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c10be1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c10be1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9c10be1u32).after.ended,
{
    lemma_model_pair_sp_pre(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// PAIR_SP_POST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_sp_post()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa8c10be1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa8c10be1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa8c10be1u32).after.ended,
{
    lemma_model_pair_sp_post(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// PAIR_SP_PRE_STORE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_sp_pre_store()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9810be1u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9810be1u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9810be1u32).after.ended,
{
    lemma_model_pair_sp_pre_store(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[0] == 0x200001000u64 && machine_at(0x300001000).x[0] == 0x300001000u64);
}

/// PAIR_X3_PRE_XZR BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_pair_x3_pre_xzr()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c17c61u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xa9c17c61u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xa9c17c61u32).after.ended,
{
    lemma_model_pair_x3_pre_xzr(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
}

/// STORE_OF_BASE BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_store_of_base()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8008c21u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8008c21u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf8008c21u32).after.ended,
{
    lemma_model_store_of_base(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[1] == 0x200001000u64 && machine_at(0x300001000).x[1] == 0x300001000u64);
}

/// LDR_X3_POST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_ldr_x3_post()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8408461u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf8408461u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf8408461u32).after.ended,
{
    lemma_model_ldr_x3_post(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[3] == 0x200001000u64 && machine_at(0x300001000).x[3] == 0x300001000u64);
}

/// LDR_X23_POST BOTH WAYS: with every register 0x200001000 the access completes and the run goes on; with every
/// register 0x300001000 it ends the run.
proof fn both_ways_ldr_x23_post()
    ensures
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf84086e2u32).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), 0xf84086e2u32).after.pc == 0x1004,
        model_access(window_lo(), window_hi(), machine_at(0x300001000), 0xf84086e2u32).after.ended,
{
    lemma_model_ldr_x23_post(window_lo(), window_hi());
    assert(machine_at(0x200001000).x.len() == 31 && machine_at(0x300001000).x.len() == 31);
    assert(machine_at(0x200001000).x[23] == 0x200001000u64 && machine_at(0x300001000).x[23] == 0x300001000u64);
}

/// The model's step in the window from `lo` up to `hi`.
pub open spec fn the_models_access(lo: int, hi: int) -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| model_access(lo, hi, m, w)
}

/// The window the witnesses below use, and a machine with every register `v`.
pub open spec fn window_lo() -> int {
    0x2_0000_0000
}

pub open spec fn window_hi() -> int {
    0x3_0000_0000
}

pub open spec fn machine_at(v: u64) -> Machine {
    Machine { x: Seq::new(31, |i: int| v), sp: v, pc: 0x1000, unlisted: (0, Seq::empty(), 0), ended: false }
}

/// meaning.rs `accesses`: a probe writing no register (`ldrb wzr, [x15, #7]`) and a load writing x1
/// (`ldr x1, [x28, #16]`).
proof fn the_model_meets_accesses(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        accesses(the_models_access(lo, hi), PROBE_LOAD_LAST, 31, |m: Machine| (m.x[15] + 7) % two_to_64(), 1),
        accesses(the_models_access(lo, hi), FRAME_16, 1, |m: Machine| (m.x[28] + 16) % two_to_64(), 8),
{
    lemma_access_words();
    lemma_model_probe_load_last(lo, hi);
    lemma_model_frame_16(lo, hi);
}

/// meaning.rs `accesses_writing_back`: `ldr x2, [x23, #8]!` (pre-index) and `ldr x1, [x3], #8` (post-index).
proof fn the_model_meets_accesses_writing_back(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        accesses_writing_back(the_models_access(lo, hi), indexed_word(2u32, false, true, 8), 2, 23, |m: Machine| (m.x[23] + 8) % two_to_64(), 8),
        accesses_writing_back(the_models_access(lo, hi), LDR_X3_POST, 1, 3, |m: Machine| m.x[3] as int, 8),
{
    lemma_access_words();
    lemma_model_indexed_8(lo, hi);
    lemma_model_ldr_x3_post(lo, hi);
}

/// compose.rs `touches`: `ldr x1, [x2, #8]`, `ldr w4, [x3, w1, uxtw]` and `ldrb w2, [x3, w1, uxtw]`; a pair writing
/// x1 and x2, `ldp x1, x2, [x3, #16]`, with its base written back (`ldp x1, x2, [x3, #16]!`, `ldp x1, x2, [x3], #16`),
/// and `ldr x1, [x3], #8`.
proof fn the_model_meets_touches(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        touches(the_models_access(lo, hi), THROUGH, 1, 31, 31, |m: Machine| (m.x[2] + 8) % two_to_64(), 8),
        touches(the_models_access(lo, hi), OWN, 4, 31, 31, |m: Machine| (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 4),
        touches(the_models_access(lo, hi), SWITCH_BYTE, 2, 31, 31, |m: Machine| (m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1),
        touches(the_models_access(lo, hi), PAIR_X3, 1, 2, 31, |m: Machine| (m.x[3] + 16) % two_to_64(), 16),
        touches(the_models_access(lo, hi), PAIR_X3_PRE, 1, 2, 3, |m: Machine| (m.x[3] + 16) % two_to_64(), 16),
        touches(the_models_access(lo, hi), PAIR_X3_POST, 1, 2, 3, |m: Machine| m.x[3] as int, 16),
        touches(the_models_access(lo, hi), PAIR_X3_BELOW, 1, 2, 31, |m: Machine| (m.x[3] + -16) % two_to_64(), 16),
        touches(the_models_access(lo, hi), LDR_X3_POST, 1, 31, 3, |m: Machine| m.x[3] as int, 8),
{
    lemma_model_through(lo, hi);
    lemma_model_own(lo, hi);
    lemma_model_switch_byte(lo, hi);
    lemma_model_pair_x3(lo, hi);
    lemma_model_pair_x3_pre(lo, hi);
    lemma_model_pair_x3_post(lo, hi);
    lemma_model_pair_x3_below(lo, hi);
    lemma_model_ldr_x3_post(lo, hi);
}

/// compose.rs `loads_byte`: `ldrb w2, [x3, w1, uxtw]`.
proof fn the_model_meets_loads_byte(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        loads_byte(the_models_access(lo, hi), SWITCH_BYTE, 2),
{
    lemma_model_switch_byte(lo, hi);
}

/// compose.rs `stack_touches`, in the window of `a`: `ldr x1, [sp, #8]`, `ldr x1, [sp], #16` (a move, which faults
/// outside the window) and `ldr wzr, [sp]`; a pair writing x1 and x2, `ldp x1, x2, [sp, #16]`, also moving the stack
/// pointer (`ldp x1, x2, [sp, #16]!`, `ldp x1, x2, [sp], #16`); a store pair moving it, `stp x1, x2, [sp, #16]!`,
/// writing no general register.
proof fn the_model_meets_stack_touches(a: Allowed)
    requires
        0 <= a.base,
        a.base + WINDOW_BYTES <= 0x1_0000_0000_0000,
    ensures
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, STACK_8, 1, 31, 8, 0, 8, false),
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, STACK_POST, 1, 31, 0, 16, 8, true),
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, PROBE_SP, 31, 31, 0, 0, 4, true),
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, PAIR_SP, 1, 2, 16, 0, 16, true),
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, PAIR_SP_PRE, 1, 2, 16, 16, 16, true),
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, PAIR_SP_POST, 1, 2, 0, 16, 16, true),
        stack_touches(the_models_access(a.base, a.base + WINDOW_BYTES), a, PAIR_SP_PRE_STORE, 31, 31, 16, 16, 16, true),
{
    lemma_access_words();
    lemma_model_stack_8(a.base, a.base + WINDOW_BYTES);
    lemma_model_stack_post(a.base, a.base + WINDOW_BYTES);
    lemma_model_probe_sp(a.base, a.base + WINDOW_BYTES);
    lemma_model_pair_sp(a.base, a.base + WINDOW_BYTES);
    lemma_model_pair_sp_pre(a.base, a.base + WINDOW_BYTES);
    lemma_model_pair_sp_post(a.base, a.base + WINDOW_BYTES);
    lemma_model_pair_sp_pre_store(a.base, a.base + WINDOW_BYTES);
}

/// compose.rs `stack_touches` WITHOUT `faults`, where memory beyond the window of `a` is mapped (the memory's window
/// twice the block's): `ldr x1, [sp, #8]` completes above the block's window, so only `faults` lets it.
proof fn the_model_meets_stack_touches_unfaulting(a: Allowed)
    requires
        0 <= a.base,
        a.base + 2 * WINDOW_BYTES <= 0x1_0000_0000_0000,
    ensures
        stack_touches(the_models_access(a.base, a.base + 2 * WINDOW_BYTES), a, STACK_8, 1, 31, 8, 0, 8, false),
        stack_touches(the_models_access(a.base, a.base + 2 * WINDOW_BYTES), a, PAIR_SP_PRE, 1, 2, 16, 16, 16, false),
{
    lemma_model_stack_8(a.base, a.base + 2 * WINDOW_BYTES);
    lemma_model_pair_sp_pre(a.base, a.base + 2 * WINDOW_BYTES);
}

/// displaced.rs `through_x23_means`: `ldr x2, [x23]`, `ldr x2, [x23, #8]!` and `ldr x2, [x23], #8` (x23 written back);
/// a pair writing x1 and x2, `ldp x1, x2, [x23, #16]`, with x23 written back (`ldp x1, x2, [x23, #16]!`,
/// `ldp x1, x2, [x23], #16`).
proof fn the_model_meets_through_x23(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        through_x23_means(the_models_access(lo, hi), wide_word(2u32, false), 2, 31, 0, 8),
        through_x23_means(the_models_access(lo, hi), indexed_word(2u32, false, true, 8), 2, 31, 8, 8),
        through_x23_means(the_models_access(lo, hi), LDR_X23_POST, 2, 31, 0, 8),
        through_x23_means(the_models_access(lo, hi), PAIR_X23, 1, 2, 16, 16),
        through_x23_means(the_models_access(lo, hi), PAIR_X23_PRE, 1, 2, 16, 16),
        through_x23_means(the_models_access(lo, hi), PAIR_X23_POST, 1, 2, 0, 16),
{
    lemma_access_words();
    lemma_model_wide_word(lo, hi);
    lemma_model_indexed_8(lo, hi);
    lemma_model_ldr_x23_post(lo, hi);
    lemma_model_pair_x23(lo, hi);
    lemma_model_pair_x23_pre(lo, hi);
    lemma_model_pair_x23_post(lo, hi);
}

/// stack.rs `stack_means`: `stp q0, q1, [sp]` (32 bytes, no general register) and `ldr x1, [sp, #8]`; a pair writing
/// x1 and x2, `ldp x1, x2, [sp, #16]`, with the stack pointer written back (`ldp x1, x2, [sp, #16]!`,
/// `ldp x1, x2, [sp], #16`); `stp x1, x2, [sp, #16]!`, writing no general register.
proof fn the_model_meets_stack_means(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        stack_means(the_models_access(lo, hi), QUAD_PAIR, 31, 31, 0, 32),
        stack_means(the_models_access(lo, hi), STACK_8, 1, 31, 8, 8),
        stack_means(the_models_access(lo, hi), PAIR_SP, 1, 2, 16, 16),
        stack_means(the_models_access(lo, hi), PAIR_SP_PRE, 1, 2, 16, 16),
        stack_means(the_models_access(lo, hi), PAIR_SP_POST, 1, 2, 0, 16),
        stack_means(the_models_access(lo, hi), PAIR_SP_PRE_STORE, 31, 31, 16, 16),
{
    lemma_model_quad_pair(lo, hi);
    lemma_model_stack_8(lo, hi);
    lemma_model_pair_sp(lo, hi);
    lemma_model_pair_sp_pre(lo, hi);
    lemma_model_pair_sp_post(lo, hi);
    lemma_model_pair_sp_pre_store(lo, hi);
}

/// process_compose.rs `goes_on`: `str x30, [x28, #88]`.
proof fn the_model_meets_goes_on(lo: int, hi: int)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
    ensures
        goes_on(the_models_access(lo, hi), STR_X30_FRAME, frame_register()),
{
    lemma_access_words();
    lemma_model_str_x30_frame(lo, hi);
}


/// One operand's mark agrees with Arm's pseudocode: a general register it marks Read keeps its value over the step, and
/// one it marks Written is one the instruction writes (`written`, from Arm's text). The model reads no mark of a load
/// or store, so only a witness like the one below reaches them.
pub open spec fn mark_agrees(o: Operand, w: u32, before: Machine, after: Machine, written: Set<int>) -> bool {
    match o {
        Operand::GeneralPurposeRegister { number, access, .. } =>
            (access == OperandAccess::Read && number.value(w) < 31 ==> after.x[number.value(w) as int] == before.x[number.value(w) as int])
            && (access == OperandAccess::Written ==> written.contains(number.value(w) as int)),
        _ => true,
    }
}

/// Every operand's mark agrees.
pub open spec fn marks_agree(ops: Seq<Operand>, w: u32, before: Machine, after: Machine, written: Set<int>) -> bool {
    forall|i: int| 0 <= i < ops.len() ==> mark_agrees(#[trigger] ops[i], w, before, after, written)
}

/// THE PAIRS' MARKS IN THE TABLE AGREE WITH THEIR STEPS: `ldp x1, x2, [x3, #16]!` writes x1 and x2 (Arm ARM, LDP) and
/// changes both, so it may mark neither Read; `stp x1, x2, [sp, #16]!` writes no general register (Arm ARM, STP) and
/// keeps both, so it may mark neither Written.
proof fn pair_marks_agree()
    ensures
        marks_agree(operands_of(PAIR_X3_PRE), PAIR_X3_PRE, machine_at(0x200001000),
            model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE).after, set![1int, 2int]),
        marks_agree(operands_of(PAIR_SP_PRE_STORE), PAIR_SP_PRE_STORE, machine_at(0x200001000),
            model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).after, Set::<int>::empty()),
{
    let m = machine_at(0x200001000);
    let after = model_access(window_lo(), window_hi(), m, PAIR_X3_PRE).after;
    let kept = model_access(window_lo(), window_hi(), m, PAIR_SP_PRE_STORE).after;
    let load = operands_of(PAIR_X3_PRE);
    let store = operands_of(PAIR_SP_PRE_STORE);
    assert forall|i: int| 0 <= i < load.len() implies mark_agrees(#[trigger] load[i], PAIR_X3_PRE, m, after, set![1int, 2int]) by {
        pair_load_mark_agrees(i);
    }
    assert forall|i: int| 0 <= i < store.len() implies mark_agrees(#[trigger] store[i], PAIR_SP_PRE_STORE, m, kept, Set::<int>::empty()) by {
        pair_store_mark_agrees(i);
    }
}

/// The load pair's mark of its operand `i` agrees with its step: x1 (Rt) and x2 (Rt2) are written, and changed.
proof fn pair_load_mark_agrees(i: int)
    requires
        0 <= i < operands_of(PAIR_X3_PRE).len(),
    ensures
        mark_agrees(operands_of(PAIR_X3_PRE)[i], PAIR_X3_PRE, machine_at(0x200001000),
            model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE).after, set![1int, 2int]),
{
    let m = machine_at(0x200001000);
    pair_values();
    let after = model_access(window_lo(), window_hi(), m, PAIR_X3_PRE).after;
    assert(m.x[1] == 0x200001000u64 && m.x[2] == 0x200001000u64);
    assert(after.x[1] == 0x1716151413121110u64 && after.x[2] == 0x1f1e1d1c1b1a1918u64);
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9c10861u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 0, 5, 0x1f, 1);
    assert((0xa9c10861u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9c10861u32, 10, 5, 0x1f, 2);
}

/// The store pair's mark of its operand `i` agrees with its step: x1 (Rt) and x2 (Rt2) are read, and kept.
proof fn pair_store_mark_agrees(i: int)
    requires
        0 <= i < operands_of(PAIR_SP_PRE_STORE).len(),
    ensures
        mark_agrees(operands_of(PAIR_SP_PRE_STORE)[i], PAIR_SP_PRE_STORE, machine_at(0x200001000),
            model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).after, Set::<int>::empty()),
{
    let m = machine_at(0x200001000);
    store_pair_values();
    let kept = model_access(window_lo(), window_hi(), m, PAIR_SP_PRE_STORE).after;
    assert(m.x[1] == 0x200001000u64 && m.x[2] == 0x200001000u64);
    assert(kept.x[1] == 0x200001000u64 && kept.x[2] == 0x200001000u64);
    vstd::bits::lemma_low_bits_mask_values();
    assert((0xa9810be1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 0, 5, 0x1f, 1);
    assert((0xa9810be1u64 >> 10u64) & 0x1fu64 == 2u64) by (bit_vector);
    lemma_field(0xa9810be1u32, 10, 5, 0x1f, 2);
}

/// THE STORE PAIR'S VALUES (Arm ARM, STP, pre-index): with every register 0x2_0000_1000, `stp x1, x2, [sp, #16]!`
/// touches the 16 bytes from 0x2_0000_1010, writes the stack pointer back as 0x2_0000_1010 and keeps x1 and x2.
proof fn store_pair_values()
    ensures
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).accesses == seq![(0x200001010int, 16nat)],
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).after.sp == 0x200001010u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).after.x[1] == 0x200001000u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE_STORE).after.x[2] == 0x200001000u64,
{
    let m = machine_at(0x200001000);
    assert(m.x.len() == 31 && m.x[1] == 0x200001000u64 && m.x[2] == 0x200001000u64 && m.sp == 0x200001000u64);
    lemma_model_pair_sp_pre_store(window_lo(), window_hi());
}

/// THE PAIRS' VALUES (Arm ARM, LDP): with every register 0x2_0000_1000, `ldp x1, x2, [x3, #16]!` loads x1 from the eight
/// bytes at 0x2_0000_1010 and x2 from the eight after them (each byte its address's low eight bits, read
/// little-endian), and writes x3 back as 0x2_0000_1010; `ldp x1, x2, [x23], #16` loads from 0x2_0000_1000 and writes
/// x23 back as 0x2_0000_1010; `ldp x1, x2, [sp, #16]!` writes the stack pointer back as 0x2_0000_1010;
/// `ldp x1, x2, [x3, #-16]` loads from 0x2_0000_0ff0, below its base (imm7 is signed), and leaves x3.
proof fn pair_values()
    ensures
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE).after.x[1] == 0x1716151413121110u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE).after.x[2] == 0x1f1e1d1c1b1a1918u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE).after.x[3] == 0x200001010u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X23_POST).after.x[1] == 0x0706050403020100u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X23_POST).after.x[2] == 0x0f0e0d0c0b0a0908u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X23_POST).after.x[23] == 0x200001010u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE).after.x[2] == 0x1f1e1d1c1b1a1918u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_SP_PRE).after.sp == 0x200001010u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_BELOW).after.x[1] == 0xf7f6f5f4f3f2f1f0u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_BELOW).after.x[2] == 0xfffefdfcfbfaf9f8u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_BELOW).after.x[3] == 0x200001000u64,
{
    let m = machine_at(0x200001000);
    assert(m.x.len() == 31 && m.x[3] == 0x200001000u64 && m.x[23] == 0x200001000u64);
    lemma_model_pair_x3_pre(window_lo(), window_hi());
    lemma_model_pair_x23_post(window_lo(), window_hi());
    lemma_model_pair_sp_pre(window_lo(), window_hi());
    lemma_model_pair_x3_below(window_lo(), window_hi());
    assert(little_endian(window_bytes(0x200000ff0, 8)) == 0xf7f6f5f4f3f2f1f0) by (compute);
    assert(little_endian(window_bytes(0x200000ff8, 8)) == 0xfffefdfcfbfaf9f8) by (compute);
    assert(little_endian(window_bytes(0x200001010, 8)) == 0x1716151413121110) by (compute);
    assert(little_endian(window_bytes(0x200001018, 8)) == 0x1f1e1d1c1b1a1918) by (compute);
    assert(little_endian(window_bytes(0x200001000, 8)) == 0x0706050403020100) by (compute);
    assert(little_endian(window_bytes(0x200001008, 8)) == 0x0f0e0d0c0b0a0908) by (compute);
    let p = processor_at(m);
    lemma_operands_read(m);
    lemma_decode_pair_x3_pre();
    assert(operands_of(PAIR_X3_PRE) == pair_operands(true, Indexing::PreIndex));
    lemma_operands_pair_x3_pre(p);
    lemma_pair_values(window_lo(), window_hi(), m, PAIR_X3_PRE, pair_operands(true, Indexing::PreIndex),
        LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked },
        seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], 3u32, Indexing::PreIndex, 16);
    lemma_decode_pair_x23_post();
    assert(operands_of(PAIR_X23_POST) == pair_operands(true, Indexing::PostIndex));
    lemma_operands_pair_x23_post(p);
    lemma_pair_values(window_lo(), window_hi(), m, PAIR_X23_POST, pair_operands(true, Indexing::PostIndex),
        LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked },
        seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], 23u32, Indexing::PostIndex, 16);
    lemma_decode_pair_sp_pre();
    assert(operands_of(PAIR_SP_PRE) == pair_operands(true, Indexing::PreIndex));
    lemma_operands_pair_sp_pre(p);
    lemma_pair_values(window_lo(), window_hi(), m, PAIR_SP_PRE, pair_operands(true, Indexing::PreIndex),
        LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked },
        seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], 31u32, Indexing::PreIndex, 16);
    lemma_decode_pair_x3_below();
    assert(operands_of(PAIR_X3_BELOW) == pair_operands(true, Indexing::Offset));
    lemma_operands_pair_x3_below(p);
    lemma_pair_values(window_lo(), window_hi(), m, PAIR_X3_BELOW, pair_operands(true, Indexing::Offset),
        LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked },
        seq![(1u32, RegisterWidth::Bits64), (2u32, RegisterWidth::Bits64)], 3u32, Indexing::Offset, 18446744073709551600);
}

/// A STORE OF ITS WRITTEN-BACK BASE (Arm ARM, STR (immediate), pre-index, Rt is Rn: Unpredictable_WBOVERLAPST, which
/// access_model.rs `access_shape` lets in): with every register 0x2_0000_1000, `str x1, [x1, #8]!` touches the eight
/// bytes from 0x2_0000_1008, writes x1 back as 0x2_0000_1008 and keeps x2 and the stack pointer: the model's no-choice
/// outcome, the original value stored.
proof fn store_of_base_values()
    ensures
        model_access(window_lo(), window_hi(), machine_at(0x200001000), STORE_OF_BASE).accesses == seq![(0x200001008int, 8nat)],
        !model_access(window_lo(), window_hi(), machine_at(0x200001000), STORE_OF_BASE).after.ended,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), STORE_OF_BASE).after.x[1] == 0x200001008u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), STORE_OF_BASE).after.x[2] == 0x200001000u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), STORE_OF_BASE).after.sp == 0x200001000u64,
{
    let m = machine_at(0x200001000);
    assert(m.x.len() == 31 && m.x[1] == 0x200001000u64 && m.x[2] == 0x200001000u64 && m.sp == 0x200001000u64);
    lemma_model_store_of_base(window_lo(), window_hi());
}

/// A PAIR LOAD INTO THE ZERO REGISTER (Arm ARM, LDP: Rt2 31 is XZR, its value dropped): with every register
/// 0x2_0000_1000, `ldp x1, xzr, [x3, #16]!` loads x1 from the eight bytes at 0x2_0000_1010, writes x3 back as
/// 0x2_0000_1010 and keeps x2.
proof fn pair_with_zero_values()
    ensures
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE_XZR).after.x[1] == 0x1716151413121110u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE_XZR).after.x[3] == 0x200001010u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), PAIR_X3_PRE_XZR).after.x[2] == 0x200001000u64,
{
    let m = machine_at(0x200001000);
    assert(m.x.len() == 31 && m.x[2] == 0x200001000u64 && m.x[3] == 0x200001000u64);
    lemma_model_pair_x3_pre_xzr(window_lo(), window_hi());
    assert(little_endian(window_bytes(0x200001010, 8)) == 0x1716151413121110) by (compute);
    let p = processor_at(m);
    lemma_operands_read(m);
    lemma_decode_pair_x3_pre_xzr();
    assert(operands_of(PAIR_X3_PRE_XZR) == pair_operands(true, Indexing::PreIndex));
    lemma_operands_pair_x3_pre_xzr(p);
    lemma_pair_values(window_lo(), window_hi(), m, PAIR_X3_PRE_XZR, pair_operands(true, Indexing::PreIndex),
        LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked },
        seq![(1u32, RegisterWidth::Bits64), (31u32, RegisterWidth::Bits64)], 3u32, Indexing::PreIndex, 16);
}

/// A SINGLE LOAD'S VALUE (Arm ARM, LDR (immediate), post-index): with every register 0x2_0000_1000, `ldr x1, [x3], #8`
/// loads x1 from the eight bytes at 0x2_0000_1000 (each byte its address's low eight bits, read little-endian) and
/// writes x3 back as 0x2_0000_1008.
proof fn single_values()
    ensures
        model_access(window_lo(), window_hi(), machine_at(0x200001000), LDR_X3_POST).after.x[1] == 0x0706050403020100u64,
        model_access(window_lo(), window_hi(), machine_at(0x200001000), LDR_X3_POST).after.x[3] == 0x200001008u64,
{
    let m = machine_at(0x200001000);
    assert(m.x.len() == 31 && m.x[3] == 0x200001000u64);
    lemma_model_ldr_x3_post(window_lo(), window_hi());
    assert(little_endian(window_bytes(0x200001000, 8)) == 0x0706050403020100) by (compute);
    let p = processor_at(m);
    lemma_operands_read(m);
    lemma_decode_ldr_x3_post();
    assert(operands_of(LDR_X3_POST) == nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex));
    lemma_operands_ldr_x3_post(p);
    lemma_load_value(window_lo(), window_hi(), m, LDR_X3_POST, nine_bit_offset(RegisterWidth::Bits64, true, Indexing::PostIndex),
        LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment: Alignment::Unchecked },
        seq![(1u32, RegisterWidth::Bits64)], 3u32, Indexing::PostIndex, 8);
}
} // verus!
