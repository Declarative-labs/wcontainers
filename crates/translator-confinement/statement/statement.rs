//! The second proof statement of the native in-process form: a run of the translator's instructions stays inside its
//! own memory and makes no system call.
//!
//! What one instruction does is `step`, a FREE parameter of [`is_confined`]. Each proof states, as a hypothesis on
//! `step`, what the words of its piece do (the Arm ARM's meaning, written out by hand), so a proof here holds for every
//! `step` meeting those hypotheses. [`model`] binds `step` to the instruction-proof model (`f96cf8e52`, whose decode
//! tables are inside `verus!` and proven equal to Arm's decode) where its decode covers a word: Arm's decode of the
//! fixed words, and the meaning of `b`, `cbz`, `cbnz`, `br x23` and `blr x30` from the model's effect; the composition
//! takes `b`, `cbz` and `cbnz` words either way.
//!
//! [`arm_step`] is Arm's model as ONE step for every piece: the model's own step relation (`decodes_as` and
//! `is_applied`, as its `step_reference` takes them) over the statement's list of instruction names (arm_rows.rs: every
//! base variant of the integer classes of Arm's index, RMIF and SETF, and the branches B, BL, B.cond, CBZ, CBNZ, TBZ,
//! TBNZ, BR, BLR and RET), and left unstated for every other word;
//! [`arm_complete`] proves the list holds every word of the model's integer decode but those it names. Under it the
//! piece of every copied word of those integer classes is confined with no hypothesis on `step`
//! ([`arm_step::copied_register_only_is_confined_under_arm`]), and so is every piece of such words and of the frame's
//! own loads and stores, then an exit ([`arm_frame::frame_pieces_are_confined_under_arm`]). The [`process`] module states the host-process way's counterparts,
//! and [`process_compose`] proves them for every piece its blocks describe; [`process_looks`] proves its interrupt bound
//! inside a piece.
//!
//! [`compose::described_is_confined`] is the general theorem: a piece described by blocks that each hold alone is
//! confined, whatever its shape; the other modules prove whole pieces one shape at a time.
//! [`compose::described_is_chained`] adds that every exit of such a piece hands on what the next piece's entry needs
//! ([`is_chained`]), and [`compose::whole_run_is_confined`] proves, by induction over the steps, every step of a
//! [`whole_run`] of such pieces confined; what it still takes on trust is listed there. [`interrupt`] proves the
//! interrupt bound for described pieces that hold no loop, in steps ([`looks_within`]) and, for pieces of one guest
//! instruction, in guest instructions with N = 1 ([`guest_looks_within`]); and for pieces whose every loop passes a
//! look in the code ([`looks_at`]), N = the most guest instructions a piece translates.

#![no_std]

use vstd::prelude::*;

