//! The conversions of a scalar floating-point value to an integer or a fixed-point value in a general-purpose register,
//! as Arm's pseudocode gives them with FPCR.AH clear:
//! [FCVTZS (scalar, integer)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTZS--scalar--integer---Floating-point-convert-to-signed-integer--rounding-toward-zero--scalar--),
//! [FCVTZS (scalar, fixed-point)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTZS--scalar--fixed-point---Floating-point-convert-to-signed-fixed-point--rounding-toward-zero--scalar--),
//! FCVTZU and the forms of FCVTNS, FCVTNU, FCVTPS, FCVTPU, FCVTMS, FCVTMU, FCVTAS and FCVTAU, each in its own rounding,
//! with the [FPToFixed](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPToFixed.5)
//! they use.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2};
use vstd::prelude::*;

use crate::Processor;
use crate::encoding::{RD, RN};
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{is_refused_scale, lemma_scaled_down_scales};
use crate::floating_point::arithmetic::{SCALE, SIXTY_FOUR, to_mantissa, to_minimum};
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::{minimum_exponent, rounding_mode, scaled_down};
use crate::floating_point::unrounded::{FTYPE, FloatingPointType, to_register_bits, to_unpacked_type, to_widths};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    exponent_field, fraction_field, fraction_width, ftype_precision, is_nan, is_stated_control, lemma_widths,
    raises_input_denormal, register_bits, scaled_magnitude, sign_bit, unpacked_type,
};
use crate::floating_point::{
    ALTERNATE_HANDLING, FloatingPointOperation, INEXACT, INPUT_DENORMAL, INVALID_OPERATION, Precision,
    ROUNDING_MODE_SHIFT, Rounding, TRAP_ENABLES,
};

