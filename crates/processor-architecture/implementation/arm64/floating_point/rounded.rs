//! [FPRound](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5)
//! with FPCR.AH clear, of a nonzero value held exactly as a sign, a whole number and a power of two: NormalizeReal's
//! exponent, the flush to zero below the minimum exponent, the mantissa rounded down at the precision's last place with
//! the error compared with one half, each rounding mode's choice (FPCR's, or FPRounding_ODD, which FCVTXN's FPConvert
//! passes), and the overflow, underflow and inexact exceptions; and half precision's alternative format, which
//! FPConvert's FPRoundCV reads FPCR.AHP for.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_width, flushes_inputs, fraction_width, low_ones, sign_bit,
};
use crate::floating_point::{
    FLUSH_HALF_TO_ZERO, FLUSH_TO_ZERO, INEXACT, INVALID_OPERATION, OVERFLOW, Precision,
    ROUNDING_MODE_SHIFT, UNDERFLOW,
};

verus! {

/// `floor(log2(n))` of a nonzero whole number: the place of its highest set bit.
pub open spec fn floor_log2(n: nat) -> nat
    decreases n,
{
    if n < 2 {
        0
    } else {
        1 + floor_log2(n / 2)
    }
}

/// The minimum exponent of the precision, `2 - 2^(E-1)`.
pub open spec fn minimum_exponent(precision: Precision) -> int {
    2 - pow2((exponent_width(precision) - 1) as nat)
}

/// `RoundDown(num * 2^t)`, how the part it drops compares with one half (-1 below, 0 equal, 1 above), and whether that
/// part is nonzero.
pub open spec fn scaled_down(num: nat, t: int) -> (nat, int, bool) {
    if t >= 0 {
        (num * pow2(t as nat), -1, false)
    } else {
        let divisor = pow2((-t) as nat);
        let dropped = num % divisor;
        (
            num / divisor,
            if 2 * dropped < divisor {
                -1
            } else if 2 * dropped == divisor {
                0
            } else {
                1
            },
            dropped != 0,
        )
    }
}

/// FPCR.RMode, the rounding FPRoundingMode gives: 0 to nearest with ties to even, 1 toward plus infinity, 2 toward
/// minus infinity, 3 toward zero.
pub open spec fn rounding_mode(fpcr: u64) -> u64 {
    (fpcr >> ROUNDING_MODE_SHIFT) & 3
}

/// Whether FPRoundBase's case of the rounding mode rounds the mantissa up: to nearest where the error is above one half
/// or is one half and the mantissa odd; toward plus infinity where inexact and positive; toward minus infinity where
/// inexact and negative; never toward zero.
pub open spec fn rounds_up(rmode: u64, sign: bool, odd: bool, half: int, inexact: bool) -> bool {
    if rmode == 0 {
        half > 0 || (half == 0 && odd)
    } else if rmode == 1 {
        inexact && !sign
    } else if rmode == 2 {
        inexact && sign
    } else {
        false
    }
}

/// Whether an overflow gives infinity rather than the largest normal value: to nearest, and toward the infinity of the
/// value's own sign.
pub open spec fn overflows_to_infinity(rmode: u64, sign: bool) -> bool {
    rmode == 0 || (rmode == 1 && !sign) || (rmode == 2 && sign)
}

/// FPRound of the nonzero value `(-1)^sign * num * 2^exp`, which leaves FPCR.AHP out: FPRoundBase in IEEE format.
pub open spec fn rounded(sign: bool, num: nat, exp: int, precision: Precision, fpcr: u64) -> (u64, u64) {
    rounded_in(sign, num, exp, precision, fpcr, false, false)
}

/// FPRoundBase of the nonzero value `(-1)^sign * num * 2^exp`: its bits and the FPSR flags it raises, in half
/// precision's alternative format where `alternative`, and in FPRounding_ODD where `odd`, else in FPCR's mode. Below the
/// minimum exponent, where FPCR flushes the precision (FZ16 for half precision, FZ otherwise), a zero and Underflow;
/// else the mantissa `RoundDown(value * 2^(F - scale))`, its scale the exponent or for a denormal the minimum exponent,
/// rounded up as the mode says (never to odd), its lowest bit then set to odd where inexact, Underflow for an inexact
/// denormal; in IEEE format Overflow and Inexact where the biased exponent reaches all ones (infinity, or the largest
/// normal value toward zero, to odd and toward the other infinity), in the alternative format, which has no infinity,
/// the largest value and Invalid Operation where the biased exponent passes all ones; Inexact where inexact.
pub open spec fn rounded_in(
    sign: bool,
    num: nat,
    exp: int,
    precision: Precision,
    fpcr: u64,
    alternative: bool,
    odd: bool,
) -> (u64, u64) {
    let (e, f) = (exponent_width(precision), fraction_width(precision));
    let minimum = minimum_exponent(precision);
    let exponent = floor_log2(num) + exp;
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
        let (mantissa, half, inexact) = scaled_down(num, exp + f - scale);
        let up = !odd && rounds_up(rounding_mode(fpcr), sign, mantissa % 2 == 1, half, inexact);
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
        // `int_mant DIV 2` after a carry to 2^(F+1) changes no bit of the fraction kept, which is zero either way.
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
        // Rounding to odd sets the lowest bit of an inexact mantissa, which rounding never raised.
        let kept = if odd && inexact && incremented % 2 == 0 {
            incremented + 1
        } else {
            incremented
        };
        if alternative && final_biased > low_ones(e) {
            (sign_bits | (low_ones(e) << f) | low_ones(f), underflow | INVALID_OPERATION)
        } else if !alternative && final_biased >= low_ones(e) {
            (
                if !odd && overflows_to_infinity(rounding_mode(fpcr), sign) {
                    sign_bits | (low_ones(e) << f)
                } else {
                    sign_bits | (((low_ones(e) - 1) as u64) << f) | low_ones(f)
                },
                underflow | OVERFLOW | INEXACT,
            )
        } else {
            (
                sign_bits | ((final_biased as u64) << f) | ((kept as u64) & low_ones(f)),
                underflow | if inexact {
                    INEXACT
                } else {
                    0
                },
            )
        }
    }
}

