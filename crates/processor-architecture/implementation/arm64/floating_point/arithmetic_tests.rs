//! FMUL and FNMUL through the step relation's simulation, against the chip's own `f64` and `f32` multiplication (to
//! nearest, ties to even) and an exact product worked out here with whole numbers, which share no code with the model:
//! the other rounding modes step the nearest value by one place toward the exact product's side, as IEEE 754 defines
//! them, and the flags come from how the exact product compares with the result and with the smallest normal value.

use alloc::format;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::{
    DEFAULT_NAN, FLUSH_TO_ZERO, INEXACT, INPUT_DENORMAL, INVALID_OPERATION, OVERFLOW,
    ROUNDING_MODE_SHIFT, UNDERFLOW,
};
use crate::step::simulate_stated;
use crate::{Instruction, ZERO_PROCESSOR};

/// A bit of FPSR no multiply raises, which each keeps.
const KEPT: u64 = 1 << 31;
/// ftype<23:22>, written out from Arm's encoding.
const FTYPE: Field = Field::new(22, 2);

/// Runs the multiply on V1 and V2 (their upper bits set) under FPCR, and gives V0 and FPSR after.
fn run(instruction: Instruction<Infallible>, first: u64, second: u64, fpcr: u64) -> (u128, u64) {
    let word = [(RD, 0), (RN, 1), (RM, 2)]
        .iter()
        .fold(instruction.to_fixed_bits().value, |word, (field, value)| {
            (word & !field.to_bits(u32::MAX)) | field.to_bits(*value)
        });
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    // Each operand register holds ones above the precision's bits: ftype 00 single, 01 double, 11 half.
    let width = match FTYPE.read(word) {
        0b00 => 32,
        0b11 => 16,
        _ => 64,
    };
    let above = u128::MAX << width;
    processor.vector_registers[1] = above | u128::from(first);
    processor.vector_registers[2] = above | u128::from(second);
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

/// A finite number as IEEE 754 encodes it: sign, a whole mantissa and a power of two (for a zero, mantissa zero).
fn decoded(bits: u64, fraction: u32, exponent: u32) -> (bool, u128, i64) {
    let sign = bits >> (fraction + exponent) & 1 == 1;
    let biased = (bits >> fraction) & ((1 << exponent) - 1);
    let frac = u128::from(bits & ((1 << fraction) - 1));
    let bias = (1_i64 << (exponent - 1)) - 1;
    if biased == 0 {
        (sign, frac, 1 - bias - i64::from(fraction))
    } else {
        (
            sign,
            frac | (1 << fraction),
            biased as i64 - bias - i64::from(fraction),
        )
    }
}

/// `floor(log2(m))` of a nonzero whole number.
fn log2(m: u128) -> i64 {
    i64::from(127 - m.leading_zeros())
}

/// How `m1 * 2^e1` compares with `m2 * 2^e2`, both nonnegative, each mantissa below 2^110.
fn compare(m1: u128, e1: i64, m2: u128, e2: i64) -> Ordering {
    match (m1 == 0, m2 == 0) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    let (top1, top2) = (log2(m1) + e1, log2(m2) + e2);
    if top1 != top2 {
        return top1.cmp(&top2);
    }
    if e1 >= e2 {
        (m1 << (e1 - e2)).cmp(&m2)
    } else {
        m1.cmp(&(m2 << (e2 - e1)))
    }
}

/// One binary format: its fraction and exponent widths, and its own multiply, step to the next value up and down.
struct Format {
    fraction: u32,
    exponent: u32,
    multiply: fn(u64, u64) -> u64,
    up: fn(u64) -> u64,
    down: fn(u64) -> u64,
    instructions: [Instruction<Infallible>; 2],
}

fn double() -> Format {
    Format {
        fraction: 52,
        exponent: 11,
        multiply: |a, b| (f64::from_bits(a) * f64::from_bits(b)).to_bits(),
        up: |a| f64::from_bits(a).next_up().to_bits(),
        down: |a| f64::from_bits(a).next_down().to_bits(),
        instructions: [Instruction::FmulDouble, Instruction::FnmulDouble],
    }
}

fn single() -> Format {
    Format {
        fraction: 23,
        exponent: 8,
        multiply: |a, b| u64::from((f32::from_bits(a as u32) * f32::from_bits(b as u32)).to_bits()),
        up: |a| u64::from(f32::from_bits(a as u32).next_up().to_bits()),
        down: |a| u64::from(f32::from_bits(a as u32).next_down().to_bits()),
        instructions: [Instruction::FmulSingle, Instruction::FnmulSingle],
    }
}

impl Format {
    fn sign(&self) -> u64 {
        1 << (self.fraction + self.exponent)
    }

    fn infinity(&self) -> u64 {
        ((1 << self.exponent) - 1) << self.fraction
    }

    fn is_finite(&self, bits: u64) -> bool {
        bits & self.infinity() != self.infinity()
    }

    /// The product of two finite operands in each rounding mode (RMode 0 to 3) and the flags IEEE 754 and Arm give it,
    /// tininess judged before rounding as Arm does.
    fn expected(&self, a: u64, b: u64, rmode: u64) -> (u64, u64) {
        let nearest = (self.multiply)(a, b);
        let (sa, ma, ea) = decoded(a, self.fraction, self.exponent);
        let (sb, mb, eb) = decoded(b, self.fraction, self.exponent);
        let sign = sa != sb;
        let (m, e) = (ma * mb, ea + eb);
        let minimum = decoded(1 << self.fraction, self.fraction, self.exponent);
        let tiny = compare(m, e, minimum.1, minimum.2) == Ordering::Less && m != 0;
        if !self.is_finite(nearest) {
            // Overflow: to nearest gives infinity, toward zero the largest normal value, and the directed modes each
            // on their own side.
            let largest = (self.infinity() - 1) | if sign { self.sign() } else { 0 };
            let result = match (rmode, sign) {
                (0, _) | (1, false) | (2, true) => nearest,
                _ => largest,
            };
            return (result, OVERFLOW | INEXACT);
        }
        let (_, mn, en) = decoded(nearest, self.fraction, self.exponent);
        let exact = compare(m, e, mn, en);
        let inexact = exact != Ordering::Equal;
        // The magnitude moves one place up or down where the mode's side of the exact value is the other.
        let away = |bits: u64| {
            if sign {
                (self.down)(bits)
            } else {
                (self.up)(bits)
            }
        };
        let toward = |bits: u64| {
            if sign {
                (self.up)(bits)
            } else {
                (self.down)(bits)
            }
        };
        let result = match rmode {
            0 => nearest,
            1 if !sign && exact == Ordering::Greater => away(nearest),
            1 if sign && exact == Ordering::Less => toward(nearest),
            2 if sign && exact == Ordering::Greater => away(nearest),
            2 if !sign && exact == Ordering::Less => toward(nearest),
            3 if exact == Ordering::Less => toward(nearest),
            _ => nearest,
        };
        // Toward zero never reaches infinity; a directed step past the largest normal value overflows.
        if !self.is_finite(result) {
            return (result, OVERFLOW | INEXACT);
        }
        let flags = if inexact { INEXACT } else { 0 } | if tiny && inexact { UNDERFLOW } else { 0 };
        (result, flags)
    }
}

/// Operand values across the range: zeros, denormals, numbers near one with fractions that round, the largest values,
/// and a pseudo-random spread of exponents and fractions.
fn operands(format: &Format) -> Vec<u64> {
    let mut values = Vec::new();
    let sign = format.sign();
    let one = ((1 << (format.exponent - 1)) - 1) << format.fraction;
    for magnitude in [
        0,
        1,
        3,
        (1 << format.fraction) - 1,
        1 << format.fraction,
        one,
        one | 1,
        one | (1 << (format.fraction - 1)),
        one | ((1 << format.fraction) - 1),
        format.infinity() - 1,
        format.infinity() - (1 << format.fraction),
    ] {
        values.push(magnitude);
        values.push(magnitude | sign);
    }
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..48 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let bits = state & (format.infinity() | ((1 << format.fraction) - 1) | sign);
        if format.is_finite(bits) {
            values.push(bits);
        }
    }
    values
}

