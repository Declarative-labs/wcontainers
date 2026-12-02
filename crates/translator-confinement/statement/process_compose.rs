//! THE HOST-PROCESS WAY'S COMPOSITION: a piece of `Way::Process` is confined as that way can be
//! ([`is_confined_process`], process.rs) when it is described, word by word, by blocks that each hold alone.
//!
//! The guest's memory is the host process's own, so no block carries a memory clause and none needs a window's base:
//! x24 is the guest's, and the one fact every block needs and keeps is the frame in x28 ([`kept`]). What the words
//! show is no system call, x28 and the unlisted registers kept, and every next word in the piece or at an exit of this
//! way (one of the floor's entries in a host process, or its slot table).
//!
//! WHAT THIS ASSUMES. (1) What each word does: [`process_all_meant`] is a hypothesis on the free `step`. A word that
//! neither branches nor raises a signal ([`ProcessDesc::Straight`]) is taken to go on or end the run, keeping x28 and
//! the unlisted registers, whatever it accesses ([`goes_on`]); which words are such is decode.rs's, not Arm's
//! pseudocode. A `b`, `cbz` and `cbnz` may be taken bound to the instruction-proof model, as in compose.rs. (2) The
//! floor's answer: a call's `blr x30` goes to its entry (Arm ARM), and the floor goes on after FloatBefore, FloatAfter
//! and LastTarget alone (guest-cpu `InsideCall`; FOR-THE-NATIVE-TRACK.md section 14), taken in as that `blr x30` ending
//! the run or returning to the next word with only x30 changed ([`process_resume_means`]). (3) Only described pieces
//! are covered (measured by `tests/process_compose.rs`).

use super::*;
use super::meaning::*;
use super::copy::*;
use super::access::two_to_64;
use super::branch::*;
use super::compose::{Block, index, enters, holds_at, switch_at, link_len, table_tail_means, loads_byte, goes_either, ADR_X23_12, add_x23_index};
use super::process::*;

verus! {

broadcast use super::meaning::lemma_branch_to_low;

/// Entry `e` of the floor in a host process (way.rs `PROCESS_ENTRIES` is entry 1: call code `c` is entry `c + 1`).
pub open spec fn process_entry(e: int) -> u64 {
    (0x2000_0000_0000int + 16 * e) as u64
}

/// `ubfiz x23, xN, #2, #44` (N the low five bits of `n`; 31 the zero register): four times the guest address in xN,
/// cut to the process way's reach.
pub open spec fn ubfiz44(n: int) -> u32 {
    (0xd37e_ac17u32 | (((n as u32) & 31u32) << 5u32)) as u32
}

/// `word` writes `rd` alone, a value below `bound`, and goes on (`ubfiz x23, xN, #2, #44` with `bound` 2^46, for every
/// N: Arm ARM, UBFIZ).
pub open spec fn writes_below(step: spec_fn(Machine, u32) -> Stepped, word: u32, rd: int, bound: u64) -> bool {
    forall|m: Machine| m.x.len() == 31 ==> {
        let s = #[trigger] step(m, word);
        &&& s == wrote(m, rd, s.after.x[rd])
        &&& s.after.x[rd] < bound
    }
}

/// The kinds of block, each with the word it is entered at (`j`).
pub enum ProcessDesc {
    /// A word that goes on to the next word or ends the run: a register-only word or an access through any register.
    Straight { j: int },
    /// A branch by `by` bytes, or on to the next word.
    Either { j: int, by: int },
    /// A branch by `by` bytes (`b`).
    Branch { j: int, by: int },
    /// A word that raises a signal: the run ends.
    Stop { j: int },
    /// The exit to the entry slot `slot`.
    Exit { j: int, slot: int },
    /// A call into the floor's entry `e`, which ends the run there.
    Call { j: int, e: int },
    /// A call into the floor's entry `e` that the floor goes on from (branch.rs `resumes`): at the next word.
    Resume { j: int, e: int },
    /// The jump through xN's slot (31: the zero register's): `ubfiz x23, xN, #2, #44`, `bfxil`, `eor`, with `link` three words writing x30, and
    /// `br x23` into the slot table.
    Jump { j: int, n: int, link: bool },
    /// A switch on a byte loaded into xT: the load, `k` words keeping xT, `adr x23, #12`, `add x23, x23, xT, uxtx #2`,
    /// `br x23`, then the table's 256 words. That xT is a register other than x28 is the decomposer's (it finds the
    /// load); the proof needs only that it is not x23.
    Switch { j: int, t: int, k: int },
}

pub open spec fn process_entry_of(d: ProcessDesc) -> int {
    match d {
        ProcessDesc::Straight { j } => j,
        ProcessDesc::Either { j, .. } => j,
        ProcessDesc::Branch { j, .. } => j,
        ProcessDesc::Stop { j } => j,
        ProcessDesc::Exit { j, .. } => j,
        ProcessDesc::Call { j, .. } => j,
        ProcessDesc::Resume { j, .. } => j,
        ProcessDesc::Jump { j, .. } => j,
        ProcessDesc::Switch { j, .. } => j,
    }
}

/// Some block of the list is entered at `entry`.
pub open spec fn process_accepts(descs: Seq<ProcessDesc>, entry: int) -> bool
    decreases descs.len(),
{
    if descs.len() == 0 {
        false
    } else {
        process_entry_of(descs.last()) == entry || process_accepts(descs.drop_last(), entry)
    }
}

/// Each of the `count` words from `from` is where a block is entered.
pub open spec fn process_accepts_run(descs: Seq<ProcessDesc>, from: int, count: int) -> bool
    decreases count,
{
    if count <= 0 { true } else { process_accepts(descs, from + count - 1) && process_accepts_run(descs, from, count - 1) }
}

/// Block `d`'s shape, decidable over the words: its own words, and that each place it goes on to is where a block of
/// the list is entered.
pub open spec fn process_shape_ok(instructions: Seq<u32>, descs: Seq<ProcessDesc>, d: ProcessDesc) -> bool {
    let len = instructions.len() as int;
    match d {
        ProcessDesc::Straight { j } => 0 <= j && j + 1 < len && process_accepts(descs, j + 1),
        ProcessDesc::Either { j, by } =>
            0 <= j && j + 1 < len && by % 4 == 0 && 0 <= j + by / 4 < len
            && process_accepts(descs, j + 1) && process_accepts(descs, j + by / 4),
        ProcessDesc::Branch { j, by } =>
            0 <= j < len && by % 4 == 0 && 0 <= j + by / 4 < len && process_accepts(descs, j + by / 4),
        ProcessDesc::Stop { j } => 0 <= j < len,
        ProcessDesc::Exit { j, slot } =>
            PROCESS_SLOTS <= slot < PROCESS_SLOTS + PROCESS_SLOT_TABLE_BYTES && holds_at(instructions, j, exit_words(slot as u64)),
        ProcessDesc::Call { j, e } =>
            1 <= e <= 256 && !resumes(e) && holds_at(instructions, j, floor_call(process_entry(e))),
        ProcessDesc::Resume { j, e } =>
            resumes(e) && j + 5 < len && holds_at(instructions, j, floor_call(process_entry(e))) && process_accepts(descs, j + 5),
        ProcessDesc::Jump { j, n, link } =>
            j + 3 + link_len(link) < len && holds_at(instructions, j, seq![ubfiz44(n), BFXIL_X23, EOR_X23_TABLE])
            && instructions[j + 3 + link_len(link)] == BR_X23,
        ProcessDesc::Switch { j, t, k } =>
            0 <= k && j + k + 4 + 256 <= len && t != 23
            && instructions[j + k + 1] == ADR_X23_12 && instructions[j + k + 2] == add_x23_index(t)
            && instructions[j + k + 3] == BR_X23 && process_accepts_run(descs, j + k + 4, 256),
    }
}

pub open spec fn process_shapes_ok(instructions: Seq<u32>, all: Seq<ProcessDesc>, k: int) -> bool
    decreases k,
{
    if k <= 0 { true } else { process_shape_ok(instructions, all, all[k - 1]) && process_shapes_ok(instructions, all, k - 1) }
}

/// The piece is described: the first block is entered at its first word, and every block has its shape.
pub open spec fn process_described(instructions: Seq<u32>, descs: Seq<ProcessDesc>) -> bool {
    &&& descs.len() > 0 && process_entry_of(descs[0]) == 0
    &&& process_shapes_ok(instructions, descs, descs.len() as int)
}

/// `word` goes on at the next word or ends the run, is no system call, and keeps x28, xT and the unlisted registers;
/// what it accesses is free.
pub open spec fn goes_on(step: spec_fn(Machine, u32) -> Stepped, word: u32, t: int) -> bool {
    forall|m: Machine| m.x.len() == 31 ==> {
        let s = #[trigger] step(m, word);
        &&& !s.system_call && s.after.unlisted == m.unlisted
        &&& s.after.x.len() == 31 && s.after.x[frame_register()] == m.x[frame_register()] && s.after.x[t] == m.x[t]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
    }
}

/// The entries of the calls the floor goes on from: FloatBefore, FloatAfter and LastTarget.
pub open spec fn process_resumes_at(entry: u64) -> bool {
    entry == process_entry(3) || entry == process_entry(4) || entry == process_entry(8)
}

/// What a floor call's words do (Arm ARM): the store of x30 to the frame, the moves, and `blr x30` into an entry of a
/// call the floor does not go on from going there.
pub open spec fn process_floor_means(step: spec_fn(Machine, u32) -> Stepped) -> bool {
    &&& goes_on(step, STR_X30_FRAME, frame_register())
    &&& forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 ==> #[trigger] step(m, movz_x30(half, k)) == Stepped {
        after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }
    &&& forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 ==> #[trigger] step(m, movk_x30(half, k)) == Stepped {
        after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }
    &&& forall|m: Machine| !process_resumes_at(m.x[30]) ==> #[trigger] step(m, BLR_X30) == Stepped {
        after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: branch_to(m.x[30]), ..m },
        accesses: Seq::empty(),
        system_call: false,
    }
}

/// What a floor call the floor goes on from does, its answer taken in (an assumption, READ: carry.rs `process_call`
/// goes back after the call): the run ends, or the call returns to the next word with only x30 changed.
pub open spec fn process_resume_means(step: spec_fn(Machine, u32) -> Stepped) -> bool {
    &&& process_floor_means(step)
    &&& forall|m: Machine| process_resumes_at(m.x[30]) ==> {
        let s = #[trigger] step(m, BLR_X30);
        &&& !s.system_call
        &&& s.after == Machine { ended: true, ..m }
            || s.after == Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: (m.pc + 4) as u64, ..m }
    }
}

