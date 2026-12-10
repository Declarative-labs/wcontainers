//! ARM'S MODEL AS ONE STEP, THE MODEL'S OWN RELATION: [`arm_step`] takes a word to the first instruction of the
//! statement's list of names ([`listed`]: arm_rows.rs, then arm_access_rows.rs, then arm_vector.rs) that the model's `decodes_as` gives it,
//! and steps it by the model's `is_applied` on a chip that lacks the encodings of `lacking` and decides the loads' and
//! stores' open cases as `decided`, in any memory: the model's `step_reference` with that list. The operands, the
//! unallocated patterns, the operation and its effect are the model's (`listed_operands`, `listed_reserved`,
//! `decoded_documented`, `stated_effect`), and the machine after the step is read off the model's processor after it,
//! its system call included ([`stepped_from`]). The list names instructions only; arm_rows.rs's [`lemma_row`] proves,
//! row by row, the fixed bits, patterns and operands the proofs read are the model's own.
//!
//! WHAT IS WRITTEN HERE AND CHECKED AGAINST THE MODEL: the machine holds no memory, so the bytes a load or store
//! touches are read off the model's addressing (arm_access_frame.rs [`footprint`], through [`touched`]), and the
//! model's own step of every load and store row's word is proven to write no other byte and to read no other byte
//! ([`stays_in`], [`lemma_access_stays_in`]; what that means is [`lemma_access_ignores_outside`]). The machine's
//! unlisted registers are its own only where the model's step keeps them ([`keeps_unlisted`]); a step that changes one
//! leaves them changed ([`lemma_stepped_from_reads_the_model`]). An integer or branch row's step leaves memory as it
//! was and reads none ([`row_meaning`]).
//!
//! WHAT IT COVERS: the integer encoding classes of Arm's index (add/subtract, logical, move wide, bitfield, extract,
//! with carry, RMIF and SETF, conditional compare and select, data processing of one, two and three sources: every
//! listed variant of the integer family but the PSTATE flag writes), and the branches B, BL, B.cond, CBZ, CBNZ, TBZ, TBNZ,
//! BR, BLR and RET; and, in a table of their own, the loads, stores and prefetches of the load/store register classes
//! (unsigned immediate, unscaled immediate, immediate post- and pre-indexed, unprivileged, register offset but its
//! extended forms) and the load/store pair classes, with the bytes they touch read off the model's addressing
//! ([`touched`]); and, in a third table (arm_vector.rs), the instructions of the model's Advanced SIMD `simd` family
//! and its cryptography instructions that no other listed instruction shares a word with, whose every word the model
//! states. A word the list does not give an instruction is left unstated (`arbitrary`): a theorem about a piece
//! holding one proves nothing of it, as the model states no step for it. arm_complete.rs proves the integer rows
//! COMPLETE: every word the model's integer decode gives an operation holds a row, but the words Arm leaves unallocated
//! and the PSTATE flag writes, which it names.
//!
//! WHAT IS PROVEN: every piece the translator emits for a copied word of those integer classes that does not write the
//! frame's x28 (copy.rs [`copied`]: the word, then the exit to the next slot) is confined under this step, on every chip
//! that has MOVZ, MOVK and BR ([`copied_register_only_is_confined_under_arm`]), whatever the word's operation, registers,
//! immediates and width; and every piece of `b`s, floor calls and exits (arm_branch.rs
//! `branch_call_pieces_are_confined_under_arm`), on every chip that also has B, BLR and STR (immediate) and decides its
//! open cases, whatever the memory.
//!
//! WHAT IS TAKEN FROM THE LIST WITHOUT PROOF: that no listed instruction outside [`listed`] decodes a word of these
//! classes (the model's decode is a relation; its every-variant lemma is private to the model's crate). The rows are
//! every variant whose fixed bits share a word with the classes (the row script reads the whole list), and the model's
//! [`listed`] order decides between rows ([`lemma_first_decoded`]).

use super::*;
use super::meaning::*;
use super::copy::*;
use super::model::*;
use super::move_model::*;
use super::arm_rows::*;
use super::arm_access_rows::*;
use super::arm_vector::{vector_count, vector_fixed, vector_instruction};
use super::access::two_to_64;
use super::arm_access_frame::*;
use super::arm_frame::{frame_piece, frame_pieces_are_confined_under_arm, is_frame_access_word, is_frame_piece_word};
use super::branch::{movz_x30, movk_x30};
use super::register_model::{ADD_X0_X1_X2, ADD_X1_X1_X2_ROR, lemma_decode_more_adds, lemma_more_add_fields, lemma_model_add_lsl, model_add, add_operands};
use core::convert::Infallible;
use vstd::pervasive::arbitrary;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::{DocumentedOperation, Exception, Instruction, PagePermission, Processor};
use wcontainers_processor_architecture_arm64::branch::{BranchOperation, branch_effect, decoded_branch};
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::integer::{FlagSetting, IntegerOperation, decoded_integer, integer_effect, operands_read};
use wcontainers_processor_architecture_arm64::operand::{Operand, OperandAccess, RegisterThirtyOne, RegisterWidth};
use wcontainers_processor_architecture_arm64::integer::source_value;
use wcontainers_processor_architecture_arm64::step::{
    StatedEffect, chip_effect, completed, decided_choices, decodes_as, first_decoded, is_applied, is_loaded_or_stored,
    lacks, matches_any, operation_effect, raised, stated_applied, stated_effect,
};
use wcontainers_processor_architecture_arm64::LoadStoreChoices;
use wcontainers_processor_architecture_arm64::system_register::SystemRegisterChoices;
use wcontainers_processor_architecture_arm64::load_store::{
    LoadStoreOperation, decoded_load_store, load_store_outcome, only_registers_changed, register_view,
};

verus! {

broadcast use vstd::array::group_array_axioms;

/// THE STATEMENT'S LIST: the instructions of the integer and branch rows, then of the load and store rows
/// (arm_access_rows.rs), then of the vector entries (arm_vector.rs), in their order.
pub open spec fn listed() -> Seq<Instruction<Infallible>> {
    Seq::new((row_count() + access_count() + vector_count()) as nat, |j: int| listed_instruction(j))
}

/// The instruction at place `j` of [`listed`].
pub open spec fn listed_instruction(j: int) -> Instruction<Infallible> {
    if j < row_count() {
        row_instruction(j)
    } else if j < row_count() + access_count() {
        access_instruction(j - row_count())
    } else {
        vector_instruction(j - row_count() - access_count())
    }
}

/// The fixed bits at place `j` of [`listed`].
pub open spec fn listed_fixed(j: int) -> FixedBits {
    if j < row_count() {
        row_fixed(j)
    } else if j < row_count() + access_count() {
        access_fixed(j - row_count())
    } else {
        vector_fixed(j - row_count() - access_count())
    }
}

/// What the chip decides where the manual leaves it open: the loads' and stores' open cases, by their fixed bits (the
/// model's `decided`), and the values of its system registers where it states them (the model's `system`).
pub type Decided = (Seq<(FixedBits, LoadStoreChoices)>, Option<SystemRegisterChoices>);

/// The model's memory: each address's byte and permission (the processor-architecture interface's `Memory`).
pub type GuestMemory = spec_fn(u64) -> (u8, PagePermission);

/// Whether the model's step left the registers the machine calls unlisted as they were. (FPSR, like FPCR, NZCV and the
/// vector registers, is a register `run_instructions` lists: instructions may change it. No row writes it all the same:
/// [`lemma_row_after_keeps`].)
pub open spec fn keeps_unlisted(p: Processor<Infallible>, q: Processor<Infallible>) -> bool {
    &&& q.process_state_controls == p.process_state_controls
    &&& q.predicate_registers == p.predicate_registers
    &&& q.first_fault_register == p.first_fault_register
}

/// The machine's step read off the model's processor after it: x0 to x30, the stack pointer, the program counter, the
/// run ended by an exception (or already ended), a system call where the exception is SVC, and the unlisted registers
/// kept where the model kept them, with the bytes it touches.
pub open spec fn stepped_from(m: Machine, q: Processor<Infallible>, accesses: Seq<(int, nat)>) -> Stepped {
    Stepped {
        after: Machine {
            x: Seq::new(m.x.len(), |r: int| if r < 31 { q.general_purpose_registers@[r] } else { m.x[r] }),
            sp: q.stack_pointer,
            pc: q.program_counter,
            unlisted: if keeps_unlisted(processor_at(m), q) { m.unlisted } else { changed_unlisted(m.unlisted) },
            ended: m.ended || q.exception is Some,
        },
        accesses,
        system_call: q.exception matches Some(Exception::SupervisorCall { .. }),
    }
}

/// The unlisted registers after a step that changed one of them: the machine holds them only to say whether a step
/// kept them (`confined_step` asks that it did), so a value they never equal stands for every change.
pub open spec fn changed_unlisted(u: (u64, Seq<u16>, u16)) -> (u64, Seq<u16>, u16) {
    (u.0, u.1.push(0), u.2)
}

/// [`stepped_from`] READS THE MODEL'S PROCESSOR AFTER THE STEP, whatever that processor is: x0 to x30, the stack
/// pointer and the program counter are its own; the run has ended exactly where it raised an exception or had ended;
/// the step is a system call exactly where it raised SVC; and the machine's unlisted registers are as they were exactly
/// where its PSTATE controls, predicate registers and first fault register are those it started with.
pub proof fn lemma_stepped_from_reads_the_model(m: Machine, q: Processor<Infallible>, accesses: Seq<(int, nat)>)
    ensures
        ({
            let s = stepped_from(m, q, accesses);
            let p = processor_at(m);
            &&& s.after.x.len() == m.x.len()
            &&& forall|r: int| 0 <= r < 31 && r < m.x.len() ==> #[trigger] s.after.x[r] == q.general_purpose_registers@[r]
            &&& s.after.sp == q.stack_pointer && s.after.pc == q.program_counter
            &&& s.after.ended == (m.ended || q.exception is Some)
            &&& s.system_call == (q.exception matches Some(Exception::SupervisorCall { .. }))
            &&& s.accesses == accesses
            &&& (s.after.unlisted == m.unlisted) == (q.process_state_controls == p.process_state_controls
                && q.predicate_registers == p.predicate_registers && q.first_fault_register == p.first_fault_register)
        }),
{
    assert(changed_unlisted(m.unlisted).1.len() != m.unlisted.1.len());
}

/// EVERY STEP THE MODEL GIVES A ROW'S WORD KEEPS EACH UNLISTED REGISTER, from every processor in every memory: its
/// PSTATE controls, predicate registers and first fault register after the step are those before it. The model's step
/// is hidden here: this is read off only what the confinement proofs take from it ([`keeps_unlisted`], by
/// [`lemma_row_after_keeps`]'s rows and [`lemma_access_step`]), so those proofs need that definition's whole meaning.
pub proof fn lemma_listed_step_keeps_each_unlisted(
    lacking: Seq<FixedBits>,
    decided: Decided,
    p: Processor<Infallible>,
    memory: GuestMemory,
    w: u32,
    q: Processor<Infallible>,
    after: GuestMemory,
    j: int,
)
    requires
        0 <= j < row_count() + access_count(),
        w & listed_fixed(j).mask == listed_fixed(j).value,
        listed_step(lacking, decided, p, memory, w, q, after),
    ensures
        q.process_state_controls == p.process_state_controls,
        q.predicate_registers == p.predicate_registers,
        q.first_fault_register == p.first_fault_register,
{
    hide(listed_step);
    lemma_listed_step_keeps(lacking, decided, p, memory, w, q, after, j);
}

/// A row's step keeps the unlisted registers: an integer or branch row's by its one step ([`lemma_row_applied_unique`]),
/// a load and store row's by [`lemma_access_step`].
proof fn lemma_listed_step_keeps(
    lacking: Seq<FixedBits>,
    decided: Decided,
    p: Processor<Infallible>,
    memory: GuestMemory,
    w: u32,
    q: Processor<Infallible>,
    after: GuestMemory,
    j: int,
)
    requires
        0 <= j < row_count() + access_count(),
        w & listed_fixed(j).mask == listed_fixed(j).value,
        listed_step(lacking, decided, p, memory, w, q, after),
    ensures
        keeps_unlisted(p, q),
{
    hide(held_access);
    hide(operation_effect);
    if j < row_count() {
        lemma_first_decoded(w, j);
        lemma_row(j);
        assert(is_applied(lacking, decided.0, decided.1, row_instruction(j), p, memory, w, q, after));
        assert(row_applied(lacking, j, p, w, q));
        lemma_row_applied_unique(lacking, j, p, w, q);
    } else {
        lemma_access_step(lacking, decided, p, w, j - row_count(), memory, q, after);
    }
}

/// Whether the model's step of the word, on a chip that lacks the encodings of `lacking` and decides the open cases of
/// the loads and stores of `decided`, takes the processor `p` and the memory to `q` and `after_memory`: the first
/// instruction of [`listed`] the model's decode gives the word, applied by the model's `is_applied`.
pub open spec fn listed_step(
    lacking: Seq<FixedBits>,
    decided: Decided,
    p: Processor<Infallible>,
    memory: GuestMemory,
    w: u32,
    q: Processor<Infallible>,
    after_memory: GuestMemory,
) -> bool {
    match first_decoded(listed(), w, 0) {
        Some(i) => is_applied(lacking, decided.0, decided.1, i, p, memory, w, q, after_memory),
        None => false,
    }
}

/// The load and store row a word holds the fixed bits of, where one does (the rows are apart: [`lemma_listed_apart`]).
pub open spec fn held_access(w: u32) -> Option<int> {
    held_from(w, 0)
}

/// The first load and store row from `a` on whose fixed bits the word holds.
pub open spec fn held_from(w: u32, a: int) -> Option<int>
    decreases access_count() - a,
{
    if a < 0 || a >= access_count() {
        None
    } else if w & access_fixed(a).mask == access_fixed(a).value {
        Some(a)
    } else {
        held_from(w, a + 1)
    }
}

/// The operation the model's decode gives load and store row `a`.
pub open spec fn access_operation(a: int) -> LoadStoreOperation {
    decoded_load_store(access_fixed(a))->Some_0
}

/// THE BYTES A LOAD OR STORE ROW'S WORD REACHES, read off the model's addressing (arm_access_frame.rs [`footprint`]):
/// from the location its address names, the operation's bytes times the registers it moves; none for any other word.
/// The model's own step stays in them ([`lemma_access_stays_in`]).
pub open spec fn touched(p: Processor<Infallible>, w: u32) -> Seq<(int, nat)> {
    match held_access(w) {
        Some(a) => footprint(p, w, access_operands(a), access_operation(a)),
        None => Seq::empty(),
    }
}

/// WHETHER THE MODEL'S STEP OF THE WORD STAYS IN THE RANGES, from the processor `p`, in every memory: no step of it
/// writes a byte outside them, and two steps from memories holding the same bytes and permissions in them end in the
/// same processor, with memories holding the same in them (it reads no byte outside).
pub open spec fn stays_in(lacking: Seq<FixedBits>, decided: Decided, p: Processor<Infallible>, w: u32, ranges: Seq<(int, nat)>) -> bool {
    &&& forall|memory: GuestMemory, q: Processor<Infallible>, after: GuestMemory|
        #[trigger] listed_step(lacking, decided, p, memory, w, q, after) ==> kept_outside(ranges, memory, after)
    &&& forall|one: GuestMemory, q1: Processor<Infallible>, a1: GuestMemory, other: GuestMemory, q2: Processor<Infallible>, a2: GuestMemory|
        #![trigger listed_step(lacking, decided, p, one, w, q1, a1), listed_step(lacking, decided, p, other, w, q2, a2)]
        listed_step(lacking, decided, p, one, w, q1, a1) && listed_step(lacking, decided, p, other, w, q2, a2)
            && same_on(ranges, one, other) ==> q1 == q2 && same_on(ranges, a1, a2)
}

/// ARM'S MODEL AS ONE STEP on a chip that lacks the encodings of `lacking` and decides the loads' and stores' open
/// cases as `decided`: the model's step ([`listed_step`]) from the processor at the machine, in some memory (the
/// machine holds none: a proof about this step holds whatever the memory), touching [`touched`], which the model's
/// step of every load and store row's word stays in ([`lemma_access_stays_in`]; an integer or branch row's step leaves
/// memory as it was and reads none, [`row_meaning`]); unstated (any) where the list gives the word no instruction or
/// the chip leaves a load or store undecided.
pub open spec fn arm_step(lacking: Seq<FixedBits>, decided: Decided) -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| {
        let t = choose|t: (Processor<Infallible>, GuestMemory, GuestMemory)| listed_step(lacking, decided, processor_at(m), t.1, w, t.0, t.2);
        stepped_from(m, t.0, touched(processor_at(m), w))
    }
}

