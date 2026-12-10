//! The reciprocal estimates and FRECPX's exponent, as Arm's shared pseudocode gives them with FPCR.AH clear, so that
//! FEAT_RPRES's increased precision is never taken:
//! [FPRecipEstimate](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecipEstimate.2)
//! with [RecipEstimate](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.RecipEstimate.2),
//! [FPRSqrtEstimate](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRSqrtEstimate.2)
//! with [RecipSqrtEstimate](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.RecipSqrtEstimate.2),
//! and [FPRecpX](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecpX.2).
//! Each transcribes Arm's text: the estimate's fraction is scaled as a double's 52 bits, whatever the precision.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, lemma2_to64_rest,
    pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u64_shl_is_mul;
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{default_nan, infinity, processed_nan, processed_nans};
use crate::floating_point::arithmetic::{to_minimum, to_processed_nans};
use crate::floating_point::rounded::to_floor_log2;
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{
    floor_log2, minimum_exponent, overflows_to_infinity, rounding_mode,
};
use crate::floating_point::unrounded::{FloatingPointType, to_unpacked_type, to_widths};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_field, exponent_width, flushes_inputs, fraction_field, fraction_width, is_nan,
    lemma_widths, low_ones, raises_input_denormal, scaled_magnitude, sign_bit, unpacked_type,
};
use crate::floating_point::{
    DIVIDE_BY_ZERO, FLUSH_HALF_TO_ZERO, FLUSH_TO_ZERO, INEXACT, INPUT_DENORMAL, INVALID_OPERATION,
    OVERFLOW, Precision, ROUNDING_MODE_SHIFT, UNDERFLOW,
};

