//! THE THEOREMS' HYPOTHESES HOLD OF A REAL PIECE. A hypothesis no case meets makes its theorem say nothing, and lets
//! its definition be made as strong as `false` unseen. Here the translator's exit piece (the four words `translate`
//! emits to leave for guest address 0x401004 from window 0x6_0000_0000: `movz x23`, two `movk x23`, `br x23`, as the
//! pins have them) meets every hypothesis of the arm way's theorems (confined, chained, whole run, interrupt bounds)
//! and of the process way's, and the copied piece of `add x0, x1, x2` meets those of the copied pieces' theorem, under
//! Arm's model ([`arm_step`]) on a chip that lacks nothing.

use super::*;
use super::compose::*;
use super::interrupt::*;
use super::process::*;
use super::process_compose::*;
use super::process_looks::*;
use super::arm_step::*;
use super::arm_branch::*;
use super::arm_access_rows::*;
use super::arm_rows::*;
use super::copy::{copied, exit_slot, in_reach};
use wcontainers_processor_architecture_arm64::encoding::FixedBits;
use wcontainers_processor_architecture_arm64::step::decided_choices;

verus! {

/// The arm way's exit to guest address 0x401004 from window 0x6_0000_0000.
pub open spec fn exit_words() -> Seq<u32> {
    seq![0xd288_0417u32, 0xf2a0_2017u32, 0xf2c8_0317u32, 0xd61f_02e0u32]
}

pub open spec fn exit_descs() -> Seq<Desc> {
    seq![Desc::Exit { j: 0, guest: 0x40_1004 }]
}

/// Where it lies: in window 0x6_0000_0000, its frame below the slot tables, its words past the floor's page.
pub open spec fn exit_place() -> Allowed {
    Allowed { base: 0x6_0000_0000, below: 0x1_0000, frame: 0x1000_0000_1000, code: 0x2004_0000_0000, length: 16, displaced: false }
}

/// The piece: one guest instruction, begun at its first word only, with no look in the code.
pub open spec fn exit_piece() -> Piece {
    Piece { instructions: exit_words(), a: exit_place(), guest: 1, begins: seq![false, false, false, false], looks: seq![false, false, false, false] }
}

/// Its words' ranks: each one more than the one before.
pub open spec fn exit_rank() -> Seq<int> {
    seq![0, 1, 2, 3]
}

/// The executor's re-entry: the one piece at its first word, with the registers the run handed on.
pub open spec fn exit_reenter() -> spec_fn(u64, Machine) -> (int, Machine) {
    |pc: u64, m: Machine| (0int, Machine { pc: 0x2004_0000_0000, ended: false, ..m })
}

/// A machine handed to it: x28 the frame, x24 the window's base, the stack pointer at the base, at its first word.
pub open spec fn exit_start() -> Machine {
    Machine {
        x: Seq::new(31, |i: int| if i == 28 { 0x1000_0000_1000u64 } else if i == 24 { 0x6_0000_0000u64 } else { 0u64 }),
        sp: 0x6_0000_0000,
        pc: 0x2004_0000_0000,
        unlisted: (0, Seq::empty(), 0),
        ended: false,
    }
}

/// The process way's exit to slot 0x400001004020: its own `movk` of the third half.
pub open spec fn process_exit_piece() -> Piece {
    Piece { instructions: seq![0xd288_0417u32, 0xf2a0_2017u32, 0xf2c8_0017u32, 0xd61f_02e0u32], ..exit_piece() }
}

pub open spec fn process_exit_descs() -> Seq<ProcessDesc> {
    seq![ProcessDesc::Exit { j: 0, slot: 0x4000_0100_4020 }]
}

/// THE ARM WAY'S HYPOTHESES HOLD OF THE EXIT PIECE under Arm's model, on a chip that lacks nothing and decides STR
/// (immediate): the chip has the exit's words; the piece is placed, its frame apart from the slot tables, described,
/// its blocks bound, its words meant, ranked with no loop and begun once; one piece is one window, the re-entry enters
/// it as handed on, and a machine is handed to it. And so it is confined and chained.
pub proof fn the_arm_way_s_hypotheses_hold(decided: Decided)
    requires
        decided_choices(decided.0, access_fixed(access_of_str_immediate_unsigned_offset64()), 0) is Some,
    ensures
        ({
            let step = arm_step(Seq::empty(), decided);
            let p = exit_piece();
            &&& has_exit_words(Seq::<FixedBits>::empty())
            &&& placed(p.a, p.instructions) && frame_apart(p.a)
            &&& described(p.instructions, p.a, exit_descs())
            &&& forall|i: int| 0 <= i < exit_descs().len() ==> is_bound_branch_call_or_exit(p.instructions, #[trigger] exit_descs()[i])
            &&& all_meant(step, p.instructions, p.a, exit_descs())
            &&& looking_ranked(step, p, exit_descs(), exit_rank(), 1)
            &&& one_guest_ranked(step, p, exit_descs(), exit_rank())
            &&& one_window(seq![p], p.a)
            &&& reenters(seq![p], p.a, exit_reenter())
            &&& handed(p.a, exit_start())
            &&& is_confined(step, p.instructions, p.a)
            &&& is_chained(step, p.instructions, p.a)
        }),
{
    let step = arm_step(Seq::empty(), decided);
    let p = exit_piece();
    let pieces = seq![p];
    let reenter = exit_reenter();
    assert(described(exit_words(), exit_place(), exit_descs())) by (compute);
    assert(ranked(exit_descs(), exit_rank(), 4) && ranked_looking(exit_descs(), exit_rank(), 4)) by (compute);
    assert(begins_count(exit_piece().begins, 4) == 0) by (compute);
    lemma_arm_exit_means(Seq::empty(), decided);
    assert(meant(step, p.instructions, p.a, exit_descs()[0]));
    assert forall|i: int| 0 <= i < p.looks.len() implies !looks_at(p, i) by {}
    assert forall|pc: u64, m: Machine| #![trigger reenter(pc, m)] hands_on(p.a, m) implies {
        let r = reenter(pc, m);
        0 <= r.0 < pieces.len() && handed(pieces[r.0].a, r.1)
    } by {}
    branch_call_pieces_are_confined_under_arm(Seq::empty(), decided, p.instructions, p.a, exit_descs());
    described_is_chained(step, p.instructions, p.a, exit_descs());
}

/// THE PROCESS WAY'S HYPOTHESES HOLD OF ITS EXIT PIECE under Arm's model, on a chip that lacks nothing: placed,
/// described, its words meant, ranked; and so it is confined as the process way states it.
pub proof fn the_process_way_s_hypotheses_hold(decided: Decided)
    ensures
        ({
            let step = arm_step(Seq::empty(), decided);
            let p = process_exit_piece();
            &&& process_placed(p.a, p.instructions)
            &&& process_all_meant(step, p.instructions, process_exit_descs())
            &&& process_looking_ranked(step, p, process_exit_descs(), exit_rank(), 1)
            &&& is_confined_process(step, p.instructions, p.a)
        }),
{
    let step = arm_step(Seq::empty(), decided);
    let p = process_exit_piece();
    assert(process_described(process_exit_piece().instructions, process_exit_descs())) by (compute);
    assert(process_ranked_looking(process_exit_descs(), exit_rank(), 4)) by (compute);
    assert(begins_count(process_exit_piece().begins, 4) == 0) by (compute);
    lemma_arm_exit_means(Seq::empty(), decided);
    assert(process_meant(step, p.instructions, process_exit_descs()[0]));
    assert forall|i: int| 0 <= i < p.looks.len() implies !looks_at(p, i) by {}
    process_described_is_confined(step, p.instructions, p.a, process_exit_descs());
}

/// THE COPIED PIECES' HYPOTHESES HOLD OF `add x0, x1, x2` (an integer row's word, row 93, writing x0), copied for guest
/// address 0x401000 in window 0x6_0000_0000, on a chip that lacks nothing; and so its piece is confined.
pub proof fn the_copied_piece_s_hypotheses_hold(decided: Decided)
    ensures
        ({
            let a = Allowed { length: 20, ..exit_place() };
            &&& is_integer_row_word(0x8b02_0020u32)
            &&& rd_of(0x8b02_0020u32) != frame_register()
            &&& in_reach(a, 0x40_1000)
            &&& is_confined(arm_step(Seq::empty(), decided), copied(0x8b02_0020u32, exit_slot(a, 0x40_1004) as u64), a)
        }),
{
    let a = Allowed { length: 20, ..exit_place() };
    assert(!row_is_branch(93) && 0x8b02_0020u32 & row_fixed(93).mask == row_fixed(93).value && 93 < row_count()) by (compute_only);
    vstd::arithmetic::power2::lemma2_to64();
    assert(vstd::arithmetic::power2::pow2(0) == 1 && vstd::arithmetic::power2::pow2(5) == 32);
    assert(0x8b02_0020int / (vstd::arithmetic::power2::pow2(0) as int) == 0x8b02_0020int);
    assert(0x8b02_0020int % (vstd::arithmetic::power2::pow2(5) as int) == 0);
    assert(rd_field().value(0x8b02_0020u32) == 0);
    copied_register_only_is_confined_under_arm(Seq::empty(), decided, 0x8b02_0020u32, a, 0x40_1000);
}

} // verus!
