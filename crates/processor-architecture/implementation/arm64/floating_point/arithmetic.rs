//! The scalar floating-point instructions that round, as Arm's pseudocode gives them with FPCR.AH clear:
//! [FMUL (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMUL--scalar---Floating-point-multiply--scalar--)
//! and [FNMUL (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FNMUL--scalar---Floating-point-multiply-negate--scalar--),
//! [SCVTF and UCVTF (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SCVTF--scalar--integer---Signed-integer-convert-to-floating-point--scalar--),
//! of an integer and of a fixed-point value, with [FixedToFP](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FixedToFP.5),
//! with the [FPMul](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMul.3),
//! [FPProcessNaNs](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPProcessNaNs.4)
//! and [FPRound](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5)
//! they use. A product of two values is held exactly, so that it rounds once.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
use vstd::prelude::*;

use crate::Processor;
use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::rounded::to_rounded;
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{floor_log2, minimum_exponent, rounded, scaled_down};
use crate::floating_point::unrounded::{FTYPE, FloatingPointType};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_field, exponent_width, fraction_field, fraction_width, ftype_precision,
    is_stated_control, low_ones, raises_input_denormal, register_bits, scaled_magnitude, sign_bit,
    unpacked_type,
};
use crate::floating_point::{
    ALTERNATE_HANDLING, DEFAULT_NAN, FloatingPointOperation, INPUT_DENORMAL, INVALID_OPERATION,
    Precision, TRAP_ENABLES,
};
use crate::operand::RegisterThirtyOne;
#[cfg(verus_keep_ghost)]
use crate::pseudocode::{sint, uint};
use crate::registers::read_register;
#[cfg(verus_keep_ghost)]
use crate::registers::register_read;

