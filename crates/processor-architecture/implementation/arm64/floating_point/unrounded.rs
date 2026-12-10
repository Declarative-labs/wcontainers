//! The scalar floating-point instructions that round nothing, as Arm's pseudocode gives them
//! ([FABS (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FABS--scalar---Floating-point-absolute-value--scalar--),
//! [FNEG (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FNEG--scalar---Floating-point-negate--scalar--),
//! [FCSEL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCSEL--Floating-point-conditional-select--scalar--),
//! [FCMP](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMP--Floating-point-quiet-compare--scalar--),
//! [FCMPE](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMPE--Floating-point-signaling-compare--scalar--),
//! [FCCMP](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCCMP--Floating-point-conditional-quiet-compare--scalar--)
//! and [FCCMPE](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCCMPE--Floating-point-conditional-signaling-compare--scalar--)),
//! with the [FPUnpack](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPUnpack.3)
//! and [FPCompare](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPCompare.4)
//! they use. Each takes its precision from ftype, and its step is stated where FPCR's FEAT_AFP fields and trap enables
//! are clear.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2};
use vstd::prelude::*;

use crate::Processor;
use crate::condition_flags::{
    CONDITIONS, IMMEDIATE_CARRY, IMMEDIATE_NEGATIVE, IMMEDIATE_OVERFLOW, IMMEDIATE_ZERO, Nzcv,
};
use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::{
    ALTERNATE_HANDLING, FLUSH_HALF_TO_ZERO, FLUSH_TO_ZERO, FloatingPointOperation, INPUT_DENORMAL,
    INVALID_OPERATION, Precision, TRAP_ENABLES,
};
#[cfg(verus_keep_ghost)]
use crate::pseudocode::{condition_holds, nzcv_immediate, uint};

verus! {

/// ftype<23:22>: 00 single, 01 double and 11 half precision; 10 is UNDEFINED.
pub const FTYPE: Field = Field { lowest_bit: 22, width: 2 };

/// cond<15:12> of FCSEL, FCCMP and FCCMPE.
pub const CONDITION: Field = Field { lowest_bit: 12, width: 4 };

/// nzcv<3:0> of FCCMP and FCCMPE: the flags where the condition fails.
pub const FLAGS_IMMEDIATE: Field = Field { lowest_bit: 0, width: 4 };

/// opc<1> of FCMP and op of FCCMP, bit 4: set where every NaN signals (FCMPE, FCCMPE).
pub const SIGNALS: Field = Field { lowest_bit: 4, width: 1 };

/// opc<0> of FCMP, bit 3: set for the compare with zero.
pub const WITH_ZERO: Field = Field { lowest_bit: 3, width: 1 };

/// The type [FPUnpack](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPUnpack.3) gives an operand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatingPointType {
    Zero,
    Denormal,
    Nonzero,
    Infinity,
    QuietNaN,
    SignalingNaN,
}

/// Whether the relation states the step under this FPCR: FEAT_AFP's FIZ, AH and NEP and every trap enable clear, so
/// that NaNs, denormals and a scalar's upper bits are handled as without FEAT_AFP and each exception the instruction
/// raises sets its cumulative FPSR flag.
pub open spec fn is_stated_control(fpcr: u64) -> bool {
    fpcr & (ALTERNATE_HANDLING | TRAP_ENABLES) == 0
}

/// The precision of ftype: 00 single, 01 double, 11 half; none for 10, which is UNDEFINED.
pub open spec fn ftype_precision(ftype: nat) -> Option<Precision> {
    if ftype == 0 {
        Some(Precision::Single)
    } else if ftype == 1 {
        Some(Precision::Double)
    } else if ftype == 3 {
        Some(Precision::Half)
    } else {
        None
    }
}

/// N, the bits of a value of the precision.
pub open spec fn width(precision: Precision) -> u64 {
    match precision {
        Precision::Half | Precision::BFloat16 => 16,
        Precision::Single => 32,
        Precision::Double => 64,
    }
}

/// F, the bits of the fraction.
pub open spec fn fraction_width(precision: Precision) -> u64 {
    match precision {
        Precision::Half => 10,
        Precision::Single => 23,
        Precision::Double => 52,
        Precision::BFloat16 => 7,
    }
}

/// E, the bits of the exponent.
pub open spec fn exponent_width(precision: Precision) -> u64 {
    match precision {
        Precision::Half => 5,
        Precision::Single | Precision::BFloat16 => 8,
        Precision::Double => 11,
    }
}

/// Ones in the low `bits` bits, up to 63.
pub open spec fn low_ones(bits: u64) -> u64 {
    ((1u64 << bits) - 1) as u64
}

/// The sign bit, `op<N-1>`.
pub open spec fn sign_bit(precision: Precision) -> u64 {
    1u64 << ((width(precision) - 1) as u64)
}

/// The exponent, `op<N-2:F>`.
pub open spec fn exponent_field(op: u64, precision: Precision) -> u64 {
    (op >> fraction_width(precision)) & low_ones(exponent_width(precision))
}