/// FMUL of finite operands gives in each rounding mode the product IEEE 754 gives, with its flags, and clears V0 above
/// the precision; FNMUL gives it negated:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMul.3
#[test]
fn multiplies_round_the_exact_product_in_each_mode() {
    let mut cases = 0;
    for format in [double(), single()] {
        let values = operands(&format);
        for &a in &values {
            for &b in &values {
                for rmode in 0..4 {
                    let fpcr = rmode << ROUNDING_MODE_SHIFT;
                    let (result, flags) = format.expected(a, b, rmode);
                    let what = format!("{:?} {a:#x} {b:#x} rmode {rmode}", format.instructions[0]);
                    assert_eq!(
                        run(format.instructions[0], a, b, fpcr),
                        (u128::from(result), KEPT | flags),
                        "{what}"
                    );
                    // FNMUL negates the product after rounding: its rounding is the one of the product's own sign.
                    let (negated, _) = run(format.instructions[1], a, b, fpcr);
                    assert_eq!(negated, u128::from(result ^ format.sign()), "{what}");
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 4 * (2 * 22) * (2 * 22) * 2, "{cases}");
}

/// NaNs, infinities and zeros: the first signaling NaN made quiet with Invalid Operation, else the first quiet NaN, or
/// the default NaN where FPCR.DN is set; an infinity times a zero is the default NaN with Invalid Operation; an
/// infinity or a zero otherwise keeps the sign of the two signs' exclusive or:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPProcessNaNs.4
#[test]
fn special_operands_give_what_arm_gives() {
    let format = double();
    let (quiet, signaling, other_quiet) = (
        0x7FF8_0000_0000_0001,
        0x7FF0_0000_0000_0002,
        0xFFF8_0000_0000_0003,
    );
    let (infinity, one, zero, negative_zero) = (format.infinity(), 1.0_f64.to_bits(), 0, 1 << 63);
    let default = 0x7FF8_0000_0000_0000_u64;
    let cases = [
        (
            quiet,
            signaling,
            0,
            signaling | (1 << 51),
            INVALID_OPERATION,
        ),
        (
            signaling,
            quiet,
            0,
            signaling | (1 << 51),
            INVALID_OPERATION,
        ),
        (other_quiet, quiet, 0, other_quiet, 0),
        (one, other_quiet, 0, other_quiet, 0),
        (one, signaling, DEFAULT_NAN, default, INVALID_OPERATION),
        (infinity, zero, 0, default, INVALID_OPERATION),
        (
            negative_zero,
            infinity | (1 << 63),
            0,
            default,
            INVALID_OPERATION,
        ),
        (infinity, one | (1 << 63), 0, infinity | (1 << 63), 0),
        (zero, one | (1 << 63), 0, negative_zero, 0),
        (negative_zero, negative_zero, 0, zero, 0),
    ];
    for (a, b, fpcr, expected, flags) in cases {
        assert_eq!(
            run(Instruction::FmulDouble, a, b, fpcr),
            (u128::from(expected), KEPT | flags),
            "{a:#x} {b:#x}"
        );
        // FPNeg flips the sign of every result, a NaN's too.
        assert_eq!(
            run(Instruction::FnmulDouble, a, b, fpcr),
            (u128::from(expected ^ (1 << 63)), KEPT | flags),
            "{a:#x} {b:#x}"
        );
    }
}

/// FZ flushes a denormal operand to zero with Input Denormal, and a result below the smallest normal value to zero
/// with Underflow and without Inexact; without FZ a tiny product keeps its denormal, with Underflow only where inexact:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5
#[test]
fn flush_to_zero_flushes_denormal_operands_and_tiny_products() {
    let half = 0.5_f64.to_bits();
    let smallest_normal = f64::MIN_POSITIVE.to_bits();
    let third = (1.0_f64 / 3.0).to_bits();
    // 2^-1022 * 0.5 is exactly 2^-1023, a denormal; times one third it is inexact.
    assert_eq!(
        run(Instruction::FmulDouble, smallest_normal, half, 0),
        (1 << 51, KEPT)
    );
    let (_, flags) = run(Instruction::FmulDouble, smallest_normal, third, 0);
    assert_eq!(flags, KEPT | UNDERFLOW | INEXACT);
    assert_eq!(
        run(
            Instruction::FmulDouble,
            smallest_normal,
            half,
            FLUSH_TO_ZERO
        ),
        (0, KEPT | UNDERFLOW)
    );
    assert_eq!(
        run(
            Instruction::FmulDouble,
            smallest_normal | (1 << 63),
            half,
            FLUSH_TO_ZERO
        ),
        (1 << 63, KEPT | UNDERFLOW)
    );
    assert_eq!(
        run(Instruction::FmulDouble, 1, 1.0_f64.to_bits(), FLUSH_TO_ZERO),
        (0, KEPT | INPUT_DENORMAL)
    );
    assert_eq!(
        run(Instruction::FmulDouble, 1, 1.0_f64.to_bits(), 0),
        (1, KEPT)
    );
}

/// Half precision against values worked out by hand from IEEE 754 binary16: 1.5 * 1.5 is 2.25 exactly; (1 + 2^-10)^2 is
/// 1 + 2^-9 + 2^-20, to nearest 1 + 2^-9 and toward plus infinity one place up; 65504 * 2 overflows; ftype 10 is
/// UNDEFINED.
#[test]
fn half_precision_products_and_an_undefined_ftype() {
    let fpcr_up = 1 << ROUNDING_MODE_SHIFT;
    assert_eq!(
        run(Instruction::FmulHalf, 0x3E00, 0x3E00, 0),
        (0x4080, KEPT)
    );
    assert_eq!(
        run(Instruction::FmulHalf, 0x3C01, 0x3C01, 0),
        (0x3C02, KEPT | INEXACT)
    );
    assert_eq!(
        run(Instruction::FmulHalf, 0x3C01, 0x3C01, fpcr_up),
        (0x3C03, KEPT | INEXACT)
    );
    assert_eq!(
        run(Instruction::FmulHalf, 0x7BFF, 0x4000, 0),
        (0x7C00, KEPT | OVERFLOW | INEXACT)
    );
    assert_eq!(
        run(Instruction::FnmulHalf, 0x3E00, 0x3E00, 0),
        (0xC080, KEPT)
    );
    let word = (Instruction::FmulDouble.to_fixed_bits().value & !FTYPE.to_bits(u32::MAX))
        | FTYPE.to_bits(0b10);
    let mut processor = ZERO_PROCESSOR;
    assert_eq!(
        simulate_stated(Instruction::FmulDouble, &mut processor, word),
        Some(Err(crate::Exception::UndefinedInstruction))
    );
    assert_eq!(processor, ZERO_PROCESSOR);
}
