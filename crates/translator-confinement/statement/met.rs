//! EVERY DESCRIPTION CAN HOLD: what a block's words do ([`meant`], [`process_meant`]) is a hypothesis of the proofs,
//! and one that no step meets would prove nothing. For each kind of block, a step that does what the Arm ARM says of
//! its words (and ends the run at a memory access, which every meaning allows) meets it for one block of that kind.
//! The `b` and two-way branch blocks are met by Arm's model itself (model.rs `the_model_meets_the_branch_descriptions`).

use super::*;
use super::meaning::*;
use super::copy::*;
use super::access::*;
use super::withheld::*;
use super::withheld_access::*;
use super::branch::*;
use super::compose::*;
use super::process_compose::{ProcessDesc, process_meant, process_floor_toy_step, process_floor_and_resume_meanings_can_hold, ubfiz44};

verus! {

broadcast use super::meaning::lemma_branch_to_low;

/// On to the next word, the run going on, nothing else changed.
pub open spec fn next(m: Machine) -> Stepped {
    Stepped { after: Machine { pc: (m.pc + 4) as u64, ended: false, ..m }, accesses: Seq::empty(), system_call: false }
}

/// The run ended there, after these accesses (a fault, or a signal with none).
pub open spec fn ended(m: Machine, accesses: Seq<(int, nat)>) -> Stepped {
    Stepped { after: Machine { ended: true, ..m }, accesses, system_call: false }
}

/// The stack pointer set to `v`, on to the next word.
pub open spec fn sp_set(m: Machine, v: u64) -> Stepped {
    Stepped { after: Machine { sp: v, pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
}

/// To the address in x[rn].
pub open spec fn jumped(m: Machine, rn: int) -> Stepped {
    Stepped { after: Machine { pc: branch_to(m.x[rn]), ..m }, accesses: Seq::empty(), system_call: false }
}

/// The exit's words as the Arm ARM has them (`movz/movk x23`, `br x23`); any other word ends the run.
pub open spec fn exit_toy_step(m: Machine, w: u32) -> Stepped {
    let half = ((w >> 5u32) & 0xffff) as u64;
    let k = ((w >> 21u32) & 3) as u64;
    if w == BR_X23 {
        jumped(m, 23)
    } else if k < 3 && w == movz_x23(half, k) {
        Stepped { after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if k < 3 && w == movk_x23(half, k) {
        Stepped { after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else {
        ended(m, Seq::empty())
    }
}

/// An exit move's word gives back its half and shift, and is neither `br x23` nor the other move.
proof fn lemma_exit_move_words(half: u64, k: u64)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        ((movz_x23(half, k) >> 5u32) & 0xffff) as u64 == half && ((movz_x23(half, k) >> 21u32) & 3) as u64 == k,
        ((movk_x23(half, k) >> 5u32) & 0xffff) as u64 == half && ((movk_x23(half, k) >> 21u32) & 3) as u64 == k,
        movz_x23(half, k) != BR_X23 && movk_x23(half, k) != BR_X23 && movk_x23(half, k) != movz_x23(half, k),
{
    let h = half as u32;
    let kk = k as u32;
    assert(h < 0x1_0000u32 && kk < 3u32 ==> {
        let z = 0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32;
        let o = 0xf280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32;
        &&& (z >> 5u32) & 0xffffu32 == h && (z >> 21u32) & 3u32 == kk
        &&& (o >> 5u32) & 0xffffu32 == h && (o >> 21u32) & 3u32 == kk
        &&& z != 0xd61f_02e0u32 && o != 0xd61f_02e0u32 && o != z
    }) by (bit_vector);
}

/// THE EXIT'S MEANING CAN HOLD.
pub proof fn exit_meaning_can_hold()
    ensures
        exit_means(|m: Machine, w: u32| exit_toy_step(m, w)),
{
    let step = |m: Machine, w: u32| exit_toy_step(m, w);
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movz_x23(half, k)) == (Stepped {
        after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_exit_move_words(half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x23(half, k)) == (Stepped {
        after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_exit_move_words(half, k);
    }
}

/// The table jump's words as the Arm ARM has them (`ubfiz`, `bfxil`, `eor`, `br x23`; `ubfiz x23, x1` for the displaced
/// way, the process way's `ubfiz x23, x1, #2, #44` writing 0); any other word ends the run.
pub open spec fn table_toy_step(m: Machine, w: u32) -> Stepped {
    if w == UBFIZ_X23 {
        wrote(m, 23, (m.x[23] & 0xfff_ffff_ffffu64) << 2u64)
    } else if w == ubfiz_x23(1u32) {
        wrote(m, 23, low_of(m, 1) << 2u64)
    } else if w == ubfiz44(1) {
        wrote(m, 23, 0)
    } else if w == BFXIL_X23 {
        wrote(m, 23, (m.x[23] & !3u64) | ((m.x[23] >> 2u64) & 3u64))
    } else if w == EOR_X23_TABLE {
        wrote(m, 23, m.x[23] ^ 0x4000_0000_0000u64)
    } else if w == BR_X23 {
        jumped(m, 23)
    } else {
        ended(m, Seq::empty())
    }
}

/// The byte switch's words (`ldrb wT` at x[3] plus w1, faulting; `adr x23, #12`; `add x23, x23, x2, uxtx #2`;
/// `br x23`): xT is 2, the load the word 0.
pub open spec fn switch_toy_step(m: Machine, w: u32) -> Stepped {
    if w == ADR_X23_12 {
        wrote(m, 23, (m.pc + 12) as u64)
    } else if w == add_x23_index(2) {
        wrote(m, 23, ((m.x[23] + 4 * m.x[2]) % two_to_64()) as u64)
    } else if w == BR_X23 {
        jumped(m, 23)
    } else {
        ended(m, seq![((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)])
    }
}

/// The probes through x2 of the one byte at x[3] (or the stack pointer) plus 8: the moves, then a load that faults.
pub open spec fn probes_toy_step(m: Machine, w: u32) -> Stepped {
    if w == movx_c(2, 8) {
        wrote(m, 2, wide(8) as u64)
    } else if w == add_from_c(2, 3) {
        wrote(m, 2, ((from_value(m, 3) + m.x[2]) % two_to_64()) as u64)
    } else if w == mov_c_sp(2) {
        wrote(m, 2, m.sp)
    } else {
        ended(m, seq![((m.x[2] + 0) % two_to_64(), 1nat)])
    }
}

/// The words before a stack access through x23 (`mov x23, sp`; `movz x23, #8`, `add x23, sp, x23`) and before an
/// access through x2 (`add x2, x2, #8`); the access (any other word) faults at x23 or x2.
pub open spec fn via_toy_step(m: Machine, w: u32) -> Stepped {
    if w == STACK_TO_X23 {
        wrote(m, 23, m.sp)
    } else if w == movx_c(23, 8) {
        wrote(m, 23, wide(8) as u64)
    } else if w == add_from_c(23, 31) {
        wrote(m, 23, ((m.sp + m.x[23]) % two_to_64()) as u64)
    } else if w == shift_word(2, 8) {
        wrote(m, 2, ((m.x[2] + 8) % two_to_64()) as u64)
    } else if w == 0 {
        ended(m, seq![(m.x[23] as int, 8nat)])
    } else {
        ended(m, seq![(m.x[2] as int, 8nat)])
    }
}

/// The mark through x2 with the base in x3: `eor x2, x3, #2^32`, `ldrb wzr, [x2, #4095]` faulting, `udf`.
pub open spec fn mark_toy_step(m: Machine, w: u32) -> Stepped {
    if w == eor_c(2, 3) {
        wrote(m, 2, m.x[3] ^ 0x1_0000_0000u64)
    } else if w == mark_load_c(2) {
        ended(m, seq![((m.x[2] + 4095) % two_to_64(), 1nat)])
    } else {
        ended(m, Seq::empty())
    }
}

/// The words of those steps that must differ do.
proof fn lemma_toy_words()
    ensures
        UBFIZ_X23 != ubfiz_x23(1u32) && UBFIZ_X23 != ubfiz44(1) && ubfiz_x23(1u32) != ubfiz44(1),
        ubfiz_x23(1u32) != BFXIL_X23 && ubfiz_x23(1u32) != EOR_X23_TABLE && ubfiz_x23(1u32) != BR_X23,
        ubfiz44(1) != BFXIL_X23 && ubfiz44(1) != EOR_X23_TABLE && ubfiz44(1) != BR_X23,
        add_x23_index(2) != ADR_X23_12 && add_x23_index(2) != BR_X23 && add_x23_index(2) != 0,
        movx_c(2, 8) != add_from_c(2, 3) && movx_c(2, 8) != mov_c_sp(2) && movx_c(2, 8) != probe_load_c(2, 0),
        add_from_c(2, 3) != mov_c_sp(2) && add_from_c(2, 3) != probe_load_c(2, 0) && mov_c_sp(2) != probe_load_c(2, 0),
        STACK_TO_X23 != movx_c(23, 8) && STACK_TO_X23 != add_from_c(23, 31) && movx_c(23, 8) != add_from_c(23, 31),
        STACK_TO_X23 != 0 && movx_c(23, 8) != 0 && add_from_c(23, 31) != 0 && shift_word(2, 8) != 0,
        STACK_TO_X23 != 1 && movx_c(23, 8) != 1 && add_from_c(23, 31) != 1 && shift_word(2, 8) != 1,
        shift_word(2, 8) != STACK_TO_X23 && shift_word(2, 8) != movx_c(23, 8) && shift_word(2, 8) != add_from_c(23, 31),
        eor_c(2, 3) != mark_load_c(2) && eor_c(2, 3) != UDF && mark_load_c(2) != UDF,
{
    assert(UBFIZ_X23 != ubfiz_x23(1u32) && UBFIZ_X23 != ubfiz44(1) && ubfiz_x23(1u32) != ubfiz44(1)) by (compute);
    assert(ubfiz_x23(1u32) != BFXIL_X23 && ubfiz_x23(1u32) != EOR_X23_TABLE && ubfiz_x23(1u32) != BR_X23) by (compute);
    assert(ubfiz44(1) != BFXIL_X23 && ubfiz44(1) != EOR_X23_TABLE && ubfiz44(1) != BR_X23) by (compute);
    assert(add_x23_index(2) != ADR_X23_12 && add_x23_index(2) != BR_X23 && add_x23_index(2) != 0) by (compute);
    assert(movx_c(2, 8) != add_from_c(2, 3) && movx_c(2, 8) != mov_c_sp(2) && movx_c(2, 8) != probe_load_c(2, 0)) by (compute);
    assert(add_from_c(2, 3) != mov_c_sp(2) && add_from_c(2, 3) != probe_load_c(2, 0) && mov_c_sp(2) != probe_load_c(2, 0)) by (compute);
    assert(STACK_TO_X23 != movx_c(23, 8) && STACK_TO_X23 != add_from_c(23, 31) && movx_c(23, 8) != add_from_c(23, 31)) by (compute);
    assert(STACK_TO_X23 != 0 && movx_c(23, 8) != 0 && add_from_c(23, 31) != 0 && shift_word(2, 8) != 0) by (compute);
    assert(STACK_TO_X23 != 1 && movx_c(23, 8) != 1 && add_from_c(23, 31) != 1 && shift_word(2, 8) != 1) by (compute);
    assert(shift_word(2, 8) != STACK_TO_X23 && shift_word(2, 8) != movx_c(23, 8) && shift_word(2, 8) != add_from_c(23, 31)) by (compute);
    assert(eor_c(2, 3) != mark_load_c(2) && eor_c(2, 3) != UDF && mark_load_c(2) != UDF) by (compute);
}

/// THE SIMPLE BLOCKS' MEANINGS CAN HOLD: a register-only word, a cut, an access through a register or by its own
/// addressing, a frame move, a stop, the stack pointer set by a cut or a move, a stack access.
proof fn simple_blocks_can_hold(a: Allowed)
    ensures
        meant(|m: Machine, w: u32| next(m), seq![0u32], a, Desc::Register { j: 0, rd: 31, sp: false, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| wrote(m, 2, ((m.x[3] + low_of(m, 1)) % two_to_64()) as u64), seq![0u32], a,
            Desc::Cut { j: 0, n: 1, c: 2, bb: 3 }),
        meant(|m: Machine, w: u32| ended(m, seq![((m.x[2] + 8) % two_to_64(), 8nat)]), seq![0u32], a,
            Desc::Through { j: 0, rt: 1, rt2: 31, back: false, off: 8, bytes: 8, bb: 3, cut: 2 }),
        meant(|m: Machine, w: u32| ended(m, seq![((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 4nat)]), seq![0u32], a,
            Desc::Own { j: 0, n: 1, rt: 4, rt2: 31, bytes: 4, bb: 3 }),
        meant(|m: Machine, w: u32| wrote(m, 1, m.x[2]), seq![0u32], a,
            Desc::Frame { j: 0, f: FrameAccess { word: 0, rt: 1, off: 2, moves: true }, bb: 0, bb2: 0, cut: 0 }),
        meant(|m: Machine, w: u32| ended(m, Seq::empty()), seq![0u32], a, Desc::Stop { j: 0 }),
        meant(|m: Machine, w: u32| sp_set(m, ((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64()) as u64), seq![0u32], a,
            Desc::StackCut { j: 0, n: 1, bb: 3, cut: 0 }),
        meant(|m: Machine, w: u32| sp_set(m, m.x[2]), seq![0u32], a, Desc::StackMove { j: 0, bb: 0, cut: 2 }),
        meant(|m: Machine, w: u32| ended(m, seq![((m.sp + 8) % two_to_64(), 8nat)]), seq![0u32], a,
            Desc::StackAccess { j: 0, rt: 1, rt2: 31, off: 8, moves: 0, bytes: 8, bb: 0 }),
        meant(|m: Machine, w: u32| if w == 1 { sp_set(m, ((m.sp + 16) % two_to_64()) as u64) } else { ended(m, seq![((m.sp + 0) % two_to_64(), 4nat)]) },
            seq![1u32, 2u32], a, Desc::StackStep { j: 0, k: 16, off: 0, bb: 0, cut: 0 }),
{
    assert(seq![1u32, 2u32][1] == 2u32);
}

/// THE MARK, THE PROBES AND THE ACCESSES AFTER A MOVE CAN HOLD.
proof fn moved_blocks_can_hold(a: Allowed)
    ensures
        meant(|m: Machine, w: u32| mark_toy_step(m, w), seq![0u32], a, Desc::Mark { j: 0, bb: 3, c: 2 }),
        meant(|m: Machine, w: u32| probes_toy_step(m, w), seq![0u32], a,
            Desc::Probes { j: 0, c: 2, from: 3, off: 8, bytes: 1, store: false, bb: 4 }),
        meant(|m: Machine, w: u32| probes_toy_step(m, w), seq![0u32], a,
            Desc::StackProbes { j: 0, c: 2, bytes: 1, store: false, bb: 4 }),
        meant(|m: Machine, w: u32| via_toy_step(m, w), seq![STACK_TO_X23, 0u32], a,
            Desc::StackVia { j: 0, rt: 1, rt2: 31, bytes: 8, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| via_toy_step(m, w), seq![0u32, 0u32, 0u32], a,
            Desc::StackAt { j: 0, off: 8, rt: 1, rt2: 31, bytes: 8, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| via_toy_step(m, w), seq![shift_word(2, 8), 1u32], a,
            Desc::ShiftThrough { j: 0, k: 8, rt: 1, rt2: 31, bytes: 8, bb: 0, cut: 2 }),
{
    lemma_toy_words();
    assert(seq![STACK_TO_X23, 0u32][1] == 0u32);
    assert(seq![0u32, 0u32, 0u32][2] == 0u32);
    assert(seq![shift_word(2, 8), 1u32][1] == 1u32);
}

/// THE EXIT, THE FLOOR CALLS, THE TABLE JUMPS AND THE BYTE SWITCH CAN HOLD.
proof fn jumping_blocks_can_hold(a: Allowed)
    ensures
        meant(|m: Machine, w: u32| exit_toy_step(m, w), seq![0u32], a, Desc::Exit { j: 0, guest: 0 }),
        meant(floor_toy(), seq![0u32], a, Desc::Call { j: 0, code: 0 }),
        meant(floor_toy(), seq![0u32], a, Desc::Resume { j: 0, code: 3, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32], a, Desc::TableJump { j: 0, link: false }),
        meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32], a, Desc::DisplacedTableJump { j: 0, n: 1, link: false }),
        meant(|m: Machine, w: u32| switch_toy_step(m, w), seq![0u32], a, Desc::ByteSwitch { j: 0, n: 1, t: 2, k: 0, bb: 3 }),
{
    lemma_toy_words();
    exit_meaning_can_hold();
    floor_and_resume_meanings_can_hold();
}

/// THE PROCESS WAY'S BLOCKS CAN HOLD.
proof fn process_blocks_can_hold()
    ensures
        process_meant(|m: Machine, w: u32| next(m), seq![0u32], ProcessDesc::Straight { j: 0 }),
        process_meant(|m: Machine, w: u32| ended(m, Seq::empty()), seq![0u32], ProcessDesc::Stop { j: 0 }),
        process_meant(|m: Machine, w: u32| exit_toy_step(m, w), seq![0u32], ProcessDesc::Exit { j: 0, slot: 0 }),
        process_meant(|m: Machine, w: u32| process_floor_toy_step(m, w), seq![0u32], ProcessDesc::Call { j: 0, e: 0 }),
        process_meant(|m: Machine, w: u32| process_floor_toy_step(m, w), seq![0u32], ProcessDesc::Resume { j: 0, e: 3 }),
        process_meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32], ProcessDesc::Jump { j: 0, n: 1, link: false }),
        process_meant(|m: Machine, w: u32| switch_toy_step(m, w), seq![0u32], ProcessDesc::Switch { j: 0, t: 2, k: 0 }),
{
    lemma_toy_words();
    exit_meaning_can_hold();
    process_floor_and_resume_meanings_can_hold();
}

} // verus!
