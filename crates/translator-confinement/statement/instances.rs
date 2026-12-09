//! WHAT DEFINITIONS SAY, FOR EVERY CASE. A definition that only a theorem's conclusion names could be made weaker
//! unseen, and the theorem would then say less; one that only a hypothesis names could be made stronger unseen. Each
//! definition that no other proof holds in a direction is read here in the statement's own terms for every value it
//! takes, so that any change to it fails a proof (cases at chosen values would let a change that avoids them pass).
//! The bounds' reading is interrupt.rs's (`lemma_looked_within`, `lemma_guest_looked_within`, and `ranked_leaves`,
//! which takes its words' bound from `runs_each_word_once`); the marks' is met_access.rs's
//! (`lemma_marks_agree_says_each`); the unlisted registers' is arm_step.rs's (`lemma_stepped_from_reads_the_model`,
//! `lemma_listed_step_keeps_each_unlisted`).

use super::*;
use super::access::registers;
use super::compose::{in_slot_tables, placed};
use super::met::calls;
use super::met_access::mark_agrees;
use super::access_model::{lemma_field, register_at};
use wcontainers_processor_architecture_arm64::operand::{OperandAccess, RegisterWidth};

verus! {

/// THE INTERRUPT BOUNDS COUNT THE FIRST STEP: from a machine its piece runs at, a whole run keeps within no bound of 0
/// steps, and within no bound of 0 guest instructions, of its last look (the look before the first step lets one guest
/// instruction begin).
pub proof fn lemma_look_bounds_count_the_first_step(
    step: spec_fn(Machine, u32) -> Stepped,
    pieces: Seq<Piece>,
    reenter: spec_fn(u64, Machine) -> (int, Machine),
    k: int,
    start: Machine,
)
    requires
        runs(pieces[k].a, start),
    ensures
        !looks_within(step, pieces, reenter, k, start, 0),
        !guest_looks_within(step, pieces, reenter, k, start, 0),
{
    assert(whole_run(step, pieces, reenter, k, start, 0) == (k, start));
    assert(since_look(step, pieces, reenter, k, start, 0) == 0);
    assert(guest_since_look(step, pieces, reenter, k, start, 0) == 1);
}

/// The step of `b .` at every word: the machine stays as it is.
pub open spec fn stays_put() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| Stepped { after: m, accesses: Seq::empty(), system_call: false }
}

/// A RUN THAT STAYS AT ITS FIRST WORD RUNS A WORD TWICE: from a machine a run hands on, `b .` at every word is no
/// piece whose run is at each word once.
pub proof fn lemma_a_loop_runs_a_word_twice(instructions: Seq<u32>, a: Allowed, start: Machine)
    requires
        handed(a, start),
        runs(a, start),
    ensures
        !runs_each_word_once(stays_put(), instructions, a),
{
    assert(run(stays_put(), instructions, a, start, 0) == start);
    assert(run(stays_put(), instructions, a, start, 1) == start);
}

/// THE SLOT TABLE IS EVERY EXIT BUT THE FLOOR'S: at every address, a step goes into the slot table, where the chain
/// asks that it hands on, exactly where it reaches an exit ([`is_exit`]) outside the floor's page.
pub proof fn lemma_in_table_is_the_exits_past_the_floor(a: Allowed, pc: u64)
    requires
        slot_table(a) >= FLOOR_PAGE + 4096,
    ensures
        in_table(a, pc) == (is_exit(a, pc) && !(FLOOR_PAGE <= pc && (pc as int) < FLOOR_PAGE as int + 4096)),
{
}

/// EVERY SLOT TABLE IS IN THE SLOT TABLES: each byte of the slot table of every placed piece is.
pub proof fn lemma_slot_table_in_slot_tables(a: Allowed, instructions: Seq<u32>, pc: u64)
    requires
        placed(a, instructions),
        in_table(a, pc),
    ensures
        in_slot_tables(pc as int, 1),
{
}

/// A LOOK IN THE CODE IS EXACTLY ITS TWO WORDS WHERE THE PIECE MARKS ONE, at every word of every piece: `ldr x23, [x28,
/// #248]` (LDR (immediate, unsigned offset, 64 bits): imm12 31, Rn 28, Rt 23: 0xf9407f97), then a `cbnz x23` (CBNZ: sf 1,
/// op 1, Rt 23: 0xb5000017 under the mask 0xff00001f).
pub proof fn lemma_looks_at_is_the_two_words(p: Piece, i: int)
    ensures
        looks_at(p, i) == (0 <= i < p.looks.len() && p.looks[i] && i + 1 < p.instructions.len() && p.instructions[i] == 0xf940_7f97u32
            && p.instructions[i + 1] & 0xff00_001fu32 == 0xb500_0017u32),
{
}

/// THE PROCESS WAY'S FLOOR ENTRIES ARE ITS 256 ENTRIES, at every address: each one of process_compose.rs
/// `process_entry`, from entry 1 (way.rs `PROCESS_ENTRIES`) to entry 256, the end of its page.
pub proof fn lemma_process_entries_are_the_floors(pc: u64)
    ensures
        super::process::is_process_entry(pc) == exists|code: int| 1 <= code <= 256 && pc == #[trigger] super::process_compose::process_entry(code),
{
    if super::process::is_process_entry(pc) {
        let code = (pc as int - 0x2000_0000_0000int) / 16;
        assert(pc == super::process_compose::process_entry(code));
    }
}

