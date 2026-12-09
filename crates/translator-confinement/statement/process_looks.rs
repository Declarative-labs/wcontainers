//! THE PROCESS WAY'S LOOK BOUND INSIDE A PIECE ([`process_looks_within`], process.rs): a described process piece whose
//! every loop passes a look in the code begins at most as many guest instructions between two looks as it translates,
//! while its run stays in the piece.
//!
//! Each process block moves inside its piece as an in-process block does ([`as_desc`]: the same words owned, the same
//! places gone on to, interrupt.rs `goes_to`), so the ranks are interrupt.rs's (`desc_ranked`, decidable over the
//! description; `tests/process_compose.rs` finds them) and so is the count (`begun_upto`). What is the process way's
//! own is [`lemma_process_moves`]: a step goes where `goes_to` says, from what the words mean.
//!
//! WHAT IT TAKES ON TRUST, beside process_compose.rs's: the look in the code (interrupt.rs's trust (1) and (2): the flag
//! set once the interrupter is used, and a look finding it set leaving the piece), and what the translator's own Rust
//! decides of each piece (`begins`, `looks`, `guest`). Across pieces nothing is proven: a run that leaves through a
//! slot enters the next piece with no look unless whoever enters it makes one.

use super::*;
use super::meaning::*;
use super::copy::*;
use super::branch::*;
use super::compose::*;
use super::interrupt::*;
use super::process::*;
use super::process_compose::*;

verus! {

broadcast use super::meaning::lemma_branch_to_low;

/// The in-process block that owns the same words and goes on to the same places as process block `d`.
pub open spec fn as_desc(d: ProcessDesc) -> Desc {
    match d {
        ProcessDesc::Straight { j } => Desc::Register { j, rd: 31, sp: false, bb: 24, cut: 31 },
        ProcessDesc::Either { j, by } => Desc::Either { j, by, bb: 24, cut: 31 },
        ProcessDesc::Branch { j, by } => Desc::Branch { j, by, bb: 24, cut: 31 },
        ProcessDesc::Stop { j } => Desc::Stop { j },
        ProcessDesc::Exit { j, .. } => Desc::Exit { j, guest: 0 },
        ProcessDesc::Call { j, e } => Desc::Call { j, code: e },
        ProcessDesc::Resume { j, e } => Desc::Resume { j, code: e, bb: 24, cut: 31 },
        ProcessDesc::Jump { j, link, .. } => Desc::TableJump { j, link },
        ProcessDesc::Switch { j, t, k } => Desc::ByteSwitch { j, n: 0, t, k, bb: 24 },
    }
}

/// [`as_desc`]'S STRAIGHT BLOCK READS AS ANY REGISTER BLOCK: the words it owns, where it goes and how it ranks do not
/// read the register block's `rd` or `sp`, so the 31 and `false` it names stand for every choice (they are what a
/// process straight block writes: no general register, not the stack pointer).
proof fn lemma_straight_block_names_no_register(a: Allowed, rank: Seq<int>, j: int, rd: int, sp: bool, i: int, t: int)
    ensures
        block_of(a, Desc::Register { j, rd, sp, bb: 24, cut: 31 }) == block_of(a, as_desc(ProcessDesc::Straight { j })),
        goes_to(Desc::Register { j, rd, sp, bb: 24, cut: 31 }, i, t) == goes_to(as_desc(ProcessDesc::Straight { j }), i, t),
        desc_ranked(rank, Desc::Register { j, rd, sp, bb: 24, cut: 31 }) == desc_ranked(rank, as_desc(ProcessDesc::Straight { j })),
{
}

pub open spec fn process_descs_ranked(rank: Seq<int>, descs: Seq<ProcessDesc>, k: int) -> bool
    decreases k,
{
    if k <= 0 { true } else { desc_ranked(rank, as_desc(descs[k - 1])) && process_descs_ranked(rank, descs, k - 1) }
}

/// EVERY LOOP OF THE PIECE PASSES A LOOK (interrupt.rs `ranked_looking`, of the process blocks).
pub open spec fn process_ranked_looking(descs: Seq<ProcessDesc>, rank: Seq<int>, len: int) -> bool {
    &&& rank.len() == len
    &&& process_descs_ranked(rank, descs, descs.len() as int)
}

proof fn lemma_process_descs_ranked(rank: Seq<int>, descs: Seq<ProcessDesc>, k: int, b: int)
    requires
        process_descs_ranked(rank, descs, k),
        0 <= b < k <= descs.len(),
    ensures
        desc_ranked(rank, as_desc(descs[b])),
    decreases k,
{
    if b < k - 1 {
        lemma_process_descs_ranked(rank, descs, k - 1, b);
    }
}

/// A word a process block owns, its in-process counterpart owns.
proof fn lemma_same_words(a: Allowed, d: ProcessDesc, i: int)
    requires
        (process_block_of(a, d).owns)(i),
    ensures
        (block_of(a, as_desc(d)).owns)(i),
{
}

/// A described piece's blocks hold, the first entered at the first word with what the entry rule gives.
pub proof fn lemma_process_blocks_hold(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<ProcessDesc>)
    requires
        process_placed(a, instructions),
        process_described(instructions, descs),
        process_all_meant(step, instructions, descs),
    ensures
        process_blocks_of(a, descs).len() > 0 && process_blocks_of(a, descs)[0].entry == 0,
        forall|m: Machine| entered_process(a, m) ==> #[trigger] (process_blocks_of(a, descs)[0].needs)(m),
        forall|b: int| 0 <= b < process_blocks_of(a, descs).len() ==> #[trigger] block_holds_process(step, instructions, a, process_blocks_of(a, descs), b),
{
    let blocks = process_blocks_of(a, descs);
    assert forall|b: int| 0 <= b < blocks.len() implies #[trigger] block_holds_process(step, instructions, a, blocks, b) by {
        lemma_process_shapes(instructions, descs, descs.len() as int, b);
        assert(process_meant(step, instructions, descs[b]));
        lemma_process_block(step, instructions, a, descs, b);
    }
    assert(blocks[0] == process_block_of(a, descs[0]));
    assert forall|m: Machine| entered_process(a, m) implies #[trigger] (blocks[0].needs)(m) by {
        assert(kept(a, m));
    }
}

