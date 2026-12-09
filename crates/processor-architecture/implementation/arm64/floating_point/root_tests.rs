//! FSQRT through the step relation's simulation: doubles and singles against the chip's own `f64::sqrt` and `f32::sqrt`
//! (to nearest, ties to even, which IEEE 754 requires to be correctly rounded), the other rounding modes one place
//! toward the exact root's side, found by squaring the nearest value exactly; every positive half precision value
//! against the largest half whose exact square is at most it, found by a search here; special operands against Arm's
//! FPSqrt. None of it shares code with the model.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{DN, FZ, FZ16, IDC, IOC, IXC, RMODE_SHIFT};
use crate::step::simulate_stated;
use crate::{Instruction, ZERO_PROCESSOR};

/// A bit of FPSR no square root raises, which each keeps.
const KEPT: u64 = 1 << 31;

/// Runs FSQRT with Rd 0 and Rn 1 (bits 4:0 and 9:5 of Arm's encoding), the source register holding ones above the
/// precision's `width` bits; gives V0 and FPSR after.
fn run(instruction: Instruction<Infallible>, op: u64, width: u32, fpcr: u64) -> (u128, u64) {
    let word = instruction.to_fixed_bits().value | (1 << 5);
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    processor.vector_registers[1] = (u128::MAX << width) | u128::from(op);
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

/// A finite value's magnitude as a whole number and a power of two, from IEEE 754's layout of `fraction` and `exponent`
/// bits.
fn dyadic(bits: u64, fraction: u32, exponent: u32) -> (u128, i32) {
    let bias = (1 << (exponent - 1)) - 1;
    let biased = ((bits >> fraction) & ((1 << exponent) - 1)) as i32;
    let field = u128::from(bits & ((1 << fraction) - 1));
    if biased == 0 {
        (field, 1 - bias - fraction as i32)
    } else {
        (field | (1 << fraction), biased - bias - fraction as i32)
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

/// How the exact root of x lies against the positive value r: r's exact square against x, reversed.
fn side(x: u64, r: u64, fraction: u32, exponent: u32) -> Ordering {
    let (mx, ex) = dyadic(x, fraction, exponent);
    let (mr, er) = dyadic(r, fraction, exponent);
    compare(mx, ex, mr * mr, 2 * er)
}

/// Each rounding mode's result and flags of the root of the positive x: to nearest the given one, the others one place
/// from it toward the exact root where it is inexact; all positive, so toward minus infinity and toward zero agree.
fn expected(x: u64, nearest: u64, fraction: u32, exponent: u32) -> [(u64, u64); 4] {
    let side = side(x, nearest, fraction, exponent);
    let flags = if side == Ordering::Equal { 0 } else { IXC };
    let up = if side == Ordering::Greater {
        nearest + 1
    } else {
        nearest
    };
    let down = if side == Ordering::Less {
        nearest - 1
    } else {
        nearest
    };
    [(nearest, flags), (up, flags), (down, flags), (down, flags)]
}

/// Positive values of the format: mantissas from 1 to 2 (1, 1.5, 1.25, one place above 1, one place below 2, and
/// pseudo-random ones) times powers of two of both parities from 2^-40 to 2^41, the smallest and largest denormals and
/// a pseudo-random one, the largest normal value, and the squares 4, 9 and 2^-20.
fn operands(fraction: u32, exponent: u32) -> Vec<u64> {
    let bias = (1_u64 << (exponent - 1)) - 1;
    let mut mantissas = Vec::from([
        0,
        1 << (fraction - 1),
        1 << (fraction - 2),
        1,
        (1 << fraction) - 1,
    ]);
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..11 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        mantissas.push((state >> 11) & ((1 << fraction) - 1));
    }
    let mut values = Vec::new();
    for mantissa in &mantissas {
        for power in [-40_i64, -3, 0, 1, 17, 40, 41] {
            values.push((((bias as i64 + power) as u64) << fraction) | mantissa);
        }
    }
    let largest = (((1 << exponent) - 2) << fraction) | ((1 << fraction) - 1);
    values.extend([1, (1 << fraction) - 1, mantissas[7], largest]);
    values.extend([
        (bias + 2) << fraction,
        ((bias + 3) << fraction) | (1 << (fraction - 3)),
        (bias - 20) << fraction,
    ]);
    values
}

/// FSQRT of doubles and singles in each rounding mode against the chip's root to nearest and the exact root's side of
/// it: https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FSQRT--scalar---Floating-point-square-root--scalar--
#[test]
fn square_roots_round_the_real_root_in_each_mode() {
    let mut tries = 0;
    let mut inexact = 0;
    for x in operands(52, 11) {
        let nearest = f64::from_bits(x).sqrt().to_bits();
        for (mode, want) in expected(x, nearest, 52, 11).into_iter().enumerate() {
            let fpcr = (mode as u64) << RMODE_SHIFT;
            assert_eq!(
                run(Instruction::FsqrtDouble, x, 64, fpcr),
                (u128::from(want.0), KEPT | want.1),
                "{x:#018x} mode {mode}"
            );
            tries += 1;
            inexact += usize::from(want.1 != 0);
        }
    }
    for single in operands(23, 8) {
        let nearest = u64::from(f32::from_bits(single as u32).sqrt().to_bits());
        for (mode, want) in expected(single, nearest, 23, 8).into_iter().enumerate() {
            let fpcr = (mode as u64) << RMODE_SHIFT;
            assert_eq!(
                run(Instruction::FsqrtSingle, single, 32, fpcr),
                (u128::from(want.0), KEPT | want.1),
                "{single:#010x} mode {mode}"
            );
            tries += 1;
            inexact += usize::from(want.1 != 0);
        }
    }
    // 16 mantissas at 7 powers and 7 more values, of each format, in four modes.
    assert_eq!(tries, (16 * 7 + 7) * 2 * 4);
    assert!(inexact > 0 && inexact < tries);
}

/// The largest positive half precision value whose exact square is at most x: a binary search over the ordered bit
/// patterns of positive values, which compare as their values do.
fn floor_root_half(x: u64) -> u64 {
    let (mut low, mut high) = (0_u64, 0x7C00_u64);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if side(x, middle, 10, 5) == Ordering::Less {
            high = middle;
        } else {
            low = middle;
        }
    }
    low
}

/// The root of every positive finite half precision value in each rounding mode: from the largest half whose exact
/// square is at most it, the next one above where the exact root is past their midpoint (to nearest) or past the lower
/// one (toward plus infinity); Inexact where the lower one's square is not the value. No root of a half is below the
/// normal range or above the largest value.
#[test]
fn every_half_precision_root_is_the_real_root_rounded() {
    let mut exact = 0;
    for x in 1..0x7C00_u64 {
        let low = floor_root_half(x);
        let (mx, ex) = dyadic(x, 10, 5);
        let (ml, el) = dyadic(low, 10, 5);
        let is_exact = compare(mx, ex, ml * ml, 2 * el) == Ordering::Equal;
        // The midpoint of low and the next value up, (2 ml + 1) * 2^(el - 1), squared against x.
        let midpoint = compare(mx, ex, (2 * ml + 1) * (2 * ml + 1), 2 * el - 2);
        let nearest =
            if midpoint == Ordering::Greater || (midpoint == Ordering::Equal && low % 2 == 1) {
                low + 1
            } else {
                low
            };
        let up = if is_exact { low } else { low + 1 };
        let flags = if is_exact { 0 } else { IXC };
        for (mode, want) in [nearest, up, low, low].into_iter().enumerate() {
            let fpcr = (mode as u64) << RMODE_SHIFT;
            assert_eq!(
                run(Instruction::FsqrtHalf, x, 16, fpcr),
                (u128::from(want), KEPT | flags),
                "{x:#06x} mode {mode}"
            );
        }
        exact += usize::from(is_exact);
    }
    // The exact roots: 2^(2k) times the squares of 1 to 32 that are whole halves, counted by the search; at least the
    // even powers of two from 2^-24 to 2^14 (20 of them) are.
    assert!(exact >= 20, "{exact}");
}

/// Arm's FPSqrt on the operands it does not round: a zero is itself, with its sign; plus infinity is itself; minus
/// infinity and any negative nonzero value give the default NaN and Invalid Operation; a quiet NaN is itself, a
/// signaling one made quiet with Invalid Operation, and either the default NaN under DN; under FZ a denormal is the
/// zero of its sign with Input Denormal, and under FZ16 a half precision denormal is that zero with no flag:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPSqrt.2
#[test]
fn special_operands_of_square_roots_give_what_arm_gives() {
    // (instruction, width, fraction bits, exponent bits)
    let formats = [
        (Instruction::FsqrtHalf, 16, 10, 5),
        (Instruction::FsqrtSingle, 32, 23, 8),
        (Instruction::FsqrtDouble, 64, 52, 11),
    ];
    let mut tries = 0;
    for (instruction, width, fraction, exponent) in formats {
        let sign = 1_u64 << (width - 1);
        let infinity = ((1_u64 << exponent) - 1) << fraction;
        let quiet = 1_u64 << (fraction - 1);
        let default_nan = infinity | quiet;
        let one = ((1_u64 << (exponent - 1)) - 1) << fraction;
        let flush = if width == 16 { FZ16 } else { FZ };
        let flushed_flag = if width == 16 { 0 } else { IDC };
        for (op, fpcr, want) in [
            (0, 0, (0, 0)),
            (sign, 0, (sign, 0)),
            (infinity, 0, (infinity, 0)),
            (sign | infinity, 0, (default_nan, IOC)),
            (sign | one, 0, (default_nan, IOC)),
            (sign | 1, 0, (default_nan, IOC)),
            (infinity | quiet | 5, 0, (infinity | quiet | 5, 0)),
            (
                sign | infinity | quiet | 5,
                0,
                (sign | infinity | quiet | 5, 0),
            ),
            (infinity | 5, 0, (infinity | quiet | 5, IOC)),
            (infinity | 5, DN, (default_nan, IOC)),
            (infinity | quiet | 5, DN, (default_nan, 0)),
            (1, flush, (0, flushed_flag)),
            (sign | 1, flush, (sign, flushed_flag)),
            (one, flush, (one, 0)),
        ] {
            assert_eq!(
                run(instruction, op, width, fpcr),
                (u128::from(want.0), KEPT | want.1),
                "{instruction:?} {op:#x} {fpcr:#x}"
            );
            tries += 1;
        }
    }
    assert_eq!(tries, 3 * 14);
}
