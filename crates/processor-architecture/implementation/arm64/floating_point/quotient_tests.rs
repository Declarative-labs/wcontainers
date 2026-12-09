//! FDIV through the step relation's simulation, against the chip's own `f64` and `f32` division (to nearest, ties to
//! even), which shares no code with the model: the other rounding modes step the nearest value by one place toward the
//! exact quotient's side, found by comparing the dividend with the nearest value times the divisor exactly, as IEEE
//! 754 defines them; Inexact where they differ. Overflow, underflow, NaNs, infinities, zeros and half precision against
//! values worked out by hand from Arm's FPDiv.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{DN, FZ, FZ16, IDC, IOC, IXC, OFC, RMODE_SHIFT, UFC};
use crate::step::simulate_stated;
use crate::{Instruction, ZERO_PROCESSOR};

/// FPSR.DZC<1>, Divide by Zero's cumulative flag, from Arm's register description:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPSR--Floating-point-Status-Register
const DZC: u64 = 1 << 1;
/// A bit of FPSR no division raises, which each keeps.
const KEPT: u64 = 1 << 31;

/// Runs FDIV with Rd 0, Rn 1, Rm 2 (bits 4:0, 9:5 and 20:16 of Arm's encoding), each source register holding ones above
/// the precision's `width` bits; gives V0 and FPSR after.
fn run(instruction: Instruction<Infallible>, n: u64, m: u64, width: u32, fpcr: u64) -> (u128, u64) {
    let word = instruction.to_fixed_bits().value | (1 << 5) | (2 << 16);
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    let above = u128::MAX << width;
    processor.vector_registers[1] = above | u128::from(n);
    processor.vector_registers[2] = above | u128::from(m);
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

/// A finite value's magnitude as a whole number and a power of two, from IEEE 754's layout of `fraction` bits and the
/// exponent bias.
fn dyadic(bits: u64, fraction: u32, bias: i32) -> (u128, i32) {
    let exponent = ((bits >> fraction) & ((1 << (63 - fraction).min(11)) - 1)) as i32;
    let field = u128::from(bits & ((1 << fraction) - 1));
    if exponent == 0 {
        (field, 1 - bias - fraction as i32)
    } else {
        (field | (1 << fraction), exponent - bias - fraction as i32)
    }
}

/// Compares `m1 * 2^e1` with `m2 * 2^e2` exactly.
fn compare(m1: u128, e1: i32, m2: u128, e2: i32) -> Ordering {
    match (m1, m2) {
        (0, 0) => Ordering::Equal,
        (0, _) => Ordering::Less,
        (_, 0) => Ordering::Greater,
        _ => {
            let (z1, z2) = (m1.leading_zeros(), m2.leading_zeros());
            (e1 - z1 as i32)
                .cmp(&(e2 - z2 as i32))
                .then((m1 << z1).cmp(&(m2 << z2)))
        }
    }
}

/// The format's layout: fraction bits, exponent bias, sign bit.
struct Format {
    fraction: u32,
    bias: i32,
    sign: u64,
}

/// Each rounding mode's result and flags of `a / b` for two positive or negative normal values whose quotient is a normal
/// value: to nearest the chip's, the others one place from it toward the exact quotient where it is inexact.
fn expected(format: &Format, a: u64, b: u64, nearest: u64) -> [(u64, u64); 4] {
    let magnitude = |bits: u64| bits & (format.sign - 1);
    let (ma, ea) = dyadic(magnitude(a), format.fraction, format.bias);
    let (mb, eb) = dyadic(magnitude(b), format.fraction, format.bias);
    let (mq, eq) = dyadic(magnitude(nearest), format.fraction, format.bias);
    // |a| against |nearest| * |b|: above means the exact quotient's magnitude is above the nearest's.
    let side = compare(ma, ea, mq * mb, eq + eb);
    let negative = nearest & format.sign != 0;
    let (up, down) = (nearest + 1, nearest - 1);
    let flags = if side == Ordering::Equal { 0 } else { IXC };
    // The value one place toward plus infinity is one more in magnitude for a positive value, one less for a negative.
    let (toward_plus, toward_minus) = match (side, negative) {
        (Ordering::Equal, _) => (nearest, nearest),
        (Ordering::Greater, false) => (up, nearest),
        (Ordering::Less, false) => (nearest, down),
        (Ordering::Greater, true) => (nearest, up),
        (Ordering::Less, true) => (down, nearest),
    };
    let toward_zero = match side {
        Ordering::Less => down,
        _ => nearest,
    };
    [
        (nearest, flags),
        (toward_plus, flags),
        (toward_minus, flags),
        (toward_zero, flags),
    ]
}

/// Mantissas from 1 to 2 (1, 1.5, 1.25, one place above 1, one place below 2, and pseudo-random ones) times powers of two
/// from 2^-40 to 2^40, of both signs, as bits of the format.
fn operands(format: &Format) -> Vec<u64> {
    let mut mantissas = Vec::from([
        0,
        1 << (format.fraction - 1),
        1 << (format.fraction - 2),
        1,
        (1 << format.fraction) - 1,
    ]);
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..11 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        mantissas.push((state >> 11) & ((1 << format.fraction) - 1));
    }
    let mut values = Vec::new();
    for (index, mantissa) in mantissas.iter().enumerate() {
        for exponent in [-40, -3, 0, 1, 17, 40] {
            let biased = (format.bias + exponent) as u64;
            let sign = if index % 2 == 1 { format.sign } else { 0 };
            values.push(sign | (biased << format.fraction) | mantissa);
        }
    }
    values
}