verus! {

/// FPRoundingMode: FPCR.RMode's rounding, 00 to nearest with ties to even, 01 toward plus infinity, 10 toward minus
/// infinity, 11 toward zero.
pub open spec fn control_rounding(fpcr: u64) -> Rounding {
    let rmode = rounding_mode(fpcr);
    if rmode == 0 {
        Rounding::TiesToEven
    } else if rmode == 1 {
        Rounding::TowardPlusInfinity
    } else if rmode == 2 {
        Rounding::TowardMinusInfinity
    } else {
        Rounding::TowardZero
    }
}

/// Whether FPToFixed's rounding makes the magnitude one more than `RoundDown` of it, for a value of the sign whose
/// dropped part compares with one half as `half` says: to nearest with ties to even where above one half or one half
/// with the magnitude odd; toward plus infinity a positive inexact value; toward minus infinity a negative one; never
/// toward zero; to nearest with ties away where at least one half.
pub open spec fn rounds_magnitude_up(rounding: Rounding, sign: bool, odd: bool, half: int, inexact: bool) -> bool {
    match rounding {
        Rounding::TiesToEven => half > 0 || (half == 0 && odd),
        Rounding::TowardPlusInfinity => inexact && !sign,
        Rounding::TowardMinusInfinity => inexact && sign,
        Rounding::TowardZero => false,
        Rounding::TiesAway => half >= 0,
    }
}

/// SatQ of the whole number `(-1)^sign * magnitude` into `width` bits, signed or not: its bits, two's complement for a
/// negative one, and whether it saturated, to the largest or smallest value of the width.
pub open spec fn saturated(sign: bool, magnitude: nat, width: nat, unsigned: bool) -> (u64, bool) {
    if unsigned {
        if sign && magnitude > 0 {
            (0, true)
        } else if magnitude >= pow2(width) {
            ((pow2(width) - 1) as u64, true)
        } else {
            (magnitude as u64, false)
        }
    } else if !sign && magnitude >= pow2((width - 1) as nat) {
        ((pow2((width - 1) as nat) - 1) as u64, true)
    } else if sign && magnitude > pow2((width - 1) as nat) {
        (pow2((width - 1) as nat) as u64, true)
    } else if sign && magnitude > 0 {
        ((pow2(width) - magnitude) as u64, false)
    } else {
        (magnitude as u64, false)
    }
}

/// FPToFixed of the operand with `fbits` fraction bits into `width` bits in the rounding: its bits and the FPSR flags it
/// raises. FPUnpack may raise Input Denormal; then a NaN gives zero and Invalid Operation; an infinity the saturated
/// value of its sign and Invalid Operation; a zero zero; any other value `RoundDown` of its magnitude times `2^fbits`,
/// made one more as the rounding says, saturated, with Invalid Operation where it saturated and else Inexact where
/// inexact.
pub open spec fn fixed(op: u64, precision: Precision, fbits: nat, unsigned: bool, rounding: Rounding, width: nat, fpcr: u64) -> (u64, u64) {
    let fptype = unpacked_type(op, precision, fpcr);
    let denormal = if raises_input_denormal(op, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign = op & sign_bit(precision) != 0;
    let (result, raised) = if is_nan(fptype) {
        (0, INVALID_OPERATION)
    } else if fptype is Infinity {
        (saturated(sign, pow2(width), width, unsigned).0, INVALID_OPERATION)
    } else if fptype is Zero {
        (0, 0)
    } else {
        let (down, half, inexact) = scaled_down(
            scaled_magnitude(op, precision),
            minimum_exponent(precision) - fraction_width(precision) + fbits,
        );
        let magnitude = if rounds_magnitude_up(rounding, sign, down % 2 == 1, half, inexact) {
            down + 1
        } else {
            down
        };
        let (bits, overflow) = saturated(sign, magnitude, width, unsigned);
        (
            bits,
            if overflow {
                INVALID_OPERATION
            } else if inexact {
                INEXACT
            } else {
                0
            },
        )
    };
    (result, raised | denormal)
}

/// The step of a conversion in the rounding (none for FPCR's), signed or not, to an integer or a fixed-point value: Rd
/// written with FPToFixed of `V[n]`, of the precision ftype names, into a W register (sf clear) or an X register, with
/// `64 - UInt(scale)` fraction bits for a fixed-point form; and FPSR after.
pub open spec fn fixed_result<L>(
    processor: Processor<L>,
    word: u32,
    rounding: Option<Rounding>,
    unsigned: bool,
    fixed_point: bool,
    precision: Precision,
) -> ((u32, u64), u64) {
    let fpcr = processor.floating_point_control;
    let (result, raised) = fixed(
        register_bits(processor, RN.value(word), precision),
        precision,
        if fixed_point {
            (64 - SCALE.value(word)) as nat
        } else {
            0
        },
        unsigned,
        match rounding {
            Some(rounding) => rounding,
            None => control_rounding(fpcr),
        },
        if SIXTY_FOUR.value(word) == 1 {
            64
        } else {
            32
        },
        fpcr,
    );
    ((RD.value(word) as u32, result), processor.floating_point_status | raised)
}

/// What the instruction does with the word: none for an operation not of this file; inside, none (UNDEFINED) for ftype
/// 10 and for a fixed-point form into a W register with scale<5> clear, else none where FPCR's FEAT_AFP fields or trap
/// enables are set (no step stated), else its step.
pub open spec fn fixed_effect<L>(processor: Processor<L>, word: u32, operation: FloatingPointOperation) -> Option<
    Option<Option<((u32, u64), u64)>>,
> {
    match operation {
        FloatingPointOperation::ConvertToInteger { rounding, unsigned, fixed_point } => Some(
            match ftype_precision(FTYPE.value(word)) {
                None => None,
                Some(_) if is_refused_scale(operation, word) => None,
                Some(precision) => Some(
                    if is_stated_control(processor.floating_point_control) {
                        Some(fixed_result(processor, word, rounding, unsigned, fixed_point, precision))
                    } else {
                        None
                    },
                ),
            },
        ),
        _ => None,
    }
}

/// Any magnitude from `2^64` up saturates as `2^64` does, into 32 or 64 bits.
proof fn lemma_saturated_beyond(sign: bool, magnitude: nat, width: nat, unsigned: bool)
    requires
        width == 32 || width == 64,
        magnitude >= pow2(64),
    ensures
        saturated(sign, magnitude, width, unsigned) == saturated(sign, pow2(64), width, unsigned),
{
    lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
}

/// SatQ, as `saturated` states.
fn to_saturated(sign: bool, magnitude: u128, width: u32, unsigned: bool) -> (result: (u64, bool))
    requires
        width == 32 || width == 64,
        magnitude <= pow2(64),
    ensures
        result == saturated(sign, magnitude as nat, width as nat, unsigned),
{
    proof {
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        vstd::bits::lemma_u128_shl_is_mul(1, width as u128);
        vstd::bits::lemma_u128_shl_is_mul(1, (width - 1) as u128);
    }
    let limit: u128 = 1u128 << width;
    let half: u128 = 1u128 << (width - 1);
    if unsigned {
        // The planted bugs give a negative value 0 without saturating, and saturate a negative one to all ones.
        if sign && magnitude > 0 && (crate::planted::is(75) || crate::planted::is(355)) {
            (0, false)
        } else if sign && magnitude > 0 && crate::planted::is(476) {
            ((limit - 1) as u64, true)
        } else if sign && magnitude > 0 {
            (0, true)
        } else if magnitude >= limit {
            ((limit - 1) as u64, true)
        } else {
            (magnitude as u64, false)
        }
    } else if !sign && magnitude >= half {
        // The planted bug saturates one past the largest value.
        (
            if crate::planted::is(475) {
                half as u64
            } else {
                (half - 1) as u64
            },
            true,
        )
    } else if sign && magnitude > half {
        (half as u64, true)
    } else if sign && magnitude > 0 {
        ((limit - magnitude) as u64, false)
    } else {
        (magnitude as u64, false)
    }
}

/// `RoundDown(m * 2^t)`, its dropped part against one half and whether that part is nonzero, as `scaled_down` states,
/// for a mantissa below `2^53` and t below 64, so that the result lies below `2^117`.
fn to_scaled_down_whole(m: u64, t: i64) -> (result: (u128, i8, bool))
    requires
        1 <= m < pow2(53),
        t < 64,
    ensures
        result.0 as nat == scaled_down(m as nat, t as int).0,
        result.1 as int == scaled_down(m as nat, t as int).1,
        result.2 == scaled_down(m as nat, t as int).2,
        result.0 < pow2(117),
{
    proof {
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        lemma_pow2_strictly_increases(53, 128);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
    }
    if t >= 0 {
        let shift = t as u128;
        proof {
            lemma_pow2_pos(shift as nat);
            vstd::arithmetic::power2::lemma_pow2_adds(53, shift as nat);
            if shift < 64 {
                lemma_pow2_strictly_increases(shift as nat, 64);
            }
            assert(m * pow2(shift as nat) < pow2(53) * pow2(64)) by (nonlinear_arith)
                requires
                    m < pow2(53),
                    pow2(shift as nat) <= pow2(64),
                    pow2(shift as nat) > 0,
            ;
            vstd::arithmetic::power2::lemma_pow2_adds(53, 64);
            lemma_pow2_strictly_increases(117, 128);
            vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
            vstd::bits::lemma_u128_shl_is_mul(m as u128, shift);
        }
        ((m as u128) << shift, -1, false)
    } else if t <= -128 {
        let ghost s = (-t) as nat;
        proof {
            // The whole of m is dropped, and m lies below half of 2^s.
            lemma_pow2_strictly_increases(53, (s - 1) as nat);
            vstd::arithmetic::power2::lemma_pow2_adds((s - 1) as nat, 1);
            vstd::arithmetic::div_mod::lemma_basic_div(m as int, pow2(s) as int);
            vstd::arithmetic::div_mod::lemma_small_mod(m as nat, pow2(s));
            lemma_pow2_strictly_increases(117, 128);
            lemma_pow2_pos(117);
        }
        (0, -1, true)
    } else {
        let s = (-t) as u128;
        proof {
            vstd::bits::lemma_u128_shr_is_div(m as u128, s);
            vstd::bits::lemma_u128_low_bits_mask_is_mod(m as u128, s as nat);
            lemma_pow2_strictly_increases(s as nat, 128);
            lemma_pow2_strictly_increases((s - 1) as nat, 128);
            vstd::bits::lemma_u128_shl_is_mul(1, s);
            vstd::bits::lemma_u128_shl_is_mul(1, (s - 1) as u128);
            vstd::arithmetic::power2::lemma_pow2_adds((s - 1) as nat, 1);
            lemma_pow2_pos(s as nat);
            assert(((1u128 << s) - 1) as u128 == vstd::bits::low_bits_mask(s as nat) as u128);
            vstd::arithmetic::div_mod::lemma_div_is_ordered_by_denominator(m as int, 1, pow2(s as nat) as int);
            lemma_pow2_strictly_increases(53, 117);
            vstd::arithmetic::div_mod::lemma_mod_pos_bound(m as int, pow2(s as nat) as int);
        }
        let quotient = (m as u128) >> s;
        let dropped = (m as u128) & ((1u128 << s) - 1);
        let half = 1u128 << (s - 1);
        let compared: i8 = if dropped < half {
            -1
        } else if dropped == half {
            0
        } else {
            1
        };
        (quotient, compared, dropped != 0)
    }
}

/// FPToFixed, as `fixed` states.
pub fn to_fixed(op: u64, precision: Precision, fbits: u32, unsigned: bool, rounding: Rounding, width: u32, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
        width == 32 || width == 64,
        fbits <= 64,
    ensures
        result == fixed(op, precision, fbits as nat, unsigned, rounding, width as nat, fpcr),
{
    let (fptype, raises) = to_unpacked_type(op, precision, fpcr);
    let denormal = if raises {
        INPUT_DENORMAL
    } else {
        0
    };
    let (bits, f, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
    }
    let sign = op & (1u64 << (bits - 1)) != 0;
    let (result, raised) = match fptype {
        FloatingPointType::QuietNaN | FloatingPointType::SignalingNaN => {
            // The planted bug gives a NaN the most negative integer.
            (
                if crate::planted::is(74) && !unsigned {
                    1u64 << (width - 1)
                } else {
                    0
                },
                INVALID_OPERATION,
            )
        },
        FloatingPointType::Infinity => {
            proof {
                vstd::bits::lemma_u128_shl_is_mul(1, width as u128);
                if width == 32 {
                    lemma_pow2_strictly_increases(32, 64);
                }
            }
            let (saturation, _) = to_saturated(sign, 1u128 << width, width, unsigned);
            (saturation, INVALID_OPERATION)
        },
        FloatingPointType::Zero => (0, 0),
        FloatingPointType::Nonzero | FloatingPointType::Denormal => {
            proof {
                // A zero exponent and fraction unpack as Zero.
                if exponent_field(op, precision) == 0 && fraction_field(op, precision) == 0 {
                    assert(unpacked_type(op, precision, fpcr) is Zero);
                }
            }
            let (m, k) = to_mantissa(op, precision);
            let minimum = to_minimum(precision);
            // The planted bug divides by 2^fbits instead of multiplying.
            let scale = if crate::planted::is(326) {
                -(fbits as i64)
            } else {
                fbits as i64
            };
            let t: i64 = k as i64 + minimum - f as i64 + scale;
            proof {
                if f as nat + 1 < 53 {
                    lemma_pow2_strictly_increases(f as nat + 1, 53);
                }
                lemma_scaled_down_scales(
                    m as nat,
                    k as nat,
                    minimum_exponent(precision) - fraction_width(precision) + fbits,
                );
            }
            // The planted bugs round ties to even for ties away, toward zero for toward minus infinity, and ties away
            // for ties to even.
            let rounding = if crate::planted::is(76) && matches!(rounding, Rounding::TiesAway) {
                Rounding::TiesToEven
            } else if crate::planted::is(324) && matches!(rounding, Rounding::TowardMinusInfinity) {
                Rounding::TowardZero
            } else if crate::planted::is(322) && matches!(rounding, Rounding::TiesToEven) {
                Rounding::TiesAway
            } else {
                rounding
            };
            if t >= 64 {
                proof {
                    // The magnitude is at least m * 2^64.
                    let down = scaled_down(m as nat, t as int).0;
                    lemma_pow2_pos(t as nat);
                    if t > 64 {
                        lemma_pow2_strictly_increases(64, t as nat);
                    }
                    assert(down >= pow2(64)) by (nonlinear_arith)
                        requires
                            down == m * pow2(t as nat),
                            m >= 1,
                            pow2(t as nat) >= pow2(64),
                    ;
                    lemma_saturated_beyond(sign, down, width as nat, unsigned);
                    lemma_saturated_beyond(sign, down + 1, width as nat, unsigned);
                    vstd::bits::lemma_u128_shl_is_mul(1, 64);
                }
                // The planted bug raises no Invalid Operation where the result saturates.
                let (saturation, _) = to_saturated(sign, 1u128 << 64u128, width, unsigned);
                (
                    saturation,
                    if crate::planted::is(325) {
                        0
                    } else {
                        INVALID_OPERATION
                    },
                )
            } else {
                let (down, half, inexact) = to_scaled_down_whole(m, t);
                proof {
                    lemma_pow2_strictly_increases(117, 128);
                    vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
                }
                let odd = down % 2 == 1;
                let up = match rounding {
                    Rounding::TiesToEven => half > 0 || (half == 0 && odd),
                    Rounding::TowardPlusInfinity => inexact && !sign,
                    Rounding::TowardMinusInfinity => inexact && sign,
                    Rounding::TowardZero => false,
                    Rounding::TiesAway => half >= 0,
                };
                let magnitude = if up {
                    down + 1
                } else {
                    down
                };
                proof {
                    lemma_pow2_strictly_increases(117, 128);
                    if magnitude > pow2(64) {
                        lemma_saturated_beyond(sign, magnitude as nat, width as nat, unsigned);
                        vstd::bits::lemma_u128_shl_is_mul(1, 64);
                    }
                }
                let capped = if magnitude > 1u128 << 64u128 {
                    1u128 << 64u128
                } else {
                    magnitude
                };
                proof {
                    vstd::bits::lemma_u128_shl_is_mul(1, 64);
                }
                let (bits, overflow) = to_saturated(sign, capped, width, unsigned);
                // The planted bugs raise no Invalid Operation where the result saturates, or no Inexact.
                (
                    bits,
                    if overflow && !crate::planted::is(325) {
                        INVALID_OPERATION
                    } else if overflow {
                        0
                    } else if inexact && !crate::planted::is(492) && !crate::planted::is(323) {
                        INEXACT
                    } else {
                        0
                    },
                )
            }
        },
    };
    (result, raised | denormal)
}

/// The step on the operand of the precision, as `fixed_result` states.
fn to_fixed_result<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    rounding: Option<Rounding>,
    unsigned: bool,
    fixed_point: bool,
    precision: Precision,
) -> (result: ((u32, u64), u64))
    requires
        !(precision is BFloat16),
        !(fixed_point && SIXTY_FOUR.value(word) == 0 && SCALE.value(word) < 32),
    ensures
        result == fixed_result(*processor, word, rounding, unsigned, fixed_point, precision),
        result.0.0 < 32,
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        SIXTY_FOUR.lemma_value_below(word, 1);
        SCALE.lemma_value_below(word, 6);
        lemma2_to64();
    }
    let fpcr = processor.floating_point_control;
    let rounding = match rounding {
        Some(rounding) => rounding,
        None => {
            let rmode = (fpcr >> ROUNDING_MODE_SHIFT) & 3;
            if rmode == 0 {
                Rounding::TiesToEven
            } else if rmode == 1 {
                Rounding::TowardPlusInfinity
            } else if rmode == 2 {
                Rounding::TowardMinusInfinity
            } else {
                Rounding::TowardZero
            }
        },
    };
    let fbits = if fixed_point {
        64 - SCALE.read(word)
    } else {
        0
    };
    let width = if SIXTY_FOUR.read(word) == 1 {
        64
    } else {
        32
    };
    let op = to_register_bits(processor, RN.read(word), precision);
    let (result, raised) = to_fixed(op, precision, fbits, unsigned, rounding, width, fpcr);
    ((RD.read(word), result), processor.floating_point_status | raised)
}