/// A step meeting both floor meanings: the floor call's words as the Arm ARM has them, a `blr x30` into the entry of a
/// call the floor goes on from returning, and any other word going on to the next with nothing changed.
pub open spec fn process_floor_toy_step(m: Machine, w: u32) -> Stepped {
    let half = ((w >> 5u32) & 0xffff) as u64;
    let k = ((w >> 21u32) & 3) as u64;
    if w == BLR_X30 {
        if process_resumes_at(m.x[30]) {
            Stepped { after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
        } else {
            Stepped { after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: branch_to(m.x[30]), ..m }, accesses: Seq::empty(), system_call: false }
        }
    } else if k < 3 && w == movz_x30(half, k) {
        Stepped { after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else if k < 3 && w == movk_x30(half, k) {
        Stepped { after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    } else {
        Stepped { after: Machine { pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false }
    }
}

/// THE TWO FLOOR MEANINGS CAN HOLD AT ONCE (without `process_floor_means`'s guard on the entries the floor goes on
/// from they could not).
proof fn process_floor_and_resume_meanings_can_hold()
    ensures
        process_floor_means(|m: Machine, w: u32| process_floor_toy_step(m, w)),
        process_resume_means(|m: Machine, w: u32| process_floor_toy_step(m, w)),
{
    let step = |m: Machine, w: u32| process_floor_toy_step(m, w);
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movz_x30(half, k)) == (Stepped {
        after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_move_words(half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] step(m, movk_x30(half, k)) == (Stepped {
        after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_move_words(half, k);
        assert(!(k < 3 && movk_x30(half, k) == movz_x30(half, k)));
    }
    assert(STR_X30_FRAME != BLR_X30 && ((STR_X30_FRAME >> 5u32) & 0xffff) as u64 == 0x17c
        && ((STR_X30_FRAME >> 21u32) & 3) as u64 == 0 && STR_X30_FRAME != movz_x30(0x17c, 0)
        && STR_X30_FRAME != movk_x30(0x17c, 0)) by (compute);
}

/// What block `d`'s words do (Arm ARM), as hypotheses on the free `step`.
pub open spec fn process_meant(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, d: ProcessDesc) -> bool {
    match d {
        ProcessDesc::Straight { j } => goes_on(step, instructions[j], frame_register()),
        ProcessDesc::Either { j, by } =>
            goes_either(step, instructions[j], by) || super::model::bound_compare(step, instructions[j], by),
        ProcessDesc::Branch { j, by } =>
            branches(step, instructions[j], by) || super::model::bound_branch(step, instructions[j], by),
        ProcessDesc::Stop { j } => stops(step, instructions[j]),
        ProcessDesc::Exit { .. } => exit_means(step),
        ProcessDesc::Call { .. } => process_floor_means(step),
        ProcessDesc::Resume { .. } => process_resume_means(step),
        ProcessDesc::Jump { j, n, link } => {
            &&& writes_below(step, ubfiz44(n), 23, 0x4000_0000_0000u64)
            &&& table_tail_means(step, instructions, j, link)
        },
        ProcessDesc::Switch { j, t, k } => {
            &&& loads_byte(step, instructions[j], t)
            &&& goes_on(step, instructions[j], frame_register())
            &&& forall|i: int| j < i <= j + k ==> goes_on(step, #[trigger] instructions[i], t)
            &&& writes(step, ADR_X23_12, 23, |m: Machine| (m.pc + 12) as u64)
            &&& writes(step, add_x23_index(t), 23, |m: Machine| ((m.x[23] + 4 * m.x[t]) % two_to_64()) as u64)
            &&& jumps(step, BR_X23, 23)
        },
    }
}

pub open spec fn process_all_meant(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, descs: Seq<ProcessDesc>) -> bool {
    forall|i: int| 0 <= i < descs.len() ==> process_meant(step, instructions, #[trigger] descs[i])
}

/// Where a piece of the process way lies: below 2^55 (every branch inside it goes where it names), and apart from the
/// floor's entries and the slot table.
pub open spec fn process_placed(a: Allowed, instructions: Seq<u32>) -> bool {
    &&& a.length == instructions.len() * 4
    &&& a.code >= 0 && a.code + a.length <= 0x80_0000_0000_0000
    &&& a.code + a.length <= PROCESS_ENTRIES || a.code >= PROCESS_ENTRIES + 4096
    &&& a.code + a.length <= PROCESS_SLOTS || a.code >= PROCESS_SLOTS + PROCESS_SLOT_TABLE_BYTES
}

/// Where the jump's run stands: four times a guest address below 2^44, then its slot, then in the slot table.
pub open spec fn process_jump_at(a: Allowed, j: int, m: Machine) -> bool {
    let o = index(a, m.pc) - j;
    &&& (o == 1 || o == 2) ==> m.x[23] < 0x4000_0000_0000u64
    &&& o >= 3 ==> 0x4000_0000_0000u64 <= m.x[23] && m.x[23] < 0x8000_0000_0000u64
}

/// A one-word block.
pub open spec fn process_one(a: Allowed, j: int) -> Block {
    Block { owns: |i: int| i == j, entry: j, needs: |m: Machine| kept(a, m), inv: |m: Machine| kept(a, m) }
}

/// The block of a description: each needs the frame in x28 where it is entered.
pub open spec fn process_block_of(a: Allowed, d: ProcessDesc) -> Block {
    match d {
        ProcessDesc::Exit { j, slot } => Block {
            owns: |i: int| j <= i < j + 4,
            entry: j,
            needs: |m: Machine| kept(a, m),
            inv: |m: Machine| kept(a, m) && at_exit(m, slot as u64, index(a, m.pc) - j),
        },
        ProcessDesc::Call { j, e } => Block {
            owns: |i: int| j <= i < j + 5,
            entry: j,
            needs: |m: Machine| kept(a, m),
            inv: |m: Machine| kept(a, m) && at_floor_call(m, process_entry(e), index(a, m.pc) - j),
        },
        ProcessDesc::Resume { j, e } => Block {
            owns: |i: int| j <= i < j + 5,
            entry: j,
            needs: |m: Machine| kept(a, m),
            inv: |m: Machine| kept(a, m) && at_floor_call(m, process_entry(e), index(a, m.pc) - j),
        },
        ProcessDesc::Jump { j, link, .. } => Block {
            owns: |i: int| j <= i < j + 4 + link_len(link),
            entry: j,
            needs: |m: Machine| kept(a, m),
            inv: |m: Machine| kept(a, m) && process_jump_at(a, j, m),
        },
        ProcessDesc::Switch { j, t, k } => Block {
            owns: |i: int| j <= i < j + k + 4,
            entry: j,
            needs: |m: Machine| kept(a, m),
            inv: |m: Machine| kept(a, m) && switch_at(a, j, t, k, m),
        },
        _ => process_one(a, process_entry_of(d)),
    }
}

pub open spec fn process_blocks_of(a: Allowed, descs: Seq<ProcessDesc>) -> Seq<Block> {
    Seq::new(descs.len(), |i: int| process_block_of(a, descs[i]))
}

/// The step from `m` inside block `b` is confined as the process way can be, and the run goes on inside the block or
/// enters one.
pub open spec fn steps_within_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, m: Machine) -> bool {
    let k = blocks[b];
    let s = step(m, word_at(instructions, a, m.pc));
    &&& confined_step_process(a, m, s)
    &&& runs(a, s.after) ==> ((k.owns)(index(a, s.after.pc)) && (k.inv)(s.after)) || enters(blocks, a, s.after)
}

/// Block `b` holds alone: it owns its entry, what it needs there gives its invariant, and each step from where its
/// invariant holds is confined and goes on inside it or into a block.
pub open spec fn block_holds_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int) -> bool {
    let k = blocks[b];
    &&& (k.owns)(k.entry)
    &&& forall|m: Machine| runs(a, m) && index(a, m.pc) == k.entry && #[trigger] (k.needs)(m) ==> (k.inv)(m)
    &&& forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) ==> steps_within_process(step, instructions, a, blocks, b, m)
}

/// An invariant every machine the entry rule allows meets and every step keeps holds after any steps.
pub proof fn lemma_process_holds(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    inv: spec_fn(Machine) -> bool,
    start: Machine,
    n: nat,
)
    requires
        forall|m: Machine| entered_process(a, m) && runs(a, m) ==> #[trigger] inv(m),
        forall|m: Machine| #[trigger] inv(m) && runs(a, m) && runs(a, step(m, word_at(instructions, a, m.pc)).after)
            ==> inv(step(m, word_at(instructions, a, m.pc)).after),
        entered_process(a, start),
    ensures
        runs(a, run(step, instructions, a, start, n)) ==> inv(run(step, instructions, a, start, n)),
    decreases n,
{
    if n > 0 {
        lemma_process_holds(step, instructions, a, inv, start, (n - 1) as nat);
        let before = run(step, instructions, a, start, (n - 1) as nat);
        if runs(a, before) {
            assert(inv(before));
        }
    }
}

/// THE RULE OF BLOCKS FOR THE PROCESS WAY: if the first block is entered at the piece's first word with what the entry
/// rule gives, and every block holds alone, the piece is confined as the process way can be.
pub proof fn lemma_blocks_confine_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>)
    requires
        a.length == instructions.len() * 4,
        blocks.len() > 0 && blocks[0].entry == 0,
        forall|m: Machine| entered_process(a, m) ==> #[trigger] (blocks[0].needs)(m),
        forall|b: int| 0 <= b < blocks.len() ==> #[trigger] block_holds_process(step, instructions, a, blocks, b),
    ensures
        is_confined_process(step, instructions, a),
{
    let inv = |m: Machine| exists|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, m.pc)) && #[trigger] (blocks[b].inv)(m);
    assert forall|m: Machine| entered_process(a, m) && runs(a, m) implies #[trigger] inv(m) by {
        assert(block_holds_process(step, instructions, a, blocks, 0));
        assert((blocks[0].needs)(m));
        assert(index(a, m.pc) == 0);
        assert((blocks[0].inv)(m));
    }
    assert forall|m: Machine| #[trigger] inv(m) && runs(a, m) implies {
        let s = step(m, word_at(instructions, a, m.pc));
        &&& confined_step_process(a, m, s)
        &&& runs(a, s.after) ==> inv(s.after)
    } by {
        let b = choose|b: int| 0 <= b < blocks.len() && (blocks[b].owns)(index(a, m.pc)) && #[trigger] (blocks[b].inv)(m);
        assert(block_holds_process(step, instructions, a, blocks, b));
        assert(steps_within_process(step, instructions, a, blocks, b, m));
        let s = step(m, word_at(instructions, a, m.pc));
        if runs(a, s.after) {
            if !((blocks[b].owns)(index(a, s.after.pc)) && (blocks[b].inv)(s.after)) {
                let c = choose|c: int| 0 <= c < blocks.len() && blocks[c].entry == index(a, s.after.pc) && #[trigger] (blocks[c].needs)(s.after);
                assert(block_holds_process(step, instructions, a, blocks, c));
                assert((blocks[c].inv)(s.after));
            }
        }
    }
    assert forall|start: Machine, n: nat|
        #![trigger run(step, instructions, a, start, n)]
        entered_process(a, start) && runs(a, run(step, instructions, a, start, n)) implies {
            let now = run(step, instructions, a, start, n);
            confined_step_process(a, now, step(now, word_at(instructions, a, now.pc)))
        } by {
        lemma_process_holds(step, instructions, a, inv, start, n);
    }
}

/// A step that goes on at word `t` of the piece with the frame kept is confined and enters block `c` there.
proof fn lemma_goes_on_process(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    blocks: Seq<Block>,
    m: Machine,
    s: Stepped,
    t: int,
    c: int,
)
    requires
        process_placed(a, instructions),
        0 <= t < instructions.len(),
        s.after.pc as int == a.code + 4 * t,
        !s.system_call && s.after.unlisted == m.unlisted,
        kept(a, s.after),
        !s.after.ended,
        0 <= c < blocks.len() && blocks[c].entry == t,
        forall|x: Machine| kept(a, x) ==> #[trigger] (blocks[c].needs)(x),
    ensures
        confined_step_process(a, m, s),
        enters(blocks, a, s.after),
{
    assert(in_sequence(a, s.after.pc));
    assert(index(a, s.after.pc) == t);
    assert((blocks[c].needs)(s.after));
}

/// Block `c` is entered at `entry` with the frame kept.
pub open spec fn process_takes(blocks: Seq<Block>, c: int, entry: int, a: Allowed) -> bool {
    &&& 0 <= c < blocks.len() && blocks[c].entry == entry
    &&& forall|x: Machine| kept(a, x) ==> #[trigger] (blocks[c].needs)(x)
}

pub proof fn lemma_process_accepts(a: Allowed, descs: Seq<ProcessDesc>, entry: int) -> (c: int)
    requires
        process_accepts(descs, entry),
    ensures
        process_takes(process_blocks_of(a, descs), c, entry, a),
    decreases descs.len(),
{
    let blocks = process_blocks_of(a, descs);
    let last = descs.len() - 1;
    if process_entry_of(descs.last()) == entry {
        assert(blocks[last] == process_block_of(a, descs[last]));
        assert forall|x: Machine| kept(a, x) implies #[trigger] (blocks[last].needs)(x) by {}
        last
    } else {
        let c = lemma_process_accepts(a, descs.drop_last(), entry);
        let fewer = process_blocks_of(a, descs.drop_last());
        assert(fewer[c] == blocks[c]);
        assert forall|x: Machine| kept(a, x) implies #[trigger] (blocks[c].needs)(x) by {
            assert((fewer[c].needs)(x));
        }
        c
    }
}

pub proof fn lemma_process_accepts_run(descs: Seq<ProcessDesc>, from: int, count: int, v: int)
    requires
        process_accepts_run(descs, from, count),
        0 <= v < count,
    ensures
        process_accepts(descs, from + v),
    decreases count,
{
    if v < count - 1 {
        lemma_process_accepts_run(descs, from, count - 1, v);
    }
}

/// THE STRAIGHT WORD'S BLOCK HOLDS: it ends the run or goes on to the next word, the frame kept.
proof fn lemma_straight(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, j: int, c: int)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_one(a, j),
        0 <= j && j + 1 < instructions.len(),
        goes_on(step, instructions[j], frame_register()),
        process_takes(blocks, c, j + 1, a),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        assert(word_at(instructions, a, m.pc) == instructions[j]);
        assert(m.pc as int == a.code + 4 * j);
        let s = step(m, instructions[j]);
        if !s.after.ended {
            lemma_goes_on_process(step, instructions, a, blocks, m, s, j + 1, c);
        }
    }
}

