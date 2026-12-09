//! [FMAX (scalar)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMAX--scalar---Floating-point-maximum--scalar--),
//! FMIN, FMAXNM and FMINNM, as Arm's pseudocode gives them with FPCR.AH clear: the
//! [FPMax](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMax.3),
//! FPMin, FPMaxNum and FPMinNum they call. The larger (or smaller) operand's value is one an operand holds exactly, and
//! FPRound of such a value is that operand, in any rounding mode and with no exception: FPUnpack has already made a
//! denormal that FPCR flushes a zero.

use vstd::prelude::*;

use crate::floating_point::arithmetic::to_processed_nans;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{infinity, processed_nans};
use crate::floating_point::unrounded::{
    FloatingPointType, to_unpacked_type, to_value_order, to_widths,
};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    lemma_widths, raises_input_denormal, sign_bit, unpacked_type, value_order,
};
use crate::floating_point::{FLUSH_HALF_TO_ZERO, INPUT_DENORMAL, Precision};

verus! {

/// FPMaxNum's and FPMinNum's operands for FPMax and FPMin: a quiet NaN against an operand that is not one replaced by
/// the infinity that loses, minus infinity for a maximum and plus infinity for a minimum.
pub open spec fn numbered(op1: u64, op2: u64, maximum: bool, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    if type1 is QuietNaN && !(type2 is QuietNaN) {
        (infinity(maximum, precision), op2)
    } else if !(type1 is QuietNaN) && type2 is QuietNaN {
        (op1, infinity(maximum, precision))
    } else {
        (op1, op2)
    }
}

/// FPMax, or FPMin where not `maximum`: its bits and the FPSR flags it raises. Each operand's FPUnpack may raise Input
/// Denormal; then a NaN as FPProcessNaNs gives it; else the first operand where its value is the larger (the smaller),
/// else the second: an infinity of its sign, a zero whose sign is both signs' and (either sign's or), or the operand.
pub open spec fn extremum(op1: u64, op2: u64, maximum: bool, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let denormal = if raises_input_denormal(op1, precision, fpcr) || raises_input_denormal(op2, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let (sign1, sign2) = (op1 & sign_bit(precision) != 0, op2 & sign_bit(precision) != 0);
    let (result, raised) = match processed_nans(op1, op2, precision, fpcr) {
        Some(processed) => processed,
        None => {
            let order = value_order(op1, op2, precision, fpcr);
            let first = if maximum {
                order > 0
            } else {
                order < 0
            };
            let (fptype, sign, op) = if first {
                (type1, sign1, op1)
            } else {
                (type2, sign2, op2)
            };
            if fptype is Infinity {
                (infinity(sign, precision), 0)
            } else if fptype is Zero {
                (
                    if (maximum && sign1 && sign2) || (!maximum && (sign1 || sign2)) {
                        sign_bit(precision)
                    } else {
                        0
                    },
                    0,
                )
            } else {
                (op, 0)
            }
        },
    };
    (result, raised | denormal)
}

/// FPMax, FPMin, FPMaxNum or FPMinNum of the operands, as `extremum` and `numbered` state.
pub fn to_extremum(op1: u64, op2: u64, maximum: bool, number: bool, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == if number {
            extremum(numbered(op1, op2, maximum, precision, fpcr).0, numbered(op1, op2, maximum, precision, fpcr).1, maximum, precision, fpcr)
        } else {
            extremum(op1, op2, maximum, precision, fpcr)
        },
{
    // The planted bug flushes no half-precision input under FZ16.
    let fpcr = if crate::planted::is(347) && matches!(precision, Precision::Half) {
        fpcr & !FLUSH_HALF_TO_ZERO
    } else {
        fpcr
    };
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        assert(1u64 << e >= 2) by (bit_vector)
            requires
                1 <= e < 64,
        ;
    }
    let sign_mask = 1u64 << (bits - 1);
    let (type1, _) = to_unpacked_type(op1, precision, fpcr);
    let (type2, _) = to_unpacked_type(op2, precision, fpcr);
    let infinite = ((1u64 << e) - 1) << f;
    let losing = if maximum {
        sign_mask | infinite
    } else {
        infinite
    };
    proof {
        assert(0u64 | infinite == infinite) by (bit_vector);
    }
    let quiet1 = matches!(type1, FloatingPointType::QuietNaN)
        // The planted bug replaces a signaling NaN too.
        || (crate::planted::is(85) && matches!(type1, FloatingPointType::SignalingNaN));
    let quiet2 = matches!(type2, FloatingPointType::QuietNaN)
        || (crate::planted::is(85) && matches!(type2, FloatingPointType::SignalingNaN));
    // The planted bugs replace no quiet NaN.
    let replaces = number && !crate::planted::is(486) && !crate::planted::is(68);
    let (op1, op2) = if replaces && quiet1 && !quiet2 {
        (losing, op2)
    } else if replaces && !quiet1 && quiet2 {
        (op1, losing)
    } else {
        (op1, op2)
    };
    let (type1, raises1) = to_unpacked_type(op1, precision, fpcr);
    let (type2, raises2) = to_unpacked_type(op2, precision, fpcr);
    let denormal = if raises1 || raises2 {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign1 = op1 & sign_mask != 0;
    let sign2 = op2 & sign_mask != 0;
    let (result, raised) = if let Some(processed) = to_processed_nans(op1, op2, precision, fpcr) {
        let signaling1 = matches!(type1, FloatingPointType::SignalingNaN);
        let signaling2 = matches!(type2, FloatingPointType::SignalingNaN);
        // The planted bugs leave a signaling NaN unquieted, and give a quiet NaN the default NaN.
        if (crate::planted::is(315) || crate::planted::is(485)) && (signaling1 || signaling2) {
            (
                if signaling1 {
                    op1
                } else {
                    op2
                },
                processed.1,
            )
        } else if crate::planted::is(484) && !signaling1 && !signaling2 {
            ((infinite | (1u64 << (f - 1))), processed.1)
        } else {
            processed
        }
    } else {
        let order = to_value_order(op1, op2, precision, fpcr);
        let first = if maximum {
            order > 0
        } else {
            order < 0
        };
        let (fptype, sign, op) = if first {
            (type1, sign1, op1)
        } else {
            (type2, sign2, op2)
        };
        match fptype {
            FloatingPointType::Infinity => (
                if sign {
                    sign_mask | infinite
                } else {
                    infinite
                },
                0,
            ),
            FloatingPointType::Zero => {
                let both = matches!(type1, FloatingPointType::Zero) && matches!(type2, FloatingPointType::Zero);
                // The planted bugs take the first zero's sign, or the other sign rule, for two zeros.
                let both_signs = if both && (crate::planted::is(505) || crate::planted::is(316) || crate::planted::is(346)) {
                    !maximum
                } else {
                    maximum
                };
                let negative = if both && crate::planted::is(67) {
                    sign1
                } else if both_signs {
                    sign1 && sign2
                } else {
                    sign1 || sign2
                };
                (
                    if negative {
                        sign_mask
                    } else {
                        0
                    },
                    0,
                )
            },
            _ => (op, 0),
        }
    };
    (result, raised | denormal)
}

} // verus!

#[cfg(test)]
#[path = "extremum_tests.rs"]
mod tests;
