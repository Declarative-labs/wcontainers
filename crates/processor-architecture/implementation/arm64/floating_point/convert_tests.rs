//! FCVT between half, single and double precision through the step relation's simulation, against a reference written
//! here from IEEE 754's layout of the three formats and Arm's FPConvert, FPUnpackCV, FPRoundCV and FPConvertNaN:
//! https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPConvert.3
//! The reference rounds by searching the ordered bit patterns of the destination for the two values around the exact
//! one, and is itself checked against the chip's own conversions between `f32` and `f64`. None of it shares code with
//! the model.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{
    AHP, DN, FZ, FZ16, IDC, IOC, IXC, OFC, RMODE_SHIFT, UFC,
};
use crate::step::simulate_stated;
use crate::{Instruction, ZERO_PROCESSOR};

/// A bit of FPSR no conversion raises, which each keeps.
const KEPT: u64 = 1 << 31;

/// An IEEE 754 binary format: its fraction and exponent bits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Format {
    fraction: u32,
    exponent: u32,
}

const HALF: Format = Format {
    fraction: 10,
    exponent: 5,
};
const SINGLE: Format = Format {
    fraction: 23,
    exponent: 8,
};
const DOUBLE: Format = Format {
    fraction: 52,
    exponent: 11,
};

impl Format {
    const fn width(self) -> u32 {
        1 + self.exponent + self.fraction
    }

    const fn sign(self) -> u64 {
        1 << (self.exponent + self.fraction)
    }

    const fn exponent_ones(self) -> u64 {
        (1 << self.exponent) - 1
    }

    const fn bias(self) -> i32 {
        (1 << (self.exponent - 1)) - 1
    }

    /// The largest finite value's bits: the exponent one below all ones in IEEE format; all ones in half precision's
    /// alternative format, which has no infinity or NaN.
    const fn largest(self, alternative: bool) -> u64 {
        if alternative {
            self.sign() - 1
        } else {
            ((self.exponent_ones() - 1) << self.fraction) | ((1 << self.fraction) - 1)
        }
    }
}

/// FCVT from one format to another, as Arm's list names the encoding.
fn instruction(from: Format, to: Format) -> Instruction<Infallible> {
    match (from, to) {
        (SINGLE, DOUBLE) => Instruction::FcvtSingleToDouble,
        (SINGLE, HALF) => Instruction::FcvtSingleToHalf,
        (DOUBLE, SINGLE) => Instruction::FcvtDoubleToSingle,
        (DOUBLE, HALF) => Instruction::FcvtDoubleToHalf,
        (HALF, SINGLE) => Instruction::FcvtHalfToSingle,
        (HALF, DOUBLE) => Instruction::FcvtHalfToDouble,
        _ => panic!("no FCVT from {from:?} to {to:?}"),
    }
}

