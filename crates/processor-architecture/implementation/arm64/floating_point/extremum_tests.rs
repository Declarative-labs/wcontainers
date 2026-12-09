//! FMAX, FMIN, FMAXNM and FMINNM (scalar) through the step relation's simulation, against a reference written here
//! from Arm's FPMax, FPMin, FPMaxNum, FPMinNum, FPUnpack and FPProcessNaNs, comparing values as `f64`s built from IEEE
//! 754's layout of each format:
//! https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMax.3
//! None of it shares code with the model.

use alloc::vec::Vec;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{DN, FZ, FZ16, IDC, IOC, RMODE_SHIFT};
use crate::step::simulate_stated;
use crate::{Instruction, ZERO_PROCESSOR};

/// A bit of FPSR none of them raises, which each keeps.
const KEPT: u64 = 1 << 31;

/// A format's fraction and exponent bits.
type Format = (u32, u32);

const FORMATS: [Format; 3] = [(10, 5), (23, 8), (52, 11)];

/// What an operand unpacks to: a NaN (quiet or not), an infinity, or a number (a flushed denormal a zero), with its
/// sign; and whether unpacking raised Input Denormal.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Unpacked {
    QuietNaN,
    SignalingNaN,
    Number(f64),
}

/// FPUnpack: an exponent of ones is an infinity (a number here) or a NaN, quiet where the fraction's top bit is set; a
/// zero exponent with a nonzero fraction a denormal, a zero where FZ (single and double, raising Input Denormal) or FZ16
/// (half, raising nothing) flushes it.
fn unpack(bits: u64, (fraction, exponent): Format, fpcr: u64) -> (Unpacked, bool) {
    let biased = (bits >> fraction) & ((1 << exponent) - 1);
    let field = bits & ((1 << fraction) - 1);
    let negative = bits >> (fraction + exponent) & 1 == 1;
    let signed = |magnitude: f64| if negative { -magnitude } else { magnitude };
    if biased == (1 << exponent) - 1 {
        return if field == 0 {
            (Unpacked::Number(signed(f64::INFINITY)), false)
        } else if field >> (fraction - 1) == 1 {
            (Unpacked::QuietNaN, false)
        } else {
            (Unpacked::SignalingNaN, false)
        };
    }
    let flush = if fraction == 10 { FZ16 } else { FZ };
    if biased == 0 && field != 0 && fpcr & flush != 0 {
        return (Unpacked::Number(signed(0.0)), fraction != 10);
    }
    let bias = (1_i64 << (exponent - 1)) - 1;
    let (mantissa, power) = if biased == 0 {
        (field, 1 - bias - i64::from(fraction))
    } else {
        (
            field | (1 << fraction),
            biased as i64 - bias - i64::from(fraction),
        )
    };
    let power_of_two = |power: i64| f64::from_bits(((1023 + power) as u64) << 52);
    let magnitude = if power < -1000 {
        mantissa as f64 * power_of_two(power + 100) * power_of_two(-100)
    } else {
        mantissa as f64 * power_of_two(power)
    };
    (Unpacked::Number(signed(magnitude)), false)
}

/// FPMax (maximum) or FPMin, through FPMaxNum or FPMinNum where `number`, of the bits, as Arm gives them: for a number
/// form, a quiet NaN against an operand that is not one becomes the losing infinity; then FPProcessNaNs (a signaling NaN
/// first, the first operand first, made quiet with Invalid Operation, or the default NaN under DN); else the first
/// operand where its value is larger (smaller), else the second: a zero whose sign is both zeros' (maximum) or either's
/// (minimum), an infinity, or the operand's own bits.
fn expected(
    op1: u64,
    op2: u64,
    format: Format,
    maximum: bool,
    number: bool,
    fpcr: u64,
) -> (u64, u64) {
    let (fraction, exponent) = format;
    let sign = 1_u64 << (fraction + exponent);
    let infinity = ((1_u64 << exponent) - 1) << fraction;
    let quiet = 1_u64 << (fraction - 1);
    let (mut first, mut second) = (op1, op2);
    if number {
        let losing = if maximum { sign | infinity } else { infinity };
        let (type1, _) = unpack(op1, format, fpcr);
        let (type2, _) = unpack(op2, format, fpcr);
        if type1 == Unpacked::QuietNaN && type2 != Unpacked::QuietNaN {
            first = losing;
        } else if type1 != Unpacked::QuietNaN && type2 == Unpacked::QuietNaN {
            second = losing;
        }
    }
    let (type1, denormal1) = unpack(first, format, fpcr);
    let (type2, denormal2) = unpack(second, format, fpcr);
    let denormal = if denormal1 || denormal2 { IDC } else { 0 };
    let nan = |op: u64, signaling: bool| {
        let value = if fpcr & DN != 0 {
            infinity | quiet
        } else {
            op | quiet
        };
        (value, if signaling { IOC } else { 0 } | denormal)
    };
    match (type1, type2) {
        (Unpacked::SignalingNaN, _) => return nan(first, true),
        (_, Unpacked::SignalingNaN) => return nan(second, true),
        (Unpacked::QuietNaN, _) => return nan(first, false),
        (_, Unpacked::QuietNaN) => return nan(second, false),
        _ => {}
    }
    let (Unpacked::Number(value1), Unpacked::Number(value2)) = (type1, type2) else {
        unreachable!()
    };
    let takes_first = if maximum {
        value1 > value2
    } else {
        value1 < value2
    };
    let (value, bits) = if takes_first {
        (value1, first)
    } else {
        (value2, second)
    };
    let result = if value.is_infinite() {
        (bits & sign) | infinity
    } else if value == 0.0 {
        let (negative1, negative2) = (first & sign != 0, second & sign != 0);
        let negative = if maximum {
            negative1 && negative2
        } else {
            negative1 || negative2
        };
        if negative { sign } else { 0 }
    } else {
        bits
    };
    (result, denormal)
}

