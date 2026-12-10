//! [FCVT](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVT--Floating-point-convert-precision--scalar--)
//! between half, single and double precision, as Arm's pseudocode gives it with FPCR.AH clear: the
//! [FPConvert](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPConvert.3)
//! it calls, with FPUnpackCV and FPRoundCV, which leave FPCR.FZ16 out and read FPCR.AHP for half precision, and
//! FPConvertNaN.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::lemma2_to64;
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::floating_point::FLUSH_TO_ZERO;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{default_nan, infinity, lemma_rounded_scales, quiet_bit};
use crate::floating_point::arithmetic::{to_mantissa, to_minimum};
use crate::floating_point::rounded::to_rounded_in;
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{minimum_exponent, rounded_in};
use crate::floating_point::unrounded::FloatingPointType;
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_field, exponent_width, fraction_field, fraction_width, lemma_widths, low_ones,
    raises_input_denormal, scaled_magnitude, sign_bit, unpacked_type,
};
use crate::floating_point::unrounded::{to_unpacked_type, to_widths};
use crate::floating_point::{
    ALTERNATIVE_HALF, DEFAULT_NAN, FLUSH_HALF_TO_ZERO, INPUT_DENORMAL, INVALID_OPERATION, Precision,
};

verus! {

/// FPCR with FZ16 clear, as FPUnpackCV and FPRoundCV take it.
pub open spec fn without_half_flush(fpcr: u64) -> u64 {
    fpcr & !FLUSH_HALF_TO_ZERO
}

/// Whether half precision is in the alternative format: FPCR.AHP set, for a half-precision value.
pub open spec fn is_alternative(precision: Precision, fpcr: u64) -> bool {
    precision is Half && fpcr & ALTERNATIVE_HALF != 0
}

/// FPUnpackCV's type: FPUnpack's with FZ16 clear, but a number for an exponent of ones of half precision in the
/// alternative format, which has no infinity or NaN.
pub open spec fn converted_type(op: u64, from: Precision, fpcr: u64) -> FloatingPointType {
    if is_alternative(from, fpcr) && exponent_field(op, from) == low_ones(exponent_width(from)) {
        FloatingPointType::Nonzero
    } else {
        unpacked_type(op, from, without_half_flush(fpcr))
    }
}

/// FPConvertNaN: the sign, an exponent of ones and the quiet bit, and the payload below the source's quiet bit placed
/// at the top of the destination's, its low bits dropped where the destination's is narrower.
pub open spec fn converted_nan(op: u64, from: Precision, to: Precision) -> u64 {
    let (from_fraction, to_fraction) = (fraction_width(from), fraction_width(to));
    let payload = op & low_ones((from_fraction - 1) as u64);
    (if op & sign_bit(from) != 0 {
        sign_bit(to)
    } else {
        0
    }) | (low_ones(exponent_width(to)) << to_fraction) | quiet_bit(to) | if to_fraction >= from_fraction {
        payload << ((to_fraction - from_fraction) as u64)
    } else {
        payload >> ((from_fraction - to_fraction) as u64)
    }
}

/// FPConvert of the operand from one precision to another, in FPRounding_ODD where `odd` (FCVTXN), else in FPCR's
/// rounding mode: its bits and the FPSR flags it raises. FPUnpackCV may raise Input Denormal; then for a NaN a zero of its sign where the destination is half
/// precision in the alternative format, else the default NaN where FPCR.DN is set, else FPConvertNaN, with Invalid
/// Operation for a signaling NaN or the alternative format; for an infinity the largest value of its sign and Invalid
/// Operation in the alternative format, else the infinity; a zero of its sign; or the value rounded by FPRoundCV.
pub open spec fn converted(op: u64, from: Precision, to: Precision, fpcr: u64, odd: bool) -> (u64, u64) {
    let fptype = converted_type(op, from, fpcr);
    let alternative = is_alternative(to, fpcr);
    let sign = op & sign_bit(from) != 0;
    let sign_bits = if sign {
        sign_bit(to)
    } else {
        0
    };
    let denormal = if raises_input_denormal(op, from, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let (result, raised) = if fptype is SignalingNaN || fptype is QuietNaN {
        (
            if alternative {
                sign_bits
            } else if fpcr & DEFAULT_NAN != 0 {
                default_nan(to)
            } else {
                converted_nan(op, from, to)
            },
            if fptype is SignalingNaN || alternative {
                INVALID_OPERATION
            } else {
                0
            },
        )
    } else if fptype is Infinity {
        if alternative {
            (sign_bits | (low_ones(exponent_width(to)) << fraction_width(to)) | low_ones(fraction_width(to)), INVALID_OPERATION)
        } else {
            (infinity(sign, to), 0)
        }
    } else if fptype is Zero {
        (sign_bits, 0)
    } else {
        rounded_in(
            sign,
            scaled_magnitude(op, from),
            minimum_exponent(from) - fraction_width(from),
            to,
            without_half_flush(fpcr),
            alternative,
            odd,
        )
    };
    (result, raised | denormal)
}

/// FPConvert, as `converted` states.
pub fn to_converted(op: u64, from: Precision, to: Precision, fpcr: u64, odd: bool) -> (result: (u64, u64))
    requires
        !(from is BFloat16),
        !(to is BFloat16),
    ensures
        result == converted(op, from, to, fpcr, odd),
{
    let (bits, f, e) = to_widths(from);
    let (to_bits, to_f, to_e) = to_widths(to);
    proof {
        lemma_widths(from);
        lemma_widths(to);
        lemma2_to64();
        assert(1u64 << e >= 2 && 1u64 << to_e >= 1 && 1u64 << to_f >= 1 && 1u64 << ((f - 1) as u64) >= 1) by (bit_vector)
            requires
                1 <= e < 64,
                to_e < 64,
                to_f < 64,
                1 <= f < 64,
        ;
    }
    let unflushed = fpcr & !FLUSH_HALF_TO_ZERO;
    let (unpacked, raises) = to_unpacked_type(op, from, unflushed);
    proof {
        // Clearing FZ16 leaves FZ, so Input Denormal is raised as FPCR raises it.
        assert(FLUSH_HALF_TO_ZERO == 0x80000u64 && FLUSH_TO_ZERO == 0x1000000u64) by (compute);
        assert(unflushed & 0x1000000u64 == fpcr & 0x1000000u64) by (bit_vector)
            requires
                unflushed == fpcr & !0x80000u64,
        ;
        assert(raises_input_denormal(op, from, unflushed) == raises_input_denormal(op, from, fpcr));
    }
    let ones = (1u64 << e) - 1;
    let exp = (op >> f) & ones;
    proof {
        assert(exp == exponent_field(op, from));
        assert(op & (((1u64 << f) - 1) as u64) == fraction_field(op, from));
    }
    // The planted bug ignores AHP.
    let alternative_half = fpcr & ALTERNATIVE_HALF != 0 && !crate::planted::is(488);
    let fptype = if matches!(from, Precision::Half) && alternative_half && exp == ones {
        FloatingPointType::Nonzero
    } else {
        unpacked
    };
    let sign = op & (1u64 << (bits - 1)) != 0;
    let sign_bits = if sign {
        1u64 << (to_bits - 1)
    } else {
        0
    };
    let alternative = matches!(to, Precision::Half) && alternative_half;
    let to_ones = (1u64 << to_e) - 1;
    let to_infinity = to_ones << to_f;
    let to_quiet = 1u64 << (to_f - 1);
    let denormal = if raises {
        INPUT_DENORMAL
    } else {
        0
    };
    let (result, raised) = match fptype {
        FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN => {
            let signaling = matches!(fptype, FloatingPointType::SignalingNaN);
            // The planted bug gives the default NaN for every NaN.
            let value = if alternative {
                sign_bits
            } else if fpcr & DEFAULT_NAN != 0 || crate::planted::is(321) {
                to_infinity | to_quiet
            } else {
                // The planted bug drops the payload.
                let payload = if crate::planted::is(71) {
                    0
                } else {
                    op & ((1u64 << (f - 1)) - 1)
                };
                let placed = if to_f >= f {
                    payload << (to_f - f)
                } else {
                    payload >> (f - to_f)
                };
                // The planted bugs leave a signaling NaN unquieted.
                let quiet = if signaling && (crate::planted::is(72) || crate::planted::is(320)) {
                    0
                } else {
                    to_quiet
                };
                sign_bits | to_infinity | quiet | placed
            };
            (
                value,
                if signaling || alternative {
                    INVALID_OPERATION
                } else {
                    0
                },
            )
        },
        FloatingPointType::Infinity => {
            if alternative {
                (sign_bits | to_infinity | ((1u64 << to_f) - 1), INVALID_OPERATION)
            } else {
                (sign_bits | to_infinity, 0)
            }
        },
        FloatingPointType::Zero => (sign_bits, 0),
        FloatingPointType::Nonzero | FloatingPointType::Denormal => {
            proof {
                // A zero exponent and fraction unpack as Zero, and the alternative format's number has an exponent of
                // ones.
                if exponent_field(op, from) == 0 && fraction_field(op, from) == 0 {
                    assert(unpacked_type(op, from, unflushed) is Zero);
                    assert(ones >= 1);
                }
            }
            let (m, k) = to_mantissa(op, from);
            let minimum = to_minimum(from);
            proof {
                lemma_rounded_scales(
                    sign,
                    m as nat,
                    k as nat,
                    minimum_exponent(from) - fraction_width(from),
                    to,
                    without_half_flush(fpcr),
                    alternative,
                    odd,
                );
            }
            // The planted bug flushes a half-precision denormal input where FZ16 is set.
            if crate::planted::is(73) && matches!(from, Precision::Half) && exp == 0 && fpcr & FLUSH_HALF_TO_ZERO != 0 {
                (sign_bits, 0)
            } else {
                to_rounded_in(sign, m as u128, k as i64 + minimum - f as i64, to, unflushed, alternative, odd)
            }
        },
    };
    (result, raised | denormal)
}

} // verus!

#[cfg(test)]
#[path = "convert_tests.rs"]
mod tests;
