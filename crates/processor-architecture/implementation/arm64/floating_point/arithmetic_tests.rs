//! FMUL and FNMUL through the step relation's simulation, against the chip's own `f64` and `f32` multiplication (to
//! nearest, ties to even) and an exact product worked out here with whole numbers, which share no code with the model:
//! the other rounding modes step the nearest value by one place toward the exact product's side, as IEEE 754 defines
//! them, and the flags come from how the exact product compares with the result and with the smallest normal value.

use alloc::format;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::documented_bits::{
    DN, FZ, FZ16, IDC, IOC, IXC, OFC, READ_CONTROLS, RMODE_SHIFT, UFC, UNSTATED_CONTROLS,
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
            return (result, OFC | IXC);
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
            return (result, OFC | IXC);
        }
        let flags = if inexact { IXC } else { 0 } | if tiny && inexact { UFC } else { 0 };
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
                    let fpcr = rmode << RMODE_SHIFT;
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
        (quiet, signaling, 0, signaling | (1 << 51), IOC),
        (signaling, quiet, 0, signaling | (1 << 51), IOC),
        // Two signaling NaNs: the first, made quiet.
        (
            signaling,
            0x7FF0_0000_0000_0005,
            0,
            signaling | (1 << 51),
            IOC,
        ),
        (other_quiet, quiet, 0, other_quiet, 0),
        (one, other_quiet, 0, other_quiet, 0),
        (one, signaling, DN, default, IOC),
        (infinity, zero, 0, default, IOC),
        (negative_zero, infinity | (1 << 63), 0, default, IOC),
        (infinity, one | (1 << 63), 0, infinity | (1 << 63), 0),
        (zero, one | (1 << 63), 0, negative_zero, 0),
        // An infinity times a negative zero: the default NaN keeps no sign.
        (infinity, negative_zero, 0, default, IOC),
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
    assert_eq!(flags, KEPT | UFC | IXC);
    assert_eq!(
        run(Instruction::FmulDouble, smallest_normal, half, FZ),
        (0, KEPT | UFC)
    );
    assert_eq!(
        run(
            Instruction::FmulDouble,
            smallest_normal | (1 << 63),
            half,
            FZ
        ),
        (1 << 63, KEPT | UFC)
    );
    assert_eq!(
        run(Instruction::FmulDouble, 1, 1.0_f64.to_bits(), FZ),
        (0, KEPT | IDC)
    );
    assert_eq!(
        run(Instruction::FmulDouble, 1, 1.0_f64.to_bits(), 0),
        (1, KEPT)
    );
    // A denormal second operand is flushed with Input Denormal too.
    assert_eq!(
        run(Instruction::FmulDouble, 1.0_f64.to_bits(), 1, FZ),
        (0, KEPT | IDC)
    );
    // The smallest normal value is no denormal: FZ keeps it, raising nothing.
    assert_eq!(
        run(
            Instruction::FmulDouble,
            smallest_normal,
            1.0_f64.to_bits(),
            FZ
        ),
        (u128::from(smallest_normal), KEPT)
    );
    assert_eq!(
        run(
            Instruction::FmulSingle,
            u64::from(f32::MIN_POSITIVE.to_bits()),
            u64::from(1.0_f32.to_bits()),
            FZ
        ),
        (u128::from(f32::MIN_POSITIVE.to_bits()), KEPT)
    );
}