verus! {

/// The fraction's top bit, which marks a NaN quiet.
pub open spec fn quiet_bit(precision: Precision) -> u64 {
    1u64 << ((fraction_width(precision) - 1) as u64)
}

/// FPDefaultNaN with FPCR.AH clear: positive, an exponent of ones and only the quiet bit of the fraction.
pub open spec fn default_nan(precision: Precision) -> u64 {
    (low_ones(exponent_width(precision)) << fraction_width(precision)) | quiet_bit(precision)
}

/// FPInfinity of the sign.
pub open spec fn infinity(sign: bool, precision: Precision) -> u64 {
    (if sign {
        sign_bit(precision)
    } else {
        0
    }) | (low_ones(exponent_width(precision)) << fraction_width(precision))
}

/// FPProcessNaN of a NaN operand: made quiet, raising Invalid Operation where it signals; the default NaN instead where
/// FPCR.DN is set.
pub open spec fn processed_nan(op: u64, fptype: FloatingPointType, precision: Precision, fpcr: u64) -> (u64, u64) {
    let quieted = if fptype is SignalingNaN {
        op | quiet_bit(precision)
    } else {
        op
    };
    (
        if fpcr & DEFAULT_NAN != 0 {
            default_nan(precision)
        } else {
            quieted
        },
        if fptype is SignalingNaN {
            INVALID_OPERATION
        } else {
            0
        },
    )
}

/// FPProcessNaNs of two operands: the first that is a signaling NaN, else the first that is a quiet NaN, processed;
/// none where neither is a NaN.
pub open spec fn processed_nans(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> Option<(u64, u64)> {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    if type1 is SignalingNaN {
        Some(processed_nan(op1, type1, precision, fpcr))
    } else if type2 is SignalingNaN {
        Some(processed_nan(op2, type2, precision, fpcr))
    } else if type1 is QuietNaN {
        Some(processed_nan(op1, type1, precision, fpcr))
    } else if type2 is QuietNaN {
        Some(processed_nan(op2, type2, precision, fpcr))
    } else {
        None
    }
}

/// FPMul: its bits and the FPSR flags it raises. Each operand's FPUnpack may raise Input Denormal; then a NaN as
/// FPProcessNaNs gives it, the default NaN and Invalid Operation for an infinity times a zero, an infinity, a zero, or
/// the product of the two values rounded, each with the sign of the two signs' exclusive or.
pub open spec fn multiplied(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let denormal = if raises_input_denormal(op1, precision, fpcr) || raises_input_denormal(op2, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign = (op1 & sign_bit(precision) != 0) != (op2 & sign_bit(precision) != 0);
    let (result, raised) = match processed_nans(op1, op2, precision, fpcr) {
        Some(processed) => processed,
        None => if (type1 is Infinity && type2 is Zero) || (type1 is Zero && type2 is Infinity) {
            (default_nan(precision), INVALID_OPERATION)
        } else if type1 is Infinity || type2 is Infinity {
            (infinity(sign, precision), 0)
        } else if type1 is Zero || type2 is Zero {
            (
                if sign {
                    sign_bit(precision)
                } else {
                    0
                },
                0,
            )
        } else {
            rounded(
                sign,
                scaled_magnitude(op1, precision) * scaled_magnitude(op2, precision),
                2 * (minimum_exponent(precision) - fraction_width(precision)),
                precision,
                fpcr,
            )
        },
    };
    (result, raised | denormal)
}

/// Whether the operation is one of this file's.
pub open spec fn is_arithmetic(operation: FloatingPointOperation) -> bool {
    operation is Multiply || operation is MultiplyNegated || operation is ConvertFromInteger
}

/// sf<31>: a 64-bit general-purpose register where set.
pub const SIXTY_FOUR: Field = Field { lowest_bit: 31, width: 1 };

/// scale<15:10> of a fixed-point conversion, whose fraction bits are `64 - UInt(scale)`.
pub const SCALE: Field = Field { lowest_bit: 10, width: 6 };

/// Whether the decode of a fixed-point conversion of a 32-bit register ends as UNDEFINED: where scale<5> is clear, so
/// that its fraction bits would exceed 32.
pub open spec fn is_refused_scale(operation: FloatingPointOperation, word: u32) -> bool {
    match operation {
        FloatingPointOperation::ConvertFromInteger { fixed_point, .. } => fixed_point && SIXTY_FOUR.value(word) == 0
            && SCALE.value(word) < 32,
        _ => false,
    }
}

/// FixedToFP of the integer with `fbits` fraction bits: positive zero for zero, else the value `int / 2^fbits` rounded.
pub open spec fn from_fixed(int_operand: int, fbits: nat, precision: Precision, fpcr: u64) -> (u64, u64) {
    if int_operand == 0 {
        (0, 0)
    } else {
        rounded(
            int_operand < 0,
            if int_operand < 0 {
                -int_operand
            } else {
                int_operand
            } as nat,
            -fbits,
            precision,
            fpcr,
        )
    }
}

/// The integer SCVTF or UCVTF reads: `X[n, intsize]`, intsize `32 << UInt(sf)`, as `SInt` or `UInt`.
pub open spec fn integer_operand<L>(processor: Processor<L>, word: u32, unsigned: bool) -> int {
    let intsize: nat = if SIXTY_FOUR.value(word) == 1 {
        64
    } else {
        32
    };
    let x = uint(
        register_read(
            processor.general_purpose_registers@,
            processor.stack_pointer,
            RN.value(word),
            RegisterThirtyOne::ZeroRegister,
        ) as int,
        intsize,
    );
    if unsigned {
        x
    } else {
        sint(x, intsize)
    }
}

/// The step on the operands of the precision: the register it writes whole, as (number, value), and FPSR after. FMUL
/// writes FPMul of `V[n]` and `V[m]`; FNMUL the same negated after rounding (FPNeg, which flips a NaN's sign too);
/// SCVTF and UCVTF FixedToFP of the integer, with no fraction bits or `64 - UInt(scale)` for a fixed-point one.
pub open spec fn arithmetic_result<L>(
    processor: Processor<L>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
) -> ((u32, u128), u64) {
    let (d, n, m) = (RD.value(word), RN.value(word), RM.value(word));
    let (op1, op2) = (register_bits(processor, n, precision), register_bits(processor, m, precision));
    let fpcr = processor.floating_point_control;
    let (result, raised) = match operation {
        FloatingPointOperation::ConvertFromInteger { unsigned, fixed_point } => from_fixed(
            integer_operand(processor, word, unsigned),
            if fixed_point {
                (64 - SCALE.value(word)) as nat
            } else {
                0
            },
            precision,
            fpcr,
        ),
        _ => {
            let (product, raised) = multiplied(op1, op2, precision, fpcr);
            (
                if operation is MultiplyNegated {
                    product ^ sign_bit(precision)
                } else {
                    product
                },
                raised,
            )
        },
    };
    ((d as u32, result as u128), processor.floating_point_status | raised)
}

/// What the instruction does with the word: none for an operation not of this file; inside, none (UNDEFINED) for
/// ftype 10 and for a fixed-point conversion of a 32-bit register with scale<5> clear, else none where FPCR's FEAT_AFP
/// fields or trap enables are set (no step stated), else its step.
pub open spec fn arithmetic_effect<L>(processor: Processor<L>, word: u32, operation: FloatingPointOperation) -> Option<
    Option<Option<((u32, u128), u64)>>,
> {
    if !is_arithmetic(operation) {
        None
    } else {
        Some(
            match ftype_precision(FTYPE.value(word)) {
                None => None,
                Some(_) if is_refused_scale(operation, word) => None,
                Some(precision) => Some(
                    if is_stated_control(processor.floating_point_control) {
                        Some(arithmetic_result(processor, word, operation, precision))
                    } else {
                        None
                    },
                ),
            },
        )
    }
}

/// A nonzero whole number lies between `2^floor_log2` and `2^(floor_log2 + 1)`.
proof fn lemma_floor_log2_bounds(n: nat)
    requires
        n >= 1,
    ensures
        pow2(floor_log2(n)) <= n < pow2(floor_log2(n) + 1),
    decreases n,
{
    lemma2_to64();
    if n >= 2 {
        lemma_floor_log2_bounds(n / 2);
        let k = floor_log2(n / 2);
        lemma_pow2_adds(k, 1);
        lemma_pow2_adds(k + 1, 1);
        assert(2 * pow2(k) <= n < 2 * pow2(k + 1)) by (nonlinear_arith)
            requires
                pow2(k) <= n / 2 < pow2(k + 1),
        ;
    }
}

/// A number times `2^j` has `floor_log2` j more.
proof fn lemma_floor_log2_scales(n: nat, j: nat)
    requires
        n >= 1,
    ensures
        floor_log2(n * pow2(j)) == floor_log2(n) + j,
{
    lemma_floor_log2_bounds(n);
    let k = floor_log2(n);
    lemma_pow2_adds(k, j);
    lemma_pow2_adds(k + 1, j);
    lemma_pow2_pos(j);
    assert(pow2(k) * pow2(j) <= n * pow2(j) < pow2(k + 1) * pow2(j)) by (nonlinear_arith)
        requires
            pow2(k) <= n < pow2(k + 1),
            pow2(j) > 0,
    ;
    lemma_between(n * pow2(j), k + j);
}

/// `floor_log2` of a number between `2^k` and `2^(k+1)` is k.
proof fn lemma_between(n: nat, k: nat)
    requires
        pow2(k) <= n < pow2(k + 1),
    ensures
        floor_log2(n) == k,
{
    lemma_pow2_pos(k);
    lemma_floor_log2_bounds(n);
    let l = floor_log2(n);
    if l < k {
        lemma_pow2_strictly_increases(l + 1, k);
        assert(pow2(l + 1) <= pow2(k)) by {
            if l + 1 < k {
                lemma_pow2_strictly_increases(l + 1, k);
            }
        }
    } else if l > k {
        assert(pow2(k + 1) <= pow2(l)) by {
            if k + 1 < l {
                lemma_pow2_strictly_increases(k + 1, l);
            }
        }
    }
}

/// Rounding a number at a place: scaling it up by `2^j` moves the place j up.
proof fn lemma_scaled_down_scales(num: nat, j: nat, t: int)
    ensures
        scaled_down(num * pow2(j), t) == scaled_down(num, t + j),
{
    lemma_pow2_pos(j);
    if t >= 0 {
        lemma_pow2_adds(j, t as nat);
        vstd::arithmetic::mul::lemma_mul_is_associative(num as int, pow2(j) as int, pow2(t as nat) as int);
    } else if t + j >= 0 {
        // The divisor 2^-t divides num * 2^j exactly.
        let (s, u) = ((-t) as nat, (t + j) as nat);
        lemma_pow2_adds(u, s);
        lemma_pow2_pos(s);
        assert(num * pow2(j) == num * pow2(u) * pow2(s)) by {
            vstd::arithmetic::mul::lemma_mul_is_associative(num as int, pow2(u) as int, pow2(s) as int);
        }
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            (num * pow2(j)) as int,
            pow2(s) as int,
            (num * pow2(u)) as int,
            0,
        );
    } else {
        // Both divide by 2^j: the quotient is the same and the remainder 2^j times as large.
        let (s, r) = ((-t) as nat, (-(t + j)) as nat);
        lemma_pow2_adds(r, j);
        lemma_pow2_pos(r);
        let (q, rem) = (num / pow2(r), num % pow2(r));
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod(num as int, pow2(r) as int);
        vstd::arithmetic::div_mod::lemma_mod_pos_bound(num as int, pow2(r) as int);
        assert(num * pow2(j) == q * pow2(s) + rem * pow2(j) && 0 <= rem * pow2(j) < pow2(s)) by (nonlinear_arith)
            requires
                num == q * pow2(r) + rem,
                pow2(s) == pow2(r) * pow2(j),
                0 <= rem < pow2(r),
                pow2(j) > 0,
        ;
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
            (num * pow2(j)) as int,
            pow2(s) as int,
            q as int,
            (rem * pow2(j)) as int,
        );
        assert((2 * (rem * pow2(j)) < pow2(s) <==> 2 * rem < pow2(r)) && (2 * (rem * pow2(j)) == pow2(s) <==> 2 * rem
            == pow2(r)) && (rem * pow2(j) != 0 <==> rem != 0)) by (nonlinear_arith)
            requires
                pow2(s) == pow2(r) * pow2(j),
                pow2(j) > 0,
                rem >= 0,
        ;
    }
}

/// FPRound of a number times `2^j` at an exponent is FPRound of the number at that exponent plus j.
pub proof fn lemma_rounded_scales(sign: bool, num: nat, j: nat, exp: int, precision: Precision, fpcr: u64)
    requires
        num >= 1,
    ensures
        rounded(sign, num * pow2(j), exp, precision, fpcr) == rounded(sign, num, exp + j, precision, fpcr),
{
    lemma_floor_log2_scales(num, j);
    let exponent = floor_log2(num) + exp + j;
    let minimum = minimum_exponent(precision);
    let biased: int = if exponent - minimum + 1 > 0 {
        exponent - minimum + 1
    } else {
        0
    };
    let scale = if biased == 0 {
        minimum
    } else {
        exponent
    };
    lemma_scaled_down_scales(num, j, exp + fraction_width(precision) - scale);
}

/// FPProcessNaNs, as `processed_nans` states.
fn to_processed_nans(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (processed: Option<(u64, u64)>)
    requires
        !(precision is BFloat16),
    ensures
        processed == processed_nans(op1, op2, precision, fpcr),
{
    let (type1, _) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, fpcr);
    let (type2, _) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, fpcr);
    let (op, fptype) = if matches!(type1, FloatingPointType::SignalingNaN) {
        (op1, type1)
    } else if matches!(type2, FloatingPointType::SignalingNaN) {
        (op2, type2)
    } else if matches!(type1, FloatingPointType::QuietNaN) {
        (op1, type1)
    } else if matches!(type2, FloatingPointType::QuietNaN) {
        (op2, type2)
    } else {
        return None;
    };
    let (_, f, e) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
    }
    let quiet = 1u64 << (f - 1);
    let signaling = matches!(fptype, FloatingPointType::SignalingNaN);
    let quieted = if signaling {
        op | quiet
    } else {
        op
    };
    proof {
        assert(1u64 << e >= 1) by (bit_vector)
            requires
                e < 64,
        ;
    }
    let default = (((1u64 << e) - 1) << f) | quiet;
    Some(
        (
            if fpcr & DEFAULT_NAN != 0 {
                default
            } else {
                quieted
            },
            if signaling {
                INVALID_OPERATION
            } else {
                0
            },
        ),
    )
}