/// The fraction, `op<F-1:0>`.
pub open spec fn fraction_field(op: u64, precision: Precision) -> u64 {
    op & low_ones(fraction_width(precision))
}

/// Whether FPCR flushes the precision's denormal inputs to zero: FZ16 for half precision, FZ for the others.
pub open spec fn flushes_inputs(precision: Precision, fpcr: u64) -> bool {
    match precision {
        Precision::Half => fpcr & FLUSH_HALF_TO_ZERO != 0,
        _ => fpcr & FLUSH_TO_ZERO != 0,
    }
}

/// FPUnpack's type: a zero exponent is Zero where the fraction is zero or FPCR flushes the input, Denormal otherwise;
/// an exponent of ones is Infinity for a zero fraction, else a NaN, quiet where the fraction's top bit is set; every
/// other exponent is Nonzero.
pub open spec fn unpacked_type(op: u64, precision: Precision, fpcr: u64) -> FloatingPointType {
    let (exp, frac) = (exponent_field(op, precision), fraction_field(op, precision));
    if exp == 0 {
        if frac == 0 || flushes_inputs(precision, fpcr) {
            FloatingPointType::Zero
        } else {
            FloatingPointType::Denormal
        }
    } else if exp == low_ones(exponent_width(precision)) {
        if frac == 0 {
            FloatingPointType::Infinity
        } else if frac & (1u64 << ((fraction_width(precision) - 1) as u64)) != 0 {
            FloatingPointType::QuietNaN
        } else {
            FloatingPointType::SignalingNaN
        }
    } else {
        FloatingPointType::Nonzero
    }
}

pub open spec fn is_nan(fptype: FloatingPointType) -> bool {
    fptype is QuietNaN || fptype is SignalingNaN
}

/// Whether FPUnpack raises Input Denormal: for a denormal of single or double precision that FZ flushes. FZ16 flushes
/// a half-precision one without it.
pub open spec fn raises_input_denormal(op: u64, precision: Precision, fpcr: u64) -> bool {
    &&& exponent_field(op, precision) == 0
    &&& fraction_field(op, precision) != 0
    &&& flushes_inputs(precision, fpcr)
    &&& !(precision is Half)
}

/// FPUnpack's value of a finite operand's magnitude, as a whole multiple of the precision's smallest denormal
/// `2^(2 - 2^(E-1) - F)`: the fraction for a zero exponent, `(2^F + frac) * 2^(exp - 1)` for the others.
pub open spec fn scaled_magnitude(op: u64, precision: Precision) -> nat {
    let (exp, frac) = (exponent_field(op, precision), fraction_field(op, precision));
    if exp == 0 {
        frac as nat
    } else {
        ((frac + pow2(fraction_width(precision) as nat)) * pow2((exp - 1) as nat)) as nat
    }
}

/// FPUnpack's value of a finite operand, so scaled, with its sign: zero for a Zero.
pub open spec fn scaled_value(op: u64, precision: Precision, fpcr: u64) -> int {
    if unpacked_type(op, precision, fpcr) is Zero {
        0
    } else if op & sign_bit(precision) != 0 {
        -scaled_magnitude(op, precision)
    } else {
        scaled_magnitude(op, precision) as int
    }
}

