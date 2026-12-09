//! [FPRound](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5)
//! of a square root, as [FPSqrt](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPSqrt.2)
//! takes it with FPCR.AH clear: Arm takes the real square root of the value and rounds it once. The value here is
//! `sqrt(num * 2^exp)` of a whole number; NormalizeReal's exponent is `floor(log2)` of it, and RoundDown is taken of the
//! real root. A root taken to at least F+2 bits above the last place kept, with one sticky bit where it is not whole,
//! rounds the same way, so the root needs no more than 110 bits.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::div_mod::{
    lemma_div_pos_is_pos, lemma_fundamental_div_mod, lemma_fundamental_div_mod_converse,
    lemma_hoist_over_denominator, lemma_mod_pos_bound,
};
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{
    default_nan, infinity, lemma_floor_log2_bounds, processed_nan,
};
use crate::floating_point::arithmetic::{to_mantissa, to_minimum, to_processed_nans};
#[cfg(verus_keep_ghost)]
use crate::floating_point::quotient::{
    lemma_common_power, lemma_scaled_fraction_scales, scaled_fraction,
};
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
use crate::floating_point::{INEXACT, INPUT_DENORMAL, INVALID_OPERATION, Precision};
#[cfg(verus_keep_ghost)]
use crate::floating_point::{OVERFLOW, UNDERFLOW};

verus! {

/// Whether r is `floor(sqrt(n))`: its square is at most n while the next whole number's square is above n.
pub open spec fn is_root(n: nat, r: nat) -> bool {
    r * r <= n && n < (r + 1) * (r + 1)
}

/// `floor(sqrt(n))`.
pub open spec fn root(n: nat) -> nat {
    choose|r: nat| #[trigger] is_root(n, r)
}

/// `RoundDown(sqrt(num * 2^s))`, how the part it drops compares with one half (-1 below, 0 equal, 1 above), and whether
/// that part is nonzero. With `num * 2^s` the fraction `n / d` of two whole numbers, the root rounded down is r, the
/// root of its whole part; the dropped part compares with one half as `n / d` does with `(r + 1/2)^2`, and is zero where
/// `n / d` is `r^2`.
pub open spec fn scaled_down_root(num: nat, s: int) -> (nat, int, bool) {
    let (n, d) = scaled_fraction(num, 1, s);
    let r = root(n / d);
    let odd_square = (2 * r + 1) * (2 * r + 1) * d;
    (
        r,
        if 4 * n < odd_square {
            -1
        } else if 4 * n == odd_square {
            0
        } else {
            1
        },
        n != r * r * d,
    )
}

/// NormalizeReal's exponent of `sqrt(num * 2^exp)`, `floor(log2)` of it: half of that of `num * 2^exp`, rounded down.
pub open spec fn root_floor_log2(num: nat, exp: int) -> int {
    (floor_log2(num) + exp) / 2
}

/// FPRound of the root `sqrt(num * 2^exp)` of a nonzero whole number, which is positive: as `rounded` states for a
/// whole number, with NormalizeReal's exponent of the root and its mantissa rounded down from the real root.
pub open spec fn rounded_root(num: nat, exp: int, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (e, f) = (exponent_width(precision), fraction_width(precision));
    let minimum = minimum_exponent(precision);
    let exponent = root_floor_log2(num, exp);
    if flushes_inputs(precision, fpcr) && exponent < minimum {
        (0, UNDERFLOW)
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
        let (mantissa, half, inexact) = scaled_down_root(num, exp + 2 * (f - scale));
        let up = rounds_up(rounding_mode(fpcr), false, mantissa % 2 == 1, half, inexact);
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
                if overflows_to_infinity(rounding_mode(fpcr), false) {
                    0 | (low_ones(e) << f)
                } else {
                    0 | (((low_ones(e) - 1) as u64) << f) | low_ones(f)
                },
                underflow | OVERFLOW | INEXACT,
            )
        } else {
            (
                0 | ((final_biased as u64) << f) | ((incremented as u64) & low_ones(f)),
                underflow | if inexact {
                    INEXACT
                } else {
                    0
                },
            )
        }
    }
}

