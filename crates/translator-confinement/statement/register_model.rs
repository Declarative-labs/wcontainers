//! THE REGISTER-ONLY MEANINGS ARE MET BY ARM'S MODEL WITH THEIR REGISTER WRITTEN: compose.rs `keeps_but` (the meaning
//! of every register-only piece and of the link moves) and copy.rs `copied_means` (a copied register-only word) each
//! let one register `rd` change. A witness whose step writes no register would leave that frame term unshown: with it
//! dropped, the meaning would hold of no word that writes a register, and nothing would notice. Here the model's own
//! step writes `rd`:
//! - `add x1, x1, x2` (ADD, shifted register, 64 bits) from Arm's decode of the word, the operands of the Arm ARM's
//!   encoding diagram ([`add_operands`]) and the model's `integer_effect` ([`model_add`], [`lemma_model_add`]): x1
//!   becomes x1 + x2 modulo 2^64 ([`adds_by_value`]); `add x1, xzr, x2` reads Rn 31 as zero ([`lemma_model_add_zero`]);
//! - `movz` and `movk` of any register below 31, any half and shift (move_model.rs [`lemma_model_move`]);
//! - `add x1, x1, x2, ror #0`: shift 11 is reserved for ADD, so the word is UNDEFINED and the run ends there
//!   ([`lemma_model_add_reserved`]); this is the model's way of an integer word it refuses (move_model.rs
//!   `integer_step`'s first arm).
//!
//! Each runs on a machine whose run goes on ([`running`]): the model's step keeps the run's `ended` as it finds it, and
//! a register-only meaning is about a step taken.

use super::*;
use super::model::*;
use super::move_model::*;
use super::access::two_to_64;
use super::compose::{keeps_but, meant, Desc};
use super::copy::copied_means;
use super::meaning::stops;
use super::access_model::lemma_field;
use core::convert::Infallible;
use wcontainers_processor_architecture_arm64::Processor;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::encoding::Field;
use wcontainers_processor_architecture_arm64::integer::{FlagSetting, IntegerOperation, decoded_integer, integer_effect, operands_read, source_value};
use wcontainers_processor_architecture_arm64::operand::{Operand, OperandAccess, RegisterThirtyOne, RegisterWidth, Rotation};

verus! {

broadcast use vstd::array::group_array_axioms;

/// ADD (shifted register), 64 bits: `Xd, Xn, Xm{, shift #amount}`; Rd<4:0> written, Rn<9:5> and Rm<20:16> read (31
/// the zero register), shift<23:22> (11, ROR, reserved), imm6<15:10>.
pub open spec fn add_operands() -> Seq<Operand> {
    seq![
        Operand::GeneralPurposeRegister {
            number: Field { lowest_bit: 0, width: 5 },
            width: RegisterWidth::Bits64,
            thirty_one: RegisterThirtyOne::ZeroRegister,
            access: OperandAccess::Written,
        },
        Operand::GeneralPurposeRegister {
            number: Field { lowest_bit: 5, width: 5 },
            width: RegisterWidth::Bits64,
            thirty_one: RegisterThirtyOne::ZeroRegister,
            access: OperandAccess::Read,
        },
        Operand::ShiftedRegister {
            number: Field { lowest_bit: 16, width: 5 },
            shift_type: Field { lowest_bit: 22, width: 2 },
            amount: Field { lowest_bit: 10, width: 6 },
            width: RegisterWidth::Bits64,
            rotation: Rotation::Reserved,
        },
    ]
}

/// `add x1, x1, x2`.
pub const ADD_X1_X1_X2: u32 = 0x8b02_0021;

/// `add x1, xzr, x2`: Rn 31 is the zero register in this form, not the stack pointer.
pub const ADD_X1_XZR_X2: u32 = 0x8b02_03e1;

/// `add x1, x1, x2, ror #0`: shift 11, which ADD reserves.
pub const ADD_X1_X1_X2_ROR: u32 = 0x8bc2_0021;

/// `add x1, x1, x2, lsl #32`: imm6 32, its top bit set.
pub const ADD_X1_X1_X2_LSL32: u32 = 0x8b02_8021;

/// `add x0, x1, x2`: the word of the pinned piece (copy.rs `pin_copied_add`).
pub const ADD_X0_X1_X2: u32 = 0x8b02_0020;

/// The machine with its run going on.
pub open spec fn running(m: Machine) -> Machine {
    Machine { ended: false, ..m }
}

/// The model's step of an ADD (shifted register) word, from the processor at the machine.
pub open spec fn model_add(m: Machine, w: u32) -> Stepped {
    integer_step(processor_at(m), m, w, add_operands(), decoded_integer(word_bits(w))->Some_0)
}

/// The model's step of an ADD word on a running machine.
pub open spec fn add_step() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| model_add(running(m), w)
}

/// A step that takes none once its run has ended (statement.rs `run` takes none there either): the machine stays as it
/// is, touching nothing.
pub open spec fn halting(step: spec_fn(Machine, u32) -> Stepped) -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| if m.ended { Stepped { after: m, accesses: Seq::empty(), system_call: false } } else { step(m, w) }
}