/// How the first value compares with the second, neither a NaN: -1 below, 0 equal, 1 above, an infinity beyond every
/// number on its side.
pub open spec fn value_order(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> int {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let (negative1, negative2) = (op1 & sign_bit(precision) != 0, op2 & sign_bit(precision) != 0);
    if type1 is Infinity && type2 is Infinity {
        if negative1 == negative2 {
            0
        } else if negative1 {
            -1
        } else {
            1
        }
    } else if type1 is Infinity {
        if negative1 {
            -1
        } else {
            1
        }
    } else if type2 is Infinity {
        if negative2 {
            1
        } else {
            -1
        }
    } else {
        let (value1, value2) = (scaled_value(op1, precision, fpcr), scaled_value(op2, precision, fpcr));
        if value1 == value2 {
            0
        } else if value1 < value2 {
            -1
        } else {
            1
        }
    }
}

/// [FPCompare](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPCompare.4):
/// the flags and the FPSR exception flags it raises. Each operand's FPUnpack may raise Input Denormal; where either is a
/// NaN the flags are 0011, raising Invalid Operation for a signaling NaN or where every NaN signals; else 0110 for equal
/// values, 1000 for less and 0010 for greater.
pub open spec fn compared(op1: u64, op2: u64, precision: Precision, signal_nans: bool, fpcr: u64) -> (Nzcv, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let denormal = raises_input_denormal(op1, precision, fpcr) || raises_input_denormal(op2, precision, fpcr);
    let unordered = is_nan(type1) || is_nan(type2);
    let invalid = unordered && (type1 is SignalingNaN || type2 is SignalingNaN || signal_nans);
    let raised = (if invalid {
        INVALID_OPERATION
    } else {
        0
    }) | (if denormal {
        INPUT_DENORMAL
    } else {
        0
    });
    let order = value_order(op1, op2, precision, fpcr);
    let flags = if unordered {
        Nzcv { negative: false, zero: false, carry: true, overflow: true }
    } else if order == 0 {
        Nzcv { negative: false, zero: true, carry: true, overflow: false }
    } else if order < 0 {
        Nzcv { negative: true, zero: false, carry: false, overflow: false }
    } else {
        Nzcv { negative: false, zero: false, carry: true, overflow: false }
    };
    (flags, raised)
}

/// Whether the operation is one of this file's.
pub open spec fn is_unrounded(operation: FloatingPointOperation) -> bool {
    operation is Absolute || operation is Negate || operation is ConditionalSelect || operation is Compare
        || operation is ConditionalCompare
}

/// `V[n, N]`, the low N bits of the register.
pub open spec fn register_bits<L>(processor: Processor<L>, number: nat, precision: Precision) -> u64 {
    uint(processor.vector_registers@[number as int] as int, width(precision) as nat) as u64
}

/// The step of the instruction on its operands of the precision: the flags it sets, the register it writes whole, as
/// (number, value), and FPSR after. FABS writes `'0':op<N-2:0>`, FNEG `op EOR sign bit`, FCSEL `V[n]` where the
/// condition holds and `V[m]` where it fails; FCMP sets FPCompare's flags of `V[n]` and `V[m]`, or of `V[n]` and +0.0
/// for the compare with zero; FCCMP sets them where the condition holds and the immediate's where it fails. Each
/// exception sets its cumulative flag in FPSR.
pub open spec fn unrounded_result<L>(
    processor: Processor<L>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
) -> (Option<Nzcv>, Option<(u32, u128)>, u64) {
    let (d, n, m) = (RD.value(word), RN.value(word), RM.value(word));
    let (op1, op2) = (register_bits(processor, n, precision), register_bits(processor, m, precision));
    let fpcr = processor.floating_point_control;
    let fpsr = processor.floating_point_status;
    let holds = condition_holds(CONDITION.value(word), processor.condition_flags);
    let signals = SIGNALS.value(word) == 1;
    match operation {
        FloatingPointOperation::Absolute => (None, Some((d as u32, (op1 & !sign_bit(precision)) as u128)), fpsr),
        FloatingPointOperation::Negate => (None, Some((d as u32, (op1 ^ sign_bit(precision)) as u128)), fpsr),
        FloatingPointOperation::ConditionalSelect => (
            None,
            Some(
                (
                    d as u32,
                    if holds {
                        op1
                    } else {
                        op2
                    } as u128,
                ),
            ),
            fpsr,
        ),
        FloatingPointOperation::Compare { .. } => {
            let second = if WITH_ZERO.value(word) == 1 {
                0
            } else {
                op2
            };
            let (flags, raised) = compared(op1, second, precision, signals, fpcr);
            (Some(flags), None, fpsr | raised)
        },
        _ => if holds {
            let (flags, raised) = compared(op1, op2, precision, signals, fpcr);
            (Some(flags), None, fpsr | raised)
        } else {
            (Some(nzcv_immediate(FLAGS_IMMEDIATE.value(word) as u64)), None, fpsr)
        },
    }
}

/// What the instruction does with the word: none for an operation not of this file; inside, none (UNDEFINED) for
/// ftype 10, else none where FPCR's FEAT_AFP fields or trap enables are set (no step stated), else its step.
pub open spec fn unrounded_effect<L>(processor: Processor<L>, word: u32, operation: FloatingPointOperation) -> Option<
    Option<Option<(Option<Nzcv>, Option<(u32, u128)>, u64)>>,
> {
    if !is_unrounded(operation) {
        None
    } else {
        Some(
            match ftype_precision(FTYPE.value(word)) {
                None => None,
                Some(precision) => Some(
                    if is_stated_control(processor.floating_point_control) {
                        Some(unrounded_result(processor, word, operation, precision))
                    } else {
                        None
                    },
                ),
            },
        )
    }
}

/// Of two values below 2^(E+F) with an exponent below ones, the one whose bits are below the other's has the smaller
/// magnitude: the magnitude grows with the bits.
proof fn lemma_magnitude_grows(e1: nat, f1: nat, e2: nat, f2: nat, fraction: nat)
    requires
        f1 < pow2(fraction),
        f2 < pow2(fraction),
        e1 * pow2(fraction) + f1 < e2 * pow2(fraction) + f2,
    ensures
        (if e1 == 0 {
            f1 as int
        } else {
            ((f1 + pow2(fraction)) * pow2((e1 - 1) as nat)) as int
        }) < (if e2 == 0 {
            f2 as int
        } else {
            ((f2 + pow2(fraction)) * pow2((e2 - 1) as nat)) as int
        }),
{
    let p = pow2(fraction) as int;
    lemma_pow2_pos(fraction);
    if e1 == e2 {
        assert(f1 < f2) by (nonlinear_arith)
            requires
                e1 * p + f1 < e2 * p + f2,
                e1 == e2,
        ;
        if e1 != 0 {
            let q = pow2((e1 - 1) as nat) as int;
            lemma_pow2_pos((e1 - 1) as nat);
            assert((f1 + p) * q < (f2 + p) * q) by (nonlinear_arith)
                requires
                    f1 < f2,
                    q > 0,
            ;
        }
    } else {
        assert(e1 < e2) by (nonlinear_arith)
            requires
                e1 * p + f1 < e2 * p + f2,
                e1 != e2,
                f1 < p,
                f2 < p,
                0 <= f1,
                0 <= f2,
        ;
        // The first lies below 2^F * 2^e1, and the second at or above 2^F * 2^(e2 - 1).
        let q2 = pow2((e2 - 1) as nat) as int;
        lemma_pow2_pos((e2 - 1) as nat);
        assert(p * q2 <= (f2 + p) * q2) by (nonlinear_arith)
            requires
                q2 > 0,
                f2 >= 0,
        ;
        if e1 == 0 {
            assert(pow2(0) == 1) by {
                lemma2_to64();
            }
            if e2 - 1 > 0 {
                lemma_pow2_strictly_increases(0, (e2 - 1) as nat);
            }
            assert(f1 < p * q2) by (nonlinear_arith)
                requires
                    f1 < p,
                    q2 >= 1,
            ;
        } else {
            let q1 = pow2((e1 - 1) as nat) as int;
            lemma_pow2_pos((e1 - 1) as nat);
            vstd::arithmetic::power2::lemma_pow2_adds((e1 - 1) as nat, 1);
            assert(pow2(1) == 2) by {
                lemma2_to64();
            }
            if e2 - 1 > e1 {
                lemma_pow2_strictly_increases(e1, (e2 - 1) as nat);
            }
            assert(pow2(e1) <= q2);
            assert((f1 + p) * q1 < p * (2 * q1)) by (nonlinear_arith)
                requires
                    f1 < p,
                    q1 > 0,
            ;
            assert(p * (2 * q1) <= p * q2) by (nonlinear_arith)
                requires
                    2 * q1 <= q2,
                    p > 0,
            ;
        }
    }
}

/// F, E and N of the precisions this file reads, and the facts the bit-level proofs use.
pub(crate) proof fn lemma_widths(precision: Precision)
    requires
        !(precision is BFloat16),
    ensures
        (fraction_width(precision), exponent_width(precision), width(precision)) == (10u64, 5u64, 16u64) || (
        fraction_width(precision), exponent_width(precision), width(precision)) == (23u64, 8u64, 32u64) || (
        fraction_width(precision), exponent_width(precision), width(precision)) == (52u64, 11u64, 64u64),
{
}

/// The low N - 1 bits of an operand are its exponent times 2^F plus its fraction, the fraction below 2^F and the
/// exponent at most ones.
proof fn lemma_magnitude_bits(op: u64, precision: Precision)
    requires
        !(precision is BFloat16),
    ensures
        (op & (sign_bit(precision) - 1) as u64) as int == exponent_field(op, precision) as int * pow2(
            fraction_width(precision) as nat,
        ) + fraction_field(op, precision),
        fraction_field(op, precision) < pow2(fraction_width(precision) as nat),
        exponent_field(op, precision) <= low_ones(exponent_width(precision)),
        op & sign_bit(precision) == 0 || op & sign_bit(precision) == sign_bit(precision),
{
    lemma_widths(precision);
    lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let (f, e) = (fraction_width(precision), exponent_width(precision));
    let (exp, frac) = (exponent_field(op, precision), fraction_field(op, precision));
    let sign = sign_bit(precision);
    let (low, high) = (pow2(f as nat), pow2(e as nat));
    assert(f + e + 1 == width(precision));
    vstd::bits::lemma_u64_shl_is_mul(1, (f + e) as u64);
    vstd::bits::lemma_u64_shl_is_mul(1, f);
    vstd::bits::lemma_u64_shl_is_mul(1, e);
    lemma_pow2_pos(f as nat);
    lemma_pow2_pos(e as nat);
    vstd::arithmetic::power2::lemma_pow2_adds(f as nat, e as nat);
    // Each mask is the low bits, so each field is a remainder.
    assert(low_ones(f) == vstd::bits::low_bits_mask(f as nat) as u64);
    assert(low_ones(e) == vstd::bits::low_bits_mask(e as nat) as u64);
    assert((sign - 1) as u64 == vstd::bits::low_bits_mask((f + e) as nat) as u64);
    vstd::bits::lemma_u64_low_bits_mask_is_mod(op, (f + e) as nat);
    vstd::bits::lemma_u64_low_bits_mask_is_mod(op, f as nat);
    vstd::bits::lemma_u64_low_bits_mask_is_mod(op >> f, e as nat);
    vstd::bits::lemma_u64_shr_is_div(op, f);
    vstd::arithmetic::div_mod::lemma_mod_breakdown(op as int, low as int, high as int);
    vstd::arithmetic::div_mod::lemma_mod_pos_bound(op as int, low as int);
    let magnitude = op & (sign - 1) as u64;
    assert(magnitude as int == op as int % (low * high) as int);
    assert(frac as int == op as int % low as int);
    assert((op >> f) as int == op as int / low as int);
    assert(exp as int == (op as int / low as int) % high as int);
    assert(magnitude as int == low * exp + frac);
    vstd::arithmetic::mul::lemma_mul_is_commutative(low as int, exp as int);
    let ones = low_ones(e);
    assert((op >> f) & ones <= ones) by (bit_vector);
    let shift = (f + e) as u64;
    assert(op & sign == 0 || op & sign == sign) by (bit_vector)
        requires
            sign == 1u64 << shift,
            shift < 64,
    ;
}

/// The bits of each precision, as `width`, `fraction_width` and `exponent_width` give them.
pub(crate) fn to_widths(precision: Precision) -> (widths: (u64, u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        widths == (width(precision), fraction_width(precision), exponent_width(precision)),
{
    match precision {
        Precision::Half => (16, 10, 5),
        Precision::Single => (32, 23, 8),
        Precision::Double => (64, 52, 11),
        Precision::BFloat16 => (16, 7, 8),
    }
}

/// The precision of ftype, as `ftype_precision` states.
pub(crate) fn to_precision(ftype: u32) -> (precision: Option<Precision>)
    ensures
        precision == ftype_precision(ftype as nat),
{
    if ftype == 0 {
        Some(Precision::Single)
    } else if ftype == 1 {
        Some(Precision::Double)
    } else if ftype == 3 {
        Some(Precision::Half)
    } else {
        None
    }
}

/// The low N bits of the register, as `register_bits` states.
pub(crate) fn to_register_bits<LevelSpecific>(processor: &Processor<LevelSpecific>, number: u32, precision: Precision) -> (bits: u64)
    requires
        number < 32,
        !(precision is BFloat16),
    ensures
        bits == register_bits(*processor, number as nat, precision),
        bits as int == uint(processor.vector_registers@[number as int] as int, width(precision) as nat),
{
    let (n, _, _) = to_widths(precision);
    let value = processor.vector_registers[number as usize];
    proof {
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        vstd::bits::lemma_u128_low_bits_mask_is_mod(value, n as nat);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        vstd::arithmetic::div_mod::lemma_mod_pos_bound(value as int, pow2(n as nat) as int);
    }
    let mask: u128 = if n == 16 {
        0xFFFF
    } else if n == 32 {
        0xFFFF_FFFF
    } else {
        0xFFFF_FFFF_FFFF_FFFF
    };
    proof {
        assert(mask == vstd::bits::low_bits_mask(n as nat) as u128);
    }
    (value & mask) as u64
}

/// FPUnpack's type, as `unpacked_type` states, and whether it raises Input Denormal, as `raises_input_denormal` does.
pub(crate) fn to_unpacked_type(op: u64, precision: Precision, fpcr: u64) -> (unpacked: (FloatingPointType, bool))
    requires
        !(precision is BFloat16),
    ensures
        unpacked == (unpacked_type(op, precision, fpcr), raises_input_denormal(op, precision, fpcr)),
{
    let (_, f, e) = to_widths(precision);
    let half = matches!(precision, Precision::Half);
    let flushes = if half {
        fpcr & FLUSH_HALF_TO_ZERO != 0
    } else {
        fpcr & FLUSH_TO_ZERO != 0
    };
    proof {
        assert(1u64 << e >= 1 && 1u64 << f >= 1) by (bit_vector)
            requires
                e < 64,
                f < 64,
        ;
    }
    let ones = (1u64 << e) - 1;
    let exp = (op >> f) & ones;
    let frac = op & ((1u64 << f) - 1);
    let fptype = if exp == 0 {
        if frac == 0 || flushes {
            FloatingPointType::Zero
        } else {
            FloatingPointType::Denormal
        }
    } else if exp == ones {
        if frac == 0 {
            FloatingPointType::Infinity
        } else if frac & (1u64 << (f - 1)) != 0 {
            FloatingPointType::QuietNaN
        } else {
            FloatingPointType::SignalingNaN
        }
    } else {
        FloatingPointType::Nonzero
    };
    (fptype, exp == 0 && frac != 0 && flushes && !half)
}

/// The order of two values that are not NaNs, as `value_order` states, from the bits below the sign, a Zero's taken as
/// none: they grow with the magnitude, and an infinity's lie above every finite value's.
pub(crate) fn to_value_order(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (order: i8)
    requires
        !(precision is BFloat16),
        !is_nan(unpacked_type(op1, precision, fpcr)),
        !is_nan(unpacked_type(op2, precision, fpcr)),
    ensures
        order as int == value_order(op1, op2, precision, fpcr),
{
    let (n, _, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
    }
    let top = n - 1;
    proof {
        assert(1u64 << top >= 1) by (bit_vector)
            requires
                top < 64,
        ;
    }
    let sign = 1u64 << top;
    let (type1, _) = to_unpacked_type(op1, precision, fpcr);
    let (type2, _) = to_unpacked_type(op2, precision, fpcr);
    let zero1 = matches!(type1, FloatingPointType::Zero);
    let zero2 = matches!(type2, FloatingPointType::Zero);
    let magnitude1 = if zero1 {
        0
    } else {
        op1 & (sign - 1)
    };
    let magnitude2 = if zero2 {
        0
    } else {
        op2 & (sign - 1)
    };
    let negative1 = op1 & sign != 0 && !zero1;
    let negative2 = op2 & sign != 0 && !zero2;
    proof {
        lemma_order_from_bits(op1, op2, precision, fpcr);
    }
    if !negative1 && negative2 {
        1
    } else if negative1 && !negative2 {
        -1
    } else {
        let (low, high) = if negative1 {
            (magnitude2, magnitude1)
        } else {
            (magnitude1, magnitude2)
        };
        if low == high {
            0
        } else if low < high {
            -1
        } else {
            1
        }
    }
}

/// `value_order` from the bits: with a Zero's bits below the sign taken as none and its sign as clear, the values
/// order as their signs and then as those bits, reversed for two negative values.
proof fn lemma_order_from_bits(op1: u64, op2: u64, precision: Precision, fpcr: u64)
    requires
        !(precision is BFloat16),
        !is_nan(unpacked_type(op1, precision, fpcr)),
        !is_nan(unpacked_type(op2, precision, fpcr)),
    ensures
        ({
            let sign = sign_bit(precision);
            let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
            let magnitude1 = if type1 is Zero {
                0
            } else {
                op1 & (sign - 1) as u64
            };
            let magnitude2 = if type2 is Zero {
                0
            } else {
                op2 & (sign - 1) as u64
            };
            let negative1 = op1 & sign != 0 && !(type1 is Zero);
            let negative2 = op2 & sign != 0 && !(type2 is Zero);
            let order = value_order(op1, op2, precision, fpcr);
            &&& !negative1 && negative2 ==> order == 1
            &&& negative1 && !negative2 ==> order == -1
            &&& negative1 == negative2 ==> (order == 0 <==> magnitude1 == magnitude2)
            &&& !negative1 && !negative2 ==> (order < 0 <==> magnitude1 < magnitude2)
            &&& negative1 && negative2 ==> (order < 0 <==> magnitude2 < magnitude1)
        }),
{
    lemma_widths(precision);
    lemma_magnitude_bits(op1, precision);
    lemma_magnitude_bits(op2, precision);
    let f = fraction_width(precision) as nat;
    let p = pow2(f);
    let (e1, f1) = (exponent_field(op1, precision) as nat, fraction_field(op1, precision) as nat);
    let (e2, f2) = (exponent_field(op2, precision) as nat, fraction_field(op2, precision) as nat);
    let ones = low_ones(exponent_width(precision)) as nat;
    let (m1, m2) = (e1 * p + f1, e2 * p + f2);
    let (s1, s2) = (scaled_magnitude(op1, precision) as int, scaled_magnitude(op2, precision) as int);
    // Bits below the other's give a smaller magnitude, and equal bits an equal one.
    if m1 < m2 {
        lemma_magnitude_grows(e1, f1, e2, f2, f);
    }
    if m2 < m1 {
        lemma_magnitude_grows(e2, f2, e1, f1, f);
    }
    if m1 == m2 {
        lemma_pow2_pos(f);
        assert(e1 == e2 && f1 == f2) by (nonlinear_arith)
            requires
                e1 * p + f1 == e2 * p + f2,
                f1 < p,
                f2 < p,
                p > 0,
        ;
    }
    // A Zero's magnitude is none, every other finite one's above none, and an infinity's bits lie above every finite
    // value's.
    lemma_pow2_pos(f);
    assert(m1 == 0 ==> e1 == 0 && f1 == 0) by (nonlinear_arith)
        requires
            m1 == e1 * p + f1,
            p > 0,
    ;
    assert(m2 == 0 ==> e2 == 0 && f2 == 0) by (nonlinear_arith)
        requires
            m2 == e2 * p + f2,
            p > 0,
    ;
    assert(e1 == 0 && f1 == 0 ==> m1 == 0);
    assert(e2 == 0 && f2 == 0 ==> m2 == 0);
    if e1 == ones && f1 == 0 && e2 < ones {
        assert(m2 < m1) by (nonlinear_arith)
            requires
                m1 == e1 * p + f1,
                m2 == e2 * p + f2,
                f1 == 0,
                e2 < e1,
                f2 < p,
        ;
    }
    if e2 == ones && f2 == 0 && e1 < ones {
        assert(m1 < m2) by (nonlinear_arith)
            requires
                m1 == e1 * p + f1,
                m2 == e2 * p + f2,
                f2 == 0,
                e1 < e2,
                f1 < p,
        ;
    }
    assert(s1 > 0 <==> !(e1 == 0 && f1 == 0)) by {
        if e1 != 0 {
            lemma_pow2_pos((e1 - 1) as nat);
            assert((f1 + p) * pow2((e1 - 1) as nat) > 0) by (nonlinear_arith)
                requires
                    p > 0,
                    pow2((e1 - 1) as nat) > 0,
            ;
        }
    }
    assert(s2 > 0 <==> !(e2 == 0 && f2 == 0)) by {
        if e2 != 0 {
            lemma_pow2_pos((e2 - 1) as nat);
            assert((f2 + p) * pow2((e2 - 1) as nat) > 0) by (nonlinear_arith)
                requires
                    p > 0,
                    pow2((e2 - 1) as nat) > 0,
            ;
        }
    }
}

/// FPCompare, as `compared` states.
pub(crate) fn to_compared(op1: u64, op2: u64, precision: Precision, signal_nans: bool, fpcr: u64) -> (result: (Nzcv, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == compared(op1, op2, precision, signal_nans, fpcr),
{
    let (type1, denormal1) = to_unpacked_type(op1, precision, fpcr);
    let (type2, denormal2) = to_unpacked_type(op2, precision, fpcr);
    let nan1 = matches!(type1, FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN);
    let nan2 = matches!(type2, FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN);
    let unordered = nan1 || nan2;
    // The planted bugs: a quiet NaN raises Invalid for FCMP or none for FCMPE, or a signaling NaN none.
    let signal_nans = (signal_nans && !crate::planted::is(70) && !crate::planted::is(499)) || crate::planted::is(69);
    let invalid = unordered && (matches!(type1, FloatingPointType::SignalingNaN) || matches!(
        type2,
        FloatingPointType::SignalingNaN,
    ) || signal_nans) && !crate::planted::is(500);
    let raised = (if invalid {
        INVALID_OPERATION
    } else {
        0
    }) | (if denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    });
    let flags = if unordered {
        // The planted bug sets Z and C for unordered.
        if crate::planted::is(341) {
            Nzcv { negative: false, zero: true, carry: true, overflow: false }
        } else {
            Nzcv { negative: false, zero: false, carry: true, overflow: true }
        }
    } else {
        let order = to_value_order(op1, op2, precision, fpcr);
        if order == 0 {
            Nzcv { negative: false, zero: true, carry: true, overflow: false }
        } else if order < 0 {
            Nzcv { negative: true, zero: false, carry: false, overflow: false }
        } else {
            Nzcv { negative: false, zero: false, carry: true, overflow: false }
        }
    };
    (flags, raised)
}

/// The flags of an immediate whose bits are N, Z, C and V from the most significant, as `nzcv_immediate` states.
fn to_immediate_flags(nzcv: u64) -> (flags: Nzcv)
    ensures
        flags == nzcv_immediate(nzcv),
{
    Nzcv {
        negative: nzcv & IMMEDIATE_NEGATIVE != 0,
        zero: nzcv & IMMEDIATE_ZERO != 0,
        carry: nzcv & IMMEDIATE_CARRY != 0,
        overflow: nzcv & IMMEDIATE_OVERFLOW != 0,
    }
}

/// The step on the operands of the precision, as `unrounded_result` states.
fn to_unrounded_result<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
) -> (result: (Option<Nzcv>, Option<(u32, u128)>, u64))
    requires
        !(precision is BFloat16),
        is_unrounded(operation),
    ensures
        result == unrounded_result(*processor, word, operation, precision),
        match result.1 {
            Some((number, _)) => number < 32,
            None => true,
        },
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        CONDITION.lemma_value_below(word, 4);
        SIGNALS.lemma_value_below(word, 1);
        WITH_ZERO.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_widths(precision);
    }
    let (d, n, m) = (RD.read(word), RN.read(word), RM.read(word));
    let op1 = to_register_bits(processor, n, precision);
    let op2 = to_register_bits(processor, m, precision);
    let fpcr = processor.floating_point_control;
    let fpsr = processor.floating_point_status;
    let (bits, f, _) = to_widths(precision);
    let top = bits - 1;
    proof {
        assert(1u64 << top >= 1) by (bit_vector)
            requires
                top < 64,
        ;
    }
    let sign = 1u64 << top;
    let condition = CONDITION.read(word);
    proof {
        assert(CONDITIONS[condition as int].encoding() == condition);
    }
    let signals = SIGNALS.read(word) == 1;
    match operation {
        FloatingPointOperation::Absolute => {
            let (fptype, _) = to_unpacked_type(op1, precision, 0);
            // The planted bug leaves a NaN's sign.
            let value = if crate::planted::is(501) && matches!(
                fptype,
                FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN,
            ) {
                op1
            } else {
                op1 & !sign
            };
            (None, Some((d, value as u128)), fpsr)
        },
        FloatingPointOperation::Negate => {
            let (fptype, _) = to_unpacked_type(op1, precision, 0);
            let nan = matches!(fptype, FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN);
            // The planted bugs quiet a signaling NaN, raising Invalid, or leave a NaN's sign.
            if crate::planted::is(81) && matches!(fptype, FloatingPointType::SignalingNaN) {
                return (None, Some((d, ((op1 | (1u64 << (f - 1))) ^ sign) as u128)), fpsr | INVALID_OPERATION);
            }
            let value = if crate::planted::is(337) && nan {
                op1
            } else {
                op1 ^ sign
            };
            (None, Some((d, value as u128)), fpsr)
        },
        FloatingPointOperation::ConditionalSelect => {
            // The planted bug never takes the first for condition 1111.
            let holds = CONDITIONS[condition as usize].holds_in(processor.condition_flags) && !(crate::planted::is(498)
                && condition == 15);
            let value = if holds {
                op1
            } else {
                op2
            };
            (None, Some((d, value as u128)), fpsr)
        },
        FloatingPointOperation::Compare { .. } => {
            let second = if WITH_ZERO.read(word) == 1 {
                0
            } else {
                op2
            };
            let (flags, raised) = to_compared(op1, second, precision, signals, fpcr);
            (Some(flags), None, fpsr | raised)
        },
        _ => {
            // The planted bugs swap the two cases, let a quiet NaN raise nothing for FCCMPE, or raise Invalid for a
            // signaling NaN where the condition fails.
            let holds = CONDITIONS[condition as usize].holds_in(processor.condition_flags) != crate::planted::is(342);
            if holds {
                let (flags, raised) = to_compared(op1, op2, precision, signals && !crate::planted::is(343), fpcr);
                (Some(flags), None, fpsr | raised)
            } else {
                let (type1, _) = to_unpacked_type(op1, precision, 0);
                let (type2, _) = to_unpacked_type(op2, precision, 0);
                let invalid = crate::planted::is(344) && (matches!(type1, FloatingPointType::SignalingNaN)
                    || matches!(type2, FloatingPointType::SignalingNaN));
                (
                    Some(to_immediate_flags(FLAGS_IMMEDIATE.read(word) as u64)),
                    None,
                    if invalid {
                        fpsr | INVALID_OPERATION
                    } else {
                        fpsr
                    },
                )
            }
        },
    }
}

/// Applies the instruction to the registers the word names, as `unrounded_effect` states, and gives whether its decode
/// goes on: none, changing nothing, for an operation not of this file or where no step is stated; false, changing
/// nothing, where its decode ends as UNDEFINED.
pub fn simulate_stated_unrounded<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: FloatingPointOperation,
) -> (outcome: Option<bool>)
    ensures
        match unrounded_effect(*old(processor), word, operation) {
            None | Some(Some(None)) => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some(Some((flags, vector, status)))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == match vector {
                    Some((number, value)) => old(processor).vector_registers@.update(number as int, value),
                    None => old(processor).vector_registers@,
                }
                &&& final(processor).condition_flags == match flags {
                    Some(flags) => flags,
                    None => old(processor).condition_flags,
                }
                &&& *final(processor) == (Processor {
                    vector_registers: final(processor).vector_registers,
                    condition_flags: final(processor).condition_flags,
                    floating_point_status: status,
                    ..*old(processor)
                })
            },
        },
{
    let unrounded = matches!(
        operation,
        FloatingPointOperation::Absolute | FloatingPointOperation::Negate | FloatingPointOperation::ConditionalSelect
            | FloatingPointOperation::Compare { .. } | FloatingPointOperation::ConditionalCompare { .. }
    );
    if !unrounded {
        return None;
    }
    proof {
        FTYPE.lemma_value_below(word, 2);
        lemma2_to64();
    }
    let Some(precision) = to_precision(FTYPE.read(word)) else {
        return Some(false);
    };
    if processor.floating_point_control & (ALTERNATE_HANDLING | TRAP_ENABLES) != 0 {
        return None;
    }
    let (flags, vector, status) = to_unrounded_result(processor, word, operation, precision);
    if let Some((number, value)) = vector {
        // The planted bugs keep the register's bits above the precision.
        let kept = if crate::planted::is(82) || crate::planted::is(336) || crate::planted::is(502) {
            processor.vector_registers[number as usize] & !match precision {
                Precision::Half | Precision::BFloat16 => 0xFFFFu128,
                Precision::Single => 0xFFFF_FFFF,
                Precision::Double => 0xFFFF_FFFF_FFFF_FFFF,
            }
        } else {
            0
        };
        processor.vector_registers[number as usize] = if crate::planted::is(82) || crate::planted::is(336)
            || crate::planted::is(502) {
            kept | value
        } else {
            value
        };
    }
    if let Some(flags) = flags {
        processor.condition_flags = flags;
    }
    processor.floating_point_status = status;
    Some(true)
}

} // verus!

#[cfg(test)]
#[path = "unrounded_tests.rs"]
mod tests;
