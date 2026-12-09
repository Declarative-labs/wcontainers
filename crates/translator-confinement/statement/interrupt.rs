//! THE INTERRUPT BOUND (the owner's ruling of 2026-11-28: "an interrupt stops a run" is stated not in time but as
//! "after its interrupter is used, a run executes at most N more guest instructions", each executor stating its N).
//!
//! The look is the executor's ([`since_look`]), and the code's own at the start of every part a branch inside a piece
//! goes back to ([`looks_at`]; THE LOOK IN THE CODE below). Without the code's looks the bound is a property of
//! the pieces: a piece whose run never comes back to a word it ran ([`runs_each_word_once`]) is left within as many
//! steps as it has words ([`leaves_within`]), and then a whole run makes each step within that many steps of its last
//! look ([`whole_run_looks`]). A described piece has that property when its moves inside itself can be ranked: every
//! word a block can go on to inside the piece ([`goes_to`]) has a higher rank ([`ranked`], decidable over the
//! description; `tests/compose.rs` finds the rank).
//!
//! IN GUEST INSTRUCTIONS ([`guest_looks_within`]): each piece carries how many guest instructions it translates and the
//! words other than its first where an execution of one begins; a run begins one where a look lets it in and one at
//! each step onto such a word or back onto the first. [`one_guest_instruction_between_looks`] proves N = 1 for a whole
//! run of described pieces that hold no loop, each translating one guest instruction marked nowhere but its first word:
//! the ranks never let a run come back to the first word.
//!
//! WHAT IT TAKES ON TRUST, beside what [`compose`](super::compose) does (the word meanings, the memory map, the re-entry):
//! (1) The look: the in-process executor reads its flag before every entry of a piece (execution.rs:493, then `enter`
//! at :517), and after a run left a piece only through a step into the slot table, the floor or the end of the run.
//! Its other path back into a piece (the loop at :539 going on after `Resolved::Again`, `FloatStatusNotKept` and
//! `LastTarget` at :602-604) goes on in the middle of the piece with no look: that is the floor's answer to a
//! [`Desc::Resume`] call, stated as what its `blr x30` does ([`resume_means`], an assumption on the executor's Rust),
//! so the words after the call are in the piece's run and its ranks. The code's own look ([`looks_at`]): that the
//! executor sets the frame's last word once the interrupter is used and clears it only before it enters a piece
//! (FOR-THE-NATIVE-TRACK.md section 11), and that a look finding it set takes its `cbnz x23` to its exit, which leaves
//! the piece for the executor's look and begins no guest instruction (the words' meaning, as for every other word). (2) That the flag's store is seen by the next look (Rust's atomics: `swap` with `AcqRel` against
//! the interrupter's store; the memory model promises visibility only "in a finite period of time"). (3) The stop
//! signal is not needed for the bound: it only ends a run sooner (execution.rs:545-563). (4) What the translator's own
//! Rust decides: each piece's `begins`, its position map's `HostCode::begins` (each guest instruction's first word in
//! the main line and in a loop's copy, at its look where its code starts with one), and `guest`, the number of those
//! (a piece of look-ahead none holds one guest instruction, native.rs's `limit` of 1, and execution.rs:127-128 gives it
//! one word), and that the words of a piece begin an execution of a guest instruction nowhere else than where it says.

use super::*;
use super::meaning::*;
use super::copy::*;
use super::access::*;
use super::branch::*;
use super::withheld::*;
use super::withheld_access::*;
use super::compose::*;