/// A nonzero number between `2^k` and `2^(k+1)` has `floor_log2` k.
proof fn lemma_floor_log2_between(n: nat, k: nat)
    requires
        pow2(k) <= n < pow2(k + 1),
    ensures
        floor_log2(n) == k,
    decreases k,
{
    lemma2_to64();
    if k == 0 {
        assert(n == 1);
    } else {
        lemma_pow2_adds((k - 1) as nat, 1);
        lemma_pow2_adds(k, 1);
        lemma_pow2_pos((k - 1) as nat);
        assert(pow2(k) == 2 * pow2((k - 1) as nat));
        assert(pow2(k + 1) == 2 * pow2(k));
        assert(n >= 2) by {
            lemma_pow2_strictly_increases(0, k);
        }
        assert(pow2((k - 1) as nat) <= n / 2 < pow2(k)) by (nonlinear_arith)
            requires
                2 * pow2((k - 1) as nat) <= n < 2 * pow2(k),
        ;
        lemma_floor_log2_between(n / 2, (k - 1) as nat);
    }
}

/// `floor_log2` of a nonzero 128-bit number, which lies between `2^floor_log2` and `2^(floor_log2 + 1)`.
pub(crate) fn to_floor_log2(n: u128) -> (log: u32)
    requires
        n > 0,
    ensures
        log as nat == floor_log2(n as nat),
        log < 128,
        pow2(log as nat) <= n < pow2(log as nat + 1),
{
    let mut log: u32 = 127;
    proof {
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        assert(n < pow2(128));
    }
    while n >> log == 0
        invariant
            n > 0,
            log < 128,
            n < pow2(log as nat + 1),
        decreases log,
    {
        proof {
            vstd::bits::lemma_u128_shr_is_div(n, log as u128);
            lemma_pow2_pos(log as nat);
            if log == 0 {
                assert(pow2(0) == 1) by {
                    lemma2_to64();
                }
                assert(n / 1 == n);
            }
            assert(n < pow2(log as nat)) by (nonlinear_arith)
                requires
                    n as nat / pow2(log as nat) == 0,
                    pow2(log as nat) > 0,
            {
                vstd::arithmetic::div_mod::lemma_fundamental_div_mod(n as int, pow2(log as nat) as int);
                vstd::arithmetic::div_mod::lemma_mod_pos_bound(n as int, pow2(log as nat) as int);
            }
        }
        log -= 1;
    }
    proof {
        vstd::bits::lemma_u128_shr_is_div(n, log as u128);
        lemma_pow2_pos(log as nat);
        assert(n >= pow2(log as nat)) by (nonlinear_arith)
            requires
                n as nat / pow2(log as nat) != 0,
                pow2(log as nat) > 0,
                n >= 0,
        {
            if n < pow2(log as nat) {
                vstd::arithmetic::div_mod::lemma_basic_div(n as int, pow2(log as nat) as int);
            }
        }
        lemma_floor_log2_between(n as nat, log as nat);
    }
    log
}