/// In each precision, a product below the smallest normal value under the precision's flush control (FZ16 for half,
/// FZ for single and double) is the zero of its own sign, with Underflow alone; under the other precision's control it
/// keeps its exact denormal with no flag: FPRoundBase's `result = FPZero(sign, N)` with FPSR.UFC set:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5
#[test]
fn a_tiny_product_flushes_to_the_zero_of_its_sign_in_every_precision() {
    // (instruction, the smallest normal value, one half, the sign bit, the exact denormal of their product, the
    // precision's flush control, the other one), from IEEE 754's binary16, binary32 and binary64.
    let precisions = [
        (
            Instruction::FmulHalf,
            0x0400,
            0x3800,
            1 << 15,
            0x0200,
            FZ16,
            FZ,
        ),
        (
            Instruction::FmulSingle,
            0x0080_0000,
            0x3F00_0000,
            1 << 31,
            1 << 22,
            FZ,
            FZ16,
        ),
        (
            Instruction::FmulDouble,
            1 << 52,
            0x3FE0_0000_0000_0000,
            1 << 63,
            1 << 51,
            FZ,
            FZ16,
        ),
    ];
    let mut tries = 0;
    for (instruction, smallest_normal, half, sign_bit, denormal, flush, other) in precisions {
        for sign in [0, sign_bit] {
            assert_eq!(
                run(instruction, smallest_normal | sign, half, flush),
                (u128::from(sign), KEPT | UFC),
                "{instruction:?} {sign:#x}"
            );
            assert_eq!(
                run(instruction, half, smallest_normal | sign, flush),
                (u128::from(sign), KEPT | UFC),
                "{instruction:?} {sign:#x}"
            );
            assert_eq!(
                run(instruction, smallest_normal | sign, half, other),
                (u128::from(denormal | sign), KEPT),
                "{instruction:?} {sign:#x}"
            );
            tries += 3;
        }
    }
    assert_eq!(tries, 3 * 2 * 3);
}

