//! Form I's pieces with look-ahead (translator native.rs `translate_native_request`, `LookAhead::Bounded` and `Full`):
//! one piece holds the code of several instructions. Each straight-line part's instructions are carried one after
//! the other, each going on into the next's code where look-ahead none would exit; the part ends in its exit, and the
//! out-of-line tails of its instructions follow. Each proof here gives an invariant per part, which holds where the
//! part starts and which each of its words keeps: the frame in x28 and the window's base in x24.
//!
//! - Bounded, a line: register-only instructions, then the exit to the instruction after them ([`line`]).
//! - Bounded, an access and then register-only instructions in its part: withheld_access.rs's doubleword piece with
//!   those instructions as its words after (its proof allows them), pinned below at its look-ahead instance.
//! - Full, loops: every part a branch goes back to now starts with the look in the code (statement.rs `looks_at`), so
//!   the loops are proven by the general theorem (compose.rs `described_is_confined`, interrupt.rs `ranked_looking`)
//!   at their pins `counted_loop` and `tested_loop` in compose.rs, not one shape at a time here.
//!
//! What each word does is a hypothesis on the free `step` (see the crate's documentation); a conditional branch reads
//! the flags, which [`Machine`] does not hold, so its hypothesis lets it go either way. `tests/look_ahead.rs` checks
//! the pieces are the translator's, by the pins at the end of this file.

use super::*;
use super::meaning::*;
use super::copy::*;
use super::access::*;
use super::branch::*;
use super::withheld::*;
use super::withheld_access::*;

verus! {

broadcast use super::meaning::lemma_branch_to_low;

/// `word` goes `by` bytes from itself or to the next word, either way (`b.cond`: the flags decide), changing nothing
/// else.
pub open spec fn branches_either(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int) -> bool {
    forall|m: Machine| {
        let s = #[trigger] step(m, word);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after == Machine { pc: s.after.pc, ..m }
        &&& s.after.pc == branch_to((m.pc + by) as u64) || s.after.pc == (m.pc + 4) as u64
    }
}

/// Register-only instructions: each writes its register, none x24 or x28 (copy.rs `copied_means`).
pub open spec fn register_only(step: spec_fn(Machine, u32) -> Stepped, words: Seq<u32>, rds: Seq<int>) -> bool {
    &&& words.len() == rds.len()
    &&& forall|k: int| 0 <= k < words.len() ==> copied_means(step, #[trigger] words[k], rds[k]) && rds[k] != base_register()
}

/// The part's invariant: the frame in x28, the base in x24.
pub open spec fn part_holds(a: Allowed, m: Machine) -> bool {
    kept(a, m) && m.x[base_register()] as int == a.base
}

/// A line's piece: the instructions, then the exit to `slot`.
pub open spec fn line(words: Seq<u32>, slot: u64) -> Seq<u32> {
    words + exit_words(slot)
}

/// THE LINE IS CONFINED: bounded look-ahead's piece of register-only instructions, exiting after the last.
pub proof fn line_is_confined(step: spec_fn(Machine, u32) -> Stepped, words: Seq<u32>, rds: Seq<int>, a: Allowed, guest: int)
    requires
        register_only(step, words, rds),
        exit_means(step),
        in_reach(a, guest),
        a.length == (words.len() + 4) * 4,
    ensures
        is_confined(step, line(words, exit_slot(a, guest + 4) as u64), a),
{
    let slot = exit_slot(a, guest + 4) as u64;
    let instructions = line(words, slot);
    let k = words.len() as int;
    let e = k * 4;
    let inv = |m: Machine| {
        let o = m.pc - a.code;
        &&& part_holds(a, m)
        &&& e <= o < e + 16 ==> at_exit(m, slot, (o - e) / 4)
    };
    assert(e / 4 == k);
    assert(instructions.subrange(e / 4, e / 4 + 4) =~= exit_words(slot));
    assert forall|m: Machine| #[trigger] inv(m) && runs(a, m) implies {
        let s = step(m, word_at(instructions, a, m.pc));
        &&& confined_step(a, m, s)
        &&& runs(a, s.after) ==> inv(s.after)
    } by {
        let i = (m.pc - a.code) / 4;
        let w = word_at(instructions, a, m.pc);
        assert(w == instructions[i]);
        if i < k {
            assert(w == words[i]);
            assert(copied_means(step, words[i], rds[i]) && rds[i] != base_register());
        } else {
            lemma_exit_step(step, instructions, a, guest, e, m);
        }
    }
    lemma_invariant_confines(step, instructions, a, inv);
}

/// The pins (see copy.rs and rest.rs): one line each, the piece's function and its arguments, the words.
/// `tests/look_ahead.rs` names the guest instructions and look-ahead of each.
proof fn pin_line_two_adds() { assert(line(seq![0x9100_0400u32, 0x9100_0821u32], super::rest::at(0x6_0000_0000int, 0x40_1004int, false)) =~= seq![0x9100_0400u32, 0x9100_0821u32, 0xd288_0417u32, 0xf2a0_2017u32, 0xf2c8_0317u32, 0xd61f_02e0u32]) by (compute); }
proof fn pin_line_add_subs() { assert(line(seq![0x9100_0421u32, 0xf100_0400u32], super::rest::at(0x6_0000_0000int, 0x40_1004int, false)) =~= seq![0x9100_0421u32, 0xf100_0400u32, 0xd288_0417u32, 0xf2a0_2017u32, 0xf2c8_0317u32, 0xd61f_02e0u32]) by (compute); }
proof fn pin_load_then_add() { assert(wide_stand_in(Seq::empty(), 1u32, 2u32, false, 0int, 24int, 15int, seq![integer_word(0x9100_0442u32, 2int)], super::rest::at(0x6_0000_0000int, 0x40_1004int, false)) =~= seq![0xd360_dc2fu32, 0xb500_014fu32, 0x8b21_4317u32, 0x9240_082fu32, 0xb500_014fu32, 0xf940_02e2u32, 0x9100_0442u32, 0xd288_0417u32, 0xf2a0_2017u32, 0xf2c8_0317u32, 0xd61f_02e0u32, 0xd260_030fu32, 0x397f_fdffu32, 0x0000_0000u32, 0x9100_1eefu32, 0x927d_21efu32, 0xb400_004fu32, 0x17ff_fff4u32, 0xd280_000fu32, 0x8b2f_62efu32, 0x3940_01ffu32, 0x3940_1dffu32, 0x17ff_ffefu32]) by (compute); }
proof fn pin_load_then_subs() { assert(wide_stand_in(Seq::empty(), 1u32, 2u32, false, 0int, 24int, 15int, seq![integer_word(0xf100_0400u32, 0int)], super::rest::at(0x6_0000_0000int, 0x40_1004int, false)) =~= seq![0xd360_dc2fu32, 0xb500_014fu32, 0x8b21_4317u32, 0x9240_082fu32, 0xb500_014fu32, 0xf940_02e2u32, 0xf100_0400u32, 0xd288_0417u32, 0xf2a0_2017u32, 0xf2c8_0317u32, 0xd61f_02e0u32, 0xd260_030fu32, 0x397f_fdffu32, 0x0000_0000u32, 0x9100_1eefu32, 0x927d_21efu32, 0xb400_004fu32, 0x17ff_fff4u32, 0xd280_000fu32, 0x8b2f_62efu32, 0x3940_01ffu32, 0x3940_1dffu32, 0x17ff_ffefu32]) by (compute); }

} // verus!
