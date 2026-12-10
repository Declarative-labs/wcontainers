//! The scalar floating-point instructions that round, as Arm's pseudocode gives them with FPCR.AH clear:
//! [FMUL (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMUL--scalar---Floating-point-multiply--scalar--)
//! and [FNMUL (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FNMUL--scalar---Floating-point-multiply-negate--scalar--),
//! [SCVTF and UCVTF (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SCVTF--scalar--integer---Signed-integer-convert-to-floating-point--scalar--),
//! of an integer and of a fixed-point value, with [FixedToFP](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FixedToFP.5),
//! with the [FPMul](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMul.3),
//! [FPProcessNaNs](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPProcessNaNs.4)
//! and [FPRound](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5)
//! they use; FADD, FSUB, FMADD and its forms, FDIV and FSQRT, and FCVT between precisions (`convert`). A product of two values is held exactly, so that it rounds once.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
use vstd::prelude::*;

use crate::Processor;
use crate::encoding::{Field, RD, RM, RN};
#[cfg(verus_keep_ghost)]
use crate::floating_point::convert::converted;
use crate::floating_point::convert::to_converted;
use crate::floating_point::extremum::to_extremum;
#[cfg(verus_keep_ghost)]
use crate::floating_point::extremum::{extremum, numbered};
#[cfg(verus_keep_ghost)]
use crate::floating_point::quotient::divided;
use crate::floating_point::quotient::to_divided;
#[cfg(verus_keep_ghost)]
use crate::floating_point::root::square_root;
use crate::floating_point::root::to_square_root;
use crate::floating_point::rounded::to_rounded;
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{
    floor_log2, minimum_exponent, rounded, rounded_in, scaled_down,
};
use crate::floating_point::sum::{Term, to_rounded_sum};
#[cfg(verus_keep_ghost)]
use crate::floating_point::sum::{rounded_sum, signed};
use crate::floating_point::unrounded::{FTYPE, FloatingPointType};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_field, exponent_width, fraction_field, fraction_width, ftype_precision,
    is_stated_control, low_ones, raises_input_denormal, register_bits, scaled_magnitude, sign_bit,
    unpacked_type,
};
use crate::floating_point::{
    ALTERNATE_HANDLING, DEFAULT_NAN, FLUSH_HALF_TO_ZERO, FLUSH_TO_ZERO, FloatingPointOperation,
    INPUT_DENORMAL, INVALID_OPERATION, Precision, TRAP_ENABLES,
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

/// FPProcessNaNs3 of three operands: the first that is a signaling NaN, else the first that is a quiet NaN, processed;
/// none where none is a NaN.
pub open spec fn processed_nans3(op1: u64, op2: u64, op3: u64, precision: Precision, fpcr: u64) -> Option<(u64, u64)> {
    let (type1, type2, type3) = (
        unpacked_type(op1, precision, fpcr),
        unpacked_type(op2, precision, fpcr),
        unpacked_type(op3, precision, fpcr),
    );
    if type1 is SignalingNaN {
        Some(processed_nan(op1, type1, precision, fpcr))
    } else if type2 is SignalingNaN {
        Some(processed_nan(op2, type2, precision, fpcr))
    } else if type3 is SignalingNaN {
        Some(processed_nan(op3, type3, precision, fpcr))
    } else if type1 is QuietNaN {
        Some(processed_nan(op1, type1, precision, fpcr))
    } else if type2 is QuietNaN {
        Some(processed_nan(op2, type2, precision, fpcr))
    } else if type3 is QuietNaN {
        Some(processed_nan(op3, type3, precision, fpcr))
    } else {
        None
    }
}

/// FPUnpack's value of a finite operand's magnitude, as a whole multiple of the smallest denormal: zero for a Zero, a
/// denormal FPCR flushes too.
pub open spec fn unpacked_magnitude(op: u64, precision: Precision, fpcr: u64) -> nat {
    if unpacked_type(op, precision, fpcr) is Zero {
        0
    } else {
        scaled_magnitude(op, precision)
    }
}

/// FPAdd, and FPSub where `subtract`, which flips the second operand's sign after NaNs are processed: its bits and the
/// FPSR flags it raises. Each operand's FPUnpack may raise Input Denormal; then a NaN as FPProcessNaNs gives it, the
/// default NaN and Invalid Operation for infinities of opposite signs, an infinity, a zero of the two zeros' sign where
/// both are zeros of one sign, or the sum of the two values rounded as `rounded_sum` gives it.
pub open spec fn added(op1: u64, op2: u64, subtract: bool, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let denormal = if raises_input_denormal(op1, precision, fpcr) || raises_input_denormal(op2, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign1 = op1 & sign_bit(precision) != 0;
    let sign2 = (op2 & sign_bit(precision) != 0) != subtract;
    let (result, raised) = match processed_nans(op1, op2, precision, fpcr) {
        Some(processed) => processed,
        None => if type1 is Infinity && type2 is Infinity && sign1 != sign2 {
            (default_nan(precision), INVALID_OPERATION)
        } else if (type1 is Infinity && !sign1) || (type2 is Infinity && !sign2) {
            (infinity(false, precision), 0)
        } else if (type1 is Infinity && sign1) || (type2 is Infinity && sign2) {
            (infinity(true, precision), 0)
        } else if type1 is Zero && type2 is Zero && sign1 == sign2 {
            (
                if sign1 {
                    sign_bit(precision)
                } else {
                    0
                },
                0,
            )
        } else {
            rounded_sum(
                signed(sign1, unpacked_magnitude(op1, precision, fpcr)) + signed(
                    sign2,
                    unpacked_magnitude(op2, precision, fpcr),
                ),
                minimum_exponent(precision) - fraction_width(precision),
                precision,
                fpcr,
            )
        },
    };
    (result, raised | denormal)
}

/// FPMulAdd of the addend and the two multiplicands, each already negated by FPNeg where the instruction asks: its bits
/// and the FPSR flags it raises. Each operand's FPUnpack may raise Input Denormal; then a NaN as FPProcessNaNs3 gives it,
/// but the default NaN and Invalid Operation for a quiet NaN addend with an infinity times a zero; else the default NaN
/// and Invalid Operation for an infinity times a zero or an infinity added to an infinite product of the other sign, an
/// infinity, a zero of the addend's sign where the addend and the product are zeros of one sign, or the addend plus the
/// exact product rounded once, as `rounded_sum` gives it.
pub open spec fn multiplied_added(addend: u64, op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (typea, type1, type2) = (
        unpacked_type(addend, precision, fpcr),
        unpacked_type(op1, precision, fpcr),
        unpacked_type(op2, precision, fpcr),
    );
    let denormal = if raises_input_denormal(addend, precision, fpcr) || raises_input_denormal(op1, precision, fpcr)
        || raises_input_denormal(op2, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let infinity_times_zero = (type1 is Infinity && type2 is Zero) || (type1 is Zero && type2 is Infinity);
    let signa = addend & sign_bit(precision) != 0;
    let signp = (op1 & sign_bit(precision) != 0) != (op2 & sign_bit(precision) != 0);
    let infp = type1 is Infinity || type2 is Infinity;
    let zerop = type1 is Zero || type2 is Zero;
    let (result, raised) = match processed_nans3(addend, op1, op2, precision, fpcr) {
        Some(processed) => if typea is QuietNaN && infinity_times_zero {
            (default_nan(precision), INVALID_OPERATION)
        } else {
            processed
        },
        None => if infinity_times_zero || (typea is Infinity && infp && signa != signp) {
            (default_nan(precision), INVALID_OPERATION)
        } else if (typea is Infinity && !signa) || (infp && !signp) {
            (infinity(false, precision), 0)
        } else if (typea is Infinity && signa) || (infp && signp) {
            (infinity(true, precision), 0)
        } else if typea is Zero && zerop && signa == signp {
            (
                if signa {
                    sign_bit(precision)
                } else {
                    0
                },
                0,
            )
        } else {
            rounded_sum(
                signed(signa, unpacked_magnitude(addend, precision, fpcr)) * pow2(
                    (fraction_width(precision) - minimum_exponent(precision)) as nat,
                ) + signed(
                    signp,
                    unpacked_magnitude(op1, precision, fpcr) * unpacked_magnitude(op2, precision, fpcr),
                ),
                2 * (minimum_exponent(precision) - fraction_width(precision)),
                precision,
                fpcr,
            )
        },
    };
    (result, raised | denormal)
}

/// Whether the operation is one of this file's: an FCVT to a precision other than BFloat16, which BFCVT converts to.
pub open spec fn is_arithmetic(operation: FloatingPointOperation) -> bool {
    operation is Multiply || operation is MultiplyNegated || operation is ConvertFromInteger || operation is Add
        || operation is Subtract || operation is MultiplyAdd || operation is Divide || operation is SquareRoot
        || (operation is ConvertPrecision && !(operation->to is BFloat16)) || operation is Maximum || operation is Minimum
        || operation is MaximumNumber || operation is MinimumNumber
}

/// Ra<14:10>, the addend of FMADD and its forms.
pub const ADDEND: Field = Field { lowest_bit: 10, width: 5 };

/// sf<31>: a 64-bit general-purpose register where set.
pub const SIXTY_FOUR: Field = Field { lowest_bit: 31, width: 1 };

/// scale<15:10> of a fixed-point conversion, whose fraction bits are `64 - UInt(scale)`.
pub const SCALE: Field = Field { lowest_bit: 10, width: 6 };

/// Whether the decode of a fixed-point conversion from or to a 32-bit register ends as UNDEFINED: where scale<5> is
/// clear, so that its fraction bits would exceed 32.
pub open spec fn is_refused_scale(operation: FloatingPointOperation, word: u32) -> bool {
    let fixed_point = match operation {
        FloatingPointOperation::ConvertFromInteger { fixed_point, .. } => fixed_point,
        FloatingPointOperation::ConvertToInteger { fixed_point, .. } => fixed_point,
        _ => false,
    };
    fixed_point && SIXTY_FOUR.value(word) == 0 && SCALE.value(word) < 32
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

/// What an operation of this file other than SCVTF and UCVTF makes of its operands of the precision, the first `op1`,
/// the second `op2` and an addend `op3`: its bits and the FPSR flags it raises. FMUL gives FPMul of the two; FNMUL the
/// same negated after rounding (FPNeg, which flips a NaN's sign too); FADD and FSUB FPAdd and FPSub; FMADD FPMulAdd of
/// the addend and the two, FMSUB with the first negated, FNMADD with both the addend and the first negated and FNMSUB
/// with the addend negated, by FPNeg, before NaNs are processed; FDIV FPDiv of the first by the second; FSQRT FPSqrt of
/// the first; FCVT FPConvert of the first to the precision opc names (the operation's); FMAX and FMIN FPMax and FPMin
/// of the two, FMAXNM and FMINNM FPMaxNum and FPMinNum. A scalar instruction takes them from its registers, a vector one
/// from the lanes of its own.
pub open spec fn operated(
    operation: FloatingPointOperation,
    op1: u64,
    op2: u64,
    op3: u64,
    precision: Precision,
    fpcr: u64,
) -> (u64, u64) {
    match operation {
        FloatingPointOperation::Add => added(op1, op2, false, precision, fpcr),
        FloatingPointOperation::Divide => divided(op1, op2, precision, fpcr),
        FloatingPointOperation::SquareRoot => square_root(op1, precision, fpcr),
        FloatingPointOperation::ConvertPrecision { to } => converted(op1, precision, to, fpcr, false),
        FloatingPointOperation::Maximum => extremum(op1, op2, true, precision, fpcr),
        FloatingPointOperation::Minimum => extremum(op1, op2, false, precision, fpcr),
        FloatingPointOperation::MaximumNumber => {
            let (first, second) = numbered(op1, op2, true, precision, fpcr);
            extremum(first, second, true, precision, fpcr)
        },
        FloatingPointOperation::MinimumNumber => {
            let (first, second) = numbered(op1, op2, false, precision, fpcr);
            extremum(first, second, false, precision, fpcr)
        },
        FloatingPointOperation::Subtract => added(op1, op2, true, precision, fpcr),
        FloatingPointOperation::MultiplyAdd { negate_product, negate_addend } => multiplied_added(
            op3 ^ if negate_addend {
                sign_bit(precision)
            } else {
                0
            },
            op1 ^ if negate_product {
                sign_bit(precision)
            } else {
                0
            },
            op2,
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
    }
}

/// The step on the operands of the precision: the register it writes whole, as (number, value), and FPSR after. SCVTF
/// and UCVTF write FixedToFP of the integer, with no fraction bits or `64 - UInt(scale)` for a fixed-point one; every
/// other operation what `operated` gives of `V[n]`, `V[m]` and the addend `V[a]`, FCVT in the precision opc names.
pub open spec fn arithmetic_result<L>(
    processor: Processor<L>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
) -> ((u32, u128), u64) {
    let (d, n, m) = (RD.value(word), RN.value(word), RM.value(word));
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
        _ => operated(
            operation,
            register_bits(processor, n, precision),
            register_bits(processor, m, precision),
            register_bits(processor, ADDEND.value(word), precision),
            precision,
            fpcr,
        ),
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
pub(crate) proof fn lemma_floor_log2_bounds(n: nat)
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
pub(crate) proof fn lemma_between(n: nat, k: nat)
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
pub(crate) proof fn lemma_scaled_down_scales(num: nat, j: nat, t: int)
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

/// FPRoundBase of a number times `2^j` at an exponent is FPRoundBase of the number at that exponent plus j, in either
/// format and either rounding.
pub proof fn lemma_rounded_scales(
    sign: bool,
    num: nat,
    j: nat,
    exp: int,
    precision: Precision,
    fpcr: u64,
    alternative: bool,
    odd: bool,
)
    requires
        num >= 1,
    ensures
        rounded_in(sign, num * pow2(j), exp, precision, fpcr, alternative, odd) == rounded_in(
            sign,
            num,
            exp + j,
            precision,
            fpcr,
            alternative,
            odd,
        ),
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
pub(crate) fn to_processed_nans(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (processed: Option<(u64, u64)>)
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

/// An operand whose exponent or fraction is not zero, as a mantissa and a power of two its value scaled by the smallest
/// denormal is: `2^F + frac` and `exp - 1` for a nonzero exponent, the fraction and none for a zero one.
pub(crate) fn to_mantissa(op: u64, precision: Precision) -> (parts: (u64, u64))
    requires
        !(precision is BFloat16),
        exponent_field(op, precision) != 0 || fraction_field(op, precision) != 0,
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
pub(crate) fn to_multiplied(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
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
            let (m1, k1) = to_mantissa(op1, precision);
            let (m2, k2) = to_mantissa(op2, precision);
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
                    false,
                    false,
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

/// FPProcessNaNs3, as `processed_nans3` states.
fn to_processed_nans3(op1: u64, op2: u64, op3: u64, precision: Precision, fpcr: u64) -> (processed: Option<(u64, u64)>)
    requires
        !(precision is BFloat16),
    ensures
        processed == processed_nans3(op1, op2, op3, precision, fpcr),
{
    let (type1, _) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, fpcr);
    let (type2, _) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, fpcr);
    let (type3, _) = crate::floating_point::unrounded::to_unpacked_type(op3, precision, fpcr);
    // The first signaling NaN, else the first quiet one: each pair is (op, op) so that FPProcessNaNs picks it.
    let op = if matches!(type1, FloatingPointType::SignalingNaN) {
        op1
    } else if matches!(type2, FloatingPointType::SignalingNaN) {
        op2
    } else if matches!(type3, FloatingPointType::SignalingNaN) {
        op3
    } else if matches!(type1, FloatingPointType::QuietNaN) {
        op1
    } else if matches!(type2, FloatingPointType::QuietNaN) {
        op2
    } else if matches!(type3, FloatingPointType::QuietNaN) {
        op3
    } else {
        return None;
    };
    to_processed_nans(op, op, precision, fpcr)
}

/// A finite operand's magnitude as a mantissa and a power of two, as `unpacked_magnitude` gives it: none for a Zero.
fn to_unpacked_magnitude(op: u64, fptype: FloatingPointType, precision: Precision, Ghost(fpcr): Ghost<u64>) -> (parts: (
    u64,
    u64,
))
    requires
        !(precision is BFloat16),
        fptype == unpacked_type(op, precision, fpcr),
        fptype is Zero || fptype is Denormal || fptype is Nonzero,
    ensures
        parts.0 < pow2(fraction_width(precision) as nat + 1),
        parts.1 < 2048,
        unpacked_magnitude(op, precision, fpcr) == parts.0 * pow2(parts.1 as nat),
{
    if matches!(fptype, FloatingPointType::Zero) {
        proof {
            lemma_pow2_pos(fraction_width(precision) as nat + 1);
            assert(0 * pow2(0) == 0);
        }
        (0, 0)
    } else {
        to_mantissa(op, precision)
    }
}

/// The minimum exponent of each precision this file rounds to, as `minimum_exponent` gives it.
pub(crate) fn to_minimum(precision: Precision) -> (minimum: i64)
    requires
        !(precision is BFloat16),
    ensures
        minimum as int == minimum_exponent(precision),
        -1022 <= minimum <= -14,
{
    proof {
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
    }
    match precision {
        Precision::Half => -14,
        Precision::Single | Precision::BFloat16 => -126,
        Precision::Double => -1022,
    }
}

/// FPAdd, and FPSub where `subtract`, as `added` states.
pub(crate) fn to_added(op1: u64, op2: u64, subtract: bool, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == added(op1, op2, subtract, precision, fpcr),
{
    // The planted bug ignores FZ16 for half-precision inputs.
    let input = if crate::planted::is(83) {
        fpcr & !FLUSH_HALF_TO_ZERO
    } else {
        fpcr
    };
    let (type1, denormal1) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, input);
    let (type2, denormal2) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, input);
    let denormal = if denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    };
    let (bits, f, e) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
        assert(1u64 << e >= 1) by (bit_vector)
            requires
                e < 64,
        ;
    }
    let sign_mask = 1u64 << (bits - 1);
    let sign1 = op1 & sign_mask != 0;
    let sign2 = (op2 & sign_mask != 0) != subtract;
    let (result, raised) = if let Some(processed) = to_processed_nans(op1, op2, precision, input) {
        processed
    } else {
        let infinite1 = matches!(type1, FloatingPointType::Infinity);
        let infinite2 = matches!(type2, FloatingPointType::Infinity);
        let ones = ((1u64 << e) - 1) << f;
        if infinite1 && infinite2 && sign1 != sign2 {
            (ones | (1u64 << (f - 1)), INVALID_OPERATION)
        } else if (infinite1 && !sign1) || (infinite2 && !sign2) {
            proof {
                assert(0u64 | ones == ones) by (bit_vector);
            }
            (ones, 0)
        } else if infinite1 || infinite2 {
            (sign_mask | ones, 0)
        } else if matches!(type1, FloatingPointType::Zero) && matches!(type2, FloatingPointType::Zero) && sign1 == sign2 {
            (
                if sign1 {
                    sign_mask
                } else {
                    0
                },
                0,
            )
        } else {
            let (m1, k1) = to_unpacked_magnitude(op1, type1, precision, Ghost(input));
            let (m2, k2) = to_unpacked_magnitude(op2, type2, precision, Ghost(input));
            let minimum = to_minimum(precision);
            proof {
                lemma2_to64();
                vstd::arithmetic::power2::lemma2_to64_rest();
                lemma_pow2_strictly_increases(f as nat + 1, 110);
            }
            proof {
                assert((m1 as u128) as nat == m1 as nat && (k1 as u32) as nat == k1 as nat);
                assert((m2 as u128) as nat == m2 as nat && (k2 as u32) as nat == k2 as nat);
            }
            to_rounded_sum(
                Term { negative: sign1, mantissa: m1 as u128, exponent: k1 as u32 },
                Term { negative: sign2, mantissa: m2 as u128, exponent: k2 as u32 },
                minimum - f as i64,
                precision,
                fpcr,
            )
        }
    };
    (result, raised | denormal)
}

/// FPMulAdd of the addend and the multiplicands, as `multiplied_added` states.
#[verifier::spinoff_prover]
fn to_multiplied_added(addend: u64, op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == multiplied_added(addend, op1, op2, precision, fpcr),
{
    // The planted bugs ignore FZ for inputs, or flush half-precision inputs by FZ.
    let input = if crate::planted::is(318) {
        fpcr & !FLUSH_TO_ZERO
    } else if crate::planted::is(489) && fpcr & FLUSH_TO_ZERO != 0 {
        fpcr | FLUSH_HALF_TO_ZERO
    } else {
        fpcr
    };
    let (typea, denormala) = crate::floating_point::unrounded::to_unpacked_type(addend, precision, input);
    let (type1, denormal1) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, input);
    let (type2, denormal2) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, input);
    let denormal = if denormala || denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    };
    let (bits, f, e) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
        assert(1u64 << e >= 1) by (bit_vector)
            requires
                e < 64,
        ;
    }
    let sign_mask = 1u64 << (bits - 1);
    let infinite1 = matches!(type1, FloatingPointType::Infinity);
    let infinite2 = matches!(type2, FloatingPointType::Infinity);
    let zero1 = matches!(type1, FloatingPointType::Zero);
    let zero2 = matches!(type2, FloatingPointType::Zero);
    let infinity_times_zero = (infinite1 && zero2) || (zero1 && infinite2);
    let signa = addend & sign_mask != 0;
    let signp = (op1 & sign_mask != 0) != (op2 & sign_mask != 0);
    let infinitea = matches!(typea, FloatingPointType::Infinity);
    let infinitep = infinite1 || infinite2;
    let zerop = zero1 || zero2;
    let ones = ((1u64 << e) - 1) << f;
    let default = ones | (1u64 << (f - 1));
    // The planted bugs swap the multiplicands' NaN priority, or let a quiet NaN addend beat a signaling multiplicand.
    let processed = if crate::planted::is(349) {
        to_processed_nans3(addend, op2, op1, precision, input)
    } else if crate::planted::is(490) && matches!(typea, FloatingPointType::QuietNaN) {
        to_processed_nans(addend, addend, precision, input)
    } else {
        to_processed_nans3(addend, op1, op2, precision, input)
    };
    let (result, raised) = if let Some(processed) = processed {
        // The planted bug gives the quiet NaN addend with an infinity times a zero.
        if matches!(typea, FloatingPointType::QuietNaN) && infinity_times_zero && !crate::planted::is(350) {
            (default, INVALID_OPERATION)
        } else {
            processed
        }
    } else if infinity_times_zero || (infinitea && infinitep && signa != signp) {
        (default, INVALID_OPERATION)
    } else if (infinitea && !signa) || (infinitep && !signp) {
        proof {
            assert(0u64 | ones == ones) by (bit_vector);
        }
        (ones, 0)
    } else if infinitea || infinitep {
        (sign_mask | ones, 0)
    } else if matches!(typea, FloatingPointType::Zero) && zerop && signa == signp {
        (
            if signa {
                sign_mask
            } else {
                0
            },
            0,
        )
    } else if crate::planted::is(66) {
        // The planted bug rounds the product before the addition.
        let (product, multiplied) = to_multiplied(op1, op2, precision, input);
        let (sum, summed) = to_added(addend, product, false, precision, input);
        (sum, multiplied | summed)
    } else {
        let (ma, ka) = to_unpacked_magnitude(addend, typea, precision, Ghost(input));
        let minimum = to_minimum(precision);
        let (mp, kp): (u128, u32) = if zerop {
            proof {
                assert(0 * pow2(0) == 0);
            }
            (0, 0)
        } else {
            let (m1, k1) = to_mantissa(op1, precision);
            let (m2, k2) = to_mantissa(op2, precision);
            proof {
                lemma2_to64();
                vstd::arithmetic::power2::lemma2_to64_rest();
                lemma_pow2_adds(f as nat + 1, f as nat + 1);
                lemma_pow2_strictly_increases(2 * (f as nat + 1), 110);
                lemma_pow2_strictly_increases(110, 128);
                vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
                assert(m1 * m2 < pow2(2 * (f as nat + 1))) by (nonlinear_arith)
                    requires
                        m1 < pow2(f as nat + 1),
                        m2 < pow2(f as nat + 1),
                        pow2(2 * (f as nat + 1)) == pow2(f as nat + 1) * pow2(f as nat + 1),
                ;
                lemma_pow2_adds(k1 as nat, k2 as nat);
                assert(unpacked_magnitude(op1, precision, input) * unpacked_magnitude(op2, precision, input) == (m1
                    * m2) * pow2((k1 + k2) as nat)) by (nonlinear_arith)
                    requires
                        unpacked_magnitude(op1, precision, input) == m1 * pow2(k1 as nat),
                        unpacked_magnitude(op2, precision, input) == m2 * pow2(k2 as nat),
                        pow2((k1 + k2) as nat) == pow2(k1 as nat) * pow2(k2 as nat),
                ;
            }
            (m1 as u128 * m2 as u128, (k1 + k2) as u32)
        };
        let shift = (f as i64 - minimum) as u32;
        proof {
            lemma2_to64();
            vstd::arithmetic::power2::lemma2_to64_rest();
            lemma_pow2_strictly_increases(f as nat + 1, 110);
            lemma_pow2_adds(ka as nat, shift as nat);
            let magnitude = unpacked_magnitude(addend, precision, input);
            assert(signed(signa, magnitude) * pow2(shift as nat) == signed(signa, ma as nat * pow2((ka + shift) as nat)))
                by (nonlinear_arith)
                requires
                    magnitude == ma * pow2(ka as nat),
                    pow2((ka + shift) as nat) == pow2(ka as nat) * pow2(shift as nat),
            ;
        }
        to_rounded_sum(
            Term { negative: signa, mantissa: ma as u128, exponent: ka as u32 + shift },
            Term { negative: signp, mantissa: mp, exponent: kp },
            2 * (minimum - f as i64),
            precision,
            fpcr,
        )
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
    proof {
        ADDEND.lemma_value_below(word, 5);
    }
    let op1 = crate::floating_point::unrounded::to_register_bits(processor, n, precision);
    let op2 = crate::floating_point::unrounded::to_register_bits(processor, m, precision);
    let op3 = crate::floating_point::unrounded::to_register_bits(processor, ADDEND.read(word), precision);
    // The planted bug replaces FPSR's cumulative flags with the ones raised.
    let kept = if crate::planted::is(80) {
        0
    } else {
        processor.floating_point_status
    };
    let (result, raised) = to_operated(operation, op1, op2, op3, precision, processor.floating_point_control);
    ((d, result as u128), kept | raised)
}

/// The bits and flags the operation makes of its operands, as `operated` states.
pub(crate) fn to_operated(
    operation: FloatingPointOperation,
    op1: u64,
    op2: u64,
    op3: u64,
    precision: Precision,
    fpcr: u64,
) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
        is_arithmetic(operation),
        !(operation is ConvertFromInteger),
    ensures
        result == operated(operation, op1, op2, op3, precision, fpcr),
{
    proof {
        lemma2_to64();
        crate::floating_point::unrounded::lemma_widths(precision);
    }
    let (bits, _, _) = crate::floating_point::unrounded::to_widths(precision);
    let top = bits - 1;
    match operation {
        FloatingPointOperation::Add | FloatingPointOperation::Subtract => {
            let subtract = matches!(operation, FloatingPointOperation::Subtract);
            return to_added(op1, op2, subtract, precision, fpcr);
        },
        FloatingPointOperation::Divide => {
            return to_divided(op1, op2, precision, fpcr);
        },
        FloatingPointOperation::SquareRoot => {
            return to_square_root(op1, precision, fpcr);
        },
        FloatingPointOperation::ConvertPrecision { to } => {
            return to_converted(op1, precision, to, fpcr, false);
        },
        FloatingPointOperation::Maximum | FloatingPointOperation::Minimum | FloatingPointOperation::MaximumNumber
        | FloatingPointOperation::MinimumNumber => {
            let maximum = matches!(operation, FloatingPointOperation::Maximum | FloatingPointOperation::MaximumNumber);
            let number = matches!(
                operation,
                FloatingPointOperation::MaximumNumber | FloatingPointOperation::MinimumNumber
            );
            return to_extremum(op1, op2, maximum, number, precision, fpcr);
        },
        FloatingPointOperation::MultiplyAdd { negate_product, negate_addend } => {
            let sign = 1u64 << top;
            proof {
                assert(op3 ^ 0u64 == op3 && op1 ^ 0u64 == op1) by (bit_vector);
            }
            let addend = if negate_addend {
                op3 ^ sign
            } else {
                op3
            };
            let first = if negate_product {
                op1 ^ sign
            } else {
                op1
            };
            return to_multiplied_added(addend, first, op2, precision, fpcr);
        },
        _ => {},
    }
    let negated = matches!(operation, FloatingPointOperation::MultiplyNegated);
    // The planted bug negates the first operand of FNMUL before rounding where neither is a NaN.
    let (type1, _) = crate::floating_point::unrounded::to_unpacked_type(op1, precision, fpcr);
    let (type2, _) = crate::floating_point::unrounded::to_unpacked_type(op2, precision, fpcr);
    let early = crate::planted::is(89) && negated && !matches!(
        type1,
        FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN,
    ) && !matches!(type2, FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN);
    let first = if early {
        op1 ^ (1u64 << top)
    } else {
        op1
    };
    let (product, raised) = to_multiplied(first, op2, precision, fpcr);
    // The planted bug leaves a zero product of FNMUL unnegated.
    let kept = crate::planted::is(317) && product & !(1u64 << top) == 0;
    let result = if negated && !early && !kept {
        product ^ (1u64 << top)
    } else {
        product
    };
    (result, raised)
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
            | FloatingPointOperation::ConvertFromInteger { .. } | FloatingPointOperation::Add
            | FloatingPointOperation::Subtract | FloatingPointOperation::MultiplyAdd { .. }
            | FloatingPointOperation::Divide | FloatingPointOperation::SquareRoot
            | FloatingPointOperation::ConvertPrecision { to: Precision::Half | Precision::Single | Precision::Double }
            | FloatingPointOperation::Maximum | FloatingPointOperation::Minimum | FloatingPointOperation::MaximumNumber
            | FloatingPointOperation::MinimumNumber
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
