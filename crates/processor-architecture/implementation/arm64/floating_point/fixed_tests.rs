//! FCVTNS, FCVTNU, FCVTPS, FCVTPU, FCVTMS, FCVTMU, FCVTZS, FCVTZU, FCVTAS and FCVTAU into a general-purpose register,
//! and FCVTZS and FCVTZU into a fixed-point value, through the step relation's simulation, against a reference written
//! here from Arm's FPToFixed: the value times `2^fbits` (exact in `f64`), rounded by Rust's own `round_ties_even`,
//! `ceil`, `floor`, `trunc` and `round`, saturated with Invalid Operation, else Inexact where the rounding changed it.
//! https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPToFixed.5
//! Each instruction's rounding, signedness, source precision and width are read from its name, and the reference's
//! rounding toward zero is checked against Rust's saturating `as` conversions. None of it shares code with the model.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{DN, FZ, FZ16, IDC, IOC, IXC, RMODE_SHIFT};
use crate::step::simulate_stated;
use crate::{Exception, Instruction, LISTED_INSTRUCTIONS, ZERO_PROCESSOR};

/// A bit of FPSR no conversion raises, which each keeps.
const KEPT: u64 = 1 << 31;

/// What an instruction's name says: its rounding letter (N, P, M, Z or A), whether unsigned, the source's fraction and
/// exponent bits, the destination's width, and whether its result is fixed-point.
#[derive(Clone, Copy, Debug)]
struct Named {
    rounding: char,
    unsigned: bool,
    fraction: u32,
    exponent: u32,
    width: u32,
    fixed_point: bool,
}

/// Reads `Fcvt<r><s|u>Integer<Half|Single|Double>To<32|64>` or `Fcvtz<s|u>FixedPointImmediate<...>To<32|64>`.
fn named(instruction: Instruction<Infallible>) -> Option<Named> {
    let name = format!("{instruction:?}");
    let rest = name.strip_prefix("Fcvt")?;
    let mut letters = rest.chars();
    let rounding = letters.next()?.to_ascii_uppercase();
    let unsigned = match letters.next()? {
        's' => false,
        'u' => true,
        _ => return None,
    };
    let rest: String = letters.collect();
    let (fixed_point, rest) = if let Some(rest) = rest.strip_prefix("Integer") {
        (false, rest)
    } else {
        (true, rest.strip_prefix("FixedPointImmediate")?)
    };
    let (fraction, exponent, rest) = if let Some(rest) = rest.strip_prefix("Half") {
        (10, 5, rest)
    } else if let Some(rest) = rest.strip_prefix("Single") {
        (23, 8, rest)
    } else {
        (52, 11, rest.strip_prefix("Double")?)
    };
    let width = match rest {
        "To32" => 32,
        "To64" => 64,
        _ => return None,
    };
    "NPMZA".contains(rounding).then_some(Named {
        rounding,
        unsigned,
        fraction,
        exponent,
        width,
        fixed_point,
    })
}

/// The exact value of finite bits of the format, as an `f64`, from IEEE 754's layout.
fn value_of(bits: u64, fraction: u32, exponent: u32) -> f64 {
    let bias = (1_i64 << (exponent - 1)) - 1;
    let biased = ((bits >> fraction) & ((1 << exponent) - 1)) as i64;
    let field = bits & ((1 << fraction) - 1);
    let (mantissa, power) = if biased == 0 {
        (field, 1 - bias - i64::from(fraction))
    } else {
        (field | (1 << fraction), biased - bias - i64::from(fraction))
    };
    // Powers of two as f64s built from their bits, each in the normal range; a double denormal is reached by a last
    // exact scaling down.
    let power_of_two = |power: i64| f64::from_bits(((1023 + power) as u64) << 52);
    let magnitude = if power < -1000 {
        mantissa as f64 * power_of_two(power + 100) * power_of_two(-100)
    } else {
        mantissa as f64 * power_of_two(power)
    };
    if bits >> (fraction + exponent) & 1 == 1 {
        -magnitude
    } else {
        magnitude
    }
}

