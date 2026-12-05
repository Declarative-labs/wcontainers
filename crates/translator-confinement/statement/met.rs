//! EVERY DESCRIPTION CAN HOLD: what a block's words do ([`meant`], [`process_meant`]) is a hypothesis of the proofs,
//! and one that no step meets would prove nothing. For each kind of block, a step that does what the Arm ARM says of
//! its words meets it for one block of that kind, each memory access Arm's model's (met_access.rs `model_access`),
//! which completes in its window and ends the run outside it, so that both ways of every access meaning are met. The
//! `b` and two-way branch blocks are met by Arm's model itself (model.rs `the_model_meets_the_branch_descriptions`)
//! and by a hand-written step ([`hand_branch_blocks_can_hold`]); every flag of a meaning (`store`, `link`, `sp`,
//! `moves`) is met both ways.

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
use super::model::{CBZ_X0, B_BACK};
use super::access_model::*;
use super::met_access::*;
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

/// The exit's words as the Arm ARM has them (`movz/movk x23` Arm's model's, move_model.rs; `br x23`); any other word ends
/// the run.
pub open spec fn exit_toy_step(m: Machine, w: u32) -> Stepped {
    let half = ((w >> 5u32) & 0xffff) as u64;
    let k = ((w >> 21u32) & 3) as u64;
    if w == BR_X23 {
        jumped(m, 23)
    } else if k < 3 && w == movz_x23(half, k) {
        super::move_model::model_move(m, w)
    } else if k < 3 && w == movk_x23(half, k) {
        super::move_model::model_move(m, w)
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
        super::move_model::lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x23(half, k)) == (Stepped {
        after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_exit_move_words(half, k);
        super::move_model::lemma_model_moves(m, half, k);
    }
}

/// The table jump's words as the Arm ARM has them (`ubfiz`, `bfxil`, `eor`, `br x23`; `ubfiz x23, x1` for the displaced
/// way, the process way's `ubfiz x23, x1, #2, #44` writing 0), and a register-only word 1 keeping every register (the
/// three words of a link); any other word ends the run.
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
    } else if w == 1 {
        next(m)
    } else {
        ended(m, Seq::empty())
    }
}

/// The byte switch's words (a register-only word 1 keeping every register; `adr x23, #12`; `add x23, x23, x2, uxtx #2`;
/// `br x23`), and its load (`ldrb w2, [x3, w1, uxtw]`, any other word) the model's.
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
        model_access(window_lo(), window_hi(), m, w)
    }
}

/// The probes through x2 of the one byte at x[3] (or the stack pointer) plus 8: the moves, the store's `add x2, x2, #0`,
/// then the probes (any other word) the model's.
pub open spec fn probes_toy_step(m: Machine, w: u32) -> Stepped {
    if w == movx_c(2, 8) {
        wrote(m, 2, wide(8) as u64)
    } else if w == add_from_c(2, 3) {
        wrote(m, 2, ((from_value(m, 3) + m.x[2]) % two_to_64()) as u64)
    } else if w == mov_c_sp(2) {
        wrote(m, 2, m.sp)
    } else if w == add_c_c(2, 0) {
        wrote(m, 2, ((m.x[2] + 0) % two_to_64()) as u64)
    } else {
        model_access(window_lo(), window_hi(), m, w)
    }
}

/// A system call, on to the next word: what no meaning allows of any word.
pub open spec fn calls(m: Machine) -> Stepped {
    Stepped { after: next(m).after, accesses: Seq::empty(), system_call: true }
}

/// The probes with no store: the store probe and its `add x2, x2, #0` make a system call, every other word as
/// [`probes_toy_step`]. Only a load probes' meaning holds of it, so each store guard (`store ==>`) carries weight.
pub open spec fn load_probes_toy_step(m: Machine, w: u32) -> Stepped {
    if w == probe_store_c(2) || w == add_c_c(2, 0) { calls(m) } else { probes_toy_step(m, w) }
}

/// The probes with no load: the load probe makes a system call, every other word as [`probes_toy_step`]. Only a store
/// probes' meaning holds of it, so each load guard (`!store ==>`) carries weight.
pub open spec fn store_probes_toy_step(m: Machine, w: u32) -> Stepped {
    if w == probe_load_c(2, 0) { calls(m) } else { probes_toy_step(m, w) }
}

/// The words before a stack access through x23 (`mov x23, sp`; `movz x23, #8`, `add x23, sp, x23`) and before an
/// access through x2 (`add x2, x2, #8`); the access (any other word) the model's.
pub open spec fn via_toy_step(m: Machine, w: u32) -> Stepped {
    if w == STACK_TO_X23 {
        wrote(m, 23, m.sp)
    } else if w == movx_c(23, 8) {
        wrote(m, 23, wide(8) as u64)
    } else if w == add_from_c(23, 31) {
        wrote(m, 23, ((m.sp + m.x[23]) % two_to_64()) as u64)
    } else if w == shift_word(2, 8) {
        wrote(m, 2, ((m.x[2] + 8) % two_to_64()) as u64)
    } else {
        model_access(window_lo(), window_hi(), m, w)
    }
}

/// The mark through x2 with the base in x3: `eor x2, x3, #2^32`, `ldrb wzr, [x2, #4095]` the model's, `udf`.
pub open spec fn mark_toy_step(m: Machine, w: u32) -> Stepped {
    if w == eor_c(2, 3) {
        wrote(m, 2, m.x[3] ^ 0x1_0000_0000u64)
    } else if w == mark_load_c(2) {
        model_access(window_lo(), window_hi(), m, w)
    } else {
        ended(m, Seq::empty())
    }
}