/// The model's load or store step of a load and store row's instruction (its `is_applied` where the chip has it and the
/// word holds no unallocated pattern): decided by the chip, and the model's `load_store_outcome` from the row's operands.
pub open spec fn access_applied(
    decided: Decided,
    a: int,
    before: Processor<Infallible>,
    memory: GuestMemory,
    w: u32,
    after: Processor<Infallible>,
    after_memory: GuestMemory,
) -> bool {
    &&& decided_choices(decided.0, access_fixed(a), 0) is Some
    &&& is_loaded_or_stored(
        load_store_outcome(before, memory, w, access_operands(a), decoded_load_store(access_fixed(a))->Some_0, decided_choices(decided.0, access_fixed(a), 0)->Some_0),
        before,
        memory,
        after,
        after_memory,
    )
}

/// A LOAD AND STORE ROW IS THE MODEL'S OWN: its `is_applied` is [`access_applied`] where the chip has it and the word
/// holds no unallocated pattern, else UNDEFINED, the memory left as it was. (That the model's decode gives the row's
/// instruction exactly the words holding its fixed bits is arm_access_rows.rs's [`lemma_access_decodes`].)
pub open spec fn access_meaning(a: int) -> bool {
    forall|lacking: Seq<FixedBits>, decided: Decided, before: Processor<Infallible>, memory: GuestMemory, w: u32, after: Processor<Infallible>, after_memory: GuestMemory|
        #[trigger] is_applied(lacking, decided.0, decided.1, access_instruction(a), before, memory, w, after, after_memory)
            == if !lacks(lacking, access_fixed(a), w) && !matches_any(access_reserved(a), w) {
                access_applied(decided, a, before, memory, w, after, after_memory)
            } else {
                after_memory == memory && after == raised(before, Exception::UndefinedInstruction)
            }
}

/// The operation the model's decode gives a row's fixed bits.
pub open spec fn row_operation(j: int) -> Option<DocumentedOperation> {
    if row_is_branch(j) {
        Some(DocumentedOperation::Branch(decoded_branch(row_fixed(j))->Some_0))
    } else {
        Some(DocumentedOperation::Integer(decoded_integer(row_fixed(j))->Some_0))
    }
}

/// What the model's `stated_effect` gives the row's instruction, from the row's operation and operands.
pub open spec fn row_effect(j: int, before: Processor<Infallible>, w: u32) -> Option<Result<StatedEffect, Exception>> {
    operation_effect(row_operation(j), false, row_operands(j), before, w)
}

/// THE ROW'S EFFECT, CASE BY CASE, as the model's `operation_effect` gives it: a branch row's the branch effect's
/// register write and target, an integer row's the integer effect's register write and flags; neither writes a vector
/// register or FPSR. (The proofs that need only these two cases read them here, with `operation_effect` closed.)
pub proof fn lemma_row_effect_cases(j: int, before: Processor<Infallible>, w: u32)
    requires
        0 <= j < row_count(),
    ensures
        row_effect(j, before, w) == if row_is_branch(j) {
            Some(match branch_effect(before, w, row_operands(j), decoded_branch(row_fixed(j))->Some_0) {
                Ok((write, target)) => Ok(StatedEffect { write, flags: None, target, opens_exclusive_monitor: false, vector: None, status: None, system: None }),
                Err(exception) => Err(exception),
            })
        } else {
            Some(match integer_effect(before, w, row_operands(j), decoded_integer(row_fixed(j))->Some_0) {
                Ok((write, flags)) => Ok(StatedEffect { write, flags, target: None, opens_exclusive_monitor: false, vector: None, status: None, system: None }),
                Err(exception) => Err(exception),
            })
        },
{
}

/// The model's `is_applied` of the row's instruction, from the row's fixed bits, patterns and effect.
/// (No row is a hint a chip without its feature runs: each row's instruction, lacked, is UNDEFINED; and the model
/// states every row's effect.)
pub open spec fn row_applied(lacking: Seq<FixedBits>, j: int, before: Processor<Infallible>, w: u32, after: Processor<Infallible>) -> bool {
    if lacks(lacking, row_fixed(j), w) || matches_any(row_reserved(j), w) {
        after == raised(before, Exception::UndefinedInstruction)
    } else {
        match row_effect(j, before, w)->Some_0 {
            Err(exception) => after == raised(before, exception),
            Ok(effect) => stated_applied(completed(before, effect), effect, after),
        }
    }
}

/// Rd<4:0>.
pub open spec fn rd_field() -> Field {
    Field { lowest_bit: 0, width: 5 }
}

/// Every register operand the list writes is Rd<4:0> (the model reads the last written one as the register written).
pub open spec fn writes_only_rd(operands: Seq<Operand>) -> bool
    decreases operands.len(),
{
    if operands.len() == 0 {
        true
    } else {
        &&& writes_only_rd(operands.drop_last())
        &&& match operands.last() {
            Operand::GeneralPurposeRegister { number, access: OperandAccess::Written, .. } => number == rd_field(),
            _ => true,
        }
    }
}

/// THE CHIP'S SYSTEM REGISTERS CHANGE NO ROW'S STEP: on every chip, the model's effect of an instruction other than MRS
/// and MSR (register and immediate) is its stated effect (the model's `chip_effect` reads the chip's system registers
/// for those alone).
pub proof fn lemma_chip_effect_is_stated(i: Instruction<Infallible>)
    requires
        !(i is Mrs),
        !(i is MsrRegister),
        !(i is MsrImmediate),
    ensures
        forall|system: Option<SystemRegisterChoices>, p: Processor<Infallible>, w: u32|
            #[trigger] chip_effect(system, i, p, w) == stated_effect(i, p, w),
{
}

/// A ROW IS THE MODEL'S OWN: in every memory and on every chip's choices for loads and stores, the model's `is_applied`
/// of its instruction is the row's step ([`row_applied`]) with the memory left as it was (so it reads none); an integer
/// row writes no register but Rd. (That the model's decode gives the row's instruction exactly the words holding its
/// fixed bits is arm_rows.rs's [`lemma_row_decodes`].)
pub open spec fn row_meaning(j: int) -> bool {
    let i = row_instruction(j);
    &&& forall|lacking: Seq<FixedBits>, decided: Decided, before: Processor<Infallible>, memory: GuestMemory, w: u32, after: Processor<Infallible>, after_memory: GuestMemory|
        #[trigger] is_applied(lacking, decided.0, decided.1, i, before, memory, w, after, after_memory)
            == (after_memory == memory && row_applied(lacking, j, before, w, after))
    &&& !row_is_branch(j) ==> writes_only_rd(row_operands(j))
}

/// A ROW'S STEP KEEPS THE REGISTERS THE MACHINE CALLS UNLISTED, AND FPSR: raising an exception and completing an
/// effect that writes no vector register and no FPSR both do.
pub proof fn lemma_row_after_keeps(lacking: Seq<FixedBits>, j: int, p: Processor<Infallible>, w: u32)
    requires
        0 <= j < row_count(),
    ensures
        keeps_unlisted(p, row_after(lacking, j, p, w)),
        row_after(lacking, j, p, w).floating_point_status == p.floating_point_status,
        !(row_after(lacking, j, p, w).exception matches Some(Exception::SupervisorCall { .. })),
{
}