/// FDIV of doubles and singles in each rounding mode against the chip's division to nearest and the exact quotient's
/// side of it: https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FDIV--scalar---Floating-point-divide--scalar--
#[test]
fn quotients_round_the_real_quotient_in_each_mode() {
    let double = Format {
        fraction: 52,
        bias: 1023,
        sign: 1 << 63,
    };
    let single = Format {
        fraction: 23,
        bias: 127,
        sign: 1 << 31,
    };
    let mut checked = 0;
    for (format, instruction, width) in [
        (&double, Instruction::FdivDouble, 64),
        (&single, Instruction::FdivSingle, 32),
    ] {
        let values = operands(format);
        for &a in &values {
            for &b in &values {
                let nearest = if width == 64 {
                    (f64::from_bits(a) / f64::from_bits(b)).to_bits()
                } else {
                    u64::from((f32::from_bits(a as u32) / f32::from_bits(b as u32)).to_bits())
                };
                for (mode, (result, flags)) in
                    expected(format, a, b, nearest).into_iter().enumerate()
                {
                    let fpcr = (mode as u64) << RMODE_SHIFT;
                    assert_eq!(
                        run(instruction, a, b, width, fpcr),
                        (u128::from(result), KEPT | flags),
                        "{instruction:?} {a:#x} / {b:#x} mode {mode}"
                    );
                    checked += 1;
                }
            }
        }
    }
    // 96 values of each format, every pair, four modes.
    assert_eq!(checked, 2 * 96 * 96 * 4);
}