/// A step whose register file is built anew from the 31 registers `step` leaves: the same registers, and nothing said of
/// any index beyond them.
pub open spec fn rebuilt(step: spec_fn(Machine, u32) -> Stepped) -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| {
        let s = step(m, w);
        Stepped { after: Machine { x: Seq::new(31, |i: int| s.after.x[i]), ..s.after }, ..s }
    }
}

/// The model's step of a move word on a running machine.
pub open spec fn move_step() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| model_move(running(m), w)
}

/// Arm's decode of both ADD words: ADD (shifted register), not setting the flags; the shift is not decoded there.
proof fn lemma_decode_adds()
    ensures
        decoded_integer(word_bits(ADD_X1_X1_X2)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        decoded_integer(word_bits(ADD_X1_X1_X2_ROR)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        decoded_integer(word_bits(ADD_X1_XZR_X2)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
{
    reveal(decoded_integer);
    assert(decoded_integer(word_bits(ADD_X1_X1_X2)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    assert(decoded_integer(word_bits(ADD_X1_X1_X2_ROR)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    assert(decoded_integer(word_bits(ADD_X1_XZR_X2)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
}

/// Arm's decode of the shifted ADD and of the piece's ADD: ADD (shifted register), not setting the flags.
pub proof fn lemma_decode_more_adds()
    ensures
        decoded_integer(word_bits(ADD_X1_X1_X2_LSL32)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        decoded_integer(word_bits(ADD_X0_X1_X2)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
{
    reveal(decoded_integer);
    assert(decoded_integer(word_bits(ADD_X1_X1_X2_LSL32)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    assert(decoded_integer(word_bits(ADD_X0_X1_X2)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
}

/// The fields of the shifted ADD (Rd 1, Rn 1, Rm 2, shift 0, imm6 32) and of the piece's (Rd 0, Rn 1, Rm 2, shift 0,
/// imm6 0), as the model reads them.
pub proof fn lemma_more_add_fields()
    ensures
        (Field { lowest_bit: 0, width: 5 }).value(ADD_X1_X1_X2_LSL32) == 1,
        (Field { lowest_bit: 5, width: 5 }).value(ADD_X1_X1_X2_LSL32) == 1,
        (Field { lowest_bit: 16, width: 5 }).value(ADD_X1_X1_X2_LSL32) == 2,
        (Field { lowest_bit: 22, width: 2 }).value(ADD_X1_X1_X2_LSL32) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(ADD_X1_X1_X2_LSL32) == 32,
        (Field { lowest_bit: 0, width: 5 }).value(ADD_X0_X1_X2) == 0,
        (Field { lowest_bit: 5, width: 5 }).value(ADD_X0_X1_X2) == 1,
        (Field { lowest_bit: 16, width: 5 }).value(ADD_X0_X1_X2) == 2,
        (Field { lowest_bit: 22, width: 2 }).value(ADD_X0_X1_X2) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(ADD_X0_X1_X2) == 0,
{
    vstd::bits::lemma_low_bits_mask_values();
    let s = ADD_X1_X1_X2_LSL32 as u64;
    assert((s >> 0u64) & 0x1fu64 == 1u64 && (s >> 5u64) & 0x1fu64 == 1u64 && (s >> 16u64) & 0x1fu64 == 2u64
        && (s >> 22u64) & 0x3u64 == 0u64 && (s >> 10u64) & 0x3fu64 == 32u64) by (bit_vector)
        requires
            s == 0x8b02_8021u64;
    lemma_field(ADD_X1_X1_X2_LSL32, 0, 5, 0x1f, 1);
    lemma_field(ADD_X1_X1_X2_LSL32, 5, 5, 0x1f, 1);
    lemma_field(ADD_X1_X1_X2_LSL32, 16, 5, 0x1f, 2);
    lemma_field(ADD_X1_X1_X2_LSL32, 22, 2, 0x3, 0);
    lemma_field(ADD_X1_X1_X2_LSL32, 10, 6, 0x3f, 32);
    let z = ADD_X0_X1_X2 as u64;
    assert((z >> 0u64) & 0x1fu64 == 0u64 && (z >> 5u64) & 0x1fu64 == 1u64 && (z >> 16u64) & 0x1fu64 == 2u64
        && (z >> 22u64) & 0x3u64 == 0u64 && (z >> 10u64) & 0x3fu64 == 0u64) by (bit_vector)
        requires
            z == 0x8b02_0020u64;
    lemma_field(ADD_X0_X1_X2, 0, 5, 0x1f, 0);
    lemma_field(ADD_X0_X1_X2, 5, 5, 0x1f, 1);
    lemma_field(ADD_X0_X1_X2, 16, 5, 0x1f, 2);
    lemma_field(ADD_X0_X1_X2, 22, 2, 0x3, 0);
    lemma_field(ADD_X0_X1_X2, 10, 6, 0x3f, 0);
}

/// THE MODEL AT AN ADD (shifted register, LSL) OF REGISTERS BELOW 31: Xd becomes Xn + (Xm << amount) modulo 2^64, and
/// the run goes on to the next word, nothing else changed (Arm ARM, ADD (shifted register): `operand2 = ShiftReg(m,
/// shift_type, amount, datasize)`, `result = AddWithCarry(operand1, operand2, '0')`).
pub proof fn lemma_model_add_lsl(m: Machine, w: u32, d: nat, n: nat, k: nat, amount: nat)
    requires
        decoded_integer(word_bits(w)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        (Field { lowest_bit: 0, width: 5 }).value(w) == d,
        (Field { lowest_bit: 5, width: 5 }).value(w) == n,
        (Field { lowest_bit: 16, width: 5 }).value(w) == k,
        (Field { lowest_bit: 22, width: 2 }).value(w) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(w) == amount,
        d < 31 && n < 31 && k < 31,
    ensures
        model_add(m, w) == (Stepped {
            after: Machine {
                x: m.x.update(d as int, ((m.x[n as int] + (m.x[k as int] * pow2(amount)) % two_to_64()) % two_to_64()) as u64),
                pc: (m.pc + 4) as u64,
                ..m
            },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    // The model's step is proven apart and its definition closed here, so the postcondition is checked with only its
    // outcome known.
    hide(model_add);
    let shifted = (m.x[k as int] as int * pow2(amount)) % (pow2(64) as int);
    assert(model_add(m, w) == (Stepped {
        after: Machine { x: m.x.update(d as int, ((m.x[n as int] + shifted) % two_to_64()) as u64), pc: (m.pc + 4) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    })) by {
        vstd::arithmetic::power2::lemma2_to64();
        vstd::arithmetic::div_mod::lemma_mod_bound(m.x[k as int] as int * pow2(amount), pow2(64) as int);
        lemma_add_lsl_read(m, w, d, n, k, amount);
        lemma_add_effect(m, w, d, m.x[n as int] as int, shifted);
    }
    vstd::arithmetic::power2::lemma2_to64();
}

/// What the model reads of an ADD (shifted register, LSL) word with Rm below 31: Rd, the value of Rn (0 for 31, the zero
/// register in this form) and Xm << amount modulo 2^64, one operand at a time (operands_read, one level each).
proof fn lemma_add_lsl_read(m: Machine, w: u32, d: nat, n: nat, k: nat, amount: nat)
    requires
        (Field { lowest_bit: 0, width: 5 }).value(w) == d,
        (Field { lowest_bit: 5, width: 5 }).value(w) == n,
        (Field { lowest_bit: 16, width: 5 }).value(w) == k,
        (Field { lowest_bit: 22, width: 2 }).value(w) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(w) == amount,
        k < 31,
    ensures
        operands_read(processor_at(m), w, add_operands()) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![if n < 31 { m.x[n as int] as int } else { 0 }, (m.x[k as int] as int * pow2(amount)) % (pow2(64) as int)],
        )),
{
    lemma_add_reads_rd(m, w, d);
    lemma_add_reads_rn(m, w, n);
    lemma_add_reads_rm(m, w, k, amount);
    lemma_add_reads_combine(m, w, d, if n < 31 { m.x[n as int] as int } else { 0int }, (m.x[k as int] as int * pow2(amount)) % (pow2(64) as int));
}

/// ADD's three operands read one at a time make its operand list's reading: Rd, then the values of Rn and Rm.
proof fn lemma_add_reads_combine(m: Machine, w: u32, d: nat, v: int, shifted: int)
    requires
        operands_read(processor_at(m), w, seq![add_operands()[0]]) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            Seq::<int>::empty(),
        )),
        source_value(processor_at(m), w, add_operands()[1]) == Some(v),
        source_value(processor_at(m), w, add_operands()[2]) == Some(shifted),
    ensures
        operands_read(processor_at(m), w, add_operands()) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![v, shifted],
        )),
{
    let p = processor_at(m);
    let ops = add_operands();
    let s2 = seq![ops[0], ops[1]];
    assert(s2.drop_last() =~= seq![ops[0]]);
    assert(ops.drop_last() =~= s2);
    reveal_with_fuel(operands_read, 1);
    assert(operands_read(p, w, s2) == Some((
        Some((d as u32, RegisterThirtyOne::ZeroRegister)),
        Some(RegisterWidth::Bits64),
        seq![v],
    ))) by {
        assert(Seq::<int>::empty().push(v) =~= seq![v]);
    }
    assert(operands_read(p, w, ops) == Some((
        Some((d as u32, RegisterThirtyOne::ZeroRegister)),
        Some(RegisterWidth::Bits64),
        seq![v, shifted],
    ))) by {
        assert(seq![v].push(shifted) =~= seq![v, shifted]);
    }
}

/// What the model reads of ADD's first operand: the register it writes, Rd, 31 the zero register, at 64 bits.
proof fn lemma_add_reads_rd(m: Machine, w: u32, d: nat)
    requires
        (Field { lowest_bit: 0, width: 5 }).value(w) == d,
    ensures
        operands_read(processor_at(m), w, seq![add_operands()[0]]) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            Seq::<int>::empty(),
        )),
{
    let ops = add_operands();
    assert(seq![ops[0]].drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(operands_read, 2);
}

/// What the model reads of ADD's second operand: the value of Xn, 0 for 31 (the zero register in this form).
proof fn lemma_add_reads_rn(m: Machine, w: u32, n: nat)
    requires
        (Field { lowest_bit: 5, width: 5 }).value(w) == n,
    ensures
        source_value(processor_at(m), w, add_operands()[1]) == Some(if n < 31 { m.x[n as int] as int } else { 0 }),
{
    let p = processor_at(m);
    super::model::lemma_registers_from(m.x, 31);
    assert(p.general_purpose_registers@.len() == 31);
    assert(n < 31 ==> p.general_purpose_registers@[n as int] == m.x[n as int]);
    vstd::arithmetic::power2::lemma2_to64();
    (Field { lowest_bit: 5, width: 5 }).lemma_value_below(w, 5);
    if n < 31 {
        vstd::arithmetic::div_mod::lemma_small_mod(m.x[n as int] as nat, pow2(64));
    } else {
        vstd::arithmetic::div_mod::lemma_small_mod(0, pow2(64));
    }
}

/// What the model reads of ADD's third operand with Rm below 31 and shift LSL: Xm << amount modulo 2^64.
proof fn lemma_add_reads_rm(m: Machine, w: u32, k: nat, amount: nat)
    requires
        (Field { lowest_bit: 16, width: 5 }).value(w) == k,
        (Field { lowest_bit: 22, width: 2 }).value(w) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(w) == amount,
        k < 31,
    ensures
        source_value(processor_at(m), w, add_operands()[2]) == Some((m.x[k as int] as int * pow2(amount)) % (pow2(64) as int)),
{
    let p = processor_at(m);
    super::model::lemma_registers_from(m.x, 31);
    assert(p.general_purpose_registers@.len() == 31);
    let xk = m.x[k as int];
    assert(p.general_purpose_registers@[k as int] == xk);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    (Field { lowest_bit: 10, width: 6 }).lemma_value_below(w, 6);
    vstd::arithmetic::div_mod::lemma_small_mod(xk as nat, pow2(64));
}

/// The model at an ADD word, not setting the flags, whose operands it reads as Rd below 31 and the values `a` and `b`:
/// Rd becomes a + b modulo 2^64 and the run goes on to the next word, nothing else changed.
proof fn lemma_add_effect(m: Machine, w: u32, d: nat, a: int, b: int)
    requires
        decoded_integer(word_bits(w)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        d < 31,
        0 <= a < 0x1_0000_0000_0000_0000 && 0 <= b < 0x1_0000_0000_0000_0000,
        operands_read(processor_at(m), w, add_operands()) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![a, b],
        )),
    ensures
        model_add(m, w) == (Stepped {
            after: Machine { x: m.x.update(d as int, ((a + b) % two_to_64()) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    // The values are 64-bit ones.
    assert(seq![a, b] =~= seq![(a as u64) as int, (b as u64) as int]);
    lemma_add_outcome(processor_at(m), w, add_operands(), d, a as u64, b as u64);
    lemma_integer_step_writes(processor_at(m), m, w, add_operands(), decoded_integer(word_bits(w))->Some_0, d as u32,
        ((a + b) % two_to_64()) as u64, RegisterThirtyOne::ZeroRegister);
}

/// The model's ADD (not setting the flags) on any operands it reads as Rd (31 the zero register), 64 bits and the
/// 64-bit values `a` and `b`: Rd is written with a + b modulo 2^64 (Arm ARM, ADD: `AddWithCarry(operand1, operand2,
/// '0')`, its low 64 bits).
proof fn lemma_add_outcome(p: Processor<Infallible>, w: u32, operands: Seq<Operand>, d: nat, a: u64, b: u64)
    requires
        operands_read(p, w, operands) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![a as int, b as int],
        )),
    ensures
        integer_effect(p, w, operands, IntegerOperation::Add(FlagSetting::Preserves)) is Ok,
        integer_effect(p, w, operands, IntegerOperation::Add(FlagSetting::Preserves))->Ok_0.0
            == Some((d as u32, ((a + b) % two_to_64()) as u64, RegisterThirtyOne::ZeroRegister)),
{
    // The effect is proven in its own query and its definition closed here, so the postcondition is checked with only
    // its outcome known.
    hide(integer_effect);
    lemma_add_written(p, w, operands, d, a, b);
}

/// The register [`lemma_add_outcome`] states ADD writes, proven from the model's integer effect.
proof fn lemma_add_written(p: Processor<Infallible>, w: u32, operands: Seq<Operand>, d: nat, a: u64, b: u64)
    requires
        operands_read(p, w, operands) == Some((
            Some((d as u32, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![a as int, b as int],
        )),
    ensures
        ({
            let effect = integer_effect(p, w, operands, IntegerOperation::Add(FlagSetting::Preserves));
            &&& effect is Ok
            &&& effect->Ok_0.0 is Some
            &&& effect->Ok_0.0->Some_0.0 == d as u32
            &&& effect->Ok_0.0->Some_0.1 == ((a + b) % two_to_64()) as u64
            &&& effect->Ok_0.0->Some_0.2 == RegisterThirtyOne::ZeroRegister
        }),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    assert(pow2(64) == 0x1_0000_0000_0000_0000);
    let sources = seq![a as int, b as int].map_values(|value: int| value as u64);
    assert(sources =~= seq![a, b]);
    vstd::arithmetic::div_mod::lemma_small_mod(a as nat, pow2(64));
    vstd::arithmetic::div_mod::lemma_small_mod(b as nat, pow2(64));
    vstd::arithmetic::div_mod::lemma_small_mod(((a + b) % two_to_64()) as nat, pow2(64));
    // The register written is the one read as Rd, with what its 31 names there (integer_effect copies both).
    assert(integer_effect(p, w, operands, IntegerOperation::Add(FlagSetting::Preserves))->Ok_0.0
        == Some((d as u32, ((a + b) % two_to_64()) as u64, RegisterThirtyOne::ZeroRegister)));
}

/// The fields of both ADD words, as the model reads them: Rd 1, Rn 1, Rm 2, imm6 0; shift 0, and 3 in the reserved one.
proof fn lemma_add_fields()
    ensures
        (Field { lowest_bit: 0, width: 5 }).value(ADD_X1_X1_X2) == 1,
        (Field { lowest_bit: 5, width: 5 }).value(ADD_X1_X1_X2) == 1,
        (Field { lowest_bit: 16, width: 5 }).value(ADD_X1_X1_X2) == 2,
        (Field { lowest_bit: 22, width: 2 }).value(ADD_X1_X1_X2) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(ADD_X1_X1_X2) == 0,
        (Field { lowest_bit: 0, width: 5 }).value(ADD_X1_X1_X2_ROR) == 1,
        (Field { lowest_bit: 5, width: 5 }).value(ADD_X1_X1_X2_ROR) == 1,
        (Field { lowest_bit: 16, width: 5 }).value(ADD_X1_X1_X2_ROR) == 2,
        (Field { lowest_bit: 22, width: 2 }).value(ADD_X1_X1_X2_ROR) == 3,
        (Field { lowest_bit: 10, width: 6 }).value(ADD_X1_X1_X2_ROR) == 0,
        (Field { lowest_bit: 0, width: 5 }).value(ADD_X1_XZR_X2) == 1,
        (Field { lowest_bit: 5, width: 5 }).value(ADD_X1_XZR_X2) == 31,
        (Field { lowest_bit: 16, width: 5 }).value(ADD_X1_XZR_X2) == 2,
        (Field { lowest_bit: 22, width: 2 }).value(ADD_X1_XZR_X2) == 0,
        (Field { lowest_bit: 10, width: 6 }).value(ADD_X1_XZR_X2) == 0,
{
    vstd::bits::lemma_low_bits_mask_values();
    let a = ADD_X1_X1_X2 as u64;
    let r = ADD_X1_X1_X2_ROR as u64;
    assert((a >> 0u64) & 0x1fu64 == 1u64 && (a >> 5u64) & 0x1fu64 == 1u64 && (a >> 16u64) & 0x1fu64 == 2u64
        && (a >> 22u64) & 0x3u64 == 0u64 && (a >> 10u64) & 0x3fu64 == 0u64) by (bit_vector)
        requires
            a == 0x8b02_0021u64;
    assert((r >> 0u64) & 0x1fu64 == 1u64 && (r >> 5u64) & 0x1fu64 == 1u64 && (r >> 16u64) & 0x1fu64 == 2u64
        && (r >> 22u64) & 0x3u64 == 3u64 && (r >> 10u64) & 0x3fu64 == 0u64) by (bit_vector)
        requires
            r == 0x8bc2_0021u64;
    lemma_field(ADD_X1_X1_X2, 0, 5, 0x1f, 1);
    lemma_field(ADD_X1_X1_X2, 5, 5, 0x1f, 1);
    lemma_field(ADD_X1_X1_X2, 16, 5, 0x1f, 2);
    lemma_field(ADD_X1_X1_X2, 22, 2, 0x3, 0);
    lemma_field(ADD_X1_X1_X2, 10, 6, 0x3f, 0);
    lemma_field(ADD_X1_X1_X2_ROR, 0, 5, 0x1f, 1);
    lemma_field(ADD_X1_X1_X2_ROR, 5, 5, 0x1f, 1);
    lemma_field(ADD_X1_X1_X2_ROR, 16, 5, 0x1f, 2);
    lemma_field(ADD_X1_X1_X2_ROR, 22, 2, 0x3, 3);
    lemma_field(ADD_X1_X1_X2_ROR, 10, 6, 0x3f, 0);
    let z = ADD_X1_XZR_X2 as u64;
    assert((z >> 0u64) & 0x1fu64 == 1u64 && (z >> 5u64) & 0x1fu64 == 31u64 && (z >> 16u64) & 0x1fu64 == 2u64
        && (z >> 22u64) & 0x3u64 == 0u64 && (z >> 10u64) & 0x3fu64 == 0u64) by (bit_vector)
        requires
            z == 0x8b02_03e1u64;
    lemma_field(ADD_X1_XZR_X2, 0, 5, 0x1f, 1);
    lemma_field(ADD_X1_XZR_X2, 5, 5, 0x1f, 31);
    lemma_field(ADD_X1_XZR_X2, 16, 5, 0x1f, 2);
    lemma_field(ADD_X1_XZR_X2, 22, 2, 0x3, 0);
    lemma_field(ADD_X1_XZR_X2, 10, 6, 0x3f, 0);
}

/// THE MODEL AT `add x1, x1, x2`: x1 becomes x1 + x2 modulo 2^64, and the run goes on to the next word, nothing else
/// changed (Arm ARM, ADD (shifted register): `result = AddWithCarry(operand1, ShiftReg(m, shift_type, amount), '0')`).
pub proof fn lemma_model_add(m: Machine)
    ensures
        model_add(m, ADD_X1_X1_X2) == (Stepped {
            after: Machine { x: m.x.update(1, ((m.x[1] + m.x[2]) % two_to_64()) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    lemma_decode_adds();
    lemma_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, pow2(64));
    assert(m.x[2] as int * pow2(0) == m.x[2] as int);
    lemma_add_lsl_read(m, ADD_X1_X1_X2, 1, 1, 2, 0);
    lemma_add_effect(m, ADD_X1_X1_X2, 1, m.x[1] as int, m.x[2] as int);
}

/// THE MODEL AT `add x1, xzr, x2`: x1 becomes x2 (Rn 31 reads zero in ADD (shifted register)), and the run goes on.
pub proof fn lemma_model_add_zero(m: Machine)
    ensures
        model_add(m, ADD_X1_XZR_X2) == (Stepped {
            after: Machine { x: m.x.update(1, m.x[2]), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    lemma_decode_adds();
    lemma_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::div_mod::lemma_small_mod(m.x[2] as nat, pow2(64));
    assert(m.x[2] as int * pow2(0) == m.x[2] as int);
    lemma_add_lsl_read(m, ADD_X1_XZR_X2, 1, 31, 2, 0);
    lemma_add_effect(m, ADD_X1_XZR_X2, 1, 0, m.x[2] as int);
    assert(((0 + m.x[2]) % two_to_64()) as u64 == m.x[2]);
}

/// ADD (shifted register) reserves ROR (Arm ARM: `if shift == '11' then UNDEFINED`): its shifted operand says so.
proof fn lemma_add_rotation_reserved()
    ensures
        match add_operands()[2] {
            Operand::ShiftedRegister { rotation, .. } => rotation == Rotation::Reserved,
            _ => false,
        },
{
}

/// The model reads no operands of `add x1, x1, x2, ror #0`: ShiftReg's ROR is reserved for ADD.
proof fn lemma_reserved_unread(m: Machine)
    ensures
        operands_read(processor_at(m), ADD_X1_X1_X2_ROR, add_operands()) is None,
{
    let w = ADD_X1_X1_X2_ROR;
    lemma_add_rotation_reserved();
    lemma_add_fields();
    let p = processor_at(m);
    let ops = add_operands();
    vstd::arithmetic::power2::lemma2_to64();
    assert(ops.drop_last().drop_last().drop_last() =~= Seq::<Operand>::empty());
    assert(ops.drop_last().drop_last() =~= seq![ops[0]]);
    assert(ops.drop_last() =~= seq![ops[0], ops[1]]);
    reveal_with_fuel(operands_read, 4);
    assert(operands_read(p, w, ops) is None) by {
        assert(seq![ops[0]].drop_last() =~= Seq::<Operand>::empty());
        assert(seq![ops[0], ops[1]].drop_last() =~= seq![ops[0]]);
    }
}

/// THE MODEL AT `add x1, x1, x2, ror #0`: UNDEFINED (ADD reserves shift 11), so the run ends there with nothing done.
pub proof fn lemma_model_add_reserved(m: Machine)
    ensures
        model_add(m, ADD_X1_X1_X2_ROR) == (Stepped { after: Machine { ended: true, ..m }, accesses: Seq::empty(), system_call: false }),
{
    lemma_decode_adds();
    lemma_reserved_unread(m);
    assert(integer_effect(processor_at(m), ADD_X1_X1_X2_ROR, add_operands(), IntegerOperation::Add(FlagSetting::Preserves)) is Err);
}

/// THE MODEL'S ADD BY VALUE (Arm ARM, ADD: the sum modulo 2^64): 5 + 7 is 12, and 0xffff_ffff_ffff_fff0 + 0x20 wraps
/// to 0x10; x2 and every other register stay.
proof fn adds_by_value(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        model_add(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X1_X1_X2).after.x[1] == 12u64,
        model_add(Machine { x: m.x.update(1, 0xffff_ffff_ffff_fff0u64).update(2, 0x20u64), ..m }, ADD_X1_X1_X2).after.x[1] == 0x10u64,
        model_add(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X1_X1_X2).after.x[2] == 7u64,
        model_add(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X1_X1_X2).after.x[3] == m.x[3],
        model_add(Machine { x: m.x.update(1, 5u64).update(2, 7u64), sp: 0x1000u64, ..m }, ADD_X1_XZR_X2).after.x[1] == 7u64,
{
    let a = Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m };
    let b = Machine { x: m.x.update(1, 0xffff_ffff_ffff_fff0u64).update(2, 0x20u64), ..m };
    lemma_model_add(a);
    lemma_model_add(b);
    lemma_model_add_zero(Machine { sp: 0x1000u64, ..a });
    assert(a.x[1] == 5 && a.x[2] == 7 && a.x[3] == m.x[3]);
    assert(b.x[1] == 0xffff_ffff_ffff_fff0u64 && b.x[2] == 0x20);
    assert(two_to_64() == 0x1_0000_0000_0000_0000);
}

/// THE MODEL'S SHIFTED ADD BY VALUE (Arm ARM, ADD (shifted register), LSL #32): 5 + (7 << 32) is 0x7_0000_0005; x2
/// stays.
proof fn shifted_adds_by_value(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        model_add(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X1_X1_X2_LSL32).after.x[1] == 0x7_0000_0005u64,
        model_add(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X1_X1_X2_LSL32).after.x[2] == 7u64,
{
    let a = Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m };
    lemma_decode_more_adds();
    lemma_more_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    let p = pow2(32);
    assert(p == 0x1_0000_0000);
    assert(a.x.len() == 31 && a.x[1] == 5u64 && a.x[2] == 7u64);
    lemma_model_add_lsl(a, ADD_X1_X1_X2_LSL32, 1, 1, 2, 32);
    let sa = model_add(a, ADD_X1_X1_X2_LSL32);
    // The lemma's sum at these values, then the arithmetic.
    assert(sa.after.x[1] == ((5int + (7int * 0x1_0000_0000int) % two_to_64()) % two_to_64()) as u64);
    assert((5int + (7int * 0x1_0000_0000int) % two_to_64()) % two_to_64() == 0x7_0000_0005) by (compute);
    assert(sa.after.x[1] == 0x7_0000_0005u64);
    assert(sa.after.x[2] == 7u64);
}

/// THE MODEL'S SHIFTED ADD BY VALUE, WRAPPING (Arm ARM, ADD (shifted register), LSL #32): 0xffff_ffff_0000_0001 << 32
/// loses its top half, giving 0x1_0000_0000 from 0.
proof fn shifted_adds_by_value_wrapping(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        model_add(Machine { x: m.x.update(1, 0u64).update(2, 0xffff_ffff_0000_0001u64), ..m }, ADD_X1_X1_X2_LSL32).after.x[1]
            == 0x1_0000_0000u64,
{
    let b = Machine { x: m.x.update(1, 0u64).update(2, 0xffff_ffff_0000_0001u64), ..m };
    lemma_decode_more_adds();
    lemma_more_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    let p = pow2(32);
    assert(p == 0x1_0000_0000);
    assert(b.x.len() == 31 && b.x[1] == 0u64 && b.x[2] == 0xffff_ffff_0000_0001u64);
    lemma_model_add_lsl(b, ADD_X1_X1_X2_LSL32, 1, 1, 2, 32);
    let sb = model_add(b, ADD_X1_X1_X2_LSL32);
    // The lemma's sum at these values, then the arithmetic.
    assert(sb.after.x[1] == ((0int + (0xffff_ffff_0000_0001int * 0x1_0000_0000int) % two_to_64()) % two_to_64()) as u64);
    assert((0int + (0xffff_ffff_0000_0001int * 0x1_0000_0000int) % two_to_64()) % two_to_64() == 0x1_0000_0000) by (compute);
    assert(sb.after.x[1] == 0x1_0000_0000u64);
}

/// THE REGISTER-ONLY MEANINGS, MET BY ARM'S MODEL WRITING THEIR REGISTER: `add x1, x1, x2` meets `keeps_but` and
/// `copied_means` with x1 (also as a step that takes none once its run has ended and builds its 31 registers anew,
/// which only `copied_means`'s running machines and registers below 31 let it), and a register-only piece's `meant`; every `movz` and `movk` of a register below 31 meets
/// `keeps_but` with it, and `copied_means` where it is not the frame's x28; the reserved ADD stops.
proof fn the_model_meets_register_only(a: Allowed)
    ensures
        keeps_but(add_step(), ADD_X1_X1_X2, 1, false),
        copied_means(add_step(), ADD_X1_X1_X2, 1),
        copied_means(halting(rebuilt(add_step())), ADD_X1_X1_X2, 1),
        meant(add_step(), seq![ADD_X1_X1_X2], a, Desc::Register { j: 0, rd: 1, sp: false, bb: 0, cut: 0 }),
        stops(add_step(), ADD_X1_X1_X2_ROR),
        forall|rd: u32, half: u64, k: u64, keep: bool| rd < 31 && half < 0x1_0000 && k < 3
            ==> #[trigger] keeps_but(move_step(), move_word(rd, half, k, keep), rd as int, false),
        forall|rd: u32, half: u64, k: u64, keep: bool| rd < 31 && rd != 28 && half < 0x1_0000 && k < 3
            ==> #[trigger] copied_means(move_step(), move_word(rd, half, k, keep), rd as int),
{
    the_add_meets_register_only();
    the_halting_add_meets_copied();
    the_reserved_add_stops();
    the_moves_keep_but_their_register();
    the_moves_meet_copied();
}

/// `add x1, x1, x2` under the model meets `keeps_but` and `copied_means` with x1.
proof fn the_add_meets_register_only()
    ensures
        keeps_but(add_step(), ADD_X1_X1_X2, 1, false),
        copied_means(add_step(), ADD_X1_X1_X2, 1),
{
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] add_step()(m, ADD_X1_X1_X2);
        &&& s.accesses.len() == 0 && !s.system_call && !s.after.ended
        &&& s.after.unlisted == m.unlisted && s.after.pc == (m.pc + 4) as u64
        &&& s.after.x.len() == 31
        &&& forall|r: int| r != 1 ==> s.after.x[r] == m.x[r]
        &&& s.after.sp == m.sp
    } by {
        lemma_model_add(running(m));
    }
}

/// The same add, as a step that takes none once its run has ended and builds its 31 registers anew, meets
/// `copied_means` with x1: only its running machines and registers below 31 let it.
proof fn the_halting_add_meets_copied()
    ensures
        copied_means(halting(rebuilt(add_step())), ADD_X1_X1_X2, 1),
{
    assert forall|m: Machine| m.x.len() == 31 && !m.ended implies {
        let s = #[trigger] halting(rebuilt(add_step()))(m, ADD_X1_X1_X2);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after.unlisted == m.unlisted && s.after.pc == (m.pc + 4) as u64
        &&& s.after.x.len() == 31
        &&& forall|r: int| 0 <= r < 31 && r != 1 ==> s.after.x[r] == #[trigger] m.x[r]
    } by {
        lemma_model_add(running(m));
        assert(running(m) == m);
    }
}

/// The reserved add stops.
proof fn the_reserved_add_stops()
    ensures
        stops(add_step(), ADD_X1_X1_X2_ROR),
{
    assert forall|m: Machine| #[trigger] add_step()(m, ADD_X1_X1_X2_ROR) == (Stepped {
        after: Machine { ended: true, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_model_add_reserved(running(m));
    }
}

/// Every `movz` and `movk` of a register below 31 meets `keeps_but` with it.
proof fn the_moves_keep_but_their_register()
    ensures
        forall|rd: u32, half: u64, k: u64, keep: bool| rd < 31 && half < 0x1_0000 && k < 3
            ==> #[trigger] keeps_but(move_step(), move_word(rd, half, k, keep), rd as int, false),
{
    assert forall|rd: u32, half: u64, k: u64, keep: bool| rd < 31 && half < 0x1_0000 && k < 3
        implies #[trigger] keeps_but(move_step(), move_word(rd, half, k, keep), rd as int, false) by {
        assert forall|m: Machine| m.x.len() == 31 implies {
            let s = #[trigger] move_step()(m, move_word(rd, half, k, keep));
            &&& s.accesses.len() == 0 && !s.system_call && !s.after.ended
            &&& s.after.unlisted == m.unlisted && s.after.pc == (m.pc + 4) as u64
            &&& s.after.x.len() == 31
            &&& forall|r: int| r != rd ==> s.after.x[r] == m.x[r]
            &&& s.after.sp == m.sp
        } by {
            lemma_model_move(running(m), rd, half, k, keep);
        }
    }
}

/// Every `movz` and `movk` of a register below 31 but the frame's x28 meets `copied_means` with it.
proof fn the_moves_meet_copied()
    ensures
        forall|rd: u32, half: u64, k: u64, keep: bool| rd < 31 && rd != 28 && half < 0x1_0000 && k < 3
            ==> #[trigger] copied_means(move_step(), move_word(rd, half, k, keep), rd as int),
{
    assert forall|rd: u32, half: u64, k: u64, keep: bool| rd < 31 && rd != 28 && half < 0x1_0000 && k < 3
        implies #[trigger] copied_means(move_step(), move_word(rd, half, k, keep), rd as int) by {
        assert forall|m: Machine| m.x.len() == 31 implies {
            let s = #[trigger] move_step()(m, move_word(rd, half, k, keep));
            &&& s.accesses.len() == 0 && !s.system_call && !s.after.ended
            &&& s.after.unlisted == m.unlisted && s.after.pc == (m.pc + 4) as u64
            &&& s.after.x.len() == 31
            &&& forall|r: int| r != rd ==> s.after.x[r] == #[trigger] m.x[r]
        } by {
            lemma_model_move(running(m), rd, half, k, keep);
        }
    }
}

} // verus!