/// A conditional branch going either way: to `by` bytes on where x0 is zero, else on to the next word (compose.rs
/// `goes_either`, both its ways); and a `b` going `by` bytes on (meaning.rs `branches`).
pub open spec fn either_step(m: Machine, by: int) -> Stepped {
    Stepped {
        after: Machine { pc: if m.x[0] == 0 { branch_to((m.pc + by) as u64) } else { (m.pc + 4) as u64 }, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }
}

pub open spec fn to_step(m: Machine, by: int) -> Stepped {
    Stepped { after: Machine { pc: branch_to((m.pc + by) as u64), ..m }, accesses: Seq::empty(), system_call: false }
}

/// The words of those steps that must differ do.
proof fn lemma_toy_words()
    ensures
        UBFIZ_X23 != ubfiz_x23(1u32) && UBFIZ_X23 != ubfiz44(1) && ubfiz_x23(1u32) != ubfiz44(1),
        ubfiz_x23(1u32) != BFXIL_X23 && ubfiz_x23(1u32) != EOR_X23_TABLE && ubfiz_x23(1u32) != BR_X23,
        ubfiz44(1) != BFXIL_X23 && ubfiz44(1) != EOR_X23_TABLE && ubfiz44(1) != BR_X23,
        UBFIZ_X23 != 1 && ubfiz_x23(1u32) != 1 && ubfiz44(1) != 1 && BFXIL_X23 != 1 && EOR_X23_TABLE != 1 && BR_X23 != 1,
        add_x23_index(2) != ADR_X23_12 && add_x23_index(2) != BR_X23 && add_x23_index(2) != 1,
        SWITCH_BYTE != 1 && SWITCH_BYTE != ADR_X23_12 && SWITCH_BYTE != add_x23_index(2) && SWITCH_BYTE != BR_X23,
        movx_c(2, 8) != add_from_c(2, 3) && movx_c(2, 8) != mov_c_sp(2) && add_from_c(2, 3) != mov_c_sp(2),
        add_c_c(2, 0) != movx_c(2, 8) && add_c_c(2, 0) != add_from_c(2, 3) && add_c_c(2, 0) != mov_c_sp(2),
        probe_load_c(2, 0) != movx_c(2, 8) && probe_load_c(2, 0) != add_from_c(2, 3) && probe_load_c(2, 0) != mov_c_sp(2) && probe_load_c(2, 0) != add_c_c(2, 0),
        probe_store_c(2) != movx_c(2, 8) && probe_store_c(2) != add_from_c(2, 3) && probe_store_c(2) != mov_c_sp(2) && probe_store_c(2) != add_c_c(2, 0),
        STACK_TO_X23 != movx_c(23, 8) && STACK_TO_X23 != add_from_c(23, 31) && movx_c(23, 8) != add_from_c(23, 31),
        shift_word(2, 8) != STACK_TO_X23 && shift_word(2, 8) != movx_c(23, 8) && shift_word(2, 8) != add_from_c(23, 31),
        VIA_X23 != STACK_TO_X23 && VIA_X23 != movx_c(23, 8) && VIA_X23 != add_from_c(23, 31) && VIA_X23 != shift_word(2, 8),
        SHIFT_X2 != STACK_TO_X23 && SHIFT_X2 != movx_c(23, 8) && SHIFT_X2 != add_from_c(23, 31) && SHIFT_X2 != shift_word(2, 8),
        eor_c(2, 3) != mark_load_c(2) && eor_c(2, 3) != UDF && mark_load_c(2) != UDF,
        PROBE_SP != 1,
{
    assert(UBFIZ_X23 != ubfiz_x23(1u32) && UBFIZ_X23 != ubfiz44(1) && ubfiz_x23(1u32) != ubfiz44(1)) by (compute);
    assert(ubfiz_x23(1u32) != BFXIL_X23 && ubfiz_x23(1u32) != EOR_X23_TABLE && ubfiz_x23(1u32) != BR_X23) by (compute);
    assert(ubfiz44(1) != BFXIL_X23 && ubfiz44(1) != EOR_X23_TABLE && ubfiz44(1) != BR_X23) by (compute);
    assert(UBFIZ_X23 != 1 && ubfiz_x23(1u32) != 1 && ubfiz44(1) != 1 && BFXIL_X23 != 1 && EOR_X23_TABLE != 1 && BR_X23 != 1) by (compute);
    assert(add_x23_index(2) != ADR_X23_12 && add_x23_index(2) != BR_X23 && add_x23_index(2) != 1) by (compute);
    assert(SWITCH_BYTE != 1 && SWITCH_BYTE != ADR_X23_12 && SWITCH_BYTE != add_x23_index(2) && SWITCH_BYTE != BR_X23) by (compute);
    assert(movx_c(2, 8) != add_from_c(2, 3) && movx_c(2, 8) != mov_c_sp(2) && add_from_c(2, 3) != mov_c_sp(2)) by (compute);
    assert(add_c_c(2, 0) != movx_c(2, 8) && add_c_c(2, 0) != add_from_c(2, 3) && add_c_c(2, 0) != mov_c_sp(2)) by (compute);
    assert(probe_load_c(2, 0) != movx_c(2, 8) && probe_load_c(2, 0) != add_from_c(2, 3) && probe_load_c(2, 0) != mov_c_sp(2) && probe_load_c(2, 0) != add_c_c(2, 0)) by (compute);
    assert(probe_store_c(2) != movx_c(2, 8) && probe_store_c(2) != add_from_c(2, 3) && probe_store_c(2) != mov_c_sp(2) && probe_store_c(2) != add_c_c(2, 0)) by (compute);
    assert(STACK_TO_X23 != movx_c(23, 8) && STACK_TO_X23 != add_from_c(23, 31) && movx_c(23, 8) != add_from_c(23, 31)) by (compute);
    assert(shift_word(2, 8) != STACK_TO_X23 && shift_word(2, 8) != movx_c(23, 8) && shift_word(2, 8) != add_from_c(23, 31)) by (compute);
    assert(VIA_X23 != STACK_TO_X23 && VIA_X23 != movx_c(23, 8) && VIA_X23 != add_from_c(23, 31) && VIA_X23 != shift_word(2, 8)) by (compute);
    assert(SHIFT_X2 != STACK_TO_X23 && SHIFT_X2 != movx_c(23, 8) && SHIFT_X2 != add_from_c(23, 31) && SHIFT_X2 != shift_word(2, 8)) by (compute);
    assert(eor_c(2, 3) != mark_load_c(2) && eor_c(2, 3) != UDF && mark_load_c(2) != UDF) by (compute);
    assert(PROBE_SP != 1) by (compute);
}

/// THE SIMPLE BLOCKS' MEANINGS CAN HOLD: a register-only word (one moving the stack pointer too), a cut, an access
/// through a register or by its own addressing, a frame move and a frame access, a stop, the stack pointer set by a cut
/// or a move, a stack access (one moving the stack pointer). Each access is Arm's model's in the window of `a`, so it
/// completes there and ends the run outside it.
proof fn simple_blocks_can_hold(a: Allowed)
    requires
        0 <= a.base,
        a.base + WINDOW_BYTES <= 0x1_0000_0000_0000,
    ensures
        meant(|m: Machine, w: u32| next(m), seq![0u32], a, Desc::Register { j: 0, rd: 31, sp: false, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| Stepped { after: Machine { sp: ((m.sp + 16) % two_to_64()) as u64, pc: (m.pc + 4) as u64, ended: false, ..m }, accesses: Seq::empty(), system_call: false },
            seq![0u32], a, Desc::Register { j: 0, rd: 31, sp: true, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| wrote(m, 2, ((m.x[3] + low_of(m, 1)) % two_to_64()) as u64), seq![0u32], a,
            Desc::Cut { j: 0, n: 1, c: 2, bb: 3 }),
        meant(the_models_access(a.base, a.base + WINDOW_BYTES), seq![THROUGH], a,
            Desc::Through { j: 0, rt: 1, rt2: 31, back: false, off: 8, bytes: 8, bb: 3, cut: 2 }),
        meant(the_models_access(a.base, a.base + WINDOW_BYTES), seq![OWN], a,
            Desc::Own { j: 0, n: 1, rt: 4, rt2: 31, bytes: 4, bb: 3 }),
        meant(|m: Machine, w: u32| wrote(m, 1, m.x[2]), seq![0u32], a,
            Desc::Frame { j: 0, f: FrameAccess { word: 0, rt: 1, off: 2, moves: true }, bb: 0, bb2: 0, cut: 0 }),
        meant(the_models_access(a.base, a.base + WINDOW_BYTES), seq![FRAME_16], a,
            Desc::Frame { j: 0, f: FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false }, bb: 0, bb2: 0, cut: 0 }),
        meant(|m: Machine, w: u32| ended(m, Seq::empty()), seq![0u32], a, Desc::Stop { j: 0 }),
        meant(|m: Machine, w: u32| sp_set(m, ((m.x[3] + (m.x[1] & 0xffff_ffffu64)) % two_to_64()) as u64), seq![0u32], a,
            Desc::StackCut { j: 0, n: 1, bb: 3, cut: 0 }),
        meant(|m: Machine, w: u32| sp_set(m, m.x[2]), seq![0u32], a, Desc::StackMove { j: 0, bb: 0, cut: 2 }),
        meant(the_models_access(a.base, a.base + WINDOW_BYTES), seq![STACK_8], a,
            Desc::StackAccess { j: 0, rt: 1, rt2: 31, off: 8, moves: 0, bytes: 8, bb: 0 }),
        meant(the_models_access(a.base, a.base + WINDOW_BYTES), seq![STACK_POST], a,
            Desc::StackAccess { j: 0, rt: 1, rt2: 31, off: 0, moves: 16, bytes: 8, bb: 0 }),
        meant(|m: Machine, w: u32| if w == 1 { sp_set(m, ((m.sp + 16) % two_to_64()) as u64) } else { model_access(a.base, a.base + WINDOW_BYTES, m, w) },
            seq![1u32, PROBE_SP], a, Desc::StackStep { j: 0, k: 16, off: 0, bb: 0, cut: 0 }),
{
    lemma_access_words();
    lemma_toy_words();
    let lo = a.base;
    let hi = a.base + WINDOW_BYTES;
    lemma_model_through(lo, hi);
    lemma_model_own(lo, hi);
    lemma_model_frame_16(lo, hi);
    lemma_model_stack_8(lo, hi);
    lemma_model_stack_post(lo, hi);
    lemma_model_probe_sp(lo, hi);
    assert(seq![1u32, PROBE_SP][1] == PROBE_SP && seq![1u32, PROBE_SP][0] == 1u32);
    assert(seq![THROUGH][0] == THROUGH && seq![OWN][0] == OWN && seq![FRAME_16][0] == FRAME_16);
    assert(seq![STACK_8][0] == STACK_8 && seq![STACK_POST][0] == STACK_POST);
}

/// THE MARK, THE PROBES (loads and stores) AND THE ACCESSES AFTER A MOVE CAN HOLD, each access the model's.
proof fn moved_blocks_can_hold(a: Allowed)
    ensures
        meant(|m: Machine, w: u32| mark_toy_step(m, w), seq![0u32], a, Desc::Mark { j: 0, bb: 3, c: 2 }),
        meant(|m: Machine, w: u32| probes_toy_step(m, w), seq![0u32], a,
            Desc::Probes { j: 0, c: 2, from: 3, off: 8, bytes: 1, store: false, bb: 4 }),
        meant(|m: Machine, w: u32| probes_toy_step(m, w), seq![0u32], a,
            Desc::Probes { j: 0, c: 2, from: 3, off: 8, bytes: 1, store: true, bb: 4 }),
        meant(|m: Machine, w: u32| probes_toy_step(m, w), seq![0u32], a,
            Desc::StackProbes { j: 0, c: 2, bytes: 1, store: false, bb: 4 }),
        meant(|m: Machine, w: u32| probes_toy_step(m, w), seq![0u32], a,
            Desc::StackProbes { j: 0, c: 2, bytes: 1, store: true, bb: 4 }),
        meant(|m: Machine, w: u32| load_probes_toy_step(m, w), seq![0u32], a,
            Desc::Probes { j: 0, c: 2, from: 3, off: 8, bytes: 1, store: false, bb: 4 }),
        meant(|m: Machine, w: u32| store_probes_toy_step(m, w), seq![0u32], a,
            Desc::Probes { j: 0, c: 2, from: 3, off: 8, bytes: 1, store: true, bb: 4 }),
        meant(|m: Machine, w: u32| load_probes_toy_step(m, w), seq![0u32], a,
            Desc::StackProbes { j: 0, c: 2, bytes: 1, store: false, bb: 4 }),
        meant(|m: Machine, w: u32| store_probes_toy_step(m, w), seq![0u32], a,
            Desc::StackProbes { j: 0, c: 2, bytes: 1, store: true, bb: 4 }),
        meant(|m: Machine, w: u32| via_toy_step(m, w), seq![STACK_TO_X23, VIA_X23], a,
            Desc::StackVia { j: 0, rt: 1, rt2: 31, bytes: 8, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| via_toy_step(m, w), seq![0u32, 0u32, VIA_X23], a,
            Desc::StackAt { j: 0, off: 8, rt: 1, rt2: 31, bytes: 8, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| via_toy_step(m, w), seq![shift_word(2, 8), SHIFT_X2], a,
            Desc::ShiftThrough { j: 0, k: 8, rt: 1, rt2: 31, bytes: 8, bb: 0, cut: 2 }),
{
    lemma_access_words();
    lemma_toy_words();
    lemma_model_mark_load_2(window_lo(), window_hi());
    lemma_model_probe_load_2_0(window_lo(), window_hi());
    lemma_model_probe_store_2(window_lo(), window_hi());
    assert(probe_store_c(2) != movx_c(2, 8) && probe_store_c(2) != add_from_c(2, 3) && probe_store_c(2) != mov_c_sp(2)
        && probe_store_c(2) != probe_load_c(2, 0)) by (compute);
    assert(add_c_c(2, 0) != movx_c(2, 8) && add_c_c(2, 0) != add_from_c(2, 3) && add_c_c(2, 0) != mov_c_sp(2)
        && add_c_c(2, 0) != probe_load_c(2, 0)) by (compute);
    assert(probe_load_c(2, 0) != movx_c(2, 8) && probe_load_c(2, 0) != add_from_c(2, 3) && probe_load_c(2, 0) != mov_c_sp(2))
        by (compute);
    lemma_model_via_x23(window_lo(), window_hi());
    lemma_model_shift_x2(window_lo(), window_hi());
    assert(seq![STACK_TO_X23, VIA_X23][1] == VIA_X23);
    assert(seq![0u32, 0u32, VIA_X23][2] == VIA_X23);
    assert(seq![shift_word(2, 8), SHIFT_X2][1] == SHIFT_X2);
}

/// THE EXIT, THE FLOOR CALLS, THE TABLE JUMPS (with and without a link) AND THE BYTE SWITCH CAN HOLD.
proof fn jumping_blocks_can_hold(a: Allowed)
    ensures
        meant(|m: Machine, w: u32| exit_toy_step(m, w), seq![0u32], a, Desc::Exit { j: 0, guest: 0 }),
        meant(floor_toy(), seq![0u32], a, Desc::Call { j: 0, code: 0 }),
        meant(floor_toy(), seq![0u32], a, Desc::Resume { j: 0, code: 3, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32], a, Desc::TableJump { j: 0, link: false }),
        meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32, 0u32, 0u32, 1u32, 1u32, 1u32], a, Desc::TableJump { j: 0, link: true }),
        meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32], a, Desc::DisplacedTableJump { j: 0, n: 1, link: false }),
        meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32, 0u32, 0u32, 1u32, 1u32, 1u32], a,
            Desc::DisplacedTableJump { j: 0, n: 1, link: true }),
        meant(|m: Machine, w: u32| switch_toy_step(m, w), seq![SWITCH_BYTE, 1u32], a, Desc::ByteSwitch { j: 0, n: 1, t: 2, k: 1, bb: 3 }),
{
    lemma_access_words();
    lemma_toy_words();
    exit_meaning_can_hold();
    floor_and_resume_meanings_can_hold();
    lemma_model_switch_byte(window_lo(), window_hi());
    assert(seq![SWITCH_BYTE, 1u32][1] == 1u32 && seq![SWITCH_BYTE, 1u32][0] == SWITCH_BYTE);
    let six = seq![0u32, 0u32, 0u32, 1u32, 1u32, 1u32];
    assert(six[3] == 1u32 && six[4] == 1u32 && six[5] == 1u32);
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
        process_meant(|m: Machine, w: u32| table_toy_step(m, w), seq![0u32, 0u32, 0u32, 1u32, 1u32, 1u32], ProcessDesc::Jump { j: 0, n: 1, link: true }),
        process_meant(|m: Machine, w: u32| switch_toy_step(m, w), seq![SWITCH_BYTE, 1u32], ProcessDesc::Switch { j: 0, t: 2, k: 1 }),
        process_meant(|m: Machine, w: u32| either_step(m, 8), seq![CBZ_X0], ProcessDesc::Either { j: 0, by: 8 }),
        process_meant(|m: Machine, w: u32| to_step(m, -4), seq![B_BACK], ProcessDesc::Branch { j: 0, by: -4 }),
{
    lemma_access_words();
    lemma_toy_words();
    exit_meaning_can_hold();
    process_floor_and_resume_meanings_can_hold();
    lemma_model_switch_byte(window_lo(), window_hi());
    assert(seq![SWITCH_BYTE, 1u32][1] == 1u32 && seq![SWITCH_BYTE, 1u32][0] == SWITCH_BYTE);
    let six = seq![0u32, 0u32, 0u32, 1u32, 1u32, 1u32];
    assert(six[3] == 1u32 && six[4] == 1u32 && six[5] == 1u32);
    assert(seq![CBZ_X0][0] == CBZ_X0 && seq![B_BACK][0] == B_BACK);
}

/// THE HAND-WRITTEN BRANCH DISJUNCTS OF A BLOCK CAN HOLD: a block of a branch going either way meets `goes_either` (not
/// the model's binding), one of a `b` meets `branches`.
proof fn hand_branch_blocks_can_hold(a: Allowed)
    ensures
        meant(|m: Machine, w: u32| either_step(m, 8), seq![CBZ_X0], a, Desc::Either { j: 0, by: 8, bb: 0, cut: 0 }),
        meant(|m: Machine, w: u32| to_step(m, -4), seq![B_BACK], a, Desc::Branch { j: 0, by: -4, bb: 0, cut: 0 }),
{
    assert(seq![CBZ_X0][0] == CBZ_X0 && seq![B_BACK][0] == B_BACK);
}

/// THE PER-SHAPE MEANINGS CAN HOLD: one step does what the Arm ARM says of every word the per-shape pieces' meanings
/// name (access.rs, branch.rs, indexed.rs, stack.rs, rest.rs, offset.rs, displaced.rs, withheld_access.rs,
/// look_ahead.rs), at the parameters below; at each memory access it is Arm's model (met_access.rs `model_access`),
/// which completes the access in its window and ends the run outside it. That one step meets them all also shows they
/// agree wherever two name the same word.
///
/// The moves of the exit and of a floor call (`movz/movk x23` and `x30`, any half and shift), Arm's model's
/// (move_model.rs); any other word ends the run.
pub open spec fn move_toy_step(m: Machine, w: u32) -> Stepped {
    let half = ((w >> 5u32) & 0xffff) as u64;
    let k = ((w >> 21u32) & 3) as u64;
    if k < 3 && w == movz_x23(half, k) {
        super::move_model::model_move(m, w)
    } else if k < 3 && w == movk_x23(half, k) {
        super::move_model::model_move(m, w)
    } else if k < 3 && w == movz_x30(half, k) {
        super::move_model::model_move(m, w)
    } else if k < 3 && w == movk_x30(half, k) {
        super::move_model::model_move(m, w)
    } else {
        ended(m, Seq::empty())
    }
}

/// The other words, by value (the names in the comments; [`lemma_shape_words`] gives each name's value). `QUAD_PAIR`
/// is `stp q0, q1, [sp]` (a 32-byte stack access at the stack pointer), `REGISTER_WORD` `add x1, x1, x2`.
pub open spec fn shape_toy_step(m: Machine, w: u32) -> Stepped {
    if w == 0xd360dc2f {
        // check_word(1u32)
        wrote(m, 15, (m.x[1] >> 32u64) & 0xff_ffffu64)
    } else if w == 0xd360deef {
        // check_word(23u32)
        wrote(m, 15, (m.x[23] >> 32u64) & 0xff_ffffu64)
    } else if w == 0x38614b02 {
        // cut_byte(1u32, 2u32, false)
        model_access(window_lo(), window_hi(), m, 0x38614b02u32)
    } else if w == 0x38774b02 {
        // cut_byte(23u32, 2u32, false)
        model_access(window_lo(), window_hi(), m, 0x38774b02u32)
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
        model_access(window_lo(), window_hi(), m, 0xf94002e2u32)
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
        model_access(window_lo(), window_hi(), m, 0xf8408ee2u32)
    } else if w == 0xf8401ee2 {
        // indexed_word(2u32, false, true, 1)
        model_access(window_lo(), window_hi(), m, 0xf8401ee2u32)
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
        model_access(window_lo(), window_hi(), m, 0x39401dffu32)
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
        model_access(window_lo(), window_hi(), m, 0x397ffc9fu32)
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
        model_access(window_lo(), window_hi(), m, 0x3940009fu32)
    } else if w == 0x39401c9f {
        // probe_load_c(4, 7)
        model_access(window_lo(), window_hi(), m, 0x39401c9fu32)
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
        model_access(window_lo(), window_hi(), m, 0x397ffdffu32)
    } else if w == 0xd280000f {
        // MOVZ_X15_0
        wrote(m, 15, 0u64)
    } else if w == 0x910003f7 {
        // MOV_X23_SP
        wrote(m, 23, m.sp)
    } else if w == 0x394001ff {
        // PROBE_LOAD_FIRST
        model_access(window_lo(), window_hi(), m, 0x394001ffu32)
    } else if w == 0x394002ff {
        // PROBE_LOAD_X23
        model_access(window_lo(), window_hi(), m, 0x394002ffu32)
    } else if w == 0x39407eff {
        // PROBE_LOAD_X23_31
        model_access(window_lo(), window_hi(), m, 0x39407effu32)
    } else if w == 0xb94003ff {
        // PROBE_SP
        model_access(window_lo(), window_hi(), m, 0xb94003ffu32)
    } else if w == 0xb85fc3ff {
        // PROBE_SP_BELOW
        model_access(window_lo(), window_hi(), m, 0xb85fc3ffu32)
    } else if w == 0xf9002f9e {
        // STR_X30_FRAME
        model_access(window_lo(), window_hi(), m, 0xf9002f9eu32)
    } else if w == 0xd37eaef7 {
        // UBFIZ_X23
        wrote(m, 23, (m.x[23] & 0xfff_ffff_ffffu64) << 2u64)
    } else if w == 0xad0007e0 {
        // QUAD_PAIR
        model_access(window_lo(), window_hi(), m, 0xad0007e0u32)
    } else if w == 0x38214b02 {
        // cut_byte(1u32, 2u32, true)
        model_access(window_lo(), window_hi(), m, 0x38214b02u32)
    } else if w == 0x38374b02 {
        // cut_byte(23u32, 2u32, true)
        model_access(window_lo(), window_hi(), m, 0x38374b02u32)
    } else if w == 0xf90002e2 {
        // wide_word(2u32, true)
        model_access(window_lo(), window_hi(), m, 0xf90002e2u32)
    } else if w == 0xf8008ee2 {
        // indexed_word(2u32, true, true, 8)
        model_access(window_lo(), window_hi(), m, 0xf8008ee2u32)
    } else if w == 0xf8001ee2 {
        // indexed_word(2u32, true, true, 1)
        model_access(window_lo(), window_hi(), m, 0xf8001ee2u32)
    } else if w == 0x383f01ff {
        // PROBE_STORE
        model_access(window_lo(), window_hi(), m, 0x383f01ffu32)
    } else if w == 0x383f02ff {
        // PROBE_STORE_X23
        model_access(window_lo(), window_hi(), m, 0x383f02ffu32)
    } else if w == 0x383f009f {
        // probe_store_c(4)
        model_access(window_lo(), window_hi(), m, 0x383f009fu32)
    } else if w == 0x91001def {
        // ADD_X15_X15_7
        wrote(m, 15, ((m.x[15] + 7) % two_to_64()) as u64)
    } else if w == 0x91007ef7 {
        // ADD_X23_31
        wrote(m, 23, ((m.x[23] + 31) % two_to_64()) as u64)
    } else if w == 0x91001c84 {
        // add_c_c(4, 7)
        wrote(m, 4, ((m.x[4] + 7) % two_to_64()) as u64)
    } else if w == 0x17ffffef {
        // B_BACK_68
        Stepped { after: Machine { pc: branch_to((m.pc + -68) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17ffffed {
        // B_BACK_76
        Stepped { after: Machine { pc: branch_to((m.pc + -76) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x17fffff1 {
        // B_BACK_60
        Stepped { after: Machine { pc: branch_to((m.pc + -60) as u64), ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xf9400b81 {
        // =FRAME_16
        model_access(window_lo(), window_hi(), m, 0xf9400b81u32)
    } else if w == 0xb5000197 {
        // cbnz_x23(48)
        Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 48) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0x910001ff {
        // MOV_SP_X15
        Stepped { after: Machine { sp: m.x[15], pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if w == 0xd10043ef {
        // =SUB_X15_SP_16
        wrote(m, 15, ((m.sp - 16) % 0x1_0000_0000_0000_0000int) as u64)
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
        cut_byte(1u32, 2u32, true) == 0x38214b02u32,
        cut_byte(23u32, 2u32, true) == 0x38374b02u32,
        wide_word(2u32, true) == 0xf90002e2u32,
        indexed_word(2u32, true, true, 8) == 0xf8008ee2u32,
        indexed_word(2u32, true, true, 1) == 0xf8001ee2u32,
        PROBE_STORE == 0x383f01ffu32,
        PROBE_STORE_X23 == 0x383f02ffu32,
        probe_store_c(4) == 0x383f009fu32,
        ADD_X15_X15_7 == 0x91001defu32,
        ADD_X23_31 == 0x91007ef7u32,
        add_c_c(4, 7) == 0x91001c84u32,
        B_BACK_68 == 0x17ffffefu32,
        B_BACK_76 == 0x17ffffedu32,
        B_BACK_60 == 0x17fffff1u32,
        cbnz_x23(48) == 0xb5000197u32,
        MOV_SP_X15 == 0x910001ffu32,
        WIDE_WORD == 0xf94002e2u32,
        add_cut_by(1u32, 24) == 0x8b214317u32,
        add_x15_x23(7) == 0x91001eefu32,
        and_x15_page(8) == 0x927d21efu32,
        b_back(44) == 0x17fffff5u32,
        b_back(64) == 0x17fffff0u32,
        b_back(68) == 0x17ffffefu32,
        cut_byte_by(1u32, 2u32, false, 24) == 0x38614b02u32,
        cut_byte_by(1u32, 2u32, true, 24) == 0x38214b02u32,
        probe_x15_at(7) == 0x39401dffu32,
        wide_at(2u32, false, 0) == 0xf94002e2u32,
        wide_at(2u32, true, 0) == 0xf90002e2u32,
        add_x15_x15(7) == 0x91001defu32,
        cbnz_x15(40) == 0xb500014fu32,
{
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
    assert(cut_byte(1u32, 2u32, true) == 0x38214b02u32) by (compute);
    assert(cut_byte(23u32, 2u32, true) == 0x38374b02u32) by (compute);
    assert(wide_word(2u32, true) == 0xf90002e2u32) by (compute);
    assert(indexed_word(2u32, true, true, 8) == 0xf8008ee2u32) by (compute);
    assert(indexed_word(2u32, true, true, 1) == 0xf8001ee2u32) by (compute);
    assert(PROBE_STORE == 0x383f01ffu32) by (compute);
    assert(PROBE_STORE_X23 == 0x383f02ffu32) by (compute);
    assert(probe_store_c(4) == 0x383f009fu32) by (compute);
    assert(ADD_X15_X15_7 == 0x91001defu32) by (compute);
    assert(ADD_X23_31 == 0x91007ef7u32) by (compute);
    assert(add_c_c(4, 7) == 0x91001c84u32) by (compute);
    assert(B_BACK_68 == 0x17ffffefu32) by (compute);
    assert(B_BACK_76 == 0x17ffffedu32) by (compute);
    assert(B_BACK_60 == 0x17fffff1u32) by (compute);
    assert(cbnz_x23(48) == 0xb5000197u32) by (compute);
    assert(MOV_SP_X15 == 0x910001ffu32) by (compute);
    assert(WIDE_WORD == 0xf94002e2u32) by (compute);
    assert(add_cut_by(1u32, 24) == 0x8b214317u32) by (compute);
    assert(add_x15_x23(7) == 0x91001eefu32) by (compute);
    assert(and_x15_page(8) == 0x927d21efu32) by (compute);
    assert(b_back(44) == 0x17fffff5u32) by (compute);
    assert(b_back(64) == 0x17fffff0u32) by (compute);
    assert(b_back(68) == 0x17ffffefu32) by (compute);
    assert(cut_byte_by(1u32, 2u32, false, 24) == 0x38614b02u32) by (compute);
    assert(cut_byte_by(1u32, 2u32, true, 24) == 0x38214b02u32) by (compute);
    assert(probe_x15_at(7) == 0x39401dffu32) by (compute);
    assert(wide_at(2u32, false, 0) == 0xf94002e2u32) by (compute);
    assert(wide_at(2u32, true, 0) == 0xf90002e2u32) by (compute);
    assert(add_x15_x15(7) == 0x91001defu32) by (compute);
    assert(cbnz_x15(40) == 0xb500014fu32) by (compute);
}

proof fn lemma_moves_are_none_of_the_words(half: u64, k: u64)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        movz_x23(half, k) != 0xd360dc2fu32 && movz_x23(half, k) != 0xd360deefu32 && movz_x23(half, k) != 0x38614b02u32 && movz_x23(half, k) != 0x38774b02u32 && movz_x23(half, k) != 0x8b214317u32 && movz_x23(half, k) != 0x8b374317u32 && movz_x23(half, k) != 0x9240082fu32 && movz_x23(half, k) != 0xf94002e2u32 && movz_x23(half, k) != 0xd360dc37u32 && movz_x23(half, k) != 0x9100202fu32 && movz_x23(half, k) != 0x9100042fu32 && movz_x23(half, k) != 0xf8408ee2u32 && movz_x23(half, k) != 0xf8401ee2u32 && movz_x23(half, k) != 0xaa0f03e1u32 && movz_x23(half, k) != 0x91003eefu32 && movz_x23(half, k) != 0x910022efu32 && movz_x23(half, k) != 0xd280010fu32 && movz_x23(half, k) != 0xd280002fu32 && movz_x23(half, k) != 0x91007ff7u32 && movz_x23(half, k) != 0xb5000157u32 && movz_x23(half, k) != 0xb5000137u32 && movz_x23(half, k) != 0xb500010fu32 && movz_x23(half, k) != 0xb50000efu32 && movz_x23(half, k) != 0x91001eefu32 && movz_x23(half, k) != 0x927d21efu32 && movz_x23(half, k) != 0x39401dffu32 && movz_x23(half, k) != 0xd10043ffu32 && movz_x23(half, k) != 0x910043ffu32 && movz_x23(half, k) != 0xd360dc24u32 && movz_x23(half, k) != 0xb50000c4u32 && movz_x23(half, k) != 0xb5000124u32 && movz_x23(half, k) != 0x92400824u32 && movz_x23(half, k) != 0xd2600304u32 && movz_x23(half, k) != 0x397ffc9fu32 && movz_x23(half, k) != 0x91001ee4u32 && movz_x23(half, k) != 0x927d2084u32 && movz_x23(half, k) != 0xb4000044u32 && movz_x23(half, k) != 0xd2800004u32 && movz_x23(half, k) != 0x8b2462e4u32 && movz_x23(half, k) != 0x3940009fu32 && movz_x23(half, k) != 0x39401c9fu32 && movz_x23(half, k) != 0xd37e7c37u32 && movz_x23(half, k) != 0x8b2f62efu32 && movz_x23(half, k) != 0x8b3763f7u32 && movz_x23(half, k) != 0x92400ef7u32 && movz_x23(half, k) != 0x927b1af7u32 && movz_x23(half, k) != 0xb3420ef7u32 && movz_x23(half, k) != 0xd42000a0u32 && movz_x23(half, k) != 0xd61f02e0u32 && movz_x23(half, k) != 0x14000004u32 && movz_x23(half, k) != 0x14000001u32 && movz_x23(half, k) != 0x17fffff5u32 && movz_x23(half, k) != 0x17fffff4u32 && movz_x23(half, k) != 0x17fffff3u32 && movz_x23(half, k) != 0x17fffff2u32 && movz_x23(half, k) != 0x17fffff0u32 && movz_x23(half, k) != 0x17ffffeeu32 && movz_x23(half, k) != 0xb50000cfu32 && movz_x23(half, k) != 0xb500012fu32 && movz_x23(half, k) != 0xb500014fu32 && movz_x23(half, k) != 0xb500016fu32 && movz_x23(half, k) != 0xb500018fu32 && movz_x23(half, k) != 0xb50000b7u32 && movz_x23(half, k) != 0xb50000d7u32 && movz_x23(half, k) != 0xb400012fu32 && movz_x23(half, k) != 0xb400016fu32 && movz_x23(half, k) != 0xb400004fu32 && movz_x23(half, k) != 0xb40000d7u32 && movz_x23(half, k) != 0xb4000057u32 && movz_x23(half, k) != 0x91000652u32 && movz_x23(half, k) != 0xd260030fu32 && movz_x23(half, k) != 0xd25202f7u32 && movz_x23(half, k) != 0x397ffdffu32 && movz_x23(half, k) != 0xd280000fu32 && movz_x23(half, k) != 0x910003f7u32 && movz_x23(half, k) != 0x394001ffu32 && movz_x23(half, k) != 0x394002ffu32 && movz_x23(half, k) != 0x39407effu32 && movz_x23(half, k) != 0xb94003ffu32 && movz_x23(half, k) != 0xb85fc3ffu32 && movz_x23(half, k) != 0xf9002f9eu32 && movz_x23(half, k) != 0xd37eaef7u32 && movz_x23(half, k) != 0xad0007e0u32 && movz_x23(half, k) != 0x38214b02u32 && movz_x23(half, k) != 0x38374b02u32 && movz_x23(half, k) != 0xf90002e2u32 && movz_x23(half, k) != 0xf8008ee2u32 && movz_x23(half, k) != 0xf8001ee2u32 && movz_x23(half, k) != 0x383f01ffu32 && movz_x23(half, k) != 0x383f02ffu32 && movz_x23(half, k) != 0x383f009fu32 && movz_x23(half, k) != 0x91001defu32 && movz_x23(half, k) != 0x91007ef7u32 && movz_x23(half, k) != 0x91001c84u32 && movz_x23(half, k) != 0x17ffffefu32 && movz_x23(half, k) != 0x17ffffedu32 && movz_x23(half, k) != 0x17fffff1u32 && movz_x23(half, k) != 0xf9400b81u32 && movz_x23(half, k) != 0xb5000197u32 && movz_x23(half, k) != 0x910001ffu32 && movz_x23(half, k) != 0xd10043efu32 && movz_x23(half, k) != 0x8b020021u32 && movz_x23(half, k) != 0x00000000u32 && movz_x23(half, k) != 0xd63f03c0u32,
        movk_x23(half, k) != 0xd360dc2fu32 && movk_x23(half, k) != 0xd360deefu32 && movk_x23(half, k) != 0x38614b02u32 && movk_x23(half, k) != 0x38774b02u32 && movk_x23(half, k) != 0x8b214317u32 && movk_x23(half, k) != 0x8b374317u32 && movk_x23(half, k) != 0x9240082fu32 && movk_x23(half, k) != 0xf94002e2u32 && movk_x23(half, k) != 0xd360dc37u32 && movk_x23(half, k) != 0x9100202fu32 && movk_x23(half, k) != 0x9100042fu32 && movk_x23(half, k) != 0xf8408ee2u32 && movk_x23(half, k) != 0xf8401ee2u32 && movk_x23(half, k) != 0xaa0f03e1u32 && movk_x23(half, k) != 0x91003eefu32 && movk_x23(half, k) != 0x910022efu32 && movk_x23(half, k) != 0xd280010fu32 && movk_x23(half, k) != 0xd280002fu32 && movk_x23(half, k) != 0x91007ff7u32 && movk_x23(half, k) != 0xb5000157u32 && movk_x23(half, k) != 0xb5000137u32 && movk_x23(half, k) != 0xb500010fu32 && movk_x23(half, k) != 0xb50000efu32 && movk_x23(half, k) != 0x91001eefu32 && movk_x23(half, k) != 0x927d21efu32 && movk_x23(half, k) != 0x39401dffu32 && movk_x23(half, k) != 0xd10043ffu32 && movk_x23(half, k) != 0x910043ffu32 && movk_x23(half, k) != 0xd360dc24u32 && movk_x23(half, k) != 0xb50000c4u32 && movk_x23(half, k) != 0xb5000124u32 && movk_x23(half, k) != 0x92400824u32 && movk_x23(half, k) != 0xd2600304u32 && movk_x23(half, k) != 0x397ffc9fu32 && movk_x23(half, k) != 0x91001ee4u32 && movk_x23(half, k) != 0x927d2084u32 && movk_x23(half, k) != 0xb4000044u32 && movk_x23(half, k) != 0xd2800004u32 && movk_x23(half, k) != 0x8b2462e4u32 && movk_x23(half, k) != 0x3940009fu32 && movk_x23(half, k) != 0x39401c9fu32 && movk_x23(half, k) != 0xd37e7c37u32 && movk_x23(half, k) != 0x8b2f62efu32 && movk_x23(half, k) != 0x8b3763f7u32 && movk_x23(half, k) != 0x92400ef7u32 && movk_x23(half, k) != 0x927b1af7u32 && movk_x23(half, k) != 0xb3420ef7u32 && movk_x23(half, k) != 0xd42000a0u32 && movk_x23(half, k) != 0xd61f02e0u32 && movk_x23(half, k) != 0x14000004u32 && movk_x23(half, k) != 0x14000001u32 && movk_x23(half, k) != 0x17fffff5u32 && movk_x23(half, k) != 0x17fffff4u32 && movk_x23(half, k) != 0x17fffff3u32 && movk_x23(half, k) != 0x17fffff2u32 && movk_x23(half, k) != 0x17fffff0u32 && movk_x23(half, k) != 0x17ffffeeu32 && movk_x23(half, k) != 0xb50000cfu32 && movk_x23(half, k) != 0xb500012fu32 && movk_x23(half, k) != 0xb500014fu32 && movk_x23(half, k) != 0xb500016fu32 && movk_x23(half, k) != 0xb500018fu32 && movk_x23(half, k) != 0xb50000b7u32 && movk_x23(half, k) != 0xb50000d7u32 && movk_x23(half, k) != 0xb400012fu32 && movk_x23(half, k) != 0xb400016fu32 && movk_x23(half, k) != 0xb400004fu32 && movk_x23(half, k) != 0xb40000d7u32 && movk_x23(half, k) != 0xb4000057u32 && movk_x23(half, k) != 0x91000652u32 && movk_x23(half, k) != 0xd260030fu32 && movk_x23(half, k) != 0xd25202f7u32 && movk_x23(half, k) != 0x397ffdffu32 && movk_x23(half, k) != 0xd280000fu32 && movk_x23(half, k) != 0x910003f7u32 && movk_x23(half, k) != 0x394001ffu32 && movk_x23(half, k) != 0x394002ffu32 && movk_x23(half, k) != 0x39407effu32 && movk_x23(half, k) != 0xb94003ffu32 && movk_x23(half, k) != 0xb85fc3ffu32 && movk_x23(half, k) != 0xf9002f9eu32 && movk_x23(half, k) != 0xd37eaef7u32 && movk_x23(half, k) != 0xad0007e0u32 && movk_x23(half, k) != 0x38214b02u32 && movk_x23(half, k) != 0x38374b02u32 && movk_x23(half, k) != 0xf90002e2u32 && movk_x23(half, k) != 0xf8008ee2u32 && movk_x23(half, k) != 0xf8001ee2u32 && movk_x23(half, k) != 0x383f01ffu32 && movk_x23(half, k) != 0x383f02ffu32 && movk_x23(half, k) != 0x383f009fu32 && movk_x23(half, k) != 0x91001defu32 && movk_x23(half, k) != 0x91007ef7u32 && movk_x23(half, k) != 0x91001c84u32 && movk_x23(half, k) != 0x17ffffefu32 && movk_x23(half, k) != 0x17ffffedu32 && movk_x23(half, k) != 0x17fffff1u32 && movk_x23(half, k) != 0xf9400b81u32 && movk_x23(half, k) != 0xb5000197u32 && movk_x23(half, k) != 0x910001ffu32 && movk_x23(half, k) != 0xd10043efu32 && movk_x23(half, k) != 0x8b020021u32 && movk_x23(half, k) != 0x00000000u32 && movk_x23(half, k) != 0xd63f03c0u32,
        movz_x30(half, k) != 0xd360dc2fu32 && movz_x30(half, k) != 0xd360deefu32 && movz_x30(half, k) != 0x38614b02u32 && movz_x30(half, k) != 0x38774b02u32 && movz_x30(half, k) != 0x8b214317u32 && movz_x30(half, k) != 0x8b374317u32 && movz_x30(half, k) != 0x9240082fu32 && movz_x30(half, k) != 0xf94002e2u32 && movz_x30(half, k) != 0xd360dc37u32 && movz_x30(half, k) != 0x9100202fu32 && movz_x30(half, k) != 0x9100042fu32 && movz_x30(half, k) != 0xf8408ee2u32 && movz_x30(half, k) != 0xf8401ee2u32 && movz_x30(half, k) != 0xaa0f03e1u32 && movz_x30(half, k) != 0x91003eefu32 && movz_x30(half, k) != 0x910022efu32 && movz_x30(half, k) != 0xd280010fu32 && movz_x30(half, k) != 0xd280002fu32 && movz_x30(half, k) != 0x91007ff7u32 && movz_x30(half, k) != 0xb5000157u32 && movz_x30(half, k) != 0xb5000137u32 && movz_x30(half, k) != 0xb500010fu32 && movz_x30(half, k) != 0xb50000efu32 && movz_x30(half, k) != 0x91001eefu32 && movz_x30(half, k) != 0x927d21efu32 && movz_x30(half, k) != 0x39401dffu32 && movz_x30(half, k) != 0xd10043ffu32 && movz_x30(half, k) != 0x910043ffu32 && movz_x30(half, k) != 0xd360dc24u32 && movz_x30(half, k) != 0xb50000c4u32 && movz_x30(half, k) != 0xb5000124u32 && movz_x30(half, k) != 0x92400824u32 && movz_x30(half, k) != 0xd2600304u32 && movz_x30(half, k) != 0x397ffc9fu32 && movz_x30(half, k) != 0x91001ee4u32 && movz_x30(half, k) != 0x927d2084u32 && movz_x30(half, k) != 0xb4000044u32 && movz_x30(half, k) != 0xd2800004u32 && movz_x30(half, k) != 0x8b2462e4u32 && movz_x30(half, k) != 0x3940009fu32 && movz_x30(half, k) != 0x39401c9fu32 && movz_x30(half, k) != 0xd37e7c37u32 && movz_x30(half, k) != 0x8b2f62efu32 && movz_x30(half, k) != 0x8b3763f7u32 && movz_x30(half, k) != 0x92400ef7u32 && movz_x30(half, k) != 0x927b1af7u32 && movz_x30(half, k) != 0xb3420ef7u32 && movz_x30(half, k) != 0xd42000a0u32 && movz_x30(half, k) != 0xd61f02e0u32 && movz_x30(half, k) != 0x14000004u32 && movz_x30(half, k) != 0x14000001u32 && movz_x30(half, k) != 0x17fffff5u32 && movz_x30(half, k) != 0x17fffff4u32 && movz_x30(half, k) != 0x17fffff3u32 && movz_x30(half, k) != 0x17fffff2u32 && movz_x30(half, k) != 0x17fffff0u32 && movz_x30(half, k) != 0x17ffffeeu32 && movz_x30(half, k) != 0xb50000cfu32 && movz_x30(half, k) != 0xb500012fu32 && movz_x30(half, k) != 0xb500014fu32 && movz_x30(half, k) != 0xb500016fu32 && movz_x30(half, k) != 0xb500018fu32 && movz_x30(half, k) != 0xb50000b7u32 && movz_x30(half, k) != 0xb50000d7u32 && movz_x30(half, k) != 0xb400012fu32 && movz_x30(half, k) != 0xb400016fu32 && movz_x30(half, k) != 0xb400004fu32 && movz_x30(half, k) != 0xb40000d7u32 && movz_x30(half, k) != 0xb4000057u32 && movz_x30(half, k) != 0x91000652u32 && movz_x30(half, k) != 0xd260030fu32 && movz_x30(half, k) != 0xd25202f7u32 && movz_x30(half, k) != 0x397ffdffu32 && movz_x30(half, k) != 0xd280000fu32 && movz_x30(half, k) != 0x910003f7u32 && movz_x30(half, k) != 0x394001ffu32 && movz_x30(half, k) != 0x394002ffu32 && movz_x30(half, k) != 0x39407effu32 && movz_x30(half, k) != 0xb94003ffu32 && movz_x30(half, k) != 0xb85fc3ffu32 && movz_x30(half, k) != 0xf9002f9eu32 && movz_x30(half, k) != 0xd37eaef7u32 && movz_x30(half, k) != 0xad0007e0u32 && movz_x30(half, k) != 0x38214b02u32 && movz_x30(half, k) != 0x38374b02u32 && movz_x30(half, k) != 0xf90002e2u32 && movz_x30(half, k) != 0xf8008ee2u32 && movz_x30(half, k) != 0xf8001ee2u32 && movz_x30(half, k) != 0x383f01ffu32 && movz_x30(half, k) != 0x383f02ffu32 && movz_x30(half, k) != 0x383f009fu32 && movz_x30(half, k) != 0x91001defu32 && movz_x30(half, k) != 0x91007ef7u32 && movz_x30(half, k) != 0x91001c84u32 && movz_x30(half, k) != 0x17ffffefu32 && movz_x30(half, k) != 0x17ffffedu32 && movz_x30(half, k) != 0x17fffff1u32 && movz_x30(half, k) != 0xf9400b81u32 && movz_x30(half, k) != 0xb5000197u32 && movz_x30(half, k) != 0x910001ffu32 && movz_x30(half, k) != 0xd10043efu32 && movz_x30(half, k) != 0x8b020021u32 && movz_x30(half, k) != 0x00000000u32 && movz_x30(half, k) != 0xd63f03c0u32,
        movk_x30(half, k) != 0xd360dc2fu32 && movk_x30(half, k) != 0xd360deefu32 && movk_x30(half, k) != 0x38614b02u32 && movk_x30(half, k) != 0x38774b02u32 && movk_x30(half, k) != 0x8b214317u32 && movk_x30(half, k) != 0x8b374317u32 && movk_x30(half, k) != 0x9240082fu32 && movk_x30(half, k) != 0xf94002e2u32 && movk_x30(half, k) != 0xd360dc37u32 && movk_x30(half, k) != 0x9100202fu32 && movk_x30(half, k) != 0x9100042fu32 && movk_x30(half, k) != 0xf8408ee2u32 && movk_x30(half, k) != 0xf8401ee2u32 && movk_x30(half, k) != 0xaa0f03e1u32 && movk_x30(half, k) != 0x91003eefu32 && movk_x30(half, k) != 0x910022efu32 && movk_x30(half, k) != 0xd280010fu32 && movk_x30(half, k) != 0xd280002fu32 && movk_x30(half, k) != 0x91007ff7u32 && movk_x30(half, k) != 0xb5000157u32 && movk_x30(half, k) != 0xb5000137u32 && movk_x30(half, k) != 0xb500010fu32 && movk_x30(half, k) != 0xb50000efu32 && movk_x30(half, k) != 0x91001eefu32 && movk_x30(half, k) != 0x927d21efu32 && movk_x30(half, k) != 0x39401dffu32 && movk_x30(half, k) != 0xd10043ffu32 && movk_x30(half, k) != 0x910043ffu32 && movk_x30(half, k) != 0xd360dc24u32 && movk_x30(half, k) != 0xb50000c4u32 && movk_x30(half, k) != 0xb5000124u32 && movk_x30(half, k) != 0x92400824u32 && movk_x30(half, k) != 0xd2600304u32 && movk_x30(half, k) != 0x397ffc9fu32 && movk_x30(half, k) != 0x91001ee4u32 && movk_x30(half, k) != 0x927d2084u32 && movk_x30(half, k) != 0xb4000044u32 && movk_x30(half, k) != 0xd2800004u32 && movk_x30(half, k) != 0x8b2462e4u32 && movk_x30(half, k) != 0x3940009fu32 && movk_x30(half, k) != 0x39401c9fu32 && movk_x30(half, k) != 0xd37e7c37u32 && movk_x30(half, k) != 0x8b2f62efu32 && movk_x30(half, k) != 0x8b3763f7u32 && movk_x30(half, k) != 0x92400ef7u32 && movk_x30(half, k) != 0x927b1af7u32 && movk_x30(half, k) != 0xb3420ef7u32 && movk_x30(half, k) != 0xd42000a0u32 && movk_x30(half, k) != 0xd61f02e0u32 && movk_x30(half, k) != 0x14000004u32 && movk_x30(half, k) != 0x14000001u32 && movk_x30(half, k) != 0x17fffff5u32 && movk_x30(half, k) != 0x17fffff4u32 && movk_x30(half, k) != 0x17fffff3u32 && movk_x30(half, k) != 0x17fffff2u32 && movk_x30(half, k) != 0x17fffff0u32 && movk_x30(half, k) != 0x17ffffeeu32 && movk_x30(half, k) != 0xb50000cfu32 && movk_x30(half, k) != 0xb500012fu32 && movk_x30(half, k) != 0xb500014fu32 && movk_x30(half, k) != 0xb500016fu32 && movk_x30(half, k) != 0xb500018fu32 && movk_x30(half, k) != 0xb50000b7u32 && movk_x30(half, k) != 0xb50000d7u32 && movk_x30(half, k) != 0xb400012fu32 && movk_x30(half, k) != 0xb400016fu32 && movk_x30(half, k) != 0xb400004fu32 && movk_x30(half, k) != 0xb40000d7u32 && movk_x30(half, k) != 0xb4000057u32 && movk_x30(half, k) != 0x91000652u32 && movk_x30(half, k) != 0xd260030fu32 && movk_x30(half, k) != 0xd25202f7u32 && movk_x30(half, k) != 0x397ffdffu32 && movk_x30(half, k) != 0xd280000fu32 && movk_x30(half, k) != 0x910003f7u32 && movk_x30(half, k) != 0x394001ffu32 && movk_x30(half, k) != 0x394002ffu32 && movk_x30(half, k) != 0x39407effu32 && movk_x30(half, k) != 0xb94003ffu32 && movk_x30(half, k) != 0xb85fc3ffu32 && movk_x30(half, k) != 0xf9002f9eu32 && movk_x30(half, k) != 0xd37eaef7u32 && movk_x30(half, k) != 0xad0007e0u32 && movk_x30(half, k) != 0x38214b02u32 && movk_x30(half, k) != 0x38374b02u32 && movk_x30(half, k) != 0xf90002e2u32 && movk_x30(half, k) != 0xf8008ee2u32 && movk_x30(half, k) != 0xf8001ee2u32 && movk_x30(half, k) != 0x383f01ffu32 && movk_x30(half, k) != 0x383f02ffu32 && movk_x30(half, k) != 0x383f009fu32 && movk_x30(half, k) != 0x91001defu32 && movk_x30(half, k) != 0x91007ef7u32 && movk_x30(half, k) != 0x91001c84u32 && movk_x30(half, k) != 0x17ffffefu32 && movk_x30(half, k) != 0x17ffffedu32 && movk_x30(half, k) != 0x17fffff1u32 && movk_x30(half, k) != 0xf9400b81u32 && movk_x30(half, k) != 0xb5000197u32 && movk_x30(half, k) != 0x910001ffu32 && movk_x30(half, k) != 0xd10043efu32 && movk_x30(half, k) != 0x8b020021u32 && movk_x30(half, k) != 0x00000000u32 && movk_x30(half, k) != 0xd63f03c0u32,
{
    let h = half as u32;
    let kk = k as u32;
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32; w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xad0007e0u32 && w != 0x38214b02u32 && w != 0x38374b02u32 && w != 0xf90002e2u32 && w != 0xf8008ee2u32 && w != 0xf8001ee2u32 && w != 0x383f01ffu32 && w != 0x383f02ffu32 && w != 0x383f009fu32 && w != 0x91001defu32 && w != 0x91007ef7u32 && w != 0x91001c84u32 && w != 0x17ffffefu32 && w != 0x17ffffedu32 && w != 0x17fffff1u32 && w != 0xf9400b81u32 && w != 0xb5000197u32 && w != 0x910001ffu32 && w != 0xd10043efu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xf280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32; w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xad0007e0u32 && w != 0x38214b02u32 && w != 0x38374b02u32 && w != 0xf90002e2u32 && w != 0xf8008ee2u32 && w != 0xf8001ee2u32 && w != 0x383f01ffu32 && w != 0x383f02ffu32 && w != 0x383f009fu32 && w != 0x91001defu32 && w != 0x91007ef7u32 && w != 0x91001c84u32 && w != 0x17ffffefu32 && w != 0x17ffffedu32 && w != 0x17fffff1u32 && w != 0xf9400b81u32 && w != 0xb5000197u32 && w != 0x910001ffu32 && w != 0xd10043efu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xd280_001eu32 | (kk << 21u32) | (h << 5u32); w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xad0007e0u32 && w != 0x38214b02u32 && w != 0x38374b02u32 && w != 0xf90002e2u32 && w != 0xf8008ee2u32 && w != 0xf8001ee2u32 && w != 0x383f01ffu32 && w != 0x383f02ffu32 && w != 0x383f009fu32 && w != 0x91001defu32 && w != 0x91007ef7u32 && w != 0x91001c84u32 && w != 0x17ffffefu32 && w != 0x17ffffedu32 && w != 0x17fffff1u32 && w != 0xf9400b81u32 && w != 0xb5000197u32 && w != 0x910001ffu32 && w != 0xd10043efu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
    assert(h < 0x1_0000u32 && kk < 3u32 ==> { let w = 0xf280_001eu32 | (kk << 21u32) | (h << 5u32); w != 0xd360dc2fu32 && w != 0xd360deefu32 && w != 0x38614b02u32 && w != 0x38774b02u32 && w != 0x8b214317u32 && w != 0x8b374317u32 && w != 0x9240082fu32 && w != 0xf94002e2u32 && w != 0xd360dc37u32 && w != 0x9100202fu32 && w != 0x9100042fu32 && w != 0xf8408ee2u32 && w != 0xf8401ee2u32 && w != 0xaa0f03e1u32 && w != 0x91003eefu32 && w != 0x910022efu32 && w != 0xd280010fu32 && w != 0xd280002fu32 && w != 0x91007ff7u32 && w != 0xb5000157u32 && w != 0xb5000137u32 && w != 0xb500010fu32 && w != 0xb50000efu32 && w != 0x91001eefu32 && w != 0x927d21efu32 && w != 0x39401dffu32 && w != 0xd10043ffu32 && w != 0x910043ffu32 && w != 0xd360dc24u32 && w != 0xb50000c4u32 && w != 0xb5000124u32 && w != 0x92400824u32 && w != 0xd2600304u32 && w != 0x397ffc9fu32 && w != 0x91001ee4u32 && w != 0x927d2084u32 && w != 0xb4000044u32 && w != 0xd2800004u32 && w != 0x8b2462e4u32 && w != 0x3940009fu32 && w != 0x39401c9fu32 && w != 0xd37e7c37u32 && w != 0x8b2f62efu32 && w != 0x8b3763f7u32 && w != 0x92400ef7u32 && w != 0x927b1af7u32 && w != 0xb3420ef7u32 && w != 0xd42000a0u32 && w != 0xd61f02e0u32 && w != 0x14000004u32 && w != 0x14000001u32 && w != 0x17fffff5u32 && w != 0x17fffff4u32 && w != 0x17fffff3u32 && w != 0x17fffff2u32 && w != 0x17fffff0u32 && w != 0x17ffffeeu32 && w != 0xb50000cfu32 && w != 0xb500012fu32 && w != 0xb500014fu32 && w != 0xb500016fu32 && w != 0xb500018fu32 && w != 0xb50000b7u32 && w != 0xb50000d7u32 && w != 0xb400012fu32 && w != 0xb400016fu32 && w != 0xb400004fu32 && w != 0xb40000d7u32 && w != 0xb4000057u32 && w != 0x91000652u32 && w != 0xd260030fu32 && w != 0xd25202f7u32 && w != 0x397ffdffu32 && w != 0xd280000fu32 && w != 0x910003f7u32 && w != 0x394001ffu32 && w != 0x394002ffu32 && w != 0x39407effu32 && w != 0xb94003ffu32 && w != 0xb85fc3ffu32 && w != 0xf9002f9eu32 && w != 0xd37eaef7u32 && w != 0xad0007e0u32 && w != 0x38214b02u32 && w != 0x38374b02u32 && w != 0xf90002e2u32 && w != 0xf8008ee2u32 && w != 0xf8001ee2u32 && w != 0x383f01ffu32 && w != 0x383f02ffu32 && w != 0x383f009fu32 && w != 0x91001defu32 && w != 0x91007ef7u32 && w != 0x91001c84u32 && w != 0x17ffffefu32 && w != 0x17ffffedu32 && w != 0x17fffff1u32 && w != 0xf9400b81u32 && w != 0xb5000197u32 && w != 0x910001ffu32 && w != 0xd10043efu32 && w != 0x8b020021u32 && w != 0x00000000u32 && w != 0xd63f03c0u32 }) by (bit_vector);
}

proof fn lemma_shape_toy_table_1()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360dc2fu32) == (wrote(m, 15, (m.x[1] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360deefu32) == (wrote(m, 15, (m.x[23] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x38614b02u32) == (model_access(window_lo(), window_hi(), m, 0x38614b02u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x38774b02u32) == (model_access(window_lo(), window_hi(), m, 0x38774b02u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b214317u32) == (wrote(m, 23, ((m.x[24] + (m.x[1] & 0xffff_ffffu64)) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b374317u32) == (wrote(m, 23, ((m.x[24] + (m.x[23] & 0xffff_ffffu64)) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x9240082fu32) == (wrote(m, 15, m.x[1] & 7u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf94002e2u32) == (model_access(window_lo(), window_hi(), m, 0xf94002e2u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd360dc37u32) == (wrote(m, 23, (m.x[1] >> 32u64) & 0xff_ffffu64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x9100202fu32) == (wrote(m, 15, ((m.x[1] + 8) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x9100042fu32) == (wrote(m, 15, ((m.x[1] + 1) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf8408ee2u32) == (model_access(window_lo(), window_hi(), m, 0xf8408ee2u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf8401ee2u32) == (model_access(window_lo(), window_hi(), m, 0xf8401ee2u32)),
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
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x39401dffu32) == (model_access(window_lo(), window_hi(), m, 0x39401dffu32)),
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
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x397ffc9fu32) == (model_access(window_lo(), window_hi(), m, 0x397ffc9fu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91001ee4u32) == (wrote(m, 4, ((m.x[23] + 0 + 7) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x927d2084u32) == (wrote(m, 4, m.x[4] & 0xff8u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb4000044u32) == (Stepped { after: Machine { pc: if (m.x[4] != 0) == false { branch_to((m.pc + 8) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd2800004u32) == (wrote(m, 4, 0u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b2462e4u32) == (wrote(m, 4, ((m.x[23] + m.x[4]) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x3940009fu32) == (model_access(window_lo(), window_hi(), m, 0x3940009fu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x39401c9fu32) == (model_access(window_lo(), window_hi(), m, 0x39401c9fu32)),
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
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x397ffdffu32) == (model_access(window_lo(), window_hi(), m, 0x397ffdffu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280000fu32) == (wrote(m, 15, 0u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x910003f7u32) == (wrote(m, 23, m.sp)),
{
}

proof fn lemma_shape_toy_table_6()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x394001ffu32) == (model_access(window_lo(), window_hi(), m, 0x394001ffu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x394002ffu32) == (model_access(window_lo(), window_hi(), m, 0x394002ffu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x39407effu32) == (model_access(window_lo(), window_hi(), m, 0x39407effu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb94003ffu32) == (model_access(window_lo(), window_hi(), m, 0xb94003ffu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb85fc3ffu32) == (model_access(window_lo(), window_hi(), m, 0xb85fc3ffu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf9002f9eu32) == (model_access(window_lo(), window_hi(), m, 0xf9002f9eu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd37eaef7u32) == (wrote(m, 23, (m.x[23] & 0xfff_ffff_ffffu64) << 2u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xad0007e0u32) == (model_access(window_lo(), window_hi(), m, 0xad0007e0u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x38214b02u32) == (model_access(window_lo(), window_hi(), m, 0x38214b02u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x38374b02u32) == (model_access(window_lo(), window_hi(), m, 0x38374b02u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf90002e2u32) == (model_access(window_lo(), window_hi(), m, 0xf90002e2u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf8008ee2u32) == (model_access(window_lo(), window_hi(), m, 0xf8008ee2u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf8001ee2u32) == (model_access(window_lo(), window_hi(), m, 0xf8001ee2u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x383f01ffu32) == (model_access(window_lo(), window_hi(), m, 0x383f01ffu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x383f02ffu32) == (model_access(window_lo(), window_hi(), m, 0x383f02ffu32)),
{
}

proof fn lemma_shape_toy_table_7()
    ensures
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x383f009fu32) == (model_access(window_lo(), window_hi(), m, 0x383f009fu32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91001defu32) == (wrote(m, 15, ((m.x[15] + 7) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91007ef7u32) == (wrote(m, 23, ((m.x[23] + 31) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x91001c84u32) == (wrote(m, 4, ((m.x[4] + 7) % two_to_64()) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17ffffefu32) == (Stepped { after: Machine { pc: branch_to((m.pc + -68) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17ffffedu32) == (Stepped { after: Machine { pc: branch_to((m.pc + -76) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x17fffff1u32) == (Stepped { after: Machine { pc: branch_to((m.pc + -60) as u64), ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xf9400b81u32) == (model_access(window_lo(), window_hi(), m, 0xf9400b81u32)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xb5000197u32) == (Stepped { after: Machine { pc: if (m.x[23] != 0) == true { branch_to((m.pc + 48) as u64) } else { (m.pc + 4) as u64 }, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x910001ffu32) == (Stepped { after: Machine { sp: m.x[15], pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd10043efu32) == (wrote(m, 15, ((m.sp - 16) % 0x1_0000_0000_0000_0000int) as u64)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x8b020021u32) == (next(m)),
        forall|m: Machine| #[trigger] shape_toy_step(m, 0x00000000u32) == (ended(m, Seq::empty())),
{
}

proof fn lemma_shape_toy_movz_x23_0()
    ensures
        move_offset_x23(0) == 0xd280_0017u32,
        forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280_0017u32) == wrote(m, 23, 0u64),
{
    assert(move_offset_x23(0) == 0xd280_0017u32 && movz_x23(0, 0) == 0xd280_0017u32) by (compute);
    assert(((0xd280_0017u32 >> 5u32) & 0xffff) as u64 == 0 && ((0xd280_0017u32 >> 21u32) & 3) as u64 == 0) by (compute);
    assert((0u64 << ((16 * 0u64) as u64)) as u64 == 0u64) by (compute);
    assert forall|m: Machine| #[trigger] shape_toy_step(m, 0xd280_0017u32) == wrote(m, 23, 0u64) by {
        super::move_model::lemma_model_moves(m, 0, 0);
    }
}

pub open spec fn shape_toy() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| shape_toy_step(m, w)
}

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
        super::move_model::lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x23(half, k)) == (Stepped {
        after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_exit_move_words(half, k);
        super::move_model::lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movz_x30(half, k)) == (Stepped {
        after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_move_words(half, k);
        super::move_model::lemma_model_moves(m, half, k);
        lemma_move_kinds_differ(half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x30(half, k)) == (Stepped {
        after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_moves_are_none_of_the_words(half, k);
        lemma_move_words(half, k);
        super::move_model::lemma_model_moves(m, half, k);
        lemma_move_kinds_differ(half, k);
    }
    lemma_shape_words();
    lemma_shape_toy_table_6();
    lemma_model_str_x30_frame(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// THE STACK PIECES' MEANINGS CAN HOLD (stack.rs, rest.rs `pair_post_means`).
proof fn stack_meanings_can_hold()
    ensures
        stack_means(shape_toy(), QUAD_PAIR, 31, 31, 0, 32),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`stack_meanings_can_hold`], part 4.
proof fn stack_meanings_can_hold_4()
    ensures
        pair_means(shape_toy(), QUAD_PAIR, 0, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
}

/// [`stack_meanings_can_hold`], part 5.
proof fn stack_meanings_can_hold_5()
    ensures
        pair_post_means(shape_toy(), QUAD_PAIR, false),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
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
    lemma_shape_toy_table_7();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    assert(seq![REGISTER_WORD][0] == REGISTER_WORD && seq![1int][0] == 1);
}

/// THE STORE PIECES' MEANINGS CAN HOLD: each with `store`, so that every `store ==>` clause is met too.
proof fn store_meanings_can_hold()
    ensures
        byte_means(shape_toy(), 1, 2, true),
        wide_means(shape_toy(), 1, 2, true),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 2.
proof fn store_meanings_can_hold_2()
    ensures
        indexed_means(shape_toy(), 1, 2, true, true, 8),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 3.
proof fn store_meanings_can_hold_3()
    ensures
        unaligned_means(shape_toy(), 1, 2, true, 1),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 4.
proof fn store_meanings_can_hold_4()
    ensures
        pair_means(shape_toy(), QUAD_PAIR, 0, true),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 5.
proof fn store_meanings_can_hold_5()
    ensures
        pair_post_means(shape_toy(), QUAD_PAIR, true),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 6.
proof fn store_meanings_can_hold_6()
    ensures
        displaced_byte_means(shape_toy(), 2, true),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 7.
proof fn store_meanings_can_hold_7()
    ensures
        register_unscaled_means(shape_toy(), MOV_X23_SP, |m: Machine| m.sp, wide_word(2u32, true), 2, 8, true),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 8.
proof fn store_meanings_can_hold_8()
    ensures
        register_wide_means(shape_toy(), MOV_X23_SP, |m: Machine| m.sp, 1, wide_word(2u32, true), 2, true),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 9.
proof fn store_meanings_can_hold_9()
    ensures
        byte_stand_in_means(shape_toy(), 1, 2, true, 24, 4, 0),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// [`store_meanings_can_hold`], part 10.
proof fn store_meanings_can_hold_10()
    ensures
        wide_stand_in_means(shape_toy(), 1, 2, true, 0, 24, 4, 0),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
}

/// THE WORDS AROUND A STAND-IN CAN HOLD, both ways of each after-word (a frame access, and a copied register-only
/// word), and a frame access before (withheld_access.rs `around_means`).
proof fn around_meanings_can_hold()
    ensures
        around_means(shape_toy(), seq![FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false }],
            seq![FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false }, FrameAccess { word: REGISTER_WORD, rt: 1, off: 0, moves: false }]),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
    lemma_model_frame_16(window_lo(), window_hi());
    let before = seq![FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false }];
    let after = seq![FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false }, FrameAccess { word: REGISTER_WORD, rt: 1, off: 0, moves: false }];
    assert(before[0] == FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false });
    assert(after[0] == FrameAccess { word: FRAME_16, rt: 1, off: 16, moves: false });
    assert(after[1] == FrameAccess { word: REGISTER_WORD, rt: 1, off: 0, moves: false });
}

/// THE DISPLACED STACK ACCESS WRITTEN BACK CAN HOLD: `sub x15, sp, #16` the new stack pointer, `mov sp, x15`
/// (displaced.rs `displaced_stack_means` with `back`).
proof fn displaced_back_can_hold()
    ensures
        displaced_stack_means(shape_toy(), WIDE_WORD, 2, 31, 0, 8, true, 0xd10043ef,
            |m: Machine| ((m.sp - 16) % 0x1_0000_0000_0000_0000int) as u64),
{
    hide(shape_toy_step);
    lemma_shape_words();
    lemma_shape_toy_table_1();
    lemma_shape_toy_table_2();
    lemma_shape_toy_table_3();
    lemma_shape_toy_table_4();
    lemma_shape_toy_table_5();
    lemma_shape_toy_table_6();
    lemma_shape_toy_table_7();
    lemma_shape_toy_movz_x23_0();
    shape_toy_exits_and_calls();
    lemma_model_cut_byte_1(window_lo(), window_hi());
    lemma_model_cut_byte_23(window_lo(), window_hi());
    lemma_model_wide_word(window_lo(), window_hi());
    lemma_model_indexed_8(window_lo(), window_hi());
    lemma_model_indexed_1(window_lo(), window_hi());
    lemma_model_probe_load_last(window_lo(), window_hi());
    lemma_model_mark_load_4(window_lo(), window_hi());
    lemma_model_probe_load_4_0(window_lo(), window_hi());
    lemma_model_probe_load_4_7(window_lo(), window_hi());
    lemma_model_ldrb_mark(window_lo(), window_hi());
    lemma_model_probe_load_first(window_lo(), window_hi());
    lemma_model_probe_load_x23(window_lo(), window_hi());
    lemma_model_probe_load_x23_31(window_lo(), window_hi());
    lemma_model_probe_sp(window_lo(), window_hi());
    lemma_model_probe_sp_below(window_lo(), window_hi());
    lemma_model_str_x30_frame(window_lo(), window_hi());
    lemma_model_quad_pair(window_lo(), window_hi());
    lemma_model_probe_store(window_lo(), window_hi());
    lemma_model_probe_store_x23(window_lo(), window_hi());
    lemma_model_probe_store_4(window_lo(), window_hi());
    lemma_model_cut_byte_store(window_lo(), window_hi());
    lemma_model_cut_byte_23_store(window_lo(), window_hi());
    lemma_model_wide_word_store(window_lo(), window_hi());
    lemma_model_indexed_8_store(window_lo(), window_hi());
    lemma_model_indexed_1_store(window_lo(), window_hi());
    lemma_model_frame_16(window_lo(), window_hi());
}

} // verus!
