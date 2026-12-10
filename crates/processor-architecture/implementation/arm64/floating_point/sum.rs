//! The exact sum of two values rounded once, as [FPAdd](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPAdd.3)
//! and [FPMulAdd](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMulAdd.4)
//! round it with FPCR.AH clear: FPRound of a nonzero sum, and for an exact zero a zero that is negative toward minus
//! infinity and positive otherwise. Each value is a whole number times a power of two. Where the smaller lies wholly
//! below a place four bits under the larger's last place, only whether its bits there are zero matters to the
//! rounding, so the sum is held as the larger with a sticky bit, and fits in 128 bits whatever the two exponents.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{
    lemma_between, lemma_floor_log2_bounds, lemma_rounded_scales,
};
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{
    floor_log2, minimum_exponent, rounded, rounding_mode, scaled_down,
};
use crate::floating_point::rounded::{to_floor_log2, to_rounded};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{fraction_width, sign_bit};
use crate::floating_point::{Precision, ROUNDING_MODE_SHIFT};

verus! {

/// The magnitude with the sign.
pub open spec fn signed(negative: bool, magnitude: nat) -> int {
    if negative {
        -magnitude
    } else {
        magnitude as int
    }
}

/// FPAdd's and FPMulAdd's result of the exact `value * 2^exp` and the FPSR flags it raises: an exact zero is a zero,
/// negative where FPCR.RMode is toward minus infinity, raising nothing; any other value FPRound gives.
pub open spec fn rounded_sum(value: int, exp: int, precision: Precision, fpcr: u64) -> (u64, u64) {
    if value == 0 {
        (
            if rounding_mode(fpcr) == 2 {
                sign_bit(precision)
            } else {
                0
            },
            0,
        )
    } else {
        rounded(
            value < 0,
            (if value < 0 {
                -value
            } else {
                value
            }) as nat,
            exp,
            precision,
            fpcr,
        )
    }
}

/// `2^k` is a multiple of `2^q` for k at least q.
proof fn lemma_power_is_multiple(k: nat, q: nat)
    requires
        q <= k,
    ensures
        pow2(k) == pow2(q) * pow2((k - q) as nat),
        pow2(k) % pow2(q) == 0,
{
    lemma_pow2_adds(q, (k - q) as nat);
    lemma_pow2_pos(q);
    vstd::arithmetic::div_mod::lemma_mod_multiples_basic(pow2((k - q) as nat) as int, pow2(q) as int);
    vstd::arithmetic::mul::lemma_mul_is_commutative(pow2((k - q) as nat) as int, pow2(q) as int);
}

/// Two multiples of `2^q`, the first below the second, lie at least `2^q` apart.
proof fn lemma_multiples_apart(a: nat, b: nat, q: nat)
    requires
        a % pow2(q) == 0,
        b % pow2(q) == 0,
        a < b,
    ensures
        a + pow2(q) <= b,
{
    lemma_pow2_pos(q);
    let p = pow2(q);
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(a as int, p as int);
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(b as int, p as int);
    let (i, j) = (a as int / p as int, b as int / p as int);
    assert(a + p <= b) by (nonlinear_arith)
        requires
            a == p * i,
            b == p * j,
            a < b,
            p > 0,
    {
        assert(i < j) by (nonlinear_arith)
            requires
                a == p * i,
                b == p * j,
                a < b,
                p > 0,
        ;
        assert(p * i + p <= p * j) by (nonlinear_arith)
            requires
                i < j,
                p > 0,
        ;
    }
}

/// A multiple of `2^q` less `2^q`, or with a multiple of `2^q` taken off, is still one.
proof fn lemma_multiple_less(a: nat, b: nat, q: nat)
    requires
        a % pow2(q) == 0,
        b % pow2(q) == 0,
        b <= a,
    ensures
        (a - b) as nat % pow2(q) == 0,
{
    lemma_pow2_pos(q);
    let p = pow2(q) as int;
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(a as int, p);
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(b as int, p);
    let (i, j) = (a as int / p, b as int / p);
    assert(a - b == (i - j) * p) by (nonlinear_arith)
        requires
            a == p * i,
            b == p * j,
    ;
    vstd::arithmetic::div_mod::lemma_mod_multiples_basic(i - j, p);
}

/// What rounding down at `2^s` gives a value less than `2^q` above (or below) a multiple z of `2^q`, where s is above q:
/// the quotient of z (one less below an exact multiple), the side of one half z's remainder lies on, and a nonzero
/// dropped part.
pub open spec fn near_scaled_down(z: nat, s: nat, above: bool) -> (nat, int, bool) {
    let (quotient, remainder, half) = (z / pow2(s), z % pow2(s), pow2((s - 1) as nat));
    if above {
        (
            quotient,
            if remainder >= half {
                1
            } else {
                -1
            },
            true,
        )
    } else if remainder == 0 {
        ((quotient - 1) as nat, 1, true)
    } else {
        (
            quotient,
            if remainder > half {
                1
            } else {
                -1
            },
            true,
        )
    }
}

/// Rounding down at `2^s`, s above q, a value less than `2^q` from a multiple z of `2^q` gives what
/// `near_scaled_down` says, whatever the distance.
proof fn lemma_scaled_down_near(z: nat, q: nat, s: nat, d: nat, above: bool)
    requires
        z % pow2(q) == 0,
        z >= pow2(q),
        q < s,
        0 < d < pow2(q),
    ensures
        scaled_down((if above {
            (z + d) as int
        } else {
            z - d
        }) as nat, -s) == near_scaled_down(z, s, above),
{
    let p = pow2(q);
    let divisor = pow2(s);
    let half = pow2((s - 1) as nat);
    lemma_pow2_pos(q);
    lemma_pow2_pos(s);
    lemma_pow2_adds((s - 1) as nat, 1);
    lemma2_to64();
    assert(divisor == 2 * half);
    lemma_power_is_multiple(s, q);
    lemma_power_is_multiple((s - 1) as nat, q);
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(z as int, divisor as int);
    vstd::arithmetic::div_mod::lemma_mod_pos_bound(z as int, divisor as int);
    let (quotient, remainder) = (z / divisor, z % divisor);
    assert(z == divisor * quotient + remainder);
    // The remainder is a multiple of 2^q too.
    assert(remainder % p == 0) by {
        assert(divisor * quotient % p == 0) by {
            vstd::arithmetic::div_mod::lemma_fundamental_div_mod(divisor as int, p as int);
            let u = divisor as int / p as int;
            assert(divisor * quotient == (u * quotient) * p) by (nonlinear_arith)
                requires
                    divisor == p * u,
            ;
            vstd::arithmetic::div_mod::lemma_mod_multiples_basic(u * quotient, p as int);
        }
        assert(divisor * quotient <= z) by (nonlinear_arith)
            requires
                z == divisor * quotient + remainder,
                remainder >= 0,
        ;
        lemma_multiple_less(z, (divisor * quotient) as nat, q);
    }
    assert(remainder + p <= divisor) by {
        lemma_multiples_apart(remainder, divisor, q);
    }
    let n = (if above {
        (z + d) as int
    } else {
        z - d
    }) as nat;
    if above {
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(n as int, divisor as int, quotient as int, (remainder
            + d) as int);
        if remainder < half {
            lemma_multiples_apart(remainder, half, q);
        }
    } else if remainder == 0 {
        assert(quotient >= 1) by (nonlinear_arith)
            requires
                z == divisor * quotient + remainder,
                remainder == 0,
                z >= p,
                p > 0,
        ;
        assert(n == divisor * (quotient - 1) + (divisor - d)) by (nonlinear_arith)
            requires
                n == z - d,
                z == divisor * quotient,
        ;
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(n as int, divisor as int, quotient - 1, divisor
            - d);
        assert(p <= half) by {
            if q < (s - 1) as nat {
                lemma_pow2_strictly_increases(q, (s - 1) as nat);
            }
        }
    } else {
        vstd::arithmetic::div_mod::lemma_small_mod(0, p);
        lemma_multiples_apart(0, remainder, q);
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(n as int, divisor as int, quotient as int, (remainder
            - d) as int);
        if remainder > half {
            lemma_multiples_apart(half, remainder, q);
        }
    }
}

/// Two values strictly on one side of the same multiple z of `2^q`, each less than `2^q` from it, round alike where z
/// less `2^q` reaches `2^(q + F + 1)`: both have z's place of their highest bit, or both the one below it, so FPRound's
/// last place lies at `2^(q+1)` or above for both, where they drop parts on the same side of one half.
pub proof fn lemma_rounded_near(
    sign: bool,
    z: nat,
    q: nat,
    d1: nat,
    d2: nat,
    above: bool,
    exp: int,
    precision: Precision,
    fpcr: u64,
)
    requires
        z % pow2(q) == 0,
        0 < d1 < pow2(q),
        0 < d2 < pow2(q),
        z >= pow2(q + fraction_width(precision) as nat + 1) + pow2(q),
    ensures
        rounded(sign, (if above {
            (z + d1) as int
        } else {
            z - d1
        }) as nat, exp, precision, fpcr) == rounded(sign, (if above {
            (z + d2) as int
        } else {
            z - d2
        }) as nat, exp, precision, fpcr),
{
    let f = fraction_width(precision) as nat;
    let p = pow2(q);
    let (n1, n2) = if above {
        ((z + d1) as nat, (z + d2) as nat)
    } else {
        ((z - d1) as nat, (z - d2) as nat)
    };
    lemma_pow2_pos(q);
    lemma_pow2_pos(q + f + 1);
    lemma_floor_log2_bounds(n1);
    let k = floor_log2(n1);
    assert(k >= q + f + 1) by {
        if k < q + f + 1 {
            if k + 1 < q + f + 1 {
                lemma_pow2_strictly_increases(k + 1, q + f + 1);
            }
        }
    }
    lemma_power_is_multiple(k, q);
    lemma_power_is_multiple(k + 1, q);
    if above {
        if pow2(k) > z {
            lemma_multiples_apart(z, pow2(k), q);
        }
        lemma_multiples_apart(z, pow2(k + 1), q);
    } else {
        lemma_multiples_apart(pow2(k), z, q);
        vstd::arithmetic::div_mod::lemma_mod_self_0(p as int);
        lemma_multiple_less(z, p, q);
        if ((z - p) as nat) < pow2(k + 1) {
            lemma_multiples_apart((z - p) as nat, pow2(k + 1), q);
        }
    }
    lemma_between(n2, k);
    // FPRound's scale is at least the exponent, so its last place lies at 2^(q+1) or above.
    let exponent = k + exp;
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
    let t = exp + fraction_width(precision) - scale;
    assert(-t >= q + 1);
    let s = (-t) as nat;
    lemma_scaled_down_near(z, q, s, d1, above);
    lemma_scaled_down_near(z, q, s, d2, above);
    assert(scaled_down(n1, t) == scaled_down(n2, t));
}

/// The zero an exact zero sum gives, as `rounded_sum` states.
fn to_zero_sum(precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == rounded_sum(0, 0, precision, fpcr),
{
    let (bits, _, _) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
    }
    // The planted bugs give -0 in every mode, or +0 toward minus infinity.
    (
        if ((fpcr >> ROUNDING_MODE_SHIFT) & 3 == 2 && !crate::planted::is(352)) || crate::planted::is(62) {
            1u64 << (bits - 1)
        } else {
            0
        },
        0,
    )
}

/// `2^a` is at most `2^b` for a at most b.
proof fn lemma_pow2_le(a: nat, b: nat)
    requires
        a <= b,
    ensures
        pow2(a) <= pow2(b),
{
    if a < b {
        lemma_pow2_strictly_increases(a, b);
    }
}

/// A number below `2^a` times `2^j` lies below `2^(a + j)`; one at least `2^a` times `2^j` is at least `2^(a + j)`.
proof fn lemma_scaled_bounds(m: nat, a: nat, j: nat)
    ensures
        m < pow2(a) ==> m * pow2(j) < pow2(a + j),
        m >= pow2(a) ==> m * pow2(j) >= pow2(a + j),
{
    lemma_pow2_adds(a, j);
    lemma_pow2_pos(j);
    if m < pow2(a) {
        vstd::arithmetic::mul::lemma_mul_strict_inequality(m as int, pow2(a) as int, pow2(j) as int);
    } else {
        vstd::arithmetic::mul::lemma_mul_inequality(pow2(a) as int, m as int, pow2(j) as int);
    }
}

/// A mantissa between `2^l` and `2^(l+1)` times `2^k` lies between `2^(l + k)` and `2^(l + k + 1)`.
proof fn lemma_top(g: u128, k: u32, l: nat)
    requires
        pow2(l as nat) <= g < pow2(l as nat + 1),
    ensures
        pow2(l as nat + k as nat) <= g as nat * pow2(k as nat) < pow2(l as nat + k as nat + 1),
{
    lemma_scaled_bounds(g as nat, l as nat, k as nat);
    lemma_scaled_bounds(g as nat, l as nat + 1, k as nat);
}

/// X's mantissa moved up to the sticky place fits in 112 bits: the place is X's lowest bit, or four bits under its
/// last place, F + 4 bits under its highest.
proof fn lemma_sticky_fits(gx: u128, kx: u32, lx: nat, place: nat, f: nat)
    requires
        pow2(lx as nat) <= gx < pow2(lx as nat + 1),
        gx < pow2(110),
        f <= 52,
        place <= kx,
        place == kx || place == lx + kx - f - 3,
    ensures
        kx - place < 128,
        gx as nat * pow2((kx - place) as nat) < pow2(112),
        gx << ((kx - place) as u128) == gx as nat * pow2((kx - place) as nat),
{
    lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    if place == kx {
        assert(gx as nat * pow2(0) == gx);
        lemma_pow2_strictly_increases(110, 112);
    } else {
        lemma_scaled_bounds(gx as nat, lx as nat + 1, (kx - place) as nat);
        lemma_pow2_le(lx as nat + 1 + (kx - place) as nat, 112);
    }
    lemma_pow2_strictly_increases(112, 128);
    vstd::bits::lemma_u128_shl_is_mul(gx, (kx - place) as u128);
}

/// Y's bits from the sticky place up, taken twice with one more, stay below X's mantissa there taken twice: X is more
/// than twice Y.
proof fn lemma_sticky_sizes(
    gx: u128,
    kx: u32,
    tx: int,
    gy: u128,
    ky: u32,
    ty: int,
    place: nat,
    xt: nat,
    shift: nat,
    high: nat,
)
    requires
        pow2(tx as nat) <= gx as nat * pow2(kx as nat),
        gy as nat * pow2(ky as nat) < pow2(ty as nat + 1),
        0 <= ty,
        ty + 2 <= tx,
        ky < place <= kx,
        shift == place - ky,
        xt == gx as nat * pow2((kx - place) as nat),
        xt < pow2(112),
        high == gy as nat / pow2(shift),
    ensures
        2 * high + 1 <= xt,
        2 * xt + 2 * high + 1 <= u128::MAX,
{
    let (x, y, p) = (gx as nat * pow2(kx as nat), gy as nat * pow2(ky as nat), pow2(place));
    lemma_pow2_adds((kx - place) as nat, place);
    lemma_pow2_adds(shift, ky as nat);
    lemma_pow2_pos(shift);
    lemma_pow2_pos(place);
    lemma_pow2_pos(ky as nat);
    assert(x == xt * p) by {
        vstd::arithmetic::mul::lemma_mul_is_associative(gx as int, pow2((kx - place) as nat) as int, p as int);
    }
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(gy as int, pow2(shift) as int);
    vstd::arithmetic::div_mod::lemma_mod_pos_bound(gy as int, pow2(shift) as int);
    assert(high * p <= y) by (nonlinear_arith)
        requires
            gy == pow2(shift) * high + gy as int % pow2(shift) as int,
            gy as int % pow2(shift) as int >= 0,
            p == pow2(shift) * pow2(ky as nat),
            y == gy * pow2(ky as nat),
            pow2(ky as nat) > 0,
    ;
    lemma_pow2_le(ty as nat + 1, (tx - 1) as nat);
    lemma_pow2_adds((tx - 1) as nat, 1);
    lemma2_to64();
    assert(2 * high * p < xt * p) by (nonlinear_arith)
        requires
            high * p <= y,
            y < pow2((tx - 1) as nat),
            pow2(tx as nat) == 2 * pow2((tx - 1) as nat),
            pow2(tx as nat) <= x,
            x == xt * p,
    ;
    assert(2 * high < xt) by (nonlinear_arith)
        requires
            2 * high * p < xt * p,
            p > 0,
    ;
    vstd::arithmetic::power2::lemma2_to64_rest();
    lemma_pow2_strictly_increases(112, 126);
    lemma_pow2_strictly_increases(126, 128);
    lemma_pow2_adds(126, 1);
    lemma_pow2_adds(127, 1);
    vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
}

/// The exact sum of X and Y, which lies above half of X, rounds as X with Y's bits from the sticky place up and a
/// sticky bit at half that place, `m * 2^(place - 1)`, does.
proof fn lemma_sticky_rounds(
    nx: bool,
    gx: u128,
    kx: u32,
    tx: int,
    ny: bool,
    gy: u128,
    ky: u32,
    ty: int,
    place: nat,
    xt: nat,
    shift: nat,
    high: nat,
    low: bool,
    m: nat,
    exp: int,
    precision: Precision,
    fpcr: u64,
)
    requires
        pow2(tx as nat) <= gx as nat * pow2(kx as nat),
        gy as nat * pow2(ky as nat) < pow2(ty as nat + 1),
        0 <= ty,
        ty + 2 <= tx,
        ky < place <= kx,
        place + fraction_width(precision) + 3 <= tx,
        shift == place - ky,
        xt == gx as nat * pow2((kx - place) as nat),
        high == gy as nat / pow2(shift),
        2 * high + 1 <= xt,
        low == (gy as nat % pow2(shift) != 0),
        m == if nx == ny {
            2 * xt + 2 * high + if low { 1nat } else { 0nat }
        } else {
            (2 * xt - 2 * high - if low { 1nat } else { 0nat }) as nat
        },
    ensures
        m >= 1,
        rounded_sum(
            signed(nx, gx as nat * pow2(kx as nat)) + signed(ny, gy as nat * pow2(ky as nat)),
            exp,
            precision,
            fpcr,
        ) == rounded(nx, m, exp + place - 1, precision, fpcr),
{
    let f = fraction_width(precision) as nat;
    let (x, y, p, h) = (gx as nat * pow2(kx as nat), gy as nat * pow2(ky as nat), pow2(place), pow2((place - 1) as nat));
    let lo = gy as nat % pow2(shift);
    lemma2_to64();
    lemma_pow2_adds((kx - place) as nat, place);
    lemma_pow2_adds(shift, ky as nat);
    lemma_pow2_adds((place - 1) as nat, 1);
    lemma_pow2_pos(shift);
    lemma_pow2_pos(place);
    lemma_pow2_pos(ky as nat);
    assert(x == xt * p) by {
        vstd::arithmetic::mul::lemma_mul_is_associative(gx as int, pow2((kx - place) as nat) as int, p as int);
    }
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(gy as int, pow2(shift) as int);
    vstd::arithmetic::div_mod::lemma_mod_pos_bound(gy as int, pow2(shift) as int);
    let yl = lo * pow2(ky as nat);
    assert(y == high * p + yl && yl < p && (yl == 0 <==> lo == 0)) by (nonlinear_arith)
        requires
            gy == pow2(shift) * high + lo,
            lo < pow2(shift),
            p == pow2(shift) * pow2(ky as nat),
            y == gy * pow2(ky as nat),
            yl == lo * pow2(ky as nat),
            pow2(ky as nat) > 0,
    ;
    assert(p == 2 * h);
    let w: nat = if nx == ny {
        xt + high
    } else {
        (xt - high) as nat
    };
    let z = w * p;
    let sticky: nat = if low {
        1
    } else {
        0
    };
    assert(m * h == if nx == ny {
        (z + sticky * h) as int
    } else {
        z - sticky * h
    }) by (nonlinear_arith)
        requires
            p == 2 * h,
            z == w * p,
            w == if nx == ny {
                (xt + high) as int
            } else {
                xt - high
            },
            m == if nx == ny {
                (2 * xt + 2 * high + sticky) as int
            } else {
                2 * xt - 2 * high - sticky
            },
    ;
    // X lies above twice Y, so the sum takes X's sign and lies above 2^(tx - 1).
    lemma_pow2_le(ty as nat + 1, (tx - 1) as nat);
    lemma_pow2_adds((tx - 1) as nat, 1);
    assert(z % p == 0) by {
        vstd::arithmetic::div_mod::lemma_mod_multiples_basic(w as int, p as int);
    }
    assert(z == if nx == ny {
        (x + high * p) as int
    } else {
        x - high * p
    }) by (nonlinear_arith)
        requires
            z == w * p,
            x == xt * p,
            w == if nx == ny {
                (xt + high) as int
            } else {
                xt - high
            },
            high <= xt,
    ;
    let magnitude: nat = if nx == ny {
        x + y
    } else {
        (x - y) as nat
    };
    assert(magnitude == if nx == ny {
        (z + yl) as int
    } else {
        z - yl
    });
    assert(z >= pow2((tx - 1) as nat));
    lemma_pow2_le(place + f + 1, (tx - 2) as nat);
    lemma_pow2_le(place, (tx - 2) as nat);
    lemma_pow2_adds((tx - 2) as nat, 1);
    assert(z >= pow2(place + f + 1) + p);
    assert(m >= 1) by (nonlinear_arith)
        requires
            2 * high + 1 <= xt,
            m == if nx == ny {
                (2 * xt + 2 * high + sticky) as int
            } else {
                2 * xt - 2 * high - sticky
            },
            sticky <= 1,
    ;
    let value = signed(nx, x) + signed(ny, y);
    assert(value != 0 && (value < 0) == nx && (if value < 0 {
        -value
    } else {
        value
    }) == magnitude);
    lemma_rounded_scales(nx, m, (place - 1) as nat, exp, precision, fpcr, false, false);
    assert(rounded(nx, m * h, exp, precision, fpcr) == rounded(nx, m, exp + place - 1, precision, fpcr));
    let exact = (if nx == ny {
        (z + yl) as int
    } else {
        z - yl
    }) as nat;
    let near = (if nx == ny {
        (z + h) as int
    } else {
        z - h
    }) as nat;
    assert(exact == magnitude);
    if low {
        assert(sticky == 1);
        assert(m * h == near);
        assert(0 < yl < p);
        assert(0 < h < p);
        lemma_rounded_near(nx, z, place, yl, h, nx == ny, exp, precision, fpcr);
        assert(rounded(nx, exact, exp, precision, fpcr) == rounded(nx, near, exp, precision, fpcr));
    } else {
        assert(yl == 0);
        assert(m * h == magnitude);
    }
    assert(rounded(nx, magnitude, exp, precision, fpcr) == rounded(nx, m * h, exp, precision, fpcr));
    assert(rounded_sum(value, exp, precision, fpcr) == rounded(nx, magnitude, exp, precision, fpcr));
}

/// Where the sum is exact, X and Y from the lower of their lowest bits fit in 112 bits: Y lies close below X, or X's
/// lowest bit lies at most F + 4 bits under its highest, or Y has no bit below the sticky place.
proof fn lemma_exact_fits(
    gx: u128,
    kx: u32,
    lx: nat,
    tx: int,
    gy: u128,
    ky: u32,
    ly: nat,
    ty: int,
    e0: nat,
    t: int,
    f: nat,
)
    requires
        pow2(lx as nat) <= gx < pow2(lx as nat + 1),
        pow2(ly as nat) <= gy < pow2(ly as nat + 1),
        lx < 110,
        ly < 110,
        tx == lx + kx,
        ty == ly + ky,
        ty <= tx,
        f <= 52,
        t == if (kx as int) < tx - f - 3 {
            kx as int
        } else {
            tx - f - 3
        },
        !(ty + 2 <= tx && (ky as int) < t),
        e0 == if kx < ky {
            kx
        } else {
            ky
        },
    ensures
        kx - e0 < 128,
        ky - e0 < 128,
        gx as nat * pow2((kx - e0) as nat) < pow2(112),
        gy as nat * pow2((ky - e0) as nat) < pow2(112),
{
    lemma2_to64();
    lemma_scaled_bounds(gx as nat, lx as nat + 1, (kx - e0) as nat);
    lemma_scaled_bounds(gy as nat, ly as nat + 1, (ky - e0) as nat);
    if e0 == kx {
        lemma_pow2_le(lx as nat + 1, 112);
        lemma_pow2_le(ly as nat + 1 + (ky - e0) as nat, 112);
    } else {
        lemma_pow2_le(ly as nat + 1, 112);
        lemma_pow2_le(lx as nat + 1 + (kx - e0) as nat, 112);
    }
}

/// The exact sum, from the lower of the two lowest bits, is the magnitude with its sign times `2^e0`.
proof fn lemma_exact_sum(
    nx: bool,
    gx: nat,
    kx: nat,
    ny: bool,
    gy: nat,
    ky: nat,
    e0: nat,
    ax: nat,
    ay: nat,
    negative: bool,
    magnitude: nat,
)
    requires
        e0 <= kx,
        e0 <= ky,
        ax == gx * pow2((kx - e0) as nat),
        ay == gy * pow2((ky - e0) as nat),
        (negative, magnitude) == if nx == ny {
            (nx, ax + ay)
        } else if ax >= ay {
            (nx, (ax - ay) as nat)
        } else {
            (ny, (ay - ax) as nat)
        },
    ensures
        signed(nx, gx * pow2(kx)) + signed(ny, gy * pow2(ky)) == signed(negative, magnitude * pow2(e0)),
{
    lemma_pow2_adds((kx - e0) as nat, e0);
    lemma_pow2_adds((ky - e0) as nat, e0);
    let q = pow2(e0);
    assert(gx * pow2(kx) == ax * q) by {
        vstd::arithmetic::mul::lemma_mul_is_associative(gx as int, pow2((kx - e0) as nat) as int, q as int);
    }
    assert(gy * pow2(ky) == ay * q) by {
        vstd::arithmetic::mul::lemma_mul_is_associative(gy as int, pow2((ky - e0) as nat) as int, q as int);
    }
    assert(signed(nx, ax * q) + signed(ny, ay * q) == signed(negative, magnitude * q)) by (nonlinear_arith)
        requires
            (negative, magnitude) == if nx == ny {
                (nx, ax + ay)
            } else if ax >= ay {
                (nx, (ax - ay) as nat)
            } else {
                (ny, (ay - ax) as nat)
            },
    {
        if nx == ny {
            vstd::arithmetic::mul::lemma_mul_is_distributive_add_other_way(q as int, ax as int, ay as int);
        } else if ax >= ay {
            vstd::arithmetic::mul::lemma_mul_is_distributive_sub_other_way(q as int, ax as int, ay as int);
        } else {
            vstd::arithmetic::mul::lemma_mul_is_distributive_sub_other_way(q as int, ay as int, ax as int);
        }
    }
}

/// A value `(-1)^negative * mantissa * 2^exponent`.
#[derive(Clone, Copy)]
pub struct Term {
    pub negative: bool,
    pub mantissa: u128,
    pub exponent: u32,
}

impl Term {
    /// The value, signed.
    pub open spec fn value(self) -> int {
        signed(self.negative, self.mantissa as nat * pow2(self.exponent as nat))
    }

    /// The place of the value's highest bit, for a nonzero mantissa.
    pub open spec fn top(self) -> int {
        floor_log2(self.mantissa as nat) + self.exponent
    }
}

/// The sum where Y lies below half of X and has bits below the sticky place: X with Y's bits from that place up and a
/// sticky bit half a place below, `m * 2^(place - 1)`, rounds as the exact sum does.
fn to_sticky_sum(x: Term, y: Term, place: u32, exp: i64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        1 <= x.mantissa < pow2(110),
        1 <= y.mantissa < pow2(110),
        y.top() + 2 <= x.top(),
        y.exponent < place <= x.exponent,
        place == x.exponent || place == x.top() - fraction_width(precision) - 3,
        place + fraction_width(precision) + 3 <= x.top(),
        x.exponent < 0x4000,
        -0x8000 <= exp <= 0x8000,
        !(precision is BFloat16),
    ensures
        result == rounded_sum(x.value() + y.value(), exp as int, precision, fpcr),
{
    let (gx, kx, gy, ky) = (x.mantissa, x.exponent, y.mantissa, y.exponent);
    let ghost lx = floor_log2(gx as nat);
    let ghost ly = floor_log2(gy as nat);
    proof {
        lemma_floor_log2_bounds(gx as nat);
        lemma_floor_log2_bounds(gy as nat);
        lemma_top(gx, kx, lx);
        lemma_top(gy, ky, ly);
        lemma_sticky_fits(gx, kx, lx, place as nat, fraction_width(precision) as nat);
    }
    let xt = gx << ((kx - place) as u128);
    let shift = place - ky;
    let (high, low) = if shift >= 110 {
        proof {
            lemma_pow2_le(110, shift as nat);
            lemma_pow2_pos(shift as nat);
            vstd::arithmetic::div_mod::lemma_basic_div(gy as int, pow2(shift as nat) as int);
            vstd::arithmetic::div_mod::lemma_small_mod(gy as nat, pow2(shift as nat));
        }
        (0u128, true)
    } else {
        proof {
            lemma_pow2_strictly_increases(shift as nat, 128);
            vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
            assert(1 * pow2(shift as nat) == pow2(shift as nat));
            vstd::bits::lemma_u128_shl_is_mul(1, shift as u128);
            lemma_pow2_pos(shift as nat);
            vstd::bits::lemma_u128_shr_is_div(gy, shift as u128);
            vstd::bits::lemma_u128_low_bits_mask_is_mod(gy, shift as nat);
            assert(1u128 << (shift as u128) >= 1);
            assert(((1u128 << (shift as u128)) - 1) as u128 == vstd::bits::low_bits_mask(shift as nat) as u128);
        }
        (gy >> (shift as u128), gy & ((1u128 << (shift as u128)) - 1) != 0)
    };
    proof {
        lemma_sticky_sizes(gx, kx, x.top(), gy, ky, y.top(), place as nat, xt as nat, shift as nat, high as nat);
    }
    let sticky: u128 = if low {
        1
    } else {
        0
    };
    let m = if x.negative == y.negative {
        2 * xt + 2 * high + sticky
    } else {
        2 * xt - 2 * high - sticky
    };
    proof {
        lemma_sticky_rounds(x.negative, gx, kx, x.top(), y.negative, gy, ky, y.top(), place as nat, xt as nat, shift as nat,
            high as nat, low, m as nat, exp as int, precision, fpcr);
    }
    to_rounded(x.negative, m, exp + place as i64 - 1, precision, fpcr)
}

/// The exact sum, from e0, the lower of the two lowest bits, where both values from there fit in 112 bits.
fn to_exact_sum(x: Term, y: Term, e0: u32, exp: i64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        e0 <= x.exponent,
        e0 <= y.exponent,
        e0 < 0x4000,
        x.exponent - e0 < 128,
        y.exponent - e0 < 128,
        x.mantissa as nat * pow2((x.exponent - e0) as nat) < pow2(112),
        y.mantissa as nat * pow2((y.exponent - e0) as nat) < pow2(112),
        -0x8000 <= exp <= 0x8000,
        !(precision is BFloat16),
    ensures
        result == rounded_sum(x.value() + y.value(), exp as int, precision, fpcr),
{
    let (gx, kx, gy, ky) = (x.mantissa, x.exponent, y.mantissa, y.exponent);
    proof {
        lemma2_to64();
        lemma_pow2_strictly_increases(112, 127);
        lemma_pow2_strictly_increases(127, 128);
        lemma_pow2_adds(112, 1);
        lemma_pow2_le(113, 127);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
        vstd::bits::lemma_u128_shl_is_mul(gx, (kx - e0) as u128);
        vstd::bits::lemma_u128_shl_is_mul(gy, (ky - e0) as u128);
    }
    let ax = gx << ((kx - e0) as u128);
    let ay = gy << ((ky - e0) as u128);
    let (negative, magnitude) = if x.negative == y.negative {
        (x.negative, ax + ay)
    } else if ax >= ay {
        (x.negative, ax - ay)
    } else {
        (y.negative, ay - ax)
    };
    proof {
        lemma_exact_sum(x.negative, gx as nat, kx as nat, y.negative, gy as nat, ky as nat, e0 as nat, ax as nat, ay as nat,
            negative, magnitude as nat);
    }
    if magnitude == 0 {
        return to_zero_sum(precision, fpcr);
    }
    proof {
        lemma_pow2_pos(e0 as nat);
        assert(magnitude * pow2(e0 as nat) >= 1) by (nonlinear_arith)
            requires
                magnitude >= 1,
                pow2(e0 as nat) >= 1,
        ;
        lemma_rounded_scales(negative, magnitude as nat, e0 as nat, exp as int, precision, fpcr, false, false);
    }
    to_rounded(negative, magnitude, exp + e0 as i64, precision, fpcr)
}

/// FPAdd's and FPMulAdd's result of the exact sum of the two values times `2^exp`, as `rounded_sum` states.
pub fn to_rounded_sum(x: Term, y: Term, exp: i64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        x.mantissa < pow2(110),
        y.mantissa < pow2(110),
        x.exponent < 0x4000,
        y.exponent < 0x4000,
        -0x8000 <= exp <= 0x8000,
        !(precision is BFloat16),
    ensures
        result == rounded_sum(x.value() + y.value(), exp as int, precision, fpcr),
{
    proof {
        lemma_pow2_pos(x.exponent as nat);
        lemma_pow2_pos(y.exponent as nat);
        assert(0 * pow2(x.exponent as nat) == 0 && 0 * pow2(y.exponent as nat) == 0);
    }
    if x.mantissa == 0 || y.mantissa == 0 {
        // One value alone, or none.
        let alone = if x.mantissa == 0 {
            y
        } else {
            x
        };
        if alone.mantissa == 0 {
            return to_zero_sum(precision, fpcr);
        }
        proof {
            assert(alone.mantissa * pow2(alone.exponent as nat) >= 1) by (nonlinear_arith)
                requires
                    alone.mantissa >= 1,
                    pow2(alone.exponent as nat) >= 1,
            ;
            lemma_rounded_scales(
                alone.negative,
                alone.mantissa as nat,
                alone.exponent as nat,
                exp as int,
                precision,
                fpcr,
                false,
                false,
            );
        }
        return to_rounded(alone.negative, alone.mantissa, exp + alone.exponent as i64, precision, fpcr);
    }
    let log_x = to_floor_log2(x.mantissa);
    let log_y = to_floor_log2(y.mantissa);
    proof {
        if log_x >= 110 {
            lemma_pow2_le(110, log_x as nat);
        }
        if log_y >= 110 {
            lemma_pow2_le(110, log_y as nat);
        }
    }
    let top_x = log_x as i64 + x.exponent as i64;
    let top_y = log_y as i64 + y.exponent as i64;
    // X is the value whose highest bit lies higher.
    let (big, small, top_big, top_small) = if top_x >= top_y {
        (x, y, top_x, top_y)
    } else {
        (y, x, top_y, top_x)
    };
    let (_, f, _) = crate::floating_point::unrounded::to_widths(precision);
    proof {
        crate::floating_point::unrounded::lemma_widths(precision);
        lemma_top(big.mantissa, big.exponent, floor_log2(big.mantissa as nat));
        lemma_top(small.mantissa, small.exponent, floor_log2(small.mantissa as nat));
    }
    // The place four bits under X's last place, or X's own lowest bit where that lies higher.
    let below = top_big - f as i64 - 3;
    let t: i64 = if (big.exponent as i64) < below {
        big.exponent as i64
    } else {
        below
    };
    if top_small + 2 <= top_big && (small.exponent as i64) < t {
        to_sticky_sum(big, small, t as u32, exp, precision, fpcr)
    } else {
        let e0 = if big.exponent < small.exponent {
            big.exponent
        } else {
            small.exponent
        };
        proof {
            lemma_exact_fits(big.mantissa, big.exponent, floor_log2(big.mantissa as nat), top_big as int, small.mantissa,
                small.exponent, floor_log2(small.mantissa as nat), top_small as int, e0 as nat, t as int, f as nat);
        }
        to_exact_sum(big, small, e0, exp, precision, fpcr)
    }
}

} // verus!

#[cfg(test)]
#[path = "sum_tests.rs"]
mod tests;