/// Writes Rd and FPSR as `fixed_effect` states, and gives whether its decode goes on: none, changing nothing, for an
/// operation not of this file or where no step is stated; false, changing nothing, where its decode ends as UNDEFINED.
/// Rd 31 is the zero register, so a write to it is dropped.
pub fn simulate_stated_fixed<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: FloatingPointOperation,
) -> (outcome: Option<Option<((u32, u64), u64)>>)
    ensures
        match fixed_effect(*old(processor), word, operation) {
            None | Some(Some(None)) => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(None::<((u32, u64), u64)>) && *final(processor) == *old(processor),
            Some(Some(Some(effect))) => outcome == Some(Some(effect)) && *final(processor) == *old(processor),
        },
{
    let (rounding, unsigned, fixed_point) = match operation {
        FloatingPointOperation::ConvertToInteger { rounding, unsigned, fixed_point } => (rounding, unsigned, fixed_point),
        _ => return None,
    };
    proof {
        FTYPE.lemma_value_below(word, 2);
        SIXTY_FOUR.lemma_value_below(word, 1);
        SCALE.lemma_value_below(word, 6);
        lemma2_to64();
    }
    let Some(precision) = crate::floating_point::unrounded::to_precision(FTYPE.read(word)) else {
        return Some(None);
    };
    if fixed_point && SIXTY_FOUR.read(word) == 0 && SCALE.read(word) < 32 {
        return Some(None);
    }
    if processor.floating_point_control & (ALTERNATE_HANDLING | TRAP_ENABLES) != 0 {
        return None;
    }
    Some(Some(to_fixed_result(processor, word, rounding, unsigned, fixed_point, precision)))
}

} // verus!

#[cfg(test)]
#[path = "fixed_tests.rs"]
mod tests;