/// THE BRANCH'S BLOCK HOLDS: either way it enters a block.
proof fn lemma_either_process(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    blocks: Seq<Block>,
    b: int,
    j: int,
    by: int,
    c: int,
    t: int,
)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_one(a, j),
        0 <= j && j + 1 < instructions.len() && by % 4 == 0 && 0 <= j + by / 4 < instructions.len(),
        super::model::goes_either_near(step, instructions[j], by),
        process_takes(blocks, c, j + 1, a),
        process_takes(blocks, t, j + by / 4, a),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        assert(word_at(instructions, a, m.pc) == instructions[j]);
        assert(m.pc as int == a.code + 4 * j);
        assert(0 <= m.pc + by < 0x100_0000_0000_0000);
        let s = step(m, instructions[j]);
        if s.after.pc == (m.pc + 4) as u64 {
            lemma_goes_on_process(step, instructions, a, blocks, m, s, j + 1, c);
        } else {
            assert(s.after.pc as int == a.code + 4 * (j + by / 4));
            lemma_goes_on_process(step, instructions, a, blocks, m, s, j + by / 4, t);
        }
    }
}

/// THE UNCONDITIONAL BRANCH'S BLOCK HOLDS: it enters the block where it goes.
proof fn lemma_branch_process(
    step: spec_fn(Machine, u32) -> Stepped,
    instructions: Seq<u32>,
    a: Allowed,
    blocks: Seq<Block>,
    b: int,
    j: int,
    by: int,
    t: int,
)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_one(a, j),
        0 <= j < instructions.len() && by % 4 == 0 && 0 <= j + by / 4 < instructions.len(),
        super::model::branches_near(step, instructions[j], by),
        process_takes(blocks, t, j + by / 4, a),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        assert(word_at(instructions, a, m.pc) == instructions[j]);
        assert(m.pc as int == a.code + 4 * j);
        assert(0 <= m.pc + by < 0x100_0000_0000_0000);
        let s = step(m, instructions[j]);
        assert(s.after.pc as int == a.code + 4 * (j + by / 4));
        lemma_goes_on_process(step, instructions, a, blocks, m, s, j + by / 4, t);
    }
}

/// THE STOP'S BLOCK HOLDS: it ends the run.
proof fn lemma_stop_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, j: int)
    requires
        0 <= b < blocks.len() && blocks[b] == process_one(a, j),
        0 <= j < instructions.len(),
        stops(step, instructions[j]),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        assert(word_at(instructions, a, m.pc) == instructions[j]);
    }
}

/// THE EXIT'S BLOCK HOLDS: its moves build the slot in x23, and `br x23` goes there, into the slot table.
proof fn lemma_exit_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, j: int, slot: int)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_block_of(a, ProcessDesc::Exit { j, slot }),
        PROCESS_SLOTS <= slot < PROCESS_SLOTS + PROCESS_SLOT_TABLE_BYTES,
        holds_at(instructions, j, exit_words(slot as u64)),
        exit_means(step),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    let sl = slot as u64;
    lemma_moves_build(sl);
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        let i = index(a, m.pc);
        let o = i - j;
        assert(m.pc as int == a.code + 4 * i);
        let w = word_at(instructions, a, m.pc);
        assert(w == instructions.subrange(j, j + 4)[o]);
        let s = step(m, w);
        if o == 0 {
            assert(w == movz_x23(sl & 0xffff, 0));
        } else if o == 1 {
            assert(w == movk_x23((sl >> 16u64) & 0xffff, 1));
        } else if o == 2 {
            assert(w == movk_x23((sl >> 32u64) & 0xffff, 2));
        } else {
            assert(w == BR_X23);
            assert(m.x[23] == sl);
            assert(s.after.pc == sl);
            assert(is_exit_process(s.after.pc));
        }
        if o < 3 {
            assert(index(a, s.after.pc) == i + 1);
            assert(at_exit(s.after, sl, o + 1));
        }
    }
}

/// THE FLOOR CALL'S BLOCK HOLDS: its moves build the entry in x30, and `blr x30` goes there.
proof fn lemma_call_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, j: int, e: int)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_block_of(a, ProcessDesc::Call { j, e }),
        1 <= e <= 256 && !resumes(e),
        holds_at(instructions, j, floor_call(process_entry(e))),
        process_floor_means(step),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    let entry = process_entry(e);
    lemma_moves_build(entry);
    lemma_entry(e);
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        let i = index(a, m.pc);
        let o = i - j;
        assert(m.pc as int == a.code + 4 * i);
        let w = word_at(instructions, a, m.pc);
        assert(w == instructions.subrange(j, j + 5)[o]);
        let s = step(m, w);
        if o == 0 {
            assert(w == STR_X30_FRAME);
        } else if o == 1 {
            assert(w == movz_x30(entry & 0xffff, 0));
        } else if o == 2 {
            assert(w == movk_x30((entry >> 16u64) & 0xffff, 1));
        } else if o == 3 {
            assert(w == movk_x30((entry >> 32u64) & 0xffff, 2));
        } else {
            assert(w == BLR_X30);
            assert(m.x[30] == entry);
            assert(s.after.pc == entry);
            assert(is_exit_process(s.after.pc));
        }
        if o < 4 && !s.after.ended {
            assert(index(a, s.after.pc) == i + 1);
            assert(at_floor_call(s.after, entry, o + 1));
        }
    }
}

/// Entry `e` of the floor is an exit of the process way, and of a call the floor goes on from exactly when `e` is one.
pub proof fn lemma_entry(e: int)
    requires
        1 <= e <= 256,
    ensures
        is_process_entry(process_entry(e)),
        process_resumes_at(process_entry(e)) == resumes(e),
        process_entry(e) < 0x1_0000_0000_0000,
{
    let entry = process_entry(e);
    assert(entry as int - PROCESS_ENTRIES as int == 16 * (e - 1));
    assert((16 * (e - 1)) % 16 == 0) by (nonlinear_arith);
}

/// THE RESUMED FLOOR CALL'S BLOCK HOLDS: its moves build the entry in x30, and `blr x30` ends the run or returns to
/// the next word, where a block is entered.
proof fn lemma_resume_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, j: int, e: int, c: int)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_block_of(a, ProcessDesc::Resume { j, e }),
        resumes(e) && 0 <= j && j + 5 < instructions.len(),
        holds_at(instructions, j, floor_call(process_entry(e))),
        process_resume_means(step),
        process_takes(blocks, c, j + 5, a),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    let entry = process_entry(e);
    lemma_moves_build(entry);
    lemma_entry(e);
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        let i = index(a, m.pc);
        let o = i - j;
        assert(m.pc as int == a.code + 4 * i);
        let w = word_at(instructions, a, m.pc);
        assert(w == instructions.subrange(j, j + 5)[o]);
        let s = step(m, w);
        if o == 0 {
            assert(w == STR_X30_FRAME);
        } else if o == 1 {
            assert(w == movz_x30(entry & 0xffff, 0));
        } else if o == 2 {
            assert(w == movk_x30((entry >> 16u64) & 0xffff, 1));
        } else if o == 3 {
            assert(w == movk_x30((entry >> 32u64) & 0xffff, 2));
        } else {
            assert(w == BLR_X30);
            assert(m.x[30] == entry);
            if !s.after.ended {
                assert(s.after.pc as int == a.code + 4 * (j + 5));
                lemma_goes_on_process(step, instructions, a, blocks, m, s, j + 5, c);
            }
        }
        if o < 4 && !s.after.ended {
            assert(index(a, s.after.pc) == i + 1);
            assert(at_floor_call(s.after, entry, o + 1));
        }
    }
}

/// A slot's offset below 2^46, its low two bits replaced, then the slot table's bit set.
proof fn lemma_slot_bits(v: u64)
    ensures
        v < 0x4000_0000_0000u64 ==> ((v & !3u64) | ((v >> 2u64) & 3u64)) < 0x4000_0000_0000u64,
        v < 0x4000_0000_0000u64 ==> 0x4000_0000_0000u64 <= (v ^ 0x4000_0000_0000u64) && (v ^ 0x4000_0000_0000u64) < 0x8000_0000_0000u64,
{
    assert(v < 0x4000_0000_0000u64 ==> ((v & !3u64) | ((v >> 2u64) & 3u64)) < 0x4000_0000_0000u64) by (bit_vector);
    assert(v < 0x4000_0000_0000u64 ==> 0x4000_0000_0000u64 <= (v ^ 0x4000_0000_0000u64) && (v ^ 0x4000_0000_0000u64) < 0x8000_0000_0000u64) by (bit_vector);
}

/// THE JUMP'S BLOCK HOLDS: from any xN, x23 is made the slot of a guest address below 2^44, and `br x23` goes into
/// the slot table.
proof fn lemma_jump_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, blocks: Seq<Block>, b: int, j: int, n: int, link: bool)
    requires
        process_placed(a, instructions),
        0 <= b < blocks.len() && blocks[b] == process_block_of(a, ProcessDesc::Jump { j, n, link }),
        j + 3 + link_len(link) < instructions.len(),
        holds_at(instructions, j, seq![ubfiz44(n), BFXIL_X23, EOR_X23_TABLE]),
        instructions[j + 3 + link_len(link)] == BR_X23,
        writes_below(step, ubfiz44(n), 23, 0x4000_0000_0000u64),
        table_tail_means(step, instructions, j, link),
    ensures
        block_holds_process(step, instructions, a, blocks, b),
{
    let k = blocks[b];
    assert forall|m: Machine| runs(a, m) && (k.owns)(index(a, m.pc)) && #[trigger] (k.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        let i = index(a, m.pc);
        let o = i - j;
        assert(m.pc as int == a.code + 4 * i);
        assert(word_at(instructions, a, m.pc) == instructions[i]);
        let s = step(m, instructions[i]);
        lemma_slot_bits(m.x[23]);
        if o < 3 {
            assert(instructions[i] == instructions.subrange(j, j + 3)[o]);
            assert(index(a, s.after.pc) == i + 1);
            assert(process_jump_at(a, j, s.after));
        } else if o < 3 + link_len(link) {
            assert(index(a, s.after.pc) == i + 1);
            assert(process_jump_at(a, j, s.after));
        } else {
            assert(instructions[i] == BR_X23);
            assert(s.after.pc == m.x[23]);
            assert(is_exit_process(s.after.pc));
        }
    }
}

/// THE SWITCH'S BLOCK HOLDS: the byte loaded bounds xT, so `br x23` lands on one of the table's 256 words.
proof fn lemma_switch_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<ProcessDesc>, b: int, j: int, t: int, k: int)
    requires
        process_placed(a, instructions),
        0 <= b < descs.len() && descs[b] == (ProcessDesc::Switch { j, t, k }),
        process_shape_ok(instructions, descs, descs[b]),
        process_meant(step, instructions, descs[b]),
    ensures
        block_holds_process(step, instructions, a, process_blocks_of(a, descs), b),
{
    let blocks = process_blocks_of(a, descs);
    assert(blocks[b] == process_block_of(a, descs[b]));
    let kb = blocks[b];
    assert forall|m: Machine| runs(a, m) && (kb.owns)(index(a, m.pc)) && #[trigger] (kb.inv)(m) implies steps_within_process(step, instructions, a, blocks, b, m) by {
        let i = index(a, m.pc);
        let o = i - j;
        assert(m.pc as int == a.code + 4 * i);
        assert(word_at(instructions, a, m.pc) == instructions[i]);
        let s = step(m, instructions[i]);
        if o == 0 {
            if !s.after.ended {
                assert(index(a, s.after.pc) == j + 1);
                assert(switch_at(a, j, t, k, s.after));
            }
        } else if o <= k {
            assert(goes_on(step, instructions[i], t));
            if !s.after.ended {
                assert(index(a, s.after.pc) == i + 1);
                assert(switch_at(a, j, t, k, s.after));
            }
        } else if o == k + 1 {
            assert(instructions[i] == ADR_X23_12);
            assert(index(a, s.after.pc) == i + 1);
            assert(switch_at(a, j, t, k, s.after));
        } else if o == k + 2 {
            assert(instructions[i] == add_x23_index(t));
            assert((m.x[23] + 4 * m.x[t]) % two_to_64() == a.code + 4 * (j + k + 4 + m.x[t]));
            assert(index(a, s.after.pc) == i + 1);
            assert(switch_at(a, j, t, k, s.after));
        } else {
            assert(instructions[i] == BR_X23);
            let v = m.x[t] as int;
            let to = j + k + 4 + v;
            lemma_process_accepts_run(descs, j + k + 4, 256, v);
            let c = lemma_process_accepts(a, descs, to);
            assert(s.after.pc as int == a.code + 4 * to);
            lemma_goes_on_process(step, instructions, a, blocks, m, s, to, c);
        }
    }
}