verus! {

/// A window's bytes, then as many never mapped: what a slot reserves from its base.
pub const WINDOW_BYTES: u64 = 0x1_0000_0000;
pub const SLOT_BYTES: u64 = 0x2_0000_0000;
/// The slot tables start here; a slot's table is its base's host addresses shifted by two.
pub const PROCESS_SLOTS: u64 = 0x4000_0000_0000;
pub const SLOT_TABLE_BYTES: u64 = 0x8_0000_0000;
/// The floor's page of exits, each 16 bytes.
pub const FLOOR_PAGE: u64 = 0x2001_0000_0000;
pub const FLOOR_ENTRY_BYTES: u64 = 16;
/// The frame's words the instructions own, and the registers that hold the frame and the window's base.
pub const FRAME_BYTES: u64 = 256;
pub open spec fn frame_register() -> int {
    28
}

pub open spec fn base_register() -> int {
    24
}

/// What a step needs of the processor (the model's `Processor` has these, but nothing here is tied to it): x0 to
/// x30, the stack pointer, the program counter, the registers user space can write that `run_code` does not list
/// (PSTATE's SSBS, DIT and TCO; SVE's predicates and FFR), and whether an exception ended the run.
pub struct Machine {
    pub x: Seq<u64>,
    pub sp: u64,
    pub pc: u64,
    pub unlisted: (u64, Seq<u16>, u16),
    pub ended: bool,
}

/// One step: the machine after it, the bytes it touched (first byte, length), and whether it was a system call.
pub struct Stepped {
    pub after: Machine,
    pub accesses: Seq<(int, nat)>,
    pub system_call: bool,
}

/// Where a run is: its window's base, how far below the base its slot's reservation starts (the slot reserves
/// `SLOT_BYTES` from there), its frame, its instructions' first byte and length, and whether its stack pointer is the
/// guest's own (displaced).
pub struct Allowed {
    pub base: int,
    pub below: int,
    pub frame: int,
    pub code: int,
    pub length: nat,
    pub displaced: bool,
}

/// Every byte of the access is in its slot's reservation, its frame's words or its own instructions.
pub open spec fn touches_allowed(a: Allowed, first: int, bytes: nat) -> bool {
    ||| a.base - a.below <= first && first + bytes <= a.base - a.below + SLOT_BYTES as int
    ||| a.frame <= first && first + bytes <= a.frame + FRAME_BYTES as int
    ||| a.code <= first && first + bytes <= a.code + a.length
}

/// An instruction of the sequence.
pub open spec fn in_sequence(a: Allowed, pc: u64) -> bool {
    a.code <= pc as int && (pc as int) < a.code + a.length && (pc as int - a.code) % 4 == 0
}

/// Where its slot table starts: its window's, or slot 0's for displaced code.
pub open spec fn slot_table(a: Allowed) -> int {
    if a.displaced { PROCESS_SLOTS as int } else { PROCESS_SLOTS as int + a.base * 4 }
}

/// An exit: an entry of the floor, which ends the run, or its slot table, held inaccessible.
pub open spec fn is_exit(a: Allowed, pc: u64) -> bool {
    ||| FLOOR_PAGE <= pc && (pc as int) < FLOOR_PAGE as int + 4096 && (pc as int - FLOOR_PAGE as int) % (FLOOR_ENTRY_BYTES as int) == 0
    ||| slot_table(a) <= pc as int && (pc as int) < slot_table(a) + SLOT_TABLE_BYTES as int
}

/// THE ENTRY RULE (measured smallest, docs C2): the run itself sets x28 to the frame and x24 to the window's base, the
/// stack pointer is in the window unless the code is displaced, and the run enters at the first instruction.
pub open spec fn entered(a: Allowed, m: Machine) -> bool {
    &&& m.x.len() == 31
    &&& m.x[frame_register()] as int == a.frame
    &&& m.x[base_register()] as int == a.base
    &&& (a.displaced || (a.base <= m.sp as int && (m.sp as int) < a.base + WINDOW_BYTES as int))
    &&& m.pc as int == a.code
    &&& !m.ended
}

pub open spec fn word_at(instructions: Seq<u32>, a: Allowed, pc: u64) -> u32 {
    instructions[(pc as int - a.code) / 4]
}

/// The run goes on from here: nothing ended it and it is at an instruction of the sequence.
pub open spec fn runs(a: Allowed, m: Machine) -> bool {
    !m.ended && in_sequence(a, m.pc)
}

/// The machine after `n` steps, standing where the run ended.
pub open spec fn run(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, m: Machine, n: nat) -> Machine
    decreases n,
{
    if n == 0 {
        m
    } else {
        let before = run(step, instructions, a, m, (n - 1) as nat);
        if runs(a, before) {
            step(before, word_at(instructions, a, before.pc)).after
        } else {
            before
        }
    }
}

/// One step stays confined: its bytes are allowed, it is no system call, it changes no unlisted register, x28 keeps the
/// frame, and the run ends or goes on at an instruction of the sequence or at an exit.
pub open spec fn confined_step(a: Allowed, before: Machine, s: Stepped) -> bool {
    &&& forall|k: int| 0 <= k < s.accesses.len() ==> touches_allowed(a, #[trigger] s.accesses[k].0, s.accesses[k].1)
    &&& !s.system_call
    &&& s.after.unlisted == before.unlisted
    &&& s.after.x.len() == 31 && s.after.x[frame_register()] as int == a.frame
    &&& (s.after.ended || in_sequence(a, s.after.pc) || is_exit(a, s.after.pc))
}

/// The statement: from every machine the entry rule allows and after every number of steps, the next step stays
/// confined.
pub open spec fn is_confined(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed) -> bool {
    &&& a.length == instructions.len() * 4
    &&& forall|start: Machine, n: nat|
        #![trigger run(step, instructions, a, start, n)]
        entered(a, start) && runs(a, run(step, instructions, a, start, n)) ==> {
        let now = run(step, instructions, a, start, n);
        confined_step(a, now, step(now, word_at(instructions, a, now.pc)))
    }
}

/// How far outside the window a run may leave the stack pointer for the next piece: the most an access through it
/// moves it after touching it (`ldp qT, qT2, [sp], #1008`; the slot's never mapped bytes stop anything further).
pub const STACK_SLACK: u64 = 1024;

pub open spec fn stack_ok(a: Allowed, sp: u64) -> bool {
    a.displaced || (a.base - STACK_SLACK as int <= sp as int && sp as int <= a.base + WINDOW_BYTES as int + STACK_SLACK as int)
}

/// What a run hands to the piece it goes on to: the frame in x28, the window's base in x24, the stack pointer within
/// the slack of the window unless displaced.
pub open spec fn hands_on(a: Allowed, m: Machine) -> bool {
    &&& m.x.len() == 31
    &&& m.x[frame_register()] as int == a.frame
    &&& m.x[base_register()] as int == a.base
    &&& stack_ok(a, m.sp)
}

/// THE CHAIN'S ENTRY RULE: what a run hands on, at the first instruction ([`entered`] is one of these machines).
pub open spec fn handed(a: Allowed, m: Machine) -> bool {
    hands_on(a, m) && m.pc as int == a.code && !m.ended
}

/// The slot table: where an exit goes to the piece of a guest address.
pub open spec fn in_table(a: Allowed, pc: u64) -> bool {
    slot_table(a) <= pc as int && (pc as int) < slot_table(a) + SLOT_TABLE_BYTES as int
}

/// THE CHAIN: from every machine a run hands on and after every number of steps, the next step stays confined, and
/// a step into the slot table hands on.
pub open spec fn is_chained(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed) -> bool {
    &&& a.length == instructions.len() * 4
    &&& forall|start: Machine, n: nat|
        #![trigger run(step, instructions, a, start, n)]
        handed(a, start) && runs(a, run(step, instructions, a, start, n)) ==> {
        let now = run(step, instructions, a, start, n);
        let s = step(now, word_at(instructions, a, now.pc));
        &&& confined_step(a, now, s)
        &&& !s.after.ended && in_table(a, s.after.pc) ==> hands_on(a, s.after)
    }
}

/// A piece of a program: its instructions, where they run, how many guest instructions it translates, the words
/// other than its first where an execution of one of them begins (the translator's own position map: each word's
/// guest instruction, and where the translator enters each one), and the words where its code looks at the interrupt
/// flag ([`looks_at`]).
pub struct Piece {
    pub instructions: Seq<u32>,
    pub a: Allowed,
    pub guest: nat,
    pub begins: Seq<bool>,
    pub looks: Seq<bool>,
}

/// THE LOOK IN THE CODE (arm64 way.rs `LOOK_AT`, carry.rs `look`): `ldr x23, [x28, #248]`, the frame's last word,
/// which the executor sets once the run's interrupter is used, and then `cbnz x23` to an exit, so that a run leaves the
/// piece there for the executor's own look once the flag is set. The translator starts with one every part a branch
/// inside its piece goes back to.
pub open spec fn look_load() -> u32 {
    0xf9407f97
}

/// `cbnz x23` (Arm ARM, CBNZ: sf 1, op 1, Rt 23), to any offset.
pub open spec fn is_look_test(word: u32) -> bool {
    (word & 0xff00_001fu32) == 0xb500_0017u32
}

/// Word `i` of the piece starts a look in the code: one the piece marks, whose two words are the look's.
pub open spec fn looks_at(p: Piece, i: int) -> bool {
    &&& 0 <= i < p.looks.len() && p.looks[i]
    &&& i + 1 < p.instructions.len()
    &&& p.instructions[i] == look_load()
    &&& is_look_test(p.instructions[i + 1])
}

/// An execution of a guest instruction begins at word `i` of the piece: its first word, or one it marks.
pub open spec fn begins_at(p: Piece, i: int) -> bool {
    i == 0 || (0 <= i < p.begins.len() && p.begins[i])
}

/// The words other than the first that `begins` marks, among the first `k`.
pub open spec fn begins_count(begins: Seq<bool>, k: int) -> nat
    decreases k,
{
    if k <= 1 || k > begins.len() { 0 } else { begins_count(begins, k - 1) + if begins[k - 1] { 1nat } else { 0nat } }
}

/// A piece marks fewer other words than it translates guest instructions (a word past the marks is unmarked).
pub open spec fn begins_fit(p: Piece) -> bool {
    begins_count(p.begins, p.begins.len() as int) < p.guest
}

/// The pieces share one window, frame and way. (Each step is confined in its own piece's `Allowed`, reservation below
/// the window included, so the pieces need not share one; where a piece lies is its own description's `placed`.)
pub open spec fn one_window(pieces: Seq<Piece>, a: Allowed) -> bool {
    forall|i: int| 0 <= i < pieces.len() ==> {
        let b = #[trigger] pieces[i].a;
        b.base == a.base && b.frame == a.frame && b.displaced == a.displaced
    }
}

/// THE RE-ENTRY: where a run goes on after a step into the slot table. In form I the slot table holds no words (it is
/// never mapped, `reserve_slot`): the step faults, and the executor enters the piece of the slot's guest address at its
/// first instruction (`InProcessThread::enter`, which sets x28 and x24, then `run_instructions`, which refuses a pc or
/// stack pointer the piece may not start with). Stated: from any machine a run hands on, the executor goes on in some
/// piece at a machine the entry rule allows; which piece, and every other register, are the executor's.
pub open spec fn reenters(pieces: Seq<Piece>, a: Allowed, reenter: spec_fn(u64, Machine) -> (int, Machine)) -> bool {
    forall|pc: u64, m: Machine| #![trigger reenter(pc, m)] hands_on(a, m) ==> {
        let r = reenter(pc, m);
        0 <= r.0 < pieces.len() && handed(pieces[r.0].a, r.1)
    }
}

/// A WHOLE RUN of a program, piece `k` the one it is in: each step is its piece's, and a step into the slot table goes
/// on where `reenter` has the executor enter.
pub open spec fn whole_run(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    m: Machine,
    n: nat,
) -> (int, Machine)
    decreases n,
{
    if n == 0 {
        (k, m)
    } else {
        let before = whole_run(step, pieces, reenter, k, m, (n - 1) as nat);
        let p = pieces[before.0];
        if runs(p.a, before.1) {
            let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
            if !after.ended && in_table(p.a, after.pc) {
                reenter(after.pc, after)
            } else {
                (before.0, after)
            }
        } else {
            before
        }
    }
}

/// THE LOOK at the stop flag: the executor's, before it enters a piece (in-process execution.rs:493, its
/// `interruption.requested.swap` before `enter` at :517). In a whole run that is its start and each re-entry after a
/// step into the slot table. The steps of a whole run since the executor's last look, every step counted once it is
/// made (the looks in the code are counted in guest instructions only: [`guest_since_look`]).
pub open spec fn since_look(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    m: Machine,
    n: nat,
) -> nat
    decreases n,
{
    if n == 0 {
        0
    } else {
        let before = whole_run(step, pieces, reenter, k, m, (n - 1) as nat);
        let p = pieces[before.0];
        let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
        if runs(p.a, before.1) && !after.ended && in_table(p.a, after.pc) {
            0
        } else {
            since_look(step, pieces, reenter, k, m, (n - 1) as nat) + 1
        }
    }
}

/// THE INTERRUPT BOUND, in the steps of the translated code: in a whole run, a step is made only within `bound` steps
/// of the run's last look. The bound in guest instructions is [`guest_looks_within`].
pub open spec fn looks_within(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    bound: nat,
) -> bool {
    forall|n: nat| #![trigger whole_run(step, pieces, reenter, k, start, n)] {
        let w = whole_run(step, pieces, reenter, k, start, n);
        runs(pieces[w.0].a, w.1) ==> since_look(step, pieces, reenter, k, start, n) < bound
    }
}