/// The minimum exponent of each precision this file rounds to, as `minimum_exponent` gives it.
fn to_minimum_exponent(precision: Precision) -> (minimum: i64)
    requires
        !(precision is BFloat16),
    ensures
        minimum as int == minimum_exponent(precision),
{
    proof {
        lemma2_to64();
    }
    match precision {
        Precision::Half => -14,
        Precision::Single | Precision::BFloat16 => -126,
        Precision::Double => -1022,
    }
}

/// `RoundDown(m * 2^t)`, its dropped part against one half and whether that part is nonzero, as `scaled_down` states,
/// where t is at most `F - floor_log2(m)`, so that the mantissa lies below `2^(F+1)`.
fn to_scaled_down(m: u128, t: i64, Ghost(f): Ghost<u64>, Ghost(log): Ghost<u32>) -> (result: (u64, i8, bool))
    requires
        m > 0,
        f <= 52,
        pow2(log as nat) <= m < pow2(log as nat + 1),
        t as int <= f as int - log as int,
    ensures
        result.0 as nat == scaled_down(m as nat, t as int).0,
        result.1 as int == scaled_down(m as nat, t as int).1,
        result.2 == scaled_down(m as nat, t as int).2,
        result.0 < pow2(f as nat + 1),
{
    proof {
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        lemma_pow2_pos(log as nat + 1);
        lemma_pow2_pos(f as nat + 1);
        lemma_pow2_strictly_increases(f as nat + 1, 64);
    }
    if t >= 0 {
        let shift = t as u128;
        proof {
            // m * 2^t lies below 2^(log + 1 + t), at most 2^(F + 1).
            lemma_pow2_adds(log as nat + 1, shift as nat);
            lemma_pow2_pos(shift as nat);
            vstd::arithmetic::mul::lemma_mul_strict_inequality(m as int, pow2(log as nat + 1) as int, pow2(shift as nat) as int);
            vstd::arithmetic::mul::lemma_mul_is_commutative(m as int, pow2(shift as nat) as int);
            if log as nat + 1 + shift < f as nat + 1 {
                lemma_pow2_strictly_increases(log as nat + 1 + shift as nat, f as nat + 1);
            }
            lemma_pow2_strictly_increases(f as nat + 1, 64);
            assert(m * pow2(shift as nat) < pow2(f as nat + 1));
            vstd::bits::lemma_u128_shl_is_mul(m, shift);
        }
        ((m << shift) as u64, -1, false)
    } else if t <= -128 {
        let ghost s = (-t) as nat;
        proof {
            // Nothing of m reaches the last place: the whole of m is dropped.
            if s > 128 {
                lemma_pow2_strictly_increases(128, s);
            }
            vstd::arithmetic::div_mod::lemma_basic_div(m as int, pow2(s) as int);
            vstd::arithmetic::div_mod::lemma_small_mod(m as nat, pow2(s));
            lemma_pow2_adds(127, 1);
            if s > 129 {
                lemma_pow2_strictly_increases(129, s);
            }
            lemma_pow2_adds(128, 1);
            vstd::bits::lemma_u128_shl_is_mul(1, 127);
        }
        let half: u128 = 1u128 << 127u128;
        let compared: i8 = if t < -128 || m < half {
            -1
        } else if m == half {
            0
        } else {
            1
        };
        (0, compared, true)
    } else {
        let s = (-t) as u128;
        proof {
            vstd::bits::lemma_u128_shr_is_div(m, s);
            vstd::bits::lemma_u128_low_bits_mask_is_mod(m, s as nat);
            lemma_pow2_strictly_increases(s as nat, 128);
            lemma_pow2_strictly_increases((s - 1) as nat, 128);
            vstd::bits::lemma_u128_shl_is_mul(1, s);
            vstd::bits::lemma_u128_shl_is_mul(1, (s - 1) as u128);
            lemma_pow2_adds((s - 1) as nat, 1);
            lemma_pow2_pos(s as nat);
            assert(((1u128 << s) - 1) as u128 == vstd::bits::low_bits_mask(s as nat) as u128);
            // The quotient lies below 2^(log + 1 - s), at most 2^(F + 1), or is zero.
            if s as nat <= log as nat + 1 {
                lemma_pow2_adds(s as nat, (log as nat + 1 - s) as nat);
                vstd::arithmetic::div_mod::lemma_multiply_divide_lt(
                    m as int,
                    pow2(s as nat) as int,
                    pow2((log as nat + 1 - s) as nat) as int,
                );
                if (log as nat + 1 - s) < f as nat + 1 {
                    lemma_pow2_strictly_increases((log as nat + 1 - s) as nat, f as nat + 1);
                }
            } else {
                lemma_pow2_strictly_increases(log as nat + 1, s as nat);
                vstd::arithmetic::div_mod::lemma_basic_div(m as int, pow2(s as nat) as int);
                lemma_pow2_pos(f as nat + 1);
            }
            lemma_pow2_strictly_increases(f as nat + 1, 64);
            vstd::arithmetic::div_mod::lemma_mod_pos_bound(m as int, pow2(s as nat) as int);
        }
        let quotient = m >> s;
        let dropped = m & ((1u128 << s) - 1);
        let half = 1u128 << (s - 1);
        let compared: i8 = if dropped < half {
            -1
        } else if dropped == half {
            0
        } else {
            1
        };
        (quotient as u64, compared, dropped != 0)
    }
}