pub proof fn lemma_process_shapes(instructions: Seq<u32>, all: Seq<ProcessDesc>, k: int, i: int)
    requires
        process_shapes_ok(instructions, all, k),
        0 <= i < k <= all.len(),
    ensures
        process_shape_ok(instructions, all, all[i]),
    decreases k,
{
    if i < k - 1 {
        lemma_process_shapes(instructions, all, k - 1, i);
    }
}

pub proof fn lemma_process_block(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<ProcessDesc>, b: int)
    requires
        process_placed(a, instructions),
        0 <= b < descs.len(),
        process_shape_ok(instructions, descs, descs[b]),
        process_meant(step, instructions, descs[b]),
    ensures
        block_holds_process(step, instructions, a, process_blocks_of(a, descs), b),
{
    let blocks = process_blocks_of(a, descs);
    assert(blocks[b] == process_block_of(a, descs[b]));
    match descs[b] {
        ProcessDesc::Straight { j } => {
            let c = lemma_process_accepts(a, descs, j + 1);
            lemma_straight(step, instructions, a, blocks, b, j, c);
        },
        ProcessDesc::Either { j, by } => {
            let c = lemma_process_accepts(a, descs, j + 1);
            let t = lemma_process_accepts(a, descs, j + by / 4);
            super::model::lemma_either_near(step, instructions[j], by);
            lemma_either_process(step, instructions, a, blocks, b, j, by, c, t);
        },
        ProcessDesc::Branch { j, by } => {
            let t = lemma_process_accepts(a, descs, j + by / 4);
            super::model::lemma_branch_near(step, instructions[j], by);
            lemma_branch_process(step, instructions, a, blocks, b, j, by, t);
        },
        ProcessDesc::Stop { j } => {
            lemma_stop_process(step, instructions, a, blocks, b, j);
        },
        ProcessDesc::Exit { j, slot } => {
            lemma_exit_process(step, instructions, a, blocks, b, j, slot);
        },
        ProcessDesc::Call { j, e } => {
            lemma_call_process(step, instructions, a, blocks, b, j, e);
        },
        ProcessDesc::Resume { j, e } => {
            let c = lemma_process_accepts(a, descs, j + 5);
            lemma_resume_process(step, instructions, a, blocks, b, j, e, c);
        },
        ProcessDesc::Jump { j, n, link } => {
            lemma_jump_process(step, instructions, a, blocks, b, j, n, link);
        },
        ProcessDesc::Switch { j, t, k } => {
            lemma_switch_process(step, instructions, a, descs, b, j, t, k);
        },
    }
}

/// THE PROCESS WAY'S THEOREM: a placed piece described by blocks whose words mean what the blocks take is confined as
/// the process way can be.
pub proof fn process_described_is_confined(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, descs: Seq<ProcessDesc>)
    requires
        process_placed(a, instructions),
        process_described(instructions, descs),
        process_all_meant(step, instructions, descs),
    ensures
        is_confined_process(step, instructions, a),
{
    let blocks = process_blocks_of(a, descs);
    assert forall|b: int| 0 <= b < blocks.len() implies #[trigger] block_holds_process(step, instructions, a, blocks, b) by {
        lemma_process_shapes(instructions, descs, descs.len() as int, b);
        assert(process_meant(step, instructions, descs[b]));
        lemma_process_block(step, instructions, a, descs, b);
    }
    lemma_process_shapes(instructions, descs, descs.len() as int, 0);
    assert(blocks[0] == process_block_of(a, descs[0]));
    assert forall|m: Machine| entered_process(a, m) implies #[trigger] (blocks[0].needs)(m) by {
        assert(kept(a, m));
    }
    lemma_blocks_confine_process(step, instructions, a, blocks);
}