/// THE PROCESS WAY'S EXITS, at every address: one of its 256 floor entries, or a byte of its slot table.
pub proof fn lemma_process_exits_are_entries_and_slots(pc: u64)
    ensures
        super::process::is_exit_process(pc) == ((exists|code: int| 1 <= code <= 256 && pc == #[trigger] super::process_compose::process_entry(code))
            || (0x4000_0000_0000 <= pc && pc < 0x8000_0000_0000)),
{
    lemma_process_entries_are_the_floors(pc);
}

/// WHAT [`is_confined`] GIVES A WHOLE RUN of its piece: from every machine the entry rule allows, after every number of
/// steps, x28 still holds the frame and the registers `run_instructions` does not list are as the run found them.
pub proof fn lemma_confined_run_keeps(step: spec_fn(Machine, u32) -> Stepped, instructions: Seq<u32>, a: Allowed, start: Machine, n: nat)
    requires
        is_confined(step, instructions, a),
        entered(a, start),
    ensures
        run(step, instructions, a, start, n).x.len() == 31,
        run(step, instructions, a, start, n).x[frame_register()] as int == a.frame,
        run(step, instructions, a, start, n).unlisted == start.unlisted,
    decreases n,
{
    if n > 0 {
        lemma_confined_run_keeps(step, instructions, a, start, (n - 1) as nat);
        let before = run(step, instructions, a, start, (n - 1) as nat);
        if runs(a, before) {
            assert(confined_step(a, before, step(before, word_at(instructions, a, before.pc))));
        }
    }
}

/// A byte from the first slot table's first byte to the last one's end.
pub open spec fn a_slot_table_byte(address: int) -> bool {
    PROCESS_SLOTS as int <= address && address < 2 * PROCESS_SLOTS + SLOT_TABLE_BYTES
}

/// AN ACCESS IS IN THE SLOT TABLES EXACTLY WHERE ONE OF ITS BYTES IS: for every first byte and every length of at least
/// one, some byte from `first` is a slot table's.
pub proof fn lemma_in_slot_tables_is_a_byte_in_them(first: int, bytes: nat)
    requires
        bytes >= 1,
    ensures
        in_slot_tables(first, bytes) == exists|i: int| 0 <= i < bytes && #[trigger] a_slot_table_byte(first + i),
{
    if in_slot_tables(first, bytes) {
        let i = if first >= PROCESS_SLOTS as int { 0 } else { PROCESS_SLOTS as int - first };
        assert(a_slot_table_byte(first + i));
    }
}

/// THE ACCESS PIECES NAME EVERY REGISTER BUT THE RUN'S OWN: any of x0 to x30 as base, and any register as the one
/// moved, but that a load writes neither the frame's register nor the window base's.
pub proof fn lemma_registers_are_all_but_the_runs(n: u32, t: u32, store: bool)
    ensures
        registers(n, t, store) == (n < 31 && t < 32 && (store || (t as int != frame_register() && t as int != base_register()))),
{
}

/// A SYSTEM CALL IS NO CONFINED STEP: the toy step met.rs gives the words no meaning allows is refused by every
/// confinement.
pub proof fn lemma_calls_is_refused(a: Allowed, m: Machine)
    ensures
        !confined_step(a, m, calls(m)),
{
}

/// THE SLOT TABLES ARE THEIR BYTES AND NO OTHER: slot 0's table's first and last byte are in them, the eight bytes
/// before it and the eight past the last window's table are not.
pub proof fn lemma_in_slot_tables_is_the_tables()
    ensures
        in_slot_tables(PROCESS_SLOTS as int, 1),
        in_slot_tables(2 * PROCESS_SLOTS as int + SLOT_TABLE_BYTES as int - 1, 1),
        !in_slot_tables(PROCESS_SLOTS as int - 8, 8),
        !in_slot_tables(2 * PROCESS_SLOTS as int + SLOT_TABLE_BYTES as int, 8),
{
}

/// A MARK IS CHECKED BOTH WAYS, register by register: x1 marked Written agrees with a step that writes x1 and not with
/// one that writes nothing; x1 marked Read agrees with a step that keeps it and not with one that changes it.
pub proof fn lemma_mark_agrees_both_ways(m: Machine, changed: Machine)
    requires
        m.x.len() == 31,
        changed == (Machine { x: m.x.update(1, (m.x[1] ^ 1u64) as u64), ..m }),
    ensures
        mark_agrees(register_at(0, RegisterWidth::Bits64, OperandAccess::Written), 1u32, m, changed, set![1int]),
        !mark_agrees(register_at(0, RegisterWidth::Bits64, OperandAccess::Written), 1u32, m, changed, Set::<int>::empty()),
        mark_agrees(register_at(0, RegisterWidth::Bits64, OperandAccess::Read), 1u32, m, m, Set::<int>::empty()),
        !mark_agrees(register_at(0, RegisterWidth::Bits64, OperandAccess::Read), 1u32, m, changed, Set::<int>::empty()),
{
    vstd::bits::lemma_low_bits_mask_values();
    assert((1u64 >> 0u64) & 0x1fu64 == 1u64) by (bit_vector);
    lemma_field(1u32, 0, 5, 0x1f, 1);
    let v = m.x[1];
    assert(v ^ 1u64 != v) by (bit_vector);
    assert(changed.x[1] != m.x[1]);
}

} // verus!