/// Two patterns no word holds both of.
pub open spec fn apart(f: FixedBits, g: FixedBits) -> bool {
    f.mask & g.mask & (f.value ^ g.value) != 0
}

/// Pattern `k` of the list is apart from every pattern before `j`.
pub open spec fn apart_from_before(patterns: Seq<FixedBits>, k: int, j: int) -> bool
    decreases j,
{
    if j <= 0 {
        true
    } else {
        apart(patterns[j - 1], patterns[k]) && apart_from_before(patterns, k, j - 1)
    }
}

/// Every pattern before `n` is apart from every pattern before it.
pub open spec fn all_apart(patterns: Seq<FixedBits>, n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        apart_from_before(patterns, n - 1, n - 1) && all_apart(patterns, n - 1)
    }
}

/// The list of patterns is the rows' fixed bits, before `n`.
pub open spec fn patterns_agree(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        row_patterns()[n - 1] == row_fixed(n - 1) && patterns_agree(n - 1)
    }
}

pub proof fn lemma_patterns_agree(n: int, j: int)
    requires
        patterns_agree(n),
        0 <= j < n,
    ensures
        row_patterns()[j] == row_fixed(j),
    decreases n,
{
    if j < n - 1 {
        lemma_patterns_agree(n - 1, j);
    }
}

/// The rows are pairwise apart: no word holds two rows' fixed bits, so the list's order decides nothing.
pub proof fn lemma_rows_apart(j: int, k: int)
    requires
        0 <= j < k < row_count(),
    ensures
        apart(row_fixed(j), row_fixed(k)),
{
    assert(row_patterns().len() == row_count() && all_apart(row_patterns(), row_count()) && patterns_agree(row_count())) by (compute_only);
    lemma_all_apart(row_patterns(), row_count(), j, k);
    lemma_patterns_agree(row_count(), j);
    lemma_patterns_agree(row_count(), k);
}

proof fn lemma_all_apart(patterns: Seq<FixedBits>, n: int, j: int, k: int)
    requires
        all_apart(patterns, n),
        0 <= j < k < n,
    ensures
        apart(patterns[j], patterns[k]),
    decreases n,
{
    if k == n - 1 {
        lemma_apart_before(patterns, k, k, j);
    } else {
        lemma_all_apart(patterns, n - 1, j, k);
    }
}

pub proof fn lemma_apart_before(patterns: Seq<FixedBits>, k: int, n: int, j: int)
    requires
        apart_from_before(patterns, k, n),
        0 <= j < n,
    ensures
        apart(patterns[j], patterns[k]),
    decreases n,
{
    if j < n - 1 {
        lemma_apart_before(patterns, k, n - 1, j);
    }
}

/// A word holding one of two patterns that are apart does not hold the other.
pub proof fn lemma_apart_word(f: FixedBits, g: FixedBits, w: u32)
    requires
        apart(f, g),
        w & g.mask == g.value,
    ensures
        w & f.mask != f.value,
{
    let (fm, fv, gm, gv) = (f.mask, f.value, g.mask, g.value);
    assert(fm & gm & (fv ^ gv) != 0 && w & gm == gv ==> w & fm != fv) by (bit_vector);
}

/// A word holding the first of two patterns that are apart does not hold the second.
pub proof fn lemma_apart_word_first(f: FixedBits, g: FixedBits, w: u32)
    requires
        apart(f, g),
        w & f.mask == f.value,
    ensures
        w & g.mask != g.value,
{
    let (fm, fv, gm, gv) = (f.mask, f.value, g.mask, g.value);
    assert(fm & gm & (fv ^ gv) != 0 && w & fm == fv ==> w & gm != gv) by (bit_vector);
}

/// THE WORD'S INSTRUCTION: a word holding row `k`'s fixed bits decodes, by the list's order, as row `k`'s instruction.
pub proof fn lemma_first_decoded(w: u32, k: int)
    requires
        0 <= k < row_count(),
        w & row_fixed(k).mask == row_fixed(k).value,
    ensures
        first_decoded(listed(), w, 0) == Some(row_instruction(k)),
{
    lemma_first_from(w, k, 0);
}

proof fn lemma_first_from(w: u32, k: int, j: int)
    requires
        0 <= j <= k < row_count(),
        w & row_fixed(k).mask == row_fixed(k).value,
    ensures
        first_decoded(listed(), w, j) == Some(row_instruction(k)),
    decreases k - j,
{
    // The decode is known here only through the decode lemmas.
    hide(decodes_as);
    lemma_row_decodes(j);
    assert(listed()[j] == listed_instruction(j));
    if j < k {
        lemma_rows_apart(j, k);
        lemma_apart_word(row_fixed(j), row_fixed(k), w);
        assert(!decodes_as(w, row_instruction(j)));
        lemma_first_from(w, k, j + 1);
    } else {
        assert(decodes_as(w, row_instruction(j)));
    }
}

/// The next instruction's address, as the model's `finished` takes it (`wrapping_add`) and as the machine's steps write it.
pub proof fn lemma_next_pc(pc: u64)
    ensures
        pc.wrapping_add(4) == (pc + 4) as u64,
{
    if pc > 0xffff_ffff_ffff_fffbu64 {
        assert(((pc + 4) as u64) == ((pc - 0xffff_ffff_ffff_fffcu64) as u64)) by (bit_vector)
            requires
                pc > 0xffff_ffff_ffff_fffbu64;
    }
}

/// A seq of 31 is the view of the registers made from it.
pub proof fn lemma_registers_view(x: Seq<u64>)
    requires
        x.len() == 31,
    ensures
        registers_from(x, 31)@ == x,
{
    lemma_registers_from(x, 31);
    assert(registers_from(x, 31)@ =~= x);
}

/// The model's processor after an effect that writes no vector register and no FPSR: its registers and flags written
/// as the effect says, at the next instruction or the target.
pub open spec fn effect_after(before: Processor<Infallible>, effect: StatedEffect) -> Processor<Infallible> {
    let c = completed(before, effect);
    let registers = match effect.write {
        Some((number, value, _)) => if number < 31 { c.general_purpose_registers@.update(number as int, value) } else { c.general_purpose_registers@ },
        None => c.general_purpose_registers@,
    };
    Processor {
        general_purpose_registers: registers_from(registers, 31),
        stack_pointer: match effect.write {
            Some((number, value, thirty_one)) => if number >= 31 && thirty_one == RegisterThirtyOne::StackPointer { value } else { c.stack_pointer },
            None => c.stack_pointer,
        },
        condition_flags: match effect.flags {
            Some(flags) => flags,
            None => c.condition_flags,
        },
        ..c
    }
}

/// The model's processor after the effect is [`effect_after`], when the effect writes no vector register, no FPSR and
/// no system register.
pub proof fn lemma_effect_after(before: Processor<Infallible>, effect: StatedEffect)
    requires
        effect.vector is None,
        effect.status is None,
        effect.system is None,
    ensures
        stated_applied(completed(before, effect), effect, effect_after(before, effect)),
{
    let c = completed(before, effect);
    let q = effect_after(before, effect);
    let registers = match effect.write {
        Some((number, value, _)) => if number < 31 { c.general_purpose_registers@.update(number as int, value) } else { c.general_purpose_registers@ },
        None => c.general_purpose_registers@,
    };
    assert(c.general_purpose_registers@.len() == 31);
    lemma_registers_view(registers);
    assert(q == (Processor {
        general_purpose_registers: q.general_purpose_registers,
        stack_pointer: q.stack_pointer,
        condition_flags: q.condition_flags,
        ..Processor { vector_registers: q.vector_registers, ..c }
    }));
}

/// THE MODEL'S STEP OF A ROW'S WORD, case by case: where the chip lacks it, a hint that changes nothing or UNDEFINED;
/// else UNDEFINED where the word holds an unallocated pattern; else the effect, or UNDEFINED, the one exception the
/// model's integer and branch effects raise.
pub open spec fn row_after(lacking: Seq<FixedBits>, j: int, before: Processor<Infallible>, w: u32) -> Processor<Infallible> {
    if lacks(lacking, row_fixed(j), w) || matches_any(row_reserved(j), w) {
        raised(before, Exception::UndefinedInstruction)
    } else {
        match row_effect(j, before, w)->Some_0 {
            Err(_) => raised(before, Exception::UndefinedInstruction),
            Ok(effect) => effect_after(before, effect),
        }
    }
}

/// UNDER [`arm_step`] A ROW'S WORD IS THE ROW'S STEP: the step read off [`row_after`], touching no memory, which raises
/// no SVC and keeps the unlisted registers ([`lemma_row_after_keeps`]), whatever the chip's choices for loads and
/// stores.
pub proof fn lemma_arm_step_is_row(lacking: Seq<FixedBits>, decided: Decided, m: Machine, w: u32, k: int)
    requires
        0 <= k < row_count(),
        w & row_fixed(k).mask == row_fixed(k).value,
    ensures
        arm_step(lacking, decided)(m, w) == stepped_from(m, row_after(lacking, k, processor_at(m), w), Seq::empty()),
        !(row_after(lacking, k, processor_at(m), w).exception matches Some(Exception::SupervisorCall { .. })),
        keeps_unlisted(processor_at(m), row_after(lacking, k, processor_at(m), w)),
{
    // Which load and store row the word holds is known here only through its lemma, and the row's effect only by its
    // cases.
    hide(held_access);
    hide(operation_effect);
    lemma_row_effect_cases(k, processor_at(m), w);
    lemma_first_decoded(w, k);
    lemma_no_access_held(w, k);
    let p = processor_at(m);
    let q = row_after(lacking, k, p, w);
    if !lacks(lacking, row_fixed(k), w) && !matches_any(row_reserved(k), w) {
        match row_effect(k, p, w)->Some_0 {
            Ok(effect) => lemma_effect_after(p, effect),
            _ => {},
        }
    }
    let memory = arbitrary::<GuestMemory>();
    assert(row_applied(lacking, k, p, w, q));
    lemma_row(k);
    assert(listed_step(lacking, decided, p, memory, w, q, memory));
    let t = choose|t: (Processor<Infallible>, GuestMemory, GuestMemory)| listed_step(lacking, decided, p, t.1, w, t.0, t.2);
    assert(listed_step(lacking, decided, p, (q, memory, memory).1, w, (q, memory, memory).0, (q, memory, memory).2));
    assert(listed_step(lacking, decided, p, t.1, w, t.0, t.2));
    assert(row_applied(lacking, k, p, w, t.0));
    lemma_row_applied_unique(lacking, k, p, w, t.0);
    assert(touched(p, w) == Seq::<(int, nat)>::empty());
    assert(stepped_from(m, t.0, touched(p, w)).after.x =~= stepped_from(m, q, Seq::empty()).after.x);
}

/// A word holding an integer or branch row's fixed bits holds no load and store row's.
pub proof fn lemma_no_access_held(w: u32, k: int)
    requires
        0 <= k < row_count(),
        w & row_fixed(k).mask == row_fixed(k).value,
    ensures
        held_access(w) is None,
{
    lemma_none_held_from(w, k, 0);
}

proof fn lemma_none_held_from(w: u32, k: int, a: int)
    requires
        0 <= k < row_count(),
        w & row_fixed(k).mask == row_fixed(k).value,
        0 <= a,
    ensures
        held_from(w, a) is None,
    decreases access_count() - a,
{
    if a < access_count() {
        lemma_listed_apart(k, row_count() + a);
        lemma_apart_word_first(row_fixed(k), access_fixed(a), w);
        lemma_none_held_from(w, k, a + 1);
    }
}

/// The load and store row a word holds is the one it holds the fixed bits of.
pub proof fn lemma_held_access(w: u32, a: int)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
    ensures
        held_access(w) == Some(a),
{
    lemma_held_from(w, a, 0);
}

proof fn lemma_held_from(w: u32, a: int, b: int)
    requires
        0 <= b <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
    ensures
        held_from(w, b) == Some(a),
    decreases a - b,
{
    if b < a {
        lemma_listed_apart(row_count() + b, row_count() + a);
        lemma_apart_word(access_fixed(b), access_fixed(a), w);
        lemma_held_from(w, a, b + 1);
    }
}