/// An operand that is a number, as a mantissa and a power of two its value scaled by the smallest denormal is: `2^F +
/// frac` and `exp - 1` for a normal number, the fraction and none for a denormal.
fn to_mantissa(op: u64, precision: Precision, Ghost(fpcr): Ghost<u64>) -> (parts: (u64, u64))
    requires
        !(precision is BFloat16),
        unpacked_type(op, precision, fpcr) is Nonzero || unpacked_type(op, precision, fpcr) is Denormal,
    ensures
        parts.0 >= 1,
        parts.0 < pow2(fraction_width(precision) as nat + 1),
        parts.1 < 2048,
        scaled_magnitude(op, precision) == parts.0 * pow2(parts.1 as nat),
{
    let (_, f, e) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        vstd::bits::lemma_u64_shl_is_mul(1, f);
        assert(1u64 << e >= 1 && 1u64 << f >= 1 && ((op >> f) & (((1u64 << e) - 1) as u64)) <= (((1u64 << e) - 1)
            as u64) && op & (((1u64 << f) - 1) as u64) <= (((1u64 << f) - 1) as u64)) by (bit_vector)
            requires
                e < 64,
                f < 64,
        ;
        assert(((1u64 << e) - 1) as u64 <= 2047) by {
            vstd::bits::lemma_u64_shl_is_mul(1, e);
        }
        lemma_pow2_adds(f as nat, 1);
        lemma_pow2_pos(0);
    }
    let ones = (1u64 << e) - 1;
    let exp = (op >> f) & ones;
    let frac = op & ((1u64 << f) - 1);
    proof {
        assert(exp == exponent_field(op, precision));
        assert(frac == fraction_field(op, precision));
    }
    if exp == 0 {
        proof {
            assert(pow2(0) == 1);
            assert(scaled_magnitude(op, precision) == frac as nat);
            assert(frac * pow2(0) == frac);
        }
        (frac, 0)
    } else {
        proof {
            assert(((1u64 << f) + frac) as nat == frac + pow2(f as nat));
            assert(scaled_magnitude(op, precision) == ((frac + pow2(f as nat)) * pow2((exp - 1) as nat)) as nat);
        }
        ((1u64 << f) + frac, exp - 1)
    }
}