/// Every block holding alone, the run is somewhere after any number of steps: some block owns its word and its
/// invariant holds.
pub proof fn lemma_process_somewhere(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    blocks: Seq<Block>,
    start: Machine,
    n: nat,
)
    requires
        blocks.len() > 0 && blocks[0].entry == 0,
        forall|m: Machine| entered_process(a, m) ==> #[trigger] (blocks[0].needs)(m),
        forall|b: int| 0 <= b < blocks.len() ==> #[trigger] block_holds_process(step, instructions, a, blocks, b),
        entered_process(a, start),
    ensures
        runs(a, run(step, instructions, a, start, n)) ==> somewhere(blocks, a, run(step, instructions, a, start, n)),
{
    let inv = |m: Machine| somewhere(blocks, a, m);
    assert forall|m: Machine| entered_process(a, m) && runs(a, m) implies #[trigger] inv(m) by {
        assert(block_holds_process(step, instructions, a, blocks, 0));
        assert((blocks[0].needs)(m));
        assert(index(a, m.pc) == 0);
        assert((blocks[0].inv)(m));
    }
    assert forall|m: Machine| #[trigger] inv(m) && runs(a, m) && runs(a, step(m, word_at(instructions, a, m.pc)).after)
        implies inv(step(m, word_at(instructions, a, m.pc)).after) by {
        let b = choose|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, m.pc)) && #[trigger] (blocks[b].inv)(m);
        assert(block_holds_process(step, instructions, a, blocks, b));
        assert(steps_within_process(step, instructions, a, blocks, b, m));
        let s = step(m, word_at(instructions, a, m.pc));
        if !((blocks[b].owns)(index(a, s.after.pc)) && (blocks[b].inv)(s.after)) {
            let c = choose|c: int| 0 <= c < blocks.len() && blocks[c].entry == index(a, s.after.pc) && #[trigger] (blocks[c].needs)(s.after);
            assert(block_holds_process(step, instructions, a, blocks, c));
            assert((blocks[c].inv)(s.after));
        }
    }
    lemma_process_holds(step, instructions, a, inv, start, n);
}

/// THE MOVES OF A PROCESS BLOCK: a step from a word block `b` owns, where its invariant holds, that stays in the piece
/// goes where interrupt.rs `goes_to` says of its in-process counterpart.
pub proof fn lemma_process_moves(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<ProcessDesc>, b: int, m: Machine)
    requires
        process_placed(a, instructions),
        process_described(instructions, descs),
        process_all_meant(step, instructions, descs),
        0 <= b < descs.len(),
        runs(a, m),
        (process_block_of(a, descs[b]).owns)(index(a, m.pc)),
        (process_block_of(a, descs[b]).inv)(m),
    ensures
        ({
            let after = step(m, word_at(instructions, a, m.pc)).after;
            runs(a, after) ==> goes_to(as_desc(descs[b]), index(a, m.pc), index(a, after.pc))
        }),
{
    lemma_process_shapes(instructions, descs, descs.len() as int, b);
    assert(process_meant(step, instructions, descs[b]));
    let i = index(a, m.pc);
    assert(m.pc as int == a.code + 4 * i);
    assert(word_at(instructions, a, m.pc) == instructions[i]);
    let s = step(m, instructions[i]);
    let after = s.after;
    match descs[b] {
        ProcessDesc::Straight { j } => {},
        ProcessDesc::Either { j, by } => {
            super::model::lemma_either_near(step, instructions[j], by);
            assert(0 <= m.pc + by < 0x100_0000_0000_0000);
            if runs(a, after) && after.pc != (m.pc + 4) as u64 {
                assert(after.pc as int == a.code + 4 * (j + by / 4));
            }
        },
        ProcessDesc::Branch { j, by } => {
            super::model::lemma_branch_near(step, instructions[j], by);
            assert(0 <= m.pc + by < 0x100_0000_0000_0000);
            assert(after.pc as int == a.code + 4 * (j + by / 4));
        },
        ProcessDesc::Stop { j } => {},
        ProcessDesc::Exit { j, slot } => {
            let sl = slot as u64;
            lemma_moves_build(sl);
            let o = i - j;
            assert(instructions[i] == instructions.subrange(j, j + 4)[o]);
            if o == 0 {
                assert(instructions[i] == movz_x23(sl & 0xffff, 0));
            } else if o == 1 {
                assert(instructions[i] == movk_x23((sl >> 16u64) & 0xffff, 1));
            } else if o == 2 {
                assert(instructions[i] == movk_x23((sl >> 32u64) & 0xffff, 2));
            } else {
                assert(instructions[i] == BR_X23);
                assert(after.pc == sl);
            }
        },
        ProcessDesc::Call { j, e } | ProcessDesc::Resume { j, e } => {
            let entry = process_entry(e);
            lemma_moves_build(entry);
            lemma_entry(e);
            let o = i - j;
            assert(instructions[i] == instructions.subrange(j, j + 5)[o]);
            if o == 0 {
                assert(instructions[i] == STR_X30_FRAME);
            } else if o == 1 {
                assert(instructions[i] == movz_x30(entry & 0xffff, 0));
            } else if o == 2 {
                assert(instructions[i] == movk_x30((entry >> 16u64) & 0xffff, 1));
            } else if o == 3 {
                assert(instructions[i] == movk_x30((entry >> 32u64) & 0xffff, 2));
            } else {
                assert(instructions[i] == BLR_X30);
                assert(m.x[30] == entry);
            }
        },
        ProcessDesc::Jump { j, n, link } => {
            let o = i - j;
            if o < 3 {
                assert(instructions[i] == instructions.subrange(j, j + 3)[o]);
            } else if o == 3 + link_len(link) {
                assert(instructions[i] == BR_X23);
                assert(after.pc == m.x[23]);
            }
        },
        ProcessDesc::Switch { j, t, k } => {
            let o = i - j;
            if o == 0 {
                assert(goes_on(step, instructions[i], frame_register()));
            } else if o <= k {
                assert(goes_on(step, instructions[i], t));
            } else if o == k + 1 {
                assert(instructions[i] == ADR_X23_12);
            } else if o == k + 2 {
                assert(instructions[i] == add_x23_index(t));
            } else {
                assert(instructions[i] == BR_X23);
                assert(after.pc as int == a.code + 4 * (j + k + 4 + m.x[t]));
            }
        },
    }
}

