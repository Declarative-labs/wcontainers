//! [FPRound](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5)
//! of a quotient, as [FPDiv](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPDiv.3)
//! takes it with FPCR.AH clear: Arm divides the two real values and rounds the real result once. The value here is
//! `num / den * 2^exp` of two whole numbers; NormalizeReal's exponent is `floor(log2(num / den))` and RoundDown is taken
//! of the real value. A quotient taken to at least F+2 bits above the last place kept, with one sticky bit for a nonzero
//! remainder, rounds the same way, so the division needs no more than 128 bits.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::div_mod::{
    lemma_breakdown, lemma_div_by_self, lemma_div_denominator, lemma_div_is_ordered,
    lemma_div_is_ordered_by_denominator, lemma_div_multiples_vanish, lemma_fundamental_div_mod,
    lemma_fundamental_div_mod_converse, lemma_mod_pos_bound, lemma_truncate_middle,
};
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::floating_point::OVERFLOW;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{
    default_nan, infinity, lemma_floor_log2_bounds, processed_nans,
};
use crate::floating_point::arithmetic::{to_mantissa, to_processed_nans};
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{
    floor_log2, minimum_exponent, overflows_to_infinity, rounded, rounding_mode, rounds_up,
    scaled_down,
};
use crate::floating_point::rounded::{to_floor_log2, to_rounded};
use crate::floating_point::unrounded::{FloatingPointType, to_unpacked_type, to_widths};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_width, flushes_inputs, fraction_width, lemma_widths, low_ones, raises_input_denormal,
    scaled_magnitude, sign_bit, unpacked_type,
};
use crate::floating_point::{
    DIVIDE_BY_ZERO, INEXACT, INPUT_DENORMAL, INVALID_OPERATION, Precision, UNDERFLOW,
};