/// FPMul, as `multiplied` states.
fn to_multiplied(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == multiplied(op1, op2, precision, fpcr),
{
    let (type1, denormal1) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, fpcr);
    let (type2, denormal2) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, fpcr);
    let denormal = if denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    };
    let (bits, f, _) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
    }
    let top = bits - 1;
    let sign_mask = 1u64 << top;
    let sign = (op1 & sign_mask != 0) != (op2 & sign_mask != 0);
    let (result, raised) = if let Some(processed) = to_processed_nans(op1, op2, precision, fpcr) {
        processed
    } else {
        let infinite1 = matches!(type1, FloatingPointType::Infinity);
        let infinite2 = matches!(type2, FloatingPointType::Infinity);
        let zero1 = matches!(type1, FloatingPointType::Zero);
        let zero2 = matches!(type2, FloatingPointType::Zero);
        let (_, _, e) = crate::floating_point::unrounded::to_widths(precision);
        proof {
            assert(1u64 << e >= 1) by (bit_vector)
                requires
                    e < 64,
            ;
        }
        let sign_bits = if sign {
            sign_mask
        } else {
            0
        };
        if (infinite1 && zero2) || (zero1 && infinite2) {
            ((((1u64 << e) - 1) << f) | (1u64 << (f - 1)), INVALID_OPERATION)
        } else if infinite1 || infinite2 {
            (sign_bits | (((1u64 << e) - 1) << f), 0)
        } else if zero1 || zero2 {
            (sign_bits, 0)
        } else {
            let (m1, k1) = to_mantissa(op1, precision, Ghost(fpcr));
            let (m2, k2) = to_mantissa(op2, precision, Ghost(fpcr));
            let minimum: i64 = match precision {
                Precision::Half => -14,
                Precision::Single | Precision::BFloat16 => -126,
                Precision::Double => -1022,
            };
            proof {
                lemma2_to64();
                vstd::arithmetic::power2::lemma2_to64_rest();
                assert(minimum as int == minimum_exponent(precision));
                lemma_pow2_strictly_increases(f as nat + 1, 64);
                assert(m1 as int * m2 as int <= u64::MAX as int * u64::MAX as int) by (nonlinear_arith)
                    requires
                        m1 <= u64::MAX,
                        m2 <= u64::MAX,
                ;
                assert(m1 * m2 >= 1) by (nonlinear_arith)
                    requires
                        m1 >= 1,
                        m2 >= 1,
                ;
                let (s1, s2) = (scaled_magnitude(op1, precision), scaled_magnitude(op2, precision));
                lemma_pow2_adds(k1 as nat, k2 as nat);
                assert(s1 * s2 == (m1 * m2) * pow2((k1 + k2) as nat)) by (nonlinear_arith)
                    requires
                        s1 == m1 * pow2(k1 as nat),
                        s2 == m2 * pow2(k2 as nat),
                        pow2((k1 + k2) as nat) == pow2(k1 as nat) * pow2(k2 as nat),
                ;
                lemma_rounded_scales(
                    sign,
                    (m1 * m2) as nat,
                    (k1 + k2) as nat,
                    2 * (minimum_exponent(precision) - fraction_width(precision)),
                    precision,
                    fpcr,
                );
            }
            let product = m1 as u128 * m2 as u128;
            to_rounded(
                sign,
                product,
                2 * (minimum - f as i64) + (k1 + k2) as i64,
                precision,
                fpcr,
            )
        }
    };
    (result, raised | denormal)
}