/// One step of a run of a described, ranked piece onto a word of the piece that is not a look goes up in rank.
proof fn lemma_process_step_rises(
    step: spec_fn(Machine, u32) -> Stepped,
    p: Piece,
    descs: Seq<ProcessDesc>,
    rank: Seq<int>,
    start: Machine,
    n: nat,
)
    requires
        process_placed(p.a, p.instructions),
        process_described(p.instructions, descs),
        process_all_meant(step, p.instructions, descs),
        rank.len() == p.instructions.len(),
        process_descs_ranked(rank, descs, descs.len() as int),
        entered_process(p.a, start),
        runs(p.a, run(step, p.instructions, p.a, start, n)),
        runs(p.a, run(step, p.instructions, p.a, start, n + 1)),
        rank[index(p.a, run(step, p.instructions, p.a, start, n + 1).pc)] >= 0,
    ensures
        rank[index(p.a, run(step, p.instructions, p.a, start, n).pc)] < rank[index(p.a, run(step, p.instructions, p.a, start, n + 1).pc)],
{
    let (instructions, a) = (p.instructions, p.a);
    let before = run(step, instructions, a, start, n);
    let blocks = process_blocks_of(a, descs);
    lemma_process_blocks_hold(step, instructions, a, descs);
    lemma_process_somewhere(step, instructions, a, blocks, start, n);
    let b = choose|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, before.pc)) && #[trigger] (blocks[b].inv)(before);
    assert(blocks[b] == process_block_of(a, descs[b]));
    lemma_process_moves(step, instructions, a, descs, b, before);
    let after = run(step, instructions, a, start, n + 1);
    let i = index(a, before.pc);
    let t = index(a, after.pc);
    lemma_process_descs_ranked(rank, descs, descs.len() as int, b);
    lemma_same_words(a, descs[b], i);
    lemma_desc_ranked(a, rank, as_desc(descs[b]), i, t);
}

/// The hypotheses of [`process_guest_instructions_between_looks`].
pub open spec fn process_looking_ranked(step: spec_fn(Machine, u32) -> Stepped, p: Piece, descs: Seq<ProcessDesc>, rank: Seq<int>, bound: nat) -> bool {
    &&& process_placed(p.a, p.instructions)
    &&& process_described(p.instructions, descs)
    &&& process_all_meant(step, p.instructions, descs)
    &&& process_ranked_looking(descs, rank, p.instructions.len() as int)
    &&& looks_ranked(p, rank)
    &&& begins_fit(p)
    &&& p.guest <= bound
}

/// Every point of the run has begun no more guest instructions since its last look than the piece has words that
/// begin one and rank at most where it stands: a look starts the count at a word that begins, and every other step
/// goes up in rank.
proof fn lemma_process_begun(step: spec_fn(Machine, u32) -> Stepped, p: Piece, descs: Seq<ProcessDesc>, rank: Seq<int>, bound: nat, start: Machine, n: nat)
    requires
        process_looking_ranked(step, p, descs, rank, bound),
        entered_process(p.a, start),
    ensures
        ({
            let now = run(step, p.instructions, p.a, start, n);
            runs(p.a, now) ==> process_since_look(step, p, start, n)
                <= begun_upto(p, rank, rank[index(p.a, now.pc)], p.instructions.len() as int)
        }),
    decreases n,
{
    let now = run(step, p.instructions, p.a, start, n);
    let len = p.instructions.len() as int;
    if runs(p.a, now) {
        let i = index(p.a, now.pc);
        if n == 0 {
            assert(i == 0);
            lemma_begun_one(p, rank, rank[i], len, i);
        } else {
            lemma_process_begun(step, p, descs, rank, bound, start, (n - 1) as nat);
            let before = run(step, p.instructions, p.a, start, (n - 1) as nat);
            assert(runs(p.a, before));
            assert(now == step(before, word_at(p.instructions, p.a, before.pc)).after);
            if looks_at(p, i) {
                lemma_begun_one(p, rank, rank[i], len, i);
            } else {
                assert(!(rank[i] < 0));
                lemma_process_step_rises(step, p, descs, rank, start, (n - 1) as nat);
                let h = index(p.a, before.pc);
                if begins_at(p, i) {
                    lemma_begun_one_more(p, rank, rank[h], rank[i], len, i);
                } else {
                    lemma_begun_more(p, rank, rank[h], rank[i], len);
                }
            }
        }
    }
}

/// THE PROCESS WAY'S BOUND INSIDE A PIECE: a described piece whose every loop passes a look, translating at most
/// `bound` guest instructions, begins at most `bound` of them between two looks while its run stays in the piece.
pub proof fn process_guest_instructions_between_looks(step: spec_fn(Machine, u32) -> Stepped, p: Piece, descs: Seq<ProcessDesc>, rank: Seq<int>, bound: nat)
    requires
        process_looking_ranked(step, p, descs, rank, bound),
    ensures
        process_looks_within(step, p, bound),
{
    assert forall|start: Machine, n: nat|
        #![trigger run(step, p.instructions, p.a, start, n)]
        entered_process(p.a, start) && runs(p.a, run(step, p.instructions, p.a, start, n))
            implies process_since_look(step, p, start, n) <= bound by {
        lemma_process_begun(step, p, descs, rank, bound, start, n);
        let len = p.instructions.len() as int;
        let r = rank[index(p.a, run(step, p.instructions, p.a, start, n).pc)];
        lemma_begun_within_all(p, rank, r, len);
        lemma_begun_fits(p, len);
    }
}