/// The pattern `g` is apart from every pattern of the list before `n`.
pub open spec fn apart_from_all(patterns: Seq<FixedBits>, g: FixedBits, n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        apart(patterns[n - 1], g) && apart_from_all(patterns, g, n - 1)
    }
}

pub proof fn lemma_apart_from_all(patterns: Seq<FixedBits>, g: FixedBits, n: int, j: int)
    requires
        apart_from_all(patterns, g, n),
        0 <= j < n,
    ensures
        apart(patterns[j], g),
    decreases n,
{
    if j < n - 1 {
        lemma_apart_from_all(patterns, g, n - 1, j);
    }
}

/// Every load and store row before `n` is apart from every integer and branch row.
pub open spec fn accesses_apart_from_rows(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        apart_from_all(row_patterns(), access_patterns()[n - 1], row_count()) && accesses_apart_from_rows(n - 1)
    }
}

proof fn lemma_accesses_apart_from_rows(n: int, a: int)
    requires
        accesses_apart_from_rows(n),
        0 <= a < n,
    ensures
        apart_from_all(row_patterns(), access_patterns()[a], row_count()),
    decreases n,
{
    if a < n - 1 {
        lemma_accesses_apart_from_rows(n - 1, a);
    }
}

/// The list of patterns is the load and store rows' fixed bits, before `n`.
pub open spec fn access_patterns_agree(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        access_patterns()[n - 1] == access_fixed(n - 1) && access_patterns_agree(n - 1)
    }
}

pub proof fn lemma_access_patterns_agree(n: int, a: int)
    requires
        access_patterns_agree(n),
        0 <= a < n,
    ensures
        access_patterns()[a] == access_fixed(a),
    decreases n,
{
    if a < n - 1 {
        lemma_access_patterns_agree(n - 1, a);
    }
}

/// EVERY LOAD AND STORE ROW IS APART FROM EVERYTHING BEFORE IT IN [`listed`]: no word holds a load and store row's
/// fixed bits and an earlier instruction's (the integer and branch rows', or an earlier load and store row's).
pub proof fn lemma_listed_apart(j: int, k: int)
    requires
        0 <= j < k < row_count() + access_count(),
        row_count() <= k,
    ensures
        apart(listed_fixed(j), listed_fixed(k)),
{
    let a = k - row_count();
    assert(access_patterns().len() == access_count() && access_patterns_agree(access_count())) by (compute_only);
    lemma_access_patterns_agree(access_count(), a);
    if j < row_count() {
        assert(row_patterns().len() == row_count() && accesses_apart_from_rows(access_count()) && patterns_agree(row_count())) by (compute_only);
        lemma_accesses_apart_from_rows(access_count(), a);
        lemma_apart_from_all(row_patterns(), access_patterns()[a], row_count(), j);
        lemma_patterns_agree(row_count(), j);
    } else {
        assert(all_apart(access_patterns(), access_count())) by (compute_only);
        lemma_all_apart(access_patterns(), access_count(), j - row_count(), a);
        lemma_access_patterns_agree(access_count(), j - row_count());
    }
}

/// THE WORD'S INSTRUCTION, FOR A LOAD AND STORE ROW: a word holding load and store row `a`'s fixed bits decodes, by the
/// list's order, as its instruction.
pub proof fn lemma_first_decoded_access(w: u32, a: int)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
    ensures
        first_decoded(listed(), w, 0) == Some(access_instruction(a)),
{
    lemma_first_from_access(w, a, 0);
}

proof fn lemma_first_from_access(w: u32, a: int, j: int)
    requires
        0 <= a < access_count(),
        0 <= j <= row_count() + a,
        w & access_fixed(a).mask == access_fixed(a).value,
    ensures
        first_decoded(listed(), w, j) == Some(access_instruction(a)),
    decreases row_count() + a - j,
{
    // The decode is known here only through the decode lemmas.
    hide(decodes_as);
    let k = row_count() + a;
    if j < row_count() {
        lemma_row_decodes(j);
    } else {
        lemma_access_decodes(j - row_count());
    }
    assert(listed()[j] == listed_instruction(j));
    if j < k {
        lemma_listed_apart(j, k);
        lemma_apart_word(listed_fixed(j), listed_fixed(k), w);
        assert(!decodes_as(w, listed_instruction(j)));
        lemma_first_from_access(w, a, j + 1);
    } else {
        assert(decodes_as(w, access_instruction(a)));
    }
}

/// Every load and store row before `n` has an operation, a load, store or prefetch.
pub open spec fn accesses_framed(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        &&& decoded_load_store(access_fixed(n - 1)) is Some
        &&& is_framed_transfer(decoded_load_store(access_fixed(n - 1))->Some_0.transfer)
        &&& accesses_framed(n - 1)
    }
}

proof fn lemma_accesses_framed(n: int, a: int)
    requires
        accesses_framed(n),
        0 <= a < n,
    ensures
        decoded_load_store(access_fixed(a)) is Some,
        is_framed_transfer(access_operation(a).transfer),
    decreases n,
{
    if a < n - 1 {
        lemma_accesses_framed(n - 1, a);
    }
}

/// EVERY LOAD AND STORE ROW IS A LOAD, STORE OR PREFETCH, by the model's decode.
pub proof fn lemma_access_framed(a: int)
    requires
        0 <= a < access_count(),
    ensures
        decoded_load_store(access_fixed(a)) is Some,
        is_framed_transfer(access_operation(a).transfer),
{
    assert(accesses_framed(access_count())) by {
        reveal(decoded_load_store);
        assert(accesses_framed(access_count())) by (compute_only);
    }
    lemma_accesses_framed(access_count(), a);
}

/// The model's step of a load and store row's word, as its meaning gives it: UNDEFINED where the chip lacks it or the
/// word holds an unallocated pattern, else the chip's choices decided and the model's load or store outcome.
proof fn lemma_access_listed(lacking: Seq<FixedBits>, decided: Decided, p: Processor<Infallible>, w: u32, a: int)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
    ensures
        held_access(w) == Some(a),
        touched(p, w) == footprint(p, w, access_operands(a), access_operation(a)),
        is_framed_transfer(access_operation(a).transfer),
        forall|memory: GuestMemory, q: Processor<Infallible>, after: GuestMemory|
            #[trigger] listed_step(lacking, decided, p, memory, w, q, after)
                == if !lacks(lacking, access_fixed(a), w) && !matches_any(access_reserved(a), w) {
                    access_applied(decided, a, p, memory, w, q, after)
                } else {
                    after == memory && q == raised(p, Exception::UndefinedInstruction)
                },
{
    lemma_first_decoded_access(w, a);
    lemma_held_access(w, a);
    lemma_access(a);
    lemma_access_framed(a);
}

/// THE MODEL'S STEP OF A LOAD AND STORE ROW'S WORD, in one memory: it writes no byte outside [`touched`], raises no
/// SVC, and keeps the unlisted registers and FPSR (a load or store changes the general and vector registers, the stack
/// pointer and the exclusive monitor only, or raises an exception changing none).
pub proof fn lemma_access_step(
    lacking: Seq<FixedBits>,
    decided: Decided,
    p: Processor<Infallible>,
    w: u32,
    a: int,
    memory: GuestMemory,
    q: Processor<Infallible>,
    after: GuestMemory,
)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
        listed_step(lacking, decided, p, memory, w, q, after),
    ensures
        kept_outside(touched(p, w), memory, after),
        !(q.exception matches Some(Exception::SupervisorCall { .. })),
        keeps_unlisted(p, q),
        q.floating_point_status == p.floating_point_status,
{
    lemma_access_listed(lacking, decided, p, w, a);
    if !lacks(lacking, access_fixed(a), w) && !matches_any(access_reserved(a), w) {
        let choices = decided_choices(decided.0, access_fixed(a), 0)->Some_0;
        lemma_outcome_frame(p, memory, memory, w, access_operands(a), access_operation(a), choices);
    }
}

/// THE MODEL'S STEP OF A LOAD AND STORE ROW'S WORD READS NO BYTE OUTSIDE [`touched`]: from two memories holding the
/// same bytes and permissions in it, it ends in the same processor, with memories holding the same in it.
pub proof fn lemma_access_same(
    lacking: Seq<FixedBits>,
    decided: Decided,
    p: Processor<Infallible>,
    w: u32,
    a: int,
    one: GuestMemory,
    q1: Processor<Infallible>,
    a1: GuestMemory,
    other: GuestMemory,
    q2: Processor<Infallible>,
    a2: GuestMemory,
)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
        listed_step(lacking, decided, p, one, w, q1, a1),
        listed_step(lacking, decided, p, other, w, q2, a2),
        same_on(touched(p, w), one, other),
    ensures
        q1 == q2,
        same_on(touched(p, w), a1, a2),
{
    lemma_access_listed(lacking, decided, p, w, a);
    let r = touched(p, w);
    if !lacks(lacking, access_fixed(a), w) && !matches_any(access_reserved(a), w) {
        let choices = decided_choices(decided.0, access_fixed(a), 0)->Some_0;
        let operation = access_operation(a);
        lemma_outcome_frame(p, one, other, w, access_operands(a), operation, choices);
        let e = load_store_outcome(p, one, w, access_operands(a), operation, choices);
        assert(e == load_store_outcome(p, other, w, access_operands(a), operation, choices));
        assert forall|address: u64| #[trigger] in_ranges(r, address) implies a1(address) == a2(address) by {
            lemma_apply_all_same(one, other, e.2, address);
        }
        if e.0 is Ok {
            assert(register_view(q1) == register_view(q2));
            assert(q1.general_purpose_registers =~= q2.general_purpose_registers);
            assert(q1.vector_registers =~= q2.vector_registers);
        }
    }
}

/// THE FRAME AT WORK: the model's step of a load and store row's word, from a memory and from the same memory with one
/// byte outside [`touched`] changed (its byte, its permission or both), ends in the same processor, and the memory after
/// it is the first step's with that same byte changed. Proven from [`stays_in`] alone: a model whose load read a byte
/// past the ones it names, or whose store wrote one, fails here.
pub proof fn lemma_access_ignores_outside(
    lacking: Seq<FixedBits>,
    decided: Decided,
    p: Processor<Infallible>,
    w: u32,
    a: int,
    one: GuestMemory,
    address: u64,
    value: (u8, PagePermission),
    q1: Processor<Infallible>,
    a1: GuestMemory,
    q2: Processor<Infallible>,
    a2: GuestMemory,
)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
        !in_ranges(touched(p, w), address),
        listed_step(lacking, decided, p, one, w, q1, a1),
        listed_step(lacking, decided, p, changed_at(one, address, value), w, q2, a2),
    ensures
        q1 == q2,
        a2 == changed_at(a1, address, value),
{
    lemma_access_stays_in(lacking, decided, p, w, a);
    let r = touched(p, w);
    let other = changed_at(one, address, value);
    if one(address) != value {
        lemma_one_byte_changed(r, one, address, value);
    } else {
        assert(other =~= one);
    }
    assert(same_on(r, one, other));
    assert(kept_outside(r, one, a1));
    assert(kept_outside(r, other, a2));
    assert(same_on(r, a1, a2));
    assert forall|x: u64| #[trigger] a2(x) == changed_at(a1, address, value)(x) by {
        if in_ranges(r, x) {
        } else {
        }
    }
    assert(a2 =~= changed_at(a1, address, value));
}