/// [FPSqrt](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPSqrt.2):
/// its bits and the FPSR flags it raises. FPUnpack may raise Input Denormal; then a NaN as FPProcessNaN gives it, the
/// zero of the operand's own sign for a zero, positive infinity for positive infinity, the default NaN and Invalid
/// Operation for any other negative operand, or the real square root of the value, `scaled_magnitude * 2^(minimum
/// exponent - F)`, rounded once.
pub open spec fn square_root(op: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let fptype = unpacked_type(op, precision, fpcr);
    let denormal = if raises_input_denormal(op, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let negative = op & sign_bit(precision) != 0;
    let (result, raised) = if fptype is SignalingNaN || fptype is QuietNaN {
        processed_nan(op, fptype, precision, fpcr)
    } else if fptype is Zero {
        (op & sign_bit(precision), 0)
    } else if fptype is Infinity && !negative {
        (infinity(false, precision), 0)
    } else if negative {
        (default_nan(precision), INVALID_OPERATION)
    } else {
        rounded_root(
            scaled_magnitude(op, precision),
            minimum_exponent(precision) - fraction_width(precision),
            precision,
            fpcr,
        )
    };
    (result, raised | denormal)
}

/// Some whole number's square is at most n while the next one's is above n: the root, built from that of `n / 4`.
proof fn lemma_root_exists(n: nat) -> (r: nat)
    ensures
        r * r <= n < (r + 1) * (r + 1),
    decreases n,
{
    if n < 4 {
        if n == 0 {
            assert(0nat * 0nat == 0 && (0nat + 1) * (0nat + 1) == 1) by (nonlinear_arith);
            0
        } else {
            assert(1nat * 1nat == 1 && (1nat + 1) * (1nat + 1) == 4) by (nonlinear_arith);
            1
        }
    } else {
        let q = n / 4;
        let s = lemma_root_exists(q);
        // (2s)^2 = 4s^2 <= 4q <= n, and n < 4q + 4 <= 4(s + 1)^2 = (2s + 2)^2.
        assert(4 * q <= n < 4 * q + 4);
        assert((2 * s) * (2 * s) <= n) by (nonlinear_arith)
            requires
                s * s <= q,
                4 * q <= n,
        ;
        assert(n < (2 * s + 2) * (2 * s + 2)) by (nonlinear_arith)
            requires
                q < (s + 1) * (s + 1),
                n < 4 * q + 4,
        ;
        let r = 2 * s;
        assert((r + 1 + 1) * (r + 1 + 1) == (2 * s + 2) * (2 * s + 2));
        if (r + 1) * (r + 1) <= n {
            r + 1
        } else {
            r
        }
    }
}

/// The root's square is at most n, and the next whole number's is above it.
pub proof fn lemma_root(n: nat)
    ensures
        root(n) * root(n) <= n < (root(n) + 1) * (root(n) + 1),
{
    let r = lemma_root_exists(n);
    assert(is_root(n, r));
}

/// The one whole number whose square is at most n while the next one's is above n is the root.
pub proof fn lemma_root_unique(n: nat, r: nat)
    requires
        r * r <= n < (r + 1) * (r + 1),
    ensures
        root(n) == r,
{
    lemma_root(n);
    let q = root(n);
    if q < r {
        assert((q + 1) * (q + 1) <= r * r) by (nonlinear_arith)
            requires
                q + 1 <= r,
        ;
    } else if q > r {
        assert((r + 1) * (r + 1) <= q * q) by (nonlinear_arith)
            requires
                r + 1 <= q,
        ;
    }
}

/// `floor_log2` of `n * 2^c` is c more than n's.
proof fn lemma_floor_log2_shift(n: nat, c: nat)
    requires
        n >= 1,
    ensures
        floor_log2(n * pow2(c)) == floor_log2(n) + c,
    decreases c,
{
    lemma2_to64();
    if c == 0 {
        assert(n * 1 == n);
    } else {
        lemma_floor_log2_shift(n, (c - 1) as nat);
        lemma_pow2_adds((c - 1) as nat, 1);
        lemma_pow2_pos((c - 1) as nat);
        let a = n * pow2((c - 1) as nat);
        assert(n * pow2(c) == 2 * a) by (nonlinear_arith)
            requires
                a == n * pow2((c - 1) as nat),
                pow2(c) == pow2((c - 1) as nat) * 2,
        ;
        assert(a >= 1) by (nonlinear_arith)
            requires
                a == n * pow2((c - 1) as nat),
                n >= 1,
                pow2((c - 1) as nat) >= 1,
        ;
        assert((2 * a) / 2 == a);
    }
}

/// The root of `num * 2^c * 2^s` rounded down, its side of one half and its inexactness are those of `num * 2^(s + c)`.
proof fn lemma_scaled_down_root_scales(num: nat, c: nat, s: int)
    ensures
        scaled_down_root(num * pow2(c), s) == scaled_down_root(num, s + c),
{
    lemma2_to64();
    assert(1 * pow2(0) == 1);
    let g = lemma_scaled_fraction_scales(num, 1, c, 0, s);
    let (n1, d1) = scaled_fraction(num * pow2(c), 1, s);
    let (n2, d2) = scaled_fraction(num, 1, s + c);
    assert(scaled_fraction(num * pow2(c), 1 * pow2(0), s) == (n1, d1));
    assert(s + c - 0 == s + c);
    lemma_common_power(n2, d2, g);
    lemma_pow2_pos(g);
    let p = pow2(g);
    let r = root(n2 / d2);
    assert(n1 / d1 == n2 / d2);
    let x = (2 * r + 1) * (2 * r + 1);
    assert((4 * n1 < x * d1) == (4 * n2 < x * d2)) by (nonlinear_arith)
        requires
            n1 == n2 * p,
            d1 == d2 * p,
            p > 0,
    ;
    assert((4 * n1 == x * d1) == (4 * n2 == x * d2)) by (nonlinear_arith)
        requires
            n1 == n2 * p,
            d1 == d2 * p,
            p > 0,
    ;
    assert((n1 != r * r * d1) == (n2 != r * r * d2)) by (nonlinear_arith)
        requires
            n1 == n2 * p,
            d1 == d2 * p,
            p > 0,
    ;
    assert(x * d1 == (2 * r + 1) * (2 * r + 1) * d1);
    assert(x * d2 == (2 * r + 1) * (2 * r + 1) * d2);
}

/// FPRound of `sqrt(num * 2^c * 2^exp)` is FPRound of `sqrt(num * 2^(exp + c))`.
pub proof fn lemma_rounded_root_scales(num: nat, c: nat, exp: int, precision: Precision, fpcr: u64)
    requires
        num > 0,
    ensures
        rounded_root(num * pow2(c), exp, precision, fpcr) == rounded_root(num, exp + c, precision, fpcr),
{
    lemma_floor_log2_shift(num, c);
    assert(root_floor_log2(num * pow2(c), exp) == root_floor_log2(num, exp + c));
    let exponent = root_floor_log2(num, exp + c);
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
    lemma_scaled_down_root_scales(num, c, exp + 2 * (fraction_width(precision) - scale));
}

/// The root of a nonzero n is nonzero, and its highest place is half of n's, rounded down.
proof fn lemma_floor_log2_root(n: nat)
    requires
        n >= 1,
    ensures
        root(n) >= 1,
        floor_log2(root(n)) == floor_log2(n) / 2,
{
    lemma_root(n);
    let r = root(n);
    if r == 0 {
        assert((r + 1) * (r + 1) == 1) by (nonlinear_arith)
            requires
                r == 0,
        ;
        assert(n < 1);
    }
    lemma_floor_log2_bounds(r);
    lemma_floor_log2_bounds(n);
    let l = floor_log2(r);
    let ln = floor_log2(n);
    lemma_pow2_adds(l, l);
    lemma_pow2_adds(l + 1, l + 1);
    // 2^(2l) <= r^2 <= n < (r + 1)^2 <= 2^(2l + 2).
    assert(pow2(2 * l) <= n) by (nonlinear_arith)
        requires
            pow2(l) <= r,
            r * r <= n,
            pow2(2 * l) == pow2(l) * pow2(l),
    ;
    assert(n < pow2(2 * l + 2)) by (nonlinear_arith)
        requires
            r + 1 <= pow2(l + 1),
            n < (r + 1) * (r + 1),
            pow2(2 * l + 2) == pow2(l + 1) * pow2(l + 1),
    ;
    if ln < 2 * l {
        lemma_pow2_strictly_increases(ln + 1, 2 * l);
        if ln + 1 == 2 * l {
        }
    }
    if ln > 2 * l + 1 {
        lemma_pow2_strictly_increases(2 * l + 2, ln);
    }
    assert(ln == 2 * l || ln == 2 * l + 1) by {
        if ln + 1 <= 2 * l {
            if ln + 1 < 2 * l {
                lemma_pow2_strictly_increases(ln + 1, 2 * l);
            }
        }
        if ln >= 2 * l + 2 {
            if ln > 2 * l + 2 {
                lemma_pow2_strictly_increases(2 * l + 2, ln);
            }
        }
    }
}

/// A root of at least F+2 bits with one sticky bit where it is not whole rounds as the real root: FPRound of
/// `sqrt(n * 2^(2h))` is FPRound of the whole number `2 * root(n) + (1 where root(n)^2 is not n)` times `2^(h - 1)`.
pub proof fn lemma_rounded_root_sticky(n: nat, h: int, precision: Precision, fpcr: u64)
    requires
        n > 0,
        root(n) >= pow2(fraction_width(precision) as nat + 2),
    ensures
        rounded_root(n, 2 * h, precision, fpcr) == rounded(
            false,
            2 * root(n) + if root(n) * root(n) == n {
                0nat
            } else {
                1nat
            },
            h - 1,
            precision,
            fpcr,
        ),
{
    lemma2_to64();
    let f = fraction_width(precision) as nat;
    let r = root(n);
    let st: nat = if r * r == n {
        0
    } else {
        1
    };
    let w = 2 * r + st;
    lemma_root(n);
    lemma_floor_log2_root(n);
    // The exponents agree: half of n's highest place and h, against w's highest place, one more than r's, and h - 1.
    lemma_hoist_over_denominator(floor_log2(n) as int, h, 2);
    assert(floor_log2(n) as int + h * 2 == floor_log2(n) + 2 * h);
    lemma_floor_log2_doubled_root(r, st);
    assert(root_floor_log2(n, 2 * h) == floor_log2(w) + (h - 1));
    // r has at least F+3 bits, so its highest place is at least F + 2.
    lemma_floor_log2_bounds(r);
    assert(floor_log2(r) >= f + 2) by {
        if floor_log2(r) + 1 < f + 2 {
            lemma_pow2_strictly_increases(floor_log2(r) + 1, f + 2);
        } else if floor_log2(r) + 1 == f + 2 {
        }
    }
    let exponent = floor_log2(r) + h;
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
    let t = h + f - scale;
    assert(t <= -2);
    let j = (-t) as nat;
    assert(2 * h + 2 * (f - scale) == 2 * t);
    lemma_pow2_pos(j);
    lemma_pow2_adds(j, j);
    lemma_pow2_adds(j, 1);
    lemma_pow2_adds((j - 1) as nat, 1);
    let p = pow2(j);
    let half = pow2((j - 1) as nat);
    assert(p == 2 * half);
    lemma_pow2_pos((j - 1) as nat);
    let pp = p * p;
    assert(pow2(2 * j) == pp);
    assert(pp > 0) by (nonlinear_arith)
        requires
            p > 0,
            pp == p * p,
    ;
    assert(scaled_fraction(n, 1, 2 * t) == (n, pp));
    // r is q places of p and a below them.
    lemma_fundamental_div_mod(r as int, p as int);
    lemma_mod_pos_bound(r as int, p as int);
    let q = r / p;
    let a = r % p;
    assert(r == q * p + a) by (nonlinear_arith)
        requires
            r == p * q + a,
    ;
    // The root of n / p^2 is q.
    lemma_fundamental_div_mod(n as int, pp as int);
    lemma_mod_pos_bound(n as int, pp as int);
    let nq = n / pp;
    assert(q * q * pp <= n) by (nonlinear_arith)
        requires
            r == q * p + a,
            pp == p * p,
            r * r <= n,
    ;
    assert(n < (q + 1) * (q + 1) * pp) by (nonlinear_arith)
        requires
            r == q * p + a,
            a < p,
            pp == p * p,
            n < (r + 1) * (r + 1),
    ;
    assert(q * q <= nq) by (nonlinear_arith)
        requires
            q * q * pp <= n,
            n == pp * nq + n % pp,
            n % pp < pp,
            pp > 0,
    ;
    assert(nq < (q + 1) * (q + 1)) by (nonlinear_arith)
        requires
            n < (q + 1) * (q + 1) * pp,
            n == pp * nq + n % pp,
            pp > 0,
    ;
    lemma_root_unique(nq, q);
    // w is q places of 2p and 2a + st below them.
    assert(w == q * (2 * p) + (2 * a + st)) by (nonlinear_arith)
        requires
            w == 2 * r + st,
            r == q * p + a,
    ;
    assert(2 * a + st < 2 * p);
    lemma_fundamental_div_mod_converse(w as int, (2 * p) as int, q as int, (2 * a + st) as int);
    assert(pow2(j + 1) == 2 * p);
    assert(scaled_down(w, (h - 1) + f - scale) == (q, if 2 * (2 * a + st) < 2 * p {
        -1int
    } else if 2 * (2 * a + st) == 2 * p {
        0int
    } else {
        1int
    }, 2 * a + st != 0));
    // The sides of one half agree: (2q + 1)^2 p^2 is 4 (q p + p/2)^2, and q p + p/2 against r is a against p/2.
    let m = q * p + half;
    assert((2 * q + 1) * (2 * q + 1) * pp == 4 * (m * m)) by (nonlinear_arith)
        requires
            m == q * p + half,
            p == 2 * half,
            pp == p * p,
    ;
    if a < half {
        assert(m >= r + 1);
        assert(m * m >= (r + 1) * (r + 1)) by (nonlinear_arith)
            requires
                m >= r + 1,
        ;
        assert(4 * n < (2 * q + 1) * (2 * q + 1) * pp);
        assert(2 * (2 * a + st) < 2 * p);
    } else if a > half {
        assert(m + 1 <= r);
        assert(m * m < r * r) by (nonlinear_arith)
            requires
                m + 1 <= r,
        ;
        assert(4 * n > (2 * q + 1) * (2 * q + 1) * pp);
        assert(2 * (2 * a + st) > 2 * p);
    } else {
        assert(m == r);
        assert((4 * n == (2 * q + 1) * (2 * q + 1) * pp) == (st == 0));
    }
    // Exactness agrees: n is (q p)^2 just where a and st are both zero.
    if a == 0 && st == 0 {
        assert(n == q * q * pp) by (nonlinear_arith)
            requires
                r == q * p,
                r * r == n,
                pp == p * p,
        ;
    } else {
        if n == q * q * pp {
            assert(n == (q * p) * (q * p)) by (nonlinear_arith)
                requires
                    n == q * q * pp,
                    pp == p * p,
            ;
            assert(n < (q * p + 1) * (q * p + 1)) by (nonlinear_arith)
                requires
                    n == (q * p) * (q * p),
            ;
            lemma_root_unique(n, q * p);
            assert(a == 0);
            assert(false);
        }
    }
    assert(scaled_down_root(n, 2 * t) == scaled_down(w, (h - 1) + f - scale));
}

/// `floor_log2` of `2r` or `2r + 1` is one more than r's.
proof fn lemma_floor_log2_doubled_root(r: nat, b: nat)
    requires
        r >= 1,
        b <= 1,
    ensures
        floor_log2(2 * r + b) == floor_log2(r) + 1,
{
    assert((2 * r + b) / 2 == r);
}

/// The root of n rounded down: each bit from the highest down kept where the square stays at most n.
fn to_root(n: u128) -> (r: u128)
    requires
        n < pow2(112),
    ensures
        r * r <= n < (r + 1) * (r + 1),
        r < pow2(56),
{
    proof {
        lemma2_to64();
        lemma_pow2_adds(56, 56);
        lemma_pow2_strictly_increases(56, 128);
        lemma_pow2_strictly_increases(112, 128);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        assert(0u128 + pow2(56) == pow2(56));
    }
    let mut r: u128 = 0;
    let mut b: u32 = 56;
    while b > 0
        invariant
            b <= 56,
            r * r <= n,
            n < (r + pow2(b as nat)) * (r + pow2(b as nat)),
            r < pow2(56),
            n < pow2(112),
            pow2(112) == pow2(56) * pow2(56),
        decreases b,
    {
        b -= 1;
        proof {
            lemma_pow2_adds(b as nat, 1);
            lemma_pow2_pos(b as nat);
            if b < 56 {
                lemma_pow2_strictly_increases(b as nat, 56);
            }
            lemma_pow2_strictly_increases(b as nat, 128);
            vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
            assert(1 * pow2(b as nat) == pow2(b as nat));
            vstd::bits::lemma_u128_shl_is_mul(1, b as u128);
            lemma2_to64();
        }
        let step: u128 = 1u128 << b;
        proof {
            assert(step == pow2(b as nat));
            // r + 2^b is at most r + 2^56, both below 2^57.
            lemma_pow2_adds(57, 57);
            lemma_pow2_strictly_increases(57, 128);
            lemma_pow2_adds(56, 1);
            assert(r + step < pow2(57));
            assert((r + step) * (r + step) < pow2(114)) by (nonlinear_arith)
                requires
                    r + step < pow2(57),
                    pow2(114) == pow2(57) * pow2(57),
            ;
            lemma_pow2_strictly_increases(114, 128);
            lemma_pow2_strictly_increases(57, 128);
            assert(r + step < pow2(128));
        }
        let c = r + step;
        if c * c <= n {
            proof {
                // n < (r + 2^(b+1))^2 = (c + 2^b)^2; c is below 2^56 since c^2 <= n < 2^112.
                assert(pow2((b + 1) as nat) == step + step);
                if c >= pow2(56) {
                    assert(c * c >= pow2(56) * pow2(56)) by (nonlinear_arith)
                        requires
                            c >= pow2(56),
                    ;
                }
            }
            r = c;
        } else {
            proof {
                assert(pow2((b + 1) as nat) == step + step);
            }
        }
    }
    proof {
        assert(pow2(0) == 1);
    }
    r
}

/// FPRound of the root of the nonzero value `m * 2^k * 2^(minimum exponent - F)`, as `rounded_root` states: m shifted
/// up so that its root has at least F+3 bits and its exponent is even, which with one sticky bit where the root is not
/// whole rounds as the real root.
pub fn to_rounded_root(m: u64, k: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
        1 <= m < pow2(fraction_width(precision) as nat + 1),
        k < 2048,
    ensures
        result == rounded_root(
            m as nat * pow2(k as nat),
            minimum_exponent(precision) - fraction_width(precision),
            precision,
            fpcr,
        ),
{
    let (_, f, _) = to_widths(precision);
    let minimum = to_minimum(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
    }
    let log = to_floor_log2(m as u128);
    proof {
        // m lies below 2^(F+1), so its highest place is at most F.
        if log as nat > f as nat {
            lemma_pow2_strictly_increases(f as nat + 1, log as nat);
        }
        lemma_floor_log2_bounds(m as nat);
    }
    // The value's exponent k + minimum - F, moved up by 2048 to keep it whole and of the same parity.
    let below = (f as i64 - minimum) as u64;
    let lifted = k + 2048 - below;
    let first = (2 * f + 4) as u32 - log;
    let shift: u32 = if (lifted - first as u64) % 2 == 1 {
        first + 1
    } else {
        first
    };
    proof {
        assert(below <= 1074 && lifted < 4096 && shift <= 2 * f + 5);
    }
    let half_exponent = ((lifted - shift as u64) / 2) as i64 - 1024;
    proof {
        let e = k as int + minimum as int - f as int;
        assert(e - shift as int == 2 * half_exponent as int);
        // m * 2^shift lies between 2^(2F+4) and 2^(2F+6), at most 2^110.
        let (lg, sh, ff) = (log as nat, shift as nat, f as nat);
        assert(lg + sh == 2 * ff + 4 || lg + sh == 2 * ff + 5);
        lemma_pow2_adds(lg, sh);
        lemma_pow2_adds(lg + 1, sh);
        lemma_pow2_pos(sh);
        assert(m as nat * pow2(sh) < pow2(lg + 1) * pow2(sh)) by (nonlinear_arith)
            requires
                m < pow2(lg + 1),
                pow2(sh) > 0,
        ;
        assert(m as nat * pow2(sh) >= pow2(lg) * pow2(sh)) by (nonlinear_arith)
            requires
                m >= pow2(lg),
                pow2(sh) > 0,
        ;
        if lg + 1 + sh < 2 * ff + 6 {
            lemma_pow2_strictly_increases(lg + 1 + sh, 2 * ff + 6);
        }
        lemma_pow2_strictly_increases(2 * ff + 6, 112);
        if 2 * ff + 4 < lg + sh {
            lemma_pow2_strictly_increases(2 * ff + 4, lg + sh);
        }
        lemma_pow2_strictly_increases(112, 128);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        vstd::bits::lemma_u128_shl_is_mul(m as u128, shift as u128);
    }
    let n = (m as u128) << shift;
    let r = to_root(n);
    let sticky: u128 = if r * r == n {
        0
    } else {
        1
    };
    proof {
        lemma_root_unique(n as nat, r as nat);
        // r is at least 2^(F+2): else n < (r + 1)^2 <= 2^(2F+4).
        lemma_pow2_adds(f as nat + 2, f as nat + 2);
        if r < pow2(f as nat + 2) {
            assert((r + 1) * (r + 1) <= pow2(f as nat + 2) * pow2(f as nat + 2)) by (nonlinear_arith)
                requires
                    r + 1 <= pow2(f as nat + 2),
            ;
        }
        lemma_rounded_root_scales(m as nat, k as nat, minimum as int - f as int, precision, fpcr);
        lemma_rounded_root_scales(
            m as nat,
            shift as nat,
            k as int + minimum as int - f as int - shift as int,
            precision,
            fpcr,
        );
        lemma_pow2_pos(shift as nat);
        assert(n > 0) by (nonlinear_arith)
            requires
                n as nat == m as nat * pow2(shift as nat),
                m >= 1,
                pow2(shift as nat) > 0,
        ;
        lemma_rounded_root_sticky(n as nat, half_exponent as int, precision, fpcr);
        lemma_pow2_strictly_increases(56, 128);
        lemma_pow2_adds(56, 1);
        assert(2 * r + sticky < pow2(57));
        lemma_pow2_strictly_increases(57, 128);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        assert(2 * r + sticky <= u128::MAX);
        assert(-1100 <= half_exponent <= 1100);
    }
    to_rounded(false, 2 * r + sticky, half_exponent - 1, precision, fpcr)
}

/// FPSqrt, as `square_root` states.
pub fn to_square_root(op: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == square_root(op, precision, fpcr),
{
    let (fptype, raises) = to_unpacked_type(op, precision, fpcr);
    let denormal = if raises {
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
    let negative = op & sign_mask != 0;
    let (result, raised) = if let Some(processed) = to_processed_nans(op, op, precision, fpcr) {
        // The planted bug gives the default NaN for every NaN.
        if crate::planted::is(314) {
            ((((1u64 << e) - 1) << f) | (1u64 << (f - 1)), processed.1)
        } else {
            processed
        }
    } else if matches!(fptype, FloatingPointType::Zero) {
        // The planted bug gives the root of -0 as +0.
        (
            if crate::planted::is(65) {
                0
            } else {
                op & sign_mask
            },
            0,
        )
    } else if matches!(fptype, FloatingPointType::Infinity) && !negative {
        let infinite = ((1u64 << e) - 1) << f;
        proof {
            assert(0u64 | infinite == infinite) by (bit_vector);
        }
        (infinite, 0)
    } else if negative {
        ((((1u64 << e) - 1) << f) | (1u64 << (f - 1)), INVALID_OPERATION)
    } else {
        let (m, k) = to_mantissa(op, precision, Ghost(fpcr));
        let (root, flags) = to_rounded_root(m, k, precision, fpcr);
        // The planted bug never raises Inexact.
        if crate::planted::is(482) {
            (root, flags & !INEXACT)
        } else {
            (root, flags)
        }
    };
    (result, raised | denormal)
}

} // verus!

#[cfg(test)]
#[path = "root_tests.rs"]
mod tests;