/// FixedToFP of the integer SCVTF or UCVTF reads, as `from_fixed` and `integer_operand` state.
fn to_from_integer<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    unsigned: bool,
    fixed_point: bool,
    precision: Precision,
) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
        !(fixed_point && SIXTY_FOUR.value(word) == 0 && SCALE.value(word) < 32),
    ensures
        result == from_fixed(
            integer_operand(*processor, word, unsigned),
            if fixed_point {
                (64 - SCALE.value(word)) as nat
            } else {
                0
            },
            precision,
            processor.floating_point_control,
        ),
{
    proof {
        RN.lemma_value_below(word, 5);
        SIXTY_FOUR.lemma_value_below(word, 1);
        SCALE.lemma_value_below(word, 6);
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
    }
    let value = read_register(processor, RN.read(word), RegisterThirtyOne::ZeroRegister);
    let sixty_four = SIXTY_FOUR.read(word) == 1;
    let bits = if sixty_four {
        value
    } else {
        value & 0xFFFF_FFFF
    };
    proof {
        vstd::bits::lemma_u64_low_bits_mask_is_mod(value, 32);
        assert(0xFFFF_FFFFu64 == vstd::bits::low_bits_mask(32) as u64);
        vstd::arithmetic::div_mod::lemma_small_mod(value as nat, pow2(64));
        vstd::arithmetic::div_mod::lemma_mod_pos_bound(value as int, pow2(32) as int);
    }
    let (negative, magnitude): (bool, u128) = if !unsigned && sixty_four && bits >= 0x8000_0000_0000_0000 {
        (true, 0x1_0000_0000_0000_0000u128 - bits as u128)
    } else if !unsigned && !sixty_four && bits >= 0x8000_0000 {
        (true, 0x1_0000_0000u128 - bits as u128)
    } else {
        (false, bits as u128)
    };
    // The planted bug ignores the fraction bits.
    let fbits: i64 = if fixed_point && !crate::planted::is(329) {
        64 - SCALE.read(word) as i64
    } else {
        0
    };
    // The planted bug rounds toward zero whatever FPCR says.
    let fpcr = if crate::planted::is(327) {
        processor.floating_point_control | (3 << crate::floating_point::ROUNDING_MODE_SHIFT)
    } else {
        processor.floating_point_control
    };
    if magnitude == 0 {
        (0, 0)
    } else {
        to_rounded(negative, magnitude, -fbits, precision, fpcr)
    }
}

