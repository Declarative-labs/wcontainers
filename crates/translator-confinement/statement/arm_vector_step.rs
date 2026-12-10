//! A VECTOR WORD UNDER [`arm_step`] (arm_vector.rs's entries, the last of the statement's list, the hints among them):
//! it decodes as its own entry, touches no memory, raises no SVC, keeps every register the machine holds, and goes on
//! to the next word or ends the run ([`lemma_vector_step`]).

use super::*;
use super::model::*;
use super::arm_step::*;
use super::arm_rows::*;
use super::arm_access_rows::*;
use super::arm_vector::*;
use core::convert::Infallible;
use vstd::pervasive::arbitrary;
use wcontainers_processor_architecture_arm64::{Exception, Instruction, Processor};
use wcontainers_processor_architecture_arm64::encoding::FixedBits;
use wcontainers_processor_architecture_arm64::step::{
    StatedEffect, completed, decodes_as, finished, first_decoded, is_applied, is_hint_without_feature, lacks, matches_any, raised,
    stated_applied, stated_effect,
};

verus! {

broadcast use vstd::array::group_array_axioms;

/// Every vector entry before `n` is apart from every integer and branch row, every load and store row, and every vector
/// entry before it.
pub open spec fn vectors_apart(n: int) -> bool
    decreases n,
{
    if n <= 0 {
        true
    } else {
        &&& apart_from_all(row_patterns(), vector_patterns()[n - 1], row_count())
        &&& apart_from_all(access_patterns(), vector_patterns()[n - 1], access_count())
        &&& apart_from_before(vector_patterns(), n - 1, n - 1)
        &&& vectors_apart(n - 1)
    }
}

proof fn lemma_vectors_apart(n: int, v: int)
    requires
        vectors_apart(n),
        0 <= v < n,
    ensures
        apart_from_all(row_patterns(), vector_patterns()[v], row_count()),
        apart_from_all(access_patterns(), vector_patterns()[v], access_count()),
        apart_from_before(vector_patterns(), v, v),
    decreases n,
{
    if v < n - 1 {
        lemma_vectors_apart(n - 1, v);
    }
}

/// The tables' lengths, that every vector entry is apart from everything before it in [`listed`], and that the tables'
/// lists are their fixed bits.
proof fn lemma_vector_tables()
    ensures
        vector_patterns().len() == vector_count(),
        row_patterns().len() == row_count(),
        access_patterns().len() == access_count(),
        vectors_apart(vector_count()),
        patterns_agree(row_count()),
        access_patterns_agree(access_count()),
{
    assert(vector_patterns().len() == vector_count() && row_patterns().len() == row_count()
        && access_patterns().len() == access_count() && vectors_apart(vector_count()) && patterns_agree(row_count())
        && access_patterns_agree(access_count())) by (compute_only);
}

/// THE WORD'S INSTRUCTION, FOR A VECTOR ENTRY: a word holding vector entry `v`'s fixed bits decodes, by the list's
/// order, as its instruction.
pub proof fn lemma_first_decoded_vector(w: u32, v: int)
    requires
        0 <= v < vector_count(),
        w & vector_fixed(v).mask == vector_fixed(v).value,
    ensures
        first_decoded(listed(), w, 0) == Some(vector_instruction(v)),
{
    lemma_vector_tables();
    lemma_vectors_apart(vector_count(), v);
    lemma_first_from_vector(w, v, 0);
}

proof fn lemma_first_from_vector(w: u32, v: int, j: int)
    requires
        0 <= v < vector_count(),
        0 <= j <= row_count() + access_count() + v,
        w & vector_fixed(v).mask == vector_fixed(v).value,
        vector_patterns().len() == vector_count(),
        apart_from_all(row_patterns(), vector_patterns()[v], row_count()),
        apart_from_all(access_patterns(), vector_patterns()[v], access_count()),
        apart_from_before(vector_patterns(), v, v),
        patterns_agree(row_count()),
        access_patterns_agree(access_count()),
    ensures
        first_decoded(listed(), w, j) == Some(vector_instruction(v)),
    decreases row_count() + access_count() + v - j,
{
    // The decode is known here only through the decode lemmas.
    hide(decodes_as);
    let k = row_count() + access_count() + v;
    assert(listed()[j] == listed_instruction(j));
    if j < row_count() {
        lemma_row_decodes(j);
        lemma_apart_from_all(row_patterns(), vector_fixed(v), row_count(), j);
        lemma_patterns_agree(row_count(), j);
        lemma_apart_word(row_fixed(j), vector_fixed(v), w);
        assert(!decodes_as(w, listed_instruction(j)));
        lemma_first_from_vector(w, v, j + 1);
    } else if j < row_count() + access_count() {
        let a = j - row_count();
        lemma_access_decodes(a);
        lemma_apart_from_all(access_patterns(), vector_fixed(v), access_count(), a);
        lemma_access_patterns_agree(access_count(), a);
        lemma_apart_word(access_fixed(a), vector_fixed(v), w);
        assert(!decodes_as(w, listed_instruction(j)));
        lemma_first_from_vector(w, v, j + 1);
    } else if j < k {
        let u = j - row_count() - access_count();
        lemma_vector(u);
        lemma_apart_before(vector_patterns(), v, v, u);
        lemma_apart_word(vector_fixed(u), vector_fixed(v), w);
        assert(!decodes_as(w, listed_instruction(j)));
        lemma_first_from_vector(w, v, j + 1);
    } else {
        lemma_vector(v);
        assert(decodes_as(w, vector_instruction(v)));
    }
}

/// A word holding a vector entry's fixed bits holds no load and store row's.
proof fn lemma_vector_not_held(w: u32, v: int, a: int)
    requires
        0 <= v < vector_count(),
        w & vector_fixed(v).mask == vector_fixed(v).value,
        0 <= a,
        apart_from_all(access_patterns(), vector_patterns()[v], access_count()),
        access_patterns_agree(access_count()),
    ensures
        held_from(w, a) is None,
    decreases access_count() - a,
{
    if a < access_count() {
        lemma_apart_from_all(access_patterns(), vector_fixed(v), access_count(), a);
        lemma_access_patterns_agree(access_count(), a);
        lemma_apart_word(access_fixed(a), vector_fixed(v), w);
        lemma_vector_not_held(w, v, a + 1);
    }
}

/// The processor once an effect that [`writes_one_vector`] completed: `completed`, with its SIMD and floating-point
/// register, its FPSR and its flags written.
pub open spec fn one_vector_after(p: Processor<Infallible>, effect: StatedEffect) -> Processor<Infallible> {
    let c = completed(p, effect);
    Processor {
        vector_registers: match effect.vector {
            Some((number, value)) => vstd::array::spec_array_update(c.vector_registers, number as int, value),
            None => c.vector_registers,
        },
        floating_point_status: match effect.status {
            Some(status) => status,
            None => c.floating_point_status,
        },
        condition_flags: match effect.flags {
            Some(flags) => flags,
            None => c.condition_flags,
        },
        ..c
    }
}

/// [`one_vector_after`] is the step `stated_applied` allows, for an effect that [`writes_one_vector`] and writes no
/// system register.
proof fn lemma_one_vector_applied(p: Processor<Infallible>, effect: StatedEffect)
    requires
        writes_one_vector(effect),
        effect.system is None,
    ensures
        stated_applied(completed(p, effect), effect, one_vector_after(p, effect)),
{
    let c = completed(p, effect);
    let q = one_vector_after(p, effect);
    assert(q.vector_registers@ == match effect.vector {
        Some((number, value)) => c.vector_registers@.update(number as int, value),
        None => c.vector_registers@,
    });
}

/// EVERY STEP `stated_applied` ALLOWS, of an effect that [`writes_one_vector`] and writes no system register, keeps the
/// general registers, the stack pointer and the unlisted registers, and is at the next instruction with no exception.
proof fn lemma_one_vector_keeps(p: Processor<Infallible>, effect: StatedEffect, q: Processor<Infallible>)
    requires
        writes_one_vector(effect),
        effect.system is None,
        stated_applied(completed(p, effect), effect, q),
    ensures
        q.general_purpose_registers@ == p.general_purpose_registers@,
        q.stack_pointer == p.stack_pointer,
        keeps_unlisted(p, q),
        q.exception is None,
        q.program_counter == p.program_counter.wrapping_add(4),
{
}

/// The model's processor after a vector entry's step: where the chip lacks it, at the next instruction for a hint and
/// UNDEFINED for any other; UNDEFINED where the word holds an unallocated pattern; else its stated effect
/// ([`one_vector_after`]) or exception.
pub open spec fn vector_after(lacking: Seq<FixedBits>, v: int, p: Processor<Infallible>, w: u32) -> Processor<Infallible> {
    if lacks(lacking, vector_fixed(v), w) {
        if is_hint_without_feature(vector_instruction(v), vector_fixed(v)) {
            finished(p, None)
        } else {
            raised(p, Exception::UndefinedInstruction)
        }
    } else if matches_any(vector_reserved(v), w) {
        raised(p, Exception::UndefinedInstruction)
    } else {
        match stated_effect(vector_instruction(v), p, w)->Some_0 {
            Err(exception) => raised(p, exception),
            Ok(effect) => one_vector_after(p, effect),
        }
    }
}

/// [`vector_after`] of a word the chip has, holding no unallocated pattern, whose stated effect is `effect`, is
/// [`one_vector_after`], a step [`vector_applied`] allows. The model's decode and effect are not opened here.
proof fn lemma_vector_effect_applied(lacking: Seq<FixedBits>, v: int, p: Processor<Infallible>, w: u32, effect: StatedEffect)
    requires
        !(lacks(lacking, vector_fixed(v), w) || matches_any(vector_reserved(v), w)),
        stated_effect(vector_instruction(v), p, w) == Some(Ok::<StatedEffect, Exception>(effect)),
        writes_one_vector(effect),
        effect.system is None,
    ensures
        vector_applied(lacking, v, p, w, vector_after(lacking, v, p, w)),
{
    hide(stated_effect);
    hide(lacks);
    hide(matches_any);
    assert(vector_after(lacking, v, p, w) == one_vector_after(p, effect));
    lemma_one_vector_applied(p, effect);
}

/// [`vector_after`] of a word the chip lacks is the step [`vector_applied`] allows: at the next instruction for a hint,
/// UNDEFINED for any other. The model's decode and effect are not opened here.
proof fn lemma_vector_lacked_applied(lacking: Seq<FixedBits>, v: int, p: Processor<Infallible>, w: u32)
    requires
        lacks(lacking, vector_fixed(v), w),
    ensures
        vector_applied(lacking, v, p, w, vector_after(lacking, v, p, w)),
{
    hide(stated_effect);
    hide(lacks);
    hide(matches_any);
    assert(vector_after(lacking, v, p, w) == if is_hint_without_feature(vector_instruction(v), vector_fixed(v)) {
        finished(p, None)
    } else {
        raised(p, Exception::UndefinedInstruction)
    });
}

/// [`vector_after`] is a step [`vector_applied`] allows.
proof fn lemma_vector_after_applied(lacking: Seq<FixedBits>, v: int, p: Processor<Infallible>, w: u32)
    requires
        vector_meaning(v),
    ensures
        vector_applied(lacking, v, p, w, vector_after(lacking, v, p, w)),
{
    assert(stated_effect(vector_instruction(v), p, w) is Some);
    if lacks(lacking, vector_fixed(v), w) {
        lemma_vector_lacked_applied(lacking, v, p, w);
    } else if !matches_any(vector_reserved(v), w) {
        match stated_effect(vector_instruction(v), p, w)->Some_0 {
            Ok(effect) => {
                assert(writes_one_vector(effect));
                assert(effect.system is None);
                lemma_vector_effect_applied(lacking, v, p, w, effect);
            },
            Err(_) => {},
        }
    }
}

/// EVERY STEP [`vector_applied`] ALLOWS keeps the general registers, the stack pointer and the unlisted registers,
/// raises no SVC, and is at the next instruction or raised an exception.
proof fn lemma_vector_applied_keeps(lacking: Seq<FixedBits>, v: int, p: Processor<Infallible>, w: u32, q: Processor<Infallible>)
    requires
        vector_meaning(v),
        vector_applied(lacking, v, p, w, q),
    ensures
        q.general_purpose_registers@ == p.general_purpose_registers@,
        q.stack_pointer == p.stack_pointer,
        keeps_unlisted(p, q),
        !(q.exception matches Some(Exception::SupervisorCall { .. })),
        q.exception is Some || q.program_counter == p.program_counter.wrapping_add(4),
{
    assert(stated_effect(vector_instruction(v), p, w) is Some);
    if !(lacks(lacking, vector_fixed(v), w) || matches_any(vector_reserved(v), w)) {
        match stated_effect(vector_instruction(v), p, w)->Some_0 {
            Ok(effect) => {
                assert(writes_one_vector(effect));
                assert(effect.system is None);
                lemma_one_vector_keeps(p, effect, q);
            },
            Err(_) => {},
        }
    }
}

/// UNDER [`arm_step`] A VECTOR WORD touches no memory, raises no SVC, keeps the unlisted registers, every general
/// register and the stack pointer, and goes on to the next word or ends the run, from every machine, on every chip.
pub proof fn lemma_vector_step(lacking: Seq<FixedBits>, decided: Decided, m: Machine, w: u32, v: int)
    requires
        0 <= v < vector_count(),
        w & vector_fixed(v).mask == vector_fixed(v).value,
        m.x.len() == 31,
    ensures
        ({
            let s = arm_step(lacking, decided)(m, w);
            &&& s.accesses.len() == 0 && !s.system_call
            &&& s.after.unlisted == m.unlisted && s.after.x == m.x && s.after.sp == m.sp
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        }),
{
    lemma_vector(v);
    lemma_vector_tables();
    lemma_vectors_apart(vector_count(), v);
    lemma_first_decoded_vector(w, v);
    lemma_vector_not_held(w, v, 0);
    let p = processor_at(m);
    let memory = arbitrary::<GuestMemory>();
    let q0 = vector_after(lacking, v, p, w);
    lemma_vector_after_applied(lacking, v, p, w);
    assert(is_applied(lacking, decided.0, decided.1, vector_instruction(v), p, memory, w, q0, memory));
    assert(listed_step(lacking, decided, p, memory, w, q0, memory));
    let t = choose|t: (Processor<Infallible>, GuestMemory, GuestMemory)| listed_step(lacking, decided, p, t.1, w, t.0, t.2);
    assert(listed_step(lacking, decided, p, (q0, memory, memory).1, w, (q0, memory, memory).0, (q0, memory, memory).2));
    assert(listed_step(lacking, decided, p, t.1, w, t.0, t.2));
    assert(is_applied(lacking, decided.0, decided.1, vector_instruction(v), p, t.1, w, t.0, t.2));
    assert(vector_applied(lacking, v, p, w, t.0));
    lemma_vector_applied_keeps(lacking, v, p, w, t.0);
    lemma_registers_view(m.x);
    lemma_next_pc(m.pc);
    assert(held_access(w) is None);
    assert(touched(p, w) == Seq::<(int, nat)>::empty());
    let s = stepped_from(m, t.0, touched(p, w));
    assert(s.after.x =~= m.x);
    assert(arm_step(lacking, decided)(m, w) == s);
}

} // verus!