verus! {

/// RecipEstimate of `a` in 256 to 511, standing for 0.5 to 1.0 in steps of 1/512: `a * 2 + 1` (to the nearest),
/// `b = 2^19 DIV` that, then `(b + 1) DIV 2` (to the nearest), standing for 1.0 to 2.0.
pub open spec fn reciprocal_estimate(a: nat) -> nat {
    (0x8_0000nat / (a * 2 + 1) + 1) / 2
}

/// RecipSqrtEstimate's loop from b: b raised by one while `a * (b + 1) * (b + 1) < 2^28`. Wherever that product is below
/// 2^28 (a at least 1), b is below 2^14, which bounds the recursion.
pub open spec fn root_estimate_bound(a: nat, b: nat) -> nat
    decreases 0x4000 - b,
{
    if b < 0x4000 && a * (b + 1) * (b + 1) < 0x1000_0000 {
        root_estimate_bound(a, b + 1)
    } else {
        b
    }
}

/// RecipSqrtEstimate of `a` in 128 to 511, standing for 0.25 to 1.0: below 256 `a * 2 + 1` in units of 1/512, else its
/// bottom bit discarded and `(a + 1) * 2` in units of 1/256, each to the nearest; b raised from 512 by the loop, so
/// the largest b below `2^14 / sqrt(a)`; then `(b + 1) DIV 2` (to the nearest), standing for 1.0 to 2.0.
pub open spec fn reciprocal_square_root_estimate(a: nat) -> nat {
    let scaled = if a < 256 {
        a * 2 + 1
    } else {
        (a / 2 * 2 + 1) * 2
    };
    (root_estimate_bound(scaled, 512) + 1) / 2
}

/// The precision's exponent bias, `2^(E-1) - 1`.
pub open spec fn bias(precision: Precision) -> int {
    1 - minimum_exponent(precision)
}

/// `fraction<51:0>` of the estimates: the operand's fraction followed by zeros to 52 bits.
pub open spec fn double_fraction(op: u64, precision: Precision) -> nat {
    fraction_field(op, precision) as nat * pow2((52 - fraction_width(precision)) as nat)
}

/// FPMaxNormal of the sign: an exponent of ones but its lowest bit, and a fraction of ones.
pub open spec fn maximum_normal(sign: bool, precision: Precision) -> u64 {
    (if sign {
        sign_bit(precision)
    } else {
        0
    }) | (((low_ones(exponent_width(precision)) - 1) as u64) << fraction_width(precision)) | low_ones(
        fraction_width(precision),
    )
}

/// FPRecipEstimate's estimate of a number neither below `2^-(bias + 1)` nor flushed: the sign, the exponent
/// `2 * bias - 1 - exp` and RecipEstimate's fraction, of an operand whose zero exponent is taken as -1 (its fraction
/// shifted two places) or as 0 (shifted one place, where fraction<51> is set), a result exponent of 0 or -1 giving a
/// denormal (the fraction shifted one or two places right under a leading one).
pub open spec fn reciprocal_estimate_bits(op: u64, precision: Precision) -> u64 {
    let zero = op & sign_bit(precision);
    let f = fraction_width(precision);
    let fraction = double_fraction(op, precision);
    let exp = exponent_field(op, precision) as int;
    let (fraction, exp) = if exp != 0 {
        (fraction, exp)
    } else if fraction < pow2(51) {
        (fraction * 4 % pow2(52), -1)
    } else {
        (fraction * 2 % pow2(52), 0)
    };
    let estimate = reciprocal_estimate(256 + fraction / pow2(44));
    let result_exp = 2 * bias(precision) - 1 - exp;
    let fraction = estimate % 256 * pow2(44);
    let (fraction, result_exp) = if result_exp == 0 {
        (pow2(51) + fraction / 2, 0)
    } else if result_exp == -1 {
        (pow2(50) + fraction / 4, 0)
    } else {
        (fraction, result_exp)
    };
    zero | ((result_exp as u64) << f) | ((fraction / pow2((52 - f) as nat)) as u64)
}

/// FPRSqrtEstimate's estimate of a positive number: the exponent `(3 * bias - 1 - exp) DIV 2` and RecipSqrtEstimate's
/// fraction, of `'1':fraction<51:44>` for an even exponent and `'01':fraction<51:45>` for an odd one, where a
/// denormal's fraction is shifted left until fraction<51> is set, its exponent lowered once for each place
/// (`51 - floor_log2` places), and then once more without lowering it.
pub open spec fn reciprocal_square_root_bits(op: u64, precision: Precision) -> u64 {
    let f = fraction_width(precision);
    let fraction = double_fraction(op, precision);
    let exp = exponent_field(op, precision) as int;
    let (fraction, exp) = if exp != 0 {
        (fraction, exp)
    } else {
        let places = (51 - floor_log2(fraction)) as nat;
        (fraction * pow2(places + 1) % pow2(52), -places)
    };
    let scaled = if exp % 2 == 0 {
        256 + fraction / pow2(44)
    } else {
        128 + fraction / pow2(45)
    };
    let estimate = reciprocal_square_root_estimate(scaled);
    let result_exp = (3 * bias(precision) - 1 - exp) / 2;
    (((result_exp as u64) << f) | (((estimate % 256) as u64) << ((f - 8) as u64)))
}

/// FPRecipEstimate: its bits and the FPSR flags it raises. FPUnpack may raise Input Denormal; then a NaN as
/// FPProcessNaN gives it; for an infinity a zero of its sign; for a zero the infinity of its sign and Divide by Zero;
/// below `2^-(bias + 1)` (`2^(F-2)` smallest denormals), whose reciprocal overflows, the infinity or FPMaxNormal of its
/// sign as FPCR's mode overflows, with Overflow and Inexact; at or above `2^(bias - 1)` where FPCR flushes the
/// precision, a zero of its sign and Underflow; else `reciprocal_estimate_bits`.
pub open spec fn reciprocal_estimated(op: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let fptype = unpacked_type(op, precision, fpcr);
    let sign = op & sign_bit(precision) != 0;
    let zero = op & sign_bit(precision);
    let f = fraction_width(precision);
    let denormal = if raises_input_denormal(op, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let (result, raised) = if is_nan(fptype) {
        processed_nan(op, fptype, precision, fpcr)
    } else if fptype is Infinity {
        (zero, 0)
    } else if fptype is Zero {
        (infinity(sign, precision), DIVIDE_BY_ZERO)
    } else if scaled_magnitude(op, precision) < pow2((f - 2) as nat) {
        (
            if overflows_to_infinity(rounding_mode(fpcr), sign) {
                infinity(sign, precision)
            } else {
                maximum_normal(sign, precision)
            },
            OVERFLOW | INEXACT,
        )
    } else if flushes_inputs(precision, fpcr) && scaled_magnitude(op, precision) >= pow2(
        (2 * bias(precision) - 2 + f) as nat,
    ) {
        (zero, UNDERFLOW)
    } else {
        (reciprocal_estimate_bits(op, precision), 0)
    };
    (result, raised | denormal)
}

/// FPRSqrtEstimate: its bits and the FPSR flags it raises. FPUnpack may raise Input Denormal; then a NaN as
/// FPProcessNaN gives it; for a zero the infinity of its sign and Divide by Zero; for any other negative operand the
/// default NaN and Invalid Operation; for an infinity a positive zero; else `reciprocal_square_root_bits`.
pub open spec fn reciprocal_square_root_estimated(op: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let fptype = unpacked_type(op, precision, fpcr);
    let sign = op & sign_bit(precision) != 0;
    let denormal = if raises_input_denormal(op, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let (result, raised) = if is_nan(fptype) {
        processed_nan(op, fptype, precision, fpcr)
    } else if fptype is Zero {
        (infinity(sign, precision), DIVIDE_BY_ZERO)
    } else if sign {
        (default_nan(precision), INVALID_OPERATION)
    } else if fptype is Infinity {
        (0, 0)
    } else {
        (reciprocal_square_root_bits(op, precision), 0)
    };
    (result, raised | denormal)
}

/// FPRecpX: its bits and the FPSR flags it raises. FPUnpack may raise Input Denormal; then a NaN as FPProcessNaN gives
/// it; else the sign, a zero fraction, and the exponent inverted (NOT of its E bits), but all ones less one for a zero
/// exponent (a zero or a denormal, flushed or not).
pub open spec fn reciprocal_exponent(op: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let fptype = unpacked_type(op, precision, fpcr);
    let exp = exponent_field(op, precision);
    let ones = low_ones(exponent_width(precision));
    let denormal = if raises_input_denormal(op, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let (result, raised) = if is_nan(fptype) {
        processed_nan(op, fptype, precision, fpcr)
    } else {
        (
            (op & sign_bit(precision)) | (((if exp == 0 {
                ones - 1
            } else {
                ones - exp
            }) as u64) << fraction_width(precision)),
            0,
        )
    };
    (result, raised | denormal)
}

/// FPProcessNaN of a NaN operand, as FPProcessNaNs of it twice gives it.
proof fn lemma_processed_nan_alone(op: u64, precision: Precision, fpcr: u64)
    ensures
        processed_nans(op, op, precision, fpcr) == if is_nan(unpacked_type(op, precision, fpcr)) {
            Some(processed_nan(op, unpacked_type(op, precision, fpcr), precision, fpcr))
        } else {
            None
        },
{
}

/// RecipEstimate, as `reciprocal_estimate` states.
pub(crate) fn to_reciprocal_estimate(a: u64) -> (estimate: u64)
    requires
        256 <= a < 512,
    ensures
        estimate as nat == reciprocal_estimate(a as nat),
        estimate < 512,
{
    let b = 0x8_0000 / (a * 2 + 1);
    proof {
        vstd::arithmetic::div_mod::lemma_div_is_ordered_by_denominator(0x8_0000, 513, (a * 2 + 1) as int);
        vstd::bits::lemma_u64_shr_is_div((b + 1) as u64, 1);
        lemma2_to64();
    }
    // The planted bug drops the last rounding to the nearest.
    if crate::planted::is(3035) {
        b / 2
    } else {
        (b + 1) >> 1
    }
}

/// RecipSqrtEstimate, as `reciprocal_square_root_estimate` states.
pub(crate) fn to_reciprocal_square_root_estimate(a: u64) -> (estimate: u64)
    requires
        128 <= a < 512,
    ensures
        estimate as nat == reciprocal_square_root_estimate(a as nat),
        estimate <= 0x2000,
{
    let scaled = if a < 256 {
        a * 2 + 1
    } else {
        (a / 2 * 2 + 1) * 2
    };
    let mut b: u64 = 512;
    loop
        invariant
            scaled < 1100,
            512 <= b <= 0x4000,
            root_estimate_bound(scaled as nat, b as nat) == root_estimate_bound(scaled as nat, 512),
        ensures
            b <= 0x4000,
            root_estimate_bound(scaled as nat, 512) == b,
        decreases 0x4000 - b,
    {
        if b >= 0x4000 {
            break;
        }
        proof {
            assert(scaled * (b + 1) * (b + 1) <= 1100 * 0x4001 * 0x4001) by (nonlinear_arith)
                requires
                    scaled < 1100,
                    b + 1 <= 0x4001,
            ;
        }
        proof {
            assert(scaled * (b + 1) <= 1100 * 0x4001) by (nonlinear_arith)
                requires
                    scaled < 1100,
                    b + 1 <= 0x4001,
            ;
        }
        if scaled * (b + 1) * (b + 1) >= 0x1000_0000 {
            break;
        }
        b += 1;
    }
    proof {
        vstd::bits::lemma_u64_shr_is_div((b + 1) as u64, 1);
        lemma2_to64();
    }
    (b + 1) >> 1
}

/// `fraction<51:0>` of the estimates, as `double_fraction` states, and the operand's fraction it widens.
fn to_double_fraction(op: u64, precision: Precision) -> (parts: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        parts.0 as nat == double_fraction(op, precision),
        parts.0 < pow2(52),
        parts.1 == fraction_field(op, precision),
        parts.1 != 0 ==> parts.0 != 0,
{
    let (_, f, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
        lemma2_to64_rest();
        assert(op & (((1u64 << f) - 1) as u64) < 1u64 << f) by (bit_vector)
            requires
                1 <= f < 64,
        ;
        assert(1u64 << f >= 1) by (bit_vector)
            requires
                f < 64,
        ;
        lemma_u64_shl_is_mul(1, f);
        lemma_u64_shl_is_mul(1, (52 - f) as u64);
        lemma_pow2_adds(f as nat, (52 - f) as nat);
        lemma_pow2_pos((52 - f) as nat);
    }
    let frac = op & ((1u64 << f) - 1);
    let widen = 1u64 << (52 - f);
    proof {
        assert(frac == fraction_field(op, precision));
        vstd::arithmetic::mul::lemma_mul_strict_inequality(frac as int, pow2(f as nat) as int, widen as int);
        assert(f as nat + (52 - f) as nat == 52);
        assert(frac != 0 ==> frac * widen != 0) by (nonlinear_arith)
            requires
                widen > 0,
        ;
    }
    (frac * widen, frac)
}

/// FPRecipEstimate's estimate, as `reciprocal_estimate_bits` states.
fn to_reciprocal_estimate_bits(op: u64, precision: Precision) -> (bits: u64)
    requires
        !(precision is BFloat16),
        exponent_field(op, precision) < low_ones(exponent_width(precision)),
    ensures
        bits == reciprocal_estimate_bits(op, precision),
{
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
        lemma2_to64_rest();
        assert(1u64 << e >= 2 && 1u64 << f >= 2) by (bit_vector)
            requires
                1 <= e < 64,
                1 <= f < 64,
        ;
    }
    let zero = op & (1u64 << (bits - 1));
    let exp = (op >> f) & ((1u64 << e) - 1);
    let minimum = to_minimum(precision);
    let bias = (1 - minimum) as u64;
    let widen = 1u64 << (52 - f);
    let (mut fraction, _) = to_double_fraction(op, precision);
    proof {
        assert(exp == exponent_field(op, precision));
        lemma_u64_shl_is_mul(1, (52 - f) as u64);
        lemma_u64_shl_is_mul(1, e);
        assert(pow2(51) == 0x8_0000_0000_0000 && pow2(52) == 0x10_0000_0000_0000 && pow2(44) == 0x1000_0000_0000
            && pow2(50) == 0x4_0000_0000_0000);
        assert(bias as int == 1 - minimum_exponent(precision));
        assert(2 * bias - 1 == low_ones(e) - 2);
        assert(exp <= 0x7FF) by (bit_vector)
            requires
                exp == (op >> f) & (((1u64 << e) - 1) as u64),
                e <= 11,
        ;
    }
    let mut exponent: i64 = exp as i64;
    if exp == 0 {
        if fraction < 0x8_0000_0000_0000 {
            fraction = fraction * 4 % 0x10_0000_0000_0000;
            exponent = -1;
        } else {
            fraction = fraction * 2 % 0x10_0000_0000_0000;
        }
    }
    let estimate = to_reciprocal_estimate(256 + fraction / 0x1000_0000_0000);
    let mut result_exp: i64 = 2 * bias as i64 - 1 - exponent;
    let mut fraction = estimate % 256 * 0x1000_0000_0000;
    if result_exp == 0 {
        fraction = 0x8_0000_0000_0000 + fraction / 2;
    } else if result_exp == -1 {
        fraction = 0x4_0000_0000_0000 + fraction / 4;
        result_exp = 0;
    }
    proof {
        assert(0 <= result_exp <= 2 * bias);
    }
    zero | ((result_exp as u64) << f) | (fraction / widen)
}

/// FPRecipEstimate, as `reciprocal_estimated` states.
pub fn to_reciprocal_estimated(op: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == reciprocal_estimated(op, precision, fpcr),
{
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        assert(1u64 << e >= 2 && 1u64 << f >= 2) by (bit_vector)
            requires
                1 <= e < 64,
                1 <= f < 64,
        ;
        lemma2_to64();
        lemma2_to64_rest();
        lemma_processed_nan_alone(op, precision, fpcr);
    }
    let (fptype, raises) = to_unpacked_type(op, precision, fpcr);
    let denormal = if raises {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign_mask = 1u64 << (bits - 1);
    let zero = op & sign_mask;
    let sign = zero != 0;
    let exp = (op >> f) & ((1u64 << e) - 1);
    let frac = op & ((1u64 << f) - 1);
    let ones = ((1u64 << e) - 1) << f;
    proof {
        assert(0u64 | ones == ones) by (bit_vector);
        assert(sign_mask == sign_bit(precision));
        assert(op & sign_mask == 0 || op & sign_mask == sign_mask) by (bit_vector)
            requires
                sign_mask == 1u64 << ((bits - 1) as u64),
                1 <= bits <= 64,
        ;
        assert(((op >> f) & (((1u64 << e) - 1) as u64)) <= (((1u64 << e) - 1) as u64)) by (bit_vector);
        assert(exponent_field(op, precision) <= low_ones(exponent_width(precision)));
        assert(1u64 << ((f - 2) as u64) >= 1) by (bit_vector)
            requires
                2 <= f < 64,
        ;
        lemma_u64_shl_is_mul(1, (f - 2) as u64);
        assert(exp == exponent_field(op, precision));
        assert(frac == fraction_field(op, precision));
    }
    let (result, raised) = if let Some(processed) = to_processed_nans(op, op, precision, fpcr) {
        processed
    } else if matches!(fptype, FloatingPointType::Infinity) {
        (zero, 0)
    } else if matches!(fptype, FloatingPointType::Zero) {
        ((op & sign_mask) | ones, DIVIDE_BY_ZERO)
    } else {
        let minimum = to_minimum(precision);
        let bias = (1 - minimum) as u64;
        proof {
            lemma_thresholds(op, precision);
            assert(bias as int == 1 - minimum_exponent(precision));
        }
        if exp == 0 && frac < (1u64 << (f - 2)) {
            let rmode = (fpcr >> ROUNDING_MODE_SHIFT) & 3;
            let to_infinity = rmode == 0 || (rmode == 1 && !sign) || (rmode == 2 && sign);
            (
                if to_infinity {
                    zero | ones
                } else {
                    zero | (((1u64 << e) - 2) << f) | ((1u64 << f) - 1)
                },
                OVERFLOW | INEXACT,
            )
        } else if (if matches!(precision, Precision::Half) {
            fpcr & FLUSH_HALF_TO_ZERO != 0
        } else {
            fpcr & FLUSH_TO_ZERO != 0
        }) && exp >= 2 * bias - 1 {
            (zero, UNDERFLOW)
        } else {
            (to_reciprocal_estimate_bits(op, precision), 0)
        }
    };
    (result, raised | denormal)
}

/// FPRecipEstimate's two bounds on a number's magnitude (neither a zero, an infinity nor a NaN), in its fields: below
/// `2^(F-2)` smallest denormals only a denormal whose fraction is below `2^(F-2)`; at or above `2^(2 * bias - 2 + F)`
/// exactly the exponents from `2 * bias - 1`.
proof fn lemma_thresholds(op: u64, precision: Precision)
    requires
        !(precision is BFloat16),
    ensures
        (scaled_magnitude(op, precision) < pow2((fraction_width(precision) - 2) as nat)) == (exponent_field(op, precision)
            == 0 && fraction_field(op, precision) < pow2((fraction_width(precision) - 2) as nat)),
        (scaled_magnitude(op, precision) >= pow2((2 * bias(precision) - 2 + fraction_width(precision)) as nat)) == (
        exponent_field(op, precision) >= 2 * bias(precision) - 1),
{
    lemma_widths(precision);
    lemma2_to64();
    let (exp, frac) = (exponent_field(op, precision), fraction_field(op, precision));
    let f = fraction_width(precision) as nat;
    let b = bias(precision);
    assert(b == 15 || b == 127 || b == 1023) by {
        vstd::arithmetic::power2::lemma2_to64_rest();
    }
    let top = (2 * b - 2 + f) as nat;
    assert(frac < pow2(f)) by {
        let fu = f as u64;
        assert(op & (((1u64 << fu) - 1) as u64) < 1u64 << fu) by (bit_vector)
            requires
                fu < 64,
        ;
        vstd::arithmetic::power2::lemma2_to64_rest();
        lemma_u64_shl_is_mul(1, fu);
    }
    lemma_pow2_strictly_increases((f - 2) as nat, f);
    lemma_pow2_strictly_increases(f, top);
    if exp != 0 {
        let s = scaled_magnitude(op, precision);
        let p = pow2((exp - 1) as nat);
        lemma_pow2_pos((exp - 1) as nat);
        assert(s == (frac + pow2(f)) * p);
        assert(s >= pow2(f)) by (nonlinear_arith)
            requires
                s == (frac + pow2(f)) * p,
                p >= 1,
        ;
        if exp >= 2 * b - 1 {
            lemma_pow2_adds(f, (exp - 1) as nat);
            if exp - 1 > 2 * b - 2 {
                lemma_pow2_strictly_increases(top, f + (exp - 1) as nat);
            }
            assert(s >= pow2(f) * p) by (nonlinear_arith)
                requires
                    s == (frac + pow2(f)) * p,
                    p >= 1,
            ;
        } else {
            lemma_pow2_adds(f + 1, (exp - 1) as nat);
            lemma_pow2_adds(f, 1);
            if f + 1 + (exp - 1) < top {
                lemma_pow2_strictly_increases(f + 1 + (exp - 1) as nat, top);
            }
            assert(s < pow2(f + 1) * p) by (nonlinear_arith)
                requires
                    s == (frac + pow2(f)) * p,
                    frac < pow2(f),
                    pow2(f + 1) == pow2(f) * 2,
                    p >= 1,
            ;
        }
    }
}

/// FPRSqrtEstimate's estimate, as `reciprocal_square_root_bits` states.
fn to_reciprocal_square_root_bits(op: u64, precision: Precision) -> (bits: u64)
    requires
        !(precision is BFloat16),
        exponent_field(op, precision) < low_ones(exponent_width(precision)),
        exponent_field(op, precision) != 0 || fraction_field(op, precision) != 0,
    ensures
        bits == reciprocal_square_root_bits(op, precision),
{
    let (_, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
        lemma2_to64_rest();
        assert(1u64 << e >= 2 && 1u64 << f >= 2) by (bit_vector)
            requires
                1 <= e < 64,
                1 <= f < 64,
        ;
    }
    let exp = (op >> f) & ((1u64 << e) - 1);
    proof {
        assert(exp == exponent_field(op, precision));
    }
    let minimum = to_minimum(precision);
    let bias = (1 - minimum) as u64;
    let (fraction, _) = to_double_fraction(op, precision);
    proof {
        assert(pow2(52) == 0x10_0000_0000_0000 && pow2(44) == 0x1000_0000_0000 && pow2(45) == 0x2000_0000_0000);
        assert(exp <= (((1u64 << e) - 1) as u64)) by (bit_vector)
            requires
                exp == (op >> f) & (((1u64 << e) - 1) as u64),
                1 <= e < 64,
        ;
        lemma_u64_shl_is_mul(1, e);
        assert(exp <= 0x7FF) by (bit_vector)
            requires
                exp == (op >> f) & (((1u64 << e) - 1) as u64),
                e <= 11,
        ;
    }
    // A denormal's places, shifted out to normalize it, and its exponent's parity, as an even exponent's.
    let (fraction, places, even) = if exp != 0 {
        proof {
            assert((exp & 1 == 0) == (exp % 2 == 0)) by (bit_vector);
        }
        (fraction, 0u64, exp & 1 == 0)
    } else {
        let log = to_floor_log2(fraction as u128) as u64;
        proof {
            if log >= 52 {
                lemma_pow2_strictly_increases(52, log as nat);
            }
        }
        let places = 51 - log;
        proof {
            lemma_pow2_adds(log as nat + 1, places as nat + 1);
            lemma_pow2_strictly_increases(53, 64);
            lemma_u64_shl_is_mul(1, (places + 1) as u64);
            lemma_pow2_pos(places as nat + 1);
            vstd::arithmetic::mul::lemma_mul_strict_inequality(
                fraction as int,
                pow2(log as nat + 1) as int,
                pow2(places as nat + 1) as int,
            );
            assert(log as nat + 1 + (places as nat + 1) == 53);
        }
        proof {
            assert((places & 1 == 0) == (places % 2 == 0)) by (bit_vector);
        }
        (fraction * (1u64 << (places + 1)) % 0x10_0000_0000_0000, places, places & 1 == 0)
    };
    // The planted bug takes the exponent's parity the other way round.
    let scaled = if even != crate::planted::is(3036) {
        256 + fraction / 0x1000_0000_0000
    } else {
        128 + fraction / 0x2000_0000_0000
    };
    let estimate = to_reciprocal_square_root_estimate(scaled);
    let result_exp = (3 * bias - 1 + places - exp) / 2;
    proof {
        assert(bias as int == 1 - minimum_exponent(precision));
    }
    (result_exp << f) | ((estimate % 256) << (f - 8))
}

/// FPRSqrtEstimate, as `reciprocal_square_root_estimated` states.
pub fn to_reciprocal_square_root_estimated(op: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == reciprocal_square_root_estimated(op, precision, fpcr),
{
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        assert(1u64 << e >= 2 && 1u64 << f >= 2) by (bit_vector)
            requires
                1 <= e < 64,
                1 <= f < 64,
        ;
        lemma2_to64();
        lemma2_to64_rest();
        lemma_processed_nan_alone(op, precision, fpcr);
    }
    let (fptype, raises) = to_unpacked_type(op, precision, fpcr);
    let denormal = if raises {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign_mask = 1u64 << (bits - 1);
    let sign = op & sign_mask != 0;
    let ones = ((1u64 << e) - 1) << f;
    proof {
        assert(0u64 | ones == ones) by (bit_vector);
        assert(sign_mask == sign_bit(precision));
        assert(op & sign_mask == 0 || op & sign_mask == sign_mask) by (bit_vector)
            requires
                sign_mask == 1u64 << ((bits - 1) as u64),
                1 <= bits <= 64,
        ;
        assert(((op >> f) & (((1u64 << e) - 1) as u64)) <= (((1u64 << e) - 1) as u64)) by (bit_vector);
        assert(exponent_field(op, precision) <= low_ones(exponent_width(precision)));
    }
    let (result, raised) = if let Some(processed) = to_processed_nans(op, op, precision, fpcr) {
        processed
    } else if matches!(fptype, FloatingPointType::Zero) {
        ((op & sign_mask) | ones, DIVIDE_BY_ZERO)
    } else if sign {
        (ones | (1u64 << (f - 1)), INVALID_OPERATION)
    } else if matches!(fptype, FloatingPointType::Infinity) {
        (0, 0)
    } else {
        (to_reciprocal_square_root_bits(op, precision), 0)
    };
    (result, raised | denormal)
}

/// FPRecpX, as `reciprocal_exponent` states.
pub fn to_reciprocal_exponent(op: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == reciprocal_exponent(op, precision, fpcr),
{
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        assert(1u64 << e >= 2 && 1u64 << f >= 2) by (bit_vector)
            requires
                1 <= e < 64,
                1 <= f < 64,
        ;
        lemma2_to64();
        lemma_processed_nan_alone(op, precision, fpcr);
    }
    let (_, raises) = to_unpacked_type(op, precision, fpcr);
    let denormal = if raises {
        INPUT_DENORMAL
    } else {
        0
    };
    let ones = (1u64 << e) - 1;
    let exp = (op >> f) & ones;
    proof {
        assert(exp == exponent_field(op, precision));
        assert(exp <= ones) by (bit_vector)
            requires
                exp == (op >> f) & ones,
        ;
    }
    let (result, raised) = if let Some(processed) = to_processed_nans(op, op, precision, fpcr) {
        processed
    } else {
        let inverted = if exp == 0 {
            ones - 1
        } else {
            ones - exp
        };
        ((op & (1u64 << (bits - 1))) | (inverted << f), 0)
    };
    (result, raised | denormal)
}

} // verus!

#[cfg(test)]
#[path = "estimate_tests.rs"]
mod tests;
