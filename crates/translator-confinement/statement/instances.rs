//! DEFINITIONS WITH A CASE EACH WAY. A definition that only a theorem's conclusion names could be made `true` unseen,
//! and the theorem would then say nothing; one that only a hypothesis names could be made `false` unseen. Each
//! definition that no other proof holds in a direction has here a case it does not hold of (the theorems and
//! witnesses.rs give the cases it holds of) or a case it holds of.

use super::*;
use super::access::registers;
use super::compose::in_slot_tables;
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

/// THE SLOT TABLE IS ITS BYTES AND NO OTHER: its first and last byte are in it, the bytes either side are not.
pub proof fn lemma_in_table_is_the_slot_table(a: Allowed)
    requires
        0 < slot_table(a),
        slot_table(a) + SLOT_TABLE_BYTES < 0x1_0000_0000_0000_0000,
    ensures
        in_table(a, slot_table(a) as u64),
        in_table(a, (slot_table(a) + SLOT_TABLE_BYTES - 1) as u64),
        !in_table(a, (slot_table(a) - 1) as u64),
        !in_table(a, (slot_table(a) + SLOT_TABLE_BYTES) as u64),
{
}

/// THE GUEST REGISTERS THE ACCESS PIECES NAME: a load into x2 through x1 and a store of x24 are among them; a load into
/// x24 or x28, which hold the window's base and the frame, and a base of x31 are not.
pub proof fn lemma_registers_named(store: bool)
    ensures
        registers(1, 2, store),
        registers(1, 24, true),
        registers(1, 28, true),
        !registers(1, 24, false),
        !registers(1, 28, false),
        !registers(31, 2, store),
        !registers(1, 32, store),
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