/// The step on the operands of the precision, as `arithmetic_result` states.
fn to_arithmetic_result<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
) -> (result: ((u32, u128), u64))
    requires
        !(precision is BFloat16),
        is_arithmetic(operation),
        !is_refused_scale(operation, word),
    ensures
        result == arithmetic_result(*processor, word, operation, precision),
        result.0.0 < 32,
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        lemma2_to64();
        crate::floating_point::unrounded::lemma_widths(precision);
    }
    let (d, n, m) = (RD.read(word), RN.read(word), RM.read(word));
    if let FloatingPointOperation::ConvertFromInteger { unsigned, fixed_point } = operation {
        let (result, raised) = to_from_integer(processor, word, unsigned, fixed_point, precision);
        return ((d, result as u128), processor.floating_point_status | raised);
    }
    let op1 = crate::floating_point::unrounded::to_register_bits(processor, n, precision);
    let op2 = crate::floating_point::unrounded::to_register_bits(processor, m, precision);
    let (bits, _, _) = crate::floating_point::unrounded::to_widths(precision);
    let top = bits - 1;
    let negated = matches!(operation, FloatingPointOperation::MultiplyNegated);
    // The planted bug negates the first operand of FNMUL before rounding where neither is a NaN.
    let (type1, _) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, processor.floating_point_control);
    let (type2, _) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, processor.floating_point_control);
    let early = crate::planted::is(89) && negated && !matches!(
        type1,
        FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN,
    ) && !matches!(type2, FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN);
    let first = if early {
        op1 ^ (1u64 << top)
    } else {
        op1
    };
    let (product, raised) = to_multiplied(first, op2, precision, processor.floating_point_control);
    // The planted bug leaves a zero product of FNMUL unnegated.
    let kept = crate::planted::is(317) && product & !(1u64 << top) == 0;
    let result = if negated && !early && !kept {
        product ^ (1u64 << top)
    } else {
        product
    };
    ((d, result as u128), processor.floating_point_status | raised)
}

