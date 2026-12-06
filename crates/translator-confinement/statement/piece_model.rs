//! ONE REAL PIECE'S MEANINGS HOLD TOGETHER FOR ONE STEP: the piece the translator emits for `add x0, x1, x2` (copy.rs
//! [`copied`], pinned against the translator by `pin_copied_add`) has two meanings, copy.rs `copied_means` for its
//! copied word and `exit_means` for its exit. Each is met by Arm's model on its own elsewhere (register_model.rs,
//! move_model.rs, model.rs); here ONE step, the model's at each of the piece's words ([`piece_step`]), meets both at
//! once, so the hypotheses of copy.rs `copied_integer_is_confined` are not contradictory for a real piece, and the piece
//! is confined under the model ([`the_add_piece_is_confined_under_the_model`]).

use super::*;
use super::meaning::*;
use super::copy::*;
use super::model::*;
use super::move_model::*;
use super::register_model::*;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;

verus! {

broadcast use vstd::array::group_array_axioms;

/// The model's step at each word of the add piece: `br x23` the model's branch, `add x0, x1, x2` its ADD (shifted
/// register), and every other word (the exit's `movz` and `movk` of x23) its move.
pub open spec fn piece_step() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| if w == BR_X23 {
        the_models_step(seq![rn_read()])(m, w)
    } else if w == ADD_X0_X1_X2 {
        model_add(m, w)
    } else {
        model_move(m, w)
    }
}

/// The exit's moves are neither `br x23` nor the piece's ADD: their bits <31:23> are MOVZ's 110100101 and MOVK's
/// 111100101 (Arm ARM).
proof fn lemma_moves_are_moves(half: u64, k: u64)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        movz_x23(half, k) != BR_X23 && movz_x23(half, k) != ADD_X0_X1_X2,
        movk_x23(half, k) != BR_X23 && movk_x23(half, k) != ADD_X0_X1_X2,
{
    let h = half as u32;
    let kk = k as u32;
    assert(((0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32) >> 23u32) == 0x1a5u32) by (bit_vector)
        requires
            h < 0x1_0000u32,
            kk < 3u32;
    assert(((0xf280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32) >> 23u32) == 0x1e5u32) by (bit_vector)
        requires
            h < 0x1_0000u32,
            kk < 3u32;
    assert(BR_X23 >> 23u32 == 0x1acu32 && ADD_X0_X1_X2 >> 23u32 == 0x116u32) by (compute_only);
}

/// The piece's step at every other word, the exit's `movz` and `movk` of x23 among them, is the model's move.
proof fn lemma_piece_moves(m: Machine, w: u32)
    requires
        w != BR_X23 && w != ADD_X0_X1_X2,
    ensures
        piece_step()(m, w) == model_move(m, w),
{
}

/// `br x23` under the model, from every machine: it goes to x23 through BranchAddr, changing nothing else (copy.rs
/// `exit_means`, its last clause).
proof fn lemma_piece_jumps()
    ensures
        jumps(piece_step(), BR_X23, 23),
{
    lemma_fixed_words_decode();
    assert((BR_X23 >> 5u32) & 31 == 23) by (compute_only);
    lemma_rn_of(BR_X23, 23);
    assert forall|m: Machine| #[trigger] piece_step()(m, BR_X23) == (Stepped {
        after: Machine { pc: branch_to(m.x[23]), ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        let p = processor_at(m);
        lemma_registers_from(m.x, 31);
        assert(p.general_purpose_registers@.len() == 31);
        assert(p.general_purpose_registers@[23] == m.x[23]);
        lemma_register_branch_effect(p, BR_X23, 23);
        lemma_branch_to_is_the_models(m.x[23]);
        assert(written(m, None) == m);
    }
}

/// THE PIECE'S TWO MEANINGS, MET BY ONE STEP: the model's at each word meets `copied_means` for `add x0, x1, x2` with
/// x0, and `exit_means`.
pub proof fn the_add_piece_meanings_hold_together()
    ensures
        copied_means(piece_step(), ADD_X0_X1_X2, 0),
        exit_means(piece_step()),
{
    lemma_decode_more_adds();
    lemma_more_add_fields();
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] piece_step()(m, ADD_X0_X1_X2);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after.unlisted == m.unlisted && s.after.pc == (m.pc + 4) as u64
        &&& s.after.x.len() == 31
        &&& forall|r: int| r != 0 ==> s.after.x[r] == #[trigger] m.x[r]
    } by {
        lemma_model_add_lsl(m, ADD_X0_X1_X2, 0, 1, 2, 0);
    }
    assert(copied_means(piece_step(), ADD_X0_X1_X2, 0));
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] piece_step()(m, movz_x23(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_moves_are_moves(half, k);
        lemma_piece_moves(m, movz_x23(half, k));
        lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] piece_step()(m, movk_x23(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_moves_are_moves(half, k);
        lemma_piece_moves(m, movk_x23(half, k));
        lemma_model_moves(m, half, k);
    }
    lemma_piece_jumps();
}

/// THE REAL ADD PIECE IS CONFINED UNDER ARM'S MODEL: copy.rs `copied_integer_is_confined` for the model's step, whose
/// hypotheses [`the_add_piece_meanings_hold_together`] meets.
pub proof fn the_add_piece_is_confined_under_the_model(a: Allowed, guest: int)
    requires
        in_reach(a, guest),
        a.length == 20,
    ensures
        is_confined(piece_step(), copied(ADD_X0_X1_X2, exit_slot(a, guest + 4) as u64), a),
{
    the_add_piece_meanings_hold_together();
    copied_integer_is_confined(piece_step(), ADD_X0_X1_X2, 0, a, guest);
}

/// THE PIECE'S ADD BY VALUE under [`piece_step`] (Arm ARM, ADD): x1 = 5 and x2 = 7 give x0 = 12, x1 and x2 kept.
proof fn the_add_piece_by_value(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        piece_step()(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.x[0] == 12u64,
        piece_step()(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.x[1] == 5u64,
        piece_step()(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.x[2] == 7u64,
{
    let a = Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m };
    lemma_decode_more_adds();
    lemma_more_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    assert(pow2(0) == 1);
    assert(a.x.len() == 31 && a.x[1] == 5u64 && a.x[2] == 7u64);
    lemma_model_add_lsl(a, ADD_X0_X1_X2, 0, 1, 2, 0);
    assert(7 * pow2(0) == 7);
    assert((7int % super::access::two_to_64()) == 7 && ((5 + 7int) % super::access::two_to_64()) == 12);
    let s = piece_step()(a, ADD_X0_X1_X2);
    assert(s == model_add(a, ADD_X0_X1_X2));
    assert(s.after.x[0] == 12u64);
}

} // verus!