verus! {

/// The numerator and denominator of `num / den * 2^t` as whole numbers: `num * 2^t` over `den`, or `num` over
/// `den * 2^-t`.
pub open spec fn scaled_fraction(num: nat, den: nat, t: int) -> (nat, nat) {
    if t >= 0 {
        (num * pow2(t as nat), den)
    } else {
        (num, den * pow2((-t) as nat))
    }
}

/// `RoundDown(num / den * 2^t)`, how the part it drops compares with one half (-1 below, 0 equal, 1 above), and whether
/// that part is nonzero.
pub open spec fn scaled_down_ratio(num: nat, den: nat, t: int) -> (nat, int, bool) {
    let (n, d) = scaled_fraction(num, den, t);
    let dropped = n % d;
    (
        n / d,
        if 2 * dropped < d {
            -1
        } else if 2 * dropped == d {
            0
        } else {
            1
        },
        dropped != 0,
    )
}

/// NormalizeReal's exponent of `num / den`, `floor(log2(num / den))`: the place of the highest bit of
/// `RoundDown(num / den * 2^j)` less j, for j one more than den's highest place, which leaves that value at least one.
pub open spec fn ratio_floor_log2(num: nat, den: nat) -> int {
    let j = floor_log2(den) + 1;
    floor_log2(scaled_down_ratio(num, den, j as int).0) - j
}

/// FPRound of the nonzero value `(-1)^sign * num / den * 2^exp`, its bits and the FPSR flags it raises: as `rounded`
/// states for a whole number, with NormalizeReal's exponent of the quotient and its mantissa rounded down from the real
/// value.
pub open spec fn rounded_ratio(sign: bool, num: nat, den: nat, exp: int, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (e, f) = (exponent_width(precision), fraction_width(precision));
    let minimum = minimum_exponent(precision);
    let exponent = ratio_floor_log2(num, den) + exp;
    let sign_bits = if sign {
        sign_bit(precision)
    } else {
        0
    };
    if flushes_inputs(precision, fpcr) && exponent < minimum {
        (sign_bits, UNDERFLOW)
    } else {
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
        let (mantissa, half, inexact) = scaled_down_ratio(num, den, exp + f - scale);
        let up = rounds_up(rounding_mode(fpcr), sign, mantissa % 2 == 1, half, inexact);
        let incremented = if up {
            mantissa + 1
        } else {
            mantissa
        };
        let normalized: int = if up && incremented == pow2(f as nat) {
            1
        } else {
            biased
        };
        let final_biased = if up && incremented == pow2((f + 1) as nat) {
            normalized + 1
        } else {
            normalized
        };
        let underflow = if biased == 0 && inexact {
            UNDERFLOW
        } else {
            0
        };
        if final_biased >= low_ones(e) {
            (
                if overflows_to_infinity(rounding_mode(fpcr), sign) {
                    sign_bits | (low_ones(e) << f)
                } else {
                    sign_bits | (((low_ones(e) - 1) as u64) << f) | low_ones(f)
                },
                underflow | OVERFLOW | INEXACT,
            )
        } else {
            (
                sign_bits | ((final_biased as u64) << f) | ((incremented as u64) & low_ones(f)),
                underflow | if inexact {
                    INEXACT
                } else {
                    0
                },
            )
        }
    }
}

/// [FPDiv](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPDiv.3):
/// its bits and the FPSR flags it raises. Each operand's FPUnpack may raise Input Denormal; then a NaN as FPProcessNaNs
/// gives it, the default NaN and Invalid Operation for an infinity over an infinity or a zero over a zero, an infinity
/// for an infinite dividend or a zero divisor, raising Divide by Zero where the dividend is finite, a zero for a zero
/// dividend or an infinite divisor, or the real quotient of the two values rounded once, each with the sign of the two
/// signs' exclusive or.
pub open spec fn divided(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let denormal = if raises_input_denormal(op1, precision, fpcr) || raises_input_denormal(op2, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign = (op1 & sign_bit(precision) != 0) != (op2 & sign_bit(precision) != 0);
    let (result, raised) = match processed_nans(op1, op2, precision, fpcr) {
        Some(processed) => processed,
        None => if (type1 is Infinity && type2 is Infinity) || (type1 is Zero && type2 is Zero) {
            (default_nan(precision), INVALID_OPERATION)
        } else if type1 is Infinity || type2 is Zero {
            (
                infinity(sign, precision),
                if type1 is Infinity {
                    0
                } else {
                    DIVIDE_BY_ZERO
                },
            )
        } else if type1 is Zero || type2 is Infinity {
            (
                if sign {
                    sign_bit(precision)
                } else {
                    0
                },
                0,
            )
        } else {
            rounded_ratio(sign, scaled_magnitude(op1, precision), scaled_magnitude(op2, precision), 0, precision, fpcr)
        },
    };
    (result, raised | denormal)
}

/// A mantissa below `2^(F+1)` with its highest place at `log`, shifted up by `2F + 4 - log`, lies between `2^(2F+4)`
/// and `2^110`.
proof fn lemma_shifted_dividend(m: nat, log: nat, shift: nat, f: nat)
    requires
        pow2(log) <= m < pow2(log + 1),
        log + shift == 2 * f + 4,
        f <= 52,
    ensures
        pow2(2 * f + 4) <= m * pow2(shift) < pow2(110),
{
    lemma_pow2_adds(log, shift);
    lemma_pow2_adds(log + 1, shift);
    lemma_pow2_pos(shift);
    assert(m * pow2(shift) < pow2(log + 1) * pow2(shift)) by (nonlinear_arith)
        requires
            m < pow2(log + 1),
            pow2(shift) > 0,
    ;
    assert(m * pow2(shift) >= pow2(log) * pow2(shift)) by (nonlinear_arith)
        requires
            m >= pow2(log),
            pow2(shift) > 0,
    ;
    if 2 * f + 5 < 110 {
        lemma_pow2_strictly_increases(2 * f + 5, 110);
    }
}

/// A dividend of at least `2^(2F+4)` over a divisor below `2^(F+1)` gives a quotient of at least `2^(F+2)`, and at most
/// the dividend.
proof fn lemma_quotient_bounds(dividend: nat, divisor: nat, f: nat)
    requires
        pow2(2 * f + 4) <= dividend,
        1 <= divisor < pow2(f + 1),
    ensures
        pow2(f + 2) <= dividend / divisor <= dividend,
{
    lemma_pow2_adds(f + 1, f + 3);
    lemma_pow2_pos(f + 1);
    lemma_pow2_pos(f + 3);
    lemma_div_is_ordered_by_denominator(dividend as int, divisor as int, pow2(f + 1) as int);
    lemma_div_is_ordered(pow2(2 * f + 4) as int, dividend as int, pow2(f + 1) as int);
    assert(pow2(f + 1) * pow2(f + 3) == pow2(2 * f + 4));
    lemma_div_multiples_vanish(pow2(f + 3) as int, pow2(f + 1) as int);
    lemma_pow2_strictly_increases(f + 2, f + 3);
    lemma_div_is_ordered_by_denominator(dividend as int, 1, divisor as int);
}

/// FPRound of the quotient of the nonzero values `m1 * 2^k1` and `m2 * 2^k2`, as `rounded_ratio` states: m1 shifted up
/// so that its quotient by m2 has at least F+3 bits, which with one sticky bit for a nonzero remainder rounds as the real
/// quotient.
pub fn to_rounded_quotient(sign: bool, m1: u64, k1: u64, m2: u64, k2: u64, precision: Precision, fpcr: u64) -> (result: (
    u64,
    u64,
))
    requires
        !(precision is BFloat16),
        1 <= m1 < pow2(fraction_width(precision) as nat + 1),
        1 <= m2 < pow2(fraction_width(precision) as nat + 1),
        k1 < 2048,
        k2 < 2048,
    ensures
        result == rounded_ratio(sign, m1 as nat * pow2(k1 as nat), m2 as nat * pow2(k2 as nat), 0, precision, fpcr),
{
    let (_, f, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
    }
    let log1 = to_floor_log2(m1 as u128);
    proof {
        // m1 lies below 2^(F+1), so its highest place is at most F.
        if log1 as nat > f as nat {
            lemma_pow2_strictly_increases(f as nat + 1, log1 as nat);
        }
    }
    let shift = (2 * f + 4) as u32 - log1;
    proof {
        lemma_shifted_dividend(m1 as nat, log1 as nat, shift as nat, f as nat);
        lemma_pow2_strictly_increases(110, 128);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        vstd::bits::lemma_u128_shl_is_mul(m1 as u128, shift as u128);
    }
    let dividend = (m1 as u128) << shift;
    let divisor = m2 as u128;
    let quotient = dividend / divisor;
    let remainder = dividend % divisor;
    let sticky: u128 = if remainder == 0 {
        0
    } else {
        1
    };
    proof {
        lemma_quotient_bounds(dividend as nat, divisor as nat, f as nat);
        lemma_pow2_pos(2 * f as nat + 4);
        lemma_pow2_pos(f as nat + 2);
        assert(dividend > 0 && quotient > 0);
        lemma_pow2_adds(110, 1);
        lemma_pow2_strictly_increases(111, 128);
        // FPRound of m1 * 2^k1 / (m2 * 2^k2) is FPRound of m1 / m2 at 2^(k1 - k2), of m1 * 2^shift / m2 at
        // 2^(k1 - k2 - shift), and of the sticky whole number one place lower.
        lemma_rounded_ratio_scales(sign, m1 as nat, m2 as nat, k1 as nat, k2 as nat, 0, precision, fpcr);
        assert(m2 as nat * pow2(0) == m2 as nat);
        lemma_rounded_ratio_scales(sign, m1 as nat, m2 as nat, shift as nat, 0, k1 as int - k2 as int - shift as int, precision, fpcr);
        lemma_rounded_ratio_sticky(sign, dividend as nat, m2 as nat, k1 as int - k2 as int - shift as int, precision, fpcr);
    }
    to_rounded(sign, 2 * quotient + sticky, k1 as i64 - k2 as i64 - shift as i64 - 1, precision, fpcr)
}

/// FPDiv, as `divided` states.
pub fn to_divided(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == divided(op1, op2, precision, fpcr),
{
    let (type1, denormal1) = to_unpacked_type(op1, precision, fpcr);
    let (type2, denormal2) = to_unpacked_type(op2, precision, fpcr);
    let denormal = if denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    };
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        assert(1u64 << e >= 1) by (bit_vector)
            requires
                e < 64,
        ;
    }
    let sign_mask = 1u64 << (bits - 1);
    let sign = (op1 & sign_mask != 0) != (op2 & sign_mask != 0);
    let (result, raised) = if let Some(processed) = to_processed_nans(op1, op2, precision, fpcr) {
        processed
    } else {
        let infinite1 = matches!(type1, FloatingPointType::Infinity);
        let infinite2 = matches!(type2, FloatingPointType::Infinity);
        let zero1 = matches!(type1, FloatingPointType::Zero);
        let zero2 = matches!(type2, FloatingPointType::Zero);
        let sign_bits = if sign {
            sign_mask
        } else {
            0
        };
        if (infinite1 && infinite2) || (zero1 && zero2) {
            ((((1u64 << e) - 1) << f) | (1u64 << (f - 1)), INVALID_OPERATION)
        } else if infinite1 || zero2 {
            // The planted bug raises Invalid Operation for a division by zero.
            (
                sign_bits | (((1u64 << e) - 1) << f),
                if infinite1 {
                    0
                } else if crate::planted::is(64) {
                    INVALID_OPERATION
                } else {
                    DIVIDE_BY_ZERO
                },
            )
        } else if zero1 || infinite2 {
            // The planted bug gives a zero quotient the dividend's sign.
            (
                if crate::planted::is(487) {
                    op1 & sign_mask
                } else {
                    sign_bits
                },
                0,
            )
        } else {
            let (m1, k1) = to_mantissa(op1, precision, Ghost(fpcr));
            let (m2, k2) = to_mantissa(op2, precision, Ghost(fpcr));
            let (quotient, flags) = to_rounded_quotient(sign, m1, k1, m2, k2, precision, fpcr);
            // The planted bugs raise Underflow for an exact quotient below the normal range, or never raise Inexact.
            if crate::planted::is(84) && (quotient & !sign_mask) >> f == 0 && flags & INEXACT == 0 {
                (quotient, flags | UNDERFLOW)
            } else if crate::planted::is(313) {
                (quotient, flags & !INEXACT)
            } else {
                (quotient, flags)
            }
        }
    };
    (result, raised | denormal)
}

/// A common power of two leaves a quotient as it is and scales its remainder.
pub proof fn lemma_common_power(n: nat, d: nat, g: nat)
    requires
        d > 0,
    ensures
        (n * pow2(g)) / (d * pow2(g)) == n / d,
        (n * pow2(g)) % (d * pow2(g)) == (n % d) * pow2(g),
{
    lemma_pow2_pos(g);
    let p = pow2(g) as int;
    assert(n * p == p * n) by (nonlinear_arith);
    assert(d * p == p * d) by (nonlinear_arith);
    assert(d * p > 0) by (nonlinear_arith)
        requires
            d > 0,
            p > 0,
    ;
    lemma_div_denominator((n * p) as int, p, d as int);
    lemma_div_multiples_vanish(n as int, p);
    assert((p * n) / p == n);
    assert((n * p) / (p * d) == n / d);
    lemma_truncate_middle(n as int, p, d as int);
    assert((n % d) * p == p * (n % d)) by (nonlinear_arith);
}

/// Scaling by a common power of two keeps the comparison of twice a remainder with its divisor, and whether it is zero.
proof fn lemma_half_scales(r: nat, d: nat, g: nat)
    ensures
        (2 * (r * pow2(g)) < d * pow2(g)) == (2 * r < d),
        (2 * (r * pow2(g)) == d * pow2(g)) == (2 * r == d),
        (r * pow2(g) != 0) == (r != 0),
{
    lemma_pow2_pos(g);
    let p = pow2(g) as int;
    assert((2 * (r * p) < d * p) == (2 * r < d)) by (nonlinear_arith)
        requires
            p > 0,
    ;
    assert((2 * (r * p) == d * p) == (2 * r == d)) by (nonlinear_arith)
        requires
            p > 0,
    ;
    assert((r * p != 0) == (r != 0)) by (nonlinear_arith)
        requires
            p > 0,
    ;
}

/// The fractions of `num * 2^c / (den * 2^d) * 2^t` and of `num / den * 2^(t + c - d)` are one: the first's numerator
/// and denominator are the second's times a common power of two, `2^g`.
pub proof fn lemma_scaled_fraction_scales(num: nat, den: nat, c: nat, d: nat, t: int) -> (g: nat)
    requires
        den > 0,
    ensures
        scaled_fraction(num * pow2(c), den * pow2(d), t).0 == scaled_fraction(num, den, t + c - d).0 * pow2(g),
        scaled_fraction(num * pow2(c), den * pow2(d), t).1 == scaled_fraction(num, den, t + c - d).1 * pow2(g),
        scaled_fraction(num, den, t + c - d).1 > 0,
{
    let s = t + c - d;
    let (n1, d1) = scaled_fraction(num * pow2(c), den * pow2(d), t);
    let (n2, d2) = scaled_fraction(num, den, s);
    // Both fractions are one with a common power: 2^g over the other's.
    let up1: nat = if t >= 0 {
        t as nat
    } else {
        0
    };
    let down1: nat = if t >= 0 {
        0
    } else {
        (-t) as nat
    };
    let up2: nat = if s >= 0 {
        s as nat
    } else {
        0
    };
    let down2: nat = if s >= 0 {
        0
    } else {
        (-s) as nat
    };
    assert(c + up1 >= up2);
    let g: nat = (c + up1 - up2) as nat;
    assert(d + down1 == down2 + g);
    lemma_pow2_adds(c, up1);
    lemma_pow2_adds(d, down1);
    lemma_pow2_adds(up2, g);
    lemma_pow2_adds(down2, g);
    lemma2_to64();
    assert(n1 == num * pow2(c + up1)) by {
        if t >= 0 {
            assert(num * pow2(c) * pow2(up1) == num * (pow2(c) * pow2(up1))) by (nonlinear_arith);
        } else {
            assert(pow2(0) == 1);
        }
    }
    assert(d1 == den * pow2(d + down1)) by {
        if t >= 0 {
            assert(pow2(0) == 1);
        } else {
            assert(den * pow2(d) * pow2(down1) == den * (pow2(d) * pow2(down1))) by (nonlinear_arith);
        }
    }
    assert(n2 == num * pow2(up2)) by {
        if s < 0 {
            assert(pow2(0) == 1);
        }
    }
    assert(d2 == den * pow2(down2)) by {
        if s >= 0 {
            assert(pow2(0) == 1);
        }
    }
    assert(n1 == n2 * pow2(g)) by (nonlinear_arith)
        requires
            n1 == num * pow2(c + up1),
            n2 == num * pow2(up2),
            pow2(c + up1) == pow2(up2 + g),
            pow2(up2 + g) == pow2(up2) * pow2(g),
    ;
    assert(d1 == d2 * pow2(g)) by (nonlinear_arith)
        requires
            d1 == den * pow2(d + down1),
            d2 == den * pow2(down2),
            pow2(d + down1) == pow2(down2 + g),
            pow2(down2 + g) == pow2(down2) * pow2(g),
    ;
    lemma_pow2_pos(down2);
    assert(d2 > 0) by (nonlinear_arith)
        requires
            d2 == den * pow2(down2),
            den > 0,
            pow2(down2) > 0,
    ;
    g
}

/// The value `num * 2^c / (den * 2^d) * 2^t` is `num / den * 2^(t + c - d)`: its rounding down, side of one half and
/// inexactness are the same.
proof fn lemma_scaled_down_ratio_scales(num: nat, den: nat, c: nat, d: nat, t: int)
    requires
        den > 0,
    ensures
        scaled_down_ratio(num * pow2(c), den * pow2(d), t) == scaled_down_ratio(num, den, t + c - d),
{
    let g = lemma_scaled_fraction_scales(num, den, c, d, t);
    let (n2, d2) = scaled_fraction(num, den, t + c - d);
    lemma_common_power(n2, d2, g);
    lemma_half_scales(n2 % d2, d2, g);
}

/// Taking one more place doubles the rounded-down value, adding the place's bit.
proof fn lemma_scaled_down_ratio_doubles(num: nat, den: nat, t: int)
    requires
        den > 0,
    ensures
        scaled_down_ratio(num, den, t + 1).0 == 2 * scaled_down_ratio(num, den, t).0
            || scaled_down_ratio(num, den, t + 1).0 == 2 * scaled_down_ratio(num, den, t).0 + 1,
{
    lemma2_to64();
    let (n, d) = scaled_fraction(num, den, t);
    let (n2, d2) = scaled_fraction(num, den, t + 1);
    lemma_pow2_pos((-t) as nat);
    lemma_pow2_pos(t as nat);
    if t >= 0 {
        lemma_pow2_adds(t as nat, 1);
        assert(n2 == 2 * n) by (nonlinear_arith)
            requires
                n2 == num * pow2((t + 1) as nat),
                n == num * pow2(t as nat),
                pow2((t + 1) as nat) == pow2(t as nat) * pow2(1),
                pow2(1) == 2,
        ;
        assert(d > 0);
        lemma_fundamental_div_mod(n as int, d as int);
        lemma_mod_pos_bound(n as int, d as int);
        let (q, r) = (n / d, n % d);
        if 2 * r >= d {
            assert(n2 == (2 * q + 1) * d + (2 * r - d)) by (nonlinear_arith)
                requires
                    n2 == 2 * n,
                    n == d * q + r,
            ;
            lemma_fundamental_div_mod_converse(n2 as int, d as int, (2 * q + 1) as int, (2 * r - d) as int);
        } else {
            assert(n2 == (2 * q) * d + 2 * r) by (nonlinear_arith)
                requires
                    n2 == 2 * n,
                    n == d * q + r,
            ;
            lemma_fundamental_div_mod_converse(n2 as int, d as int, (2 * q) as int, (2 * r) as int);
        }
    } else {
        // The divisor halves: den * 2^(s - 1) against den * 2^s.
        let s = (-t) as nat;
        lemma_pow2_adds((s - 1) as nat, 1);
        assert(n2 == n && d2 == den * pow2((s - 1) as nat)) by {
            if t + 1 == 0 {
                assert(pow2(0) == 1);
                assert(num * 1 == num && den * 1 == den);
            }
        }
        assert(d == 2 * d2) by (nonlinear_arith)
            requires
                d == den * pow2(s),
                d2 == den * pow2((s - 1) as nat),
                pow2(s) == pow2((s - 1) as nat) * pow2(1),
                pow2(1) == 2,
        ;
        lemma_pow2_pos((s - 1) as nat);
        assert(d2 > 0) by (nonlinear_arith)
            requires
                d2 == den * pow2((s - 1) as nat),
                den > 0,
                pow2((s - 1) as nat) > 0,
        ;
        lemma_fundamental_div_mod(n as int, d as int);
        lemma_mod_pos_bound(n as int, d as int);
        let (q, r) = (n / d, n % d);
        if r >= d2 {
            assert(n == (2 * q + 1) * d2 + (r - d2)) by (nonlinear_arith)
                requires
                    n == d * q + r,
                    d == 2 * d2,
            ;
            lemma_fundamental_div_mod_converse(n as int, d2 as int, (2 * q + 1) as int, (r - d2) as int);
        } else {
            assert(n == (2 * q) * d2 + r) by (nonlinear_arith)
                requires
                    n == d * q + r,
                    d == 2 * d2,
            ;
            lemma_fundamental_div_mod_converse(n as int, d2 as int, (2 * q) as int, r as int);
        }
    }
}

/// `floor_log2` of `2a` or `2a + 1` is one more than a's.
proof fn lemma_floor_log2_doubled(a: nat, b: nat)
    requires
        a >= 1,
        b <= 1,
    ensures
        floor_log2(2 * a + b) == floor_log2(a) + 1,
{
    assert((2 * a + b) / 2 == a);
}

/// The highest place of `RoundDown(num / den * 2^t)` less t is the same at every t where that value is at least one.
proof fn lemma_floor_log2_steady(num: nat, den: nat, t1: int, t2: int)
    requires
        den > 0,
        t1 <= t2,
        scaled_down_ratio(num, den, t1).0 >= 1,
    ensures
        scaled_down_ratio(num, den, t2).0 >= 1,
        floor_log2(scaled_down_ratio(num, den, t2).0) - t2 == floor_log2(scaled_down_ratio(num, den, t1).0) - t1,
    decreases t2 - t1,
{
    if t1 < t2 {
        lemma_floor_log2_steady(num, den, t1, t2 - 1);
        lemma_scaled_down_ratio_doubles(num, den, t2 - 1);
        let a = scaled_down_ratio(num, den, t2 - 1).0;
        let b: nat = (scaled_down_ratio(num, den, t2).0 - 2 * a) as nat;
        lemma_floor_log2_doubled(a, b);
    }
}

/// NormalizeReal's exponent of `num / den` is the highest place of `RoundDown(num / den * 2^t)` less t, at any t where
/// that value is at least one.
proof fn lemma_ratio_floor_log2_at(num: nat, den: nat, t: int)
    requires
        num > 0,
        den > 0,
        scaled_down_ratio(num, den, t).0 >= 1,
    ensures
        ratio_floor_log2(num, den) == floor_log2(scaled_down_ratio(num, den, t).0) - t,
{
    let j = floor_log2(den) + 1;
    // num * 2^j is at least 2^j, above den.
    lemma_floor_log2_bounds(den);
    lemma_pow2_pos(j);
    assert(num * pow2(j) >= pow2(j)) by (nonlinear_arith)
        requires
            num >= 1,
            pow2(j) > 0,
    ;
    lemma_div_is_ordered(den as int, (num * pow2(j)) as int, den as int);
    lemma_div_by_self(den as int);
    if t <= j {
        lemma_floor_log2_steady(num, den, t, j as int);
    } else {
        lemma_floor_log2_steady(num, den, j as int, t);
    }
}

/// NormalizeReal's exponent of `num * 2^c / (den * 2^d)` is c - d more than that of `num / den`.
proof fn lemma_ratio_floor_log2_scales(num: nat, den: nat, c: nat, d: nat)
    requires
        num > 0,
        den > 0,
    ensures
        ratio_floor_log2(num * pow2(c), den * pow2(d)) == ratio_floor_log2(num, den) + c - d,
{
    lemma_pow2_pos(c);
    lemma_pow2_pos(d);
    let (num2, den2) = (num * pow2(c), den * pow2(d));
    assert(num2 > 0 && den2 > 0) by (nonlinear_arith)
        requires
            num > 0,
            den > 0,
            pow2(c) > 0,
            pow2(d) > 0,
            num2 == num * pow2(c),
            den2 == den * pow2(d),
    ;
    let j = floor_log2(den2) + 1;
    // The value at j is at least one: num2 * 2^j is at least 2^j, above den2.
    lemma_floor_log2_bounds(den2);
    lemma_pow2_pos(j);
    assert(num2 * pow2(j) >= pow2(j)) by (nonlinear_arith)
        requires
            num2 >= 1,
            pow2(j) > 0,
    ;
    lemma_div_is_ordered(den2 as int, (num2 * pow2(j)) as int, den2 as int);
    lemma_div_by_self(den2 as int);
    assert(scaled_down_ratio(num2, den2, j as int).0 >= 1) by {
        lemma_pow2_pos(0);
        lemma2_to64();
    }
    lemma_ratio_floor_log2_at(num2, den2, j as int);
    lemma_scaled_down_ratio_scales(num, den, c, d, j as int);
    lemma_ratio_floor_log2_at(num, den, j + c - d);
}

/// FPRound of `num * 2^c / (den * 2^d) * 2^exp` is FPRound of `num / den * 2^(exp + c - d)`.
pub proof fn lemma_rounded_ratio_scales(
    sign: bool,
    num: nat,
    den: nat,
    c: nat,
    d: nat,
    exp: int,
    precision: Precision,
    fpcr: u64,
)
    requires
        num > 0,
        den > 0,
    ensures
        rounded_ratio(sign, num * pow2(c), den * pow2(d), exp, precision, fpcr) == rounded_ratio(
            sign,
            num,
            den,
            exp + c - d,
            precision,
            fpcr,
        ),
{
    lemma_ratio_floor_log2_scales(num, den, c, d);
    let exponent = ratio_floor_log2(num, den) + exp + c - d;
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
    lemma_scaled_down_ratio_scales(num, den, c, d, exp + fraction_width(precision) - scale);
}

/// A quotient of at least F+2 bits with one sticky bit for its remainder rounds as the real quotient: FPRound of
/// `num / den * 2^exp` is FPRound of the whole number `2 * RoundDown(num / den) + (1 where the remainder is nonzero)`
/// times `2^(exp - 1)`.
pub proof fn lemma_rounded_ratio_sticky(sign: bool, num: nat, den: nat, exp: int, precision: Precision, fpcr: u64)
    requires
        num > 0,
        den > 0,
        num / den >= pow2(fraction_width(precision) as nat + 2),
    ensures
        rounded_ratio(sign, num, den, exp, precision, fpcr) == rounded(
            sign,
            2 * (num / den) + if num % den == 0 {
                0nat
            } else {
                1nat
            },
            exp - 1,
            precision,
            fpcr,
        ),
{
    lemma2_to64();
    let f = fraction_width(precision) as nat;
    let q = num / den;
    let r = num % den;
    let s: nat = if r == 0 {
        0
    } else {
        1
    };
    let w = 2 * q + s;
    lemma_fundamental_div_mod(num as int, den as int);
    lemma_mod_pos_bound(num as int, den as int);
    lemma_pow2_pos(f + 2);
    // NormalizeReal's exponent: floor_log2(q), one less than w's.
    assert(pow2(0) == 1);
    assert(num * pow2(0) == num);
    assert(scaled_fraction(num, den, 0) == (num, den));
    assert(scaled_down_ratio(num, den, 0) == (q, if 2 * r < den {
        -1int
    } else if 2 * r == den {
        0int
    } else {
        1int
    }, r != 0));
    lemma_ratio_floor_log2_at(num, den, 0);
    lemma_floor_log2_doubled(q, s);
    // The exponent is at least F + 2 + exp, so at least two of q's bits fall below the last place.
    lemma_floor_log2_bounds(q);
    assert(floor_log2(q) >= f + 2) by {
        if floor_log2(q) + 1 < f + 2 {
            lemma_pow2_strictly_increases(floor_log2(q) + 1, f + 2);
        }
    }
    assert(ratio_floor_log2(num, den) + exp == floor_log2(w) + (exp - 1));
    let exponent = floor_log2(q) + exp;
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
    let t = exp + f - scale;
    assert(t <= -2);
    let j = (-t) as nat;
    assert(j >= 2);
    // The real value's rounding down at 2^-j: q's, with the remainder below its last place.
    lemma_pow2_pos(j);
    lemma_pow2_adds(j, 1);
    lemma_pow2_adds((j - 1) as nat, 1);
    let p = pow2(j);
    let h = pow2((j - 1) as nat);
    assert(p == 2 * h);
    assert(den * p > 0) by (nonlinear_arith)
        requires
            den > 0,
            p > 0,
    ;
    lemma_div_denominator(num as int, den as int, p as int);
    lemma_breakdown(num as int, den as int, p as int);
    lemma_fundamental_div_mod(q as int, p as int);
    lemma_mod_pos_bound(q as int, p as int);
    let a = q % p;
    assert(scaled_fraction(num, den, t) == (num, den * p));
    assert(num / (den * p) == q / p);
    assert(num % (den * p) == den * a + r);
    // The sticky whole number's rounding down at 2^-(j+1): the same quotient, and twice a with the sticky bit.
    assert(w == (q / p) * (2 * p) + (2 * a + s)) by (nonlinear_arith)
        requires
            w == 2 * q + s,
            q == p * (q / p) + a,
    ;
    assert(2 * a + s < 2 * p) by (nonlinear_arith)
        requires
            a < p,
            s <= 1,
    ;
    lemma_fundamental_div_mod_converse(w as int, (2 * p) as int, (q / p) as int, (2 * a + s) as int);
    assert(pow2(j + 1) == 2 * p);
    assert(scaled_down(w, t - 1) == ((q / p) as nat, if 2 * (2 * a + s) < 2 * p {
        -1int
    } else if 2 * (2 * a + s) == 2 * p {
        0int
    } else {
        1int
    }, 2 * a + s != 0));
    // Both sides of one half agree: a against h decides, and where a is h the remainder or the sticky bit does.
    let dh = den * h;
    assert(den * p == 2 * dh) by (nonlinear_arith)
        requires
            p == 2 * h,
            dh == den * h,
    ;
    if a < h {
        assert(den * a + den <= dh) by (nonlinear_arith)
            requires
                a + 1 <= h,
                dh == den * h,
        ;
        assert(2 * (den * a + r) < den * p);
        assert(2 * (2 * a + s) < 2 * p);
    } else if a > h {
        assert(den * a >= dh + den) by (nonlinear_arith)
            requires
                a >= h + 1,
                dh == den * h,
        ;
        assert(2 * (den * a + r) > den * p);
        assert(2 * (2 * a + s) > 2 * p);
    } else {
        assert(den * a == dh);
    }
    assert((den * a + r != 0) == (2 * a + s != 0)) by (nonlinear_arith)
        requires
            den > 0,
            s == (if r == 0 { 0nat } else { 1nat }),
    ;
    assert(scaled_down_ratio(num, den, t) == scaled_down(w, t - 1));
}

} // verus!

#[cfg(test)]
#[path = "quotient_tests.rs"]
mod tests;