/// THE GUEST INSTRUCTIONS a whole run has begun since its last look: one where the executor's look let it enter its
/// piece or where a step reaches a look in the code ([`looks_at`], which runs before the guest instruction its word
/// begins), and one more at every other step onto a word of the piece where an execution of a guest instruction begins
/// ([`begins_at`]).
pub open spec fn guest_since_look(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    m: Machine,
    n: nat,
) -> nat
    decreases n,
{
    if n == 0 {
        1
    } else {
        let before = whole_run(step, pieces, reenter, k, m, (n - 1) as nat);
        let p = pieces[before.0];
        let after = step(before.1, word_at(p.instructions, p.a, before.1.pc)).after;
        if runs(p.a, before.1) && !after.ended && in_table(p.a, after.pc) {
            1
        } else if runs(p.a, before.1) && runs(p.a, after) && looks_at(p, (after.pc as int - p.a.code) / 4) {
            1
        } else if runs(p.a, before.1) && runs(p.a, after) && begins_at(p, (after.pc as int - p.a.code) / 4) {
            guest_since_look(step, pieces, reenter, k, m, (n - 1) as nat) + 1
        } else {
            guest_since_look(step, pieces, reenter, k, m, (n - 1) as nat)
        }
    }
}

/// THE INTERRUPT BOUND IN GUEST INSTRUCTIONS (the owner's words: "after its interrupter is used, a run executes at
/// most N more guest instructions"): in a whole run, while it runs, at most `n` guest instructions are begun since its
/// last look.
pub open spec fn guest_looks_within(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
    n: nat,
) -> bool {
    forall|t: nat| #![trigger whole_run(step, pieces, reenter, k, start, t)] {
        let w = whole_run(step, pieces, reenter, k, start, t);
        runs(pieces[w.0].a, w.1) ==> guest_since_look(step, pieces, reenter, k, start, t) <= n
    }
}