/// A look at step `t` of a run of the piece: its entry, or a step onto a look in the code.
pub open spec fn process_looked_at(step: spec_fn(Machine, u32) -> Stepped, p: Piece, start: Machine, t: nat) -> bool {
    t == 0 || {
        let before = run(step, p.instructions, p.a, start, (t - 1) as nat);
        let after = step(before, word_at(p.instructions, p.a, before.pc)).after;
        runs(p.a, before) && runs(p.a, after) && looks_at(p, (after.pc as int - p.a.code) / 4)
    }
}

/// The guest instructions a run of the piece begins at the steps after `t` up to `n`: a step that stays in the piece
/// onto a word where an execution of one begins.
pub open spec fn process_begun_between(step: spec_fn(Machine, u32) -> Stepped, p: Piece, start: Machine, t: nat, n: nat) -> nat
    decreases n,
{
    if n <= t {
        0
    } else {
        let before = run(step, p.instructions, p.a, start, (n - 1) as nat);
        let after = step(before, word_at(p.instructions, p.a, before.pc)).after;
        process_begun_between(step, p, start, t, (n - 1) as nat)
            + if runs(p.a, before) && runs(p.a, after) && begins_at(p, (after.pc as int - p.a.code) / 4) { 1nat } else { 0nat }
    }
}

/// WHAT THE PROCESS WAY'S BOUND GIVES: in a run of the piece within `bound` guest instructions of its looks, at every
/// step it goes on to there is an earlier step `t` with a look (its entry or a look in the code) after which it has
/// begun fewer than `bound` more guest instructions, and no look after it.
pub proof fn lemma_process_looked_within(step: spec_fn(Machine, u32) -> Stepped, p: Piece, bound: nat, start: Machine, n: nat)
    requires
        process_looks_within(step, p, bound),
        entered_process(p.a, start),
        runs(p.a, run(step, p.instructions, p.a, start, n)),
    ensures
        exists|t: nat| t <= n && #[trigger] process_looked_at(step, p, start, t)
            && process_begun_between(step, p, start, t, n) < bound
            && forall|u: nat| t < u <= n ==> !#[trigger] process_looked_at(step, p, start, u),
{
    let t = lemma_last_process_look(step, p, start, n);
    assert(process_since_look(step, p, start, n) <= bound);
    assert(process_looked_at(step, p, start, t));
}

/// The last look up to step `n`, after which `process_since_look` counts the one it begins and every one begun since.
proof fn lemma_last_process_look(step: spec_fn(Machine, u32) -> Stepped, p: Piece, start: Machine, n: nat) -> (t: nat)
    ensures
        t <= n,
        process_looked_at(step, p, start, t),
        process_since_look(step, p, start, n) == 1 + process_begun_between(step, p, start, t, n),
        forall|u: nat| t < u <= n ==> !#[trigger] process_looked_at(step, p, start, u),
    decreases n,
{
    if n == 0 {
        0
    } else if process_looked_at(step, p, start, n) {
        n
    } else {
        let t = lemma_last_process_look(step, p, start, (n - 1) as nat);
        assert(process_begun_between(step, p, start, t, n) == process_begun_between(step, p, start, t, (n - 1) as nat)
            + if ({
                let before = run(step, p.instructions, p.a, start, (n - 1) as nat);
                let after = step(before, word_at(p.instructions, p.a, before.pc)).after;
                runs(p.a, before) && runs(p.a, after) && begins_at(p, (after.pc as int - p.a.code) / 4)
            }) { 1nat } else { 0nat });
        t
    }
}

/// `b .`, which goes to itself; any other word ends the run.
pub open spec fn self_branch_step(m: Machine, w: u32) -> Stepped {
    if w == 0x1400_0000u32 {
        Stepped { after: m, accesses: Seq::empty(), system_call: false }
    } else {
        Stepped { after: Machine { ended: true, ..m }, accesses: Seq::empty(), system_call: false }
    }
}

/// A piece of `b .` alone, translating one guest instruction, with no look in the code.
pub open spec fn self_branch_piece() -> Piece {
    Piece {
        instructions: seq![0x1400_0000u32],
        a: Allowed { length: 4, ..super::plants::place() },
        guest: 1,
        begins: seq![false],
        looks: seq![false],
    }
}

/// THE COUNT CARRIES WEIGHT: a loop that passes no look begins its one guest instruction again at its second step,
/// so the bound of one does not hold of it.
proof fn a_loop_with_no_look_begins_again_in_process()
    ensures
        !process_looks_within(|m: Machine, w: u32| self_branch_step(m, w), self_branch_piece(), 1),
{
    let step = |m: Machine, w: u32| self_branch_step(m, w);
    let p = self_branch_piece();
    let start = super::plants::start();
    assert(entered_process(p.a, start));
    assert(run(step, p.instructions, p.a, start, 0) == start);
    assert(word_at(p.instructions, p.a, start.pc) == 0x1400_0000u32);
    assert(run(step, p.instructions, p.a, start, 1) == start);
    assert(runs(p.a, start));
    assert(step(start, 0x1400_0000u32).after == start);
    assert((start.pc as int - p.a.code) / 4 == 0);
    assert(!looks_at(p, 0));
    assert(begins_at(p, 0));
    assert(process_since_look(step, p, start, 0) == 1);
    assert(process_since_look(step, p, start, 1) == process_since_look(step, p, start, 0) + 1);
    assert(process_since_look(step, p, start, 1) == 2);
}