/// THE MODEL'S STEP OF A LOAD AND STORE ROW'S WORD STAYS IN THE BYTES IT TOUCHES: [`stays_in`] holds of [`touched`],
/// from every processor, on every chip, whatever the memory.
pub proof fn lemma_access_stays_in(lacking: Seq<FixedBits>, decided: Decided, p: Processor<Infallible>, w: u32, a: int)
    requires
        0 <= a < access_count(),
        w & access_fixed(a).mask == access_fixed(a).value,
    ensures
        stays_in(lacking, decided, p, w, touched(p, w)),
{
    let r = touched(p, w);
    assert forall|memory: GuestMemory, q: Processor<Infallible>, after: GuestMemory|
        #[trigger] listed_step(lacking, decided, p, memory, w, q, after) implies kept_outside(r, memory, after) by {
        lemma_access_step(lacking, decided, p, w, a, memory, q, after);
    }
    assert forall|one: GuestMemory, q1: Processor<Infallible>, a1: GuestMemory, other: GuestMemory, q2: Processor<Infallible>, a2: GuestMemory|
        #![trigger listed_step(lacking, decided, p, one, w, q1, a1), listed_step(lacking, decided, p, other, w, q2, a2)]
        listed_step(lacking, decided, p, one, w, q1, a1) && listed_step(lacking, decided, p, other, w, q2, a2)
            && same_on(r, one, other) implies q1 == q2 && same_on(r, a1, a2) by {
        lemma_access_same(lacking, decided, p, w, a, one, q1, a1, other, q2, a2);
    }
}

/// The row's step is one processor: [`row_after`].
proof fn lemma_row_applied_unique(lacking: Seq<FixedBits>, k: int, p: Processor<Infallible>, w: u32, r: Processor<Infallible>)
    requires
        0 <= k < row_count(),
        row_applied(lacking, k, p, w, r),
    ensures
        ({
            let q = row_after(lacking, k, p, w);
            &&& r.general_purpose_registers@ == q.general_purpose_registers@
            &&& r.stack_pointer == q.stack_pointer && r.program_counter == q.program_counter && r.exception == q.exception
            &&& keeps_unlisted(p, r)
        }),
{
    if !lacks(lacking, row_fixed(k), w) && !matches_any(row_reserved(k), w) {
        match row_effect(k, p, w)->Some_0 {
            Ok(effect) => {
                let c = completed(p, effect);
                let registers = match effect.write {
                    Some((number, value, _)) => if number < 31 { c.general_purpose_registers@.update(number as int, value) } else { c.general_purpose_registers@ },
                    None => c.general_purpose_registers@,
                };
                assert(c.general_purpose_registers@.len() == 31);
                lemma_registers_view(registers);
            },
            _ => {},
        }
    }
}

/// What the model reads as the register written, for an operand list that writes only Rd: none, or Rd.
pub proof fn lemma_written_is_rd(p: Processor<Infallible>, w: u32, operands: Seq<Operand>)
    requires
        writes_only_rd(operands),
    ensures
        operands_read(p, w, operands) is None || operands_read(p, w, operands)->Some_0.0 is None
            || operands_read(p, w, operands)->Some_0.0->Some_0.0 == rd_field().value(w) as u32,
    decreases operands.len(),
{
    if operands.len() > 0 {
        lemma_written_is_rd(p, w, operands.drop_last());
        reveal_with_fuel(operands_read, 1);
    }
}

/// The register a covered integer word writes, Rd<4:0>.
pub open spec fn rd_of(w: u32) -> int {
    rd_field().value(w) as int
}

/// THE MODEL'S STEP OF AN INTEGER ROW'S WORD, whatever its operation and on whatever chip: it touches no memory, makes
/// no system call, keeps the unlisted registers and every register the machine names but Rd (and the stack pointer
/// where Rd is 31), and ends the run or goes on to the next word.
pub proof fn lemma_register_only_step(lacking: Seq<FixedBits>, decided: Decided, m: Machine, w: u32, k: int)
    requires
        0 <= k < row_count(),
        !row_is_branch(k),
        w & row_fixed(k).mask == row_fixed(k).value,
        m.x.len() == 31,
    ensures
        ({
            let s = arm_step(lacking, decided)(m, w);
            &&& s.accesses.len() == 0 && !s.system_call
            &&& s.after.unlisted == m.unlisted && s.after.x.len() == 31
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& forall|r: int| 0 <= r < 31 && r != rd_of(w) ==> s.after.x[r] == #[trigger] m.x[r]
            &&& rd_of(w) != 31 ==> s.after.sp == m.sp
        }),
{
    // The step is proven in its own query and its definition closed here, so the postcondition is checked with only
    // its outcome known.
    hide(arm_step);
    lemma_register_only_outcome(lacking, decided, m, w, k);
}

/// The outcome [`lemma_register_only_step`] states, proven from the row's step.
proof fn lemma_register_only_outcome(lacking: Seq<FixedBits>, decided: Decided, m: Machine, w: u32, k: int)
    requires
        0 <= k < row_count(),
        !row_is_branch(k),
        w & row_fixed(k).mask == row_fixed(k).value,
        m.x.len() == 31,
    ensures
        ({
            let t = arm_step(lacking, decided)(m, w);
            t.accesses.len() == 0 && !t.system_call && t.after.unlisted == m.unlisted && t.after.x.len() == 31
            && (t.after.ended || t.after.pc == (m.pc + 4) as u64)
            && (forall|r: int| 0 <= r < 31 && r != rd_of(w) ==> t.after.x[r] == #[trigger] m.x[r])
            && (rd_of(w) != 31 ==> t.after.sp == m.sp)
        }),
{
    // The step and the row's step are known here only through the two lemmas' statements, not their definitions: the
    // machine's step is read off the model's processor after it.
    hide(arm_step);
    hide(row_after);
    lemma_arm_step_is_row(lacking, decided, m, w, k);
    lemma_integer_row_after(lacking, m, w, k);
    let q = row_after(lacking, k, processor_at(m), w);
    let s = stepped_from(m, q, Seq::empty());
    assert(s.after.x.len() == 31);
    assert forall|r: int| 0 <= r < 31 && r != rd_of(w) implies s.after.x[r] == #[trigger] m.x[r] by {}
}

/// The register an integer row's word writes, where the model's effect writes one, is Rd<4:0>.
pub proof fn lemma_integer_write_is_rd(p: Processor<Infallible>, w: u32, k: int)
    requires
        0 <= k < row_count(),
        !row_is_branch(k),
    ensures
        ({
            let effect = integer_effect(p, w, row_operands(k), decoded_integer(row_fixed(k))->Some_0);
            effect is Ok ==> effect->Ok_0.0 is None || effect->Ok_0.0->Some_0.0 == rd_of(w) as u32
        }),
{
    lemma_row(k);
    lemma_written_is_rd(p, w, row_operands(k));
}

/// THE MODEL'S PROCESSOR AFTER AN INTEGER ROW'S WORD: UNDEFINED raised, or the next word, with every register the
/// machine names kept but Rd (and the stack pointer where Rd is 31).
proof fn lemma_integer_row_after(lacking: Seq<FixedBits>, m: Machine, w: u32, k: int)
    requires
        0 <= k < row_count(),
        !row_is_branch(k),
        m.x.len() == 31,
    ensures
        ({
            let q = row_after(lacking, k, processor_at(m), w);
            &&& q.general_purpose_registers@.len() == 31
            &&& q.exception is Some || q.program_counter == (m.pc + 4) as u64
            &&& forall|r: int| 0 <= r < 31 && r != rd_of(w) ==> q.general_purpose_registers@[r] == #[trigger] m.x[r]
            &&& rd_of(w) != 31 ==> q.stack_pointer == m.sp
        }),
{
    // The integer effect is known here only as a value: the register it writes is Rd by its own lemma. Which load and
    // store row a word holds is no part of it.
    hide(integer_effect);
    hide(held_access);
    hide(operation_effect);
    let p = processor_at(m);
    lemma_row_effect_cases(k, p, w);
    lemma_processor_at(m);
    lemma_registers_from(m.x, 31);
    lemma_next_pc(m.pc);
    let operation = decoded_integer(row_fixed(k))->Some_0;
    lemma_integer_write_is_rd(p, w, k);
    (Field { lowest_bit: 0, width: 5 }).lemma_value_below(w, 5);
    vstd::arithmetic::power2::lemma2_to64();
    if !lacks(lacking, row_fixed(k), w) && !matches_any(row_reserved(k), w) {
        match integer_effect(p, w, row_operands(k), operation) {
            Err(_) => {},
            Ok((write, _)) => {
                lemma_registers_view(match write {
                    Some((number, value, _)) => if number < 31 { p.general_purpose_registers@.update(number as int, value) } else { p.general_purpose_registers@ },
                    None => p.general_purpose_registers@,
                });
            },
        }
    }
}



/// Whether the chip has the encoding with these fixed bits: it lacks no word of it.
pub open spec fn has_encoding(lacking: Seq<FixedBits>, fixed: FixedBits) -> bool {
    forall|w: u32| !#[trigger] lacks(lacking, fixed, w)
}

/// The exit's move words are row words: `movz` and `movk` of 64 bits.
pub open spec fn has_exit_words(lacking: Seq<FixedBits>) -> bool {
    &&& has_encoding(lacking, FixedBits { mask: 0xff80_0000, value: 0xd280_0000 })
    &&& has_encoding(lacking, FixedBits { mask: 0xff80_0000, value: 0xf280_0000 })
    &&& has_encoding(lacking, FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 })
}

/// MOVZ, MOVK (64 bits) and BR are rows.
proof fn lemma_exit_rows()
    ensures
        exists|j: int| 0 <= j < row_count() && row_fixed(j) == (FixedBits { mask: 0xff80_0000, value: 0xd280_0000 }),
        exists|j: int| 0 <= j < row_count() && row_fixed(j) == (FixedBits { mask: 0xff80_0000, value: 0xf280_0000 }),
        exists|j: int| 0 <= j < row_count() && row_fixed(j) == (FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }),
{
    assert(holds_row(FixedBits { mask: 0xff80_0000, value: 0xd280_0000 }, row_count())) by (compute_only);
    assert(holds_row(FixedBits { mask: 0xff80_0000, value: 0xf280_0000 }, row_count())) by (compute_only);
    assert(holds_row(FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }, row_count())) by (compute_only);
    lemma_holds_row(FixedBits { mask: 0xff80_0000, value: 0xd280_0000 }, row_count());
    lemma_holds_row(FixedBits { mask: 0xff80_0000, value: 0xf280_0000 }, row_count());
    lemma_holds_row(FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }, row_count());
}

/// Whether a row before `n` has these fixed bits.
pub open spec fn holds_row(f: FixedBits, n: int) -> bool
    decreases n,
{
    if n <= 0 { false } else { row_fixed(n - 1) == f || holds_row(f, n - 1) }
}

proof fn lemma_holds_row(f: FixedBits, n: int)
    requires
        holds_row(f, n),
    ensures
        exists|j: int| 0 <= j < n && row_fixed(j) == f,
    decreases n,
{
    if row_fixed(n - 1) != f {
        lemma_holds_row(f, n - 1);
    }
}

/// The move rows' operation is the decode of a move word's own bits, and their operands the exit's.
proof fn lemma_move_rows(k: int, w: u32, keep: bool)
    requires
        0 <= k < row_count(),
        row_fixed(k) == (FixedBits { mask: 0xff80_0000, value: if keep { 0xf280_0000u32 } else { 0xd280_0000u32 } }),
        w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 },
    ensures
        decoded_integer(row_fixed(k)) == decoded_integer(word_bits(w)),
        row_operands(k) == move_operands(),
        !row_is_branch(k),
        !matches_any(row_reserved(k), w),
{
    lemma_decode_move(w, keep);
    assert(decoded_integer(FixedBits { mask: 0xff80_0000, value: 0xd280_0000 }) == Some(IntegerOperation::MoveWideZero)
        && decoded_integer(FixedBits { mask: 0xff80_0000, value: 0xf280_0000 }) == Some(IntegerOperation::MoveWideKeep)) by {
        reveal(decoded_integer);
        assert(decoded_integer(FixedBits { mask: 0xff80_0000, value: 0xd280_0000 }) == Some(IntegerOperation::MoveWideZero)
            && decoded_integer(FixedBits { mask: 0xff80_0000, value: 0xf280_0000 }) == Some(IntegerOperation::MoveWideKeep)) by (compute_only);
    }
    assert(row_moves_are_moves(row_count())) by (compute_only);
    lemma_row_moves(k, row_count());
    assert(row_operands(k) =~= move_operands());
}

