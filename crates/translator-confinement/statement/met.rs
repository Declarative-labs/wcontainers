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
use super::indexed::*;
use super::stack::*;
use super::rest::*;
use super::offset::*;
use super::displaced::*;
use super::look_ahead::*;
use super::indexed::B_BACK_52;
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

/// The byte switch's words (`ldrb wT` at x[3] plus w1, faulting; a register-only word 1 keeping every register;
/// `adr x23, #12`; `add x23, x23, x2, uxtx #2`; `br x23`): xT is 2, the load the word 0.
pub open spec fn switch_toy_step(m: Machine, w: u32) -> Stepped {
    if w == 1 {
        next(m)
    } else if w == ADR_X23_12 {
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
        add_x23_index(2) != ADR_X23_12 && add_x23_index(2) != BR_X23 && add_x23_index(2) != 0 && add_x23_index(2) != 1,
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
    assert(add_x23_index(2) != ADR_X23_12 && add_x23_index(2) != BR_X23 && add_x23_index(2) != 0 && add_x23_index(2) != 1) by (compute);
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
        meant(|m: Machine, w: u32| switch_toy_step(m, w), seq![0u32, 1u32], a, Desc::ByteSwitch { j: 0, n: 1, t: 2, k: 1, bb: 3 }),
{
    lemma_toy_words();
    exit_meaning_can_hold();
    floor_and_resume_meanings_can_hold();
    assert(seq![0u32, 1u32][1] == 1u32 && seq![0u32, 1u32][0] == 0u32);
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
        process_meant(|m: Machine, w: u32| switch_toy_step(m, w), seq![0u32, 1u32], ProcessDesc::Switch { j: 0, t: 2, k: 1 }),
{
    lemma_toy_words();
    exit_meaning_can_hold();
    process_floor_and_resume_meanings_can_hold();
    assert(seq![0u32, 1u32][1] == 1u32 && seq![0u32, 1u32][0] == 0u32);
}

/// THE PER-SHAPE MEANINGS CAN HOLD: one step does what the Arm ARM says of every word the per-shape pieces' meanings
/// name (access.rs, branch.rs, indexed.rs, stack.rs, rest.rs, offset.rs, displaced.rs, withheld_access.rs,
/// look_ahead.rs), at the parameters below, and ends the run at each memory access. That one step meets them all also
/// shows they agree wherever two name the same word.
///
/// The moves of the exit and of a floor call (`movz/movk x23` and `x30`, any half and shift); any other word ends the
/// run.
pub open spec fn move_toy_step(m: Machine, w: u32) -> Stepped {
    let half = ((w >> 5u32) & 0xffff) as u64;
    let k = ((w >> 21u32) & 3) as u64;
    if k < 3 && w == movz_x23(half, k) {
        Stepped { after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if k < 3 && w == movk_x23(half, k) {
        Stepped { after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if k < 3 && w == movz_x30(half, k) {
        Stepped { after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if k < 3 && w == movk_x30(half, k) {
        Stepped { after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else {
        ended(m, Seq::empty())
    }
}

/// The other words, by value (the names in the comments; [`lemma_shape_words`] gives each name's value). `PAIR_WORD`
/// is `stp x29, x30, [sp]` (a 32-byte stack access at the stack pointer), `REGISTER_WORD` `add x1, x1, x2`.
pub open spec fn shape_toy_step(m: Machine, w: u32) -> Stepped {
    if w == 0xd360dc2f {
        // check_word(1u32)
        wrote(m, 15, (m.x[1] >> 32u64) & 0xff_ffffu64)
    } else if w == 0xd360deef {
        // check_word(23u32)
        wrote(m, 15, (m.x[23] >> 32u64) & 0xff_ffffu64)
    } else if w == 0x38614b02 {
        // cut_byte(1u32, 2u32, false)
        ended(m, seq![((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)])
    } else if w == 0x38774b02 {
        // cut_byte(23u32, 2u32, false)
        ended(m, seq![((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64(), 1nat)])
    } else if w == 0x8b214317 {
        // add_cut(1u32)
        wrote(m, 23, ((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64()) as u64)
    } else if w == 0x8b374317 {
        // add_cut(23u32)
        wrote(m, 23, ((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64()) as u64)
    } else if w == 0x9240082f {
        // align_word(1u32)
        wrote(m, 15, m.x[1] & 7u64)
    } else if w == 0xf94002e2 {
        // wide_word(2u32, false)
        ended(m, seq![(m.x[23] as int, 8nat)])
    } else if w == 0xd360dc37 {
        // check_x23(1u32)
        wrote(m, 23, (m.x[1] >> 32u64) & 0xff_ffffu64)
    } else if w == 0x9100202f {
        // new_base(1u32, 8)
        wrote(m, 15, ((m.x[1] + 8) % two_to_64()) as u64)
    } else if w == 0x9100042f {
        // new_base(1u32, 1)
        wrote(m, 15, ((m.x[1] + 1) % two_to_64()) as u64)
    } else if w == 0xf8408ee2 {
        // indexed_word(2u32, false, true, 8)
        ended(m, seq![((m.x[23] + 8) % two_to_64(), 8nat)])
    } else if w == 0xf8401ee2 {
        // indexed_word(2u32, false, true, 1)
        ended(m, seq![((m.x[23] + 1) % two_to_64(), 8nat)])
    } else if w == 0xaa0f03e1 {
        // move_base(1u32)
        wrote(m, 1, m.x[15])
    } else if w == 0x91003eef {
        // slow_start(8)
        wrote(m, 15, ((m.x[23] + 15) % two_to_64()) as u64)
    } else if w == 0x910022ef {
        // slow_start(1)
        wrote(m, 15, ((m.x[23] + 8) % two_to_64()) as u64)
    } else if w == 0xd280010f {
        // move_offset(8)
        wrote(m, 15, 8u64)
    } else if w == 0xd280002f {
        // move_offset(1)
        wrote(m, 15, 1u64)
    } else if w == 0x91007ff7 {
        // pair_page_test(0)
        wrote(m, 23, ((m.sp + 31) % two_to_64()) as u64)
    } else if w == 0xb5000157 {
        // cbnz_x23(40)
        Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 40) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb5000137 {
        // cbnz_x23(36)
        Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb500010f {
        // cbnz_x15(32)
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 32) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb50000ef {
        // cbnz_x15(28)
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 28) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x91001eef {
        // ADD_X15_X23_7
        wrote(m, 15, ((m.x[23] + 7) % two_to_64()) as u64)
    } else if w == 0x927d21ef {
        // AND_X15_PAGE
        wrote(m, 15, m.x[15] & 0xff8u64)
    } else if w == 0x39401dff {
        // PROBE_LOAD_LAST
        ended(m, seq![((m.x[15] + 7) % two_to_64(), 1nat)])
    } else if w == 0xd10043ff {
        // stack_step(16)
        Stepped { after: Machine { sp: ((m.sp - 16) % 0x1_0000_0000_0000_0000int) as u64, pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x910043ff {
        // stack_step_up(16)
        Stepped { after: Machine { sp: ((m.sp + 16) % 0x1_0000_0000_0000_0000int) as u64, pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xd360dc24 {
        // check_c(1u32, 4)
        wrote(m, 4, (m.x[1] >> 32u64) & 0xff_ffffu64)
    } else if w == 0xb50000c4 {
        // cbnz_c(4, 24)
        Stepped { after: Machine { pc: if (m.x[4] != 0) == true { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb5000124 {
        // cbnz_c(4, 36)
        Stepped { after: Machine { pc: if (m.x[4] != 0) == true { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x92400824 {
        // align_c(1u32, 4)
        wrote(m, 4, m.x[1] & 7u64)
    } else if w == 0xd2600304 {
        // eor_c(4, 24)
        wrote(m, 4, m.x[24] ^ 0x1_0000_0000u64)
    } else if w == 0x397ffc9f {
        // mark_load_c(4)
        ended(m, seq![((m.x[4] + 4095) % two_to_64(), 1nat)])
    } else if w == 0x91001ee4 {
        // add_c_x23(4, 7)
        wrote(m, 4, ((m.x[23] + 0 + 7) % two_to_64()) as u64)
    } else if w == 0x927d2084 {
        // and_c_page(4)
        wrote(m, 4, m.x[4] & 0xff8u64)
    } else if w == 0xb4000044 {
        // cbz_c(4, 8)
        Stepped { after: Machine { pc: if (m.x[4] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xd2800004 {
        // movz_c(4, 0)
        wrote(m, 4, 0u64)
    } else if w == 0x8b2462e4 {
        // add_x23_c(4)
        wrote(m, 4, ((m.x[23] + m.x[4]) % two_to_64()) as u64)
    } else if w == 0x3940009f {
        // probe_load_c(4, 0)
        ended(m, seq![(m.x[4] as int, 1nat)])
    } else if w == 0x39401c9f {
        // probe_load_c(4, 7)
        ended(m, seq![((m.x[4] + 7) % two_to_64(), 1nat)])
    } else if w == 0xd37e7c37 {
        // ubfiz_x23(1u32)
        wrote(m, 23, (m.x[1] & 0xffff_ffffu64) << 2u64)
    } else if w == 0x8b2f62ef {
        // ADD_X15_X23_X15
        wrote(m, 15, ((m.x[23] + m.x[15]) % two_to_64()) as u64)
    } else if w == 0x8b3763f7 {
        // ADD_X23_SP_X23
        wrote(m, 23, ((m.sp + m.x[23]) % two_to_64()) as u64)
    } else if w == 0x92400ef7 {
        // AND_X23_15
        wrote(m, 23, m.x[23] & 15u64)
    } else if w == 0x927b1af7 {
        // AND_X23_PAIR
        wrote(m, 23, m.x[23] & 0xfe0u64)
    } else if w == 0xb3420ef7 {
        // BFXIL_X23
        wrote(m, 23, (m.x[23] & !3u64) | ((m.x[23] >> 2u64) & 3u64))
    } else if w == 0xd42000a0 {
        // BRK_MISALIGNED
        ended(m, Seq::empty())
    } else if w == 0xd61f02e0 {
        // BR_X23
        jumped(m, 23)
    } else if w == 0x14000004 {
        // B_16
        Stepped { after: Machine { pc: branch_to((m.pc + 16) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x14000001 {
        // B_4
        Stepped { after: Machine { pc: branch_to((m.pc + 4) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17fffff5 {
        // B_BACK_44
        Stepped { after: Machine { pc: branch_to((m.pc + -44) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17fffff4 {
        // B_BACK_48
        Stepped { after: Machine { pc: branch_to((m.pc + -48) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17fffff3 {
        // B_BACK_52
        Stepped { after: Machine { pc: branch_to((m.pc + -52) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17fffff2 {
        // B_BACK_56
        Stepped { after: Machine { pc: branch_to((m.pc + -56) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17fffff0 {
        // B_BACK_64
        Stepped { after: Machine { pc: branch_to((m.pc + -64) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17ffffee {
        // B_BACK_72
        Stepped { after: Machine { pc: branch_to((m.pc + -72) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb50000cf {
        // CBNZ_X15_24
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb500012f {
        // CBNZ_X15_36
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb500014f {
        // CBNZ_X15_40
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 40) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb500016f {
        // CBNZ_X15_44
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 44) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb500018f {
        // CBNZ_X15_48
        Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 48) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb50000b7 {
        // CBNZ_X23_20
        Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 20) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb50000d7 {
        // CBNZ_X23_24
        Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb400012f {
        // CBZ_X15_36
        Stepped { after: Machine { pc: if (m.x[15] != 0) == false { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb400016f {
        // CBZ_X15_44
        Stepped { after: Machine { pc: if (m.x[15] != 0) == false { branch_to((m.pc + 44) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb400004f {
        // CBZ_X15_8
        Stepped { after: Machine { pc: if (m.x[15] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb40000d7 {
        // CBZ_X23_24
        Stepped { after: Machine { pc: if (m.x[23] != 0) == false { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xb4000057 {
        // CBZ_X23_8
        Stepped { after: Machine { pc: if (m.x[23] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x91000652 {
        // COUNT_UP
        wrote(m, 18, ((m.x[18] + 1) % two_to_64()) as u64)
    } else if w == 0xd260030f {
        // EOR_X15_TOP
        wrote(m, 15, m.x[24] ^ 0x1_0000_0000u64)
    } else if w == 0xd25202f7 {
        // EOR_X23_TABLE
        wrote(m, 23, m.x[23] ^ 0x4000_0000_0000u64)
    } else if w == 0x397ffdff {
        // LDRB_MARK
        ended(m, seq![((m.x[15] + 4095) % two_to_64(), 1nat)])
    } else if w == 0xd280000f {
        // MOVZ_X15_0
        wrote(m, 15, 0u64)
    } else if w == 0x910003f7 {
        // MOV_X23_SP
        wrote(m, 23, m.sp)
    } else if w == 0x394001ff {
        // PROBE_LOAD_FIRST
        ended(m, seq![(m.x[15] as int, 1nat)])
    } else if w == 0x394002ff {
        // PROBE_LOAD_X23
        ended(m, seq![(m.x[23] as int, 1nat)])
    } else if w == 0x39407eff {
        // PROBE_LOAD_X23_31
        ended(m, seq![((m.x[23] + 31) % 0x1_0000_0000_0000_0000int, 1nat)])
    } else if w == 0xb94003ff {
        // PROBE_SP
        ended(m, seq![((m.sp + 0) % 0x1_0000_0000_0000_0000int, 4nat)])
    } else if w == 0xb85fc3ff {
        // PROBE_SP_BELOW
        ended(m, seq![((m.sp + -4) % 0x1_0000_0000_0000_0000int, 4nat)])
    } else if w == 0xf9002f9e {
        // STR_X30_FRAME
        ended(m, seq![((m.x[28] + 88) % two_to_64(), 8nat)])
    } else if w == 0xd37eaef7 {
        // UBFIZ_X23
        wrote(m, 23, (m.x[23] & 0xfff_ffff_ffffu64) << 2u64)
    } else if w == 0xa9007bfd {
        // PAIR_WORD
        ended(m, seq![((m.sp + 0) % 0x1_0000_0000_0000_0000int, 32nat)])
    } else if w == 0x8b020021 {
        // REGISTER_WORD
        next(m)
    } else if w == 0x00000000 {
        // UDF
        ended(m, Seq::empty())
    } else if w == BLR_X30 {
        if resumes_at(m.x[30]) {
            Stepped { after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
        } else {
            Stepped { after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: branch_to(m.x[30]), ..m }, accesses: Seq::empty(), system_call: false }
        }
    } else {
        move_toy_step(m, w)
    }
}

proof fn lemma_shape_words()
    ensures
        cut_byte_by(1u32, 2u32, false, 24) == 0x38614b02u32,
        add_cut_by(1u32, 24) == 0x8b214317u32,
        wide_at(2u32, false, 0) == 0xf94002e2u32,
        b_back(44) == 0x17fffff5u32,
        b_back(64) == 0x17fffff0u32,
        add_x15_x23(7) == 0x91001eefu32,
        and_x15_page(8) == 0x927d21efu32,
        probe_x15_at(7) == 0x39401dffu32,
        WIDE_WORD == 0xf94002e2u32,
        check_word(1u32) == 0xd360dc2fu32,
        check_word(23u32) == 0xd360deefu32,
        cut_byte(1u32, 2u32, false) == 0x38614b02u32,
        cut_byte(23u32, 2u32, false) == 0x38774b02u32,
        add_cut(1u32) == 0x8b214317u32,
        add_cut(23u32) == 0x8b374317u32,
        align_word(1u32) == 0x9240082fu32,
        wide_word(2u32, false) == 0xf94002e2u32,
        check_x23(1u32) == 0xd360dc37u32,
        new_base(1u32, 8) == 0x9100202fu32,
        new_base(1u32, 1) == 0x9100042fu32,
        indexed_word(2u32, false, true, 8) == 0xf8408ee2u32,
        indexed_word(2u32, false, true, 1) == 0xf8401ee2u32,
        move_base(1u32) == 0xaa0f03e1u32,
        slow_start(8) == 0x91003eefu32,
        slow_start(1) == 0x910022efu32,
        move_offset(8) == 0xd280010fu32,
        move_offset(1) == 0xd280002fu32,
        pair_page_test(0) == 0x91007ff7u32,
        cbnz_x23(40) == 0xb5000157u32,
        cbnz_x23(36) == 0xb5000137u32,
        cbnz_x15(32) == 0xb500010fu32,
        cbnz_x15(28) == 0xb50000efu32,
        ADD_X15_X23_7 == 0x91001eefu32,
        AND_X15_PAGE == 0x927d21efu32,
        PROBE_LOAD_LAST == 0x39401dffu32,
        stack_step(16) == 0xd10043ffu32,
        stack_step_up(16) == 0x910043ffu32,
        check_c(1u32, 4) == 0xd360dc24u32,
        cbnz_c(4, 24) == 0xb50000c4u32,
        cbnz_c(4, 36) == 0xb5000124u32,
        align_c(1u32, 4) == 0x92400824u32,
        eor_c(4, 24) == 0xd2600304u32,
        mark_load_c(4) == 0x397ffc9fu32,
        add_c_x23(4, 7) == 0x91001ee4u32,
        and_c_page(4) == 0x927d2084u32,
        cbz_c(4, 8) == 0xb4000044u32,
        movz_c(4, 0) == 0xd2800004u32,
        add_x23_c(4) == 0x8b2462e4u32,
        probe_load_c(4, 0) == 0x3940009fu32,
        probe_load_c(4, 7) == 0x39401c9fu32,
        ubfiz_x23(1u32) == 0xd37e7c37u32,
        ADD_X15_X23_X15 == 0x8b2f62efu32,
        ADD_X23_SP_X23 == 0x8b3763f7u32,
        AND_X23_15 == 0x92400ef7u32,
        AND_X23_PAIR == 0x927b1af7u32,
        BFXIL_X23 == 0xb3420ef7u32,
        BRK_MISALIGNED == 0xd42000a0u32,
        BR_X23 == 0xd61f02e0u32,
        B_16 == 0x14000004u32,
        B_4 == 0x14000001u32,
        B_BACK_44 == 0x17fffff5u32,
        B_BACK_48 == 0x17fffff4u32,
        B_BACK_52 == 0x17fffff3u32,
        B_BACK_56 == 0x17fffff2u32,
        B_BACK_64 == 0x17fffff0u32,
        B_BACK_72 == 0x17ffffeeu32,
        CBNZ_X15_24 == 0xb50000cfu32,
        CBNZ_X15_36 == 0xb500012fu32,
        CBNZ_X15_40 == 0xb500014fu32,
        CBNZ_X15_44 == 0xb500016fu32,
        CBNZ_X15_48 == 0xb500018fu32,
        CBNZ_X23_20 == 0xb50000b7u32,
        CBNZ_X23_24 == 0xb50000d7u32,
        CBZ_X15_36 == 0xb400012fu32,
        CBZ_X15_44 == 0xb400016fu32,
        CBZ_X15_8 == 0xb400004fu32,
        CBZ_X23_24 == 0xb40000d7u32,
        CBZ_X23_8 == 0xb4000057u32,
        COUNT_UP == 0x91000652u32,
        EOR_X15_TOP == 0xd260030fu32,
        EOR_X23_TABLE == 0xd25202f7u32,
        LDRB_MARK == 0x397ffdffu32,
        MOVZ_X15_0 == 0xd280000fu32,
        MOV_X23_SP == 0x910003f7u32,
        PROBE_LOAD_FIRST == 0x394001ffu32,
        PROBE_LOAD_X23 == 0x394002ffu32,
        PROBE_LOAD_X23_31 == 0x39407effu32,
        PROBE_SP == 0xb94003ffu32,
        PROBE_SP_BELOW == 0xb85fc3ffu32,
        STR_X30_FRAME == 0xf9002f9eu32,
        UBFIZ_X23 == 0xd37eaef7u32,
{
    assert(cut_byte_by(1u32, 2u32, false, 24) == 0x38614b02u32) by (compute);
    assert(add_cut_by(1u32, 24) == 0x8b214317u32) by (compute);
    assert(wide_at(2u32, false, 0) == 0xf94002e2u32) by (compute);
    assert(b_back(44) == 0x17fffff5u32) by (compute);
    assert(b_back(64) == 0x17fffff0u32) by (compute);
    assert(add_x15_x23(7) == 0x91001eefu32) by (compute);
    assert(and_x15_page(8) == 0x927d21efu32) by (compute);
    assert(probe_x15_at(7) == 0x39401dffu32) by (compute);
    assert(WIDE_WORD == 0xf94002e2u32) by (compute);
    assert(check_word(1u32) == 0xd360dc2fu32) by (compute);
    assert(check_word(23u32) == 0xd360deefu32) by (compute);
    assert(cut_byte(1u32, 2u32, false) == 0x38614b02u32) by (compute);
    assert(cut_byte(23u32, 2u32, false) == 0x38774b02u32) by (compute);
    assert(add_cut(1u32) == 0x8b214317u32) by (compute);
    assert(add_cut(23u32) == 0x8b374317u32) by (compute);
    assert(align_word(1u32) == 0x9240082fu32) by (compute);
    assert(wide_word(2u32, false) == 0xf94002e2u32) by (compute);
    assert(check_x23(1u32) == 0xd360dc37u32) by (compute);
    assert(new_base(1u32, 8) == 0x9100202fu32) by (compute);
    assert(new_base(1u32, 1) == 0x9100042fu32) by (compute);
    assert(indexed_word(2u32, false, true, 8) == 0xf8408ee2u32) by (compute);
    assert(indexed_word(2u32, false, true, 1) == 0xf8401ee2u32) by (compute);
    assert(move_base(1u32) == 0xaa0f03e1u32) by (compute);
    assert(slow_start(8) == 0x91003eefu32) by (compute);
    assert(slow_start(1) == 0x910022efu32) by (compute);
    assert(move_offset(8) == 0xd280010fu32) by (compute);
    assert(move_offset(1) == 0xd280002fu32) by (compute);
    assert(pair_page_test(0) == 0x91007ff7u32) by (compute);
    assert(cbnz_x23(40) == 0xb5000157u32) by (compute);
    assert(cbnz_x23(36) == 0xb5000137u32) by (compute);
    assert(cbnz_x15(32) == 0xb500010fu32) by (compute);
    assert(cbnz_x15(28) == 0xb50000efu32) by (compute);
    assert(ADD_X15_X23_7 == 0x91001eefu32) by (compute);
    assert(AND_X15_PAGE == 0x927d21efu32) by (compute);
    assert(PROBE_LOAD_LAST == 0x39401dffu32) by (compute);
    assert(stack_step(16) == 0xd10043ffu32) by (compute);
    assert(stack_step_up(16) == 0x910043ffu32) by (compute);
    assert(check_c(1u32, 4) == 0xd360dc24u32) by (compute);
    assert(cbnz_c(4, 24) == 0xb50000c4u32) by (compute);
    assert(cbnz_c(4, 36) == 0xb5000124u32) by (compute);
    assert(align_c(1u32, 4) == 0x92400824u32) by (compute);
    assert(eor_c(4, 24) == 0xd2600304u32) by (compute);
    assert(mark_load_c(4) == 0x397ffc9fu32) by (compute);
    assert(add_c_x23(4, 7) == 0x91001ee4u32) by (compute);
    assert(and_c_page(4) == 0x927d2084u32) by (compute);
    assert(cbz_c(4, 8) == 0xb4000044u32) by (compute);
    assert(movz_c(4, 0) == 0xd2800004u32) by (compute);
    assert(add_x23_c(4) == 0x8b2462e4u32) by (compute);
    assert(probe_load_c(4, 0) == 0x3940009fu32) by (compute);
    assert(probe_load_c(4, 7) == 0x39401c9fu32) by (compute);
    assert(ubfiz_x23(1u32) == 0xd37e7c37u32) by (compute);
    assert(ADD_X15_X23_X15 == 0x8b2f62efu32) by (compute);
    assert(ADD_X23_SP_X23 == 0x8b3763f7u32) by (compute);
    assert(AND_X23_15 == 0x92400ef7u32) by (compute);
    assert(AND_X23_PAIR == 0x927b1af7u32) by (compute);
    assert(BFXIL_X23 == 0xb3420ef7u32) by (compute);
    assert(BRK_MISALIGNED == 0xd42000a0u32) by (compute);
    assert(BR_X23 == 0xd61f02e0u32) by (compute);
    assert(B_16 == 0x14000004u32) by (compute);
    assert(B_4 == 0x14000001u32) by (compute);
    assert(B_BACK_44 == 0x17fffff5u32) by (compute);
    assert(B_BACK_48 == 0x17fffff4u32) by (compute);
    assert(B_BACK_52 == 0x17fffff3u32) by (compute);
    assert(B_BACK_56 == 0x17fffff2u32) by (compute);
    assert(B_BACK_64 == 0x17fffff0u32) by (compute);
    assert(B_BACK_72 == 0x17ffffeeu32) by (compute);
    assert(CBNZ_X15_24 == 0xb50000cfu32) by (compute);
    assert(CBNZ_X15_36 == 0xb500012fu32) by (compute);
    assert(CBNZ_X15_40 == 0xb500014fu32) by (compute);
    assert(CBNZ_X15_44 == 0xb500016fu32) by (compute);
    assert(CBNZ_X15_48 == 0xb500018fu32) by (compute);
    assert(CBNZ_X23_20 == 0xb50000b7u32) by (compute);
    assert(CBNZ_X23_24 == 0xb50000d7u32) by (compute);
    assert(CBZ_X15_36 == 0xb400012fu32) by (compute);
    assert(CBZ_X15_44 == 0xb400016fu32) by (compute);
    assert(CBZ_X15_8 == 0xb400004fu32) by (compute);
    assert(CBZ_X23_24 == 0xb40000d7u32) by (compute);
    assert(CBZ_X23_8 == 0xb4000057u32) by (compute);
    assert(COUNT_UP == 0x91000652u32) by (compute);
    assert(EOR_X15_TOP == 0xd260030fu32) by (compute);
    assert(EOR_X23_TABLE == 0xd25202f7u32) by (compute);
    assert(LDRB_MARK == 0x397ffdffu32) by (compute);
    assert(MOVZ_X15_0 == 0xd280000fu32) by (compute);
    assert(MOV_X23_SP == 0x910003f7u32) by (compute);
    assert(PROBE_LOAD_FIRST == 0x394001ffu32) by (compute);
    assert(PROBE_LOAD_X23 == 0x394002ffu32) by (compute);
    assert(PROBE_LOAD_X23_31 == 0x39407effu32) by (compute);
    assert(PROBE_SP == 0xb94003ffu32) by (compute);
    assert(PROBE_SP_BELOW == 0xb85fc3ffu32) by (compute);
    assert(STR_X30_FRAME == 0xf9002f9eu32) by (compute);
    assert(UBFIZ_X23 == 0xd37eaef7u32) by (compute);
}

proof fn lemma_moves_are_none_of_the_words(half: u64, k: u64)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        movz_x23(half, k) != 0xd360dc2fu32 && movz_x23(half, k) != 0xd360deefu32 && movz_x23(half, k) != 0x38614b02u32 && movz_x23(half, k) != 0x38774b02u32 && movz_x23(half, k) != 0x8b214317u32 && movz_x23(half, k) != 0x8b374317u32 && movz_x23(half, k) != 0x9240082fu32 && movz_x23(half, k) != 0xf94002e2u32 && movz_x23(half, k) != 0xd360dc37u32 && movz_x23(half, k) != 0x9100202fu32 && movz_x23(half, k) != 0x9100042fu32 && movz_x23(half, k) != 0xf8408ee2u32 && movz_x23(half, k) != 0xf8401ee2u32 && movz_x23(half, k) != 0xaa0f03e1u32 && movz_x23(half, k) != 0x91003eefu32 && movz_x23(half, k) != 0x910022efu32 && movz_x23(half, k) != 0xd280010fu32 && movz_x23(half, k) != 0xd280002fu32 && movz_x23(half, k) != 0x91007ff7u32 && movz_x23(half, k) != 0xb5000157u32 && movz_x23(half, k) != 0xb5000137u32 && movz_x23(half, k) != 0xb500010fu32 && movz_x23(half, k) != 0xb50000efu32 && movz_x23(half, k) != 0x91001eefu32 && movz_x23(half, k) != 0x927d21efu32 && movz_x23(half, k) != 0x39401dffu32 && movz_x23(half, k) != 0xd10043ffu32 && movz_x23(half, k) != 0x910043ffu32 && movz_x23(half, k) != 0xd360dc24u32 && movz_x23(half, k) != 0xb50000c4u32 && movz_x23(half, k) != 0xb5000124u32 && movz_x23(half, k) != 0x92400824u32 && movz_x23(half, k) != 0xd2600304u32 && movz_x23(half, k) != 0x397ffc9fu32 && movz_x23(half, k) != 0x91001ee4u32 && movz_x23(half, k) != 0x927d2084u32 && movz_x23(half, k) != 0xb4000044u32 && movz_x23(half, k) != 0xd2800004u32 && movz_x23(half, k) != 0x8b2462e4u32 && movz_x23(half, k) != 0x3940009fu32 && movz_x23(half, k) != 0x39401c9fu32 && movz_x23(half, k) != 0xd37e7c37u32 && movz_x23(half, k) != 0x8b2f62efu32 && movz_x23(half, k) != 0x8b3763f7u32 && movz_x23(half, k) != 0x92400ef7u32 && movz_x23(half, k) != 0x927b1af7u32 && movz_x23(half, k) != 0xb3420ef7u32 && movz_x23(half, k) != 0xd42000a0u32 && movz_x23(half, k) != 0xd61f02e0u32 && movz_x23(half, k) != 0x14000004u32 && movz_x23(half, k) != 0x14000001u32 && movz_x23(half, k) != 0x17fffff5u32 && movz_x23(half, k) != 0x17fffff4u32 && movz_x23(half, k) != 0x17fffff3u32 && movz_x23(half, k) != 0x17fffff2u32 && movz_x23(half, k) != 0x17fffff0u32 && movz_x23(half, k) != 0x17ffffeeu32 && movz_x23(half, k) != 0xb50000cfu32 && movz_x23(half, k) != 0xb500012fu32 && movz_x23(half, k) != 0xb500014fu32 && movz_x23(half, k) != 0xb500016fu32 && movz_x23(half, k) != 0xb500018fu32 && movz_x23(half, k) != 0xb50000b7u32 && movz_x23(half, k) != 0xb50000d7u32 && movz_x23(half, k) != 0xb400012fu32 && movz_x23(half, k) != 0xb400016fu32 && movz_x23(half, k) != 0xb400004fu32 && movz_x23(half, k) != 0xb40000d7u32 && movz_x23(half, k) != 0xb4000057u32 && movz_x23(half, k) != 0x91000652u32 && movz_x23(half, k) != 0xd260030fu32 && movz_x23(half, k) != 0xd25202f7u32 && movz_x23(half, k) != 0x397ffdffu32 && movz_x23(half, k) != 0xd280000fu32 && movz_x23(half, k) != 0x910003f7u32 && movz_x23(half, k) != 0x394001ffu32 && movz_x23(half, k) != 0x394002ffu32 && movz_x23(half, k) != 0x39407effu32 && movz_x23(half, k) != 0xb94003ffu32 && movz_x23(half, k) != 0xb85fc3ffu32 && movz_x23(half, k) != 0xf9002f9eu32 && movz_x23(half, k) != 0xd37eaef7u32 && movz_x23(half, k) != 0xa9007bfdu32 && movz_x23(half, k) != 0x8b020021u32 && movz_x23(half, k) != 0x00000000u32 && movz_x23(half, k) != 0xd63f03c0u32,
        movk_x23(half, k) != 0xd360dc2fu32 && movk_x23(half, k) != 0xd360deefu32 && movk_x23(half, k) != 0x38614b02u32 && movk_x23(half, k) != 0x38774b02u32 && movk_x23(half, k) != 0x8b214317u32 && movk_x23(half, k) != 0x8b374317u32 && movk_x23(half, k) != 0x9240082fu32 && movk_x23(half, k) != 0xf94002e2u32 && movk_x23(half, k) != 0xd360dc37u32 && movk_x23(half, k) != 0x9100202fu32 && movk_x23(half, k) != 0x9100042fu32 && movk_x23(half, k) != 0xf8408ee2u32 && movk_x23(half, k) != 0xf8401ee2u32 && movk_x23(half, k) != 0xaa0f03e1u32 && movk_x23(half, k) != 0x91003eefu32 && movk_x23(half, k) != 0x910022efu32 && movk_x23(half, k) != 0xd280010fu32 && movk_x23(half, k) != 0xd280002fu32 && movk_x23(half, k) != 0x91007ff7u32 && movk_x23(half, k) != 0xb5000157u32 && movk_x23(half, k) != 0xb5000137u32 && movk_x23(half, k) != 0xb500010fu32 && movk_x23(half, k) != 0xb50000efu32 && movk_x23(half, k) != 0x91001eefu32 && movk_x23(half, k) != 0x927d21efu32 && movk_x23(half, k) != 0x39401dffu32 && movk_x23(half, k) != 0xd10043ffu32 && movk_x23(half, k) != 0x910043ffu32 && movk_x23(half, k) != 0xd360dc24u32 && movk_x23(half, k) != 0xb50000c4u32 && movk_x23(half, k) != 0xb5000124u32 && movk_x23(half, k) != 0x92400824u32 && movk_x23(half, k) != 0xd2600304u32 && movk_x23(half, k) != 0x397ffc9fu32 && movk_x23(half, k) != 0x91001ee4u32 && movk_x23(half, k) != 0x927d2084u32 && movk_x23(half, k) != 0xb4000044u32 && movk_x23(half, k) != 0xd2800004u32 && movk_x23(half, k) != 0x8b2462e4u32 && movk_x23(half, k) != 0x3940009fu32 && movk_x23(half, k) != 0x39401c9fu32 && movk_x23(half, k) != 0xd37e7c37u32 && movk_x23(half, k) != 0x8b2f62efu32 && movk_x23(half, k) != 0x8b3763f7u32 && movk_x23(half, k) != 0x92400ef7u32 && movk_x23(half, k) != 0x927b1af7u32 && movk_x23(half, k) != 0xb3420ef7u32 && movk_x23(half, k) != 0xd42000a0u32 && movk_x23(half, k) != 0xd61f02e0u32 && movk_x23(half, k) != 0x14000004u32 && movk_x23(half, k) != 0x14000001u32 && movk_x23(half, k) != 0x17fffff5u32 && movk_x23(half, k) != 0x17fffff4u32 && movk_x23(half, k) != 0x17fffff3u32 && movk_x23(half, k) != 0x17fffff2u32 && movk_x23(half, k) != 0x17fffff0u32 && movk_x23(half, k) != 0x17ffffeeu32 && movk_x23(half, k) != 0xb50000cfu32 && movk_x23(half, k) != 0xb500012fu32 && movk_x23(half, k) != 0xb500014fu32 && movk_x23(half, k) != 0xb500016fu32 && movk_x23(half, k) != 0xb500018fu32 && movk_x23(half, k) != 0xb50000b7u32 && movk_x23(half, k) != 0xb50000d7u32 && movk_x23(half, k) != 0xb400012fu32 && movk_x23(half, k) != 0xb400016fu32 && movk_x23(half, k) != 0xb400004fu32 && movk_x23(half, k) != 0xb40000d7u32 && movk_x23(half, k) != 0xb4000057u32 && movk_x23(half, k) != 0x91000652u32 && movk_x23(half, k) != 0xd260030fu32 && movk_x23(half, k) != 0xd25202f7u32 && movk_x23(half, k) != 0x397ffdffu32 && movk_x23(half, k) != 0xd280000fu32 && movk_x23(half, k) != 0x910003f7u32 && movk_x23(half, k) != 0x394001ffu32 && movk_x23(half, k) != 0x394002ffu32 && movk_x23(half, k) != 0x39407effu32 && movk_x23(half, k) != 0xb94003ffu32 && movk_x23(half, k) != 0xb85fc3ffu32 && movk_x23(half, k) != 0xf9002f9eu32 && movk_x23(half, k) != 0xd37eaef7u32 && movk_x23(half, k) != 0xa9007bfdu32 && movk_x23(half, k) != 0x8b020021u32 && movk_x23(half, k) != 0x00000000u32 && movk_x23(half, k) != 0xd63f03c0u32,
        movz_x30(half, k) != 0xd360dc2fu32 && movz_x30(half, k) != 0xd360deefu32 && movz_x30(half, k) != 0x38614b02u32 && movz_x30(half, k) != 0x38774b02u32 && movz_x30(half, k) != 0x8b214317u32 && movz_x30(half, k) != 0x8b374317u32 && movz_x30(half, k) != 0x9240082fu32 && movz_x30(half, k) != 0xf94002e2u32 && movz_x30(half, k) != 0xd360dc37u32 && movz_x30(half, k) != 0x9100202fu32 && movz_x30(half, k) != 0x9100042fu32 && movz_x30(half, k) != 0xf8408ee2u32 && movz_x30(half, k) != 0xf8401ee2u32 && movz_x30(half, k) != 0xaa0f03e1u32 && movz_x30(half, k) != 0x91003eefu32 && movz_x30(half, k) != 0x910022efu32 && movz_x30(half, k) != 0xd280010fu32 && movz_x30(half, k) != 0xd280002fu32 && movz_x30(half, k) != 0x91007ff7u32 && movz_x30(half, k) != 0xb5000157u32 && movz_x30(half, k) != 0xb5000137u32 && movz_x30(half, k) != 0xb500010fu32 && movz_x30(half, k) != 0xb50000efu32 && movz_x30(half, k) != 0x91001eefu32 && movz_x30(half, k) != 0x927d21efu32 && movz_x30(half, k) != 0x39401dffu32 && movz_x30(half, k) != 0xd10043ffu32 && movz_x30(half, k) != 0x910043ffu32 && movz_x30(half, k) != 0xd360dc24u32 && movz_x30(half, k) != 0xb50000c4u32 && movz_x30(half, k) != 0xb5000124u32 && movz_x30(half, k) != 0x92400824u32 && movz_x30(half, k) != 0xd2600304u32 && movz_x30(half, k) != 0x397ffc9fu32 && movz_x30(half, k) != 0x91001ee4u32 && movz_x30(half, k) != 0x927d2084u32 && movz_x30(half, k) != 0xb4000044u32 && movz_x30(half, k) != 0xd2800004u32 && movz_x30(half, k) != 0x8b2462e4u32 && movz_x30(half, k) != 0x3940009fu32 && movz_x30(half, k) != 0x39401c9fu32 && movz_x30(half, k) != 0xd37e7c37u32 && movz_x30(half, k) != 0x8b2f62efu32 && movz_x30(half, k) != 0x8b3763f7u32 && movz_x30(half, k) != 0x92400ef7u32 && movz_x30(half, k) != 0x927b1af7u32 && movz_x30(half, k) != 0xb3420ef7u32 && movz_x30(half, k) != 0xd42000a0u32 && movz_x30(half, k) != 0xd61f02e0u32 && movz_x30(half, k) != 0x14000004u32 && movz_x30(half, k) != 0x14000001u32 && movz_x30(half, k) != 0x17fffff5u32 && movz_x30(half, k) != 0x17fffff4u32 && movz_x30(half, k) != 0x17fffff3u32 && movz_x30(half, k) != 0x17fffff2u32 && movz_x30(half, k) != 0x17fffff0u32 && movz_x30(half, k) != 0x17ffffeeu32 && movz_x30(half, k) != 0xb50000cfu32 && movz_x30(half, k) != 0xb500012fu32 && movz_x30(half, k) != 0xb500014fu32 && movz_x30(half, k) != 0xb500016fu32 && movz_x30(half, k) != 0xb500018fu32 && movz_x30(half, k) != 0xb50000b7u32 && movz_x30(half, k) != 0xb50000d7u32 && movz_x30(half, k) != 0xb400012fu32 && movz_x30(half, k) != 0xb400016fu32 && movz_x30(half, k) != 0xb400004fu32 && movz_x30(half, k) != 0xb40000d7u32 && movz_x30(half, k) != 0xb4000057u32 && movz_x30(half, k) != 0x91000652u32 && movz_x30(half, k) != 0xd260030fu32 && movz_x30(half, k) != 0xd25202f7u32 && movz_x30(half, k) != 0x397ffdffu32 && movz_x30(half, k) != 0xd280000fu32 && movz_x30(half, k) != 0x910003f7u32 && movz_x30(half, k) != 0x394001ffu32 && movz_x30(half, k) != 0x394002ffu32 && movz_x30(half, k) != 0x39407effu32 && movz_x30(half, k) != 0xb94003ffu32 && movz_x30(half, k) != 0xb85fc3ffu32 && movz_x30(half, k) != 0xf9002f9eu32 && movz_x30(half, k) != 0xd37eaef7u32 && movz_x30(half, k) != 0xa9007bfdu32 && movz_x30(half, k) != 0x8b020021u32 && movz_x30(half, k) != 0x00000000u32 && movz_x30(half, k) != 0xd63f03c0u32,
        movk_x30(half, k) != 0xd360dc2fu32 && movk_x30(half, k) != 0xd360deefu32 && movk_x30(half, k) != 0x38614b02u32 && movk_x30(half, k) != 0x38774b02u32 && movk_x30(half, k) != 0x8b214317u32 && movk_x30(half, k) != 0x8b374317u32 && movk_x30(half, k) != 0x9240082fu32 && movk_x30(half, k) != 0xf94002e2u32 && movk_x30(half, k) != 0xd360dc37u32 && movk_x30(half, k) != 0x9100202fu32 && movk_x30(half, k) != 0x9100042fu32 && movk_x30(half, k) != 0xf8408ee2u32 && movk_x30(half, k) != 0xf8401ee2u32 && movk_x30(half, k) != 0xaa0f03e1u32 && movk_x30(half, k) != 0x91003eefu32 && movk_x30(half, k) != 0x910022efu32 && movk_x30(half, k) != 0xd280010fu32 && movk_x30(half, k) != 0xd280002fu32 && movk_x30(half, k) != 0x91007ff7u32 && movk_x30(half, k) != 0xb5000157u32 && movk_x30(half, k) != 0xb5000137u32 && movk_x30(half, k) != 0xb500010fu32 && movk_x30(half, k) != 0xb50000efu32 && movk_x30(half, k) != 0x91001eefu32 && movk_x30(half, k) != 0x927d21efu32 && movk_x30(half, k) != 0x39401dffu32 && movk_x30(half, k) != 0xd10043ffu32 && movk_x30(half, k) != 0x910043ffu32 && movk_x30(half, k) != 0xd360dc24u32 && movk_x30(half, k) != 0xb50000c4u32 && movk_x30(half, k) != 0xb5000124u32 && movk_x30(half, k) != 0x92400824u32 && movk_x30(half, k) != 0xd2600304u32 && movk_x30(half, k) != 0x397ffc9fu32 && movk_x30(half, k) != 0x91001ee4u32 && movk_x30(half, k) != 0x927d2084u32 && movk_x30(half, k) != 0xb4000044u32 && movk_x30(half, k) != 0xd2800004u32 && movk_x30(half, k) != 0x8b2462e4u32 && movk_x30(half, k) != 0x3940009fu32 && movk_x30(half, k) != 0x39401c9fu32 && movk_x30(half, k) != 0xd37e7c37u32 && movk_x30(half, k) != 0x8b2f62efu32 && movk_x30(half, k) != 0x8b3763f7u32 && movk_x30(half, k) != 0x92400ef7u32 && movk_x30(half, k) != 0x927b1af7u32 && movk_x30(half, k) != 0xb3420ef7u32 && movk_x30(half, k) != 0xd42000a0u32 && movk_x30(half, k) != 0xd61f02e0u32 && movk_x30(half, k) != 0x14000004u32 && movk_x30(half, k) != 0x14000001u32 && movk_x30(half, k) != 0x17fffff5u32 && movk_x30(half, k) != 0x17fffff4u32 && movk_x30(half, k) != 0x17fffff3u32 && movk_x30(half, k) != 0x17fffff2u32 && movk_x30(half, k) != 0x17fffff0u32 && movk_x30(half, k) != 0x17ffffeeu32 && movk_x30(half, k) != 0xb50000cfu32 && movk_x30(half, k) != 0xb500012fu32 && movk_x30(half, k) != 0xb500014fu32 && movk_x30(half, k) != 0xb500016fu32 && movk_x30(half, k) != 0xb500018fu32 && movk_x30(half, k) != 0xb50000b7u32 && movk_x30(half, k) != 0xb50000d7u32 && movk_x30(half, k) != 0xb400012fu32 && movk_x30(half, k) != 0xb400016fu32 && movk_x30(half, k) != 0xb400004fu32 && movk_x30(half, k) != 0xb40000d7u32 && movk_x30(half, k) != 0xb4000057u32 && movk_x30(half, k) != 0x91000652u32 && movk_x30(half, k) != 0xd260030fu32 && movk_x30(half, k) != 0xd25202f7u32 && movk_x30(half, k) != 0x397ffdffu32 && movk_x30(half, k) != 0xd280000fu32 && movk_x30(half, k) != 0x910003f7u32 && movk_x30(half, k) != 0x394001ffu32 && movk_x30(half, k) != 0x394002ffu32 && movk_x30(half, k) != 0x39407effu32 && movk_x30(half, k) != 0xb94003ffu32 && movk_x30(half, k) != 0xb85fc3ffu32 && movk_x30(half, k) != 0xf9002f9eu32 && movk_x30(half, k) != 0xd37eaef7u32 && movk_x30(half, k) != 0xa9007bfdu32 && movk_x30(half, k) != 0x8b020021u32 && movk_x30(half, k) != 0x00000000u32 && movk_x30(half, k) != 0xd63f03c0u32,
{
    let h = half as u32;
    let kk = k as u32;
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32; w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xa9007bfdu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xf280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32; w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xa9007bfdu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xd280_001eu32 | (kk << 21u32) | (h << 5u32); w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xa9007bfdu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xf280_001eu32 | (kk << 21u32) | (h << 5u32); w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xa9007bfdu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
}

/// What the shape step does at each word, as facts, so that a witness can hide its long body.
proof fn lemma_shape_toy_table_1()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360dc2fu32) == (wrote(m, 15, (m.x[1] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360deefu32) == (wrote(m, 15, (m.x[23] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x38614b02u32) == (ended(m, seq![((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64(), 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x38774b02u32) == (ended(m, seq![((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64(), 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b214317u32) == (wrote(m, 23, ((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b374317u32) == (wrote(m, 23, ((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x9240082fu32) == (wrote(m, 15, m.x[1] & 7u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf94002e2u32) == (ended(m, seq![(m.x[23] as int, 8nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360dc37u32) == (wrote(m, 23, (m.x[1] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x9100202fu32) == (wrote(m, 15, ((m.x[1] + 8) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x9100042fu32) == (wrote(m, 15, ((m.x[1] + 1) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf8408ee2u32) == (ended(m, seq![((m.x[23] + 8) % two_to_64(), 8nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf8401ee2u32) == (ended(m, seq![((m.x[23] + 1) % two_to_64(), 8nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xaa0f03e1u32) == (wrote(m, 1, m.x[15])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91003eefu32) == (wrote(m, 15, ((m.x[23] + 15) % two_to_64()) as u64)),
{
}

proof fn lemma_shape_toy_table_2()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x910022efu32) == (wrote(m, 15, ((m.x[23] + 8) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280010fu32) == (wrote(m, 15, 8u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280002fu32) == (wrote(m, 15, 1u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91007ff7u32) == (wrote(m, 23, ((m.sp + 31) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb5000157u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 40) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb5000137u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb500010fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 32) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb50000efu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 28) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91001eefu32) == (wrote(m, 15, ((m.x[23] + 7) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x927d21efu32) == (wrote(m, 15, m.x[15] & 0xff8u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x39401dffu32) == (ended(m, seq![((m.x[15] + 7) % two_to_64(), 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd10043ffu32) == (Stepped { after: Machine { sp: ((m.sp - 16) % 0x1_0000_0000_0000_0000int) as u64, pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x910043ffu32) == (Stepped { after: Machine { sp: ((m.sp + 16) % 0x1_0000_0000_0000_0000int) as u64, pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360dc24u32) == (wrote(m, 4, (m.x[1] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb50000c4u32) == (Stepped { after: Machine { pc: if (m.x[4] != 0) == true { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
{
}

proof fn lemma_shape_toy_table_3()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb5000124u32) == (Stepped { after: Machine { pc: if (m.x[4] != 0) == true { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x92400824u32) == (wrote(m, 4, m.x[1] & 7u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd2600304u32) == (wrote(m, 4, m.x[24] ^ 0x1_0000_0000u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x397ffc9fu32) == (ended(m, seq![((m.x[4] + 4095) % two_to_64(), 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91001ee4u32) == (wrote(m, 4, ((m.x[23] + 0 + 7) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x927d2084u32) == (wrote(m, 4, m.x[4] & 0xff8u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb4000044u32) == (Stepped { after: Machine { pc: if (m.x[4] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd2800004u32) == (wrote(m, 4, 0u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b2462e4u32) == (wrote(m, 4, ((m.x[23] + m.x[4]) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x3940009fu32) == (ended(m, seq![(m.x[4] as int, 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x39401c9fu32) == (ended(m, seq![((m.x[4] + 7) % two_to_64(), 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd37e7c37u32) == (wrote(m, 23, (m.x[1] & 0xffff_ffffu64) << 2u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b2f62efu32) == (wrote(m, 15, ((m.x[23] + m.x[15]) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b3763f7u32) == (wrote(m, 23, ((m.sp + m.x[23]) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x92400ef7u32) == (wrote(m, 23, m.x[23] & 15u64)),
{
}

proof fn lemma_shape_toy_table_4()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x927b1af7u32) == (wrote(m, 23, m.x[23] & 0xfe0u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb3420ef7u32) == (wrote(m, 23, (m.x[23] & !3u64) | ((m.x[23] >> 2u64) & 3u64))),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd42000a0u32) == (ended(m, Seq::empty())),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd61f02e0u32) == (jumped(m, 23)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x14000004u32) == (Stepped { after: Machine { pc: branch_to((m.pc + 16) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x14000001u32) == (Stepped { after: Machine { pc: branch_to((m.pc + 4) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17fffff5u32) == (Stepped { after: Machine { pc: branch_to((m.pc + -44) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17fffff4u32) == (Stepped { after: Machine { pc: branch_to((m.pc + -48) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17fffff3u32) == (Stepped { after: Machine { pc: branch_to((m.pc + -52) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17fffff2u32) == (Stepped { after: Machine { pc: branch_to((m.pc + -56) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17fffff0u32) == (Stepped { after: Machine { pc: branch_to((m.pc + -64) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17ffffeeu32) == (Stepped { after: Machine { pc: branch_to((m.pc + -72) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb50000cfu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb500012fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb500014fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 40) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
{
}

proof fn lemma_shape_toy_table_5()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb500016fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 44) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb500018fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == true { branch_to((m.pc + 48) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb50000b7u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 20) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb50000d7u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb400012fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == false { branch_to((m.pc + 36) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb400016fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == false { branch_to((m.pc + 44) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb400004fu32) == (Stepped { after: Machine { pc: if (m.x[15] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb40000d7u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == false { branch_to((m.pc + 24) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb4000057u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91000652u32) == (wrote(m, 18, ((m.x[18] + 1) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd260030fu32) == (wrote(m, 15, m.x[24] ^ 0x1_0000_0000u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd25202f7u32) == (wrote(m, 23, m.x[23] ^ 0x4000_0000_0000u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x397ffdffu32) == (ended(m, seq![((m.x[15] + 4095) % two_to_64(), 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280000fu32) == (wrote(m, 15, 0u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x910003f7u32) == (wrote(m, 23, m.sp)),
{
}

proof fn lemma_shape_toy_table_6()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x394001ffu32) == (ended(m, seq![(m.x[15] as int, 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x394002ffu32) == (ended(m, seq![(m.x[23] as int, 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x39407effu32) == (ended(m, seq![((m.x[23] + 31) % 0x1_0000_0000_0000_0000int, 1nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb94003ffu32) == (ended(m, seq![((m.sp + 0) % 0x1_0000_0000_0000_0000int, 4nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb85fc3ffu32) == (ended(m, seq![((m.sp + -4) % 0x1_0000_0000_0000_0000int, 4nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf9002f9eu32) == (ended(m, seq![((m.x[28] + 88) % two_to_64(), 8nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd37eaef7u32) == (wrote(m, 23, (m.x[23] & 0xfff_ffff_ffffu64) << 2u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xa9007bfdu32) == (ended(m, seq![((m.sp + 0) % 0x1_0000_0000_0000_0000int, 32nat)])),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b020021u32) == (next(m)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x00000000u32) == (ended(m, Seq::empty())),
{
}

/// `movz x23, #0` (stack.rs `move_offset_x23(0)`), the one move a per-shape meaning names.
proof fn lemma_shape_toy_movz_x23_0()
    ensures
        move_offset_x23(0) == 0xd280_0017u32,
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280_0017u32) == wrote(m, 23, 0u64),
{
    assert(move_offset_x23(0) == 0xd280_0017u32 && movz_x23(0, 0) == 0xd280_0017u32) by (compute);
    assert(((0xd280_0017u32 >> 5u32) & 0xffff) as u64 == 0 && ((0xd280_0017u32 >> 21u32) & 3) as u64 == 0) by (compute);
    assert((0u64 << ((16 * 0u64) as u64)) as u64 == 0u64) by (compute);
}

pub open spec fn shape_toy() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| shape_toy_step(m, w)
}

pub const PAIR_WORD: u32 = 0xa900_7bfd;
pub const REGISTER_WORD: u32 = 0x8b02_0021;
pub const WIDE_WORD: u32 = 0xf940_02e2;

/// The x30 moves are neither x23 move.
proof fn lemma_move_kinds_differ(half: u64, k: u64)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        movz_x30(half, k) != movz_x23(half, k) && movz_x30(half, k) != movk_x23(half, k),
        movk_x30(half, k) != movz_x23(half, k) && movk_x30(half, k) != movk_x23(half, k),
{
    let h = half as u32;
    let kk = k as u32;
    assert(h < 0x1_0000u32 && kk < 3u32 ==> {
        let z = 0xd280_001eu32 | (kk << 21u32) | (h << 5u32);
        let o = 0xf280_001eu32 | (kk << 21u32) | (h << 5u32);
        let z23 = 0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32;
        let o23 = 0xf280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32;
        z != z23 && z != o23 && o != z23 && o != o23
    }) by (bit_vector);
}

/// THE EXIT'S AND THE FLOOR CALL'S MEANINGS HOLD OF THE SHAPE STEP.
proof fn shape_toy_exits_and_calls()
    ensures
        exit_means(shape_toy()),
        floor_means(shape_toy()),
{
    let step = shape_toy();
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movz_x23(half, k)) == (Stepped {
        after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_exit_move_words(half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x23(half, k)) == (Stepped {
        after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_exit_move_words(half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movz_x30(half, k)) == (Stepped {
        after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_move_words(half, k);
        lemma_move_kinds_differ(half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x30(half, k)) == (Stepped {
        after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_move_words(half, k);
        lemma_move_kinds_differ(half, k);
    }
    lemma_shape_words();
    assert(accesses(step, STR_X30_FRAME, 31, |m: Machine| (m.x[28] + 88) % two_to_64(), 8));
}

/// THE CHECK, THE MARK AND THE BYTE AND DOUBLEWORD PIECES' MEANINGS CAN HOLD (access.rs).
proof fn access_meanings_can_hold()
    ensures
        mark_means(shape_toy()),
        check_means(shape_toy(), 1, 24),
        check_means(shape_toy(), 1, 36),
        byte_means(shape_toy(), 1, 2, false),
        wide_means(shape_toy(), 1, 2, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// THE JUMPS' MEANINGS CAN HOLD (branch.rs).
proof fn jump_meanings_can_hold()
    ensures
        jump_means(shape_toy(), 1),
        displaced_jump_means(shape_toy(), 1),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// THE INDEXED AND UNALIGNED PIECES' MEANINGS CAN HOLD (indexed.rs, meaning.rs `accesses_writing_back`).
proof fn indexed_meanings_can_hold()
    ensures
        accesses_writing_back(shape_toy(), indexed_word(2u32, false, true, 8), 2, 23, |m: Machine| (m.x[23] + 8) % two_to_64(), 8),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`indexed_meanings_can_hold`], part 2.
proof fn indexed_meanings_can_hold_2()
    ensures
        indexed_means(shape_toy(), 1, 2, false, true, 8),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`indexed_meanings_can_hold`], part 3.
proof fn indexed_meanings_can_hold_3()
    ensures
        unaligned_means(shape_toy(), 1, 2, false, 1),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// THE STACK PIECES' MEANINGS CAN HOLD (stack.rs, rest.rs `pair_post_means`).
proof fn stack_meanings_can_hold()
    ensures
        stack_means(shape_toy(), PAIR_WORD, 31, 31, 0, 32),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`stack_meanings_can_hold`], part 2.
proof fn stack_meanings_can_hold_2()
    ensures
        step_means(shape_toy(), 16),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`stack_meanings_can_hold`], part 3.
proof fn stack_meanings_can_hold_3()
    ensures
        step_up_means(shape_toy(), 16),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`stack_meanings_can_hold`], part 4.
proof fn stack_meanings_can_hold_4()
    ensures
        pair_means(shape_toy(), PAIR_WORD, 0, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`stack_meanings_can_hold`], part 5.
proof fn stack_meanings_can_hold_5()
    ensures
        pair_post_means(shape_toy(), PAIR_WORD, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(move_offset_x23(0) == 0xd280_0017u32 && movz_x23(0, 0) == 0xd280_0017u32) by (compute);
    assert(((0xd280_0017u32 >> 5u32) & 0xffff) as u64 == 0 && ((0xd280_0017u32 >> 21u32) & 3) as u64 == 0) by (compute);
    assert((0u64 << ((16 * 0u64) as u64)) as u64 == 0u64) by (compute);
}

/// THE DISPLACED AND REGISTER-ADDRESSED PIECES' MEANINGS CAN HOLD (displaced.rs, rest.rs, offset.rs).
proof fn displaced_meanings_can_hold()
    ensures
        through_x23_means(shape_toy(), WIDE_WORD, 2, 31, 0, 8),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`displaced_meanings_can_hold`], part 2.
proof fn displaced_meanings_can_hold_2()
    ensures
        displaced_stack_means(shape_toy(), WIDE_WORD, 2, 31, 0, 8, false, 0, |m: Machine| 0u64),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`displaced_meanings_can_hold`], part 3.
proof fn displaced_meanings_can_hold_3()
    ensures
        displaced_byte_means(shape_toy(), 2, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`displaced_meanings_can_hold`], part 4.
proof fn displaced_meanings_can_hold_4()
    ensures
        register_unscaled_means(shape_toy(), MOV_X23_SP, |m: Machine| m.sp, WIDE_WORD, 2, 8, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`displaced_meanings_can_hold`], part 5.
proof fn displaced_meanings_can_hold_5()
    ensures
        register_wide_means(shape_toy(), MOV_X23_SP, |m: Machine| m.sp, 1, WIDE_WORD, 2, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// THE STAND-IN PIECES' AND THE LOOK-AHEAD'S MEANINGS CAN HOLD (withheld_access.rs, copy.rs, look_ahead.rs), with the
/// base in x24 and the check in x4.
proof fn stand_in_meanings_can_hold()
    ensures
        copied_means(shape_toy(), REGISTER_WORD, 1),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

/// [`stand_in_meanings_can_hold`], part 2.
proof fn stand_in_meanings_can_hold_2()
    ensures
        register_only(shape_toy(), seq![REGISTER_WORD], seq![1int]),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

/// [`stand_in_meanings_can_hold`], part 3.
proof fn stand_in_meanings_can_hold_3()
    ensures
        around_means(shape_toy(), Seq::empty(), Seq::empty()),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

/// [`stand_in_meanings_can_hold`], part 4.
proof fn stand_in_meanings_can_hold_4()
    ensures
        byte_stand_in_means(shape_toy(), 1, 2, false, 24, 4, 0),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

/// [`stand_in_meanings_can_hold`], part 5.
proof fn stand_in_meanings_can_hold_5()
    ensures
        wide_stand_in_means(shape_toy(), 1, 2, false, 0, 24, 4, 0),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

/// [`stand_in_meanings_can_hold`], part 6.
proof fn stand_in_meanings_can_hold_6()
    ensures
        wide_stand_in_requires(shape_toy(), Seq::empty(), 1, 2, false, 0, 24, 4, 0, Seq::empty(),
            Allowed { base: 0x2_0000_0000, below: 0, frame: 0, code: 0, length: 88, displaced: false }, 0),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

} // verus!