verus! {

/// Where word `i` of block `d` can go on to inside its piece: the next word, or a branch's target; nowhere from a word
/// that leaves the piece (an exit's or a table jump's `br x23`, a floor call's `blr x30`) or ends the run (`udf`).
pub open spec fn goes_to(d: Desc, i: int, t: int) -> bool {
    match d {
        Desc::Either { j, by, .. } => t == j + 1 || t == j + by / 4,
        Desc::Branch { j, by, .. } => t == j + by / 4,
        Desc::Stop { .. } => false,
        Desc::Mark { j, .. } => i < j + 2 && t == i + 1,
        Desc::Exit { j, .. } => i < j + 3 && t == i + 1,
        Desc::Call { j, .. } => i < j + 4 && t == i + 1,
        Desc::Resume { j, .. } => i < j + 5 && t == i + 1,
        Desc::TableJump { j, link } => i < j + 3 + link_len(link) && t == i + 1,
        Desc::DisplacedTableJump { j, link, .. } => i < j + 3 + link_len(link) && t == i + 1,
        Desc::ByteSwitch { j, k, .. } => (i < j + k + 3 && t == i + 1) || (i == j + k + 3 && j + k + 4 <= t < j + k + 260),
        _ => t == i + 1,
    }
}

/// A move from word `i` to word `t` of the piece goes up in rank (none to check if `t` is outside the piece, or is a
/// look in the code, which ranks below 0: [`ranked_looking`]).
pub open spec fn rank_step(rank: Seq<int>, i: int, t: int) -> bool {
    0 <= t < rank.len() && rank[t] >= 0 ==> 0 <= i < rank.len() && rank[i] < rank[t]
}

/// Each of the `n` words from `j` goes up in rank to the next.
pub open spec fn rank_line(rank: Seq<int>, j: int, n: int) -> bool
    decreases n,
{
    if n <= 0 { true } else { rank_step(rank, j + n - 1, j + n) && rank_line(rank, j, n - 1) }
}

/// The move from word `i` to each of the `count` words from `from` goes up in rank.
pub open spec fn rank_fan(rank: Seq<int>, i: int, from: int, count: int) -> bool
    decreases count,
{
    if count <= 0 { true } else { rank_step(rank, i, from + count - 1) && rank_fan(rank, i, from, count - 1) }
}

proof fn lemma_rank_fan(rank: Seq<int>, i: int, from: int, count: int, t: int)
    requires
        rank_fan(rank, i, from, count),
        from <= t < from + count,
    ensures
        rank_step(rank, i, t),
    decreases count,
{
    if t < from + count - 1 {
        lemma_rank_fan(rank, i, from, count - 1, t);
    }
}

/// Every move block `d`'s words can make inside the piece goes up in rank.
pub open spec fn desc_ranked(rank: Seq<int>, d: Desc) -> bool {
    match d {
        Desc::Either { j, by, .. } => rank_step(rank, j, j + 1) && rank_step(rank, j, j + by / 4),
        Desc::Branch { j, by, .. } => rank_step(rank, j, j + by / 4),
        Desc::Stop { .. } => true,
        Desc::Mark { j, .. } => rank_line(rank, j, 2),
        Desc::Probes { j, store, .. } => rank_line(rank, j, probes_length(store)),
        Desc::Exit { j, .. } => rank_line(rank, j, 3),
        Desc::Call { j, .. } => rank_line(rank, j, 4),
        Desc::Resume { j, .. } => rank_line(rank, j, 5),
        Desc::StackStep { j, .. } => rank_line(rank, j, 2),
        Desc::StackVia { j, .. } => rank_line(rank, j, 2),
        Desc::StackProbes { j, store, .. } => rank_line(rank, j, stack_probes_length(store)),
        Desc::StackAt { j, .. } => rank_line(rank, j, 3),
        Desc::TableJump { j, link } => rank_line(rank, j, 3 + link_len(link)),
        Desc::DisplacedTableJump { j, link, .. } => rank_line(rank, j, 3 + link_len(link)),
        Desc::ShiftThrough { j, .. } => rank_line(rank, j, 2),
        Desc::ByteSwitch { j, k, .. } => rank_line(rank, j, k + 3) && rank_fan(rank, j + k + 3, j + k + 4, 256),
        _ => rank_line(rank, entry_of(d), 1),
    }
}

pub open spec fn ranks_below(rank: Seq<int>, k: int) -> bool
    decreases k,
{
    if k <= 0 { true } else { 0 <= rank[k - 1] < rank.len() && ranks_below(rank, k - 1) }
}

pub open spec fn descs_ranked(rank: Seq<int>, descs: Seq<Desc>, k: int) -> bool
    decreases k,
{
    if k <= 0 { true } else { desc_ranked(rank, descs[k - 1]) && descs_ranked(rank, descs, k - 1) }
}

/// THE PIECE HOLDS NO LOOP: a rank below the piece's length for each word, which every move inside it raises.
pub open spec fn ranked(descs: Seq<Desc>, rank: Seq<int>, len: int) -> bool {
    &&& rank.len() == len
    &&& ranks_below(rank, len)
    &&& descs_ranked(rank, descs, descs.len() as int)
}

proof fn lemma_ranks_below(rank: Seq<int>, k: int, i: int)
    requires
        ranks_below(rank, k),
        0 <= i < k <= rank.len(),
    ensures
        0 <= rank[i] < rank.len(),
    decreases k,
{
    if i < k - 1 {
        lemma_ranks_below(rank, k - 1, i);
    }
}

proof fn lemma_descs_ranked(rank: Seq<int>, descs: Seq<Desc>, k: int, b: int)
    requires
        descs_ranked(rank, descs, k),
        0 <= b < k <= descs.len(),
    ensures
        desc_ranked(rank, descs[b]),
    decreases k,
{
    if b < k - 1 {
        lemma_descs_ranked(rank, descs, k - 1, b);
    }
}

/// WHAT A RANK SAYS, for every word and every block: each word of a ranked piece has a rank from 0 to one less than
/// its length, and every block's moves inside the piece raise it.
pub proof fn lemma_ranked_says_each(descs: Seq<Desc>, rank: Seq<int>, len: int, i: int, b: int)
    requires
        ranked(descs, rank, len),
        0 <= i < len,
        0 <= b < descs.len(),
    ensures
        0 <= rank[i] < len,
        desc_ranked(rank, descs[b]),
{
    lemma_ranks_below(rank, len, i);
    lemma_descs_ranked(rank, descs, descs.len() as int, b);
}

proof fn lemma_rank_line(rank: Seq<int>, j: int, n: int, i: int)
    requires
        rank_line(rank, j, n),
        j <= i < j + n,
    ensures
        rank_step(rank, i, i + 1),
    decreases n,
{
    if i < j + n - 1 {
        lemma_rank_line(rank, j, n - 1, i);
    }
}

/// A move block `d`'s word `i` can make inside the piece goes up in rank.
pub proof fn lemma_desc_ranked(a: Allowed, rank: Seq<int>, d: Desc, i: int, t: int)
    requires
        desc_ranked(rank, d),
        (block_of(a, d).owns)(i),
        goes_to(d, i, t),
        0 <= t < rank.len(),
        rank[t] >= 0,
    ensures
        0 <= i < rank.len() && rank[i] < rank[t],
{
    match d {
        Desc::Either { .. } => {},
        Desc::Branch { .. } => {},
        Desc::Stop { .. } => {},
        Desc::Mark { j, .. } => { lemma_rank_line(rank, j, 2, i); },
        Desc::Probes { j, store, .. } => { lemma_rank_line(rank, j, probes_length(store), i); },
        Desc::Exit { j, .. } => { lemma_rank_line(rank, j, 3, i); },
        Desc::Call { j, .. } => { lemma_rank_line(rank, j, 4, i); },
        Desc::Resume { j, .. } => { lemma_rank_line(rank, j, 5, i); },
        Desc::StackStep { j, .. } => { lemma_rank_line(rank, j, 2, i); },
        Desc::StackVia { j, .. } => { lemma_rank_line(rank, j, 2, i); },
        Desc::StackProbes { j, store, .. } => { lemma_rank_line(rank, j, stack_probes_length(store), i); },
        Desc::StackAt { j, .. } => { lemma_rank_line(rank, j, 3, i); },
        Desc::TableJump { j, link } => { lemma_rank_line(rank, j, 3 + link_len(link), i); },
        Desc::DisplacedTableJump { j, link, .. } => { lemma_rank_line(rank, j, 3 + link_len(link), i); },
        Desc::ShiftThrough { j, .. } => { lemma_rank_line(rank, j, 2, i); },
        Desc::ByteSwitch { j, k, .. } => {
            if i < j + k + 3 {
                lemma_rank_line(rank, j, k + 3, i);
            } else {
                lemma_rank_fan(rank, j + k + 3, j + k + 4, 256, t);
            }
        },
        _ => { lemma_rank_line(rank, entry_of(d), 1, i); },
    }
}

/// A step to the next word stands at the next word.
proof fn lemma_next_word(instructions: Seq<u32>, a: Allowed, m: Machine, after: Machine)
    requires
        placed(a, instructions),
        runs(a, m),
        after.pc == (m.pc + 4) as u64,
    ensures
        runs(a, after) ==> index(a, after.pc) == index(a, m.pc) + 1,
{
}

/// A step `by` bytes to a word of the piece stands there.
proof fn lemma_by_word(instructions: Seq<u32>, a: Allowed, m: Machine, after: Machine, j: int, by: int)
    requires
        placed(a, instructions),
        runs(a, m),
        index(a, m.pc) == j,
        by % 4 == 0 && 0 <= j + by / 4 < instructions.len(),
        after.pc == (m.pc + by) as u64,
    ensures
        index(a, after.pc) == j + by / 4,
{
    assert(m.pc as int == a.code + 4 * j);
    assert(m.pc + by == a.code + 4 * (j + by / 4));
}

/// A step past the slot tables' start or into the floor's page is out of the piece.
proof fn lemma_far(instructions: Seq<u32>, a: Allowed, after: Machine)
    requires
        placed(a, instructions),
        after.pc as int >= PROCESS_SLOTS || (FLOOR_PAGE <= after.pc && (after.pc as int) < FLOOR_PAGE as int + 4096),
    ensures
        !in_sequence(a, after.pc),
{
}

/// THE MOVES OF A BLOCK: a step from a word some block owns, where its invariant holds, that stays in the piece goes
/// where [`goes_to`] says.
pub proof fn lemma_moves(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<Desc>, b: int, m: Machine)
    requires
        placed(a, instructions),
        described(instructions, a, descs),
        all_meant(step, instructions, a, descs),
        0 <= b < descs.len(),
        runs(a, m),
        (block_of(a, descs[b]).owns)(index(a, m.pc)),
        (block_of(a, descs[b]).inv)(m),
    ensures
        ({
            let s = step(m, word_at(instructions, a, m.pc));
            runs(a, s.after) ==> goes_to(descs[b], index(a, m.pc), index(a, s.after.pc))
        }),
{
    lemma_shapes(instructions, a, descs, descs.len() as int, b);
    assert(meant(step, instructions, a, descs[b]));
    let i = index(a, m.pc);
    assert(word_at(instructions, a, m.pc) == instructions[i]);
    let s = step(m, instructions[i]);
    assert(m.pc as int == a.code + 4 * i);
    assert(m.x.len() == 31);
    match descs[b] {
        Desc::Register { .. } => {
            lemma_next_word(instructions, a, m, s.after);
        },
        Desc::Cut { .. } => {
            lemma_next_word(instructions, a, m, s.after);
        },
        Desc::Either { .. } => {
            lemma_moves_branch(step, instructions, a, descs, b, m);
        },
        Desc::Branch { .. } => {
            lemma_moves_branch(step, instructions, a, descs, b, m);
        },
        Desc::Through { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Own { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Mark { j, bb, c } => {
            assert(instructions[j] == eor_c(c, bb) && instructions[j + 1] == mark_load_c(c) && instructions[j + 2] == UDF) by {
                assert(instructions.subrange(j, j + 3)[0] == instructions[j]);
                assert(instructions.subrange(j, j + 3)[1] == instructions[j + 1]);
                assert(instructions.subrange(j, j + 3)[2] == instructions[j + 2]);
            }
            if i < j + 2 && !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Probes { j, c, from, off, bytes, store, .. } => {
            let w = probes_words(c, from, off, bytes, store);
            assert(instructions[i] == w[i - j]) by {
                assert(instructions.subrange(j, j + w.len())[i - j] == instructions[i]);
            }
            if store {
                assert(w[0] == movx_c(c, off) && w[1] == add_from_c(c, from) && w[2] == probe_store_c(c)
                    && w[3] == add_c_c(c, bytes - 1) && w[4] == probe_store_c(c));
            } else {
                assert(w[0] == movx_c(c, off) && w[1] == add_from_c(c, from) && w[2] == probe_load_c(c, 0)
                    && w[3] == probe_load_c(c, bytes - 1));
            }
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Exit { j, guest } => {
            assert(in_reach(a, guest));
            assert((m.pc - a.code - 4 * j) / 4 == i - j);
            lemma_exit_step(step, instructions, a, guest, 4 * j, m);
            if i - j + 1 < 4 {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Call { j, code } => {
            assert((m.pc - a.code - 4 * j) / 4 == i - j);
            lemma_floor_step(step, instructions, a, code, 4 * j, m);
            if i - j + 1 < 5 && !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Resume { j, code, bb, cut } => {
            lemma_moves_resume(step, instructions, a, descs, b, m, j, code, bb, cut);
        },
        Desc::Frame { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::Stop { .. } => {},
        Desc::StackCut { .. } => {
            lemma_next_word(instructions, a, m, s.after);
        },
        Desc::StackMove { .. } => {
            lemma_next_word(instructions, a, m, s.after);
        },
        Desc::StackStep { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::StackAccess { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::StackVia { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::StackProbes { j, c, bytes, store, .. } => {
            let w = stack_probes_words(c, bytes, store);
            assert(instructions[i] == w[i - j]) by {
                assert(instructions.subrange(j, j + w.len())[i - j] == instructions[i]);
            }
            if store {
                assert(w[0] == mov_c_sp(c) && w[1] == probe_store_c(c) && w[2] == add_c_c(c, bytes - 1) && w[3] == probe_store_c(c));
            } else {
                assert(w[0] == mov_c_sp(c) && w[1] == probe_load_c(c, 0) && w[2] == probe_load_c(c, bytes - 1));
            }
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::StackAt { j, off, .. } => {
            if i < j + 2 {
                assert(instructions[i] == seq![movx_c(23, off), add_from_c(23, 31)][i - j]) by {
                    assert(instructions.subrange(j, j + 2)[i - j] == instructions[i]);
                }
            }
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::TableJump { j, link } => {
            let o = i - j;
            if o < 3 {
                assert(instructions[i] == seq![UBFIZ_X23, BFXIL_X23, EOR_X23_TABLE][o]) by {
                    assert(instructions.subrange(j, j + 3)[o] == instructions[i]);
                }
                lemma_next_word(instructions, a, m, s.after);
            } else if o < 3 + link_len(link) {
                lemma_table_link(step, instructions, j, link, i, m);
                lemma_next_word(instructions, a, m, s.after);
            } else {
                lemma_branch_to_low(m.x[23]);
                assert(s.after.pc == m.x[23]);
                lemma_far(instructions, a, s.after);
            }
        },
        Desc::DisplacedTableJump { j, n, link } => {
            let o = i - j;
            if o < 3 {
                assert(instructions[i] == seq![ubfiz_x23(n as u32), BFXIL_X23, EOR_X23_TABLE][o]) by {
                    assert(instructions.subrange(j, j + 3)[o] == instructions[i]);
                }
                lemma_next_word(instructions, a, m, s.after);
            } else if o < 3 + link_len(link) {
                lemma_table_link(step, instructions, j, link, i, m);
                lemma_next_word(instructions, a, m, s.after);
            } else {
                lemma_branch_to_low(m.x[23]);
                assert(s.after.pc == m.x[23]);
                lemma_far(instructions, a, s.after);
            }
        },
        Desc::ShiftThrough { .. } => {
            if !s.after.ended {
                lemma_next_word(instructions, a, m, s.after);
            }
        },
        Desc::ByteSwitch { j, n, t, k, bb } => {
            lemma_moves_switch(step, instructions, a, descs, b, m, j, n, t, k, bb);
        },
    }
}

/// [`lemma_moves`] for the byte switch.
/// [`lemma_moves`] for a branch, `b` or one that may go on: its meaning written by hand or bound to the model.
proof fn lemma_moves_branch(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<Desc>, b: int, m: Machine)
    requires
        placed(a, instructions),
        0 <= b < descs.len() && (descs[b] is Either || descs[b] is Branch),
        shape_ok(instructions, a, descs, descs[b]),
        meant(step, instructions, a, descs[b]),
        runs(a, m),
        (block_of(a, descs[b]).owns)(index(a, m.pc)),
        (block_of(a, descs[b]).inv)(m),
    ensures
        ({
            let s = step(m, word_at(instructions, a, m.pc));
            runs(a, s.after) ==> goes_to(descs[b], index(a, m.pc), index(a, s.after.pc))
        }),
{
    let i = index(a, m.pc);
    assert(m.pc as int == a.code + 4 * i);
    assert(word_at(instructions, a, m.pc) == instructions[i]);
    let s = step(m, instructions[i]);
    assert(m.x.len() == 31);
    match descs[b] {
        Desc::Either { j, by, .. } => {
            super::model::lemma_either_near(step, instructions[j], by);
            assert(0 <= m.pc + by < 0x100_0000_0000_0000);
            if s.after.pc == (m.pc + 4) as u64 {
                lemma_next_word(instructions, a, m, s.after);
            } else {
                lemma_by_word(instructions, a, m, s.after, j, by);
            }
        },
        Desc::Branch { j, by, .. } => {
            super::model::lemma_branch_near(step, instructions[j], by);
            assert(0 <= m.pc + by < 0x100_0000_0000_0000);
            lemma_by_word(instructions, a, m, s.after, j, by);
        },
        _ => {},
    }
}

/// [`lemma_moves`] for a resumed floor call: each of its words goes on to the next, the last one by the floor's answer.
proof fn lemma_moves_resume(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    descs: Seq<Desc>,
    b: int,
    m: Machine,
    j: int,
    code: int,
    bb: int,
    cut: int,
)
    requires
        placed(a, instructions),
        0 <= b < descs.len() && descs[b] == (Desc::Resume { j, code, bb, cut }),
        shape_ok(instructions, a, descs, descs[b]),
        meant(step, instructions, a, descs[b]),
        runs(a, m),
        (block_of(a, descs[b]).owns)(index(a, m.pc)),
        (block_of(a, descs[b]).inv)(m),
    ensures
        ({
            let s = step(m, word_at(instructions, a, m.pc));
            runs(a, s.after) ==> goes_to(descs[b], index(a, m.pc), index(a, s.after.pc))
        }),
{
    let i = index(a, m.pc);
    assert(m.pc as int == a.code + 4 * i);
    assert(word_at(instructions, a, m.pc) == instructions[i]);
    let s = step(m, instructions[i]);
    let entry = floor_entry(code);
    lemma_moves_build(entry);
    assert(instructions[i] == instructions.subrange(j, j + 5)[i - j]);
    if i - j < 4 {
        assert((m.pc - a.code - 4 * j) / 4 == i - j);
        lemma_floor_step(step, instructions, a, code, 4 * j, m);
        if !s.after.ended {
            lemma_next_word(instructions, a, m, s.after);
        }
    } else {
        assert(instructions[i] == BLR_X30);
        assert(resumes_at(m.x[30]));
        if !s.after.ended {
            lemma_next_word(instructions, a, m, s.after);
        }
    }
}

proof fn lemma_moves_switch(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    descs: Seq<Desc>,
    b: int,
    m: Machine,
    j: int,
    n: int,
    t: int,
    k: int,
    bb: int,
)
    requires
        placed(a, instructions),
        0 <= b < descs.len() && descs[b] == (Desc::ByteSwitch { j, n, t, k, bb }),
        shape_ok(instructions, a, descs, descs[b]),
        meant(step, instructions, a, descs[b]),
        runs(a, m),
        (block_of(a, descs[b]).owns)(index(a, m.pc)),
        (block_of(a, descs[b]).inv)(m),
    ensures
        ({
            let s = step(m, word_at(instructions, a, m.pc));
            runs(a, s.after) ==> goes_to(descs[b], index(a, m.pc), index(a, s.after.pc))
        }),
{
    let i = index(a, m.pc);
    assert(word_at(instructions, a, m.pc) == instructions[i]);
    let s = step(m, instructions[i]);
    assert(m.pc as int == a.code + 4 * i);
    assert(m.x.len() == 31);
    let o = i - j;
    if o == 0 {
        if !s.after.ended {
            lemma_next_word(instructions, a, m, s.after);
        }
    } else if o <= k {
        assert(keeps_regs(step, instructions[i], t, bb));
        lemma_next_word(instructions, a, m, s.after);
    } else if o == k + 1 {
        assert(instructions[i] == ADR_X23_12);
        lemma_next_word(instructions, a, m, s.after);
    } else if o == k + 2 {
        assert(instructions[i] == add_x23_index(t));
        lemma_next_word(instructions, a, m, s.after);
    } else {
        lemma_branch_to_low(m.x[23]);
        assert(s.after.pc == m.x[23]);
        assert(index(a, s.after.pc) == j + k + 4 + m.x[t]);
    }
}

/// The run stands still once it stopped.
proof fn lemma_stopped_stays(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, start: Machine, n1: nat, n2: nat)
    requires
        n1 <= n2,
        !runs(a, run(step, instructions, a, start, n1)),
    ensures
        run(step, instructions, a, start, n2) == run(step, instructions, a, start, n1),
    decreases n2,
{
    if n2 > n1 {
        lemma_stopped_stays(step, instructions, a, start, n1, (n2 - 1) as nat);
    }
}

/// Along a run of a ranked described piece from a machine a run hands on, the rank goes up with every step.
proof fn lemma_rank_rises(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    descs: Seq<Desc>,
    rank: Seq<int>,
    start: Machine,
    n1: nat,
    n2: nat,
)
    requires
        placed(a, instructions),
        described(instructions, a, descs),
        all_meant(step, instructions, a, descs),
        ranked(descs, rank, instructions.len() as int),
        handed(a, start),
        n1 <= n2,
        runs(a, run(step, instructions, a, start, n2)),
    ensures
        runs(a, run(step, instructions, a, start, n1)),
        rank[index(a, run(step, instructions, a, start, n2).pc)] >= rank[index(a, run(step, instructions, a, start, n1).pc)] + (n2 - n1),
    decreases n2,
{
    if n2 > n1 {
        let before = run(step, instructions, a, start, (n2 - 1) as nat);
        if !runs(a, before) {
            lemma_stopped_stays(step, instructions, a, start, (n2 - 1) as nat, n2);
        }
        lemma_rank_rises(step, instructions, a, descs, rank, start, n1, (n2 - 1) as nat);
        let blocks = blocks_of(a, descs);
        lemma_described_blocks(step, instructions, a, descs);
        lemma_blocks_keep(step, instructions, a, blocks);
        lemma_chain_holds(step, instructions, a, in_blocks(blocks, a), start, (n2 - 1) as nat);
        assert(somewhere(blocks, a, before));
        let b = choose|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, before.pc)) && #[trigger] (blocks[b].inv)(before);
        assert(blocks[b] == block_of(a, descs[b]));
        lemma_moves(step, instructions, a, descs, b, before);
        let after = run(step, instructions, a, start, n2);
        let i = index(a, before.pc);
        let t = index(a, after.pc);
        lemma_descs_ranked(rank, descs, descs.len() as int, b);
        lemma_ranks_below(rank, instructions.len() as int, t);
        lemma_desc_ranked(a, rank, descs[b], i, t);
    }
}

/// Some block owns the word the run is at, with its invariant.
pub open spec fn in_blocks(blocks: Seq<Block>, a: Allowed) -> spec_fn(Machine) -> bool {
    |m: Machine| somewhere(blocks, a, m)
}

/// The blocks' invariant: every machine a run hands on meets it, and every step keeps it.
proof fn lemma_blocks_keep(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>)
    requires
        a.length == instructions.len() * 4,
        instructions.len() > 0,
        blocks.len() > 0 && blocks[0].entry == 0,
        forall|m: Machine| handed(a, m) ==> #[trigger] (blocks[0].needs)(m),
        forall|b: int| 0 <= b < blocks.len() ==> #[trigger] block_holds(step, instructions, a, blocks, b),
    ensures
        forall|m: Machine| handed(a, m) ==> #[trigger] (in_blocks(blocks, a))(m),
        kept_by_every_step(step, instructions, a, in_blocks(blocks, a)),
{
    let inv = in_blocks(blocks, a);
    assert forall|m: Machine| handed(a, m) implies #[trigger] inv(m) by {
        assert(block_holds(step, instructions, a, blocks, 0));
        assert((blocks[0].needs)(m));
        assert(runs(a, m));
        assert(index(a, m.pc) == 0);
        assert((blocks[0].inv)(m));
    }
    assert forall|m: Machine| #[trigger] inv(m) && runs(a, m) implies {
        let s = step(m, word_at(instructions, a, m.pc));
        &&& confined_step(a, m, s)
        &&& runs(a, s.after) ==> inv(s.after)
    } by {
        let b = choose|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, m.pc)) && #[trigger] (blocks[b].inv)(m);
        assert(block_holds(step, instructions, a, blocks, b));
        assert(steps_within(step, instructions, a, blocks, b, m));
        let s = step(m, word_at(instructions, a, m.pc));
        if runs(a, s.after) {
            if !((blocks[b].owns)(index(a, s.after.pc)) && (blocks[b].inv)(s.after)) {
                let c = choose|c: int| 0 <= c < blocks.len() && blocks[c].entry == index(a, s.after.pc) && #[trigger] (blocks[c].needs)(s.after);
                assert(block_holds(step, instructions, a, blocks, c));
                assert((blocks[c].inv)(s.after));
            }
        }
    }
}

/// THE PIECE'S BOUND: a described piece that holds no loop runs no word twice, so it is left within as many steps as
/// it has words.
pub proof fn ranked_leaves(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<Desc>, rank: Seq<int>)
    requires
        placed(a, instructions),
        described(instructions, a, descs),
        all_meant(step, instructions, a, descs),
        ranked(descs, rank, instructions.len() as int),
    ensures
        runs_each_word_once(step, instructions, a),
        leaves_within(step, instructions, a, instructions.len() as nat),
{
    assert forall|start: Machine, n1: nat, n2: nat|
        #![trigger run(step, instructions, a, start, n1), run(step, instructions, a, start, n2)]
        handed(a, start) && n1 < n2 && runs(a, run(step, instructions, a, start, n2)) implies
            run(step, instructions, a, start, n1).pc != run(step, instructions, a, start, n2).pc by {
        lemma_rank_rises(step, instructions, a, descs, rank, start, n1, n2);
    }
    lemma_once_leaves_within(step, instructions, a);
}

/// A RUN AT NO WORD TWICE IS LEFT WITHIN ITS WORDS: from every machine a run hands on, a piece whose run is at each
/// word once goes on for fewer steps than it has words, since each step it goes on at is at another of them.
pub proof fn lemma_once_leaves_within(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed)
    requires
        a.length == instructions.len() * 4,
        runs_each_word_once(step, instructions, a),
    ensures
        leaves_within(step, instructions, a, instructions.len() as nat),
{
    assert forall|start: Machine, n: nat|
        #![trigger run(step, instructions, a, start, n)]
        handed(a, start) && runs(a, run(step, instructions, a, start, n)) implies n < instructions.len() by {
        let at: spec_fn(int) -> int = |i: int| index(a, run(step, instructions, a, start, i as nat).pc);
        assert forall|i: int| 0 <= i <= n implies 0 <= #[trigger] at(i) < instructions.len() by {
            lemma_ran_before(step, instructions, a, start, i as nat, n);
            vstd::arithmetic::div_mod::lemma_fundamental_div_mod(run(step, instructions, a, start, i as nat).pc as int - a.code, 4);
        }
        assert forall|i: int, j: int| 0 <= i < j <= n implies #[trigger] at(i) != #[trigger] at(j) by {
            lemma_ran_before(step, instructions, a, start, i as nat, n);
            lemma_ran_before(step, instructions, a, start, j as nat, n);
            let one = run(step, instructions, a, start, i as nat).pc as int - a.code;
            let other = run(step, instructions, a, start, j as nat).pc as int - a.code;
            assert(run(step, instructions, a, start, i as nat).pc != run(step, instructions, a, start, j as nat).pc);
            vstd::arithmetic::div_mod::lemma_fundamental_div_mod(one, 4);
            vstd::arithmetic::div_mod::lemma_fundamental_div_mod(other, 4);
        }
        lemma_distinct_fit(at, n as int, instructions.len() as int);
    }
}

/// A run that goes on after `n` steps went on after every step before.
proof fn lemma_ran_before(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, start: Machine, i: nat, n: nat)
    requires
        i <= n,
        runs(a, run(step, instructions, a, start, n)),
    ensures
        runs(a, run(step, instructions, a, start, i)),
{
    if !runs(a, run(step, instructions, a, start, i)) {
        lemma_stopped_stays(step, instructions, a, start, i, n);
    }
}

/// `n + 1` values apart from each other, each in `[0, len)`, need `n < len`.
proof fn lemma_distinct_fit(f: spec_fn(int) -> int, n: int, len: int)
    requires
        0 <= n,
        forall|i: int| 0 <= i <= n ==> 0 <= #[trigger] f(i) < len,
        forall|i: int, j: int| 0 <= i < j <= n ==> #[trigger] f(i) != #[trigger] f(j),
    ensures
        n < len,
    decreases n,
{
    assert(0 <= f(n) < len);
    if n > 0 {
        // The values but the last, with `len - 1` (where one is) moved to where the last was.
        let g: spec_fn(int) -> int = |i: int| if f(i) == len - 1 { f(n) } else { f(i) };
        assert forall|i: int| 0 <= i <= n - 1 implies 0 <= #[trigger] g(i) < len - 1 by {
            assert(f(i) != f(n));
        }
        assert forall|i: int, j: int| 0 <= i < j <= n - 1 implies #[trigger] g(i) != #[trigger] g(j) by {
            assert(f(i) != f(j));
            assert(f(i) != f(n));
            assert(f(j) != f(n));
        }
        lemma_distinct_fit(g, n - 1, len - 1);
    }
}

/// THE INTERRUPT BOUND OF A WHOLE RUN: in a whole run of chained pieces, each left within `bound` steps, re-entered as
/// the executor does, every step is made within `bound` steps of the run's last look.
pub proof fn whole_run_looks(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
)
    requires
        0 <= k < pieces.len(),
        one_window(pieces, pieces[k].a),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] is_chained(step, pieces[i].instructions, pieces[i].a),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] leaves_within(step, pieces[i].instructions, pieces[i].a, bound),
        reenters(pieces, pieces[k].a, reenter),
        handed(pieces[k].a, start),
    ensures
        looks_within(step, pieces, reenter, k, start, bound),
{
    assert forall|n: nat| #![trigger whole_run(step, pieces, reenter, k, start, n)] {
        let w = whole_run(step, pieces, reenter, k, start, n);
        runs(pieces[w.0].a, w.1) ==> since_look(step, pieces, reenter, k, start, n) < bound
    } by {
        let (s0, n0) = lemma_whole_segment(step, pieces, reenter, k, start, n);
        let w = whole_run(step, pieces, reenter, k, start, n);
        assert(leaves_within(step, pieces[w.0].instructions, pieces[w.0].a, bound));
        assert(w.1 == run(step, pieces[w.0].instructions, pieces[w.0].a, s0, n0));
    }
}

/// The executor looks at step `t` of a whole run: at its start, or where the step before went into the slot table and
/// the executor entered again (statement.rs `whole_run`, `since_look`).
pub open spec fn looked_at(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    t: nat,
) -> bool {
    t == 0 || {
        let before = whole_run(step, pieces, reenter, k, start, (t - 1) as nat);
        let p = pieces[before.0];
        let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
        runs(p.a, before.1) && !after.ended && in_table(p.a, after.pc)
    }
}

/// WHAT THE BOUND GIVES: in a whole run within `bound` steps of its looks, every step the run goes on to has a look of
/// the executor among the last `bound` steps up to it: some step `t` with `n - bound < t <= n` at which it looked.
pub proof fn lemma_looked_within(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
    n: nat,
)
    requires
        looks_within(step, pieces, reenter, k, start, bound),
        runs(pieces[whole_run(step, pieces, reenter, k, start, n).0].a, whole_run(step, pieces, reenter, k, start, n).1),
    ensures
        exists|t: nat| n - bound < t <= n && #[trigger] looked_at(step, pieces, reenter, k, start, t),
{
    lemma_last_look(step, pieces, reenter, k, start, n);
    let t = (n - since_look(step, pieces, reenter, k, start, n)) as nat;
    assert(looked_at(step, pieces, reenter, k, start, t));
}

/// The steps since the last look count back to a step the executor looked at.
proof fn lemma_last_look(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    n: nat,
)
    ensures
        since_look(step, pieces, reenter, k, start, n) <= n,
        looked_at(step, pieces, reenter, k, start, (n - since_look(step, pieces, reenter, k, start, n)) as nat),
    decreases n,
{
    if n > 0 {
        lemma_last_look(step, pieces, reenter, k, start, (n - 1) as nat);
    }
}

/// The guest instructions a whole run begins at the steps after `t` up to `n`, counted where no look is made at them:
/// a step that stays in its piece onto a word where an execution of a guest instruction begins.
pub open spec fn begun_between(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    t: nat,
    n: nat,
) -> nat
    decreases n,
{
    if n <= t {
        0
    } else {
        let before = whole_run(step, pieces, reenter, k, start, (n - 1) as nat);
        let p = pieces[before.0];
        let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
        begun_between(step, pieces, reenter, k, start, t, (n - 1) as nat)
            + if runs(p.a, before.1) && runs(p.a, after) && begins_at(p, (after.pc as int - p.a.code) / 4) { 1nat } else { 0nat }
    }
}

/// A look in the guest instructions at step `t`: the executor's ([`looked_at`]), or a step onto a look in the code.
pub open spec fn guest_looked_at(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    t: nat,
) -> bool {
    looked_at(step, pieces, reenter, k, start, t) || (t > 0 && {
        let before = whole_run(step, pieces, reenter, k, start, (t - 1) as nat);
        let p = pieces[before.0];
        let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
        runs(p.a, before.1) && runs(p.a, after) && looks_at(p, (after.pc as int - p.a.code) / 4)
    })
}

/// WHAT THE GUEST BOUND GIVES: in a whole run within `bound` guest instructions of its looks, at every step it goes on
/// to there is an earlier step `t` with a look after which it has begun fewer than `bound` more guest instructions
/// (the one begun at the look is the first of the `bound`), and no look after it.
pub proof fn lemma_guest_looked_within(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
    n: nat,
)
    requires
        guest_looks_within(step, pieces, reenter, k, start, bound),
        runs(pieces[whole_run(step, pieces, reenter, k, start, n).0].a, whole_run(step, pieces, reenter, k, start, n).1),
    ensures
        exists|t: nat| t <= n && #[trigger] guest_looked_at(step, pieces, reenter, k, start, t)
            && begun_between(step, pieces, reenter, k, start, t, n) < bound
            && forall|u: nat| t < u <= n ==> !#[trigger] guest_looked_at(step, pieces, reenter, k, start, u),
{
    let t = lemma_last_guest_look(step, pieces, reenter, k, start, n);
    assert(guest_since_look(step, pieces, reenter, k, start, n) <= bound);
    assert(guest_looked_at(step, pieces, reenter, k, start, t));
}

/// The last look in the guest instructions up to step `n`, after which `guest_since_look` counts the one it begins
/// and every one begun since.
proof fn lemma_last_guest_look(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    n: nat,
) -> (t: nat)
    ensures
        t <= n,
        guest_looked_at(step, pieces, reenter, k, start, t),
        guest_since_look(step, pieces, reenter, k, start, n) == 1 + begun_between(step, pieces, reenter, k, start, t, n),
        forall|u: nat| t < u <= n ==> !#[trigger] guest_looked_at(step, pieces, reenter, k, start, u),
    decreases n,
{
    if n == 0 {
        0
    } else if guest_looked_at(step, pieces, reenter, k, start, n) {
        n
    } else {
        let t = lemma_last_guest_look(step, pieces, reenter, k, start, (n - 1) as nat);
        assert(begun_between(step, pieces, reenter, k, start, t, n) == begun_between(step, pieces, reenter, k, start, t, (n - 1) as nat)
            + if ({
                let before = whole_run(step, pieces, reenter, k, start, (n - 1) as nat);
                let p = pieces[before.0];
                let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
                runs(p.a, before.1) && runs(p.a, after) && begins_at(p, (after.pc as int - p.a.code) / 4)
            }) { 1nat } else { 0nat });
        t
    }
}

/// A BRANCH TO ITSELF IS A LOOP INSIDE ITS PIECE: a word that goes on to the next, whose next branches back to it,
/// has no rank unless one of the two is a look in the code (rank below 0, [`ranked_looking`]). That is the piece of
/// `b .` with no look-ahead (the count's add, then `b .-4`), and `cbnz x0, .` and the like are the same with an
/// `Either` (tests/compose.rs): without a look, such a piece would run its guest instruction without end between two
/// of the executor's looks; so the translator starts the part with one, and the branch goes back onto it.
pub proof fn a_branch_back_has_no_rank(rank: Seq<int>, j: int, rd: int, sp: bool, bb: int, cut: int, either: bool)
    requires
        0 <= j && j + 1 < rank.len(),
        rank[j] >= 0 && rank[j + 1] >= 0,
        desc_ranked(rank, Desc::Register { j, rd, sp, bb, cut }),
        either ==> desc_ranked(rank, Desc::Either { j: j + 1, by: -4, bb, cut }),
        !either ==> desc_ranked(rank, Desc::Branch { j: j + 1, by: -4, bb, cut }),
    ensures
        false,
{
    lemma_rank_line(rank, j, 1, j);
}

/// THE IN-PROCESS EXECUTOR'S BOUND: a whole run of described pieces that hold no loop, none longer than `bound` words,
/// makes every step within `bound` steps of its last look, and runs no word of a piece twice between two looks.
pub proof fn described_whole_run_looks(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    descs: Seq<Seq<Desc>>,
    ranks: Seq<Seq<int>>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
)
    requires
        0 <= k < pieces.len(),
        descs.len() == pieces.len() && ranks.len() == pieces.len(),
        one_window(pieces, pieces[k].a),
        forall|i: int| 0 <= i < pieces.len() ==> {
            let p = #[trigger] pieces[i];
            &&& placed(p.a, p.instructions)
            &&& described(p.instructions, p.a, descs[i])
            &&& all_meant(step, p.instructions, p.a, descs[i])
            &&& ranked(descs[i], ranks[i], p.instructions.len() as int)
            &&& p.instructions.len() <= bound
        },
        reenters(pieces, pieces[k].a, reenter),
        handed(pieces[k].a, start),
    ensures
        looks_within(step, pieces, reenter, k, start, bound),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] runs_each_word_once(step, pieces[i].instructions, pieces[i].a),
{
    assert forall|i: int| 0 <= i < pieces.len() implies {
        &&& #[trigger] is_chained(step, pieces[i].instructions, pieces[i].a)
        &&& leaves_within(step, pieces[i].instructions, pieces[i].a, bound)
        &&& runs_each_word_once(step, pieces[i].instructions, pieces[i].a)
    } by {
        let p = pieces[i];
        described_is_chained(step, p.instructions, p.a, descs[i]);
        ranked_leaves(step, p.instructions, p.a, descs[i], ranks[i]);
        assert forall|s: Machine, n: nat|
            #![trigger run(step, p.instructions, p.a, s, n)]
            handed(p.a, s) && runs(p.a, run(step, p.instructions, p.a, s, n)) implies n < bound by {
            assert(n < p.instructions.len());
        }
    }
    assert forall|i: int| 0 <= i < pieces.len() implies #[trigger] leaves_within(step, pieces[i].instructions, pieces[i].a, bound) by {
        assert(is_chained(step, pieces[i].instructions, pieces[i].a));
    }
    assert forall|i: int| 0 <= i < pieces.len() implies #[trigger] runs_each_word_once(step, pieces[i].instructions, pieces[i].a) by {
        assert(is_chained(step, pieces[i].instructions, pieces[i].a));
    }
    whole_run_looks(step, pieces, reenter, k, start, bound);
}