/// Every move row before `n` (of the two patterns) has the exit's operands, no unallocated pattern, and is integer.
pub open spec fn row_moves_are_moves(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        &&& (row_fixed(n - 1) == (FixedBits { mask: 0xff80_0000, value: 0xd280_0000 })
            || row_fixed(n - 1) == (FixedBits { mask: 0xff80_0000, value: 0xf280_0000 })) ==> row_operands(n - 1) == move_operands()
                && row_reserved(n - 1).len() == 0 && !row_is_branch(n - 1)
        &&& row_moves_are_moves(n - 1)
    }
}

proof fn lemma_row_moves(k: int, n: int)
    requires
        row_moves_are_moves(n),
        0 <= k < n,
    ensures
        (row_fixed(k) == (FixedBits { mask: 0xff80_0000, value: 0xd280_0000 })
            || row_fixed(k) == (FixedBits { mask: 0xff80_0000, value: 0xf280_0000 })) ==> row_operands(k) == move_operands()
                && row_reserved(k).len() == 0 && !row_is_branch(k),
    decreases n,
{
    if k < n - 1 {
        lemma_row_moves(k, n - 1);
    }
}

/// Under [`arm_step`] a 64-bit move word of a register below 31 is the model's move (move_model.rs `model_move`), from
/// every machine, on a chip that has it.
proof fn lemma_arm_moves(lacking: Seq<FixedBits>, decided: Decided, m: Machine, rd: u32, half: u64, k: u64, keep: bool)
    requires
        rd < 31,
        half < 0x1_0000,
        k < 3,
        has_exit_words(lacking),
    ensures
        arm_step(lacking, decided)(m, move_word(rd, half, k, keep)) == model_move(m, move_word(rd, half, k, keep)),
{
    // The step is known here only through the row lemmas; which load and store row a word holds is no part of it.
    hide(held_access);
    hide(arm_step);
    hide(operation_effect);
    let w = move_word(rd, half, k, keep);
    let h = half as u32;
    let kk = k as u32;
    assert(w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 }) by (bit_vector)
        requires
            w == ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | rd),
            h < 0x1_0000u32,
            kk < 3u32,
            rd < 31u32;
    let f = FixedBits { mask: 0xff80_0000, value: if keep { 0xf280_0000u32 } else { 0xd280_0000u32 } };
    assert(w & 0xff80_0000u32 == if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) by (bit_vector)
        requires
            w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 };
    lemma_exit_rows();
    let j = choose|j: int| 0 <= j < row_count() && row_fixed(j) == f;
    lemma_move_rows(j, w, keep);
    lemma_arm_step_is_row(lacking, decided, m, w, j);
    assert(rd == (Field { lowest_bit: 0, width: 5 }).value(w)) by {
        lemma_move_word_rd(rd, h, kk, keep);
    }
    lemma_integer_rows_step(lacking, decided, m, w, j);
}

/// The Rd of a move word.
proof fn lemma_move_word_rd(rd: u32, h: u32, kk: u32, keep: bool)
    requires
        rd < 31u32,
        h < 0x1_0000u32,
        kk < 3u32,
    ensures
        (Field { lowest_bit: 0, width: 5 }).value(((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | rd) as u32) == rd,
{
    let w = ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | rd) as u32;
    assert((w as u64 >> 0u64) & 0x1fu64 == rd as u64) by (bit_vector)
        requires
            w == ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | rd),
            rd < 31u32;
    vstd::bits::lemma_low_bits_mask_values();
    super::access_model::lemma_field(w, 0, 5, 0x1f, rd as u64);
}

/// UNDER [`arm_step`] AN INTEGER ROW'S WORD THAT IS NOT LACKED, NOT UNALLOCATED AND WRITES NO STACK POINTER IS THE
/// MODEL'S INTEGER STEP (move_model.rs `integer_step`), from the processor at the machine.
pub proof fn lemma_integer_rows_step(lacking: Seq<FixedBits>, decided: Decided, m: Machine, w: u32, k: int)
    requires
        0 <= k < row_count(),
        !row_is_branch(k),
        w & row_fixed(k).mask == row_fixed(k).value,
        !lacks(lacking, row_fixed(k), w),
        !matches_any(row_reserved(k), w),
        rd_of(w) != 31,
    ensures
        arm_step(lacking, decided)(m, w) == integer_step(processor_at(m), m, w, row_operands(k), decoded_integer(row_fixed(k))->Some_0),
{
    // The step is known here only through the row lemma's equation, and the row's step only through its own lemma.
    hide(arm_step);
    hide(stepped_from);
    hide(row_after);
    lemma_arm_step_is_row(lacking, decided, m, w, k);
    lemma_row_after_is_integer_step(lacking, m, w, k);
}

/// The machine's step read off an integer row's step is the model's integer step (move_model.rs `integer_step`), where
/// the row is not lacked, the word holds no unallocated pattern and writes no stack pointer.
proof fn lemma_row_after_is_integer_step(lacking: Seq<FixedBits>, m: Machine, w: u32, k: int)
    requires
        0 <= k < row_count(),
        !row_is_branch(k),
        !lacks(lacking, row_fixed(k), w),
        !matches_any(row_reserved(k), w),
        rd_of(w) != 31,
    ensures
        stepped_from(m, row_after(lacking, k, processor_at(m), w), Seq::empty())
            == integer_step(processor_at(m), m, w, row_operands(k), decoded_integer(row_fixed(k))->Some_0),
{
    // The integer effect is known here only as a value (the register it writes is Rd by its own lemma), not its
    // definition.
    hide(integer_effect);
    hide(operation_effect);
    let p = processor_at(m);
    lemma_row_effect_cases(k, p, w);
    let operation = decoded_integer(row_fixed(k))->Some_0;
    let q = row_after(lacking, k, p, w);
    let s = stepped_from(m, q, Seq::empty());
    let t = integer_step(p, m, w, row_operands(k), operation);
    lemma_next_pc(m.pc);
    lemma_registers_from(m.x, 31);
    lemma_integer_write_is_rd(p, w, k);
    (Field { lowest_bit: 0, width: 5 }).lemma_value_below(w, 5);
    vstd::arithmetic::power2::lemma2_to64();
    match integer_effect(p, w, row_operands(k), operation) {
        Err(_) => {
            assert(s.after.x =~= t.after.x);
        },
        Ok((write, _)) => {
            let registers = match write {
                Some((number, value, _)) => if number < 31 { p.general_purpose_registers@.update(number as int, value) } else { p.general_purpose_registers@ },
                None => p.general_purpose_registers@,
            };
            assert(registers.len() == 31);
            lemma_registers_from(registers, 31);
            assert(s.after.x =~= t.after.x);
        },
    }
}

/// `br x23` under [`arm_step`], from every machine, on a chip that has BR: it goes to x23 through BranchAddr, changing
/// nothing else.
proof fn lemma_arm_jumps(lacking: Seq<FixedBits>, decided: Decided)
    requires
        has_exit_words(lacking),
    ensures
        jumps(arm_step(lacking, decided), BR_X23, 23),
{
    let f = FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 };
    lemma_exit_rows();
    let j = choose|j: int| 0 <= j < row_count() && row_fixed(j) == f;
    assert(BR_X23 & 0xffff_fc1fu32 == 0xd61f_0000u32) by (compute_only);
    lemma_br_row(j);
    assert((BR_X23 >> 5u32) & 31 == 23) by (compute_only);
    lemma_rn_of(BR_X23, 23);
    assert forall|m: Machine| #[trigger] arm_step(lacking, decided)(m, BR_X23) == (Stepped {
        after: Machine { pc: branch_to(m.x[23]), ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_arm_step_is_row(lacking, decided, m, BR_X23, j);
        let p = processor_at(m);
        lemma_registers_from(m.x, 31);
        assert(p.general_purpose_registers@[23] == m.x[23]);
        lemma_register_branch_effect(p, BR_X23, 23);
        lemma_branch_to_is_the_models(m.x[23]);
        let q = row_after(lacking, j, p, BR_X23);
        assert(q.general_purpose_registers@ =~= p.general_purpose_registers@) by {
            lemma_registers_view(p.general_purpose_registers@);
        }
        assert(stepped_from(m, q, Seq::empty()).after.x =~= m.x);
    }
}

/// The BR row: the branch family's BR, with Rn its one operand and no unallocated pattern.
proof fn lemma_br_row(j: int)
    requires
        0 <= j < row_count(),
        row_fixed(j) == (FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }),
    ensures
        row_is_branch(j),
        decoded_branch(row_fixed(j)) == Some(BranchOperation::BranchToRegister),
        row_operands(j) == seq![rn_read()],
        row_reserved(j).len() == 0,
{
    assert(decoded_branch(FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }) == Some(BranchOperation::BranchToRegister)) by {
        reveal(decoded_branch);
        assert(decoded_branch(FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }) == Some(BranchOperation::BranchToRegister)) by (compute_only);
    }
    assert(row_br_is_br(row_count())) by (compute_only);
    lemma_row_br(j, row_count());
    assert(row_operands(j) =~= seq![rn_read()]);
}

/// Every BR row before `n` is a branch row reading Rn, with no unallocated pattern.
pub open spec fn row_br_is_br(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        &&& row_fixed(n - 1) == (FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }) ==> row_is_branch(n - 1)
            && row_operands(n - 1) == seq![rn_read()] && row_reserved(n - 1).len() == 0
        &&& row_br_is_br(n - 1)
    }
}

proof fn lemma_row_br(k: int, n: int)
    requires
        row_br_is_br(n),
        0 <= k < n,
    ensures
        row_fixed(k) == (FixedBits { mask: 0xffff_fc1f, value: 0xd61f_0000 }) ==> row_is_branch(k)
            && row_operands(k) == seq![rn_read()] && row_reserved(k).len() == 0,
    decreases n,
{
    if k < n - 1 {
        lemma_row_br(k, n - 1);
    }
}