/// THE RANK PINS: the ranks `tests/process_compose.rs` finds for the pins of process_compose.rs, each one
/// `process_ranked_looking` accepts.
proof fn pin_ranked_add() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Exit { j: 1, slot: 0x400001004010 }], seq![0, 1, 2, 3, 4], 5)) by (compute); }
proof fn pin_ranked_load() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Either { j: 1, by: 24 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Exit { j: 3, slot: 0x400001004010 }, ProcessDesc::Straight { j: 7 }, ProcessDesc::Straight { j: 8 }, ProcessDesc::Either { j: 9, by: 8 }, ProcessDesc::Branch { j: 10, by: -32 }, ProcessDesc::Straight { j: 11 }, ProcessDesc::Straight { j: 12 }, ProcessDesc::Straight { j: 13 }, ProcessDesc::Straight { j: 14 }, ProcessDesc::Branch { j: 15, by: -52 }], seq![0, 1, 11, 12, 13, 14, 15, 2, 3, 4, 5, 6, 7, 8, 9, 10], 16)) by (compute); }
proof fn pin_ranked_branch() { assert(process_ranked_looking(seq![ProcessDesc::Exit { j: 0, slot: 0x400001004020 }], seq![0, 1, 2, 3], 4)) by (compute); }
proof fn pin_ranked_counted_loop() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Either { j: 1, by: 36 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Either { j: 5, by: -20 }, ProcessDesc::Exit { j: 6, slot: 0x400001004030 }, ProcessDesc::Exit { j: 10, slot: 0x400001004000 }], seq![-1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 3, 2, 1, 0], 18)) by (compute); }
proof fn pin_ranked_system_call() { assert(process_ranked_looking(seq![ProcessDesc::Branch { j: 0, by: 20 }, ProcessDesc::Call { j: 5, e: 2 }], seq![6, 5, 4, 3, 2, 7, 8, 9, 10, 11, 1, 0], 12)) by (compute); }
proof fn pin_ranked_jump() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Either { j: 2, by: 20 }, ProcessDesc::Jump { j: 3, n: 5, link: false }, ProcessDesc::Branch { j: 7, by: 4 }, ProcessDesc::Call { j: 8, e: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 1, 0], 15)) by (compute); }
proof fn pin_ranked_call() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Straight { j: 5 }, ProcessDesc::Straight { j: 6 }, ProcessDesc::Straight { j: 7 }, ProcessDesc::Either { j: 8, by: 8 }, ProcessDesc::Branch { j: 9, by: 8 }, ProcessDesc::Branch { j: 10, by: 28 }, ProcessDesc::Straight { j: 11 }, ProcessDesc::Either { j: 12, by: 48 }, ProcessDesc::Jump { j: 13, n: 5, link: false }, ProcessDesc::Resume { j: 17, e: 8 }, ProcessDesc::Straight { j: 22 }, ProcessDesc::Branch { j: 23, by: -48 }, ProcessDesc::Branch { j: 24, by: 4 }, ProcessDesc::Call { j: 25, e: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 20, 21, 22, 23, 24, 25, 13, 14, 15, 16, 17, 18, 19, 26, 27, 28, 29, 30, 31, 1, 0], 32)) by (compute); }
proof fn pin_ranked_return() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Either { j: 5, by: 8 }, ProcessDesc::Branch { j: 6, by: 8 }, ProcessDesc::Branch { j: 7, by: 28 }, ProcessDesc::Straight { j: 8 }, ProcessDesc::Either { j: 9, by: 48 }, ProcessDesc::Jump { j: 10, n: 30, link: false }, ProcessDesc::Resume { j: 14, e: 8 }, ProcessDesc::Straight { j: 19 }, ProcessDesc::Branch { j: 20, by: -48 }, ProcessDesc::Branch { j: 21, by: 4 }, ProcessDesc::Call { j: 22, e: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 17, 18, 19, 20, 21, 22, 10, 11, 12, 13, 14, 15, 16, 23, 24, 25, 26, 27, 28, 1, 0], 29)) by (compute); }
proof fn pin_ranked_jump_withheld() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Either { j: 3, by: 24 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Jump { j: 5, n: 23, link: false }, ProcessDesc::Branch { j: 9, by: 4 }, ProcessDesc::Call { j: 10, e: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 1, 0], 17)) by (compute); }
proof fn pin_ranked_return_zero() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Either { j: 5, by: 8 }, ProcessDesc::Branch { j: 6, by: 8 }, ProcessDesc::Branch { j: 7, by: 28 }, ProcessDesc::Straight { j: 8 }, ProcessDesc::Either { j: 9, by: 48 }, ProcessDesc::Jump { j: 10, n: 31, link: false }, ProcessDesc::Resume { j: 14, e: 8 }, ProcessDesc::Straight { j: 19 }, ProcessDesc::Branch { j: 20, by: -48 }, ProcessDesc::Branch { j: 21, by: 4 }, ProcessDesc::Call { j: 22, e: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 17, 18, 19, 20, 21, 22, 10, 11, 12, 13, 14, 15, 16, 23, 24, 25, 26, 27, 28, 1, 0], 29)) by (compute); }
proof fn pin_ranked_stack_alignment() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Either { j: 3, by: 24 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Exit { j: 5, slot: 0x400001004010 }, ProcessDesc::Straight { j: 9 }, ProcessDesc::Straight { j: 10 }, ProcessDesc::Either { j: 11, by: 8 }, ProcessDesc::Stop { j: 12 }, ProcessDesc::Straight { j: 13 }, ProcessDesc::Straight { j: 14 }, ProcessDesc::Straight { j: 15 }, ProcessDesc::Straight { j: 16 }, ProcessDesc::Straight { j: 17 }, ProcessDesc::Branch { j: 18, by: -56 }], seq![0, 1, 2, 3, 14, 15, 16, 17, 18, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13], 19)) by (compute); }
proof fn pin_ranked_switch() { assert(process_ranked_looking(seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Switch { j: 4, t: 2, k: 1 }, ProcessDesc::Branch { j: 9, by: 1024 }, ProcessDesc::Branch { j: 10, by: 1020 }, ProcessDesc::Branch { j: 11, by: 1016 }, ProcessDesc::Branch { j: 12, by: 1012 }, ProcessDesc::Branch { j: 13, by: 1008 }, ProcessDesc::Branch { j: 14, by: 1004 }, ProcessDesc::Branch { j: 15, by: 1000 }, ProcessDesc::Branch { j: 16, by: 996 }, ProcessDesc::Branch { j: 17, by: 992 }, ProcessDesc::Branch { j: 18, by: 988 }, ProcessDesc::Branch { j: 19, by: 984 }, ProcessDesc::Branch { j: 20, by: 980 }, ProcessDesc::Branch { j: 21, by: 976 }, ProcessDesc::Branch { j: 22, by: 972 }, ProcessDesc::Branch { j: 23, by: 968 }, ProcessDesc::Branch { j: 24, by: 964 }, ProcessDesc::Branch { j: 25, by: 960 }, ProcessDesc::Branch { j: 26, by: 956 }, ProcessDesc::Branch { j: 27, by: 952 }, ProcessDesc::Branch { j: 28, by: 948 }, ProcessDesc::Branch { j: 29, by: 944 }, ProcessDesc::Branch { j: 30, by: 940 }, ProcessDesc::Branch { j: 31, by: 936 }, ProcessDesc::Branch { j: 32, by: 932 }, ProcessDesc::Branch { j: 33, by: 928 }, ProcessDesc::Branch { j: 34, by: 924 }, ProcessDesc::Branch { j: 35, by: 920 }, ProcessDesc::Branch { j: 36, by: 916 }, ProcessDesc::Branch { j: 37, by: 912 }, ProcessDesc::Branch { j: 38, by: 908 }, ProcessDesc::Branch { j: 39, by: 904 }, ProcessDesc::Branch { j: 40, by: 900 }, ProcessDesc::Branch { j: 41, by: 896 }, ProcessDesc::Branch { j: 42, by: 892 }, ProcessDesc::Branch { j: 43, by: 888 }, ProcessDesc::Branch { j: 44, by: 884 }, ProcessDesc::Branch { j: 45, by: 880 }, ProcessDesc::Branch { j: 46, by: 876 }, ProcessDesc::Branch { j: 47, by: 872 }, ProcessDesc::Branch { j: 48, by: 868 }, ProcessDesc::Branch { j: 49, by: 864 }, ProcessDesc::Branch { j: 50, by: 860 }, ProcessDesc::Branch { j: 51, by: 856 }, ProcessDesc::Branch { j: 52, by: 852 }, ProcessDesc::Branch { j: 53, by: 848 }, ProcessDesc::Branch { j: 54, by: 844 }, ProcessDesc::Branch { j: 55, by: 840 }, ProcessDesc::Branch { j: 56, by: 836 }, ProcessDesc::Branch { j: 57, by: 832 }, ProcessDesc::Branch { j: 58, by: 828 }, ProcessDesc::Branch { j: 59, by: 824 }, ProcessDesc::Branch { j: 60, by: 820 }, ProcessDesc::Branch { j: 61, by: 816 }, ProcessDesc::Branch { j: 62, by: 812 }, ProcessDesc::Branch { j: 63, by: 808 }, ProcessDesc::Branch { j: 64, by: 804 }, ProcessDesc::Branch { j: 65, by: 800 }, ProcessDesc::Branch { j: 66, by: 796 }, ProcessDesc::Branch { j: 67, by: 792 }, ProcessDesc::Branch { j: 68, by: 788 }, ProcessDesc::Branch { j: 69, by: 784 }, ProcessDesc::Branch { j: 70, by: 780 }, ProcessDesc::Branch { j: 71, by: 776 }, ProcessDesc::Branch { j: 72, by: 772 }, ProcessDesc::Branch { j: 73, by: 768 }, ProcessDesc::Branch { j: 74, by: 764 }, ProcessDesc::Branch { j: 75, by: 760 }, ProcessDesc::Branch { j: 76, by: 756 }, ProcessDesc::Branch { j: 77, by: 752 }, ProcessDesc::Branch { j: 78, by: 748 }, ProcessDesc::Branch { j: 79, by: 744 }, ProcessDesc::Branch { j: 80, by: 740 }, ProcessDesc::Branch { j: 81, by: 736 }, ProcessDesc::Branch { j: 82, by: 732 }, ProcessDesc::Branch { j: 83, by: 728 }, ProcessDesc::Branch { j: 84, by: 724 }, ProcessDesc::Branch { j: 85, by: 720 }, ProcessDesc::Branch { j: 86, by: 716 }, ProcessDesc::Branch { j: 87, by: 712 }, ProcessDesc::Branch { j: 88, by: 708 }, ProcessDesc::Branch { j: 89, by: 704 }, ProcessDesc::Branch { j: 90, by: 700 }, ProcessDesc::Branch { j: 91, by: 696 }, ProcessDesc::Branch { j: 92, by: 692 }, ProcessDesc::Branch { j: 93, by: 688 }, ProcessDesc::Branch { j: 94, by: 684 }, ProcessDesc::Branch { j: 95, by: 680 }, ProcessDesc::Branch { j: 96, by: 676 }, ProcessDesc::Branch { j: 97, by: 672 }, ProcessDesc::Branch { j: 98, by: 668 }, ProcessDesc::Branch { j: 99, by: 664 }, ProcessDesc::Branch { j: 100, by: 660 }, ProcessDesc::Branch { j: 101, by: 656 }, ProcessDesc::Branch { j: 102, by: 652 }, ProcessDesc::Branch { j: 103, by: 648 }, ProcessDesc::Branch { j: 104, by: 644 }, ProcessDesc::Branch { j: 105, by: 640 }, ProcessDesc::Branch { j: 106, by: 636 }, ProcessDesc::Branch { j: 107, by: 632 }, ProcessDesc::Branch { j: 108, by: 628 }, ProcessDesc::Branch { j: 109, by: 624 }, ProcessDesc::Branch { j: 110, by: 620 }, ProcessDesc::Branch { j: 111, by: 616 }, ProcessDesc::Branch { j: 112, by: 612 }, ProcessDesc::Branch { j: 113, by: 608 }, ProcessDesc::Branch { j: 114, by: 604 }, ProcessDesc::Branch { j: 115, by: 600 }, ProcessDesc::Branch { j: 116, by: 596 }, ProcessDesc::Branch { j: 117, by: 592 }, ProcessDesc::Branch { j: 118, by: 588 }, ProcessDesc::Branch { j: 119, by: 584 }, ProcessDesc::Branch { j: 120, by: 580 }, ProcessDesc::Branch { j: 121, by: 576 }, ProcessDesc::Branch { j: 122, by: 572 }, ProcessDesc::Branch { j: 123, by: 568 }, ProcessDesc::Branch { j: 124, by: 564 }, ProcessDesc::Branch { j: 125, by: 560 }, ProcessDesc::Branch { j: 126, by: 556 }, ProcessDesc::Branch { j: 127, by: 552 }, ProcessDesc::Branch { j: 128, by: 548 }, ProcessDesc::Branch { j: 129, by: 544 }, ProcessDesc::Branch { j: 130, by: 540 }, ProcessDesc::Branch { j: 131, by: 536 }, ProcessDesc::Branch { j: 132, by: 532 }, ProcessDesc::Branch { j: 133, by: 528 }, ProcessDesc::Branch { j: 134, by: 524 }, ProcessDesc::Branch { j: 135, by: 520 }, ProcessDesc::Branch { j: 136, by: 516 }, ProcessDesc::Branch { j: 137, by: 512 }, ProcessDesc::Branch { j: 138, by: 508 }, ProcessDesc::Branch { j: 139, by: 504 }, ProcessDesc::Branch { j: 140, by: 500 }, ProcessDesc::Branch { j: 141, by: 496 }, ProcessDesc::Branch { j: 142, by: 492 }, ProcessDesc::Branch { j: 143, by: 488 }, ProcessDesc::Branch { j: 144, by: 484 }, ProcessDesc::Branch { j: 145, by: 480 }, ProcessDesc::Branch { j: 146, by: 476 }, ProcessDesc::Branch { j: 147, by: 472 }, ProcessDesc::Branch { j: 148, by: 468 }, ProcessDesc::Branch { j: 149, by: 464 }, ProcessDesc::Branch { j: 150, by: 460 }, ProcessDesc::Branch { j: 151, by: 456 }, ProcessDesc::Branch { j: 152, by: 452 }, ProcessDesc::Branch { j: 153, by: 448 }, ProcessDesc::Branch { j: 154, by: 444 }, ProcessDesc::Branch { j: 155, by: 440 }, ProcessDesc::Branch { j: 156, by: 436 }, ProcessDesc::Branch { j: 157, by: 432 }, ProcessDesc::Branch { j: 158, by: 428 }, ProcessDesc::Branch { j: 159, by: 424 }, ProcessDesc::Branch { j: 160, by: 420 }, ProcessDesc::Branch { j: 161, by: 416 }, ProcessDesc::Branch { j: 162, by: 412 }, ProcessDesc::Branch { j: 163, by: 408 }, ProcessDesc::Branch { j: 164, by: 404 }, ProcessDesc::Branch { j: 165, by: 400 }, ProcessDesc::Branch { j: 166, by: 396 }, ProcessDesc::Branch { j: 167, by: 392 }, ProcessDesc::Branch { j: 168, by: 388 }, ProcessDesc::Branch { j: 169, by: 384 }, ProcessDesc::Branch { j: 170, by: 380 }, ProcessDesc::Branch { j: 171, by: 376 }, ProcessDesc::Branch { j: 172, by: 372 }, ProcessDesc::Branch { j: 173, by: 368 }, ProcessDesc::Branch { j: 174, by: 364 }, ProcessDesc::Branch { j: 175, by: 360 }, ProcessDesc::Branch { j: 176, by: 356 }, ProcessDesc::Branch { j: 177, by: 352 }, ProcessDesc::Branch { j: 178, by: 348 }, ProcessDesc::Branch { j: 179, by: 344 }, ProcessDesc::Branch { j: 180, by: 340 }, ProcessDesc::Branch { j: 181, by: 336 }, ProcessDesc::Branch { j: 182, by: 332 }, ProcessDesc::Branch { j: 183, by: 328 }, ProcessDesc::Branch { j: 184, by: 324 }, ProcessDesc::Branch { j: 185, by: 320 }, ProcessDesc::Branch { j: 186, by: 316 }, ProcessDesc::Branch { j: 187, by: 312 }, ProcessDesc::Branch { j: 188, by: 308 }, ProcessDesc::Branch { j: 189, by: 304 }, ProcessDesc::Branch { j: 190, by: 300 }, ProcessDesc::Branch { j: 191, by: 296 }, ProcessDesc::Branch { j: 192, by: 292 }, ProcessDesc::Branch { j: 193, by: 288 }, ProcessDesc::Branch { j: 194, by: 284 }, ProcessDesc::Branch { j: 195, by: 280 }, ProcessDesc::Branch { j: 196, by: 276 }, ProcessDesc::Branch { j: 197, by: 272 }, ProcessDesc::Branch { j: 198, by: 268 }, ProcessDesc::Branch { j: 199, by: 264 }, ProcessDesc::Branch { j: 200, by: 260 }, ProcessDesc::Branch { j: 201, by: 256 }, ProcessDesc::Branch { j: 202, by: 252 }, ProcessDesc::Branch { j: 203, by: 248 }, ProcessDesc::Branch { j: 204, by: 244 }, ProcessDesc::Branch { j: 205, by: 240 }, ProcessDesc::Branch { j: 206, by: 236 }, ProcessDesc::Branch { j: 207, by: 232 }, ProcessDesc::Branch { j: 208, by: 228 }, ProcessDesc::Branch { j: 209, by: 224 }, ProcessDesc::Branch { j: 210, by: 220 }, ProcessDesc::Branch { j: 211, by: 216 }, ProcessDesc::Branch { j: 212, by: 212 }, ProcessDesc::Branch { j: 213, by: 208 }, ProcessDesc::Branch { j: 214, by: 204 }, ProcessDesc::Branch { j: 215, by: 200 }, ProcessDesc::Branch { j: 216, by: 196 }, ProcessDesc::Branch { j: 217, by: 192 }, ProcessDesc::Branch { j: 218, by: 188 }, ProcessDesc::Branch { j: 219, by: 184 }, ProcessDesc::Branch { j: 220, by: 180 }, ProcessDesc::Branch { j: 221, by: 176 }, ProcessDesc::Branch { j: 222, by: 172 }, ProcessDesc::Branch { j: 223, by: 168 }, ProcessDesc::Branch { j: 224, by: 164 }, ProcessDesc::Branch { j: 225, by: 160 }, ProcessDesc::Branch { j: 226, by: 156 }, ProcessDesc::Branch { j: 227, by: 152 }, ProcessDesc::Branch { j: 228, by: 148 }, ProcessDesc::Branch { j: 229, by: 144 }, ProcessDesc::Branch { j: 230, by: 140 }, ProcessDesc::Branch { j: 231, by: 136 }, ProcessDesc::Branch { j: 232, by: 132 }, ProcessDesc::Branch { j: 233, by: 128 }, ProcessDesc::Branch { j: 234, by: 124 }, ProcessDesc::Branch { j: 235, by: 120 }, ProcessDesc::Branch { j: 236, by: 116 }, ProcessDesc::Branch { j: 237, by: 112 }, ProcessDesc::Branch { j: 238, by: 108 }, ProcessDesc::Branch { j: 239, by: 104 }, ProcessDesc::Branch { j: 240, by: 100 }, ProcessDesc::Branch { j: 241, by: 96 }, ProcessDesc::Branch { j: 242, by: 92 }, ProcessDesc::Branch { j: 243, by: 88 }, ProcessDesc::Branch { j: 244, by: 84 }, ProcessDesc::Branch { j: 245, by: 80 }, ProcessDesc::Branch { j: 246, by: 76 }, ProcessDesc::Branch { j: 247, by: 72 }, ProcessDesc::Branch { j: 248, by: 68 }, ProcessDesc::Branch { j: 249, by: 64 }, ProcessDesc::Branch { j: 250, by: 60 }, ProcessDesc::Branch { j: 251, by: 56 }, ProcessDesc::Branch { j: 252, by: 52 }, ProcessDesc::Branch { j: 253, by: 48 }, ProcessDesc::Branch { j: 254, by: 44 }, ProcessDesc::Branch { j: 255, by: 40 }, ProcessDesc::Branch { j: 256, by: 36 }, ProcessDesc::Branch { j: 257, by: 32 }, ProcessDesc::Branch { j: 258, by: 28 }, ProcessDesc::Branch { j: 259, by: 24 }, ProcessDesc::Branch { j: 260, by: 20 }, ProcessDesc::Branch { j: 261, by: 16 }, ProcessDesc::Branch { j: 262, by: 12 }, ProcessDesc::Branch { j: 263, by: 8 }, ProcessDesc::Branch { j: 264, by: 4 }, ProcessDesc::Straight { j: 265 }, ProcessDesc::Either { j: 266, by: 20 }, ProcessDesc::Jump { j: 267, n: 1, link: false }, ProcessDesc::Branch { j: 271, by: 4 }, ProcessDesc::Call { j: 272, e: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 267, 268, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 1, 0], 279)) by (compute); }