/// A piece that translates one guest instruction and fits its marks marks no word but its first.
proof fn lemma_no_other_begin(p: Piece, i: int)
    requires
        begins_fit(p),
        p.guest == 1,
        0 < i < p.instructions.len(),
    ensures
        !begins_at(p, i),
{
    if i < p.begins.len() {
        lemma_begins_count(p.begins, p.begins.len() as int, i);
    }
}

proof fn lemma_begins_count(begins: Seq<bool>, k: int, i: int)
    requires
        begins_count(begins, k) == 0,
        0 < i < k <= begins.len(),
    ensures
        !begins[i],
    decreases k,
{
    if i < k - 1 {
        lemma_begins_count(begins, k - 1, i);
    }
}

/// The hypotheses of [`one_guest_instruction_between_looks`] on each piece.
pub open spec fn one_guest_ranked(step: spec_fn(Machine, u32) -> Stepped, p: Piece, descs: Seq<Desc>, rank: Seq<int>) -> bool {
    &&& placed(p.a, p.instructions)
    &&& described(p.instructions, p.a, descs)
    &&& all_meant(step, p.instructions, p.a, descs)
    &&& ranked(descs, rank, p.instructions.len() as int)
    &&& p.guest == 1
    &&& begins_fit(p)
}

/// Every point of such a whole run has begun one guest instruction since its last look: the look let it into a piece
/// at its first word, and the piece's ranks never let it come back there, the only word where its one guest
/// instruction begins.
proof fn lemma_one_begun(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    descs: Seq<Seq<Desc>>,
    ranks: Seq<Seq<int>>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    n: nat,
)
    requires
        0 <= k < pieces.len(),
        descs.len() == pieces.len() && ranks.len() == pieces.len(),
        one_window(pieces, pieces[k].a),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] one_guest_ranked(step, pieces[i], descs[i], ranks[i]),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] is_chained(step, pieces[i].instructions, pieces[i].a),
        reenters(pieces, pieces[k].a, reenter),
        handed(pieces[k].a, start),
    ensures
        guest_since_look(step, pieces, reenter, k, start, n) == 1,
    decreases n,
{
    if n > 0 {
        lemma_one_begun(step, pieces, descs, ranks, reenter, k, start, (n - 1) as nat);
        let (s0, n0) = lemma_whole_segment(step, pieces, reenter, k, start, (n - 1) as nat);
        let before = whole_run(step, pieces, reenter, k, start, (n - 1) as nat);
        let q = before.0;
        let p = pieces[q];
        let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
        if runs(p.a, before.1) && !(!after.ended && in_table(p.a, after.pc)) && runs(p.a, after) {
            assert(one_guest_ranked(step, pieces[q], descs[q], ranks[q]));
            assert(run(step, p.instructions, p.a, s0, n0 + 1) == after);
            lemma_rank_rises(step, p.instructions, p.a, descs[q], ranks[q], s0, 0, n0 + 1);
            assert(index(p.a, s0.pc) == 0);
            let i = index(p.a, after.pc);
            assert(i != 0);
            lemma_no_other_begin(p, i);
        }
    }
}

/// THE IN-PROCESS EXECUTOR'S BOUND IN GUEST INSTRUCTIONS, N = 1: in a whole run of described pieces that hold no loop,
/// each translating one guest instruction that begins only at its first word, at most one guest instruction is begun
/// between two looks.
pub proof fn one_guest_instruction_between_looks(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    descs: Seq<Seq<Desc>>,
    ranks: Seq<Seq<int>>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
)
    requires
        0 <= k < pieces.len(),
        descs.len() == pieces.len() && ranks.len() == pieces.len(),
        one_window(pieces, pieces[k].a),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] one_guest_ranked(step, pieces[i], descs[i], ranks[i]),
        reenters(pieces, pieces[k].a, reenter),
        handed(pieces[k].a, start),
    ensures
        guest_looks_within(step, pieces, reenter, k, start, 1),
{
    assert forall|i: int| 0 <= i < pieces.len() implies #[trigger] is_chained(step, pieces[i].instructions, pieces[i].a) by {
        assert(one_guest_ranked(step, pieces[i], descs[i], ranks[i]));
        described_is_chained(step, pieces[i].instructions, pieces[i].a, descs[i]);
    }
    assert forall|t: nat| #![trigger whole_run(step, pieces, reenter, k, start, t)] {
        let w = whole_run(step, pieces, reenter, k, start, t);
        runs(pieces[w.0].a, w.1) ==> guest_since_look(step, pieces, reenter, k, start, t) <= 1
    } by {
        lemma_one_begun(step, pieces, descs, ranks, reenter, k, start, t);
    }
}

/// A STEP BACK ONTO A PIECE'S FIRST WORD BEGINS ITS GUEST INSTRUCTION AGAIN, marked or not, unless the word is a look
/// in the code: the piece of `b .` with no look there (its `b .-4` back to the count's add) would begin one more guest
/// instruction each turn, so no N would bound it; the translator starts it with a look ([`guest_instructions_between_looks`]).
pub proof fn a_step_back_to_the_first_word_begins_again(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    n: nat,
)
    requires
        ({
            let before = whole_run(step, pieces, reenter, k, start, n);
            let p = pieces[before.0];
            let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
            &&& runs(p.a, before.1)
            &&& !in_table(p.a, after.pc)
            &&& runs(p.a, after)
            &&& after.pc as int == p.a.code
            &&& !looks_at(p, 0)
        }),
    ensures
        guest_since_look(step, pieces, reenter, k, start, n + 1) == guest_since_look(step, pieces, reenter, k, start, n) + 1,
{
}

/// The pins: the ranks `tests/compose.rs` finds for the pieces of compose.rs's pins that hold no loop, which `compute`
/// checks are ranks [`ranked`] accepts.
// ---- THE LOOK IN THE CODE: every backward jump inside translated code passes a look at the interrupt flag (the
// settled rule; native.rs `heads`, carry.rs `look`), so every loop of a piece passes one.

/// EVERY LOOP OF THE PIECE PASSES A LOOK: a rank for each word, which every move inside it raises unless the move goes
/// onto a look in the code, whose words rank below 0 ([`rank_step`], [`looks_ranked`]).
pub open spec fn ranked_looking(descs: Seq<Desc>, rank: Seq<int>, len: int) -> bool {
    &&& rank.len() == len
    &&& descs_ranked(rank, descs, descs.len() as int)
}

/// The words that rank below 0 are exactly the piece's looks in the code, and each begins a guest instruction (the
/// look is the first code of its part, which the position map enters there).
pub open spec fn looks_ranked(p: Piece, rank: Seq<int>) -> bool {
    forall|i: int| 0 <= i < rank.len() ==> (#[trigger] rank[i] < 0 <==> looks_at(p, i)) && (rank[i] < 0 ==> begins_at(p, i))
}

/// The hypotheses of [`guest_instructions_between_looks`] on each piece.
pub open spec fn looking_ranked(step: spec_fn(Machine, u32) -> Stepped, p: Piece, descs: Seq<Desc>, rank: Seq<int>, bound: nat) -> bool {
    &&& placed(p.a, p.instructions)
    &&& described(p.instructions, p.a, descs)
    &&& all_meant(step, p.instructions, p.a, descs)
    &&& ranked_looking(descs, rank, p.instructions.len() as int)
    &&& looks_ranked(p, rank)
    &&& begins_fit(p)
    &&& p.guest <= bound
}

/// The words among the first `k` where a guest instruction begins and whose rank is at most `r`.
pub open spec fn begun_upto(p: Piece, rank: Seq<int>, r: int, k: int) -> nat
    decreases k,
{
    if k <= 0 { 0 } else { begun_upto(p, rank, r, k - 1) + if begins_at(p, k - 1) && rank[k - 1] <= r { 1nat } else { 0nat } }
}

/// The words among the first `k` where a guest instruction begins.
pub open spec fn begun_all(p: Piece, k: int) -> nat
    decreases k,
{
    if k <= 0 { 0 } else { begun_all(p, k - 1) + if begins_at(p, k - 1) { 1nat } else { 0nat } }
}

pub proof fn lemma_begun_more(p: Piece, rank: Seq<int>, r1: int, r2: int, k: int)
    requires
        r1 <= r2,
    ensures
        begun_upto(p, rank, r1, k) <= begun_upto(p, rank, r2, k),
    decreases k,
{
    if k > 0 {
        lemma_begun_more(p, rank, r1, r2, k - 1);
    }
}

/// A word that begins, ranked above `r1` and at most `r2`, counts at `r2` and not at `r1`.
pub proof fn lemma_begun_one_more(p: Piece, rank: Seq<int>, r1: int, r2: int, k: int, t: int)
    requires
        0 <= t < k,
        begins_at(p, t),
        r1 < rank[t] <= r2,
    ensures
        begun_upto(p, rank, r1, k) + 1 <= begun_upto(p, rank, r2, k),
    decreases k,
{
    if t < k - 1 {
        lemma_begun_one_more(p, rank, r1, r2, k - 1, t);
    } else {
        lemma_begun_more(p, rank, r1, r2, k - 1);
    }
}

pub proof fn lemma_begun_one(p: Piece, rank: Seq<int>, r: int, k: int, t: int)
    requires
        0 <= t < k,
        begins_at(p, t),
        rank[t] <= r,
    ensures
        begun_upto(p, rank, r, k) >= 1,
    decreases k,
{
    if t < k - 1 {
        lemma_begun_one(p, rank, r, k - 1, t);
    }
}

pub proof fn lemma_begun_within_all(p: Piece, rank: Seq<int>, r: int, k: int)
    ensures
        begun_upto(p, rank, r, k) <= begun_all(p, k),
    decreases k,
{
    if k > 0 {
        lemma_begun_within_all(p, rank, r, k - 1);
    }
}

proof fn lemma_begun_exact(p: Piece, k: int)
    requires
        1 <= k <= p.begins.len(),
    ensures
        begun_all(p, k) == 1 + begins_count(p.begins, k),
    decreases k,
{
    if k > 1 {
        lemma_begun_exact(p, k - 1);
        assert(begins_at(p, k - 1) == p.begins[k - 1]);
        assert(begins_count(p.begins, k) == begins_count(p.begins, k - 1) + if p.begins[k - 1] { 1nat } else { 0nat });
        assert(begun_all(p, k) == begun_all(p, k - 1) + if begins_at(p, k - 1) { 1nat } else { 0nat });
    } else {
        assert(begins_at(p, 0));
        assert(begun_all(p, 0) == 0);
        assert(begun_all(p, 1) == begun_all(p, 0) + 1);
        assert(begins_count(p.begins, 1) == 0);
    }
}

/// A piece begins its guest instructions at its first word and the words it marks, no more of them than it translates.
pub proof fn lemma_begun_fits(p: Piece, k: int)
    requires
        begins_fit(p),
    ensures
        begun_all(p, k) <= p.guest,
    decreases k,
{
    if k > 0 {
        if k <= p.begins.len() {
            lemma_begun_exact(p, k);
            if k < p.begins.len() {
                lemma_begins_count_grows(p.begins, k, p.begins.len() as int);
            }
        } else if k == 1 {
            assert(begun_all(p, 0) == 0);
            assert(begins_at(p, 0));
            assert(begun_all(p, 1) == 1);
            assert(begins_count(p.begins, p.begins.len() as int) == 0);
        } else {
            lemma_begun_fits(p, k - 1);
            assert(!begins_at(p, k - 1));
            assert(begun_all(p, k) == begun_all(p, k - 1));
        }
    }
}

proof fn lemma_begins_count_grows(begins: Seq<bool>, k1: int, k2: int)
    requires
        1 <= k1 <= k2 <= begins.len(),
    ensures
        begins_count(begins, k1) <= begins_count(begins, k2),
    decreases k2,
{
    if k1 < k2 {
        lemma_begins_count_grows(begins, k1, k2 - 1);
    }
}

/// One step of a run of a described piece from a word to a word of the piece that is not a look goes up in rank.
proof fn lemma_step_rises(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    descs: Seq<Desc>,
    rank: Seq<int>,
    start: Machine,
    n: nat,
)
    requires
        placed(a, instructions),
        described(instructions, a, descs),
        all_meant(step, instructions, a, descs),
        rank.len() == instructions.len(),
        descs_ranked(rank, descs, descs.len() as int),
        handed(a, start),
        runs(a, run(step, instructions, a, start, n)),
        runs(a, run(step, instructions, a, start, n + 1)),
        rank[index(a, run(step, instructions, a, start, n + 1).pc)] >= 0,
    ensures
        rank[index(a, run(step, instructions, a, start, n).pc)] < rank[index(a, run(step, instructions, a, start, n + 1).pc)],
{
    let before = run(step, instructions, a, start, n);
    let blocks = blocks_of(a, descs);
    lemma_described_blocks(step, instructions, a, descs);
    lemma_blocks_keep(step, instructions, a, blocks);
    lemma_chain_holds(step, instructions, a, in_blocks(blocks, a), start, n);
    assert(somewhere(blocks, a, before));
    let b = choose|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, before.pc)) && #[trigger] (blocks[b].inv)(before);
    assert(blocks[b] == block_of(a, descs[b]));
    lemma_moves(step, instructions, a, descs, b, before);
    let after = run(step, instructions, a, start, n + 1);
    let i = index(a, before.pc);
    let t = index(a, after.pc);
    lemma_descs_ranked(rank, descs, descs.len() as int, b);
    lemma_desc_ranked(a, rank, descs[b], i, t);
}