/// FPDiv's NaNs, infinities and zeros: FPProcessNaNs takes the first signaling NaN made quiet with Invalid Operation,
/// else the first quiet NaN, or the default NaN where FPCR.DN is set; an infinity over an infinity and a zero over a
/// zero give the default NaN with Invalid Operation; an infinite dividend or a zero divisor an infinity, with Divide by
/// Zero only where the dividend is finite; a zero dividend or an infinite divisor a zero; each of the signs' exclusive
/// or: https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPDiv.3
#[test]
fn special_operands_of_quotients_give_what_arm_gives() {
    let (quiet, signaling) = (0x7FF8_0000_0000_0001_u64, 0x7FF0_0000_0000_0002_u64);
    let other_quiet = 0xFFF8_0000_0000_0003_u64;
    let infinity = 0x7FF0_0000_0000_0000_u64;
    let sign = 1_u64 << 63;
    let default = 0x7FF8_0000_0000_0000_u64;
    let (one, zero) = (1.0_f64.to_bits(), 0_u64);
    // (Vn, Vm, FPCR, result, flags)
    let cases = [
        (quiet, signaling, 0, signaling | (1 << 51), IOC),
        (signaling, quiet, 0, signaling | (1 << 51), IOC),
        (other_quiet, quiet, 0, other_quiet, 0),
        (one, other_quiet, 0, other_quiet, 0),
        (one, signaling, DN, default, IOC),
        (quiet, one, DN, default, 0),
        (infinity, infinity | sign, 0, default, IOC),
        (zero, zero | sign, 0, default, IOC),
        (one, zero, 0, infinity, DZC),
        (one | sign, zero, 0, infinity | sign, DZC),
        (one, zero | sign, 0, infinity | sign, DZC),
        (infinity, zero, 0, infinity, 0),
        (infinity | sign, one, 0, infinity | sign, 0),
        (zero, one, 0, zero, 0),
        (zero | sign, one, 0, zero | sign, 0),
        (zero, infinity | sign, 0, zero | sign, 0),
        (one, infinity, 0, zero, 0),
        (one | sign, infinity, 0, zero | sign, 0),
    ];
    for (n, m, fpcr, result, flags) in cases {
        assert_eq!(
            run(Instruction::FdivDouble, n, m, 64, fpcr),
            (u128::from(result), KEPT | flags),
            "{n:#x} / {m:#x} fpcr {fpcr:#x}"
        );
    }
}

/// Overflow and underflow: the largest double over one half overflows to infinity to nearest and toward plus infinity,
/// to the largest normal value toward zero, with Overflow and Inexact; the smallest normal value over 3 is a denormal
/// the chip's division gives, inexact, so with Underflow; over 2 it is an exact denormal, with neither; under FZ a tiny
/// quotient is a zero with Underflow and no Inexact, and a denormal operand counts as a zero with Input Denormal:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5
#[test]
fn overflow_underflow_and_flush_to_zero() {
    use Instruction as I;
    let (largest, smallest) = (f64::MAX.to_bits(), f64::MIN_POSITIVE.to_bits());
    let (half, one, two, three) = (
        0.5_f64.to_bits(),
        1.0_f64.to_bits(),
        2.0_f64.to_bits(),
        3.0_f64.to_bits(),
    );
    let infinity = 0x7FF0_0000_0000_0000_u64;
    let toward_zero = 3 << RMODE_SHIFT;
    assert_eq!(
        run(I::FdivDouble, largest, half, 64, 0),
        (u128::from(infinity), KEPT | OFC | IXC)
    );
    assert_eq!(
        run(I::FdivDouble, largest, half, 64, 1 << RMODE_SHIFT),
        (u128::from(infinity), KEPT | OFC | IXC)
    );
    assert_eq!(
        run(I::FdivDouble, largest, half, 64, toward_zero),
        (u128::from(largest), KEPT | OFC | IXC)
    );
    let third = (f64::MIN_POSITIVE / 3.0).to_bits();
    assert!(third < smallest);
    assert_eq!(
        run(I::FdivDouble, smallest, three, 64, 0),
        (u128::from(third), KEPT | UFC | IXC)
    );
    assert_eq!(
        run(I::FdivDouble, smallest, two, 64, 0),
        (u128::from(smallest / 2), KEPT)
    );
    assert_eq!(run(I::FdivDouble, smallest, three, 64, FZ), (0, KEPT | UFC));
    assert_eq!(run(I::FdivDouble, 1, one, 64, FZ), (0, KEPT | IDC));
    assert_eq!(
        run(I::FdivDouble, one, 1, 64, FZ),
        (u128::from(infinity), KEPT | DZC | IDC)
    );
    // Without FZ a denormal divides as its value: 2^-1074 over 2^-1074 is one.
    assert_eq!(run(I::FdivDouble, 1, 1, 64, 0), (u128::from(one), KEPT));
}