/// Runs FCVT with Rd 0 and Rn 1 (bits 4:0 and 9:5 of Arm's encoding), the source register holding ones above the
/// source's bits; gives V0 and FPSR after.
fn run(from: Format, to: Format, op: u64, fpcr: u64) -> (u128, u64) {
    let instruction = instruction(from, to);
    let word = instruction.to_fixed_bits().value | (1 << 5);
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    processor.vector_registers[1] = (u128::MAX << from.width()) | u128::from(op);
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

/// A finite value's magnitude as a whole number and a power of two, from IEEE 754's layout; an exponent field of all
/// ones is a number too, as half precision's alternative format has it.
fn dyadic(bits: u64, format: Format) -> (u128, i32) {
    let biased = ((bits >> format.fraction) & format.exponent_ones()) as i32;
    let field = u128::from(bits & ((1 << format.fraction) - 1));
    if biased == 0 {
        (field, 1 - format.bias() - format.fraction as i32)
    } else {
        (
            field | (1 << format.fraction),
            biased - format.bias() - format.fraction as i32,
        )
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

/// The nonzero value `(-1)^negative * m * 2^e` rounded to the format in the rounding mode, with the FPSR flags, as
/// FPRoundBase gives them with FPCR.AH clear: where `flush` and the value lies below the smallest normal value, the
/// zero of its sign and Underflow; else the two neighbors from a search of the ordered positive bit patterns, the
/// mode's choice between them (to nearest the closer, a tie to the even pattern), Inexact where it is not exact, and
/// Underflow where it is inexact and the value lies below the smallest normal value; above the largest finite value, an
/// overflow where the value reaches the next power of two or the mode rounds it up: infinity or the largest value as
/// the mode says with Overflow and Inexact, or in the alternative format the largest value and Invalid Operation.
fn reference_round(
    negative: bool,
    m: u128,
    e: i32,
    to: Format,
    alternative: bool,
    mode: u64,
    flush: bool,
) -> (u64, u64) {
    let sign = if negative { to.sign() } else { 0 };
    let tiny = compare(m, e, 1, 1 - to.bias()) == Ordering::Less;
    if flush && tiny {
        return (sign, UFC);
    }
    let largest = to.largest(alternative);
    let (ml, el) = dyadic(largest, to);
    if compare(m, e, ml, el) == Ordering::Greater {
        // The power of two above the largest value, and the largest value plus half its last place.
        let beyond = compare(m, e, 1, el + to.fraction as i32 + 1) != Ordering::Less;
        let past_half = compare(m, e, 2 * ml + 1, el - 1) != Ordering::Less;
        let rounds_up = match mode {
            0 => past_half,
            1 => !negative,
            2 => negative,
            _ => false,
        };
        return if !(beyond || rounds_up) {
            (sign | largest, IXC)
        } else if alternative {
            (sign | largest, IOC)
        } else if mode == 0 || (mode == 1 && !negative) || (mode == 2 && negative) {
            (sign | (to.exponent_ones() << to.fraction), OFC | IXC)
        } else {
            (sign | largest, OFC | IXC)
        };
    }
    let (mut low, mut high) = (0_u64, largest);
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        let (mm, em) = dyadic(middle, to);
        if compare(mm, em, m, e) == Ordering::Greater {
            high = middle - 1;
        } else {
            low = middle;
        }
    }
    let (mb, eb) = dyadic(low, to);
    if compare(mb, eb, m, e) == Ordering::Equal {
        return (sign | low, 0);
    }
    let (mu, eu) = dyadic(low + 1, to);
    // Twice the value against the sum of its neighbors.
    let (sum, se) = if eb <= eu {
        (mb + (mu << (eu - eb)), eb)
    } else {
        ((mb << (eb - eu)) + mu, eu)
    };
    let chosen = match mode {
        0 => match compare(m, e + 1, sum, se) {
            Ordering::Less => low,
            Ordering::Greater => low + 1,
            Ordering::Equal => low + low % 2,
        },
        1 => low + u64::from(!negative),
        2 => low + u64::from(negative),
        _ => low,
    };
    (sign | chosen, IXC | if tiny { UFC } else { 0 })
}

/// FPConvertNaN as Arm writes it: the payload below the quiet bit as 51 bits, `op<50:0>`, `op<21:0>:Zeros(29)` or
/// `op<8:0>:Zeros(42)`; the result the sign, `Ones(M - F)` (the exponent and the quiet bit) and the payload's top bits.
fn converted_nan(op: u64, from: Format, to: Format) -> u64 {
    let negative = op & from.sign() != 0;
    let payload = match from.fraction {
        52 => op & ((1 << 51) - 1),
        23 => (op & ((1 << 22) - 1)) << 29,
        _ => (op & ((1 << 9) - 1)) << 42,
    };
    let kept = match to.fraction {
        52 => payload,
        23 => payload >> 29,
        _ => payload >> 42,
    };
    let ones = ((1 << (to.exponent + 1)) - 1) << (to.fraction - 1);
    (if negative { to.sign() } else { 0 }) | ones | kept
}

/// FPConvert of the bits as Arm gives it with FPCR.AH clear: FPUnpackCV (FZ16 left out, an exponent of ones a number
/// in the alternative half format, a single or double denormal a zero with Input Denormal under FZ), then for a NaN a
/// zero of its sign in the alternative format, else the default NaN under DN, else FPConvertNaN, with Invalid Operation
/// for a signaling NaN or the alternative format; an infinity the largest value of its sign and Invalid Operation in the
/// alternative format, else itself; a zero of its sign; any other value FPRoundCV's rounding (FZ16 left out, FZ for a
/// single or double result).
fn expected(op: u64, from: Format, to: Format, fpcr: u64) -> (u64, u64) {
    let alternative_in = from == HALF && fpcr & AHP != 0;
    let alternative_out = to == HALF && fpcr & AHP != 0;
    let mode = (fpcr >> RMODE_SHIFT) & 3;
    let negative = op & from.sign() != 0;
    let sign = if negative { to.sign() } else { 0 };
    let biased = (op >> from.fraction) & from.exponent_ones();
    let fraction = op & ((1 << from.fraction) - 1);
    if biased == from.exponent_ones() && !alternative_in {
        let infinity = to.exponent_ones() << to.fraction;
        if fraction == 0 {
            return if alternative_out {
                (sign | to.largest(true), IOC)
            } else {
                (sign | infinity, 0)
            };
        }
        let signaling = fraction >> (from.fraction - 1) == 0;
        let result = if alternative_out {
            sign
        } else if fpcr & DN != 0 {
            infinity | (1 << (to.fraction - 1))
        } else {
            converted_nan(op, from, to)
        };
        return (result, if signaling || alternative_out { IOC } else { 0 });
    }
    if biased == 0 && (fraction == 0 || (fpcr & FZ != 0 && from != HALF)) {
        return (sign, if fraction == 0 { 0 } else { IDC });
    }
    let (m, e) = dyadic(op, from);
    reference_round(
        negative,
        m,
        e,
        to,
        alternative_out,
        mode,
        fpcr & FZ != 0 && to != HALF,
    )
}

/// Pseudo-random 64-bit numbers.
fn random(count: usize) -> Vec<u64> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state ^ (state >> 29)
        })
        .collect()
}

