//! FRECPE, FRSQRTE, FRECPX, FRECPS, FRSQRTS and FCVTXN through the step relation's simulation: against the chip running
//! the test, whose own instructions `core::arch::aarch64` reaches under Linux's FPCR of zero, and, for what the chip
//! cannot give here (FPCR's other fields, the flags, half precision's own range), against values worked out by hand
//! from Arm's text. None of it shares code with the model.

use core::convert::Infallible;

use crate::floating_point::documented_bits::{DN, FZ, FZ16, IDC, IOC, IXC, OFC, RMODE_SHIFT, UFC};
use crate::step::simulate_stated;
use crate::{Exception, Instruction, Processor, ZERO_PROCESSOR};

/// FPSR.DZC, Divide by Zero's cumulative flag, bit 1:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPSR--Floating-point-Status-Register
const DZC: u64 = 1 << 1;

/// A bit of FPSR no lane raises, which every step keeps.
const KEPT: u64 = 1 << 31;

/// The registers the tests name: d, n, m.
const D: u32 = 3;
const N: u32 = 1;
const M: u32 = 2;

/// The word of an encoding from its fixed bits: Q<30>, sz<22>, Rm<20:16> (ignored where fixed), Rn<9:5>, Rd<4:0>.
fn word(instruction: Instruction<Infallible>, q: u32, sz: u32) -> u32 {
    let fixed = instruction.to_fixed_bits();
    fixed.value | (((q << 30) | (sz << 22) | (M << 16)) & !fixed.mask) | (N << 5) | D
}

/// The instruction applied to the word from a processor whose registers hold bits of their own, then those given, with
/// FPCR as given and FPSR holding `KEPT`; the outcome and the processor after.
fn stepped(
    instruction: Instruction<Infallible>,
    word: u32,
    registers: &[(u32, u128)],
    fpcr: u64,
) -> (Option<Result<Option<u64>, Exception>>, Processor<()>) {
    let mut processor = ZERO_PROCESSOR;
    for (index, register) in processor.vector_registers.iter_mut().enumerate() {
        *register = 0x0F0E_0D0C_0B0A_0908_0706_0504_0302_0100_u128.rotate_left(9 * index as u32);
    }
    for &(number, value) in registers {
        processor.vector_registers[number as usize] = value;
    }
    processor.floating_point_control = fpcr;
    processor.floating_point_status = KEPT;
    let outcome = simulate_stated(instruction, &mut processor, word);
    (outcome, processor)
}

/// The lanes of `esize` bits joined, the first lowest.
fn joined(lanes: &[u64], esize: u32) -> u128 {
    lanes
        .iter()
        .enumerate()
        .map(|(index, lane)| u128::from(*lane) << (index as u32 * esize))
        .sum()
}

/// One lane: the instruction of the word on n (and m) under FPCR, the destination's value and the flags it raised.
fn one(
    instruction: Instruction<Infallible>,
    word: u32,
    n: u128,
    m: u128,
    fpcr: u64,
) -> (u128, u64) {
    let (outcome, after) = stepped(instruction, word, &[(N, n), (M, m)], fpcr);
    assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {word:#x}");
    assert_eq!(after.floating_point_status & KEPT, KEPT);
    (
        after.vector_registers[D as usize],
        after.floating_point_status & !KEPT,
    )
}

/// Bit patterns from xorshift64: every third one's exponent pushed to the bottom or the top of its range, so that
/// denormals, zeros, infinities, NaNs and the estimates' bounds come often.
struct Patterns(u64);

impl Patterns {
    fn next(&mut self, esize: u32) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let (exponent_bits, fraction_bits) = if esize == 32 { (8, 23) } else { (11, 52) };
        let bits = self.0 >> (64 - esize);
        let pushed = (self.0 >> 3) % 3;
        let low = (self.0 >> 5) & 3;
        let ones = (1u64 << exponent_bits) - 1;
        let exponent = match pushed {
            0 => low,
            1 => ones - low,
            _ => return bits,
        };
        let sign = bits & (1 << (esize - 1));
        sign | (exponent << fraction_bits) | (bits & ((1 << fraction_bits) - 1))
    }
}