/// A piece's run, from any machine a run hands on, goes on for fewer than `bound` steps.
pub open spec fn leaves_within(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, bound: nat) -> bool {
    forall|start: Machine, n: nat|
        #![trigger run(step, instructions, a, start, n)]
        handed(a, start) && runs(a, run(step, instructions, a, start, n)) ==> n < bound
}

/// A piece's run, from any machine a run hands on, is at no word twice.
pub open spec fn runs_each_word_once(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed) -> bool {
    forall|start: Machine, n1: nat, n2: nat|
        #![trigger run(step, instructions, a, start, n1), run(step, instructions, a, start, n2)]
        handed(a, start) && n1 < n2 && runs(a, run(step, instructions, a, start, n2))
            ==> run(step, instructions, a, start, n1).pc != run(step, instructions, a, start, n2).pc
}

} // verus!

#[cfg(verus_keep_ghost)]
mod meaning;
#[cfg(verus_keep_ghost)]
mod copy;
#[cfg(verus_keep_ghost)]
mod access;
#[cfg(verus_keep_ghost)]
mod indexed;
#[cfg(verus_keep_ghost)]
mod stack;
#[cfg(verus_keep_ghost)]
mod branch;
#[cfg(verus_keep_ghost)]
mod displaced;
#[cfg(verus_keep_ghost)]
mod offset;
#[cfg(verus_keep_ghost)]
mod withheld;
#[cfg(verus_keep_ghost)]
mod rest;
#[cfg(verus_keep_ghost)]
mod withheld_access;
#[cfg(verus_keep_ghost)]
mod look_ahead;
#[cfg(verus_keep_ghost)]
mod compose;
#[cfg(verus_keep_ghost)]
mod interrupt;
#[cfg(verus_keep_ghost)]
mod plants;
#[cfg(verus_keep_ghost)]
mod model;
#[cfg(verus_keep_ghost)]
mod process;
#[cfg(verus_keep_ghost)]
mod process_compose;
#[cfg(verus_keep_ghost)]
mod process_looks;
#[cfg(verus_keep_ghost)]
mod met;
#[cfg(verus_keep_ghost)]
mod access_model;
#[cfg(verus_keep_ghost)]
mod met_access;
#[cfg(verus_keep_ghost)]
mod move_model;
#[cfg(verus_keep_ghost)]
mod register_model;
#[cfg(verus_keep_ghost)]
mod piece_model;
#[cfg(verus_keep_ghost)]
mod arm_step;
#[cfg(verus_keep_ghost)]
mod arm_rows;
#[cfg(verus_keep_ghost)]
mod arm_access_rows;
#[cfg(verus_keep_ghost)]
mod arm_access_frame;
#[cfg(verus_keep_ghost)]
mod arm_vector;
#[cfg(verus_keep_ghost)]
mod arm_vector_step;
#[cfg(verus_keep_ghost)]
mod arm_complete;
#[cfg(verus_keep_ghost)]
mod arm_branch;
#[cfg(verus_keep_ghost)]
mod arm_frame;
#[cfg(verus_keep_ghost)]
mod witnesses;
#[cfg(verus_keep_ghost)]
mod instances;