/// The exact value of a format's bits in the next wider format: half to single by the chip's widening of the value
/// built from the bits, single to double by the chip's own conversion.
fn widened(op: u64, from: Format, to: Format) -> u64 {
    let (m, e) = dyadic(op, from);
    let value = f64::from_bits(((1023 + i64::from(e)) as u64) << 52) * m as f64;
    let value = if op & from.sign() != 0 { -value } else { value };
    match to {
        DOUBLE => value.to_bits(),
        _ => u64::from((value as f32).to_bits()),
    }
}

/// The FPCR values each conversion is tried under: each rounding mode, with and without FZ and FZ16, AHP and DN.
fn controls() -> Vec<u64> {
    let mut controls = Vec::new();
    for mode in 0..4_u64 {
        for flags in [0, FZ, FZ16, AHP, DN, FZ | AHP, FZ16 | AHP | DN] {
            controls.push((mode << RMODE_SHIFT) | flags);
        }
    }
    controls
}

/// Source values around each destination value given: the value itself, one source place above and below it, the
/// midpoint of it and the next destination value up (for the largest value, the next one the exponent would give), and
/// one source place either side of that midpoint; each with both signs.
fn around(destination: &[u64], to: Format, from: Format, alternative: bool) -> Vec<u64> {
    let exact = |bits: u64| -> f64 {
        let (m, e) = dyadic(bits, to);
        f64::from_bits(((1023 + i64::from(e)) as u64) << 52) * m as f64
    };
    let encode = |value: f64| -> u64 {
        match from {
            DOUBLE => value.to_bits(),
            _ => u64::from((value as f32).to_bits()),
        }
    };
    let mut values = Vec::new();
    for &d in destination {
        let here = encode(exact(d));
        values.extend([here, here + 1, here.saturating_sub(1)]);
        let next = if d < to.largest(alternative) {
            exact(d + 1)
        } else {
            2.0 * exact(d) - exact(d - 1)
        };
        let middle = encode(f64::midpoint(exact(d), next));
        values.extend([middle, middle + 1, middle - 1]);
    }
    let negated: Vec<u64> = values.iter().map(|value| value | from.sign()).collect();
    values.extend(negated);
    values
}

/// Every FCVT between the three precisions under every control of `controls`, on special values, values around the
/// destination's every boundary and pseudo-random values, against the reference; the reference itself is checked
/// against the chip's conversions where the chip has them.
fn check(from: Format, to: Format, operands: &[u64]) -> (usize, usize) {
    let (mut tries, mut inexact) = (0, 0);
    for &op in operands {
        for fpcr in controls() {
            let want = expected(op, from, to, fpcr);
            assert_eq!(
                run(from, to, op, fpcr),
                (u128::from(want.0), KEPT | want.1),
                "{from:?} to {to:?} {op:#x} fpcr {fpcr:#x}"
            );
            tries += 1;
            inexact += usize::from(want.1 & IXC != 0);
        }
    }
    (tries, inexact)
}