/// FPToFixed of the bits as Arm gives it with FPCR.AH clear: a NaN gives zero and Invalid Operation; a denormal that FZ
/// flushes (single or double precision) is zero with Input Denormal, one FZ16 flushes (half precision) zero with no flag;
/// an infinity or any other value times `2^fbits` rounded, saturated to the width with Invalid Operation, else Inexact
/// where rounding changed it.
fn expected(op: u64, named: Named, fbits: u32, fpcr: u64) -> (u64, u64) {
    let (fraction, exponent) = (named.fraction, named.exponent);
    let biased = (op >> fraction) & ((1 << exponent) - 1);
    let field = op & ((1 << fraction) - 1);
    let negative = op >> (fraction + exponent) & 1 == 1;
    if biased == (1 << exponent) - 1 && field != 0 {
        return (0, IOC);
    }
    let half = fraction == 10;
    if biased == 0 && field != 0 && fpcr & (if half { FZ16 } else { FZ }) != 0 {
        return (0, if half { 0 } else { IDC });
    }
    let value = if biased == (1 << exponent) - 1 {
        if negative {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        }
    } else {
        value_of(op, fraction, exponent) * f64::from_bits(u64::from(1023 + fbits) << 52)
    };
    let rounded = match named.rounding {
        'N' => value.round_ties_even(),
        'P' => value.ceil(),
        'M' => value.floor(),
        'Z' => value.trunc(),
        _ => value.round(),
    };
    let top = f64::from_bits(u64::from(1023 + named.width) << 52);
    let (low, high) = if named.unsigned {
        (0.0, top)
    } else {
        (-top / 2.0, top / 2.0)
    };
    let mask = if named.width == 64 {
        u64::MAX
    } else {
        0xFFFF_FFFF
    };
    if rounded < low {
        ((low as i128) as u64 & mask, IOC)
    } else if rounded >= high {
        (((high as i128) - 1) as u64 & mask, IOC)
    } else {
        (
            (rounded as i128) as u64 & mask,
            if rounded == value { 0 } else { IXC },
        )
    }
}

/// Rust's own saturating conversion toward zero of the value times `2^fbits`, NaN to zero, as the width and signedness
/// say: what FCVTZS and FCVTZU give.
fn toward_zero(value: f64, named: Named) -> u64 {
    match (named.unsigned, named.width) {
        (false, 32) => u64::from(value as i32 as u32),
        (false, _) => value as i64 as u64,
        (true, 32) => u64::from(value as u32),
        (true, _) => value as u64,
    }
}

/// Runs the instruction with Rd 0 and Rn 1, the fixed-point scale where it has one, the source register holding ones
/// above the source's bits and X0 all ones; gives X0, FPSR, and whether the rest of the processor is unchanged.
fn run(
    instruction: Instruction<Infallible>,
    named: Named,
    op: u64,
    scale: u32,
    fpcr: u64,
) -> (u64, u64, bool) {
    let width = 1 + named.fraction + named.exponent;
    let word = instruction.to_fixed_bits().value | (scale << 10) | (1 << 5);
    let mut processor = ZERO_PROCESSOR;
    processor.general_purpose_registers[0] = u64::MAX;
    processor.vector_registers[1] = (u128::MAX << width) | u128::from(op);
    processor.floating_point_control = fpcr;
    processor.floating_point_status = KEPT;
    let mut before = processor.clone();
    assert_eq!(
        simulate_stated(instruction, &mut processor, word),
        Some(Ok(None)),
        "{instruction:?}"
    );
    let result = processor.general_purpose_registers[0];
    let status = processor.floating_point_status;
    before.general_purpose_registers[0] = result;
    before.floating_point_status = status;
    (result, status, before == processor)
}

/// The listed conversions to a general-purpose register, by name.
fn conversions() -> Vec<(Instruction<Infallible>, Named)> {
    LISTED_INSTRUCTIONS
        .into_iter()
        .filter_map(|instruction| Some((instruction, named(instruction)?)))
        .collect()
}

/// Operands of the format: special values, values near whole numbers and near each width's bounds, and pseudo-random
/// bits; every half precision value.
fn operands(fraction: u32, exponent: u32) -> Vec<u64> {
    if fraction == 10 {
        return (0..=0xFFFF).collect();
    }
    let encode = |value: f64| -> u64 {
        if fraction == 52 {
            value.to_bits()
        } else {
            u64::from((value as f32).to_bits())
        }
    };
    let sign = 1_u64 << (fraction + exponent);
    let infinity = ((1_u64 << exponent) - 1) << fraction;
    let mut values = Vec::from([
        0,
        1,
        (1 << fraction) - 1,
        infinity,
        infinity | 1,
        infinity | (1 << (fraction - 1)),
    ]);
    for whole in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 100.0, 255.0, 65535.0] {
        for offset in [0.0, 0.25, 0.5, 0.75, -0.25, -0.5] {
            values.push(encode(whole + offset));
        }
    }
    for power in [31_u32, 32, 63, 64] {
        let bound = f64::from_bits(u64::from(1023 + power) << 52);
        let here = encode(bound);
        values.extend([here, here - 1, here + 1]);
    }
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..400 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // Exponents spread around one, so that most values land among the widths' integers.
        let bias = (1_u64 << (exponent - 1)) - 1;
        let biased = bias - 4 + (state >> 58) % 72;
        values.push((biased << fraction) | ((state >> 7) & ((1 << fraction) - 1)));
    }
    let negated: Vec<u64> = values.iter().map(|value| value | sign).collect();
    values.extend(negated);
    values
}