/// Every point of a whole run of such pieces has begun no more guest instructions since its last look than its piece
/// has words that begin one and rank at most where it stands: a look (the executor's at the piece's first word, or one
/// in the code) starts the count at a word that begins, and every other step goes up in rank.
proof fn lemma_begun_since_look(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    descs: Seq<Seq<Desc>>,
    ranks: Seq<Seq<int>>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
    n: nat,
)
    requires
        0 <= k < pieces.len(),
        descs.len() == pieces.len() && ranks.len() == pieces.len(),
        one_window(pieces, pieces[k].a),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] looking_ranked(step, pieces[i], descs[i], ranks[i], bound),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] is_chained(step, pieces[i].instructions, pieces[i].a),
        reenters(pieces, pieces[k].a, reenter),
        handed(pieces[k].a, start),
    ensures
        ({
            let w = whole_run(step, pieces, reenter, k, start, n);
            let p = pieces[w.0];
            runs(p.a, w.1) ==> guest_since_look(step, pieces, reenter, k, start, n)
                <= begun_upto(p, ranks[w.0], ranks[w.0][index(p.a, w.1.pc)], p.instructions.len() as int)
        }),
    decreases n,
{
    let (s1, n1) = lemma_whole_segment(step, pieces, reenter, k, start, n);
    let w = whole_run(step, pieces, reenter, k, start, n);
    let p = pieces[w.0];
    if runs(p.a, w.1) {
        assert(looking_ranked(step, pieces[w.0], descs[w.0], ranks[w.0], bound));
        let len = p.instructions.len() as int;
        let rank = ranks[w.0];
        let i = index(p.a, w.1.pc);
        if n == 0 {
            assert(i == 0);
            lemma_begun_one(p, rank, rank[i], len, i);
        } else {
            lemma_begun_since_look(step, pieces, descs, ranks, reenter, k, start, bound, (n - 1) as nat);
            let (s0, n0) = lemma_whole_segment(step, pieces, reenter, k, start, (n - 1) as nat);
            let before = whole_run(step, pieces, reenter, k, start, (n - 1) as nat);
            let q = before.0;
            let pq = pieces[q];
            let after = step(before.1, word_at(pq.instructions, pq.a, before.1.pc)).after;
            if runs(pq.a, before.1) && !after.ended && in_table(pq.a, after.pc) {
                assert(i == 0);
                lemma_begun_one(p, rank, rank[i], len, i);
            } else if runs(pq.a, before.1) {
                assert(w == (q, after));
                assert(run(step, pq.instructions, pq.a, s0, n0 + 1) == after);
                if looks_at(p, i) {
                    lemma_begun_one(p, rank, rank[i], len, i);
                } else {
                    assert(!(rank[i] < 0));
                    lemma_step_rises(step, pq.instructions, pq.a, descs[q], rank, s0, n0);
                    let h = index(pq.a, before.1.pc);
                    if begins_at(p, i) {
                        lemma_begun_one_more(p, rank, rank[h], rank[i], len, i);
                    } else {
                        lemma_begun_more(p, rank, rank[h], rank[i], len);
                    }
                }
            } else {
                assert(w == before);
            }
        }
    }
}

/// THE INTERRUPT BOUND WITH LOOKS IN THE CODE, in guest instructions: in a whole run of described pieces whose every
/// loop passes a look, each translating at most `bound` guest instructions, at most `bound` guest instructions are begun
/// between two looks. So N, per look-ahead setting, is the most guest instructions one piece translates: 1 at none,
/// `n` at bounded `n` (native.rs `limit`), and the instructions of the piece at full. A look that finds the flag set
/// leaves through its exit (the trust listed at the top of this module).
pub proof fn guest_instructions_between_looks(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    descs: Seq<Seq<Desc>>,
    ranks: Seq<Seq<int>>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
)
    requires
        0 <= k < pieces.len(),
        descs.len() == pieces.len() && ranks.len() == pieces.len(),
        one_window(pieces, pieces[k].a),
        forall|i: int| 0 <= i < pieces.len() ==> #[trigger] looking_ranked(step, pieces[i], descs[i], ranks[i], bound),
        reenters(pieces, pieces[k].a, reenter),
        handed(pieces[k].a, start),
    ensures
        guest_looks_within(step, pieces, reenter, k, start, bound),
{
    assert forall|i: int| 0 <= i < pieces.len() implies #[trigger] is_chained(step, pieces[i].instructions, pieces[i].a) by {
        assert(looking_ranked(step, pieces[i], descs[i], ranks[i], bound));
        described_is_chained(step, pieces[i].instructions, pieces[i].a, descs[i]);
    }
    assert forall|t: nat| #![trigger whole_run(step, pieces, reenter, k, start, t)] {
        let w = whole_run(step, pieces, reenter, k, start, t);
        runs(pieces[w.0].a, w.1) ==> guest_since_look(step, pieces, reenter, k, start, t) <= bound
    } by {
        let w = whole_run(step, pieces, reenter, k, start, t);
        let p = pieces[w.0];
        if runs(p.a, w.1) {
            lemma_begun_since_look(step, pieces, descs, ranks, reenter, k, start, bound, t);
            lemma_whole_segment(step, pieces, reenter, k, start, t);
            assert(looking_ranked(step, pieces[w.0], descs[w.0], ranks[w.0], bound));
            let len = p.instructions.len() as int;
            let r = ranks[w.0][index(p.a, w.1.pc)];
            lemma_begun_within_all(p, ranks[w.0], r, len);
            lemma_begun_fits(p, len);
        }
    }
}

proof fn pin_ranked_self_branch() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 24, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Branch { j: 3, by: -12, bb: 24, cut: 31 }, Desc::Exit { j: 7, guest: 0x400ffc }], seq![-1, 4, 5, 6, 2, 1, 0, 7, 8, 9, 10], 11)) by (compute); }
proof fn pin_ranked_self_branch_displaced() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 24, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Branch { j: 3, by: -12, bb: 24, cut: 31 }, Desc::Exit { j: 7, guest: 0x400ffc }], seq![-1, 4, 5, 6, 2, 1, 0, 7, 8, 9, 10], 11)) by (compute); }
proof fn pin_ranked_counted_loop() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 3, rd: 1, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 5, by: -20, bb: 24, cut: 31 }, Desc::Exit { j: 6, guest: 0x401008 }, Desc::Exit { j: 10, guest: 0x400ffc }], seq![-1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 3, 2, 1, 0], 18)) by (compute); }
proof fn pin_ranked_counted_loop_displaced() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 3, rd: 1, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 5, by: -20, bb: 24, cut: 31 }, Desc::Exit { j: 6, guest: 0x401008 }, Desc::Exit { j: 10, guest: 0x400ffc }], seq![-1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 3, 2, 1, 0], 18)) by (compute); }
proof fn pin_ranked_tested_loop() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 136, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 5, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 6, by: 60, bb: 24, cut: 31 }, Desc::Cut { j: 7, n: 1, c: 23, bb: 24 }, Desc::Register { j: 8, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 9, by: 60, bb: 24, cut: 23 }, Desc::Through { j: 10, rt: 2, rt2: 31, back: false, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 11, rd: 0, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 12, by: -48, bb: 24, cut: 23 }, Desc::Exit { j: 13, guest: 0x401008 }, Desc::Exit { j: 17, guest: 0x400ffc }, Desc::Mark { j: 21, bb: 24, c: 15 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 25, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 26, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 27, by: -68, bb: 24, cut: 23 }, Desc::Probes { j: 28, c: 15, from: 23, off: 0, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 32, by: -88, bb: 24, cut: 23 }, Desc::Frame { j: 37, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 38, by: 44, bb: 24, cut: 31 }, Desc::Register { j: 39, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 40, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 41, by: 48, bb: 24, cut: 31 }, Desc::Own { j: 42, n: 1, rt: 2, rt2: 31, bytes: 8, bb: 24 }, Desc::Register { j: 43, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 44, by: -28, bb: 24, cut: 31 }, Desc::Exit { j: 45, guest: 0x401008 }, Desc::Exit { j: 49, guest: 0x400ffc }, Desc::Mark { j: 53, bb: 24, c: 15 }], seq![-1, 28, 29, 30, 31, 32, 33, 34, 35, 36, 46, 47, 48, 49, 50, 51, 52, 56, 57, 58, 59, 53, 54, 55, 37, 38, 39, 40, 41, 42, 43, 44, 45, 26, 25, 24, 23, -1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 19, 20, 21, 22, 16, 17, 18, 3, 2, 1, 0], 60)) by (compute); }
proof fn pin_ranked_tested_loop_displaced() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 136, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 5, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 6, by: 60, bb: 24, cut: 31 }, Desc::Cut { j: 7, n: 1, c: 23, bb: 24 }, Desc::Register { j: 8, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 9, by: 60, bb: 24, cut: 23 }, Desc::Through { j: 10, rt: 2, rt2: 31, back: false, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 11, rd: 0, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 12, by: -48, bb: 24, cut: 23 }, Desc::Exit { j: 13, guest: 0x401008 }, Desc::Exit { j: 17, guest: 0x400ffc }, Desc::Mark { j: 21, bb: 24, c: 15 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 25, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 26, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 27, by: -68, bb: 24, cut: 23 }, Desc::Probes { j: 28, c: 15, from: 23, off: 0, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 32, by: -88, bb: 24, cut: 23 }, Desc::Frame { j: 37, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 38, by: 44, bb: 24, cut: 31 }, Desc::Register { j: 39, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 40, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 41, by: 48, bb: 24, cut: 31 }, Desc::Own { j: 42, n: 1, rt: 2, rt2: 31, bytes: 8, bb: 24 }, Desc::Register { j: 43, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 44, by: -28, bb: 24, cut: 31 }, Desc::Exit { j: 45, guest: 0x401008 }, Desc::Exit { j: 49, guest: 0x400ffc }, Desc::Mark { j: 53, bb: 24, c: 15 }], seq![-1, 28, 29, 30, 31, 32, 33, 34, 35, 36, 46, 47, 48, 49, 50, 51, 52, 56, 57, 58, 59, 53, 54, 55, 37, 38, 39, 40, 41, 42, 43, 44, 45, 26, 25, 24, 23, -1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 19, 20, 21, 22, 16, 17, 18, 3, 2, 1, 0], 60)) by (compute); }
proof fn pin_ranked_store_tested_loop() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 140, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 5, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 6, by: 60, bb: 24, cut: 31 }, Desc::Cut { j: 7, n: 1, c: 23, bb: 24 }, Desc::Register { j: 8, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 9, by: 60, bb: 24, cut: 23 }, Desc::Through { j: 10, rt: 31, rt2: 31, back: false, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 11, rd: 0, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 12, by: -48, bb: 24, cut: 23 }, Desc::Exit { j: 13, guest: 0x401008 }, Desc::Exit { j: 17, guest: 0x400ffc }, Desc::Mark { j: 21, bb: 24, c: 15 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 25, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 26, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 27, by: -68, bb: 24, cut: 23 }, Desc::Probes { j: 28, c: 15, from: 23, off: 0, bytes: 8, store: true, bb: 24 }, Desc::Branch { j: 33, by: -92, bb: 24, cut: 23 }, Desc::Frame { j: 38, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 39, by: 44, bb: 24, cut: 31 }, Desc::Register { j: 40, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 41, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 42, by: 48, bb: 24, cut: 31 }, Desc::Own { j: 43, n: 1, rt: 31, rt2: 31, bytes: 8, bb: 24 }, Desc::Register { j: 44, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 45, by: -28, bb: 24, cut: 31 }, Desc::Exit { j: 46, guest: 0x401008 }, Desc::Exit { j: 50, guest: 0x400ffc }, Desc::Mark { j: 54, bb: 24, c: 15 }], seq![-1, 28, 29, 30, 31, 32, 33, 34, 35, 36, 47, 48, 49, 50, 51, 52, 53, 57, 58, 59, 60, 54, 55, 56, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 26, 25, 24, 23, -1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 19, 20, 21, 22, 16, 17, 18, 3, 2, 1, 0], 61)) by (compute); }
proof fn pin_ranked_post_load_loop() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 4, by: 68, bb: 24, cut: 31 }, Desc::Cut { j: 5, n: 1, c: 23, bb: 24 }, Desc::Register { j: 6, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 7, by: 68, bb: 24, cut: 23 }, Desc::Register { j: 8, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Through { j: 9, rt: 2, rt2: 31, back: true, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 10, rd: 1, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 11, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 12, by: -48, bb: 24, cut: 31 }, Desc::Exit { j: 13, guest: 0x401008 }, Desc::Exit { j: 17, guest: 0x400ffc }, Desc::Mark { j: 21, bb: 24, c: 15 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 25, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 26, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 27, by: -76, bb: 24, cut: 23 }, Desc::Probes { j: 28, c: 15, from: 23, off: 0, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 32, by: -96, bb: 24, cut: 23 }], seq![-1, 5, 6, 7, 8, 9, 10, 11, 21, 22, 23, 24, 25, 26, 27, 28, 29, 33, 34, 35, 36, 30, 31, 32, 12, 13, 14, 15, 16, 17, 18, 19, 20, 3, 2, 1, 0], 37)) by (compute); }
proof fn pin_ranked_post_store_loop() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 4, by: 68, bb: 24, cut: 31 }, Desc::Cut { j: 5, n: 1, c: 23, bb: 24 }, Desc::Register { j: 6, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 7, by: 68, bb: 24, cut: 23 }, Desc::Register { j: 8, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Through { j: 9, rt: 31, rt2: 31, back: true, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 10, rd: 1, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 11, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 12, by: -48, bb: 24, cut: 31 }, Desc::Exit { j: 13, guest: 0x401008 }, Desc::Exit { j: 17, guest: 0x400ffc }, Desc::Mark { j: 21, bb: 24, c: 15 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 25, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 26, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 27, by: -76, bb: 24, cut: 23 }, Desc::Probes { j: 28, c: 15, from: 23, off: 0, bytes: 8, store: true, bb: 24 }, Desc::Branch { j: 33, by: -100, bb: 24, cut: 23 }], seq![-1, 5, 6, 7, 8, 9, 10, 11, 22, 23, 24, 25, 26, 27, 28, 29, 30, 34, 35, 36, 37, 31, 32, 33, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 3, 2, 1, 0], 38)) by (compute); }
/// What a look in the code is: the look's load followed by `cbnz x23` is one where the piece marks it (the piece of
/// `b .` starts so); an unmarked word, an `add`, or the load followed by anything but `cbnz x23` (here `cbz x23`, and
/// `cbnz w23`, which tests only the low 32 bits), is none.
proof fn what_a_look_in_the_code_is(p: Piece)
    requires
        p.instructions.len() >= 2,
        p.looks.len() >= 1,
    ensures
        p.looks[0] && p.instructions[0] == 0xf9407f97u32 && p.instructions[1] == 0xb50000d7u32 ==> looks_at(p, 0),
        !p.looks[0] ==> !looks_at(p, 0),
        p.instructions[0] == 0x91000400u32 ==> !looks_at(p, 0),
        p.instructions[0] == 0xf9407f97u32 && p.instructions[1] == 0xb40000d7u32 ==> !looks_at(p, 0),
        p.instructions[0] == 0xf9407f97u32 && p.instructions[1] == 0x350000d7u32 ==> !looks_at(p, 0),
{
    assert(is_look_test(0xb50000d7u32)) by (compute);
    assert(!is_look_test(0xb40000d7u32)) by (compute);
    assert(!is_look_test(0x350000d7u32)) by (compute);
}

/// What a look test is, field by field (Arm ARM, CBNZ: sf<31> 1, 011010<30:25>, op<24> 1, imm19<23:5>, Rt<4:0> 23):
/// `cbnz x23` to every offset is one, and a word that differs from it in any one other field is none: every other
/// register, the 32-bit form, `cbz`, and every other value of bits 30:25.
proof fn what_a_look_test_is(imm19: u32, field: u32)
    requires
        imm19 < 0x8_0000,
    ensures
        is_look_test(0xb500_0017u32 | (imm19 << 5u32)),
        field < 32 && field != 23 ==> !is_look_test(0xb500_0000u32 | (imm19 << 5u32) | field),
        !is_look_test(0x3500_0017u32 | (imm19 << 5u32)),
        !is_look_test(0xb400_0017u32 | (imm19 << 5u32)),
        field < 64 && field != 0x1a ==> !is_look_test(0x8100_0017u32 | (field << 25u32) | (imm19 << 5u32)),
{
    assert(imm19 < 0x8_0000u32 ==> ((0xb500_0017u32 | (imm19 << 5u32)) & 0xff00_001fu32) == 0xb500_0017u32) by (bit_vector);
    assert(imm19 < 0x8_0000u32 && field < 32u32 && field != 23u32
        ==> ((0xb500_0000u32 | (imm19 << 5u32) | field) & 0xff00_001fu32) != 0xb500_0017u32) by (bit_vector);
    assert(imm19 < 0x8_0000u32 ==> ((0x3500_0017u32 | (imm19 << 5u32)) & 0xff00_001fu32) != 0xb500_0017u32) by (bit_vector);
    assert(imm19 < 0x8_0000u32 ==> ((0xb400_0017u32 | (imm19 << 5u32)) & 0xff00_001fu32) != 0xb500_0017u32) by (bit_vector);
    assert(imm19 < 0x8_0000u32 && field < 64u32 && field != 0x1au32
        ==> ((0x8100_0017u32 | (field << 25u32) | (imm19 << 5u32)) & 0xff00_001fu32) != 0xb500_0017u32) by (bit_vector);
}