/// The special values of a format: both zeros and infinities, quiet and signaling NaNs with and without a payload,
/// the smallest and largest denormals and normal values, and one.
fn specials(format: Format) -> Vec<u64> {
    let infinity = format.exponent_ones() << format.fraction;
    let quiet = 1 << (format.fraction - 1);
    let top_payload = quiet >> 1;
    let one = (format.bias() as u64) << format.fraction;
    let smallest_normal = 1 << format.fraction;
    let positive = [
        0,
        infinity,
        infinity | quiet,
        infinity | quiet | 1,
        infinity | quiet | top_payload | 5,
        infinity | 1,
        infinity | top_payload,
        infinity | (quiet - 1),
        1,
        smallest_normal - 1,
        smallest_normal,
        format.largest(false),
        one,
    ];
    positive
        .iter()
        .flat_map(|&value| [value, value | format.sign()])
        .collect()
}

/// The reference agrees with the chip's own conversions to nearest: every single and double operand used, where the
/// result is not a NaN.
#[test]
fn the_reference_agrees_with_the_chip_s_conversions() {
    let mut agreed = 0;
    let doubles: Vec<u64> = specials(DOUBLE)
        .into_iter()
        .chain(around(&singles_to_try(), SINGLE, DOUBLE, false))
        .chain(random(2000))
        .collect();
    for &double in &doubles {
        let value = f64::from_bits(double);
        if value.is_nan() {
            continue;
        }
        let (want, _) = expected(double, DOUBLE, SINGLE, 0);
        assert_eq!(want, u64::from((value as f32).to_bits()), "{double:#x}");
        agreed += 1;
    }
    for single in specials(SINGLE)
        .into_iter()
        .chain(random(2000).into_iter().map(|bits| bits & 0xFFFF_FFFF))
    {
        let value = f32::from_bits(single as u32);
        if value.is_nan() {
            continue;
        }
        let (want, flags) = expected(single, SINGLE, DOUBLE, 0);
        assert_eq!(
            (want, flags & IXC),
            (f64::from(value).to_bits(), 0),
            "{single:#x}"
        );
        agreed += 1;
    }
    assert!(agreed > 4000, "{agreed}");
}

/// Single values whose neighbors a double conversion is tried around: each exponent's smallest, largest and a
/// pseudo-random fraction, and the denormals' smallest and largest, and the largest finite value.
fn singles_to_try() -> Vec<u64> {
    let mut values = Vec::from([0, 1, 0x7F_FFFF, 0x7F7F_FFFF]);
    let fractions = random(256);
    for biased in 1..0xFF_u64 {
        values.extend([
            biased << 23,
            (biased << 23) | 0x7F_FFFF,
            (biased << 23) | (fractions[biased as usize] & 0x7F_FFFF),
        ]);
    }
    values
}

/// Doubles to single precision, and singles to double precision.
#[test]
fn singles_and_doubles_convert_as_arm_gives() {
    let doubles: Vec<u64> = specials(DOUBLE)
        .into_iter()
        .chain(around(&singles_to_try(), SINGLE, DOUBLE, false))
        .chain(random(500))
        .collect();
    let (tries, inexact) = check(DOUBLE, SINGLE, &doubles);
    assert_eq!(tries, doubles.len() * 28);
    assert!(inexact > 0 && inexact < tries, "{inexact}");
    let singles: Vec<u64> = specials(SINGLE)
        .into_iter()
        .chain(singles_to_try())
        .chain(random(500).into_iter().map(|bits| bits & 0xFFFF_FFFF))
        .collect();
    let (tries, inexact) = check(SINGLE, DOUBLE, &singles);
    assert_eq!((tries, inexact), (singles.len() * 28, 0));
    for &single in &singles {
        let (m, _) = dyadic(single, SINGLE);
        if single & 0x7F80_0000 != 0x7F80_0000 && m != 0 {
            assert_eq!(
                expected(single, SINGLE, DOUBLE, 0).0,
                widened(single, SINGLE, DOUBLE)
            );
        }
    }
}

/// Every half precision value to single and to double precision, in IEEE and in the alternative format: exact, so each
/// is the value the half's bits give, widened by the chip.
#[test]
fn every_half_widens_exactly() {
    let mut tries = 0;
    for half in 0..=0xFFFF_u64 {
        for to in [SINGLE, DOUBLE] {
            for fpcr in [0, AHP, FZ | FZ16, (3 << RMODE_SHIFT) | AHP | FZ16, DN] {
                let (want, flags) = expected(half, HALF, to, fpcr);
                let exponent_ones = half & 0x7C00 == 0x7C00;
                if !exponent_ones || fpcr & AHP != 0 {
                    assert_eq!((want, flags), (widened(half, HALF, to), 0), "{half:#x}");
                }
                assert_eq!(
                    run(HALF, to, half, fpcr),
                    (u128::from(want), KEPT | flags),
                    "{half:#x} to {to:?} fpcr {fpcr:#x}"
                );
                tries += 1;
            }
        }
    }
    assert_eq!(tries, 0x1_0000 * 2 * 5);
}