/// Every listed conversion to an integer in a general-purpose register, on every operand of its precision, under each
/// FPCR rounding mode (which none of them reads) with and without FZ, FZ16 and DN: what FPToFixed gives in the
/// instruction's own rounding, and nothing else changed.
#[test]
fn every_conversion_to_an_integer_rounds_and_saturates_as_arm_gives() {
    let conversions = conversions();
    // N, P, M, Z and A, signed and unsigned, from three precisions into W and X; and FCVTZS and FCVTZU's fixed-point
    // forms.
    assert_eq!(
        (
            conversions
                .iter()
                .filter(|(_, named)| !named.fixed_point)
                .count(),
            conversions
                .iter()
                .filter(|(_, named)| named.fixed_point)
                .count()
        ),
        (5 * 2 * 3 * 2, 2 * 3 * 2)
    );
    let (mut tries, mut saturated, mut inexact) = (0, 0, 0);
    for (instruction, named) in conversions.iter().filter(|(_, named)| !named.fixed_point) {
        for op in operands(named.fraction, named.exponent) {
            for fpcr in [0, 3 << RMODE_SHIFT, (1 << RMODE_SHIFT) | FZ, FZ16 | DN] {
                let want = expected(op, *named, 0, fpcr);
                assert_eq!(
                    run(*instruction, *named, op, 0, fpcr),
                    (want.0, KEPT | want.1, true),
                    "{instruction:?} {op:#x} fpcr {fpcr:#x}"
                );
                tries += 1;
                saturated += usize::from(want.1 & IOC != 0);
                inexact += usize::from(want.1 & IXC != 0);
            }
        }
    }
    assert!(
        saturated > 0 && inexact > 0 && saturated + inexact < tries,
        "{saturated} {inexact} {tries}"
    );
}

/// FCVTZS and FCVTZU into a fixed-point value, with fraction bits from 1 to 32 into a W register and 1 to 64 into an X
/// register: the operand times `2^fbits`, toward zero; and with scale<5> clear into a W register, UNDEFINED.
#[test]
fn every_conversion_to_a_fixed_point_value_scales_as_arm_gives() {
    let mut tries = 0;
    for (instruction, named) in conversions().iter().filter(|(_, named)| named.fixed_point) {
        let scales: Vec<u32> = if named.width == 32 {
            Vec::from([32, 33, 47, 60, 63])
        } else {
            Vec::from([0, 1, 31, 32, 48, 63])
        };
        for scale in scales {
            for op in operands(named.fraction, named.exponent)
                .into_iter()
                .step_by(7)
            {
                let want = expected(op, *named, 64 - scale, 0);
                assert_eq!(
                    run(*instruction, *named, op, scale, 0),
                    (want.0, KEPT | want.1, true),
                    "{instruction:?} {op:#x} scale {scale}"
                );
                tries += 1;
            }
        }
        if named.width == 32 {
            let word = instruction.to_fixed_bits().value | (31 << 10);
            let mut processor = ZERO_PROCESSOR;
            assert_eq!(
                simulate_stated(*instruction, &mut processor, word),
                Some(Err(Exception::UndefinedInstruction))
            );
            assert_eq!(processor, ZERO_PROCESSOR);
        }
    }
    assert!(tries > 0);
}

/// The reference's rounding toward zero is Rust's own saturating conversion, on every finite and infinite operand of
/// single and double precision tried, into each width signed and unsigned.
#[test]
fn the_reference_rounds_toward_zero_as_rust_converts() {
    let mut agreed = 0;
    for (_, named) in conversions() {
        if named.rounding != 'Z' || named.fixed_point || named.fraction == 10 {
            continue;
        }
        for op in operands(named.fraction, named.exponent) {
            let biased = (op >> named.fraction) & ((1 << named.exponent) - 1);
            let value = if named.fraction == 52 {
                f64::from_bits(op)
            } else {
                f64::from(f32::from_bits(op as u32))
            };
            if value.is_nan() || biased == 0 {
                continue;
            }
            assert_eq!(
                expected(op, named, 0, 0).0,
                toward_zero(value, named),
                "{op:#x} {named:?}"
            );
            agreed += 1;
        }
    }
    assert!(agreed > 1000, "{agreed}");
}
