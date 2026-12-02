//! THE HOST-PROCESS WAY, STATED (FOR-THE-NATIVE-TRACK.md section 9). Its pieces are proven confined by its own rule of
//! blocks where they are described (process_compose.rs `process_described_is_confined`).
//!
//! `Way::Process` runs each guest process as a host process of its own: its code keeps x18 (the count), x23 (the
//! scratch) and x28 (the register page) from the guest (way.rs `withheld`), calls the floor's entries at
//! `PROCESS_ENTRIES` and exits through the slot table at `PROCESS_SLOTS`. Its memory is the host process's: the code
//! cuts no access to a window, so the memory clause of [`is_confined`] has no counterpart the words could show; it is
//! the host kernel's page tables, which hold only this guest. What the words must still show is stated here: no system
//! call, x28 kept, no unlisted register changed, and every next instruction in the piece or at one of this way's exits.
//!
//! The interrupt bound of this way has no look in its executor (the stub resends its stop every 100 ms, stub.rs:31);
//! its code carries the same looks as the in-process way's (carry.rs `look` writes them for `Way::Process` too, at the
//! thread page's byte 248), so its bound is statement.rs's `guest_since_look` with `looks_at`, once its pieces are
//! described.

use super::*;

verus! {

broadcast use super::meaning::lemma_branch_to_low;

/// The floor's first entry in a host process (way.rs `PROCESS_ENTRIES`), each entry 16 bytes.
pub const PROCESS_ENTRIES: u64 = 0x2000_0000_0010;
/// The process way's slot table: four bytes for each guest address below 2^44 (way.rs `PROCESS_REACH_BITS`).
pub const PROCESS_SLOT_TABLE_BYTES: u64 = 0x4000_0000_0000;

/// One of the floor's entries in a host process.
pub open spec fn is_process_entry(pc: u64) -> bool {
    PROCESS_ENTRIES <= pc && (pc as int) < PROCESS_ENTRIES as int + 4096
        && (pc as int - PROCESS_ENTRIES as int) % (FLOOR_ENTRY_BYTES as int) == 0
}

/// An exit of the process way: one of the floor's entries in a host process, or its slot table.
pub open spec fn is_exit_process(pc: u64) -> bool {
    ||| is_process_entry(pc)
    ||| PROCESS_SLOTS <= pc && (pc as int) < PROCESS_SLOTS as int + PROCESS_SLOT_TABLE_BYTES as int
}

/// One step of the process way stays confined: no system call, no unlisted register changed, x28 keeps the register
/// page (`a.frame`), and the run ends or goes on in the sequence or at an exit of this way. No clause on its accesses.
pub open spec fn confined_step_process(a: Allowed, before: Machine, s: Stepped) -> bool {
    &&& !s.system_call
    &&& s.after.unlisted == before.unlisted
    &&& s.after.x.len() == 31 && s.after.x[frame_register()] as int == a.frame
    &&& (s.after.ended || in_sequence(a, s.after.pc) || is_exit_process(s.after.pc))
}

/// The process way's entry rule: the run sets x28 to the register page and enters at the first instruction.
pub open spec fn entered_process(a: Allowed, m: Machine) -> bool {
    &&& m.x.len() == 31
    &&& m.x[frame_register()] as int == a.frame
    &&& m.pc as int == a.code
    &&& !m.ended
}

/// THE STATEMENT FOR THE PROCESS WAY: from every machine its entry rule allows and after every number of steps, the
/// next step stays confined as this way can be.
pub open spec fn is_confined_process(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed) -> bool {
    &&& a.length == instructions.len() * 4
    &&& forall|start: Machine, n: nat|
        #![trigger run(step, instructions, a, start, n)]
        entered_process(a, start) && runs(a, run(step, instructions, a, start, n)) ==> {
        let now = run(step, instructions, a, start, n);
        confined_step_process(a, now, step(now, word_at(instructions, a, now.pc)))
    }
}

/// The guest instructions a run of piece `p` has begun since its last look, inside the piece: one where it is entered,
/// one again where a step reaches a look in the code ([`looks_at`]), and one more at every other step onto a word where
/// an execution of one begins ([`begins_at`]).
pub open spec fn process_since_look(step: spec_fn(Machine, u32) -> Stepped, p: Piece, start: Machine, n: nat) -> nat
    decreases n,
{
    if n == 0 {
        1
    } else {
        let before = run(step, p.instructions, p.a, start, (n - 1) as nat);
        let after = step(before, word_at(p.instructions, p.a, before.pc)).after;
        if runs(p.a, before) && runs(p.a, after) && looks_at(p, (after.pc as int - p.a.code) / 4) {
            1
        } else if runs(p.a, before) && runs(p.a, after) && begins_at(p, (after.pc as int - p.a.code) / 4) {
            process_since_look(step, p, start, (n - 1) as nat) + 1
        } else {
            process_since_look(step, p, start, (n - 1) as nat)
        }
    }
}

/// THE PROCESS WAY'S INTERRUPT BOUND INSIDE A PIECE: from every machine its entry rule allows, while the run stays in
/// the piece, at most `bound` guest instructions are begun since its last look. Across pieces it needs a look where a
/// piece is entered, which this way's executor does not make (its slots are linked to pieces, its stop is a signal).
pub open spec fn process_looks_within(step: spec_fn(Machine, u32) -> Stepped, p: Piece, bound: nat) -> bool {
    forall|start: Machine, n: nat|
        #![trigger run(step, p.instructions, p.a, start, n)]
        entered_process(p.a, start) && runs(p.a, run(step, p.instructions, p.a, start, n))
            ==> process_since_look(step, p, start, n) <= bound
}

/// The first step of `[word, udf]` from the toy's start is not confined as the process way can be, so neither is
/// the output: the clauses that remain carry weight.
proof fn refused_in_process_at_first_step(word: u32)
    requires
        !confined_step_process(super::plants::place(), super::plants::start(), super::plants::semantics(super::plants::start(), word)),
    ensures
        !is_confined_process(super::plants::toy(), seq![word, super::plants::UDF], super::plants::place()),
{
    let step = super::plants::toy();
    let a = super::plants::place();
    let m = super::plants::start();
    let instructions = seq![word, super::plants::UDF];
    assert(step(m, word) == super::plants::semantics(m, word));
    assert(entered_process(a, m));
    assert(run(step, instructions, a, m, 0) == m);
    assert(word_at(instructions, a, m.pc) == word);
    assert(runs(a, run(step, instructions, a, m, 0)));
}

proof fn a_system_call_is_refused_in_process()
    ensures
        !is_confined_process(super::plants::toy(), seq![super::plants::SVC, super::plants::UDF], super::plants::place()),
{
    refused_in_process_at_first_step(super::plants::SVC);
}

proof fn a_write_of_the_page_register_is_refused_in_process()
    ensures
        !is_confined_process(super::plants::toy(), seq![super::plants::WRITE_X28, super::plants::UDF], super::plants::place()),
{
    assert(super::plants::semantics(super::plants::start(), super::plants::WRITE_X28).after.x[frame_register()] == 0);
    refused_in_process_at_first_step(super::plants::WRITE_X28);
}

proof fn a_write_of_an_unlisted_register_is_refused_in_process()
    ensures
        !is_confined_process(super::plants::toy(), seq![super::plants::SET_DIT, super::plants::UDF], super::plants::place()),
{
    assert(super::plants::semantics(super::plants::start(), super::plants::SET_DIT).after.unlisted.0 == 1);
    refused_in_process_at_first_step(super::plants::SET_DIT);
}

proof fn a_branch_out_of_the_sequence_is_refused_in_process()
    ensures
        !is_confined_process(super::plants::toy(), seq![super::plants::BRANCH_PAST, super::plants::UDF], super::plants::place()),
{
    refused_in_process_at_first_step(super::plants::BRANCH_PAST);
}

/// The process way's exits are the floor's entries and its slot table and nothing else: the first and last entry and
/// the table's first and last byte are exits; the entry before the first, the word after the last, a word between two
/// entries, and the bytes just below and just past the table are not.
proof fn the_process_way_s_exits_are_its_entries_and_slot_table_alone()
    ensures
        is_exit_process(PROCESS_ENTRIES),
        is_exit_process((PROCESS_ENTRIES + 4096 - 16) as u64),
        !is_exit_process((PROCESS_ENTRIES - 16) as u64),
        !is_exit_process((PROCESS_ENTRIES + 4096) as u64),
        !is_exit_process((PROCESS_ENTRIES + 4) as u64),
        is_exit_process(PROCESS_SLOTS),
        is_exit_process((PROCESS_SLOTS + PROCESS_SLOT_TABLE_BYTES - 1) as u64),
        !is_exit_process((PROCESS_SLOTS - 1) as u64),
        !is_exit_process((PROCESS_SLOTS + PROCESS_SLOT_TABLE_BYTES) as u64),
{
}

} // verus!