/// Positive half values to try a narrowing around: every denormal, and in each binade the 16 smallest, the 16 largest
/// and 16 pseudo-random fractions; the binades of IEEE format, or the one more of the alternative format.
fn halves_to_try(alternative: bool) -> Vec<u64> {
    let mut values: Vec<u64> = if alternative {
        Vec::new()
    } else {
        (0..0x400).collect()
    };
    let fractions = random(16);
    let binades = if alternative { 31..32 } else { 1..31 };
    for biased in binades {
        let base = biased << 10;
        values.extend((0..16).map(|low| base | low));
        values.extend((0x3F0..0x400).map(|high| base | high));
        values.extend(fractions.iter().map(|fraction| base | (fraction & 0x3FF)));
    }
    values
}

/// Singles and doubles to half precision around half values of every binade, in IEEE and in the alternative format.
#[test]
fn singles_and_doubles_narrow_to_half_as_arm_gives() {
    let halves = halves_to_try(false);
    let alternative = halves_to_try(true);
    assert_eq!((halves.len(), alternative.len()), (0x400 + 30 * 48, 48));
    for from in [SINGLE, DOUBLE] {
        let operands: Vec<u64> = specials(from)
            .into_iter()
            .chain(around(&halves, HALF, from, false))
            .chain(around(&alternative, HALF, from, true))
            .collect();
        let (tries, inexact) = check(from, HALF, &operands);
        assert_eq!(tries, operands.len() * 28);
        assert!(inexact > 0 && inexact < tries, "{inexact}");
    }
}

/// Arm's FPConvert on the operands it does not round, written out: NaNs keep their payload's top bits and are made
/// quiet, with Invalid Operation for a signaling one; DN gives the default NaN; in the alternative half format a NaN
/// is a zero and an infinity the largest value, each with Invalid Operation; FZ flushes a single or double denormal
/// with Input Denormal, and FZ16 flushes nothing.
#[test]
fn special_operands_convert_as_arm_writes_them() {
    let cases: [(Format, Format, u64, u64, u64, u64); 16] = [
        (DOUBLE, SINGLE, 0x7FF8_0000_0000_0001, 0, 0x7FC0_0000, 0),
        (DOUBLE, SINGLE, 0xFFF4_0000_2000_0000, 0, 0xFFE0_0001, IOC),
        (DOUBLE, HALF, 0x7FF0_0400_0000_0000, 0, 0x7E01, IOC),
        (SINGLE, DOUBLE, 0x7F80_0001, 0, 0x7FF8_0000_2000_0000, IOC),
        (SINGLE, HALF, 0xFFC0_2000, 0, 0xFE01, 0),
        (HALF, DOUBLE, 0x7D01, 0, 0x7FFC_0400_0000_0000, IOC),
        (HALF, SINGLE, 0xFE00, DN, 0x7FC0_0000, 0),
        (SINGLE, HALF, 0x7F80_0001, AHP, 0, IOC),
        (DOUBLE, HALF, 0xFFF8_0000_0000_0000, AHP, 0x8000, IOC),
        (SINGLE, HALF, 0xFF80_0000, AHP, 0xFFFF, IOC),
        (DOUBLE, HALF, 0x7FF0_0000_0000_0000, AHP | DN, 0x7FFF, IOC),
        (HALF, SINGLE, 0x7C00, AHP, 0x4780_0000, 0),
        (HALF, DOUBLE, 0xFFFF, AHP, 0xC0FF_FC00_0000_0000, 0),
        (SINGLE, DOUBLE, 0x8000_0001, FZ, 0x8000_0000_0000_0000, IDC),
        (HALF, SINGLE, 0x0001, FZ | FZ16, 0x3380_0000, 0),
        (DOUBLE, HALF, 0x3E70_0000_0000_0000, FZ | FZ16, 0x0001, 0),
    ];
    for (from, to, op, fpcr, want, flags) in cases {
        assert_eq!(expected(op, from, to, fpcr), (want, flags), "{op:#x}");
        assert_eq!(
            run(from, to, op, fpcr),
            (u128::from(want), KEPT | flags),
            "{from:?} to {to:?} {op:#x} fpcr {fpcr:#x}"
        );
    }
}