/// The instruction of each form and precision, as Arm's list names it.
fn instruction(maximum: bool, number: bool, format: Format) -> Instruction<Infallible> {
    use Instruction as I;
    let forms = match (maximum, number) {
        (true, false) => [I::FmaxHalf, I::FmaxSingle, I::FmaxDouble],
        (false, false) => [I::FminHalf, I::FminSingle, I::FminDouble],
        (true, true) => [I::FmaxnmHalf, I::FmaxnmSingle, I::FmaxnmDouble],
        (false, true) => [I::FminnmHalf, I::FminnmSingle, I::FminnmDouble],
    };
    forms[FORMATS.iter().position(|each| *each == format).unwrap()]
}

/// Runs the instruction with Rd 0, Rn 1 and Rm 2 (bits 4:0, 9:5 and 20:16 of Arm's encoding), each source register
/// holding ones above the format's bits; gives V0 and FPSR after.
fn run(
    instruction: Instruction<Infallible>,
    width: u32,
    op1: u64,
    op2: u64,
    fpcr: u64,
) -> (u128, u64) {
    let word = instruction.to_fixed_bits().value | (2 << 16) | (1 << 5);
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    processor.vector_registers[1] = (u128::MAX << width) | u128::from(op1);
    processor.vector_registers[2] = (u128::MAX << width) | u128::from(op2);
    processor.floating_point_control = fpcr;
    processor.floating_point_status = KEPT;
    assert_eq!(
        simulate_stated(instruction, &mut processor, word),
        Some(Ok(None)),
        "{instruction:?}"
    );
    (
        processor.vector_registers[0],
        processor.floating_point_status,
    )
}

/// The format's special and ordinary values, each with both signs: zero, the smallest and largest denormals, the
/// smallest normal value, one and one place either side, two, the largest value, infinity, quiet and signaling NaNs
/// with payloads.
fn values((fraction, exponent): Format) -> Vec<u64> {
    let infinity = ((1_u64 << exponent) - 1) << fraction;
    let quiet = 1_u64 << (fraction - 1);
    let one = ((1_u64 << (exponent - 1)) - 1) << fraction;
    let positive = [
        0,
        1,
        quiet - 1,
        (1 << fraction) - 1,
        1 << fraction,
        one - 1,
        one,
        one + 1,
        one + (1 << fraction),
        infinity - 1,
        infinity,
        infinity | quiet,
        infinity | quiet | 3,
        infinity | 1,
        infinity | (quiet >> 1) | 5,
    ];
    positive
        .iter()
        .flat_map(|&value| [value, value | (1 << (fraction + exponent))])
        .collect()
}

/// Every pair of the values of each precision, in each form, under FPCR zero, FZ, FZ16, DN and a rounding mode (which
/// none of them reads): what Arm's pseudocode gives.
#[test]
fn every_maximum_and_minimum_gives_what_arm_gives() {
    let mut tries = 0;
    for format in FORMATS {
        let width = 1 + format.0 + format.1;
        let values = values(format);
        for (maximum, number) in [(true, false), (false, false), (true, true), (false, true)] {
            let instruction = instruction(maximum, number, format);
            for &op1 in &values {
                for &op2 in &values {
                    for fpcr in [0, FZ, FZ16, DN, 3 << RMODE_SHIFT, FZ | FZ16 | DN] {
                        let want = expected(op1, op2, format, maximum, number, fpcr);
                        assert_eq!(
                            run(instruction, width, op1, op2, fpcr),
                            (u128::from(want.0), KEPT | want.1),
                            "{instruction:?} {op1:#x} {op2:#x} fpcr {fpcr:#x}"
                        );
                        tries += 1;
                    }
                }
            }
        }
    }
    assert_eq!(tries, 3 * 4 * 30 * 30 * 6);
}

/// A few results written out from Arm's pseudocode, so that the reference itself is held to them: FMAX of +0 and -0 is
/// +0 and FMIN -0; FMAXNM of a quiet NaN and a number is the number, of a signaling NaN the NaN made quiet with Invalid
/// Operation; FMAX of a quiet NaN and a number is the NaN; under FZ a single denormal against -1 is a zero with Input
/// Denormal for FMAX, and -1 for FMIN.
#[test]
fn a_few_results_written_out() {
    let cases: [(bool, bool, u64, u64, u64, u64, u64); 7] = [
        (true, false, 0x0000_0000, 0x8000_0000, 0, 0x0000_0000, 0),
        (false, false, 0x0000_0000, 0x8000_0000, 0, 0x8000_0000, 0),
        (true, true, 0x7FC0_0001, 0x3F80_0000, 0, 0x3F80_0000, 0),
        (true, true, 0x7F80_0001, 0x3F80_0000, 0, 0x7FC0_0001, IOC),
        (true, false, 0x7FC0_0001, 0x3F80_0000, 0, 0x7FC0_0001, 0),
        (true, false, 0x0000_0001, 0xBF80_0000, FZ, 0x0000_0000, IDC),
        (false, false, 0x0000_0001, 0xBF80_0000, FZ, 0xBF80_0000, IDC),
    ];
    for (maximum, number, op1, op2, fpcr, want, flags) in cases {
        let format = (23, 8);
        assert_eq!(
            expected(op1, op2, format, maximum, number, fpcr),
            (want, flags)
        );
        assert_eq!(
            run(instruction(maximum, number, format), 32, op1, op2, fpcr),
            (u128::from(want), KEPT | flags)
        );
    }
}