/// Applies the instruction to the registers the word names, as `arithmetic_effect` states, and gives whether its decode
/// goes on: none, changing nothing, for an operation not of this file or where no step is stated; false, changing
/// nothing, where its decode ends as UNDEFINED.
pub fn simulate_stated_arithmetic<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: FloatingPointOperation,
) -> (outcome: Option<bool>)
    ensures
        match arithmetic_effect(*old(processor), word, operation) {
            None | Some(Some(None)) => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some(Some(((number, value), status)))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor {
                    vector_registers: final(processor).vector_registers,
                    floating_point_status: status,
                    ..*old(processor)
                })
            },
        },
{
    if !matches!(
        operation,
        FloatingPointOperation::Multiply | FloatingPointOperation::MultiplyNegated
            | FloatingPointOperation::ConvertFromInteger { .. }
    ) {
        return None;
    }
    proof {
        FTYPE.lemma_value_below(word, 2);
        lemma2_to64();
    }
    let Some(precision) = crate::floating_point::unrounded::to_precision(FTYPE.read(word)) else {
        return Some(false);
    };
    if let FloatingPointOperation::ConvertFromInteger { fixed_point: true, .. } = operation {
        proof {
            SIXTY_FOUR.lemma_value_below(word, 1);
            SCALE.lemma_value_below(word, 6);
        }
        if SIXTY_FOUR.read(word) == 0 && SCALE.read(word) < 32 {
            return Some(false);
        }
    }
    if processor.floating_point_control & (ALTERNATE_HANDLING | TRAP_ENABLES) != 0 {
        return None;
    }
    let ((number, value), status) = to_arithmetic_result(processor, word, operation, precision);
    processor.vector_registers[number as usize] = value;
    processor.floating_point_status = status;
    Some(true)
}

} // verus!

#[cfg(test)]
#[path = "arithmetic_tests.rs"]
mod tests;