/// FPRound of the nonzero value `(-1)^sign * m * 2^e`, as `rounded` states.
pub fn to_rounded(sign: bool, m: u128, e: i64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        m > 0,
        -0x10000 <= e <= 0x10000,
        !(precision is BFloat16),
    ensures
        result == rounded(sign, m as nat, e as int, precision, fpcr),
{
    to_rounded_in(sign, m, e, precision, fpcr, false, false)
}

/// FPRoundBase of the nonzero value `(-1)^sign * m * 2^e`, as `rounded_in` states.
pub fn to_rounded_in(sign: bool, m: u128, e: i64, precision: Precision, fpcr: u64, alternative: bool, odd: bool) -> (result: (u64, u64))
    requires
        m > 0,
        -0x10000 <= e <= 0x10000,
        !(precision is BFloat16),
    ensures
        result == rounded_in(sign, m as nat, e as int, precision, fpcr, alternative, odd),
{
    let (bits, f, width) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        vstd::bits::lemma_u64_shl_is_mul(1, f);
        vstd::bits::lemma_u64_shl_is_mul(1, (f + 1) as u64);
        vstd::bits::lemma_u64_shl_is_mul(1, width);
        lemma_pow2_strictly_increases(f as nat + 1, 64);
    }
    let minimum = to_minimum_exponent(precision);
    let log = to_floor_log2(m);
    let exponent = log as i64 + e;
    let top = bits - 1;
    let sign_bits = if sign {
        1u64 << top
    } else {
        0
    };
    let flushes = if matches!(precision, Precision::Half) {
        fpcr & FLUSH_HALF_TO_ZERO != 0
    } else {
        fpcr & FLUSH_TO_ZERO != 0
    };
    // The planted bug flushes a tiny value without its sign; others flush no tiny result.
    if flushes && exponent < minimum && !crate::planted::is(319) && !crate::planted::is(506) {
        return (
            if crate::planted::is(79) {
                0
            } else {
                sign_bits
            },
            UNDERFLOW,
        );
    }
    let biased: i64 = if exponent - minimum + 1 > 0 {
        exponent - minimum + 1
    } else {
        0
    };
    let scale = if biased == 0 {
        minimum
    } else {
        exponent
    };
    let (mantissa, half, inexact) = to_scaled_down(m, e + f as i64 - scale, Ghost(f), Ghost(log));
    let rmode = (fpcr >> ROUNDING_MODE_SHIFT) & 3;
    let mantissa_odd = mantissa % 2 == 1;
    // The planted bugs round a tie away from zero.
    let up = if odd {
        false
    } else if rmode == 0 {
        half > 0 || (half == 0 && (mantissa_odd || crate::planted::is(496) || crate::planted::is(61) || crate::planted::is(311)
            || crate::planted::is(481)))
    } else if rmode == 1 {
        inexact && !sign
    } else if rmode == 2 {
        inexact && sign
    } else {
        false
    };
    let incremented = if up {
        mantissa + 1
    } else {
        mantissa
    };
    let normalized: i64 = if up && incremented == 1u64 << f {
        1
    } else {
        biased
    };
    let final_biased = if up && incremented == 1u64 << (f + 1) {
        normalized + 1
    } else {
        normalized
    };
    // The planted bugs raise no Underflow for an inexact denormal.
    let underflow = if biased == 0 && inexact && !crate::planted::is(483) && !crate::planted::is(312) {
        UNDERFLOW
    } else {
        0
    };
    // The planted bug rounds to odd only where the mantissa is exact.
    let kept = if odd && inexact && incremented % 2 == 0 && !crate::planted::is(3040) {
        incremented + 1
    } else {
        incremented
    };
    let ones = (1u64 << width) - 1;
    // The planted bugs raise no Overflow, or no Inexact.
    let overflow = if crate::planted::is(328) {
        0
    } else {
        OVERFLOW
    };
    let inexact_flag = if crate::planted::is(63) || crate::planted::is(77) || crate::planted::is(497) {
        0
    } else {
        INEXACT
    };
    if alternative && final_biased > ones as i64 {
        (sign_bits | (ones << f) | ((1u64 << f) - 1), underflow | INVALID_OPERATION)
    } else if !alternative && final_biased >= ones as i64 {
        let infinity = !odd && (rmode == 0 || (rmode == 1 && !sign) || (rmode == 2 && sign));
        (
            if infinity {
                sign_bits | (ones << f)
            } else {
                sign_bits | ((ones - 1) << f) | ((1u64 << f) - 1)
            },
            underflow | overflow | inexact_flag,
        )
    } else {
        (
            sign_bits | ((final_biased as u64) << f) | (kept & ((1u64 << f) - 1)),
            underflow | if inexact {
                inexact_flag
            } else {
                0
            },
        )
    }
}

} // verus!