/// THE NEAR MISSES OF THE LOOK: the look's two words, a flip of any bit of its load is no look's load, and a flip of a bit
/// of its `cbnz x23` is a look's test exactly when the bit is in the offset (bits 5 to 23); `tests/process_compose.rs`
/// holds its decomposer to the same verdicts.
proof fn near_look() { assert(look_load() == 0xf9407f97u32 && is_look_test(0xb50000d7u32) && look_load() != 0xf9407f96u32 && look_load() != 0xf9407f95u32 && look_load() != 0xf9407f93u32 && look_load() != 0xf9407f9fu32 && look_load() != 0xf9407f87u32 && look_load() != 0xf9407fb7u32 && look_load() != 0xf9407fd7u32 && look_load() != 0xf9407f17u32 && look_load() != 0xf9407e97u32 && look_load() != 0xf9407d97u32 && look_load() != 0xf9407b97u32 && look_load() != 0xf9407797u32 && look_load() != 0xf9406f97u32 && look_load() != 0xf9405f97u32 && look_load() != 0xf9403f97u32 && look_load() != 0xf940ff97u32 && look_load() != 0xf9417f97u32 && look_load() != 0xf9427f97u32 && look_load() != 0xf9447f97u32 && look_load() != 0xf9487f97u32 && look_load() != 0xf9507f97u32 && look_load() != 0xf9607f97u32 && look_load() != 0xf9007f97u32 && look_load() != 0xf9c07f97u32 && look_load() != 0xf8407f97u32 && look_load() != 0xfb407f97u32 && look_load() != 0xfd407f97u32 && look_load() != 0xf1407f97u32 && look_load() != 0xe9407f97u32 && look_load() != 0xd9407f97u32 && look_load() != 0xb9407f97u32 && look_load() != 0x79407f97u32 && !is_look_test(0xb50000d6u32) && !is_look_test(0xb50000d5u32) && !is_look_test(0xb50000d3u32) && !is_look_test(0xb50000dfu32) && !is_look_test(0xb50000c7u32) && is_look_test(0xb50000f7u32) && is_look_test(0xb5000097u32) && is_look_test(0xb5000057u32) && is_look_test(0xb50001d7u32) && is_look_test(0xb50002d7u32) && is_look_test(0xb50004d7u32) && is_look_test(0xb50008d7u32) && is_look_test(0xb50010d7u32) && is_look_test(0xb50020d7u32) && is_look_test(0xb50040d7u32) && is_look_test(0xb50080d7u32) && is_look_test(0xb50100d7u32) && is_look_test(0xb50200d7u32) && is_look_test(0xb50400d7u32) && is_look_test(0xb50800d7u32) && is_look_test(0xb51000d7u32) && is_look_test(0xb52000d7u32) && is_look_test(0xb54000d7u32) && is_look_test(0xb58000d7u32) && !is_look_test(0xb40000d7u32) && !is_look_test(0xb70000d7u32) && !is_look_test(0xb10000d7u32) && !is_look_test(0xbd0000d7u32) && !is_look_test(0xa50000d7u32) && !is_look_test(0x950000d7u32) && !is_look_test(0xf50000d7u32) && !is_look_test(0x350000d7u32)) by (compute); }

} // verus!