/// Half precision against values worked out by hand from IEEE 754 binary16: 1.5 * 1.5 is 2.25 exactly; (1 + 2^-10)^2 is
/// 1 + 2^-9 + 2^-20, to nearest 1 + 2^-9 and toward plus infinity one place up; 65504 * 2 overflows; ftype 10 is
/// UNDEFINED.
#[test]
fn half_precision_products_and_an_undefined_ftype() {
    let fpcr_up = 1 << RMODE_SHIFT;
    assert_eq!(
        run(Instruction::FmulHalf, 0x3E00, 0x3E00, 0),
        (0x4080, KEPT)
    );
    assert_eq!(
        run(Instruction::FmulHalf, 0x3C01, 0x3C01, 0),
        (0x3C02, KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FmulHalf, 0x3C01, 0x3C01, fpcr_up),
        (0x3C03, KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FmulHalf, 0x7BFF, 0x4000, 0),
        (0x7C00, KEPT | OFC | IXC)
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

/// The value a directed rounding mode gives from the nearest one: one place toward the exact value's side where the
/// nearest one lies on the other, with Inexact where they differ.
fn directed(format: &Format, sign: bool, m: u128, e: i64, nearest: u64, rmode: u64) -> (u64, u64) {
    let (_, mn, en) = decoded(nearest, format.fraction, format.exponent);
    let exact = compare(m, e, mn, en);
    let away = |bits: u64| {
        if sign {
            (format.down)(bits)
        } else {
            (format.up)(bits)
        }
    };
    let toward = |bits: u64| {
        if sign {
            (format.up)(bits)
        } else {
            (format.down)(bits)
        }
    };
    let result = match rmode {
        1 if !sign && exact == Ordering::Greater => away(nearest),
        1 if sign && exact == Ordering::Less => toward(nearest),
        2 if sign && exact == Ordering::Greater => away(nearest),
        2 if !sign && exact == Ordering::Less => toward(nearest),
        3 if exact == Ordering::Less => toward(nearest),
        _ => nearest,
    };
    (result, if exact == Ordering::Equal { 0 } else { IXC })
}

/// SCVTF and UCVTF of a 32-bit and a 64-bit register, as an integer and with fraction bits, give in each rounding mode
/// the value IEEE 754 gives the integer divided by 2^fbits: Rust's own `as` conversion to nearest (ties to even), times
/// the exact power of two, and for the directed modes one place toward the exact value's side; zero is +0.0. A 32-bit
/// fixed-point conversion with scale<5> clear is UNDEFINED:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FixedToFP.5
#[test]
fn conversions_from_integers_round_in_each_mode() {
    use Instruction as I;
    const SCALE: Field = Field::new(10, 6);
    // Each width's most negative value and the values beside it, values that round and values that are exact.
    let integers: [u64; 14] = [
        0,
        1,
        u64::MAX,
        0x8000_0000_0000_0000,
        0x7FFF_FFFF_FFFF_FFFF,
        (1 << 53) + 1,
        (1 << 24) + 1,
        0x8000_0000,
        0x7FFF_FFFF,
        0x8000_0001,
        0xFFFF_FFFF,
        0x1234_5678_9ABC_DEF1,
        0xFFFF_FFFF_8000_0001,
        3,
    ];
    let cases = [
        (
            double(),
            [
                [
                    I::ScvtfIntegerImmediate32ToDouble,
                    I::UcvtfIntegerImmediate32ToDouble,
                    I::ScvtfFixedPointImmediate32ToDouble,
                    I::UcvtfFixedPointImmediate32ToDouble,
                ],
                [
                    I::ScvtfIntegerImmediate64ToDouble,
                    I::UcvtfIntegerImmediate64ToDouble,
                    I::ScvtfFixedPointImmediate64ToDouble,
                    I::UcvtfFixedPointImmediate64ToDouble,
                ],
            ],
        ),
        (
            single(),
            [
                [
                    I::ScvtfIntegerImmediate32ToSingle,
                    I::UcvtfIntegerImmediate32ToSingle,
                    I::ScvtfFixedPointImmediate32ToSingle,
                    I::UcvtfFixedPointImmediate32ToSingle,
                ],
                [
                    I::ScvtfIntegerImmediate64ToSingle,
                    I::UcvtfIntegerImmediate64ToSingle,
                    I::ScvtfFixedPointImmediate64ToSingle,
                    I::UcvtfFixedPointImmediate64ToSingle,
                ],
            ],
        ),
    ];
    let mut checked = 0;
    for (format, by_size) in cases {
        for (size, instructions) in [(32_u32, by_size[0]), (64, by_size[1])] {
            for (index, instruction) in instructions.into_iter().enumerate() {
                let (unsigned, fixed) = (index % 2 == 1, index >= 2);
                // Fraction bits 64 - scale: a 32-bit register takes scale 32 to 63.
                let scales: &[u32] = if fixed { &[63, 40, 32] } else { &[0] };
                for &scale in scales {
                    let fbits = if fixed { 64 - i64::from(scale) } else { 0 };
                    for x in integers {
                        let low = if size == 32 { x & 0xFFFF_FFFF } else { x };
                        let value: i128 = if unsigned || low >> (size - 1) == 0 {
                            i128::from(low)
                        } else {
                            i128::from(low) - (1_i128 << size)
                        };
                        let (sign, magnitude) = (value < 0, value.unsigned_abs());
                        let nearest = if format.fraction == 52 {
                            ((value as f64) * 2.0_f64.powi(-(fbits as i32))).to_bits()
                        } else {
                            u64::from(((value as f32) * 2.0_f32.powi(-(fbits as i32))).to_bits())
                        };
                        for rmode in 0..4 {
                            let (bits, flags) =
                                directed(&format, sign, magnitude, -fbits, nearest, rmode);
                            let word = [(RD, 0), (RN, 1), (SCALE, scale)].iter().fold(
                                instruction.to_fixed_bits().value,
                                |word, (field, field_value)| {
                                    if !fixed && field.lowest_bit == SCALE.lowest_bit {
                                        return word;
                                    }
                                    (word & !field.to_bits(u32::MAX)) | field.to_bits(*field_value)
                                },
                            );
                            let mut processor = ZERO_PROCESSOR;
                            processor.general_purpose_registers[1] = x;
                            processor.vector_registers[0] = u128::MAX;
                            processor.floating_point_control = rmode << RMODE_SHIFT;
                            processor.floating_point_status = KEPT;
                            let what =
                                format!("{instruction:?} {x:#x} scale {scale} rmode {rmode}");
                            assert_eq!(
                                simulate_stated(instruction, &mut processor, word),
                                Some(Ok(None)),
                                "{what}"
                            );
                            assert_eq!(
                                (
                                    processor.vector_registers[0],
                                    processor.floating_point_status
                                ),
                                (u128::from(bits), KEPT | flags),
                                "{what}"
                            );
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1000, "{checked}");
    // scale<5> clear with a 32-bit register.
    let word = (I::ScvtfFixedPointImmediate32ToDouble.to_fixed_bits().value
        & !SCALE.to_bits(u32::MAX))
        | SCALE.to_bits(31);
    let mut processor = ZERO_PROCESSOR;
    assert_eq!(
        simulate_stated(I::ScvtfFixedPointImmediate32ToDouble, &mut processor, word),
        Some(Err(crate::Exception::UndefinedInstruction))
    );
    assert_eq!(processor, ZERO_PROCESSOR);
}

/// Half precision from integers, worked out by hand: 2049 to nearest is 2048 (ties to even) and toward plus infinity
/// 2050; 65520, half way between 65504 and 65536, overflows to infinity to nearest, and toward zero is the largest half,
/// 65504, which is no overflow, since the rounded value fits; a 64-bit 1 with 64 fraction
/// bits is 2^-64, below the smallest half denormal, so to nearest it is zero with Underflow and Inexact.
#[test]
fn half_precision_from_integers() {
    use Instruction as I;
    let run_half =
        |instruction: Instruction<Infallible>, x: u64, scale: Option<u32>, rmode: u64| {
            let scale_field = Field::new(10, 6);
            let mut word =
                (instruction.to_fixed_bits().value & !RN.to_bits(u32::MAX)) | RN.to_bits(1);
            if let Some(scale) = scale {
                word = (word & !scale_field.to_bits(u32::MAX)) | scale_field.to_bits(scale);
            }
            let mut processor = ZERO_PROCESSOR;
            processor.general_purpose_registers[1] = x;
            processor.floating_point_control = rmode << RMODE_SHIFT;
            assert_eq!(
                simulate_stated(instruction, &mut processor, word),
                Some(Ok(None)),
                "{instruction:?}"
            );
            (
                processor.vector_registers[0],
                processor.floating_point_status,
            )
        };
    assert_eq!(
        run_half(I::UcvtfIntegerImmediate32ToHalf, 2049, None, 0),
        (0x6800, IXC)
    );
    assert_eq!(
        run_half(I::UcvtfIntegerImmediate32ToHalf, 2049, None, 1),
        (0x6801, IXC)
    );
    assert_eq!(
        run_half(I::ScvtfIntegerImmediate64ToHalf, 65520, None, 0),
        (0x7C00, OFC | IXC)
    );
    assert_eq!(
        run_half(I::ScvtfIntegerImmediate64ToHalf, 65520, None, 3),
        (0x7BFF, IXC)
    );
    assert_eq!(
        run_half(I::ScvtfFixedPointImmediate64ToHalf, 1, Some(0), 0),
        (0, UFC | IXC)
    );
    assert_eq!(
        run_half(I::ScvtfIntegerImmediate32ToHalf, 0xFFFF_FFFE, None, 0),
        (0xC000, 0)
    );
}

/// A product just below a power of two that rounds up to it carries into the exponent: (2^27 - 1)(2^27 + 1) = 2^54 - 1
/// is 2^54 to nearest and 2^54 - 2 toward zero as doubles; (2^13 - 1)(2^13 + 1) = 2^26 - 1 is 2^26 to nearest and
/// 2^26 - 4 toward zero as singles.
#[test]
fn a_product_rounding_up_to_a_power_of_two_carries_into_the_exponent() {
    let toward_zero = 3 << RMODE_SHIFT;
    let (below, above) = (((1_u64 << 27) - 1) as f64, ((1_u64 << 27) + 1) as f64);
    let (below, above) = (below.to_bits(), above.to_bits());
    assert_eq!(
        run(Instruction::FmulDouble, below, above, 0),
        (0x4350_0000_0000_0000, KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FmulDouble, below, above, toward_zero),
        (0x434F_FFFF_FFFF_FFFF, KEPT | IXC)
    );
    let (below, above) = (
        u64::from(8191.0_f32.to_bits()),
        u64::from(8193.0_f32.to_bits()),
    );
    assert_eq!(
        run(Instruction::FmulSingle, below, above, 0),
        (0x4C80_0000, KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FmulSingle, below, above, toward_zero),
        (0x4C7F_FFFF, KEPT | IXC)
    );
}

/// Sets the word's fields (each five bits at its shift), puts V1 and X1 to the first operand, V2 and SP to the second,
/// and steps under FPCR: the outcome, the processor before and the processor after.
fn stepped(
    instruction: Instruction<Infallible>,
    fields: &[(u32, u32)],
    first: u64,
    second: u64,
    fpcr: u64,
) -> (
    Option<Result<Option<u64>, crate::Exception>>,
    crate::Processor<()>,
    crate::Processor<()>,
) {
    let word = fields
        .iter()
        .fold(instruction.to_fixed_bits().value, |word, (shift, value)| {
            (word & !(0x1F << shift)) | (value << shift)
        });
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    processor.vector_registers[1] = u128::from(first);
    processor.vector_registers[2] = u128::from(second);
    processor.general_purpose_registers[1] = first;
    processor.stack_pointer = second;
    processor.floating_point_control = fpcr;
    processor.floating_point_status = KEPT;
    let before = processor.clone();
    let outcome = simulate_stated(instruction, &mut processor, word);
    (outcome, before, processor)
}

/// With any one of FPCR's FEAT_AFP fields FIZ<0>, AH<1>, NEP<2> or trap enables IOE<8>, DZE<9>, OFE<10>, UFE<11>,
/// IXE<12>, IDE<15> set, named here from Arm's register description, FMUL, FNMUL, SCVTF and UCVTF state no step and
/// leave the processor as it was; with any other single bit set that they do not read (all but FZ16, RMode, FZ and DN),
/// the step is the one with FPCR zero:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register
#[test]
fn a_feature_field_or_trap_enable_states_no_step() {
    use Instruction as I;
    // Rd<4:0> 0, Rn<9:5> 1, Rm<20:16> 2, written from Arm's encodings.
    let registers: &[(u32, u32)] = &[(0, 0), (5, 1), (16, 2)];
    let integer: &[(u32, u32)] = &[(0, 0), (5, 1)];
    let cases = [
        (
            I::FmulDouble,
            registers,
            1.5_f64.to_bits(),
            3.0_f64.to_bits(),
        ),
        (
            I::FnmulDouble,
            registers,
            1.5_f64.to_bits(),
            3.0_f64.to_bits(),
        ),
        (
            I::FmulSingle,
            registers,
            u64::from(1.5_f32.to_bits()),
            u64::from(3.0_f32.to_bits()),
        ),
        (I::FnmulSingle, registers, u64::from(1.5_f32.to_bits()), 1),
        (I::FmulHalf, registers, 0x3E00, 0x4200),
        (I::FnmulHalf, registers, 0x3E00, 0x0001),
        (I::ScvtfIntegerImmediate64ToDouble, integer, 7, 0),
        (I::UcvtfIntegerImmediate32ToSingle, integer, u64::MAX, 0),
        (I::ScvtfIntegerImmediate32ToHalf, integer, 3, 0),
        (I::UcvtfFixedPointImmediate64ToDouble, integer, 12, 0),
        (I::ScvtfFixedPointImmediate64ToSingle, integer, 12, 0),
    ];
    let mut unstated = 0;
    for (instruction, fields, first, second) in cases {
        for (name, bit) in UNSTATED_CONTROLS {
            let (outcome, before, after) = stepped(instruction, fields, first, second, bit);
            assert_eq!(outcome, None, "{instruction:?} {name}");
            assert_eq!(after, before, "{instruction:?} {name}");
            unstated += 1;
        }
        let (outcome, _, after) = stepped(instruction, fields, first, second, 0);
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        let unread = UNSTATED_CONTROLS
            .iter()
            .fold(READ_CONTROLS, |bits, (_, bit)| bits | bit);
        for bit in (0..u64::BITS).map(|shift| 1_u64 << shift) {
            if unread & bit != 0 {
                continue;
            }
            let (other_outcome, _, mut other) = stepped(instruction, fields, first, second, bit);
            other.floating_point_control = 0;
            assert_eq!(other_outcome, outcome, "{instruction:?} fpcr {bit:#x}");
            assert_eq!(other, after, "{instruction:?} fpcr {bit:#x}");
        }
    }
    assert_eq!(unstated, 11 * 9);
}

/// SCVTF and UCVTF read register 31 as XZR, never SP: with SP holding 5, X31 converts as zero, +0.0:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SCVTF--scalar--integer---Signed-integer-convert-to-floating-point--scalar--
#[test]
fn a_conversion_reads_register_thirty_one_as_zero() {
    use Instruction as I;
    for instruction in [
        I::ScvtfIntegerImmediate64ToDouble,
        I::UcvtfIntegerImmediate64ToDouble,
        I::ScvtfIntegerImmediate32ToSingle,
        I::ScvtfFixedPointImmediate64ToDouble,
    ] {
        let (outcome, _, after) = stepped(instruction, &[(0, 0), (5, 31)], 9, 5, 0);
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        assert_eq!(after.vector_registers[0], 0, "{instruction:?}");
        assert_eq!(after.floating_point_status, KEPT, "{instruction:?}");
    }
}