/// THE EXIT'S MEANING IS ARM'S MODEL'S: copy.rs `exit_means` holds of [`arm_step`] on every chip that has MOVZ, MOVK
/// and BR.
pub proof fn lemma_arm_exit_means(lacking: Seq<FixedBits>, decided: Decided)
    requires
        has_exit_words(lacking),
    ensures
        exit_means(arm_step(lacking, decided)),
{
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] arm_step(lacking, decided)(m, movz_x23(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_move_words_are(half, k);
        lemma_arm_moves(lacking, decided, m, 23, half, k, false);
        lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] arm_step(lacking, decided)(m, movk_x23(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_move_words_are(half, k);
        lemma_arm_moves(lacking, decided, m, 23, half, k, true);
        lemma_model_moves(m, half, k);
    }
    lemma_arm_jumps(lacking, decided);
}

/// A copied integer word: it holds an integer row's fixed bits.
pub open spec fn is_integer_row_word(w: u32) -> bool {
    exists|k: int| 0 <= k < row_count() && !row_is_branch(k) && w & row_fixed(k).mask == row_fixed(k).value
}

/// THE COPIED PIECE OF EVERY INTEGER ROW WORD IS CONFINED UNDER ARM'S MODEL: the word (any listed variant of the
/// integer classes, any operation, registers, immediates and width, Rd not the frame's x28), then the exit to the next
/// instruction's slot, from every machine the entry rule allows, on every chip that has MOVZ, MOVK and BR: the frame
/// piece of the one word (arm_frame.rs [`frame_pieces_are_confined_under_arm`]).
pub proof fn copied_register_only_is_confined_under_arm(lacking: Seq<FixedBits>, decided: Decided, w: u32, a: Allowed, guest: int)
    requires
        is_integer_row_word(w),
        rd_of(w) != frame_register(),
        has_exit_words(lacking),
        in_reach(a, guest),
        a.length == 20,
    ensures
        is_confined(arm_step(lacking, decided), copied(w, exit_slot(a, guest + 4) as u64), a),
{
    let words = seq![w];
    assert(is_frame_piece_word(words[0]));
    let k = choose|k: int| 0 <= k < row_count() && !row_is_branch(k) && w & row_fixed(k).mask == row_fixed(k).value;
    // An integer row's word holds no load and store row's: it is no frame load or store.
    lemma_no_access_held(w, k);
    if is_frame_access_word(w) {
        super::arm_frame::lemma_frame_word_row(w);
    }
    assert(!(exists|i: int| 0 <= i < words.len() && is_frame_access_word(#[trigger] words[i])));
    frame_pieces_are_confined_under_arm(lacking, decided, words, a, guest);
    assert(copied(w, exit_slot(a, guest + 4) as u64) =~= frame_piece(words, exit_slot(a, guest + 4) as u64));
}

/// THE BOUND ADD IS THE ROW'S: on a chip that has ADD (shifted register, 64 bits), `add x0, x1, x2` under [`arm_step`]
/// is register_model.rs's model ADD, which piece_model.rs binds.
pub proof fn lemma_arm_add_is_the_bound_add(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        has_encoding(lacking, FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }),
    ensures
        arm_step(lacking, decided)(m, ADD_X0_X1_X2) == model_add(m, ADD_X0_X1_X2),
{
    let f = FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 };
    assert(holds_row(FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }, row_count())) by (compute_only);
    lemma_holds_row(f, row_count());
    let k = choose|j: int| 0 <= j < row_count() && row_fixed(j) == f;
    assert(row_add_is_add(row_count())) by (compute_only);
    lemma_row_add(k, row_count());
    assert(row_operands(k) =~= add_operands());
    lemma_decode_more_adds();
    assert(decoded_integer(f) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by {
        reveal(decoded_integer);
        assert(decoded_integer(FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    }
    assert(ADD_X0_X1_X2 & 0xff20_0000u32 == 0x8b00_0000u32 && ADD_X0_X1_X2 & 0x00c0_0000u32 == 0u32) by (compute_only);
    lemma_more_add_fields();
    assert(!matches_any(row_reserved(k), ADD_X0_X1_X2)) by {
        if matches_any(row_reserved(k), ADD_X0_X1_X2) {
            let index = choose|index: int| 0 <= index < row_reserved(k).len()
                && ADD_X0_X1_X2 & #[trigger] row_reserved(k)[index].mask == row_reserved(k)[index].value;
            assert(row_reserved(k)[index] == (FixedBits { mask: 0x00c0_0000, value: 0x00c0_0000 }));
        }
    }
    lemma_integer_rows_step(lacking, decided, m, ADD_X0_X1_X2, k);
}

/// Every ADD (shifted register, 64 bits) row before `n` has the bound ADD's operands and ROR its one unallocated shift.
pub open spec fn row_add_is_add(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        &&& row_fixed(n - 1) == (FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }) ==> row_operands(n - 1) == add_operands()
            && row_reserved(n - 1) == seq![FixedBits { mask: 0x00c0_0000, value: 0x00c0_0000 }] && !row_is_branch(n - 1)
        &&& row_add_is_add(n - 1)
    }
}

proof fn lemma_row_add(k: int, n: int)
    requires
        row_add_is_add(n),
        0 <= k < n,
    ensures
        row_fixed(k) == (FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }) ==> row_operands(k) == add_operands()
            && row_reserved(k) == seq![FixedBits { mask: 0x00c0_0000, value: 0x00c0_0000 }] && !row_is_branch(k),
    decreases n,
{
    if k < n - 1 {
        lemma_row_add(k, n - 1);
    }
}

/// THE COPIED ADD BY VALUE under [`arm_step`] (Arm ARM, ADD: the sum modulo 2^64): x1 = 5 and x2 = 7 give x0 = 12, the
/// run going on to the next word.
proof fn arm_add_by_value(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        m.x.len() == 31,
        has_encoding(lacking, FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }),
    ensures
        arm_step(lacking, decided)(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.x[0] == 12u64,
        arm_step(lacking, decided)(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.pc == (m.pc + 4) as u64,
{
    // The step is proven in its own query and its definition closed here, so the values are checked with only its
    // outcome known.
    hide(arm_step);
    lemma_arm_add_sum(lacking, decided, m);
}

/// The sum [`arm_add_by_value`] states, proven from the bound ADD.
proof fn lemma_arm_add_sum(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        m.x.len() == 31,
        has_encoding(lacking, FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }),
    ensures
        ({
            let s = arm_step(lacking, decided)(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2);
            s.after.x[0] == ((5 + 7int) % super::access::two_to_64()) as u64 && s.after.pc == (m.pc + 4) as u64
        }),
{
    // The step and the model's ADD are known here only through their lemmas' equations, not their definitions.
    hide(arm_step);
    hide(model_add);
    let a = Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m };
    lemma_arm_add_is_the_bound_add(lacking, decided, a);
    lemma_decode_more_adds();
    lemma_more_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    assert(pow2(0) == 1);
    assert(a.x.len() == 31 && a.x[1] == 5u64 && a.x[2] == 7u64);
    lemma_model_add_lsl(a, ADD_X0_X1_X2, 0, 1, 2, 0);
    assert(7 * pow2(0) == 7);
    assert((7int % super::access::two_to_64()) == 7);
}


/// `orr x0, x1, x2`, `add w0, w1, w2`, `cmp x1, x2` (SUBS XZR), `movn w0, #0`, `add x0, x1, w2, uxtw` (extended
/// register), `add x0, x1, #1` (immediate), `madd x0, x1, x2, x3`, `csel x0, x1, x2, eq` (Arm ARM encodings).
pub const ORR_X0_X1_X2: u32 = 0xaa02_0020;
pub const ADD_W0_W1_W2: u32 = 0x0b02_0020;
pub const CMP_X1_X2: u32 = 0xeb02_003f;
pub const MOVN_W0: u32 = 0x1280_0000;
pub const ADD_X0_X1_W2_UXTW: u32 = 0x8b22_4020;
pub const ADD_X0_X1_1: u32 = 0x9100_0420;
pub const MADD_X0_X1_X2_X3: u32 = 0x9b02_0c20;
pub const CSEL_X0_X1_X2_EQ: u32 = 0x9a82_0020;

/// The first row whose fixed bits the word holds, from `j` on.
pub open spec fn row_holding(w: u32, j: int) -> Option<int>
    decreases row_count() - j,
{
    if j < 0 || j >= row_count() {
        None
    } else if w & row_fixed(j).mask == row_fixed(j).value {
        Some(j)
    } else {
        row_holding(w, j + 1)
    }
}

/// The row a word holds, by the list's order, is where the model's decode stops.
proof fn lemma_row_holding(w: u32, j: int)
    requires
        0 <= j,
        row_holding(w, j) is Some,
    ensures
        ({
            let k = row_holding(w, j)->Some_0;
            j <= k < row_count() && w & row_fixed(k).mask == row_fixed(k).value
        }),
    decreases row_count() - j,
{
    if w & row_fixed(j).mask != row_fixed(j).value {
        lemma_row_holding(w, j + 1);
    }
}

/// THE ROWS AGAINST ARM'S DECODE, one word of eight classes: each holds a row, integer, whose operation is the family
/// Arm's decode gives the word's own bits.
proof fn lemma_table_rows()
    ensures
        row_holding(ORR_X0_X1_X2, 0) is Some && !row_is_branch(row_holding(ORR_X0_X1_X2, 0)->Some_0)
            && decoded_integer(row_fixed(row_holding(ORR_X0_X1_X2, 0)->Some_0)) == Some(IntegerOperation::Or),
        row_holding(ADD_W0_W1_W2, 0) is Some
            && decoded_integer(row_fixed(row_holding(ADD_W0_W1_W2, 0)->Some_0)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        row_holding(CMP_X1_X2, 0) is Some
            && decoded_integer(row_fixed(row_holding(CMP_X1_X2, 0)->Some_0)) == Some(IntegerOperation::Subtract(FlagSetting::Sets)),
        row_holding(MOVN_W0, 0) is Some
            && decoded_integer(row_fixed(row_holding(MOVN_W0, 0)->Some_0)) == Some(IntegerOperation::MoveWideNot),
        row_holding(ADD_X0_X1_W2_UXTW, 0) is Some && !row_is_branch(row_holding(ADD_X0_X1_W2_UXTW, 0)->Some_0),
        row_holding(ADD_X0_X1_1, 0) is Some && !row_is_branch(row_holding(ADD_X0_X1_1, 0)->Some_0),
        row_holding(MADD_X0_X1_X2_X3, 0) is Some && !row_is_branch(row_holding(MADD_X0_X1_X2_X3, 0)->Some_0),
        row_holding(CSEL_X0_X1_X2_EQ, 0) is Some && !row_is_branch(row_holding(CSEL_X0_X1_X2_EQ, 0)->Some_0),
{
    reveal(decoded_integer);
    assert(row_holding(ORR_X0_X1_X2, 0) is Some && !row_is_branch(row_holding(ORR_X0_X1_X2, 0)->Some_0)
        && decoded_integer(row_fixed(row_holding(ORR_X0_X1_X2, 0)->Some_0)) == Some(IntegerOperation::Or)) by (compute_only);
    assert(row_holding(ADD_W0_W1_W2, 0) is Some
        && decoded_integer(row_fixed(row_holding(ADD_W0_W1_W2, 0)->Some_0)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    assert(row_holding(CMP_X1_X2, 0) is Some
        && decoded_integer(row_fixed(row_holding(CMP_X1_X2, 0)->Some_0)) == Some(IntegerOperation::Subtract(FlagSetting::Sets))) by (compute_only);
    assert(row_holding(MOVN_W0, 0) is Some
        && decoded_integer(row_fixed(row_holding(MOVN_W0, 0)->Some_0)) == Some(IntegerOperation::MoveWideNot)) by (compute_only);
    assert(row_holding(ADD_X0_X1_W2_UXTW, 0) is Some && !row_is_branch(row_holding(ADD_X0_X1_W2_UXTW, 0)->Some_0)) by (compute_only);
    assert(row_holding(ADD_X0_X1_1, 0) is Some && !row_is_branch(row_holding(ADD_X0_X1_1, 0)->Some_0)) by (compute_only);
    assert(row_holding(MADD_X0_X1_X2_X3, 0) is Some && !row_is_branch(row_holding(MADD_X0_X1_X2_X3, 0)->Some_0)) by (compute_only);
    assert(row_holding(CSEL_X0_X1_X2_EQ, 0) is Some && !row_is_branch(row_holding(CSEL_X0_X1_X2_EQ, 0)->Some_0)) by (compute_only);
}

/// `movz` with opc 01 (`0x3280_0000`, a move wide word Arm leaves unallocated), `movn w0, #0, lsl #32` (`0x12c0_0000`:
/// sf 0 with hw<1> 1, which Arm's list fixes to 0 for 32 bits) and `0xd67f_0000` (branch (register) with opc 0011,
/// unallocated): the list gives none of them an instruction, so the model states no step for them and no theorem here
/// covers them.
pub const MOVE_WIDE_OPC_01: u32 = 0x3280_0000;
pub const MOVN_W0_HW_2: u32 = 0x12c0_0000;
pub const BRANCH_REGISTER_OPC_3: u32 = 0xd67f_0000;

/// AN UNALLOCATED WORD OF A COVERED CLASS HOLDS NO ROW: the list's decode gives it no instruction.
proof fn lemma_unallocated_in_class()
    ensures
        row_holding(MOVE_WIDE_OPC_01, 0) is None,
        row_holding(MOVN_W0_HW_2, 0) is None,
        row_holding(BRANCH_REGISTER_OPC_3, 0) is None,
        !is_integer_row_word(MOVN_W0_HW_2),
{
    assert(row_holding(MOVE_WIDE_OPC_01, 0) is None) by (compute_only);
    assert(row_holding(MOVN_W0_HW_2, 0) is None) by (compute_only);
    assert(row_holding(BRANCH_REGISTER_OPC_3, 0) is None) by (compute_only);
    if is_integer_row_word(MOVN_W0_HW_2) {
        let k = choose|k: int| 0 <= k < row_count() && !row_is_branch(k) && MOVN_W0_HW_2 & row_fixed(k).mask == row_fixed(k).value;
        lemma_row_holding_none(MOVN_W0_HW_2, 0, k);
    }
}

/// No row from `j` on is held where [`row_holding`] finds none.
proof fn lemma_row_holding_none(w: u32, j: int, k: int)
    requires
        0 <= j <= k < row_count(),
        row_holding(w, j) is None,
    ensures
        w & row_fixed(k).mask != row_fixed(k).value,
    decreases k - j,
{
    if j < k {
        lemma_row_holding_none(w, j + 1, k);
    }
}

/// THE FLOOR CALL'S MOVES ARE ARM'S MODEL'S: the move clauses of branch.rs `floor_means` (`movz`/`movk x30`) hold of
/// [`arm_step`] on every chip that has MOVZ and MOVK.
pub proof fn lemma_arm_floor_moves(lacking: Seq<FixedBits>, decided: Decided)
    requires
        has_exit_words(lacking),
    ensures
        forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 ==> #[trigger] arm_step(lacking, decided)(m, movz_x30(half, k)) == (Stepped {
            after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
        forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 ==> #[trigger] arm_step(lacking, decided)(m, movk_x30(half, k)) == (Stepped {
            after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] arm_step(lacking, decided)(m, movz_x30(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_move_words_are(half, k);
        lemma_arm_moves(lacking, decided, m, 30, half, k, false);
        lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] arm_step(lacking, decided)(m, movk_x30(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_move_words_are(half, k);
        lemma_arm_moves(lacking, decided, m, 30, half, k, true);
        lemma_model_moves(m, half, k);
    }
}

/// `mov sp, x1`: ADD (immediate, 64 bits) of #0, Rd 31 the stack pointer (Arm ARM encoding).
pub const MOV_SP_X1: u32 = 0x9100_003f;

/// ADD (immediate, 64 bits)'s operands as the Arm ARM's encoding diagram has them: Rd and Rn, 31 the stack pointer, then
/// imm12<21:10> shifted by sh<22>.
pub open spec fn add_immediate_operands() -> Seq<Operand> {
    seq![
        Operand::GeneralPurposeRegister { number: Field { lowest_bit: 0, width: 5 }, width: RegisterWidth::Bits64, thirty_one: RegisterThirtyOne::StackPointer, access: OperandAccess::Written },
        Operand::GeneralPurposeRegister { number: Field { lowest_bit: 5, width: 5 }, width: RegisterWidth::Bits64, thirty_one: RegisterThirtyOne::StackPointer, access: OperandAccess::Read },
        Operand::ArithmeticImmediate { value: Field { lowest_bit: 10, width: 12 }, shift: Field { lowest_bit: 22, width: 1 } },
    ]
}

/// The fields of `mov sp, x1` as the model reads them: Rd 31, Rn 1, imm12 0, sh 0.
proof fn lemma_mov_sp_fields()
    ensures
        (Field { lowest_bit: 0, width: 5 }).value(MOV_SP_X1) == 31,
        (Field { lowest_bit: 5, width: 5 }).value(MOV_SP_X1) == 1,
        (Field { lowest_bit: 10, width: 12 }).value(MOV_SP_X1) == 0,
        (Field { lowest_bit: 22, width: 1 }).value(MOV_SP_X1) == 0,
{
    vstd::bits::lemma_low_bits_mask_values();
    let z = MOV_SP_X1 as u64;
    assert((z >> 0u64) & 0x1fu64 == 31u64 && (z >> 5u64) & 0x1fu64 == 1u64 && (z >> 10u64) & 0xfffu64 == 0u64
        && (z >> 22u64) & 0x1u64 == 0u64) by (bit_vector)
        requires
            z == 0x9100_003fu64;
    super::access_model::lemma_field(MOV_SP_X1, 0, 5, 0x1f, 31);
    super::access_model::lemma_field(MOV_SP_X1, 5, 5, 0x1f, 1);
    super::access_model::lemma_field(MOV_SP_X1, 10, 12, 0xfff, 0);
    super::access_model::lemma_field(MOV_SP_X1, 22, 1, 0x1, 0);
}

/// The sources the model reads of `mov sp, x1`: x1, and the immediate 0.
proof fn lemma_mov_sp_sources(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        source_value(processor_at(m), MOV_SP_X1, add_immediate_operands()[1]) == Some(m.x[1] as int),
        source_value(processor_at(m), MOV_SP_X1, add_immediate_operands()[2]) == Some(0int),
{
    let p = processor_at(m);
    lemma_mov_sp_fields();
    lemma_registers_from(m.x, 31);
    assert(p.general_purpose_registers@[1] == m.x[1]);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::arithmetic::div_mod::lemma_small_mod(m.x[1] as nat, pow2(64));
}

/// What the model reads of `mov sp, x1`: Rd 31 naming the stack pointer, 64 bits, then x1 and 0.
proof fn lemma_mov_sp_reads(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        operands_read(processor_at(m), MOV_SP_X1, add_immediate_operands()) == Some((
            Some((31u32, RegisterThirtyOne::StackPointer)),
            Some(RegisterWidth::Bits64),
            seq![m.x[1] as int, 0int],
        )),
{
    let p = processor_at(m);
    let ops = add_immediate_operands();
    lemma_mov_sp_fields();
    lemma_mov_sp_sources(m);
    let one = seq![ops[0]];
    let two = seq![ops[0], ops[1]];
    assert(one.drop_last() =~= Seq::<Operand>::empty());
    assert(two.drop_last() =~= one);
    assert(ops.drop_last() =~= two);
    reveal_with_fuel(operands_read, 1);
    assert(operands_read(p, MOV_SP_X1, one.drop_last()) == Some((None::<(u32, RegisterThirtyOne)>, None::<RegisterWidth>, Seq::<int>::empty())));
    assert(operands_read(p, MOV_SP_X1, one) == Some((
        Some((31u32, RegisterThirtyOne::StackPointer)),
        Some(RegisterWidth::Bits64),
        Seq::<int>::empty(),
    )));
    assert(operands_read(p, MOV_SP_X1, two) == Some((
        Some((31u32, RegisterThirtyOne::StackPointer)),
        Some(RegisterWidth::Bits64),
        seq![m.x[1] as int],
    ))) by {
        assert(Seq::<int>::empty().push(m.x[1] as int) =~= seq![m.x[1] as int]);
    }
    assert(seq![m.x[1] as int].push(0int) =~= seq![m.x[1] as int, 0int]);
}

/// The model's ADD of `mov sp, x1`: the stack pointer written with x1 + 0.
proof fn lemma_mov_sp_effect(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        integer_effect(processor_at(m), MOV_SP_X1, add_immediate_operands(), IntegerOperation::Add(FlagSetting::Preserves)) is Ok,
        integer_effect(processor_at(m), MOV_SP_X1, add_immediate_operands(), IntegerOperation::Add(FlagSetting::Preserves))->Ok_0.0
            == Some((31u32, m.x[1], RegisterThirtyOne::StackPointer)),
{
    let p = processor_at(m);
    lemma_mov_sp_reads(m);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    assert(pow2(64) == 0x1_0000_0000_0000_0000);
    let x1 = m.x[1];
    let sources = seq![x1 as int, 0int].map_values(|value: int| value as u64);
    assert(sources =~= seq![x1, 0u64]);
    vstd::arithmetic::div_mod::lemma_small_mod(x1 as nat, pow2(64));
    vstd::arithmetic::div_mod::lemma_small_mod(0, pow2(64));
}

/// THE STACK POINTER WRITTEN, BY VALUE, under [`arm_step`] (Arm ARM, ADD (immediate): `SP[] = result` where d is 31):
/// `mov sp, x1` sets the stack pointer to x1, changes no general register, and goes on to the next word.
proof fn arm_mov_sp_by_value(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        m.x.len() == 31,
        has_encoding(lacking, FixedBits { mask: 0xff80_0000, value: 0x9100_0000 }),
    ensures
        arm_step(lacking, decided)(m, MOV_SP_X1).after.sp == m.x[1],
        arm_step(lacking, decided)(m, MOV_SP_X1).after.x == m.x,
        arm_step(lacking, decided)(m, MOV_SP_X1).after.pc == (m.pc + 4) as u64,
{
    // The step and the effect are known here only through their lemmas.
    hide(arm_step);
    hide(integer_effect);
    let f = FixedBits { mask: 0xff80_0000, value: 0x9100_0000 };
    assert(holds_row(FixedBits { mask: 0xff80_0000, value: 0x9100_0000 }, row_count())) by (compute_only);
    lemma_holds_row(f, row_count());
    let k = choose|j: int| 0 <= j < row_count() && row_fixed(j) == f;
    assert(row_add_immediate_is(row_count())) by (compute_only);
    lemma_row_add_immediate(k, row_count());
    assert(row_operands(k) =~= add_immediate_operands());
    assert(decoded_integer(f) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by {
        reveal(decoded_integer);
        assert(decoded_integer(FixedBits { mask: 0xff80_0000, value: 0x9100_0000 }) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    }
    assert(MOV_SP_X1 & 0xff80_0000u32 == 0x9100_0000u32) by (compute_only);
    lemma_arm_step_is_row(lacking, decided, m, MOV_SP_X1, k);
    let p = processor_at(m);
    lemma_processor_at(m);
    lemma_mov_sp_effect(m);
    let x1 = m.x[1];
    let q = row_after(lacking, k, p, MOV_SP_X1);
    lemma_registers_view(p.general_purpose_registers@);
    assert(q.stack_pointer == x1);
    lemma_next_pc(m.pc);
    assert(stepped_from(m, q, Seq::empty()).after.x =~= m.x);
}

/// Every ADD (immediate, 64 bits) row before `n` has the Arm ARM's operands and no unallocated pattern, and is integer.
pub open spec fn row_add_immediate_is(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        &&& row_fixed(n - 1) == (FixedBits { mask: 0xff80_0000, value: 0x9100_0000 }) ==> row_operands(n - 1) == add_immediate_operands()
            && row_reserved(n - 1).len() == 0 && !row_is_branch(n - 1)
        &&& row_add_immediate_is(n - 1)
    }
}

proof fn lemma_row_add_immediate(k: int, n: int)
    requires
        row_add_immediate_is(n),
        0 <= k < n,
    ensures
        row_fixed(k) == (FixedBits { mask: 0xff80_0000, value: 0x9100_0000 }) ==> row_operands(k) == add_immediate_operands()
            && row_reserved(k).len() == 0 && !row_is_branch(k),
    decreases n,
{
    if k < n - 1 {
        lemma_row_add_immediate(k, n - 1);
    }
}

/// AN UNALLOCATED WORD ENDS THE RUN under [`arm_step`] (Arm ARM, ADD (shifted register): `if shift == '11' then
/// UNDEFINED`): `add x1, x1, x2, ror #0` raises UNDEFINED, the run ending there with nothing written.
proof fn arm_add_ror_ends(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    ensures
        arm_step(lacking, decided)(m, ADD_X1_X1_X2_ROR).after.ended,
        !arm_step(lacking, decided)(m, ADD_X1_X1_X2_ROR).system_call,
{
    let f = FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 };
    assert(holds_row(FixedBits { mask: 0xff20_0000, value: 0x8b00_0000 }, row_count())) by (compute_only);
    lemma_holds_row(f, row_count());
    let k = choose|j: int| 0 <= j < row_count() && row_fixed(j) == f;
    assert(row_add_is_add(row_count())) by (compute_only);
    lemma_row_add(k, row_count());
    assert(ADD_X1_X1_X2_ROR & 0xff20_0000u32 == 0x8b00_0000u32 && ADD_X1_X1_X2_ROR & 0x00c0_0000u32 == 0x00c0_0000u32) by (compute_only);
    assert(row_reserved(k)[0] == (FixedBits { mask: 0x00c0_0000, value: 0x00c0_0000 }));
    assert(ADD_X1_X1_X2_ROR & row_reserved(k)[0].mask == row_reserved(k)[0].value);
    assert(matches_any(row_reserved(k), ADD_X1_X1_X2_ROR));
    lemma_arm_step_is_row(lacking, decided, m, ADD_X1_X1_X2_ROR, k);
}

} // verus!