/// RecipEstimate worked in floating point from Arm's text, sharing nothing with the model: `a / 512` in 0.5 to 1.0,
/// taken at the middle of its step `(2a + 1) / 1024`; 512 over that rounded down (never a whole number, 2a + 1 being
/// odd and above 1), then halved to the nearest, an estimate in steps of 1/256.
fn reference_reciprocal(a: u64) -> u64 {
    let middle = (2 * a + 1) as f64 / 1024.0;
    let b = (512.0 / middle).floor();
    ((b + 1.0) / 2.0).floor() as u64
}

/// RecipSqrtEstimate from Arm's text, by another route than its loop: the largest b with `a * b * b < 2^28` from the
/// floating-point square root of `2^28 / a`, put right by whole steps; a taken at the middle of its step as Arm takes
/// it (units of 1/512 below 256, of 1/256 from there with the bottom bit discarded).
fn reference_root(scaled: u64) -> u64 {
    let a = if scaled < 256 {
        2 * scaled + 1
    } else {
        (scaled / 2 * 2 + 1) * 2
    };
    let mut b = ((1u64 << 28) as f64 / a as f64).sqrt().floor() as u64;
    while a * b * b >= 1 << 28 {
        b -= 1;
    }
    while a * (b + 1) * (b + 1) < 1 << 28 {
        b += 1;
    }
    b.div_ceil(2)
}

/// The three precisions as (instruction forms, fraction bits, exponent bits, sz).
const FORMATS: [(
    Instruction<Infallible>,
    Instruction<Infallible>,
    u32,
    u32,
    u32,
); 3] = [
    (
        Instruction::FrecpeScalarRegister16,
        Instruction::FrsqrteScalarRegister16,
        10,
        5,
        0,
    ),
    (
        Instruction::FrecpeScalarRegister,
        Instruction::FrsqrteScalarRegister,
        23,
        8,
        0,
    ),
    (
        Instruction::FrecpeScalarRegister,
        Instruction::FrsqrteScalarRegister,
        52,
        11,
        1,
    ),
];