/// The look's load as the piece's last word, even marked, is no look: no `cbnz x23` follows it in the piece.
proof fn a_load_last_in_the_piece_is_no_look(p: Piece)
    requires
        p.instructions.len() == 1,
        p.instructions[0] == 0xf9407f97u32,
        p.looks.len() == 1,
        p.looks[0],
    ensures
        !looks_at(p, 0),
{
}

proof fn pin_ranked_post_load_line() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 48, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 1, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 4, by: 48, bb: 24, cut: 23 }, Desc::Register { j: 5, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Through { j: 6, rt: 2, rt2: 31, back: true, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 7, rd: 1, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 8, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Exit { j: 9, guest: 0x401004 }, Desc::Mark { j: 13, bb: 24, c: 15 }, Desc::Register { j: 16, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 17, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 18, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 19, by: -56, bb: 24, cut: 23 }, Desc::Probes { j: 20, c: 15, from: 23, off: 0, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 24, by: -76, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 5, 6, 7, 8, 9, 10, 11, 12, 13], 25)) by (compute); }
proof fn pin_ranked_line_to_jump() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 24, bb: 24, cut: 31 }, Desc::Cut { j: 4, n: 30, c: 23, bb: 24 }, Desc::TableJump { j: 5, link: false }, Desc::Branch { j: 9, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 10, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 1, 0], 17)) by (compute); }
proof fn pin_ranked_stand_in_add_line() { assert(ranked(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9004f9du32, rt: 31, off: 152, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Frame { j: 1, f: FrameAccess { word: 0xaa1803fdu32, rt: 29, off: 24, moves: true }, bb: 24, bb2: 29, cut: 31 }, Desc::Frame { j: 2, f: FrameAccess { word: 0xf9404798u32, rt: 24, off: 136, moves: false }, bb: 29, bb2: 29, cut: 31 }, Desc::Register { j: 3, rd: 24, sp: false, bb: 29, cut: 31 }, Desc::Register { j: 4, rd: 0, sp: false, bb: 29, cut: 31 }, Desc::Frame { j: 5, f: FrameAccess { word: 0xf9004798u32, rt: 31, off: 136, moves: false }, bb: 29, bb2: 29, cut: 31 }, Desc::Frame { j: 6, f: FrameAccess { word: 0xaa1d03f8u32, rt: 24, off: 29, moves: true }, bb: 29, bb2: 24, cut: 31 }, Desc::Frame { j: 7, f: FrameAccess { word: 0xf9404f9du32, rt: 29, off: 152, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Exit { j: 8, guest: 0x401004 }], seq![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], 12)) by (compute); }
proof fn pin_ranked_stand_in_load_line() { assert(ranked(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9004f9du32, rt: 31, off: 152, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Frame { j: 1, f: FrameAccess { word: 0xaa1803fdu32, rt: 29, off: 24, moves: true }, bb: 24, bb2: 29, cut: 31 }, Desc::Frame { j: 2, f: FrameAccess { word: 0xf9404798u32, rt: 24, off: 136, moves: false }, bb: 29, bb2: 29, cut: 31 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 29, cut: 31 }, Desc::Either { j: 4, by: 52, bb: 29, cut: 31 }, Desc::Cut { j: 5, n: 24, c: 23, bb: 29 }, Desc::Register { j: 6, rd: 15, sp: false, bb: 29, cut: 23 }, Desc::Either { j: 7, by: 52, bb: 29, cut: 23 }, Desc::Through { j: 8, rt: 2, rt2: 31, back: false, off: 0, bytes: 8, bb: 29, cut: 23 }, Desc::Register { j: 9, rd: 2, sp: false, bb: 29, cut: 23 }, Desc::Frame { j: 10, f: FrameAccess { word: 0xf9004798u32, rt: 31, off: 136, moves: false }, bb: 29, bb2: 29, cut: 23 }, Desc::Frame { j: 11, f: FrameAccess { word: 0xaa1d03f8u32, rt: 24, off: 29, moves: true }, bb: 29, bb2: 24, cut: 23 }, Desc::Frame { j: 12, f: FrameAccess { word: 0xf9404f9du32, rt: 29, off: 152, moves: false }, bb: 24, bb2: 24, cut: 23 }, Desc::Exit { j: 13, guest: 0x401004 }, Desc::Mark { j: 17, bb: 29, c: 15 }, Desc::Register { j: 20, rd: 15, sp: false, bb: 29, cut: 23 }, Desc::Register { j: 21, rd: 15, sp: false, bb: 29, cut: 23 }, Desc::Either { j: 22, by: 8, bb: 29, cut: 23 }, Desc::Branch { j: 23, by: -60, bb: 29, cut: 23 }, Desc::Probes { j: 24, c: 15, from: 23, off: 0, bytes: 8, store: false, bb: 29 }, Desc::Branch { j: 28, by: -80, bb: 29, cut: 23 }], seq![0, 1, 2, 3, 4, 5, 6, 7, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 8, 9, 10, 11, 12, 13, 14, 15, 16], 29)) by (compute); }
proof fn pin_ranked_load_4096() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 1, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 4, by: 36, bb: 24, cut: 23 }, Desc::Through { j: 5, rt: 2, rt2: 31, back: false, off: 4096, bytes: 8, bb: 24, cut: 23 }, Desc::Exit { j: 6, guest: 0x401000 }, Desc::Mark { j: 10, bb: 24, c: 15 }, Desc::Register { j: 13, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 14, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 15, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 16, by: -44, bb: 24, cut: 23 }, Desc::Probes { j: 17, c: 15, from: 23, off: 4096, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 21, by: -64, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 14, 15, 16, 17, 18, 19, 20, 21, 5, 6, 7, 8, 9, 10, 11, 12, 13], 22)) by (compute); }
proof fn pin_ranked_store_4096() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 1, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 4, by: 36, bb: 24, cut: 23 }, Desc::Through { j: 5, rt: 31, rt2: 31, back: false, off: 4096, bytes: 8, bb: 24, cut: 23 }, Desc::Exit { j: 6, guest: 0x401000 }, Desc::Mark { j: 10, bb: 24, c: 15 }, Desc::Register { j: 13, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 14, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 15, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 16, by: -44, bb: 24, cut: 23 }, Desc::Probes { j: 17, c: 15, from: 23, off: 4096, bytes: 8, store: true, bb: 24 }, Desc::Branch { j: 22, by: -68, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 15, 16, 17, 18, 19, 20, 21, 22, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14], 23)) by (compute); }
proof fn pin_ranked_load_32760() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 1, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 4, by: 36, bb: 24, cut: 23 }, Desc::Through { j: 5, rt: 2, rt2: 31, back: false, off: 32760, bytes: 8, bb: 24, cut: 23 }, Desc::Exit { j: 6, guest: 0x401000 }, Desc::Mark { j: 10, bb: 24, c: 15 }, Desc::Register { j: 13, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 14, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 15, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 16, by: -44, bb: 24, cut: 23 }, Desc::Probes { j: 17, c: 15, from: 23, off: 32760, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 21, by: -64, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 14, 15, 16, 17, 18, 19, 20, 21, 5, 6, 7, 8, 9, 10, 11, 12, 13], 22)) by (compute); }
proof fn pin_ranked_load_word_4096() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 1, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 4, by: 36, bb: 24, cut: 23 }, Desc::Through { j: 5, rt: 2, rt2: 31, back: false, off: 4096, bytes: 4, bb: 24, cut: 23 }, Desc::Exit { j: 6, guest: 0x401000 }, Desc::Mark { j: 10, bb: 24, c: 15 }, Desc::Register { j: 13, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 14, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 15, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 16, by: -44, bb: 24, cut: 23 }, Desc::Probes { j: 17, c: 15, from: 23, off: 4096, bytes: 4, store: false, bb: 24 }, Desc::Branch { j: 21, by: -64, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 14, 15, 16, 17, 18, 19, 20, 21, 5, 6, 7, 8, 9, 10, 11, 12, 13], 22)) by (compute); }
proof fn pin_ranked_load_byte_4095() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 28, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 1, c: 23, bb: 24 }, Desc::Through { j: 3, rt: 2, rt2: 31, back: false, off: 4095, bytes: 1, bb: 24, cut: 23 }, Desc::Exit { j: 4, guest: 0x401000 }, Desc::Mark { j: 8, bb: 24, c: 15 }], seq![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 11)) by (compute); }
proof fn pin_ranked_load_4096_to_jump() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 48, bb: 24, cut: 31 }, Desc::Cut { j: 3, n: 1, c: 23, bb: 24 }, Desc::Register { j: 4, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 5, by: 48, bb: 24, cut: 23 }, Desc::Through { j: 6, rt: 2, rt2: 31, back: false, off: 4096, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 7, rd: 23, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 8, by: 72, bb: 24, cut: 31 }, Desc::Cut { j: 9, n: 30, c: 23, bb: 24 }, Desc::TableJump { j: 10, link: false }, Desc::Mark { j: 14, bb: 24, c: 15 }, Desc::Register { j: 17, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 18, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 19, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 20, by: -56, bb: 24, cut: 23 }, Desc::Probes { j: 21, c: 15, from: 23, off: 4096, bytes: 8, store: false, bb: 24 }, Desc::Branch { j: 25, by: -76, bb: 24, cut: 23 }, Desc::Branch { j: 26, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 27, code: 7 }], seq![2, 3, 4, 5, 6, 7, 17, 18, 19, 20, 21, 22, 23, 24, 31, 32, 33, 8, 9, 10, 11, 12, 13, 14, 15, 16, 25, 26, 27, 28, 29, 30, 1, 0], 34)) by (compute); }
proof fn pin_ranked_store_tested_loop_displaced() { assert(ranked_looking(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 1, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 140, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 5, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 6, by: 60, bb: 24, cut: 31 }, Desc::Cut { j: 7, n: 1, c: 23, bb: 24 }, Desc::Register { j: 8, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 9, by: 60, bb: 24, cut: 23 }, Desc::Through { j: 10, rt: 31, rt2: 31, back: false, off: 0, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 11, rd: 0, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 12, by: -48, bb: 24, cut: 23 }, Desc::Exit { j: 13, guest: 0x401008 }, Desc::Exit { j: 17, guest: 0x400ffc }, Desc::Mark { j: 21, bb: 24, c: 15 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 25, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 26, by: 8, bb: 24, cut: 23 }, Desc::Branch { j: 27, by: -68, bb: 24, cut: 23 }, Desc::Probes { j: 28, c: 15, from: 23, off: 0, bytes: 8, store: true, bb: 24 }, Desc::Branch { j: 33, by: -92, bb: 24, cut: 23 }, Desc::Frame { j: 38, f: FrameAccess { word: 0xf9407f97u32, rt: 23, off: 248, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Either { j: 39, by: 44, bb: 24, cut: 31 }, Desc::Register { j: 40, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 41, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 42, by: 48, bb: 24, cut: 31 }, Desc::Own { j: 43, n: 1, rt: 31, rt2: 31, bytes: 8, bb: 24 }, Desc::Register { j: 44, rd: 0, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 45, by: -28, bb: 24, cut: 31 }, Desc::Exit { j: 46, guest: 0x401008 }, Desc::Exit { j: 50, guest: 0x400ffc }, Desc::Mark { j: 54, bb: 24, c: 15 }], seq![-1, 28, 29, 30, 31, 32, 33, 34, 35, 36, 47, 48, 49, 50, 51, 52, 53, 57, 58, 59, 60, 54, 55, 56, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 26, 25, 24, 23, -1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 19, 20, 21, 22, 16, 17, 18, 3, 2, 1, 0], 61)) by (compute); }
proof fn pin_ranked_stack_step() { assert(ranked(seq![Desc::StackStep { j: 0, k: -16, off: 0, bb: 24, cut: 31 }, Desc::Exit { j: 2, guest: 0x401000 }], seq![0, 1, 2, 3, 4, 5], 6)) by (compute); }
proof fn pin_ranked_stack_step_up() { assert(ranked(seq![Desc::StackStep { j: 0, k: 16, off: -4, bb: 24, cut: 31 }, Desc::Exit { j: 2, guest: 0x401000 }], seq![0, 1, 2, 3, 4, 5], 6)) by (compute); }
proof fn pin_ranked_stack_pair_post() { assert(ranked(seq![Desc::StackAccess { j: 0, rt: 29, rt2: 30, off: 0, moves: 16, bytes: 16, bb: 24 }, Desc::Exit { j: 1, guest: 0x401000 }], seq![0, 1, 2, 3, 4], 5)) by (compute); }
proof fn pin_ranked_stack_pair_pre() { assert(ranked(seq![Desc::StackAccess { j: 0, rt: 31, rt2: 31, off: -16, moves: -16, bytes: 16, bb: 24 }, Desc::Exit { j: 1, guest: 0x401000 }], seq![0, 1, 2, 3, 4], 5)) by (compute); }
proof fn pin_ranked_stack_cut() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 24, bb: 24, cut: 31 }, Desc::StackCut { j: 3, n: 15, bb: 24, cut: 31 }, Desc::Exit { j: 4, guest: 0x401000 }, Desc::Mark { j: 8, bb: 24, c: 15 }], seq![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 11)) by (compute); }
proof fn pin_ranked_stack_structure() { assert(ranked(seq![Desc::Register { j: 0, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 24, bb: 24, cut: 31 }, Desc::StackAccess { j: 3, rt: 31, rt2: 31, off: 0, moves: 0, bytes: 64, bb: 24 }, Desc::Exit { j: 4, guest: 0x401000 }, Desc::Register { j: 8, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 9, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 10, by: 8, bb: 24, cut: 31 }, Desc::Stop { j: 11 }, Desc::Probes { j: 12, c: 23, from: 31, off: 0, bytes: 64, store: false, bb: 24 }, Desc::Branch { j: 16, by: -52, bb: 24, cut: 31 }], seq![0, 1, 2, 12, 13, 14, 15, 16, 3, 4, 5, 6, 7, 8, 9, 10, 11], 17)) by (compute); }
proof fn pin_ranked_stack_post_register() { assert(ranked(seq![Desc::Register { j: 0, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 64, bb: 24, cut: 31 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 5, by: 56, bb: 24, cut: 31 }, Desc::Register { j: 6, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 7, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 8, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 9, by: 80, bb: 24, cut: 31 }, Desc::Cut { j: 10, n: 15, c: 15, bb: 24 }, Desc::StackVia { j: 11, rt: 31, rt2: 31, bytes: 64, bb: 24, cut: 15 }, Desc::StackMove { j: 13, bb: 24, cut: 15 }, Desc::Exit { j: 14, guest: 0x401000 }, Desc::Branch { j: 18, by: 56, bb: 24, cut: 31 }, Desc::Register { j: 19, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 20, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 21, by: 8, bb: 24, cut: 31 }, Desc::Stop { j: 22 }, Desc::Probes { j: 23, c: 15, from: 31, off: 0, bytes: 64, store: true, bb: 24 }, Desc::Branch { j: 28, by: -88, bb: 24, cut: 31 }, Desc::Mark { j: 29, bb: 24, c: 15 }, Desc::Call { j: 32, code: 6 }], seq![2, 3, 4, 5, 6, 7, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 33, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 30, 31, 32, 34, 35, 36, 37, 38, 1, 0], 39)) by (compute); }
proof fn pin_ranked_stack_at() { assert(ranked(seq![Desc::Register { j: 0, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 8, bb: 24, cut: 31 }, Desc::Stop { j: 3 }, Desc::StackAt { j: 4, off: -208, rt: 31, rt2: 31, bytes: 4, bb: 24, cut: 31 }, Desc::Exit { j: 7, guest: 0x401000 }], seq![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 11)) by (compute); }
proof fn pin_ranked_stack_short_probes() { assert(ranked(seq![Desc::Register { j: 0, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 24, bb: 24, cut: 31 }, Desc::StackAccess { j: 4, rt: 31, rt2: 31, off: 0, moves: 24, bytes: 24, bb: 24 }, Desc::Exit { j: 5, guest: 0x401000 }, Desc::Register { j: 9, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 10, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 11, by: 8, bb: 24, cut: 31 }, Desc::Stop { j: 12 }, Desc::StackProbes { j: 13, c: 23, bytes: 24, store: true, bb: 24 }, Desc::Branch { j: 17, by: -52, bb: 24, cut: 31 }], seq![0, 1, 2, 3, 13, 14, 15, 16, 17, 4, 5, 6, 7, 8, 9, 10, 11, 12], 18)) by (compute); }
proof fn pin_ranked_pair_through_cut() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 36, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 32, bb: 24, cut: 31 }, Desc::Cut { j: 4, n: 25, c: 23, bb: 24 }, Desc::Through { j: 5, rt: 8, rt2: 9, back: false, off: 0, bytes: 16, bb: 24, cut: 23 }, Desc::Exit { j: 6, guest: 0x401000 }, Desc::Branch { j: 10, by: 16, bb: 24, cut: 31 }, Desc::Mark { j: 11, bb: 24, c: 15 }, Desc::Call { j: 14, code: 6 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15, 12, 13, 14, 16, 17, 18, 19, 20, 1, 0], 21)) by (compute); }
proof fn pin_ranked_cut_into_x29() { assert(ranked(seq![Desc::Frame { j: 0, f: FrameAccess { word: 0xf9004b9du32, rt: 31, off: 144, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Frame { j: 1, f: FrameAccess { word: 0xf940438fu32, rt: 15, off: 128, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 132, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 29, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 5, by: 128, bb: 24, cut: 31 }, Desc::Cut { j: 6, n: 5, c: 29, bb: 24 }, Desc::Frame { j: 7, f: FrameAccess { word: 0xf9403397u32, rt: 23, off: 96, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Register { j: 8, rd: 23, sp: false, bb: 24, cut: 29 }, Desc::Either { j: 9, by: 72, bb: 24, cut: 29 }, Desc::Frame { j: 10, f: FrameAccess { word: 0xf9403797u32, rt: 23, off: 104, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Register { j: 11, rd: 23, sp: false, bb: 24, cut: 29 }, Desc::Register { j: 12, rd: 23, sp: false, bb: 24, cut: 29 }, Desc::Either { j: 13, by: 56, bb: 24, cut: 29 }, Desc::Frame { j: 14, f: FrameAccess { word: 0xf9001f80u32, rt: 31, off: 56, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Register { j: 15, rd: 0, sp: false, bb: 24, cut: 29 }, Desc::Register { j: 16, rd: 0, sp: false, bb: 24, cut: 29 }, Desc::Frame { j: 17, f: FrameAccess { word: 0xf9403b97u32, rt: 23, off: 112, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Through { j: 18, rt: 23, rt2: 31, back: false, off: 0, bytes: 8, bb: 24, cut: 29 }, Desc::Frame { j: 19, f: FrameAccess { word: 0xf900339fu32, rt: 31, off: 96, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Frame { j: 20, f: FrameAccess { word: 0xf9403b8fu32, rt: 15, off: 112, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Register { j: 21, rd: 15, sp: false, bb: 24, cut: 29 }, Desc::Either { j: 22, by: 8, bb: 24, cut: 29 }, Desc::Branch { j: 23, by: 8, bb: 24, cut: 29 }, Desc::Register { j: 24, rd: 15, sp: false, bb: 24, cut: 29 }, Desc::Frame { j: 25, f: FrameAccess { word: 0xf9401f80u32, rt: 0, off: 56, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Branch { j: 26, by: 16, bb: 24, cut: 29 }, Desc::Through { j: 27, rt: 31, rt2: 31, back: false, off: 0, bytes: 8, bb: 24, cut: 29 }, Desc::Frame { j: 28, f: FrameAccess { word: 0xf900339fu32, rt: 31, off: 96, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Register { j: 29, rd: 15, sp: false, bb: 24, cut: 29 }, Desc::Frame { j: 30, f: FrameAccess { word: 0xf900438fu32, rt: 31, off: 128, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Frame { j: 31, f: FrameAccess { word: 0xf9404b9du32, rt: 29, off: 144, moves: false }, bb: 24, bb2: 24, cut: 29 }, Desc::Exit { j: 32, guest: 0x401000 }, Desc::Branch { j: 36, by: 16, bb: 24, cut: 31 }, Desc::Mark { j: 37, bb: 24, c: 29 }, Desc::Call { j: 40, code: 6 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 41, 38, 39, 40, 42, 43, 44, 45, 46, 1, 0], 47)) by (compute); }
proof fn pin_ranked_negative_probes() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 40, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 7, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 4, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 5, by: 36, bb: 24, cut: 23 }, Desc::Through { j: 6, rt: 31, rt2: 31, back: false, off: -100, bytes: 8, bb: 24, cut: 23 }, Desc::Exit { j: 7, guest: 0x401000 }, Desc::Mark { j: 11, bb: 24, c: 15 }, Desc::Probes { j: 14, c: 15, from: 23, off: -100, bytes: 8, store: true, bb: 24 }, Desc::Branch { j: 19, by: -52, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 5, 12, 13, 14, 15, 16, 17, 18, 19, 6, 7, 8, 9, 10, 11], 20)) by (compute); }
proof fn pin_ranked_same_displaced() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 52, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 20, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 4, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 5, by: 48, bb: 24, cut: 23 }, Desc::Register { j: 6, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::ShiftThrough { j: 7, k: 0, rt: 31, rt2: 31, bytes: 8, bb: 24, cut: 23 }, Desc::Register { j: 9, rd: 20, sp: false, bb: 24, cut: 31 }, Desc::Exit { j: 10, guest: 0x401000 }, Desc::Mark { j: 14, bb: 24, c: 15 }, Desc::Probes { j: 17, c: 15, from: 23, off: 0, bytes: 16, store: false, bb: 24 }, Desc::Branch { j: 21, by: -60, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 5, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 6, 7, 8, 9, 10], 22)) by (compute); }
proof fn pin_ranked_jump_displaced() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 20, bb: 24, cut: 31 }, Desc::DisplacedTableJump { j: 3, n: 7, link: false }, Desc::Branch { j: 7, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 8, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 1, 0], 15)) by (compute); }
proof fn pin_ranked_stack_cut_displaced() { assert(ranked(seq![Desc::Register { j: 0, rd: 31, sp: true, bb: 24, cut: 31 }, Desc::Exit { j: 1, guest: 0x401000 }], seq![0, 1, 2, 3, 4], 5)) by (compute); }
proof fn pin_ranked_jump_frame() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Frame { j: 1, f: FrameAccess { word: 0xf9400b97u32, rt: 23, off: 16, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 28, bb: 24, cut: 31 }, Desc::Frame { j: 4, f: FrameAccess { word: 0xf9400b97u32, rt: 23, off: 16, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Cut { j: 5, n: 23, c: 23, bb: 24 }, Desc::TableJump { j: 6, link: false }, Desc::Branch { j: 10, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 11, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 1, 0], 18)) by (compute); }
proof fn pin_ranked_call_link() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 36, bb: 24, cut: 31 }, Desc::Cut { j: 3, n: 30, c: 23, bb: 24 }, Desc::TableJump { j: 4, link: true }, Desc::Branch { j: 11, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 12, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 1, 0], 19)) by (compute); }
proof fn pin_ranked_return_zero() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 3, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 4, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 5, by: 8, bb: 24, cut: 31 }, Desc::Branch { j: 6, by: 8, bb: 24, cut: 31 }, Desc::Branch { j: 7, by: 32, bb: 24, cut: 31 }, Desc::Register { j: 8, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 9, by: 52, bb: 24, cut: 31 }, Desc::Cut { j: 10, n: 31, c: 23, bb: 24 }, Desc::TableJump { j: 11, link: false }, Desc::Resume { j: 15, code: 8, bb: 24, cut: 31 }, Desc::Frame { j: 20, f: FrameAccess { word: 0xf9402f9eu32, rt: 30, off: 88, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Branch { j: 21, by: -52, bb: 24, cut: 31 }, Desc::Branch { j: 22, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 23, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 17, 18, 19, 20, 21, 22, 23, 10, 11, 12, 13, 14, 15, 16, 24, 25, 26, 27, 28, 29, 1, 0], 30)) by (compute); }
proof fn pin_ranked_jump_zero_displaced() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Register { j: 1, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 2, by: 20, bb: 24, cut: 31 }, Desc::DisplacedTableJump { j: 3, n: 31, link: false }, Desc::Branch { j: 7, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 8, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 1, 0], 15)) by (compute); }
proof fn pin_ranked_call_frame_displaced() { assert(ranked(seq![Desc::Register { j: 0, rd: 18, sp: false, bb: 24, cut: 31 }, Desc::Frame { j: 1, f: FrameAccess { word: 0xf9400b97u32, rt: 23, off: 16, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::Register { j: 2, rd: 23, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 3, by: 36, bb: 24, cut: 31 }, Desc::Frame { j: 4, f: FrameAccess { word: 0xf9400b97u32, rt: 23, off: 16, moves: false }, bb: 24, bb2: 24, cut: 31 }, Desc::DisplacedTableJump { j: 5, n: 23, link: true }, Desc::Branch { j: 12, by: 4, bb: 24, cut: 31 }, Desc::Call { j: 13, code: 7 }], seq![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 1, 0], 20)) by (compute); }
proof fn pin_ranked_shift_through() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 44, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 13, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 4, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 5, by: 40, bb: 24, cut: 23 }, Desc::ShiftThrough { j: 6, k: -312, rt: 31, rt2: 31, bytes: 8, bb: 24, cut: 23 }, Desc::Exit { j: 8, guest: 0x401000 }, Desc::Mark { j: 12, bb: 24, c: 15 }, Desc::Probes { j: 15, c: 15, from: 23, off: -312, bytes: 16, store: false, bb: 24 }, Desc::Branch { j: 19, by: -52, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 5, 11, 12, 13, 14, 15, 16, 17, 18, 19, 6, 7, 8, 9, 10], 20)) by (compute); }
proof fn pin_ranked_shift_through_displaced() { assert(ranked(seq![Desc::Register { j: 0, rd: 15, sp: false, bb: 24, cut: 31 }, Desc::Either { j: 1, by: 44, bb: 24, cut: 31 }, Desc::Cut { j: 2, n: 7, c: 23, bb: 24 }, Desc::Register { j: 3, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Register { j: 4, rd: 15, sp: false, bb: 24, cut: 23 }, Desc::Either { j: 5, by: 40, bb: 24, cut: 23 }, Desc::ShiftThrough { j: 6, k: -328, rt: 31, rt2: 31, bytes: 8, bb: 24, cut: 23 }, Desc::Exit { j: 8, guest: 0x401000 }, Desc::Mark { j: 12, bb: 24, c: 15 }, Desc::Probes { j: 15, c: 15, from: 23, off: -328, bytes: 16, store: false, bb: 24 }, Desc::Branch { j: 19, by: -52, bb: 24, cut: 23 }], seq![0, 1, 2, 3, 4, 5, 11, 12, 13, 14, 15, 16, 17, 18, 19, 6, 7, 8, 9, 10], 20)) by (compute); }

/// A hand-written byte switch, described and ranked (`tests/compose.rs` makes it).
proof fn pin_switch() { assert(described(seq![0x38614b0bu32, 0x8b0b094au32, 0x10000077u32, 0x8b2b6af7u32, 0xd61f02e0u32, 0x140000ffu32, 0x140000feu32, 0x140000fdu32, 0x140000fcu32, 0x140000fbu32, 0x140000fau32, 0x140000f9u32, 0x140000f8u32, 0x140000f7u32, 0x140000f6u32, 0x140000f5u32, 0x140000f4u32, 0x140000f3u32, 0x140000f2u32, 0x140000f1u32, 0x140000f0u32, 0x140000efu32, 0x140000eeu32, 0x140000edu32, 0x140000ecu32, 0x140000ebu32, 0x140000eau32, 0x140000e9u32, 0x140000e8u32, 0x140000e7u32, 0x140000e6u32, 0x140000e5u32, 0x140000e4u32, 0x140000e3u32, 0x140000e2u32, 0x140000e1u32, 0x140000e0u32, 0x140000dfu32, 0x140000deu32, 0x140000ddu32, 0x140000dcu32, 0x140000dbu32, 0x140000dau32, 0x140000d9u32, 0x140000d8u32, 0x140000d7u32, 0x140000d6u32, 0x140000d5u32, 0x140000d4u32, 0x140000d3u32, 0x140000d2u32, 0x140000d1u32, 0x140000d0u32, 0x140000cfu32, 0x140000ceu32, 0x140000cdu32, 0x140000ccu32, 0x140000cbu32, 0x140000cau32, 0x140000c9u32, 0x140000c8u32, 0x140000c7u32, 0x140000c6u32, 0x140000c5u32, 0x140000c4u32, 0x140000c3u32, 0x140000c2u32, 0x140000c1u32, 0x140000c0u32, 0x140000bfu32, 0x140000beu32, 0x140000bdu32, 0x140000bcu32, 0x140000bbu32, 0x140000bau32, 0x140000b9u32, 0x140000b8u32, 0x140000b7u32, 0x140000b6u32, 0x140000b5u32, 0x140000b4u32, 0x140000b3u32, 0x140000b2u32, 0x140000b1u32, 0x140000b0u32, 0x140000afu32, 0x140000aeu32, 0x140000adu32, 0x140000acu32, 0x140000abu32, 0x140000aau32, 0x140000a9u32, 0x140000a8u32, 0x140000a7u32, 0x140000a6u32, 0x140000a5u32, 0x140000a4u32, 0x140000a3u32, 0x140000a2u32, 0x140000a1u32, 0x140000a0u32, 0x1400009fu32, 0x1400009eu32, 0x1400009du32, 0x1400009cu32, 0x1400009bu32, 0x1400009au32, 0x14000099u32, 0x14000098u32, 0x14000097u32, 0x14000096u32, 0x14000095u32, 0x14000094u32, 0x14000093u32, 0x14000092u32, 0x14000091u32, 0x14000090u32, 0x1400008fu32, 0x1400008eu32, 0x1400008du32, 0x1400008cu32, 0x1400008bu32, 0x1400008au32, 0x14000089u32, 0x14000088u32, 0x14000087u32, 0x14000086u32, 0x14000085u32, 0x14000084u32, 0x14000083u32, 0x14000082u32, 0x14000081u32, 0x14000080u32, 0x1400007fu32, 0x1400007eu32, 0x1400007du32, 0x1400007cu32, 0x1400007bu32, 0x1400007au32, 0x14000079u32, 0x14000078u32, 0x14000077u32, 0x14000076u32, 0x14000075u32, 0x14000074u32, 0x14000073u32, 0x14000072u32, 0x14000071u32, 0x14000070u32, 0x1400006fu32, 0x1400006eu32, 0x1400006du32, 0x1400006cu32, 0x1400006bu32, 0x1400006au32, 0x14000069u32, 0x14000068u32, 0x14000067u32, 0x14000066u32, 0x14000065u32, 0x14000064u32, 0x14000063u32, 0x14000062u32, 0x14000061u32, 0x14000060u32, 0x1400005fu32, 0x1400005eu32, 0x1400005du32, 0x1400005cu32, 0x1400005bu32, 0x1400005au32, 0x14000059u32, 0x14000058u32, 0x14000057u32, 0x14000056u32, 0x14000055u32, 0x14000054u32, 0x14000053u32, 0x14000052u32, 0x14000051u32, 0x14000050u32, 0x1400004fu32, 0x1400004eu32, 0x1400004du32, 0x1400004cu32, 0x1400004bu32, 0x1400004au32, 0x14000049u32, 0x14000048u32, 0x14000047u32, 0x14000046u32, 0x14000045u32, 0x14000044u32, 0x14000043u32, 0x14000042u32, 0x14000041u32, 0x14000040u32, 0x1400003fu32, 0x1400003eu32, 0x1400003du32, 0x1400003cu32, 0x1400003bu32, 0x1400003au32, 0x14000039u32, 0x14000038u32, 0x14000037u32, 0x14000036u32, 0x14000035u32, 0x14000034u32, 0x14000033u32, 0x14000032u32, 0x14000031u32, 0x14000030u32, 0x1400002fu32, 0x1400002eu32, 0x1400002du32, 0x1400002cu32, 0x1400002bu32, 0x1400002au32, 0x14000029u32, 0x14000028u32, 0x14000027u32, 0x14000026u32, 0x14000025u32, 0x14000024u32, 0x14000023u32, 0x14000022u32, 0x14000021u32, 0x14000020u32, 0x1400001fu32, 0x1400001eu32, 0x1400001du32, 0x1400001cu32, 0x1400001bu32, 0x1400001au32, 0x14000019u32, 0x14000018u32, 0x14000017u32, 0x14000016u32, 0x14000015u32, 0x14000014u32, 0x14000013u32, 0x14000012u32, 0x14000011u32, 0x14000010u32, 0x1400000fu32, 0x1400000eu32, 0x1400000du32, 0x1400000cu32, 0x1400000bu32, 0x1400000au32, 0x14000009u32, 0x14000008u32, 0x14000007u32, 0x14000006u32, 0x14000005u32, 0x14000004u32, 0x14000003u32, 0x14000002u32, 0x14000001u32, 0xd2880217u32, 0xf2a02017u32, 0xf2c80317u32, 0xd61f02e0u32], pin_at(false), seq![Desc::ByteSwitch { j: 0, n: 1, t: 11, k: 1, bb: 24 }, Desc::Branch { j: 5, by: 1020, bb: 24, cut: 31 }, Desc::Branch { j: 6, by: 1016, bb: 24, cut: 31 }, Desc::Branch { j: 7, by: 1012, bb: 24, cut: 31 }, Desc::Branch { j: 8, by: 1008, bb: 24, cut: 31 }, Desc::Branch { j: 9, by: 1004, bb: 24, cut: 31 }, Desc::Branch { j: 10, by: 1000, bb: 24, cut: 31 }, Desc::Branch { j: 11, by: 996, bb: 24, cut: 31 }, Desc::Branch { j: 12, by: 992, bb: 24, cut: 31 }, Desc::Branch { j: 13, by: 988, bb: 24, cut: 31 }, Desc::Branch { j: 14, by: 984, bb: 24, cut: 31 }, Desc::Branch { j: 15, by: 980, bb: 24, cut: 31 }, Desc::Branch { j: 16, by: 976, bb: 24, cut: 31 }, Desc::Branch { j: 17, by: 972, bb: 24, cut: 31 }, Desc::Branch { j: 18, by: 968, bb: 24, cut: 31 }, Desc::Branch { j: 19, by: 964, bb: 24, cut: 31 }, Desc::Branch { j: 20, by: 960, bb: 24, cut: 31 }, Desc::Branch { j: 21, by: 956, bb: 24, cut: 31 }, Desc::Branch { j: 22, by: 952, bb: 24, cut: 31 }, Desc::Branch { j: 23, by: 948, bb: 24, cut: 31 }, Desc::Branch { j: 24, by: 944, bb: 24, cut: 31 }, Desc::Branch { j: 25, by: 940, bb: 24, cut: 31 }, Desc::Branch { j: 26, by: 936, bb: 24, cut: 31 }, Desc::Branch { j: 27, by: 932, bb: 24, cut: 31 }, Desc::Branch { j: 28, by: 928, bb: 24, cut: 31 }, Desc::Branch { j: 29, by: 924, bb: 24, cut: 31 }, Desc::Branch { j: 30, by: 920, bb: 24, cut: 31 }, Desc::Branch { j: 31, by: 916, bb: 24, cut: 31 }, Desc::Branch { j: 32, by: 912, bb: 24, cut: 31 }, Desc::Branch { j: 33, by: 908, bb: 24, cut: 31 }, Desc::Branch { j: 34, by: 904, bb: 24, cut: 31 }, Desc::Branch { j: 35, by: 900, bb: 24, cut: 31 }, Desc::Branch { j: 36, by: 896, bb: 24, cut: 31 }, Desc::Branch { j: 37, by: 892, bb: 24, cut: 31 }, Desc::Branch { j: 38, by: 888, bb: 24, cut: 31 }, Desc::Branch { j: 39, by: 884, bb: 24, cut: 31 }, Desc::Branch { j: 40, by: 880, bb: 24, cut: 31 }, Desc::Branch { j: 41, by: 876, bb: 24, cut: 31 }, Desc::Branch { j: 42, by: 872, bb: 24, cut: 31 }, Desc::Branch { j: 43, by: 868, bb: 24, cut: 31 }, Desc::Branch { j: 44, by: 864, bb: 24, cut: 31 }, Desc::Branch { j: 45, by: 860, bb: 24, cut: 31 }, Desc::Branch { j: 46, by: 856, bb: 24, cut: 31 }, Desc::Branch { j: 47, by: 852, bb: 24, cut: 31 }, Desc::Branch { j: 48, by: 848, bb: 24, cut: 31 }, Desc::Branch { j: 49, by: 844, bb: 24, cut: 31 }, Desc::Branch { j: 50, by: 840, bb: 24, cut: 31 }, Desc::Branch { j: 51, by: 836, bb: 24, cut: 31 }, Desc::Branch { j: 52, by: 832, bb: 24, cut: 31 }, Desc::Branch { j: 53, by: 828, bb: 24, cut: 31 }, Desc::Branch { j: 54, by: 824, bb: 24, cut: 31 }, Desc::Branch { j: 55, by: 820, bb: 24, cut: 31 }, Desc::Branch { j: 56, by: 816, bb: 24, cut: 31 }, Desc::Branch { j: 57, by: 812, bb: 24, cut: 31 }, Desc::Branch { j: 58, by: 808, bb: 24, cut: 31 }, Desc::Branch { j: 59, by: 804, bb: 24, cut: 31 }, Desc::Branch { j: 60, by: 800, bb: 24, cut: 31 }, Desc::Branch { j: 61, by: 796, bb: 24, cut: 31 }, Desc::Branch { j: 62, by: 792, bb: 24, cut: 31 }, Desc::Branch { j: 63, by: 788, bb: 24, cut: 31 }, Desc::Branch { j: 64, by: 784, bb: 24, cut: 31 }, Desc::Branch { j: 65, by: 780, bb: 24, cut: 31 }, Desc::Branch { j: 66, by: 776, bb: 24, cut: 31 }, Desc::Branch { j: 67, by: 772, bb: 24, cut: 31 }, Desc::Branch { j: 68, by: 768, bb: 24, cut: 31 }, Desc::Branch { j: 69, by: 764, bb: 24, cut: 31 }, Desc::Branch { j: 70, by: 760, bb: 24, cut: 31 }, Desc::Branch { j: 71, by: 756, bb: 24, cut: 31 }, Desc::Branch { j: 72, by: 752, bb: 24, cut: 31 }, Desc::Branch { j: 73, by: 748, bb: 24, cut: 31 }, Desc::Branch { j: 74, by: 744, bb: 24, cut: 31 }, Desc::Branch { j: 75, by: 740, bb: 24, cut: 31 }, Desc::Branch { j: 76, by: 736, bb: 24, cut: 31 }, Desc::Branch { j: 77, by: 732, bb: 24, cut: 31 }, Desc::Branch { j: 78, by: 728, bb: 24, cut: 31 }, Desc::Branch { j: 79, by: 724, bb: 24, cut: 31 }, Desc::Branch { j: 80, by: 720, bb: 24, cut: 31 }, Desc::Branch { j: 81, by: 716, bb: 24, cut: 31 }, Desc::Branch { j: 82, by: 712, bb: 24, cut: 31 }, Desc::Branch { j: 83, by: 708, bb: 24, cut: 31 }, Desc::Branch { j: 84, by: 704, bb: 24, cut: 31 }, Desc::Branch { j: 85, by: 700, bb: 24, cut: 31 }, Desc::Branch { j: 86, by: 696, bb: 24, cut: 31 }, Desc::Branch { j: 87, by: 692, bb: 24, cut: 31 }, Desc::Branch { j: 88, by: 688, bb: 24, cut: 31 }, Desc::Branch { j: 89, by: 684, bb: 24, cut: 31 }, Desc::Branch { j: 90, by: 680, bb: 24, cut: 31 }, Desc::Branch { j: 91, by: 676, bb: 24, cut: 31 }, Desc::Branch { j: 92, by: 672, bb: 24, cut: 31 }, Desc::Branch { j: 93, by: 668, bb: 24, cut: 31 }, Desc::Branch { j: 94, by: 664, bb: 24, cut: 31 }, Desc::Branch { j: 95, by: 660, bb: 24, cut: 31 }, Desc::Branch { j: 96, by: 656, bb: 24, cut: 31 }, Desc::Branch { j: 97, by: 652, bb: 24, cut: 31 }, Desc::Branch { j: 98, by: 648, bb: 24, cut: 31 }, Desc::Branch { j: 99, by: 644, bb: 24, cut: 31 }, Desc::Branch { j: 100, by: 640, bb: 24, cut: 31 }, Desc::Branch { j: 101, by: 636, bb: 24, cut: 31 }, Desc::Branch { j: 102, by: 632, bb: 24, cut: 31 }, Desc::Branch { j: 103, by: 628, bb: 24, cut: 31 }, Desc::Branch { j: 104, by: 624, bb: 24, cut: 31 }, Desc::Branch { j: 105, by: 620, bb: 24, cut: 31 }, Desc::Branch { j: 106, by: 616, bb: 24, cut: 31 }, Desc::Branch { j: 107, by: 612, bb: 24, cut: 31 }, Desc::Branch { j: 108, by: 608, bb: 24, cut: 31 }, Desc::Branch { j: 109, by: 604, bb: 24, cut: 31 }, Desc::Branch { j: 110, by: 600, bb: 24, cut: 31 }, Desc::Branch { j: 111, by: 596, bb: 24, cut: 31 }, Desc::Branch { j: 112, by: 592, bb: 24, cut: 31 }, Desc::Branch { j: 113, by: 588, bb: 24, cut: 31 }, Desc::Branch { j: 114, by: 584, bb: 24, cut: 31 }, Desc::Branch { j: 115, by: 580, bb: 24, cut: 31 }, Desc::Branch { j: 116, by: 576, bb: 24, cut: 31 }, Desc::Branch { j: 117, by: 572, bb: 24, cut: 31 }, Desc::Branch { j: 118, by: 568, bb: 24, cut: 31 }, Desc::Branch { j: 119, by: 564, bb: 24, cut: 31 }, Desc::Branch { j: 120, by: 560, bb: 24, cut: 31 }, Desc::Branch { j: 121, by: 556, bb: 24, cut: 31 }, Desc::Branch { j: 122, by: 552, bb: 24, cut: 31 }, Desc::Branch { j: 123, by: 548, bb: 24, cut: 31 }, Desc::Branch { j: 124, by: 544, bb: 24, cut: 31 }, Desc::Branch { j: 125, by: 540, bb: 24, cut: 31 }, Desc::Branch { j: 126, by: 536, bb: 24, cut: 31 }, Desc::Branch { j: 127, by: 532, bb: 24, cut: 31 }, Desc::Branch { j: 128, by: 528, bb: 24, cut: 31 }, Desc::Branch { j: 129, by: 524, bb: 24, cut: 31 }, Desc::Branch { j: 130, by: 520, bb: 24, cut: 31 }, Desc::Branch { j: 131, by: 516, bb: 24, cut: 31 }, Desc::Branch { j: 132, by: 512, bb: 24, cut: 31 }, Desc::Branch { j: 133, by: 508, bb: 24, cut: 31 }, Desc::Branch { j: 134, by: 504, bb: 24, cut: 31 }, Desc::Branch { j: 135, by: 500, bb: 24, cut: 31 }, Desc::Branch { j: 136, by: 496, bb: 24, cut: 31 }, Desc::Branch { j: 137, by: 492, bb: 24, cut: 31 }, Desc::Branch { j: 138, by: 488, bb: 24, cut: 31 }, Desc::Branch { j: 139, by: 484, bb: 24, cut: 31 }, Desc::Branch { j: 140, by: 480, bb: 24, cut: 31 }, Desc::Branch { j: 141, by: 476, bb: 24, cut: 31 }, Desc::Branch { j: 142, by: 472, bb: 24, cut: 31 }, Desc::Branch { j: 143, by: 468, bb: 24, cut: 31 }, Desc::Branch { j: 144, by: 464, bb: 24, cut: 31 }, Desc::Branch { j: 145, by: 460, bb: 24, cut: 31 }, Desc::Branch { j: 146, by: 456, bb: 24, cut: 31 }, Desc::Branch { j: 147, by: 452, bb: 24, cut: 31 }, Desc::Branch { j: 148, by: 448, bb: 24, cut: 31 }, Desc::Branch { j: 149, by: 444, bb: 24, cut: 31 }, Desc::Branch { j: 150, by: 440, bb: 24, cut: 31 }, Desc::Branch { j: 151, by: 436, bb: 24, cut: 31 }, Desc::Branch { j: 152, by: 432, bb: 24, cut: 31 }, Desc::Branch { j: 153, by: 428, bb: 24, cut: 31 }, Desc::Branch { j: 154, by: 424, bb: 24, cut: 31 }, Desc::Branch { j: 155, by: 420, bb: 24, cut: 31 }, Desc::Branch { j: 156, by: 416, bb: 24, cut: 31 }, Desc::Branch { j: 157, by: 412, bb: 24, cut: 31 }, Desc::Branch { j: 158, by: 408, bb: 24, cut: 31 }, Desc::Branch { j: 159, by: 404, bb: 24, cut: 31 }, Desc::Branch { j: 160, by: 400, bb: 24, cut: 31 }, Desc::Branch { j: 161, by: 396, bb: 24, cut: 31 }, Desc::Branch { j: 162, by: 392, bb: 24, cut: 31 }, Desc::Branch { j: 163, by: 388, bb: 24, cut: 31 }, Desc::Branch { j: 164, by: 384, bb: 24, cut: 31 }, Desc::Branch { j: 165, by: 380, bb: 24, cut: 31 }, Desc::Branch { j: 166, by: 376, bb: 24, cut: 31 }, Desc::Branch { j: 167, by: 372, bb: 24, cut: 31 }, Desc::Branch { j: 168, by: 368, bb: 24, cut: 31 }, Desc::Branch { j: 169, by: 364, bb: 24, cut: 31 }, Desc::Branch { j: 170, by: 360, bb: 24, cut: 31 }, Desc::Branch { j: 171, by: 356, bb: 24, cut: 31 }, Desc::Branch { j: 172, by: 352, bb: 24, cut: 31 }, Desc::Branch { j: 173, by: 348, bb: 24, cut: 31 }, Desc::Branch { j: 174, by: 344, bb: 24, cut: 31 }, Desc::Branch { j: 175, by: 340, bb: 24, cut: 31 }, Desc::Branch { j: 176, by: 336, bb: 24, cut: 31 }, Desc::Branch { j: 177, by: 332, bb: 24, cut: 31 }, Desc::Branch { j: 178, by: 328, bb: 24, cut: 31 }, Desc::Branch { j: 179, by: 324, bb: 24, cut: 31 }, Desc::Branch { j: 180, by: 320, bb: 24, cut: 31 }, Desc::Branch { j: 181, by: 316, bb: 24, cut: 31 }, Desc::Branch { j: 182, by: 312, bb: 24, cut: 31 }, Desc::Branch { j: 183, by: 308, bb: 24, cut: 31 }, Desc::Branch { j: 184, by: 304, bb: 24, cut: 31 }, Desc::Branch { j: 185, by: 300, bb: 24, cut: 31 }, Desc::Branch { j: 186, by: 296, bb: 24, cut: 31 }, Desc::Branch { j: 187, by: 292, bb: 24, cut: 31 }, Desc::Branch { j: 188, by: 288, bb: 24, cut: 31 }, Desc::Branch { j: 189, by: 284, bb: 24, cut: 31 }, Desc::Branch { j: 190, by: 280, bb: 24, cut: 31 }, Desc::Branch { j: 191, by: 276, bb: 24, cut: 31 }, Desc::Branch { j: 192, by: 272, bb: 24, cut: 31 }, Desc::Branch { j: 193, by: 268, bb: 24, cut: 31 }, Desc::Branch { j: 194, by: 264, bb: 24, cut: 31 }, Desc::Branch { j: 195, by: 260, bb: 24, cut: 31 }, Desc::Branch { j: 196, by: 256, bb: 24, cut: 31 }, Desc::Branch { j: 197, by: 252, bb: 24, cut: 31 }, Desc::Branch { j: 198, by: 248, bb: 24, cut: 31 }, Desc::Branch { j: 199, by: 244, bb: 24, cut: 31 }, Desc::Branch { j: 200, by: 240, bb: 24, cut: 31 }, Desc::Branch { j: 201, by: 236, bb: 24, cut: 31 }, Desc::Branch { j: 202, by: 232, bb: 24, cut: 31 }, Desc::Branch { j: 203, by: 228, bb: 24, cut: 31 }, Desc::Branch { j: 204, by: 224, bb: 24, cut: 31 }, Desc::Branch { j: 205, by: 220, bb: 24, cut: 31 }, Desc::Branch { j: 206, by: 216, bb: 24, cut: 31 }, Desc::Branch { j: 207, by: 212, bb: 24, cut: 31 }, Desc::Branch { j: 208, by: 208, bb: 24, cut: 31 }, Desc::Branch { j: 209, by: 204, bb: 24, cut: 31 }, Desc::Branch { j: 210, by: 200, bb: 24, cut: 31 }, Desc::Branch { j: 211, by: 196, bb: 24, cut: 31 }, Desc::Branch { j: 212, by: 192, bb: 24, cut: 31 }, Desc::Branch { j: 213, by: 188, bb: 24, cut: 31 }, Desc::Branch { j: 214, by: 184, bb: 24, cut: 31 }, Desc::Branch { j: 215, by: 180, bb: 24, cut: 31 }, Desc::Branch { j: 216, by: 176, bb: 24, cut: 31 }, Desc::Branch { j: 217, by: 172, bb: 24, cut: 31 }, Desc::Branch { j: 218, by: 168, bb: 24, cut: 31 }, Desc::Branch { j: 219, by: 164, bb: 24, cut: 31 }, Desc::Branch { j: 220, by: 160, bb: 24, cut: 31 }, Desc::Branch { j: 221, by: 156, bb: 24, cut: 31 }, Desc::Branch { j: 222, by: 152, bb: 24, cut: 31 }, Desc::Branch { j: 223, by: 148, bb: 24, cut: 31 }, Desc::Branch { j: 224, by: 144, bb: 24, cut: 31 }, Desc::Branch { j: 225, by: 140, bb: 24, cut: 31 }, Desc::Branch { j: 226, by: 136, bb: 24, cut: 31 }, Desc::Branch { j: 227, by: 132, bb: 24, cut: 31 }, Desc::Branch { j: 228, by: 128, bb: 24, cut: 31 }, Desc::Branch { j: 229, by: 124, bb: 24, cut: 31 }, Desc::Branch { j: 230, by: 120, bb: 24, cut: 31 }, Desc::Branch { j: 231, by: 116, bb: 24, cut: 31 }, Desc::Branch { j: 232, by: 112, bb: 24, cut: 31 }, Desc::Branch { j: 233, by: 108, bb: 24, cut: 31 }, Desc::Branch { j: 234, by: 104, bb: 24, cut: 31 }, Desc::Branch { j: 235, by: 100, bb: 24, cut: 31 }, Desc::Branch { j: 236, by: 96, bb: 24, cut: 31 }, Desc::Branch { j: 237, by: 92, bb: 24, cut: 31 }, Desc::Branch { j: 238, by: 88, bb: 24, cut: 31 }, Desc::Branch { j: 239, by: 84, bb: 24, cut: 31 }, Desc::Branch { j: 240, by: 80, bb: 24, cut: 31 }, Desc::Branch { j: 241, by: 76, bb: 24, cut: 31 }, Desc::Branch { j: 242, by: 72, bb: 24, cut: 31 }, Desc::Branch { j: 243, by: 68, bb: 24, cut: 31 }, Desc::Branch { j: 244, by: 64, bb: 24, cut: 31 }, Desc::Branch { j: 245, by: 60, bb: 24, cut: 31 }, Desc::Branch { j: 246, by: 56, bb: 24, cut: 31 }, Desc::Branch { j: 247, by: 52, bb: 24, cut: 31 }, Desc::Branch { j: 248, by: 48, bb: 24, cut: 31 }, Desc::Branch { j: 249, by: 44, bb: 24, cut: 31 }, Desc::Branch { j: 250, by: 40, bb: 24, cut: 31 }, Desc::Branch { j: 251, by: 36, bb: 24, cut: 31 }, Desc::Branch { j: 252, by: 32, bb: 24, cut: 31 }, Desc::Branch { j: 253, by: 28, bb: 24, cut: 31 }, Desc::Branch { j: 254, by: 24, bb: 24, cut: 31 }, Desc::Branch { j: 255, by: 20, bb: 24, cut: 31 }, Desc::Branch { j: 256, by: 16, bb: 24, cut: 31 }, Desc::Branch { j: 257, by: 12, bb: 24, cut: 31 }, Desc::Branch { j: 258, by: 8, bb: 24, cut: 31 }, Desc::Branch { j: 259, by: 4, bb: 24, cut: 31 }, Desc::Exit { j: 260, guest: 0x401000 }]) && ranked(seq![Desc::ByteSwitch { j: 0, n: 1, t: 11, k: 1, bb: 24 }, Desc::Branch { j: 5, by: 1020, bb: 24, cut: 31 }, Desc::Branch { j: 6, by: 1016, bb: 24, cut: 31 }, Desc::Branch { j: 7, by: 1012, bb: 24, cut: 31 }, Desc::Branch { j: 8, by: 1008, bb: 24, cut: 31 }, Desc::Branch { j: 9, by: 1004, bb: 24, cut: 31 }, Desc::Branch { j: 10, by: 1000, bb: 24, cut: 31 }, Desc::Branch { j: 11, by: 996, bb: 24, cut: 31 }, Desc::Branch { j: 12, by: 992, bb: 24, cut: 31 }, Desc::Branch { j: 13, by: 988, bb: 24, cut: 31 }, Desc::Branch { j: 14, by: 984, bb: 24, cut: 31 }, Desc::Branch { j: 15, by: 980, bb: 24, cut: 31 }, Desc::Branch { j: 16, by: 976, bb: 24, cut: 31 }, Desc::Branch { j: 17, by: 972, bb: 24, cut: 31 }, Desc::Branch { j: 18, by: 968, bb: 24, cut: 31 }, Desc::Branch { j: 19, by: 964, bb: 24, cut: 31 }, Desc::Branch { j: 20, by: 960, bb: 24, cut: 31 }, Desc::Branch { j: 21, by: 956, bb: 24, cut: 31 }, Desc::Branch { j: 22, by: 952, bb: 24, cut: 31 }, Desc::Branch { j: 23, by: 948, bb: 24, cut: 31 }, Desc::Branch { j: 24, by: 944, bb: 24, cut: 31 }, Desc::Branch { j: 25, by: 940, bb: 24, cut: 31 }, Desc::Branch { j: 26, by: 936, bb: 24, cut: 31 }, Desc::Branch { j: 27, by: 932, bb: 24, cut: 31 }, Desc::Branch { j: 28, by: 928, bb: 24, cut: 31 }, Desc::Branch { j: 29, by: 924, bb: 24, cut: 31 }, Desc::Branch { j: 30, by: 920, bb: 24, cut: 31 }, Desc::Branch { j: 31, by: 916, bb: 24, cut: 31 }, Desc::Branch { j: 32, by: 912, bb: 24, cut: 31 }, Desc::Branch { j: 33, by: 908, bb: 24, cut: 31 }, Desc::Branch { j: 34, by: 904, bb: 24, cut: 31 }, Desc::Branch { j: 35, by: 900, bb: 24, cut: 31 }, Desc::Branch { j: 36, by: 896, bb: 24, cut: 31 }, Desc::Branch { j: 37, by: 892, bb: 24, cut: 31 }, Desc::Branch { j: 38, by: 888, bb: 24, cut: 31 }, Desc::Branch { j: 39, by: 884, bb: 24, cut: 31 }, Desc::Branch { j: 40, by: 880, bb: 24, cut: 31 }, Desc::Branch { j: 41, by: 876, bb: 24, cut: 31 }, Desc::Branch { j: 42, by: 872, bb: 24, cut: 31 }, Desc::Branch { j: 43, by: 868, bb: 24, cut: 31 }, Desc::Branch { j: 44, by: 864, bb: 24, cut: 31 }, Desc::Branch { j: 45, by: 860, bb: 24, cut: 31 }, Desc::Branch { j: 46, by: 856, bb: 24, cut: 31 }, Desc::Branch { j: 47, by: 852, bb: 24, cut: 31 }, Desc::Branch { j: 48, by: 848, bb: 24, cut: 31 }, Desc::Branch { j: 49, by: 844, bb: 24, cut: 31 }, Desc::Branch { j: 50, by: 840, bb: 24, cut: 31 }, Desc::Branch { j: 51, by: 836, bb: 24, cut: 31 }, Desc::Branch { j: 52, by: 832, bb: 24, cut: 31 }, Desc::Branch { j: 53, by: 828, bb: 24, cut: 31 }, Desc::Branch { j: 54, by: 824, bb: 24, cut: 31 }, Desc::Branch { j: 55, by: 820, bb: 24, cut: 31 }, Desc::Branch { j: 56, by: 816, bb: 24, cut: 31 }, Desc::Branch { j: 57, by: 812, bb: 24, cut: 31 }, Desc::Branch { j: 58, by: 808, bb: 24, cut: 31 }, Desc::Branch { j: 59, by: 804, bb: 24, cut: 31 }, Desc::Branch { j: 60, by: 800, bb: 24, cut: 31 }, Desc::Branch { j: 61, by: 796, bb: 24, cut: 31 }, Desc::Branch { j: 62, by: 792, bb: 24, cut: 31 }, Desc::Branch { j: 63, by: 788, bb: 24, cut: 31 }, Desc::Branch { j: 64, by: 784, bb: 24, cut: 31 }, Desc::Branch { j: 65, by: 780, bb: 24, cut: 31 }, Desc::Branch { j: 66, by: 776, bb: 24, cut: 31 }, Desc::Branch { j: 67, by: 772, bb: 24, cut: 31 }, Desc::Branch { j: 68, by: 768, bb: 24, cut: 31 }, Desc::Branch { j: 69, by: 764, bb: 24, cut: 31 }, Desc::Branch { j: 70, by: 760, bb: 24, cut: 31 }, Desc::Branch { j: 71, by: 756, bb: 24, cut: 31 }, Desc::Branch { j: 72, by: 752, bb: 24, cut: 31 }, Desc::Branch { j: 73, by: 748, bb: 24, cut: 31 }, Desc::Branch { j: 74, by: 744, bb: 24, cut: 31 }, Desc::Branch { j: 75, by: 740, bb: 24, cut: 31 }, Desc::Branch { j: 76, by: 736, bb: 24, cut: 31 }, Desc::Branch { j: 77, by: 732, bb: 24, cut: 31 }, Desc::Branch { j: 78, by: 728, bb: 24, cut: 31 }, Desc::Branch { j: 79, by: 724, bb: 24, cut: 31 }, Desc::Branch { j: 80, by: 720, bb: 24, cut: 31 }, Desc::Branch { j: 81, by: 716, bb: 24, cut: 31 }, Desc::Branch { j: 82, by: 712, bb: 24, cut: 31 }, Desc::Branch { j: 83, by: 708, bb: 24, cut: 31 }, Desc::Branch { j: 84, by: 704, bb: 24, cut: 31 }, Desc::Branch { j: 85, by: 700, bb: 24, cut: 31 }, Desc::Branch { j: 86, by: 696, bb: 24, cut: 31 }, Desc::Branch { j: 87, by: 692, bb: 24, cut: 31 }, Desc::Branch { j: 88, by: 688, bb: 24, cut: 31 }, Desc::Branch { j: 89, by: 684, bb: 24, cut: 31 }, Desc::Branch { j: 90, by: 680, bb: 24, cut: 31 }, Desc::Branch { j: 91, by: 676, bb: 24, cut: 31 }, Desc::Branch { j: 92, by: 672, bb: 24, cut: 31 }, Desc::Branch { j: 93, by: 668, bb: 24, cut: 31 }, Desc::Branch { j: 94, by: 664, bb: 24, cut: 31 }, Desc::Branch { j: 95, by: 660, bb: 24, cut: 31 }, Desc::Branch { j: 96, by: 656, bb: 24, cut: 31 }, Desc::Branch { j: 97, by: 652, bb: 24, cut: 31 }, Desc::Branch { j: 98, by: 648, bb: 24, cut: 31 }, Desc::Branch { j: 99, by: 644, bb: 24, cut: 31 }, Desc::Branch { j: 100, by: 640, bb: 24, cut: 31 }, Desc::Branch { j: 101, by: 636, bb: 24, cut: 31 }, Desc::Branch { j: 102, by: 632, bb: 24, cut: 31 }, Desc::Branch { j: 103, by: 628, bb: 24, cut: 31 }, Desc::Branch { j: 104, by: 624, bb: 24, cut: 31 }, Desc::Branch { j: 105, by: 620, bb: 24, cut: 31 }, Desc::Branch { j: 106, by: 616, bb: 24, cut: 31 }, Desc::Branch { j: 107, by: 612, bb: 24, cut: 31 }, Desc::Branch { j: 108, by: 608, bb: 24, cut: 31 }, Desc::Branch { j: 109, by: 604, bb: 24, cut: 31 }, Desc::Branch { j: 110, by: 600, bb: 24, cut: 31 }, Desc::Branch { j: 111, by: 596, bb: 24, cut: 31 }, Desc::Branch { j: 112, by: 592, bb: 24, cut: 31 }, Desc::Branch { j: 113, by: 588, bb: 24, cut: 31 }, Desc::Branch { j: 114, by: 584, bb: 24, cut: 31 }, Desc::Branch { j: 115, by: 580, bb: 24, cut: 31 }, Desc::Branch { j: 116, by: 576, bb: 24, cut: 31 }, Desc::Branch { j: 117, by: 572, bb: 24, cut: 31 }, Desc::Branch { j: 118, by: 568, bb: 24, cut: 31 }, Desc::Branch { j: 119, by: 564, bb: 24, cut: 31 }, Desc::Branch { j: 120, by: 560, bb: 24, cut: 31 }, Desc::Branch { j: 121, by: 556, bb: 24, cut: 31 }, Desc::Branch { j: 122, by: 552, bb: 24, cut: 31 }, Desc::Branch { j: 123, by: 548, bb: 24, cut: 31 }, Desc::Branch { j: 124, by: 544, bb: 24, cut: 31 }, Desc::Branch { j: 125, by: 540, bb: 24, cut: 31 }, Desc::Branch { j: 126, by: 536, bb: 24, cut: 31 }, Desc::Branch { j: 127, by: 532, bb: 24, cut: 31 }, Desc::Branch { j: 128, by: 528, bb: 24, cut: 31 }, Desc::Branch { j: 129, by: 524, bb: 24, cut: 31 }, Desc::Branch { j: 130, by: 520, bb: 24, cut: 31 }, Desc::Branch { j: 131, by: 516, bb: 24, cut: 31 }, Desc::Branch { j: 132, by: 512, bb: 24, cut: 31 }, Desc::Branch { j: 133, by: 508, bb: 24, cut: 31 }, Desc::Branch { j: 134, by: 504, bb: 24, cut: 31 }, Desc::Branch { j: 135, by: 500, bb: 24, cut: 31 }, Desc::Branch { j: 136, by: 496, bb: 24, cut: 31 }, Desc::Branch { j: 137, by: 492, bb: 24, cut: 31 }, Desc::Branch { j: 138, by: 488, bb: 24, cut: 31 }, Desc::Branch { j: 139, by: 484, bb: 24, cut: 31 }, Desc::Branch { j: 140, by: 480, bb: 24, cut: 31 }, Desc::Branch { j: 141, by: 476, bb: 24, cut: 31 }, Desc::Branch { j: 142, by: 472, bb: 24, cut: 31 }, Desc::Branch { j: 143, by: 468, bb: 24, cut: 31 }, Desc::Branch { j: 144, by: 464, bb: 24, cut: 31 }, Desc::Branch { j: 145, by: 460, bb: 24, cut: 31 }, Desc::Branch { j: 146, by: 456, bb: 24, cut: 31 }, Desc::Branch { j: 147, by: 452, bb: 24, cut: 31 }, Desc::Branch { j: 148, by: 448, bb: 24, cut: 31 }, Desc::Branch { j: 149, by: 444, bb: 24, cut: 31 }, Desc::Branch { j: 150, by: 440, bb: 24, cut: 31 }, Desc::Branch { j: 151, by: 436, bb: 24, cut: 31 }, Desc::Branch { j: 152, by: 432, bb: 24, cut: 31 }, Desc::Branch { j: 153, by: 428, bb: 24, cut: 31 }, Desc::Branch { j: 154, by: 424, bb: 24, cut: 31 }, Desc::Branch { j: 155, by: 420, bb: 24, cut: 31 }, Desc::Branch { j: 156, by: 416, bb: 24, cut: 31 }, Desc::Branch { j: 157, by: 412, bb: 24, cut: 31 }, Desc::Branch { j: 158, by: 408, bb: 24, cut: 31 }, Desc::Branch { j: 159, by: 404, bb: 24, cut: 31 }, Desc::Branch { j: 160, by: 400, bb: 24, cut: 31 }, Desc::Branch { j: 161, by: 396, bb: 24, cut: 31 }, Desc::Branch { j: 162, by: 392, bb: 24, cut: 31 }, Desc::Branch { j: 163, by: 388, bb: 24, cut: 31 }, Desc::Branch { j: 164, by: 384, bb: 24, cut: 31 }, Desc::Branch { j: 165, by: 380, bb: 24, cut: 31 }, Desc::Branch { j: 166, by: 376, bb: 24, cut: 31 }, Desc::Branch { j: 167, by: 372, bb: 24, cut: 31 }, Desc::Branch { j: 168, by: 368, bb: 24, cut: 31 }, Desc::Branch { j: 169, by: 364, bb: 24, cut: 31 }, Desc::Branch { j: 170, by: 360, bb: 24, cut: 31 }, Desc::Branch { j: 171, by: 356, bb: 24, cut: 31 }, Desc::Branch { j: 172, by: 352, bb: 24, cut: 31 }, Desc::Branch { j: 173, by: 348, bb: 24, cut: 31 }, Desc::Branch { j: 174, by: 344, bb: 24, cut: 31 }, Desc::Branch { j: 175, by: 340, bb: 24, cut: 31 }, Desc::Branch { j: 176, by: 336, bb: 24, cut: 31 }, Desc::Branch { j: 177, by: 332, bb: 24, cut: 31 }, Desc::Branch { j: 178, by: 328, bb: 24, cut: 31 }, Desc::Branch { j: 179, by: 324, bb: 24, cut: 31 }, Desc::Branch { j: 180, by: 320, bb: 24, cut: 31 }, Desc::Branch { j: 181, by: 316, bb: 24, cut: 31 }, Desc::Branch { j: 182, by: 312, bb: 24, cut: 31 }, Desc::Branch { j: 183, by: 308, bb: 24, cut: 31 }, Desc::Branch { j: 184, by: 304, bb: 24, cut: 31 }, Desc::Branch { j: 185, by: 300, bb: 24, cut: 31 }, Desc::Branch { j: 186, by: 296, bb: 24, cut: 31 }, Desc::Branch { j: 187, by: 292, bb: 24, cut: 31 }, Desc::Branch { j: 188, by: 288, bb: 24, cut: 31 }, Desc::Branch { j: 189, by: 284, bb: 24, cut: 31 }, Desc::Branch { j: 190, by: 280, bb: 24, cut: 31 }, Desc::Branch { j: 191, by: 276, bb: 24, cut: 31 }, Desc::Branch { j: 192, by: 272, bb: 24, cut: 31 }, Desc::Branch { j: 193, by: 268, bb: 24, cut: 31 }, Desc::Branch { j: 194, by: 264, bb: 24, cut: 31 }, Desc::Branch { j: 195, by: 260, bb: 24, cut: 31 }, Desc::Branch { j: 196, by: 256, bb: 24, cut: 31 }, Desc::Branch { j: 197, by: 252, bb: 24, cut: 31 }, Desc::Branch { j: 198, by: 248, bb: 24, cut: 31 }, Desc::Branch { j: 199, by: 244, bb: 24, cut: 31 }, Desc::Branch { j: 200, by: 240, bb: 24, cut: 31 }, Desc::Branch { j: 201, by: 236, bb: 24, cut: 31 }, Desc::Branch { j: 202, by: 232, bb: 24, cut: 31 }, Desc::Branch { j: 203, by: 228, bb: 24, cut: 31 }, Desc::Branch { j: 204, by: 224, bb: 24, cut: 31 }, Desc::Branch { j: 205, by: 220, bb: 24, cut: 31 }, Desc::Branch { j: 206, by: 216, bb: 24, cut: 31 }, Desc::Branch { j: 207, by: 212, bb: 24, cut: 31 }, Desc::Branch { j: 208, by: 208, bb: 24, cut: 31 }, Desc::Branch { j: 209, by: 204, bb: 24, cut: 31 }, Desc::Branch { j: 210, by: 200, bb: 24, cut: 31 }, Desc::Branch { j: 211, by: 196, bb: 24, cut: 31 }, Desc::Branch { j: 212, by: 192, bb: 24, cut: 31 }, Desc::Branch { j: 213, by: 188, bb: 24, cut: 31 }, Desc::Branch { j: 214, by: 184, bb: 24, cut: 31 }, Desc::Branch { j: 215, by: 180, bb: 24, cut: 31 }, Desc::Branch { j: 216, by: 176, bb: 24, cut: 31 }, Desc::Branch { j: 217, by: 172, bb: 24, cut: 31 }, Desc::Branch { j: 218, by: 168, bb: 24, cut: 31 }, Desc::Branch { j: 219, by: 164, bb: 24, cut: 31 }, Desc::Branch { j: 220, by: 160, bb: 24, cut: 31 }, Desc::Branch { j: 221, by: 156, bb: 24, cut: 31 }, Desc::Branch { j: 222, by: 152, bb: 24, cut: 31 }, Desc::Branch { j: 223, by: 148, bb: 24, cut: 31 }, Desc::Branch { j: 224, by: 144, bb: 24, cut: 31 }, Desc::Branch { j: 225, by: 140, bb: 24, cut: 31 }, Desc::Branch { j: 226, by: 136, bb: 24, cut: 31 }, Desc::Branch { j: 227, by: 132, bb: 24, cut: 31 }, Desc::Branch { j: 228, by: 128, bb: 24, cut: 31 }, Desc::Branch { j: 229, by: 124, bb: 24, cut: 31 }, Desc::Branch { j: 230, by: 120, bb: 24, cut: 31 }, Desc::Branch { j: 231, by: 116, bb: 24, cut: 31 }, Desc::Branch { j: 232, by: 112, bb: 24, cut: 31 }, Desc::Branch { j: 233, by: 108, bb: 24, cut: 31 }, Desc::Branch { j: 234, by: 104, bb: 24, cut: 31 }, Desc::Branch { j: 235, by: 100, bb: 24, cut: 31 }, Desc::Branch { j: 236, by: 96, bb: 24, cut: 31 }, Desc::Branch { j: 237, by: 92, bb: 24, cut: 31 }, Desc::Branch { j: 238, by: 88, bb: 24, cut: 31 }, Desc::Branch { j: 239, by: 84, bb: 24, cut: 31 }, Desc::Branch { j: 240, by: 80, bb: 24, cut: 31 }, Desc::Branch { j: 241, by: 76, bb: 24, cut: 31 }, Desc::Branch { j: 242, by: 72, bb: 24, cut: 31 }, Desc::Branch { j: 243, by: 68, bb: 24, cut: 31 }, Desc::Branch { j: 244, by: 64, bb: 24, cut: 31 }, Desc::Branch { j: 245, by: 60, bb: 24, cut: 31 }, Desc::Branch { j: 246, by: 56, bb: 24, cut: 31 }, Desc::Branch { j: 247, by: 52, bb: 24, cut: 31 }, Desc::Branch { j: 248, by: 48, bb: 24, cut: 31 }, Desc::Branch { j: 249, by: 44, bb: 24, cut: 31 }, Desc::Branch { j: 250, by: 40, bb: 24, cut: 31 }, Desc::Branch { j: 251, by: 36, bb: 24, cut: 31 }, Desc::Branch { j: 252, by: 32, bb: 24, cut: 31 }, Desc::Branch { j: 253, by: 28, bb: 24, cut: 31 }, Desc::Branch { j: 254, by: 24, bb: 24, cut: 31 }, Desc::Branch { j: 255, by: 20, bb: 24, cut: 31 }, Desc::Branch { j: 256, by: 16, bb: 24, cut: 31 }, Desc::Branch { j: 257, by: 12, bb: 24, cut: 31 }, Desc::Branch { j: 258, by: 8, bb: 24, cut: 31 }, Desc::Branch { j: 259, by: 4, bb: 24, cut: 31 }, Desc::Exit { j: 260, guest: 0x401000 }], seq![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263], 264)) by (compute); }

} // verus!