/// THE PINS: what the translator emits in the process way for the guest code `tests/process_compose.rs` names, with the
/// description it finds there, each a piece `process_described` accepts (so `process_described_is_confined` holds of it
/// for every `step` its words mean).
proof fn pin_add() { assert(process_described(seq![0x91000420u32, 0xd2880217u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Exit { j: 1, slot: 0x400001004010 }])) by (compute); }
proof fn pin_load() { assert(process_described(seq![0x92400837u32, 0xb50000d7u32, 0xf9400022u32, 0xd2880217u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32, 0x91001c37u32, 0x927d22f7u32, 0xb4000057u32, 0x17fffff8u32, 0xd2800017u32, 0x8b376037u32, 0x394002ffu32, 0x39401effu32, 0x17fffff3u32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Either { j: 1, by: 24 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Exit { j: 3, slot: 0x400001004010 }, ProcessDesc::Straight { j: 7 }, ProcessDesc::Straight { j: 8 }, ProcessDesc::Either { j: 9, by: 8 }, ProcessDesc::Branch { j: 10, by: -32 }, ProcessDesc::Straight { j: 11 }, ProcessDesc::Straight { j: 12 }, ProcessDesc::Straight { j: 13 }, ProcessDesc::Straight { j: 14 }, ProcessDesc::Branch { j: 15, by: -52 }])) by (compute); }
proof fn pin_branch() { assert(process_described(seq![0xd2880417u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32], seq![ProcessDesc::Exit { j: 0, slot: 0x400001004020 }])) by (compute); }
proof fn pin_counted_loop() { assert(process_described(seq![0xf9407f97u32, 0xb5000137u32, 0x91000652u32, 0x91000421u32, 0xf1000400u32, 0x54ffff61u32, 0xd2880617u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32, 0xd2880017u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32, 0x17fffff2u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Either { j: 1, by: 36 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Either { j: 5, by: -20 }, ProcessDesc::Exit { j: 6, slot: 0x400001004030 }, ProcessDesc::Exit { j: 10, slot: 0x400001004000 }])) by (compute); }
proof fn pin_system_call() { assert(process_described(seq![0x14000005u32, 0xd2880217u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32, 0xf9002f9eu32, 0xd280041eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffff6u32], seq![ProcessDesc::Branch { j: 0, by: 20 }, ProcessDesc::Call { j: 5, e: 2 }])) by (compute); }
proof fn pin_jump() { assert(process_described(seq![0x91000652u32, 0xd36cdcb7u32, 0xb50000b7u32, 0xd37eacb7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32, 0x14000001u32, 0xf9002f9eu32, 0xd2800e1eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffffau32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Either { j: 2, by: 20 }, ProcessDesc::Jump { j: 3, n: 5, link: false }, ProcessDesc::Branch { j: 7, by: 4 }, ProcessDesc::Call { j: 8, e: 7 }])) by (compute); }
proof fn pin_call() { assert(process_described(seq![0x91000652u32, 0xd282009eu32, 0xf2a0081eu32, 0xf2c0001eu32, 0xd2800017u32, 0xf2a00017u32, 0xf2c00017u32, 0xca0502f7u32, 0xb5000057u32, 0x14000002u32, 0x14000007u32, 0xd36cdcb7u32, 0xb5000197u32, 0xd37eacb7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32, 0xf9002f9eu32, 0xd280101eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffff4u32, 0x14000001u32, 0xf9002f9eu32, 0xd2800e1eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffffau32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Straight { j: 5 }, ProcessDesc::Straight { j: 6 }, ProcessDesc::Straight { j: 7 }, ProcessDesc::Either { j: 8, by: 8 }, ProcessDesc::Branch { j: 9, by: 8 }, ProcessDesc::Branch { j: 10, by: 28 }, ProcessDesc::Straight { j: 11 }, ProcessDesc::Either { j: 12, by: 48 }, ProcessDesc::Jump { j: 13, n: 5, link: false }, ProcessDesc::Resume { j: 17, e: 8 }, ProcessDesc::Straight { j: 22 }, ProcessDesc::Branch { j: 23, by: -48 }, ProcessDesc::Branch { j: 24, by: 4 }, ProcessDesc::Call { j: 25, e: 7 }])) by (compute); }
proof fn pin_return() { assert(process_described(seq![0x91000652u32, 0xd2800017u32, 0xf2a00017u32, 0xf2c00017u32, 0xca1e02f7u32, 0xb5000057u32, 0x14000002u32, 0x14000007u32, 0xd36cdfd7u32, 0xb5000197u32, 0xd37eafd7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32, 0xf9002f9eu32, 0xd280101eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffff4u32, 0x14000001u32, 0xf9002f9eu32, 0xd2800e1eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffffau32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Either { j: 5, by: 8 }, ProcessDesc::Branch { j: 6, by: 8 }, ProcessDesc::Branch { j: 7, by: 28 }, ProcessDesc::Straight { j: 8 }, ProcessDesc::Either { j: 9, by: 48 }, ProcessDesc::Jump { j: 10, n: 30, link: false }, ProcessDesc::Resume { j: 14, e: 8 }, ProcessDesc::Straight { j: 19 }, ProcessDesc::Branch { j: 20, by: -48 }, ProcessDesc::Branch { j: 21, by: 4 }, ProcessDesc::Call { j: 22, e: 7 }])) by (compute); }
proof fn pin_jump_withheld() { assert(process_described(seq![0x91000652u32, 0xf9400397u32, 0xd36cdef7u32, 0xb50000d7u32, 0xf9400397u32, 0xd37eaef7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32, 0x14000001u32, 0xf9002f9eu32, 0xd2800e1eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffffau32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Either { j: 3, by: 24 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Jump { j: 5, n: 23, link: false }, ProcessDesc::Branch { j: 9, by: 4 }, ProcessDesc::Call { j: 10, e: 7 }])) by (compute); }
proof fn pin_return_zero() { assert(process_described(seq![0x91000652u32, 0xd2800017u32, 0xf2a00017u32, 0xf2c00017u32, 0xca1f02f7u32, 0xb5000057u32, 0x14000002u32, 0x14000007u32, 0xd36cdff7u32, 0xb5000197u32, 0xd37eaff7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32, 0xf9002f9eu32, 0xd280101eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffff4u32, 0x14000001u32, 0xf9002f9eu32, 0xd2800e1eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffffau32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Either { j: 5, by: 8 }, ProcessDesc::Branch { j: 6, by: 8 }, ProcessDesc::Branch { j: 7, by: 28 }, ProcessDesc::Straight { j: 8 }, ProcessDesc::Either { j: 9, by: 48 }, ProcessDesc::Jump { j: 10, n: 31, link: false }, ProcessDesc::Resume { j: 14, e: 8 }, ProcessDesc::Straight { j: 19 }, ProcessDesc::Branch { j: 20, by: -48 }, ProcessDesc::Branch { j: 21, by: 4 }, ProcessDesc::Call { j: 22, e: 7 }])) by (compute); }
proof fn pin_stack_alignment() { assert(process_described(seq![0x910003f7u32, 0x92402ef7u32, 0x9100bef7u32, 0x376000d7u32, 0x4c0063f3u32, 0xd2880217u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32, 0x910003f7u32, 0x92400ef7u32, 0xb4000057u32, 0xd42000a0u32, 0xd2800017u32, 0x8b3763f7u32, 0x383f02ffu32, 0x9100bef7u32, 0x383f02ffu32, 0x17fffff2u32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Either { j: 3, by: 24 }, ProcessDesc::Straight { j: 4 }, ProcessDesc::Exit { j: 5, slot: 0x400001004010 }, ProcessDesc::Straight { j: 9 }, ProcessDesc::Straight { j: 10 }, ProcessDesc::Either { j: 11, by: 8 }, ProcessDesc::Stop { j: 12 }, ProcessDesc::Straight { j: 13 }, ProcessDesc::Straight { j: 14 }, ProcessDesc::Straight { j: 15 }, ProcessDesc::Straight { j: 16 }, ProcessDesc::Straight { j: 17 }, ProcessDesc::Branch { j: 18, by: -56 }])) by (compute); }
proof fn pin_switch() { assert(process_described(seq![0x91000652u32, 0xd2820201u32, 0xf2a00801u32, 0xf2c00001u32, 0x39400002u32, 0x8b020821u32, 0x10000077u32, 0x8b226af7u32, 0xd61f02e0u32, 0x14000100u32, 0x140000ffu32, 0x140000feu32, 0x140000fdu32, 0x140000fcu32, 0x140000fbu32, 0x140000fau32, 0x140000f9u32, 0x140000f8u32, 0x140000f7u32, 0x140000f6u32, 0x140000f5u32, 0x140000f4u32, 0x140000f3u32, 0x140000f2u32, 0x140000f1u32, 0x140000f0u32, 0x140000efu32, 0x140000eeu32, 0x140000edu32, 0x140000ecu32, 0x140000ebu32, 0x140000eau32, 0x140000e9u32, 0x140000e8u32, 0x140000e7u32, 0x140000e6u32, 0x140000e5u32, 0x140000e4u32, 0x140000e3u32, 0x140000e2u32, 0x140000e1u32, 0x140000e0u32, 0x140000dfu32, 0x140000deu32, 0x140000ddu32, 0x140000dcu32, 0x140000dbu32, 0x140000dau32, 0x140000d9u32, 0x140000d8u32, 0x140000d7u32, 0x140000d6u32, 0x140000d5u32, 0x140000d4u32, 0x140000d3u32, 0x140000d2u32, 0x140000d1u32, 0x140000d0u32, 0x140000cfu32, 0x140000ceu32, 0x140000cdu32, 0x140000ccu32, 0x140000cbu32, 0x140000cau32, 0x140000c9u32, 0x140000c8u32, 0x140000c7u32, 0x140000c6u32, 0x140000c5u32, 0x140000c4u32, 0x140000c3u32, 0x140000c2u32, 0x140000c1u32, 0x140000c0u32, 0x140000bfu32, 0x140000beu32, 0x140000bdu32, 0x140000bcu32, 0x140000bbu32, 0x140000bau32, 0x140000b9u32, 0x140000b8u32, 0x140000b7u32, 0x140000b6u32, 0x140000b5u32, 0x140000b4u32, 0x140000b3u32, 0x140000b2u32, 0x140000b1u32, 0x140000b0u32, 0x140000afu32, 0x140000aeu32, 0x140000adu32, 0x140000acu32, 0x140000abu32, 0x140000aau32, 0x140000a9u32, 0x140000a8u32, 0x140000a7u32, 0x140000a6u32, 0x140000a5u32, 0x140000a4u32, 0x140000a3u32, 0x140000a2u32, 0x140000a1u32, 0x140000a0u32, 0x1400009fu32, 0x1400009eu32, 0x1400009du32, 0x1400009cu32, 0x1400009bu32, 0x1400009au32, 0x14000099u32, 0x14000098u32, 0x14000097u32, 0x14000096u32, 0x14000095u32, 0x14000094u32, 0x14000093u32, 0x14000092u32, 0x14000091u32, 0x14000090u32, 0x1400008fu32, 0x1400008eu32, 0x1400008du32, 0x1400008cu32, 0x1400008bu32, 0x1400008au32, 0x14000089u32, 0x14000088u32, 0x14000087u32, 0x14000086u32, 0x14000085u32, 0x14000084u32, 0x14000083u32, 0x14000082u32, 0x14000081u32, 0x14000080u32, 0x1400007fu32, 0x1400007eu32, 0x1400007du32, 0x1400007cu32, 0x1400007bu32, 0x1400007au32, 0x14000079u32, 0x14000078u32, 0x14000077u32, 0x14000076u32, 0x14000075u32, 0x14000074u32, 0x14000073u32, 0x14000072u32, 0x14000071u32, 0x14000070u32, 0x1400006fu32, 0x1400006eu32, 0x1400006du32, 0x1400006cu32, 0x1400006bu32, 0x1400006au32, 0x14000069u32, 0x14000068u32, 0x14000067u32, 0x14000066u32, 0x14000065u32, 0x14000064u32, 0x14000063u32, 0x14000062u32, 0x14000061u32, 0x14000060u32, 0x1400005fu32, 0x1400005eu32, 0x1400005du32, 0x1400005cu32, 0x1400005bu32, 0x1400005au32, 0x14000059u32, 0x14000058u32, 0x14000057u32, 0x14000056u32, 0x14000055u32, 0x14000054u32, 0x14000053u32, 0x14000052u32, 0x14000051u32, 0x14000050u32, 0x1400004fu32, 0x1400004eu32, 0x1400004du32, 0x1400004cu32, 0x1400004bu32, 0x1400004au32, 0x14000049u32, 0x14000048u32, 0x14000047u32, 0x14000046u32, 0x14000045u32, 0x14000044u32, 0x14000043u32, 0x14000042u32, 0x14000041u32, 0x14000040u32, 0x1400003fu32, 0x1400003eu32, 0x1400003du32, 0x1400003cu32, 0x1400003bu32, 0x1400003au32, 0x14000039u32, 0x14000038u32, 0x14000037u32, 0x14000036u32, 0x14000035u32, 0x14000034u32, 0x14000033u32, 0x14000032u32, 0x14000031u32, 0x14000030u32, 0x1400002fu32, 0x1400002eu32, 0x1400002du32, 0x1400002cu32, 0x1400002bu32, 0x1400002au32, 0x14000029u32, 0x14000028u32, 0x14000027u32, 0x14000026u32, 0x14000025u32, 0x14000024u32, 0x14000023u32, 0x14000022u32, 0x14000021u32, 0x14000020u32, 0x1400001fu32, 0x1400001eu32, 0x1400001du32, 0x1400001cu32, 0x1400001bu32, 0x1400001au32, 0x14000019u32, 0x14000018u32, 0x14000017u32, 0x14000016u32, 0x14000015u32, 0x14000014u32, 0x14000013u32, 0x14000012u32, 0x14000011u32, 0x14000010u32, 0x1400000fu32, 0x1400000eu32, 0x1400000du32, 0x1400000cu32, 0x1400000bu32, 0x1400000au32, 0x14000009u32, 0x14000008u32, 0x14000007u32, 0x14000006u32, 0x14000005u32, 0x14000004u32, 0x14000003u32, 0x14000002u32, 0x14000001u32, 0xd36cdc37u32, 0xb50000b7u32, 0xd37eac37u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32, 0x14000001u32, 0xf9002f9eu32, 0xd2800e1eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0x17fffffau32], seq![ProcessDesc::Straight { j: 0 }, ProcessDesc::Straight { j: 1 }, ProcessDesc::Straight { j: 2 }, ProcessDesc::Straight { j: 3 }, ProcessDesc::Switch { j: 4, t: 2, k: 1 }, ProcessDesc::Branch { j: 9, by: 1024 }, ProcessDesc::Branch { j: 10, by: 1020 }, ProcessDesc::Branch { j: 11, by: 1016 }, ProcessDesc::Branch { j: 12, by: 1012 }, ProcessDesc::Branch { j: 13, by: 1008 }, ProcessDesc::Branch { j: 14, by: 1004 }, ProcessDesc::Branch { j: 15, by: 1000 }, ProcessDesc::Branch { j: 16, by: 996 }, ProcessDesc::Branch { j: 17, by: 992 }, ProcessDesc::Branch { j: 18, by: 988 }, ProcessDesc::Branch { j: 19, by: 984 }, ProcessDesc::Branch { j: 20, by: 980 }, ProcessDesc::Branch { j: 21, by: 976 }, ProcessDesc::Branch { j: 22, by: 972 }, ProcessDesc::Branch { j: 23, by: 968 }, ProcessDesc::Branch { j: 24, by: 964 }, ProcessDesc::Branch { j: 25, by: 960 }, ProcessDesc::Branch { j: 26, by: 956 }, ProcessDesc::Branch { j: 27, by: 952 }, ProcessDesc::Branch { j: 28, by: 948 }, ProcessDesc::Branch { j: 29, by: 944 }, ProcessDesc::Branch { j: 30, by: 940 }, ProcessDesc::Branch { j: 31, by: 936 }, ProcessDesc::Branch { j: 32, by: 932 }, ProcessDesc::Branch { j: 33, by: 928 }, ProcessDesc::Branch { j: 34, by: 924 }, ProcessDesc::Branch { j: 35, by: 920 }, ProcessDesc::Branch { j: 36, by: 916 }, ProcessDesc::Branch { j: 37, by: 912 }, ProcessDesc::Branch { j: 38, by: 908 }, ProcessDesc::Branch { j: 39, by: 904 }, ProcessDesc::Branch { j: 40, by: 900 }, ProcessDesc::Branch { j: 41, by: 896 }, ProcessDesc::Branch { j: 42, by: 892 }, ProcessDesc::Branch { j: 43, by: 888 }, ProcessDesc::Branch { j: 44, by: 884 }, ProcessDesc::Branch { j: 45, by: 880 }, ProcessDesc::Branch { j: 46, by: 876 }, ProcessDesc::Branch { j: 47, by: 872 }, ProcessDesc::Branch { j: 48, by: 868 }, ProcessDesc::Branch { j: 49, by: 864 }, ProcessDesc::Branch { j: 50, by: 860 }, ProcessDesc::Branch { j: 51, by: 856 }, ProcessDesc::Branch { j: 52, by: 852 }, ProcessDesc::Branch { j: 53, by: 848 }, ProcessDesc::Branch { j: 54, by: 844 }, ProcessDesc::Branch { j: 55, by: 840 }, ProcessDesc::Branch { j: 56, by: 836 }, ProcessDesc::Branch { j: 57, by: 832 }, ProcessDesc::Branch { j: 58, by: 828 }, ProcessDesc::Branch { j: 59, by: 824 }, ProcessDesc::Branch { j: 60, by: 820 }, ProcessDesc::Branch { j: 61, by: 816 }, ProcessDesc::Branch { j: 62, by: 812 }, ProcessDesc::Branch { j: 63, by: 808 }, ProcessDesc::Branch { j: 64, by: 804 }, ProcessDesc::Branch { j: 65, by: 800 }, ProcessDesc::Branch { j: 66, by: 796 }, ProcessDesc::Branch { j: 67, by: 792 }, ProcessDesc::Branch { j: 68, by: 788 }, ProcessDesc::Branch { j: 69, by: 784 }, ProcessDesc::Branch { j: 70, by: 780 }, ProcessDesc::Branch { j: 71, by: 776 }, ProcessDesc::Branch { j: 72, by: 772 }, ProcessDesc::Branch { j: 73, by: 768 }, ProcessDesc::Branch { j: 74, by: 764 }, ProcessDesc::Branch { j: 75, by: 760 }, ProcessDesc::Branch { j: 76, by: 756 }, ProcessDesc::Branch { j: 77, by: 752 }, ProcessDesc::Branch { j: 78, by: 748 }, ProcessDesc::Branch { j: 79, by: 744 }, ProcessDesc::Branch { j: 80, by: 740 }, ProcessDesc::Branch { j: 81, by: 736 }, ProcessDesc::Branch { j: 82, by: 732 }, ProcessDesc::Branch { j: 83, by: 728 }, ProcessDesc::Branch { j: 84, by: 724 }, ProcessDesc::Branch { j: 85, by: 720 }, ProcessDesc::Branch { j: 86, by: 716 }, ProcessDesc::Branch { j: 87, by: 712 }, ProcessDesc::Branch { j: 88, by: 708 }, ProcessDesc::Branch { j: 89, by: 704 }, ProcessDesc::Branch { j: 90, by: 700 }, ProcessDesc::Branch { j: 91, by: 696 }, ProcessDesc::Branch { j: 92, by: 692 }, ProcessDesc::Branch { j: 93, by: 688 }, ProcessDesc::Branch { j: 94, by: 684 }, ProcessDesc::Branch { j: 95, by: 680 }, ProcessDesc::Branch { j: 96, by: 676 }, ProcessDesc::Branch { j: 97, by: 672 }, ProcessDesc::Branch { j: 98, by: 668 }, ProcessDesc::Branch { j: 99, by: 664 }, ProcessDesc::Branch { j: 100, by: 660 }, ProcessDesc::Branch { j: 101, by: 656 }, ProcessDesc::Branch { j: 102, by: 652 }, ProcessDesc::Branch { j: 103, by: 648 }, ProcessDesc::Branch { j: 104, by: 644 }, ProcessDesc::Branch { j: 105, by: 640 }, ProcessDesc::Branch { j: 106, by: 636 }, ProcessDesc::Branch { j: 107, by: 632 }, ProcessDesc::Branch { j: 108, by: 628 }, ProcessDesc::Branch { j: 109, by: 624 }, ProcessDesc::Branch { j: 110, by: 620 }, ProcessDesc::Branch { j: 111, by: 616 }, ProcessDesc::Branch { j: 112, by: 612 }, ProcessDesc::Branch { j: 113, by: 608 }, ProcessDesc::Branch { j: 114, by: 604 }, ProcessDesc::Branch { j: 115, by: 600 }, ProcessDesc::Branch { j: 116, by: 596 }, ProcessDesc::Branch { j: 117, by: 592 }, ProcessDesc::Branch { j: 118, by: 588 }, ProcessDesc::Branch { j: 119, by: 584 }, ProcessDesc::Branch { j: 120, by: 580 }, ProcessDesc::Branch { j: 121, by: 576 }, ProcessDesc::Branch { j: 122, by: 572 }, ProcessDesc::Branch { j: 123, by: 568 }, ProcessDesc::Branch { j: 124, by: 564 }, ProcessDesc::Branch { j: 125, by: 560 }, ProcessDesc::Branch { j: 126, by: 556 }, ProcessDesc::Branch { j: 127, by: 552 }, ProcessDesc::Branch { j: 128, by: 548 }, ProcessDesc::Branch { j: 129, by: 544 }, ProcessDesc::Branch { j: 130, by: 540 }, ProcessDesc::Branch { j: 131, by: 536 }, ProcessDesc::Branch { j: 132, by: 532 }, ProcessDesc::Branch { j: 133, by: 528 }, ProcessDesc::Branch { j: 134, by: 524 }, ProcessDesc::Branch { j: 135, by: 520 }, ProcessDesc::Branch { j: 136, by: 516 }, ProcessDesc::Branch { j: 137, by: 512 }, ProcessDesc::Branch { j: 138, by: 508 }, ProcessDesc::Branch { j: 139, by: 504 }, ProcessDesc::Branch { j: 140, by: 500 }, ProcessDesc::Branch { j: 141, by: 496 }, ProcessDesc::Branch { j: 142, by: 492 }, ProcessDesc::Branch { j: 143, by: 488 }, ProcessDesc::Branch { j: 144, by: 484 }, ProcessDesc::Branch { j: 145, by: 480 }, ProcessDesc::Branch { j: 146, by: 476 }, ProcessDesc::Branch { j: 147, by: 472 }, ProcessDesc::Branch { j: 148, by: 468 }, ProcessDesc::Branch { j: 149, by: 464 }, ProcessDesc::Branch { j: 150, by: 460 }, ProcessDesc::Branch { j: 151, by: 456 }, ProcessDesc::Branch { j: 152, by: 452 }, ProcessDesc::Branch { j: 153, by: 448 }, ProcessDesc::Branch { j: 154, by: 444 }, ProcessDesc::Branch { j: 155, by: 440 }, ProcessDesc::Branch { j: 156, by: 436 }, ProcessDesc::Branch { j: 157, by: 432 }, ProcessDesc::Branch { j: 158, by: 428 }, ProcessDesc::Branch { j: 159, by: 424 }, ProcessDesc::Branch { j: 160, by: 420 }, ProcessDesc::Branch { j: 161, by: 416 }, ProcessDesc::Branch { j: 162, by: 412 }, ProcessDesc::Branch { j: 163, by: 408 }, ProcessDesc::Branch { j: 164, by: 404 }, ProcessDesc::Branch { j: 165, by: 400 }, ProcessDesc::Branch { j: 166, by: 396 }, ProcessDesc::Branch { j: 167, by: 392 }, ProcessDesc::Branch { j: 168, by: 388 }, ProcessDesc::Branch { j: 169, by: 384 }, ProcessDesc::Branch { j: 170, by: 380 }, ProcessDesc::Branch { j: 171, by: 376 }, ProcessDesc::Branch { j: 172, by: 372 }, ProcessDesc::Branch { j: 173, by: 368 }, ProcessDesc::Branch { j: 174, by: 364 }, ProcessDesc::Branch { j: 175, by: 360 }, ProcessDesc::Branch { j: 176, by: 356 }, ProcessDesc::Branch { j: 177, by: 352 }, ProcessDesc::Branch { j: 178, by: 348 }, ProcessDesc::Branch { j: 179, by: 344 }, ProcessDesc::Branch { j: 180, by: 340 }, ProcessDesc::Branch { j: 181, by: 336 }, ProcessDesc::Branch { j: 182, by: 332 }, ProcessDesc::Branch { j: 183, by: 328 }, ProcessDesc::Branch { j: 184, by: 324 }, ProcessDesc::Branch { j: 185, by: 320 }, ProcessDesc::Branch { j: 186, by: 316 }, ProcessDesc::Branch { j: 187, by: 312 }, ProcessDesc::Branch { j: 188, by: 308 }, ProcessDesc::Branch { j: 189, by: 304 }, ProcessDesc::Branch { j: 190, by: 300 }, ProcessDesc::Branch { j: 191, by: 296 }, ProcessDesc::Branch { j: 192, by: 292 }, ProcessDesc::Branch { j: 193, by: 288 }, ProcessDesc::Branch { j: 194, by: 284 }, ProcessDesc::Branch { j: 195, by: 280 }, ProcessDesc::Branch { j: 196, by: 276 }, ProcessDesc::Branch { j: 197, by: 272 }, ProcessDesc::Branch { j: 198, by: 268 }, ProcessDesc::Branch { j: 199, by: 264 }, ProcessDesc::Branch { j: 200, by: 260 }, ProcessDesc::Branch { j: 201, by: 256 }, ProcessDesc::Branch { j: 202, by: 252 }, ProcessDesc::Branch { j: 203, by: 248 }, ProcessDesc::Branch { j: 204, by: 244 }, ProcessDesc::Branch { j: 205, by: 240 }, ProcessDesc::Branch { j: 206, by: 236 }, ProcessDesc::Branch { j: 207, by: 232 }, ProcessDesc::Branch { j: 208, by: 228 }, ProcessDesc::Branch { j: 209, by: 224 }, ProcessDesc::Branch { j: 210, by: 220 }, ProcessDesc::Branch { j: 211, by: 216 }, ProcessDesc::Branch { j: 212, by: 212 }, ProcessDesc::Branch { j: 213, by: 208 }, ProcessDesc::Branch { j: 214, by: 204 }, ProcessDesc::Branch { j: 215, by: 200 }, ProcessDesc::Branch { j: 216, by: 196 }, ProcessDesc::Branch { j: 217, by: 192 }, ProcessDesc::Branch { j: 218, by: 188 }, ProcessDesc::Branch { j: 219, by: 184 }, ProcessDesc::Branch { j: 220, by: 180 }, ProcessDesc::Branch { j: 221, by: 176 }, ProcessDesc::Branch { j: 222, by: 172 }, ProcessDesc::Branch { j: 223, by: 168 }, ProcessDesc::Branch { j: 224, by: 164 }, ProcessDesc::Branch { j: 225, by: 160 }, ProcessDesc::Branch { j: 226, by: 156 }, ProcessDesc::Branch { j: 227, by: 152 }, ProcessDesc::Branch { j: 228, by: 148 }, ProcessDesc::Branch { j: 229, by: 144 }, ProcessDesc::Branch { j: 230, by: 140 }, ProcessDesc::Branch { j: 231, by: 136 }, ProcessDesc::Branch { j: 232, by: 132 }, ProcessDesc::Branch { j: 233, by: 128 }, ProcessDesc::Branch { j: 234, by: 124 }, ProcessDesc::Branch { j: 235, by: 120 }, ProcessDesc::Branch { j: 236, by: 116 }, ProcessDesc::Branch { j: 237, by: 112 }, ProcessDesc::Branch { j: 238, by: 108 }, ProcessDesc::Branch { j: 239, by: 104 }, ProcessDesc::Branch { j: 240, by: 100 }, ProcessDesc::Branch { j: 241, by: 96 }, ProcessDesc::Branch { j: 242, by: 92 }, ProcessDesc::Branch { j: 243, by: 88 }, ProcessDesc::Branch { j: 244, by: 84 }, ProcessDesc::Branch { j: 245, by: 80 }, ProcessDesc::Branch { j: 246, by: 76 }, ProcessDesc::Branch { j: 247, by: 72 }, ProcessDesc::Branch { j: 248, by: 68 }, ProcessDesc::Branch { j: 249, by: 64 }, ProcessDesc::Branch { j: 250, by: 60 }, ProcessDesc::Branch { j: 251, by: 56 }, ProcessDesc::Branch { j: 252, by: 52 }, ProcessDesc::Branch { j: 253, by: 48 }, ProcessDesc::Branch { j: 254, by: 44 }, ProcessDesc::Branch { j: 255, by: 40 }, ProcessDesc::Branch { j: 256, by: 36 }, ProcessDesc::Branch { j: 257, by: 32 }, ProcessDesc::Branch { j: 258, by: 28 }, ProcessDesc::Branch { j: 259, by: 24 }, ProcessDesc::Branch { j: 260, by: 20 }, ProcessDesc::Branch { j: 261, by: 16 }, ProcessDesc::Branch { j: 262, by: 12 }, ProcessDesc::Branch { j: 263, by: 8 }, ProcessDesc::Branch { j: 264, by: 4 }, ProcessDesc::Straight { j: 265 }, ProcessDesc::Either { j: 266, by: 20 }, ProcessDesc::Jump { j: 267, n: 1, link: false }, ProcessDesc::Branch { j: 271, by: 4 }, ProcessDesc::Call { j: 272, e: 7 }])) by (compute); }

/// THE NEAR MISSES: for each block kind a piece holding it at its first word and described, and for each word its shape
/// names exactly, that word with any one of its 32 bits flipped refuses the block (`tests/process_compose.rs` holds
/// its decomposer to the same verdict on every one).
spec fn near_exit() -> Seq<u32> { seq![0xd2880017u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32] }
spec fn near_exit_descs() -> Seq<ProcessDesc> { seq![ProcessDesc::Exit { j: 0, slot: 0x400001004000 }] }
proof fn near_exit_described() { assert(process_described(near_exit(), near_exit_descs())) by (compute); }
proof fn near_exit_word_0() { assert(!process_shape_ok(near_exit().update(0, 0xd2880016u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880015u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880013u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd288001fu32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880007u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880037u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880057u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880097u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880117u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880217u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880417u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2880817u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2881017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2882017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2884017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2888017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2890017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd28a0017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd28c0017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2800017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2980017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2a80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd2080017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd3880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd0880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xd6880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xda880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xc2880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0xf2880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0x92880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(0, 0x52880017u32), near_exit_descs(), near_exit_descs()[0])) by (compute); }
proof fn near_exit_word_1() { assert(!process_shape_ok(near_exit().update(1, 0xf2a02016u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02015u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02013u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a0201fu32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02007u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02037u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02057u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02097u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02117u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02217u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02417u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a02817u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a03017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a00017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a06017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a0a017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a12017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a22017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a42017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2a82017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2b02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2802017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2e02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf2202017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf3a02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf0a02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xf6a02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xfaa02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xe2a02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xd2a02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0xb2a02017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(1, 0x72a02017u32), near_exit_descs(), near_exit_descs()[0])) by (compute); }
proof fn near_exit_word_2() { assert(!process_shape_ok(near_exit().update(2, 0xf2c80016u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80015u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80013u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c8001fu32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80007u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80037u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80057u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80097u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80117u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80217u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80417u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c80817u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c81017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c82017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c84017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c88017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c90017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2ca0017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2cc0017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2c00017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2d80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2e80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2880017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf2480017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf3c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf0c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xf6c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xfac80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xe2c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xd2c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0xb2c80017u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(2, 0x72c80017u32), near_exit_descs(), near_exit_descs()[0])) by (compute); }
proof fn near_exit_word_3() { assert(!process_shape_ok(near_exit().update(3, 0xd61f02e1u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f02e2u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f02e4u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f02e8u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f02f0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f02c0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f02a0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f0260u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f03e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f00e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f06e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f0ae0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f12e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f22e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f42e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61f82e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61e02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61d02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61b02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd61702e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd60f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd63f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd65f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd69f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd71f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd41f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xd21f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xde1f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xc61f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0xf61f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0x961f02e0u32), near_exit_descs(), near_exit_descs()[0]) && !process_shape_ok(near_exit().update(3, 0x561f02e0u32), near_exit_descs(), near_exit_descs()[0])) by (compute); }
spec fn near_call() -> Seq<u32> { seq![0xf9002f9eu32, 0xd280021eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0xd2880017u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32] }
spec fn near_call_descs() -> Seq<ProcessDesc> { seq![ProcessDesc::Call { j: 0, e: 1 }] }
proof fn near_call_described() { assert(process_described(near_call(), near_call_descs())) by (compute); }
proof fn near_call_word_0() { assert(!process_shape_ok(near_call().update(0, 0xf9002f9fu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002f9cu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002f9au32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002f96u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002f8eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002fbeu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002fdeu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002f1eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002e9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002d9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9002b9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf900279eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9003f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9000f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9006f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf900af9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9012f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9022f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9042f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9082f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9102f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9202f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9402f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf9802f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf8002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xfb002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xfd002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xf1002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xe9002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xd9002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0xb9002f9eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(0, 0x79002f9eu32), near_call_descs(), near_call_descs()[0])) by (compute); }
proof fn near_call_word_1() { assert(!process_shape_ok(near_call().update(1, 0xd280021fu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280021cu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280021au32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd2800216u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280020eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280023eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280025eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280029eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280031eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280061eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd2800a1eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280121eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280221eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280421eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd280821eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd281021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd282021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd284021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd288021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd290021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd2a0021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd2c0021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd200021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd380021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd080021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xd680021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xda80021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xc280021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0xf280021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0x9280021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(1, 0x5280021eu32), near_call_descs(), near_call_descs()[0])) by (compute); }
proof fn near_call_word_2() { assert(!process_shape_ok(near_call().update(2, 0xf2a0001fu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0001cu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0001au32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a00016u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0000eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0003eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0005eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0009eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0011eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0041eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0081eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0101eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0201eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0401eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a0801eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a1001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a2001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2a8001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2b0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf280001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf2e0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf220001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf3a0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf0a0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xf6a0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xfaa0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xe2a0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xd2a0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0xb2a0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(2, 0x72a0001eu32), near_call_descs(), near_call_descs()[0])) by (compute); }
proof fn near_call_word_3() { assert(!process_shape_ok(near_call().update(3, 0xf2c4001fu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4001cu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4001au32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c40016u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4000eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4003eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4005eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4009eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4011eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4021eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4041eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4081eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4101eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4201eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4401eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c4801eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c5001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c6001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2c0001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2cc001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2d4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf2e4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf284001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf244001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf3c4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf0c4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xf6c4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xfac4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xe2c4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xd2c4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0xb2c4001eu32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(3, 0x72c4001eu32), near_call_descs(), near_call_descs()[0])) by (compute); }
proof fn near_call_word_4() { assert(!process_shape_ok(near_call().update(4, 0xd63f03c1u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f03c2u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f03c4u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f03c8u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f03d0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f03e0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f0380u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f0340u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f02c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f01c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f07c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f0bc0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f13c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f23c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f43c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63f83c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63e03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63d03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63b03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd63703c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd62f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd61f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd67f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd6bf03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd73f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd43f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xd23f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xde3f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xc63f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0xf63f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0x963f03c0u32), near_call_descs(), near_call_descs()[0]) && !process_shape_ok(near_call().update(4, 0x563f03c0u32), near_call_descs(), near_call_descs()[0])) by (compute); }
spec fn near_resume() -> Seq<u32> { seq![0xf9002f9eu32, 0xd280101eu32, 0xf2a0001eu32, 0xf2c4001eu32, 0xd63f03c0u32, 0xf9402f9eu32, 0xd2880017u32, 0xf2a02017u32, 0xf2c80017u32, 0xd61f02e0u32] }
spec fn near_resume_descs() -> Seq<ProcessDesc> { seq![ProcessDesc::Resume { j: 0, e: 8 }, ProcessDesc::Straight { j: 5 }, ProcessDesc::Exit { j: 6, slot: 0x400001004000 }] }
proof fn near_resume_described() { assert(process_described(near_resume(), near_resume_descs())) by (compute); }
proof fn near_resume_word_0() { assert(!process_shape_ok(near_resume().update(0, 0xf9002f9fu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002f9cu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002f9au32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002f96u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002f8eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002fbeu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002fdeu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002f1eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002e9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002d9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9002b9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf900279eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9003f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9000f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9006f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf900af9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9012f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9022f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9042f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9082f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9102f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9202f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9402f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf9802f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf8002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xfb002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xfd002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xf1002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xe9002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xd9002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0xb9002f9eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(0, 0x79002f9eu32), near_resume_descs(), near_resume_descs()[0])) by (compute); }
proof fn near_resume_word_1() { assert(!process_shape_ok(near_resume().update(1, 0xd280101fu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280101cu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280101au32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd2801016u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280100eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280103eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280105eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280109eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280111eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280121eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280141eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280181eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280301eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280501eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd280901eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd281101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd282101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd284101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd288101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd290101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd2a0101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd2c0101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd200101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd380101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd080101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xd680101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xda80101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xc280101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0xf280101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0x9280101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(1, 0x5280101eu32), near_resume_descs(), near_resume_descs()[0])) by (compute); }
proof fn near_resume_word_2() { assert(!process_shape_ok(near_resume().update(2, 0xf2a0001fu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0001cu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0001au32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a00016u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0000eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0003eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0005eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0009eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0011eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0021eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0041eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0081eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0201eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0401eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a0801eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a1001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a2001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2a8001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2b0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf280001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf2e0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf220001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf3a0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf0a0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xf6a0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xfaa0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xe2a0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xd2a0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0xb2a0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(2, 0x72a0001eu32), near_resume_descs(), near_resume_descs()[0])) by (compute); }
proof fn near_resume_word_3() { assert(!process_shape_ok(near_resume().update(3, 0xf2c4001fu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4001cu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4001au32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c40016u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4000eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4003eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4005eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4009eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4011eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4021eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4041eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4081eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4101eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4201eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4401eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c4801eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c5001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c6001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2c0001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2cc001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2d4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf2e4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf284001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf244001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf3c4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf0c4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xf6c4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xfac4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xe2c4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xd2c4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0xb2c4001eu32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(3, 0x72c4001eu32), near_resume_descs(), near_resume_descs()[0])) by (compute); }
proof fn near_resume_word_4() { assert(!process_shape_ok(near_resume().update(4, 0xd63f03c1u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f03c2u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f03c4u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f03c8u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f03d0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f03e0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f0380u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f0340u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f02c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f01c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f07c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f0bc0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f13c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f23c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f43c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63f83c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63e03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63d03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63b03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd63703c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd62f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd61f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd67f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd6bf03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd73f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd43f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xd23f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xde3f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xc63f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0xf63f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0x963f03c0u32), near_resume_descs(), near_resume_descs()[0]) && !process_shape_ok(near_resume().update(4, 0x563f03c0u32), near_resume_descs(), near_resume_descs()[0])) by (compute); }
spec fn near_jump() -> Seq<u32> { seq![0xd37eacb7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd61f02e0u32] }
spec fn near_jump_descs() -> Seq<ProcessDesc> { seq![ProcessDesc::Jump { j: 0, n: 5, link: false }] }
proof fn near_jump_described() { assert(process_described(near_jump(), near_jump_descs())) by (compute); }
proof fn near_jump_word_0() { assert(!process_shape_ok(near_jump().update(0, 0xd37eacb6u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eacb5u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eacb3u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eacbfu32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eaca7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eac97u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eacf7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eac37u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eadb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eaeb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37ea8b7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37ea4b7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37ebcb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37e8cb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37eecb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37e2cb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37facb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37cacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd37aacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd376acb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd36eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd35eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd33eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd3feacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd27eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd17eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xd77eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xdb7eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xc37eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0xf37eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0x937eacb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(0, 0x537eacb7u32), near_jump_descs(), near_jump_descs()[0])) by (compute); }
proof fn near_jump_word_1() { assert(!process_shape_ok(near_jump().update(1, 0xb3420ef6u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420ef5u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420ef3u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420effu32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420ee7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420ed7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420eb7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420e77u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420ff7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420cf7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3420af7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb34206f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3421ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3422ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3424ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3428ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3430ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3400ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3460ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb34a0ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3520ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3620ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3020ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb3c20ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb2420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb1420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xb7420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xbb420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xa3420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0x93420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0xf3420ef7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(1, 0x33420ef7u32), near_jump_descs(), near_jump_descs()[0])) by (compute); }
proof fn near_jump_word_2() { assert(!process_shape_ok(near_jump().update(2, 0xd25202f6u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25202f5u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25202f3u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25202ffu32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25202e7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25202d7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25202b7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd2520277u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25203f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25200f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25206f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd2520af7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25212f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25222f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25242f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25282f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25302f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25002f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25602f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd25a02f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd24202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd27202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd21202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd2d202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd35202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd05202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xd65202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xda5202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xc25202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0xf25202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0x925202f7u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(2, 0x525202f7u32), near_jump_descs(), near_jump_descs()[0])) by (compute); }
proof fn near_jump_word_3() { assert(!process_shape_ok(near_jump().update(3, 0xd61f02e1u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f02e2u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f02e4u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f02e8u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f02f0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f02c0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f02a0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f0260u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f03e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f00e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f06e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f0ae0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f12e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f22e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f42e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61f82e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61e02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61d02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61b02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd61702e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd60f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd63f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd65f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd69f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd71f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd41f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xd21f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xde1f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xc61f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0xf61f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0x961f02e0u32), near_jump_descs(), near_jump_descs()[0]) && !process_shape_ok(near_jump().update(3, 0x561f02e0u32), near_jump_descs(), near_jump_descs()[0])) by (compute); }
spec fn near_linked_jump() -> Seq<u32> { seq![0xd37eacb7u32, 0xb3420ef7u32, 0xd25202f7u32, 0xd280003eu32, 0xf2a0081eu32, 0xf2c0001eu32, 0xd61f02e0u32] }
spec fn near_linked_jump_descs() -> Seq<ProcessDesc> { seq![ProcessDesc::Jump { j: 0, n: 5, link: true }] }
proof fn near_linked_jump_described() { assert(process_described(near_linked_jump(), near_linked_jump_descs())) by (compute); }
proof fn near_linked_jump_word_0() { assert(!process_shape_ok(near_linked_jump().update(0, 0xd37eacb6u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eacb5u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eacb3u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eacbfu32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eaca7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eac97u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eacf7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eac37u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eadb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eaeb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37ea8b7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37ea4b7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37ebcb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37e8cb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37eecb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37e2cb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37facb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37cacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd37aacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd376acb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd36eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd35eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd33eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd3feacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd27eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd17eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xd77eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xdb7eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xc37eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0xf37eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0x937eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(0, 0x537eacb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0])) by (compute); }
proof fn near_linked_jump_word_1() { assert(!process_shape_ok(near_linked_jump().update(1, 0xb3420ef6u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420ef5u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420ef3u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420effu32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420ee7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420ed7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420eb7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420e77u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420ff7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420cf7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3420af7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb34206f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3421ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3422ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3424ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3428ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3430ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3400ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3460ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb34a0ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3520ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3620ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3020ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb3c20ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb2420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb1420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xb7420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xbb420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xa3420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0x93420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0xf3420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(1, 0x33420ef7u32), near_linked_jump_descs(), near_linked_jump_descs()[0])) by (compute); }
proof fn near_linked_jump_word_2() { assert(!process_shape_ok(near_linked_jump().update(2, 0xd25202f6u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25202f5u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25202f3u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25202ffu32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25202e7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25202d7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25202b7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd2520277u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25203f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25200f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25206f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd2520af7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25212f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25222f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25242f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25282f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25302f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25002f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25602f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd25a02f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd24202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd27202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd21202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd2d202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd35202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd05202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xd65202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xda5202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xc25202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0xf25202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0x925202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(2, 0x525202f7u32), near_linked_jump_descs(), near_linked_jump_descs()[0])) by (compute); }
proof fn near_linked_jump_word_6() { assert(!process_shape_ok(near_linked_jump().update(6, 0xd61f02e1u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f02e2u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f02e4u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f02e8u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f02f0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f02c0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f02a0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f0260u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f03e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f00e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f06e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f0ae0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f12e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f22e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f42e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61f82e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61e02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61d02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61b02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd61702e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd60f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd63f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd65f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd69f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd71f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd41f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xd21f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xde1f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xc61f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0xf61f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0x961f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0]) && !process_shape_ok(near_linked_jump().update(6, 0x561f02e0u32), near_linked_jump_descs(), near_linked_jump_descs()[0])) by (compute); }
spec fn near_switch() -> Seq<u32> { seq![0x39400002u32, 0x8b020821u32, 0x10000077u32, 0x8b226af7u32, 0xd61f02e0u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32, 0x00000000u32] }
spec fn near_switch_descs() -> Seq<ProcessDesc> { seq![ProcessDesc::Switch { j: 0, t: 2, k: 1 }, ProcessDesc::Stop { j: 5 }, ProcessDesc::Stop { j: 6 }, ProcessDesc::Stop { j: 7 }, ProcessDesc::Stop { j: 8 }, ProcessDesc::Stop { j: 9 }, ProcessDesc::Stop { j: 10 }, ProcessDesc::Stop { j: 11 }, ProcessDesc::Stop { j: 12 }, ProcessDesc::Stop { j: 13 }, ProcessDesc::Stop { j: 14 }, ProcessDesc::Stop { j: 15 }, ProcessDesc::Stop { j: 16 }, ProcessDesc::Stop { j: 17 }, ProcessDesc::Stop { j: 18 }, ProcessDesc::Stop { j: 19 }, ProcessDesc::Stop { j: 20 }, ProcessDesc::Stop { j: 21 }, ProcessDesc::Stop { j: 22 }, ProcessDesc::Stop { j: 23 }, ProcessDesc::Stop { j: 24 }, ProcessDesc::Stop { j: 25 }, ProcessDesc::Stop { j: 26 }, ProcessDesc::Stop { j: 27 }, ProcessDesc::Stop { j: 28 }, ProcessDesc::Stop { j: 29 }, ProcessDesc::Stop { j: 30 }, ProcessDesc::Stop { j: 31 }, ProcessDesc::Stop { j: 32 }, ProcessDesc::Stop { j: 33 }, ProcessDesc::Stop { j: 34 }, ProcessDesc::Stop { j: 35 }, ProcessDesc::Stop { j: 36 }, ProcessDesc::Stop { j: 37 }, ProcessDesc::Stop { j: 38 }, ProcessDesc::Stop { j: 39 }, ProcessDesc::Stop { j: 40 }, ProcessDesc::Stop { j: 41 }, ProcessDesc::Stop { j: 42 }, ProcessDesc::Stop { j: 43 }, ProcessDesc::Stop { j: 44 }, ProcessDesc::Stop { j: 45 }, ProcessDesc::Stop { j: 46 }, ProcessDesc::Stop { j: 47 }, ProcessDesc::Stop { j: 48 }, ProcessDesc::Stop { j: 49 }, ProcessDesc::Stop { j: 50 }, ProcessDesc::Stop { j: 51 }, ProcessDesc::Stop { j: 52 }, ProcessDesc::Stop { j: 53 }, ProcessDesc::Stop { j: 54 }, ProcessDesc::Stop { j: 55 }, ProcessDesc::Stop { j: 56 }, ProcessDesc::Stop { j: 57 }, ProcessDesc::Stop { j: 58 }, ProcessDesc::Stop { j: 59 }, ProcessDesc::Stop { j: 60 }, ProcessDesc::Stop { j: 61 }, ProcessDesc::Stop { j: 62 }, ProcessDesc::Stop { j: 63 }, ProcessDesc::Stop { j: 64 }, ProcessDesc::Stop { j: 65 }, ProcessDesc::Stop { j: 66 }, ProcessDesc::Stop { j: 67 }, ProcessDesc::Stop { j: 68 }, ProcessDesc::Stop { j: 69 }, ProcessDesc::Stop { j: 70 }, ProcessDesc::Stop { j: 71 }, ProcessDesc::Stop { j: 72 }, ProcessDesc::Stop { j: 73 }, ProcessDesc::Stop { j: 74 }, ProcessDesc::Stop { j: 75 }, ProcessDesc::Stop { j: 76 }, ProcessDesc::Stop { j: 77 }, ProcessDesc::Stop { j: 78 }, ProcessDesc::Stop { j: 79 }, ProcessDesc::Stop { j: 80 }, ProcessDesc::Stop { j: 81 }, ProcessDesc::Stop { j: 82 }, ProcessDesc::Stop { j: 83 }, ProcessDesc::Stop { j: 84 }, ProcessDesc::Stop { j: 85 }, ProcessDesc::Stop { j: 86 }, ProcessDesc::Stop { j: 87 }, ProcessDesc::Stop { j: 88 }, ProcessDesc::Stop { j: 89 }, ProcessDesc::Stop { j: 90 }, ProcessDesc::Stop { j: 91 }, ProcessDesc::Stop { j: 92 }, ProcessDesc::Stop { j: 93 }, ProcessDesc::Stop { j: 94 }, ProcessDesc::Stop { j: 95 }, ProcessDesc::Stop { j: 96 }, ProcessDesc::Stop { j: 97 }, ProcessDesc::Stop { j: 98 }, ProcessDesc::Stop { j: 99 }, ProcessDesc::Stop { j: 100 }, ProcessDesc::Stop { j: 101 }, ProcessDesc::Stop { j: 102 }, ProcessDesc::Stop { j: 103 }, ProcessDesc::Stop { j: 104 }, ProcessDesc::Stop { j: 105 }, ProcessDesc::Stop { j: 106 }, ProcessDesc::Stop { j: 107 }, ProcessDesc::Stop { j: 108 }, ProcessDesc::Stop { j: 109 }, ProcessDesc::Stop { j: 110 }, ProcessDesc::Stop { j: 111 }, ProcessDesc::Stop { j: 112 }, ProcessDesc::Stop { j: 113 }, ProcessDesc::Stop { j: 114 }, ProcessDesc::Stop { j: 115 }, ProcessDesc::Stop { j: 116 }, ProcessDesc::Stop { j: 117 }, ProcessDesc::Stop { j: 118 }, ProcessDesc::Stop { j: 119 }, ProcessDesc::Stop { j: 120 }, ProcessDesc::Stop { j: 121 }, ProcessDesc::Stop { j: 122 }, ProcessDesc::Stop { j: 123 }, ProcessDesc::Stop { j: 124 }, ProcessDesc::Stop { j: 125 }, ProcessDesc::Stop { j: 126 }, ProcessDesc::Stop { j: 127 }, ProcessDesc::Stop { j: 128 }, ProcessDesc::Stop { j: 129 }, ProcessDesc::Stop { j: 130 }, ProcessDesc::Stop { j: 131 }, ProcessDesc::Stop { j: 132 }, ProcessDesc::Stop { j: 133 }, ProcessDesc::Stop { j: 134 }, ProcessDesc::Stop { j: 135 }, ProcessDesc::Stop { j: 136 }, ProcessDesc::Stop { j: 137 }, ProcessDesc::Stop { j: 138 }, ProcessDesc::Stop { j: 139 }, ProcessDesc::Stop { j: 140 }, ProcessDesc::Stop { j: 141 }, ProcessDesc::Stop { j: 142 }, ProcessDesc::Stop { j: 143 }, ProcessDesc::Stop { j: 144 }, ProcessDesc::Stop { j: 145 }, ProcessDesc::Stop { j: 146 }, ProcessDesc::Stop { j: 147 }, ProcessDesc::Stop { j: 148 }, ProcessDesc::Stop { j: 149 }, ProcessDesc::Stop { j: 150 }, ProcessDesc::Stop { j: 151 }, ProcessDesc::Stop { j: 152 }, ProcessDesc::Stop { j: 153 }, ProcessDesc::Stop { j: 154 }, ProcessDesc::Stop { j: 155 }, ProcessDesc::Stop { j: 156 }, ProcessDesc::Stop { j: 157 }, ProcessDesc::Stop { j: 158 }, ProcessDesc::Stop { j: 159 }, ProcessDesc::Stop { j: 160 }, ProcessDesc::Stop { j: 161 }, ProcessDesc::Stop { j: 162 }, ProcessDesc::Stop { j: 163 }, ProcessDesc::Stop { j: 164 }, ProcessDesc::Stop { j: 165 }, ProcessDesc::Stop { j: 166 }, ProcessDesc::Stop { j: 167 }, ProcessDesc::Stop { j: 168 }, ProcessDesc::Stop { j: 169 }, ProcessDesc::Stop { j: 170 }, ProcessDesc::Stop { j: 171 }, ProcessDesc::Stop { j: 172 }, ProcessDesc::Stop { j: 173 }, ProcessDesc::Stop { j: 174 }, ProcessDesc::Stop { j: 175 }, ProcessDesc::Stop { j: 176 }, ProcessDesc::Stop { j: 177 }, ProcessDesc::Stop { j: 178 }, ProcessDesc::Stop { j: 179 }, ProcessDesc::Stop { j: 180 }, ProcessDesc::Stop { j: 181 }, ProcessDesc::Stop { j: 182 }, ProcessDesc::Stop { j: 183 }, ProcessDesc::Stop { j: 184 }, ProcessDesc::Stop { j: 185 }, ProcessDesc::Stop { j: 186 }, ProcessDesc::Stop { j: 187 }, ProcessDesc::Stop { j: 188 }, ProcessDesc::Stop { j: 189 }, ProcessDesc::Stop { j: 190 }, ProcessDesc::Stop { j: 191 }, ProcessDesc::Stop { j: 192 }, ProcessDesc::Stop { j: 193 }, ProcessDesc::Stop { j: 194 }, ProcessDesc::Stop { j: 195 }, ProcessDesc::Stop { j: 196 }, ProcessDesc::Stop { j: 197 }, ProcessDesc::Stop { j: 198 }, ProcessDesc::Stop { j: 199 }, ProcessDesc::Stop { j: 200 }, ProcessDesc::Stop { j: 201 }, ProcessDesc::Stop { j: 202 }, ProcessDesc::Stop { j: 203 }, ProcessDesc::Stop { j: 204 }, ProcessDesc::Stop { j: 205 }, ProcessDesc::Stop { j: 206 }, ProcessDesc::Stop { j: 207 }, ProcessDesc::Stop { j: 208 }, ProcessDesc::Stop { j: 209 }, ProcessDesc::Stop { j: 210 }, ProcessDesc::Stop { j: 211 }, ProcessDesc::Stop { j: 212 }, ProcessDesc::Stop { j: 213 }, ProcessDesc::Stop { j: 214 }, ProcessDesc::Stop { j: 215 }, ProcessDesc::Stop { j: 216 }, ProcessDesc::Stop { j: 217 }, ProcessDesc::Stop { j: 218 }, ProcessDesc::Stop { j: 219 }, ProcessDesc::Stop { j: 220 }, ProcessDesc::Stop { j: 221 }, ProcessDesc::Stop { j: 222 }, ProcessDesc::Stop { j: 223 }, ProcessDesc::Stop { j: 224 }, ProcessDesc::Stop { j: 225 }, ProcessDesc::Stop { j: 226 }, ProcessDesc::Stop { j: 227 }, ProcessDesc::Stop { j: 228 }, ProcessDesc::Stop { j: 229 }, ProcessDesc::Stop { j: 230 }, ProcessDesc::Stop { j: 231 }, ProcessDesc::Stop { j: 232 }, ProcessDesc::Stop { j: 233 }, ProcessDesc::Stop { j: 234 }, ProcessDesc::Stop { j: 235 }, ProcessDesc::Stop { j: 236 }, ProcessDesc::Stop { j: 237 }, ProcessDesc::Stop { j: 238 }, ProcessDesc::Stop { j: 239 }, ProcessDesc::Stop { j: 240 }, ProcessDesc::Stop { j: 241 }, ProcessDesc::Stop { j: 242 }, ProcessDesc::Stop { j: 243 }, ProcessDesc::Stop { j: 244 }, ProcessDesc::Stop { j: 245 }, ProcessDesc::Stop { j: 246 }, ProcessDesc::Stop { j: 247 }, ProcessDesc::Stop { j: 248 }, ProcessDesc::Stop { j: 249 }, ProcessDesc::Stop { j: 250 }, ProcessDesc::Stop { j: 251 }, ProcessDesc::Stop { j: 252 }, ProcessDesc::Stop { j: 253 }, ProcessDesc::Stop { j: 254 }, ProcessDesc::Stop { j: 255 }, ProcessDesc::Stop { j: 256 }, ProcessDesc::Stop { j: 257 }, ProcessDesc::Stop { j: 258 }, ProcessDesc::Stop { j: 259 }, ProcessDesc::Stop { j: 260 }] }
proof fn near_switch_described() { assert(process_described(near_switch(), near_switch_descs())) by (compute); }
proof fn near_switch_word_2() { assert(!process_shape_ok(near_switch().update(2, 0x10000076u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000075u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000073u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x1000007fu32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000067u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000057u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000037u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x100000f7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000177u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000277u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000477u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10000877u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10001077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10002077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10004077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10008077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10010077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10020077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10040077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10080077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10100077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10200077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10400077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x10800077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x11000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x12000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x14000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x18000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x00000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x30000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x50000077u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(2, 0x90000077u32), near_switch_descs(), near_switch_descs()[0])) by (compute); }
proof fn near_switch_word_3() { assert(!process_shape_ok(near_switch().update(3, 0x8b226af6u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226af5u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226af3u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226affu32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226ae7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226ad7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226ab7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226a77u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226bf7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b2268f7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b226ef7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b2262f7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b227af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b224af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b222af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b22eaf7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b236af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b206af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b266af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b2a6af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b326af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b026af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8b626af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8ba26af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8a226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x89226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x8f226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x83226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x9b226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0xab226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0xcb226af7u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(3, 0x0b226af7u32), near_switch_descs(), near_switch_descs()[0])) by (compute); }
proof fn near_switch_word_4() { assert(!process_shape_ok(near_switch().update(4, 0xd61f02e1u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f02e2u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f02e4u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f02e8u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f02f0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f02c0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f02a0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f0260u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f03e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f00e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f06e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f0ae0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f12e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f22e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f42e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61f82e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61e02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61d02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61b02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd61702e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd60f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd63f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd65f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd69f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd71f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd41f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xd21f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xde1f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xc61f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0xf61f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0x961f02e0u32), near_switch_descs(), near_switch_descs()[0]) && !process_shape_ok(near_switch().update(4, 0x561f02e0u32), near_switch_descs(), near_switch_descs()[0])) by (compute); }

} // verus!