/// FRECPE and FRSQRTE of half, single and double precision on every step of the estimate and normal operands of either
/// sign across the exponents whose estimate is normal: FRECPE is the sign, the exponent `2 * bias - 1 - exp` and
/// RecipEstimate of `'1':fraction<top 8>`; FRSQRTE the exponent `(3 * bias - 1 - exp) DIV 2` and RecipSqrtEstimate of
/// `'1':fraction<top 8>` for an even exponent, `'01':fraction<top 7>` for an odd one; the fraction bits below the
/// estimate's are zero and those below the operand's top ones change nothing:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecipEstimate.2
#[test]
fn each_estimate_is_arms_formula_on_every_step() {
    let mut checked = 0;
    for (reciprocal, root, fraction_bits, exponent_bits, sz) in FORMATS {
        let bias = (1u64 << (exponent_bits - 1)) - 1;
        let low = 0x5A5A_5A5A_5A5A_5A5A & ((1u64 << (fraction_bits - 8)) - 1);
        let sign = 1u64 << (fraction_bits + exponent_bits);
        for exponent in [
            1,
            2,
            3,
            bias - 1,
            bias,
            bias + 1,
            2 * bias - 3,
            2 * bias - 2,
        ] {
            for top in 0..256u64 {
                let operand = (exponent << fraction_bits) | (top << (fraction_bits - 8)) | low;
                let estimate = reference_reciprocal(256 + top) % 256;
                let expected = ((2 * bias - 1 - exponent) << fraction_bits)
                    | (estimate << (fraction_bits - 8));
                for signed in [0, sign] {
                    let (value, raised) = one(
                        reciprocal,
                        word(reciprocal, 1, sz),
                        u128::from(operand | signed),
                        0,
                        0,
                    );
                    assert_eq!(
                        (value, raised),
                        (u128::from(expected | signed), 0),
                        "{reciprocal:?} {operand:#x}"
                    );
                    checked += 1;
                }
                let scaled = if exponent % 2 == 0 {
                    256 + top
                } else {
                    128 + top / 2
                };
                let estimate = reference_root(scaled) % 256;
                let expected = (((3 * bias - 1 - exponent) / 2) << fraction_bits)
                    | (estimate << (fraction_bits - 8));
                let (value, raised) = one(root, word(root, 1, sz), u128::from(operand), 0, 0);
                assert_eq!(
                    (value, raised),
                    (u128::from(expected), 0),
                    "{root:?} {operand:#x}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 3 * 8 * 256 * 3);
}

/// The single nearest each finite double, rounded to odd instead (FPRounding_ODD) through the host's own conversion,
/// which rounds to the nearest: exact values as they are, else the neighbour toward zero with its lowest bit set; so
/// beyond the singles the largest normal single, below the denormals the smallest one, of the value's sign.
fn odd_single(value: f64) -> u64 {
    let nearest = value as f32;
    if f64::from(nearest) == value {
        return u64::from(nearest.to_bits());
    }
    let toward_zero = if f64::from(nearest).abs() > value.abs() {
        f32::from_bits(nearest.to_bits() - 1)
    } else {
        nearest
    };
    u64::from(toward_zero.to_bits() | 1)
}

/// Patterns of the precision that are not NaNs.
fn not_nan(patterns: &mut Patterns, esize: u32) -> u64 {
    loop {
        let bits = patterns.next(esize);
        let is_nan = if esize == 32 {
            f32::from_bits(bits as u32).is_nan()
        } else {
            f64::from_bits(bits).is_nan()
        };
        if !is_nan {
            return bits;
        }
    }
}

/// FRECPS, FRSQRTS and FRECPX of singles and doubles, vector and scalar, and FCVTXN, FCVTXN2 and the scalar FCVTXN, on
/// 1,500 rounds of patterns that are not NaNs, against the host's IEEE 754 arithmetic under FPCR zero: FRECPS is
/// `2 - n * m` fused, which `mul_add` of -n is, but 2.0 for an infinity times a zero; FRSQRTS `(3 - n * m) / 2` rounded
/// once, the fused value halved where that is exact (at least twice the smallest normal, or a zero or an infinity), but
/// 1.5 for an infinity times a zero; FRECPX `2^(1 - k)` with the operand's sign for a normal operand of magnitude in
/// `[2^k, 2^(k + 1))`; FCVTXN `odd_single` of each double:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecipStepFused.2
#[test]
fn steps_exponents_and_odd_conversions_are_the_hosts_ieee_results() {
    use Instruction as I;
    let mut patterns = Patterns(0x2545_F491_4F6C_DD1D);
    let mut checked = 0;
    let mut skipped = 0;
    for _ in 0..1_500 {
        for (instruction, scalar) in [
            (I::FrecpsVectorRegister, false),
            (I::FrecpsScalar, true),
            (I::FrsqrtsVectorRegister, false),
            (I::FrsqrtsScalar, true),
            (I::FrecpxScalarRegister, true),
        ] {
            for (sz, esize) in [(0, 32), (1, 64)] {
                let lanes = if scalar { 1 } else { (128 / esize) as usize };
                let mut n = [0u64; 4];
                let mut m = [0u64; 4];
                let mut expected = [0u64; 4];
                let mut lane = 0;
                while lane < lanes {
                    let (first, second) =
                        (not_nan(&mut patterns, esize), not_nan(&mut patterns, esize));
                    let host = |first: u64, second: u64| -> Option<u64> {
                        macro_rules! step {
                            ($float:ty, $bits:ty, $min:expr) => {{
                                let (a, b) = (<$float>::from_bits(first as $bits), <$float>::from_bits(second as $bits));
                                let infinity_times_zero =
                                    (a.is_infinite() && b == 0.0) || (a == 0.0 && b.is_infinite());
                                match instruction {
                                    I::FrecpsVectorRegister | I::FrecpsScalar if infinity_times_zero => {
                                        Some((2.0 as $float).to_bits() as u64)
                                    }
                                    I::FrecpsVectorRegister | I::FrecpsScalar => {
                                        Some((-a).mul_add(b, 2.0).to_bits() as u64)
                                    }
                                    I::FrsqrtsVectorRegister | I::FrsqrtsScalar if infinity_times_zero => {
                                        Some((1.5 as $float).to_bits() as u64)
                                    }
                                    I::FrsqrtsVectorRegister | I::FrsqrtsScalar => {
                                        // An infinite fused value of finite operands may be finite once halved, as
                                        // Arm rounds it.
                                        let fused = (-a).mul_add(b, 3.0);
                                        let infinite = a.is_infinite() || b.is_infinite();
                                        (fused == 0.0
                                            || (fused.is_infinite() && infinite)
                                            || (fused.is_finite() && fused.abs() >= 2.0 * $min))
                                            .then(|| (fused / 2.0).to_bits() as u64)
                                    }
                                    _ => (a.is_normal()).then(|| {
                                        let k = a.abs().log2().floor() as i32;
                                        let k = if (2.0 as $float).powi(k) > a.abs() {
                                            k - 1
                                        } else if (2.0 as $float).powi(k + 1) <= a.abs() {
                                            k + 1
                                        } else {
                                            k
                                        };
                                        (2.0 as $float).powi(1 - k).copysign(a).to_bits() as u64
                                    }),
                                }
                            }};
                        }
                        if esize == 32 {
                            step!(f32, u32, f32::MIN_POSITIVE)
                        } else {
                            step!(f64, u64, f64::MIN_POSITIVE)
                        }
                    };
                    if let Some(value) = host(first, second) {
                        (n[lane], m[lane], expected[lane]) = (first, second, value);
                        lane += 1;
                    } else {
                        skipped += 1;
                    }
                }
                let (value, _) = one(
                    instruction,
                    word(instruction, 1, sz),
                    joined(&n[..lanes], esize),
                    joined(&m[..lanes], esize),
                    0,
                );
                assert_eq!(
                    value,
                    joined(&expected[..lanes], esize),
                    "{instruction:?} sz {sz} {n:x?} {m:x?}"
                );
                checked += lanes;
            }
        }
        let doubles = [not_nan(&mut patterns, 64), not_nan(&mut patterns, 64)];
        let narrowed = doubles.map(|bits| odd_single(f64::from_bits(bits)));
        let source = joined(&doubles, 64);
        let kept = 0x0123_4567_89AB_CDEF_u128;
        let (outcome, after) = stepped(
            I::FcvtxnVector,
            word(I::FcvtxnVector, 0, 1),
            &[(N, source), (D, (u128::MAX << 64) | kept)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)));
        assert_eq!(
            after.vector_registers[D as usize],
            joined(&narrowed, 32),
            "{doubles:x?}"
        );
        let (_, after) = stepped(
            I::FcvtxnVector,
            word(I::FcvtxnVector, 1, 1),
            &[(N, source), (D, (u128::MAX << 64) | kept)],
            0,
        );
        assert_eq!(
            after.vector_registers[D as usize],
            (joined(&narrowed, 32) << 64) | kept,
            "{doubles:x?}"
        );
        let (value, _) = one(I::FcvtxnScalar, word(I::FcvtxnScalar, 1, 1), source, 0, 0);
        assert_eq!(value, u128::from(narrowed[0]), "{doubles:x?}");
        checked += 5;
    }
    // 1,500 rounds of (4 + 2) lanes of each vector form, 2 of each of the three scalar forms, and 5 of FCVTXN.
    assert_eq!(checked, 1_500 * (2 * 6 + 3 * 2 + 5));
    // Pairs the host cannot give (a halved fused value near the denormals or past the largest value, FRECPX of a zero,
    // a denormal or an infinity) are drawn again.
    assert!(skipped > 0);
}

/// What the chip under Linux's FPCR cannot show: each estimate's flags and FPCR's fields, worked out from Arm's text.
/// FRECPE: a zero gives the infinity of its sign and Divide by Zero; an infinity a zero; a denormal below 2^-128 (so
/// below 2^(F-2) smallest denormals) overflows with Overflow and Inexact, to infinity to the nearest and toward its own
/// infinity, else to the largest normal; at or above 2^126 a zero with Underflow where FZ is set (2^126's estimate is
/// otherwise the denormal 0x007FC000: exponent 253 - 253 = 0, fraction 2^51 plus 255 * 2^44 halved); a denormal FZ
/// flushes is a zero, with Input Denormal:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecipEstimate.2
#[test]
fn frecpe_of_zeros_infinities_and_the_bounds_raises_what_arm_says() {
    let instruction = Instruction::FrecpeScalarRegister;
    let at = word(instruction, 1, 0);
    let rmode = |mode: u64| mode << RMODE_SHIFT;
    for (operand, fpcr, expected) in [
        (0x0000_0000, 0, (0x7F80_0000, DZC)),
        (0x8000_0000, 0, (0xFF80_0000, DZC)),
        (0x7F80_0000, 0, (0x0000_0000, 0)),
        (0xFF80_0000, 0, (0x8000_0000, 0)),
        (0x0000_0001, 0, (0x7F80_0000, OFC | IXC)),
        (0x0000_0001, rmode(1), (0x7F80_0000, OFC | IXC)),
        (0x0000_0001, rmode(2), (0x7F7F_FFFF, OFC | IXC)),
        (0x0000_0001, rmode(3), (0x7F7F_FFFF, OFC | IXC)),
        (0x801F_FFFF, rmode(1), (0xFF7F_FFFF, OFC | IXC)),
        (0x801F_FFFF, rmode(2), (0xFF80_0000, OFC | IXC)),
        (0x7E80_0000, 0, (0x007F_C000, 0)),
        (0x7E80_0000, FZ, (0x0000_0000, UFC)),
        (0xFE80_0000, FZ, (0x8000_0000, UFC)),
        (0x7E7F_FFFF, FZ, (0x0080_0000, 0)),
        (0x0040_0000, FZ, (0x7F80_0000, DZC | IDC)),
        (0x7F80_0001, 0, (0x7FC0_0001, IOC)),
        (0x7F80_0001, DN, (0x7FC0_0000, IOC)),
    ] {
        assert_eq!(
            one(instruction, at, operand, 0, fpcr),
            expected,
            "{operand:#x} {fpcr:#x}"
        );
    }
    // Half precision: 1.0's estimate 0x3BFC (RecipEstimate of 256 is 511, exponent 29 - 15); the smallest denormal,
    // 2^-24, below 2^-16, overflows; with FZ16 it is a zero, with no Input Denormal; 2^14 is flushed to a zero with
    // Underflow under FZ16.
    let instruction = Instruction::FrecpeScalarRegister16;
    let at = word(instruction, 1, 0);
    for (operand, fpcr, expected) in [
        (0x3C00, 0, (0x3BFC, 0)),
        (0x0001, 0, (0x7C00, OFC | IXC)),
        (0x0001, FZ16, (0x7C00, DZC)),
        (0x7400, FZ16, (0x0000, UFC)),
        (0x7400, FZ, (0x03FE, 0)),
    ] {
        assert_eq!(
            one(instruction, at, operand, 0, fpcr),
            expected,
            "{operand:#x} {fpcr:#x}"
        );
    }
}

/// FRSQRTE: a zero gives the infinity of its sign and Divide by Zero; any other negative operand, an infinity too, the
/// default NaN and Invalid Operation; plus infinity a positive zero; a denormal FZ flushes is a zero, with Input
/// Denormal; half precision's 1.0 is 0x3BFC (an odd exponent: RecipSqrtEstimate of 128 is 511, exponent
/// (44 - 15) DIV 2 = 14); FPCR's mode changes nothing:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRSqrtEstimate.2
#[test]
fn frsqrte_of_zeros_negatives_and_infinities_raises_what_arm_says() {
    let instruction = Instruction::FrsqrteScalarRegister;
    let at = word(instruction, 1, 0);
    for (operand, fpcr, expected) in [
        (0x0000_0000, 0, (0x7F80_0000, DZC)),
        (0x8000_0000, 0, (0xFF80_0000, DZC)),
        (0xBF80_0000, 0, (0x7FC0_0000, IOC)),
        (0xFF80_0000, 0, (0x7FC0_0000, IOC)),
        (0x7F80_0000, 0, (0x0000_0000, 0)),
        (0x0040_0000, FZ, (0x7F80_0000, DZC | IDC)),
        (0x8040_0000, FZ, (0xFF80_0000, DZC | IDC)),
        (0x3F80_0000, 3 << RMODE_SHIFT, (0x3F7F_8000, 0)),
    ] {
        assert_eq!(
            one(instruction, at, operand, 0, fpcr),
            expected,
            "{operand:#x} {fpcr:#x}"
        );
    }
    let instruction = Instruction::FrsqrteScalarRegister16;
    let at = word(instruction, 1, 0);
    for (operand, fpcr, expected) in [
        (0x3C00, 0, (0x3BFC, 0)),
        (0x0001, FZ16, (0x7C00, DZC)),
        (0xBC00, 0, (0x7E00, IOC)),
    ] {
        assert_eq!(
            one(instruction, at, operand, 0, fpcr),
            expected,
            "{operand:#x} {fpcr:#x}"
        );
    }
}

/// FRECPX: the sign, the exponent inverted and a zero fraction, but for a zero exponent all ones less one; a NaN as
/// FPProcessNaN gives it; a denormal FZ flushes still has a zero exponent, raising Input Denormal: 1.0 to 2.0, -3.0 to
/// -1.0, the smallest denormal to 2^127, and halves alike:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecpX.2
#[test]
fn frecpx_inverts_the_exponent_as_arm_says() {
    let instruction = Instruction::FrecpxScalarRegister;
    let at = word(instruction, 1, 0);
    for (operand, fpcr, expected) in [
        (0x3F80_0000, 0, (0x4000_0000, 0)),
        (0xC040_0000, 0, (0xBF80_0000, 0)),
        (0x0000_0001, 0, (0x7F00_0000, 0)),
        (0x0000_0001, FZ, (0x7F00_0000, IDC)),
        (0x8000_0000, 0, (0xFF00_0000, 0)),
        (0x7F80_0000, 0, (0x0000_0000, 0)),
        (0x7F80_0001, 0, (0x7FC0_0001, IOC)),
        (0x7F80_0001, DN, (0x7FC0_0000, IOC)),
    ] {
        assert_eq!(
            one(instruction, at, operand, 0, fpcr),
            expected,
            "{operand:#x} {fpcr:#x}"
        );
    }
    let instruction = Instruction::FrecpxScalarRegister16;
    let at = word(instruction, 1, 0);
    for (operand, fpcr, expected) in [
        (0x3C00, 0, (0x4000, 0)),
        (0x0001, FZ16, (0x7800, 0)),
        (0xFC00, 0, (0x8000, 0)),
    ] {
        assert_eq!(
            one(instruction, at, operand, 0, fpcr),
            expected,
            "{operand:#x} {fpcr:#x}"
        );
    }
}

/// FRECPS and FRSQRTS: an infinity times a zero is 2.0 (or 1.5) whatever the signs, a flushed denormal counting as a
/// zero with Input Denormal; the first operand is negated before NaNs are processed, so a quiet NaN first comes out with
/// its sign flipped; an exact zero is negative only toward minus infinity (2 - 1 * 2); in half precision too:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRecipStepFused.2
#[test]
fn the_steps_take_infinities_zeros_and_nans_as_arm_says() {
    use Instruction as I;
    for (instruction, n, m, fpcr, expected) in [
        (
            I::FrecpsScalar,
            0x7F80_0000,
            0x0000_0000,
            0,
            (0x4000_0000, 0),
        ),
        (
            I::FrecpsScalar,
            0x8000_0000,
            0x7F80_0000,
            0,
            (0x4000_0000, 0),
        ),
        (
            I::FrecpsScalar,
            0xFF80_0000,
            0x0000_0001,
            FZ,
            (0x4000_0000, IDC),
        ),
        (
            I::FrecpsScalar,
            0xFF80_0000,
            0x3F80_0000,
            0,
            (0x7F80_0000, 0),
        ),
        (
            I::FrecpsScalar,
            0x7FC0_0001,
            0x3F80_0000,
            0,
            (0xFFC0_0001, 0),
        ),
        (
            I::FrecpsScalar,
            0x3F80_0000,
            0x4000_0000,
            0,
            (0x0000_0000, 0),
        ),
        (
            I::FrecpsScalar,
            0x3F80_0000,
            0x4000_0000,
            2 << RMODE_SHIFT,
            (0x8000_0000, 0),
        ),
        (
            I::FrsqrtsScalar,
            0x7F80_0000,
            0x8000_0000,
            0,
            (0x3FC0_0000, 0),
        ),
        (
            I::FrsqrtsScalar,
            0x3F80_0000,
            0x4040_0000,
            2 << RMODE_SHIFT,
            (0x8000_0000, 0),
        ),
        (
            I::FrsqrtsScalar,
            0x3F80_0000,
            0x3F80_0000,
            0,
            (0x3F80_0000, 0),
        ),
        (I::FrecpsScalar16, 0x7C00, 0x0000, 0, (0x4000, 0)),
        (I::FrecpsScalar16, 0x3C00, 0x3C00, 0, (0x3C00, 0)),
        (I::FrsqrtsScalar16, 0x0000, 0xFC00, 0, (0x3E00, 0)),
        (I::FrsqrtsScalar16, 0x3C00, 0x3C00, 0, (0x3C00, 0)),
    ] {
        assert_eq!(
            one(instruction, word(instruction, 1, 0), n, m, fpcr),
            expected,
            "{instruction:?} {n:#x} {m:#x} {fpcr:#x}"
        );
    }
}

/// FCVTXN rounds to odd whatever FPCR's mode: 1 + 2^-24 gives the single 1 + 2^-23 with Inexact under every mode; an
/// overflow gives the largest normal single of its sign, never infinity, with Overflow and Inexact; a double far below
/// the singles is the smallest denormal (an inexact zero mantissa made odd) with Underflow and Inexact, or under FZ a
/// zero with Underflow alone:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPRoundBase.5
#[test]
fn fcvtxn_rounds_to_odd_whatever_the_mode() {
    let instruction = Instruction::FcvtxnScalar;
    let at = word(instruction, 1, 1);
    for mode in 0..4 {
        let fpcr = mode << RMODE_SHIFT;
        for (operand, expected) in [
            (0x3FF0_0000_1000_0000, (0x3F80_0001, IXC)),
            (0x3FF0_0000_0000_0000, (0x3F80_0000, 0)),
            (0x7E37_E43C_8800_759C, (0x7F7F_FFFF, OFC | IXC)),
            (0xFE37_E43C_8800_759C, (0xFF7F_FFFF, OFC | IXC)),
            (0x01A5_6E1F_C2F8_F359, (0x0000_0001, UFC | IXC)),
        ] {
            assert_eq!(
                one(instruction, at, operand, 0, fpcr),
                expected,
                "{operand:#x} {fpcr:#x}"
            );
        }
        assert_eq!(
            one(instruction, at, 0x01A5_6E1F_C2F8_F359, 0, fpcr | FZ),
            (0, UFC),
            "{fpcr:#x}"
        );
    }
}