/// In each precision, a quotient below the smallest normal value under the precision's flush control (FZ16 for half,
/// FZ for single and double) is the zero of its own sign, with Underflow alone; under the other precision's control it
/// keeps its exact denormal with no flag: FPRoundBase's `result = FPZero(sign, N)` with FPSR.UFC set:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5
#[test]
fn a_tiny_quotient_flushes_to_the_zero_of_its_sign_in_every_precision() {
    // (instruction, its width, the smallest normal value, two, the sign bit, the exact denormal of their quotient, the
    // precision's flush control, the other one), from IEEE 754's binary16, binary32 and binary64.
    let precisions = [
        (
            Instruction::FdivHalf,
            16,
            0x0400,
            0x4000,
            1 << 15,
            0x0200,
            FZ16,
            FZ,
        ),
        (
            Instruction::FdivSingle,
            32,
            0x0080_0000,
            0x4000_0000,
            1 << 31,
            1 << 22,
            FZ,
            FZ16,
        ),
        (
            Instruction::FdivDouble,
            64,
            1 << 52,
            0x4000_0000_0000_0000,
            1 << 63,
            1 << 51,
            FZ,
            FZ16,
        ),
    ];
    let mut tries = 0;
    for (instruction, width, smallest_normal, two, sign_bit, denormal, flush, other) in precisions {
        for sign in [0, sign_bit] {
            assert_eq!(
                run(instruction, smallest_normal | sign, two, width, flush),
                (u128::from(sign), KEPT | UFC),
                "{instruction:?} {sign:#x}"
            );
            assert_eq!(
                run(instruction, smallest_normal, two | sign, width, flush),
                (u128::from(sign), KEPT | UFC),
                "{instruction:?} {sign:#x}"
            );
            assert_eq!(
                run(instruction, smallest_normal | sign, two, width, other),
                (u128::from(denormal | sign), KEPT),
                "{instruction:?} {sign:#x}"
            );
            tries += 3;
        }
    }
    assert_eq!(tries, 3 * 2 * 3);
}

/// Half precision against values worked out by hand from IEEE 754 binary16: 1/3 lies between 0x3555 (1365/4096) and
/// 0x3556, nearer the first, so to nearest and toward zero 0x3555 and toward plus infinity 0x3556, inexact; 1/2 is
/// 0x3800 exactly; 65504/0.5 overflows; 1/0 is infinity with Divide by Zero; FZ16 flushes a denormal dividend with no
/// Input Denormal; ftype 10 is UNDEFINED.
#[test]
fn half_precision_quotients() {
    use Instruction as I;
    let (one, two, three, half) = (0x3C00_u64, 0x4000_u64, 0x4200_u64, 0x3800_u64);
    assert_eq!(run(I::FdivHalf, one, three, 16, 0), (0x3555, KEPT | IXC));
    assert_eq!(
        run(I::FdivHalf, one, three, 16, 3 << RMODE_SHIFT),
        (0x3555, KEPT | IXC)
    );
    assert_eq!(
        run(I::FdivHalf, one, three, 16, 1 << RMODE_SHIFT),
        (0x3556, KEPT | IXC)
    );
    assert_eq!(run(I::FdivHalf, one, two, 16, 0), (u128::from(half), KEPT));
    assert_eq!(
        run(I::FdivHalf, 0x7BFF, half, 16, 0),
        (0x7C00, KEPT | OFC | IXC)
    );
    assert_eq!(run(I::FdivHalf, one, 0, 16, 0), (0x7C00, KEPT | DZC));
    assert_eq!(run(I::FdivHalf, 0x0001, one, 16, FZ16), (0, KEPT));
    assert_eq!(run(I::FdivHalf, 0x0001, one, 16, FZ), (0x0001, KEPT));
    let word = (I::FdivDouble.to_fixed_bits().value & !(0b11 << 22)) | (0b10 << 22);
    let mut processor = ZERO_PROCESSOR;
    assert_eq!(
        simulate_stated(I::FdivDouble, &mut processor, word),
        Some(Err(crate::Exception::UndefinedInstruction))
    );
    assert_eq!(processor, ZERO_PROCESSOR);
}
