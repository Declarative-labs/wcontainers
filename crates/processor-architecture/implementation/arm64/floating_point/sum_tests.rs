//! FADD, FSUB, FMADD, FMSUB, FNMADD and FNMSUB through the step relation's simulation, against the chip's own `f64` and
//! `f32` addition and fused multiply-add (to nearest, ties to even) and an exact sum worked out here in whole numbers of
//! any size, which share no code with the model: the other rounding modes step the nearest value by one place toward
//! the exact sum's side, as IEEE 754 defines them, and the flags come from how the exact sum compares with the result
//! and with the smallest normal value. Half precision against values worked out by hand.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{
    DN, FZ, FZ16, IDC, IOC, IXC, OFC, READ_CONTROLS, RMODE_SHIFT, UFC, UNSTATED_CONTROLS,
};
use crate::step::simulate_stated;
use crate::{Instruction, ZERO_PROCESSOR};

/// A bit of FPSR no instruction here raises, which each keeps.
const KEPT: u64 = 1 << 31;
/// 32-bit limbs enough for every sum here: a double's lowest place 2^-1074, a product's 2^-2148, and its highest bit
/// below 2^2048.
const LIMBS: usize = 160;

/// Runs the instruction with Rd 0, Rn 1, Rm 2 and, for the three-source forms, Ra 3 (bits 4:0, 9:5, 20:16 and 14:10 of
/// Arm's encodings), each source register holding ones above the precision's `width` bits; gives V0 and FPSR after.
fn run(
    instruction: Instruction<Infallible>,
    n: u64,
    m: u64,
    a: u64,
    width: u32,
    fpcr: u64,
) -> (u128, u64) {
    let fixed = instruction.to_fixed_bits();
    let addend = if fixed.mask & (0x1F << 10) == 0 {
        3 << 10
    } else {
        0
    };
    let word = fixed.value | (1 << 5) | (2 << 16) | addend;
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = u128::MAX;
    let above = u128::MAX << width;
    processor.vector_registers[1] = above | u128::from(n);
    processor.vector_registers[2] = above | u128::from(m);
    processor.vector_registers[3] = above | u128::from(a);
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

/// Adds one at the bit's place.
fn add_bit(limbs: &mut [u32], place: usize) {
    let (mut index, mut carry) = (place / 32, 1_u64 << (place % 32));
    while carry != 0 {
        let sum = u64::from(limbs[index]) + carry;
        limbs[index] = sum as u32;
        carry = sum >> 32;
        index += 1;
    }
}

/// How the exact sum of the terms `(-1)^s * m * 2^e` compares with zero, in whole numbers of the lowest place.
fn sign_of_sum(terms: &[(bool, u128, i64)]) -> Ordering {
    let base = terms.iter().map(|&(_, _, e)| e).min().unwrap_or(0);
    let (mut positive, mut negative) = (vec![0_u32; LIMBS], vec![0_u32; LIMBS]);
    for &(sign, m, e) in terms {
        let shift = usize::try_from(e - base).expect("a place at or above the lowest");
        for bit in (0..128).filter(|bit| m >> bit & 1 == 1) {
            add_bit(
                if sign { &mut negative } else { &mut positive },
                shift + bit,
            );
        }
    }
    positive.iter().rev().cmp(negative.iter().rev())
}

/// One binary format: its fraction and exponent widths, and the chip's own addition, fused multiply-add and steps to the
/// next value up and down.
struct Format {
    fraction: u32,
    exponent: u32,
    add: fn(u64, u64) -> u64,
    fused: fn(u64, u64, u64) -> u64,
    up: fn(u64) -> u64,
    down: fn(u64) -> u64,
    adds: [Instruction<Infallible>; 2],
    fuses: [Instruction<Infallible>; 4],
}

fn double() -> Format {
    use Instruction as I;
    Format {
        fraction: 52,
        exponent: 11,
        add: |a, b| (f64::from_bits(a) + f64::from_bits(b)).to_bits(),
        fused: |n, m, a| {
            f64::from_bits(n)
                .mul_add(f64::from_bits(m), f64::from_bits(a))
                .to_bits()
        },
        up: |a| f64::from_bits(a).next_up().to_bits(),
        down: |a| f64::from_bits(a).next_down().to_bits(),
        adds: [I::FaddDouble, I::FsubDouble],
        fuses: [
            I::FmaddDouble,
            I::FmsubDouble,
            I::FnmaddDouble,
            I::FnmsubDouble,
        ],
    }
}

fn single() -> Format {
    use Instruction as I;
    Format {
        fraction: 23,
        exponent: 8,
        add: |a, b| u64::from((f32::from_bits(a as u32) + f32::from_bits(b as u32)).to_bits()),
        fused: |n, m, a| {
            u64::from(
                f32::from_bits(n as u32)
                    .mul_add(f32::from_bits(m as u32), f32::from_bits(a as u32))
                    .to_bits(),
            )
        },
        up: |a| u64::from(f32::from_bits(a as u32).next_up().to_bits()),
        down: |a| u64::from(f32::from_bits(a as u32).next_down().to_bits()),
        adds: [I::FaddSingle, I::FsubSingle],
        fuses: [
            I::FmaddSingle,
            I::FmsubSingle,
            I::FnmaddSingle,
            I::FnmsubSingle,
        ],
    }
}

impl Format {
    fn width(&self) -> u32 {
        self.fraction + self.exponent + 1
    }

    fn sign(&self) -> u64 {
        1 << (self.fraction + self.exponent)
    }

    fn infinity(&self) -> u64 {
        ((1 << self.exponent) - 1) << self.fraction
    }

    fn is_finite(&self, bits: u64) -> bool {
        bits & self.infinity() != self.infinity()
    }

    fn is_zero(&self, bits: u64) -> bool {
        bits & !self.sign() == 0
    }

    /// A finite value as IEEE 754 encodes it: sign, a whole mantissa and a power of two (for a zero, mantissa zero).
    fn decoded(&self, bits: u64) -> (bool, u128, i64) {
        let sign = bits & self.sign() != 0;
        let biased = (bits >> self.fraction) & ((1 << self.exponent) - 1);
        let frac = u128::from(bits & ((1 << self.fraction) - 1));
        let bias = (1_i64 << (self.exponent - 1)) - 1;
        if biased == 0 {
            (sign, frac, 1 - bias - i64::from(self.fraction))
        } else {
            (
                sign,
                frac | (1 << self.fraction),
                biased as i64 - bias - i64::from(self.fraction),
            )
        }
    }

    /// The exact sum of the terms in each rounding mode (RMode 0 to 3), from the chip's nearest value, with the flags
    /// IEEE 754 and Arm give it, tininess judged before rounding as Arm does; an exact zero is +0, but -0 toward minus
    /// infinity.
    fn expected(&self, terms: &[(bool, u128, i64)], nearest: u64, rmode: u64) -> (u64, u64) {
        let exact = sign_of_sum(terms);
        if exact == Ordering::Equal {
            return (if rmode == 2 { self.sign() } else { 0 }, 0);
        }
        let negative = exact == Ordering::Less;
        if !self.is_finite(nearest) {
            // Overflow: to nearest gives infinity, toward zero the largest normal value, and the directed modes each
            // on their own side.
            let largest = (self.infinity() - 1) | if negative { self.sign() } else { 0 };
            let result = match (rmode, negative) {
                (0, _) | (1, false) | (2, true) => nearest,
                _ => largest,
            };
            return (result, OFC | IXC);
        }
        let with = |bits: u64, flip: bool| {
            let (sign, m, e) = self.decoded(bits);
            let mut all = terms.to_vec();
            all.push((sign != flip, m, e));
            all
        };
        // How the exact sum compares with the nearest value, and its magnitude with the smallest normal value.
        let side = sign_of_sum(&with(nearest, true));
        let magnitude: Vec<(bool, u128, i64)> = terms
            .iter()
            .map(|&(sign, m, e)| (sign != negative, m, e))
            .collect();
        let mut below_normal = magnitude.clone();
        let (_, mn, en) = self.decoded(1 << self.fraction);
        below_normal.push((true, mn, en));
        let tiny = sign_of_sum(&below_normal) == Ordering::Less;
        let inexact = side != Ordering::Equal;
        let result = match rmode {
            1 if side == Ordering::Greater => (self.up)(nearest),
            2 if side == Ordering::Less => (self.down)(nearest),
            3 if !negative && side == Ordering::Less => (self.down)(nearest),
            3 if negative && side == Ordering::Greater => (self.up)(nearest),
            _ => nearest,
        };
        if !self.is_finite(result) {
            return (result, OFC | IXC);
        }
        let flags = if inexact { IXC } else { 0 } | if tiny && inexact { UFC } else { 0 };
        (result, flags)
    }
}

/// Operand values across the range: zeros, denormals, numbers near one with fractions that round, the largest values,
/// and a pseudo-random spread of exponents and fractions, `count` of them.
fn operands(format: &Format, count: usize) -> Vec<u64> {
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
    while values.len() < count {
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

/// FADD and FSUB of finite operands give in each rounding mode the sum IEEE 754 gives, with its flags, and clear V0
/// above the precision; two zeros of one sign give that zero:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPAdd.3
#[test]
fn sums_round_the_exact_sum_in_each_mode() {
    let mut cases = 0;
    for format in [double(), single()] {
        let values = operands(&format, 70);
        for &a in &values {
            for &b in &values {
                for (instruction, subtract) in [(format.adds[0], false), (format.adds[1], true)] {
                    let second = if subtract { b ^ format.sign() } else { b };
                    let nearest = (format.add)(a, second);
                    for rmode in 0..4 {
                        let expected = if format.is_zero(a)
                            && format.is_zero(second)
                            && a & format.sign() == second & format.sign()
                        {
                            (a, 0)
                        } else {
                            format.expected(
                                &[format.decoded(a), format.decoded(second)],
                                nearest,
                                rmode,
                            )
                        };
                        assert_eq!(
                            run(instruction, a, b, 0, format.width(), rmode << RMODE_SHIFT),
                            (u128::from(expected.0), KEPT | expected.1),
                            "{instruction:?} {a:#x} {b:#x} rmode {rmode}"
                        );
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 2 * 70 * 70 * 2 * 4);
}

/// FMADD, FMSUB, FNMADD and FNMSUB of finite operands give in each rounding mode the addend plus the exact product,
/// rounded once, with its flags: FMSUB negates the first multiplicand, FNMADD it and the addend, FNMSUB the addend;
/// an addend and a product that are zeros of one sign give that zero:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMulAdd.4
#[test]
fn fused_sums_round_the_exact_sum_in_each_mode() {
    let mut cases = 0;
    for format in [double(), single()] {
        // Fourteen values, each magnitude with one sign, the signs alternating.
        let values: Vec<u64> = operands(&format, 28)
            .into_iter()
            .enumerate()
            .filter(|(index, _)| index % 2 == (index / 2) % 2)
            .map(|(_, value)| value)
            .collect();
        for &n in &values {
            for &m in &values {
                for &a in &values {
                    for (index, instruction) in format.fuses.into_iter().enumerate() {
                        let (negate_product, negate_addend) =
                            [(false, false), (true, false), (true, true), (false, true)][index];
                        let first = if negate_product { n ^ format.sign() } else { n };
                        let addend = if negate_addend { a ^ format.sign() } else { a };
                        let nearest = (format.fused)(first, m, addend);
                        let (s1, m1, e1) = format.decoded(first);
                        let (s2, m2, e2) = format.decoded(m);
                        let product_sign = s1 != s2;
                        let product_zero = m1 == 0 || m2 == 0;
                        for rmode in 0..4 {
                            let expected = if format.is_zero(addend)
                                && product_zero
                                && (addend & format.sign() != 0) == product_sign
                            {
                                (addend, 0)
                            } else {
                                format.expected(
                                    &[format.decoded(addend), (product_sign, m1 * m2, e1 + e2)],
                                    nearest,
                                    rmode,
                                )
                            };
                            assert_eq!(
                                run(instruction, n, m, a, format.width(), rmode << RMODE_SHIFT),
                                (u128::from(expected.0), KEPT | expected.1),
                                "{instruction:?} {n:#x} {m:#x} {a:#x} rmode {rmode}"
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases, 2 * 14 * 14 * 14 * 4 * 4);
}

/// A sum whose second value lies far below the first's last place: only whether it is zero decides the rounding, in
/// each direction, as the exact sum worked out here says. 1.0 + 2^-1074 to nearest is 1.0, toward plus infinity the
/// next double up; 1.0 - 2^-1074 toward zero is the next double down; and a fused product far below the addend the same.
#[test]
fn a_value_far_below_the_last_place_only_decides_the_direction() {
    let format = double();
    let one = 1.0_f64.to_bits();
    let up = 1.0_f64.next_up().to_bits();
    let down = 1.0_f64.next_down().to_bits();
    let width = format.width();
    let toward = |rmode: u64| rmode << RMODE_SHIFT;
    assert_eq!(
        run(Instruction::FaddDouble, one, 1, 0, width, 0),
        (u128::from(one), KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FaddDouble, one, 1, 0, width, toward(1)),
        (u128::from(up), KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FsubDouble, one, 1, 0, width, toward(3)),
        (u128::from(down), KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FsubDouble, one, 1, 0, width, toward(2)),
        (u128::from(down), KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FsubDouble, one, 1, 0, width, toward(1)),
        (u128::from(one), KEPT | IXC)
    );
    // 2^-600 * 2^-600 is 2^-1200, below every double: FMADD with addend 1.0 rounds as 1.0 plus a sliver.
    let tiny = 0x1A70_0000_0000_0000_u64;
    assert_eq!(
        run(Instruction::FmaddDouble, tiny, tiny, one, width, toward(1)),
        (u128::from(up), KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FmsubDouble, tiny, tiny, one, width, toward(3)),
        (u128::from(down), KEPT | IXC)
    );
    assert_eq!(
        run(Instruction::FmaddDouble, tiny, tiny, one, width, 0),
        (u128::from(one), KEPT | IXC)
    );
}

/// NaNs, infinities and zeros, as Arm's pseudocode gives them: FPProcessNaNs takes the first signaling NaN made quiet
/// with Invalid Operation, else the first quiet NaN, or the default NaN where FPCR.DN is set; infinities of opposite
/// signs give the default NaN with Invalid Operation; FSUB flips the second sign only after NaNs are processed.
#[test]
fn special_operands_of_sums_give_what_arm_gives() {
    let format = double();
    let width = format.width();
    let (quiet, signaling, negative_quiet) = (
        0x7FF8_0000_0000_0001_u64,
        0x7FF0_0000_0000_0002_u64,
        0xFFF8_0000_0000_0003_u64,
    );
    let infinity = 0x7FF0_0000_0000_0000_u64;
    let negative_infinity = infinity | (1 << 63);
    let default = 0x7FF8_0000_0000_0000_u64;
    let one = 1.0_f64.to_bits();
    use Instruction as I;
    let cases = [
        (
            I::FaddDouble,
            quiet,
            signaling,
            0,
            signaling | (1 << 51),
            IOC,
        ),
        (I::FaddDouble, negative_quiet, quiet, 0, negative_quiet, 0),
        (I::FaddDouble, one, negative_quiet, 0, negative_quiet, 0),
        // FSUB keeps a NaN second operand's sign.
        (I::FsubDouble, one, negative_quiet, 0, negative_quiet, 0),
        (I::FaddDouble, one, signaling, DN, default, IOC),
        (I::FaddDouble, infinity, negative_infinity, 0, default, IOC),
        (I::FsubDouble, infinity, infinity, 0, default, IOC),
        (I::FsubDouble, infinity, negative_infinity, 0, infinity, 0),
        (
            I::FaddDouble,
            negative_infinity,
            one,
            0,
            negative_infinity,
            0,
        ),
        (I::FsubDouble, one, infinity, 0, negative_infinity, 0),
        // An infinity in either operand, with a finite value in the other, is the result.
        (I::FaddDouble, one, infinity, 0, infinity, 0),
        (I::FaddDouble, infinity, one, 0, infinity, 0),
        (
            I::FaddDouble,
            one,
            negative_infinity,
            0,
            negative_infinity,
            0,
        ),
        (I::FsubDouble, one, negative_infinity, 0, infinity, 0),
        (I::FsubDouble, infinity, one, 0, infinity, 0),
        // Zeros: -0 + -0 is -0; +0 + -0 is +0 to nearest, -0 toward minus infinity.
        (I::FaddDouble, 1 << 63, 1 << 63, 0, 1 << 63, 0),
        (I::FaddDouble, 0, 1 << 63, 0, 0, 0),
        (I::FaddDouble, 0, 1 << 63, 2 << RMODE_SHIFT, 1 << 63, 0),
        (I::FsubDouble, one, one, 2 << RMODE_SHIFT, 1 << 63, 0),
        (I::FsubDouble, one, one, 1 << RMODE_SHIFT, 0, 0),
    ];
    for (instruction, a, b, fpcr, expected, flags) in cases {
        assert_eq!(
            run(instruction, a, b, 0, width, fpcr),
            (u128::from(expected), KEPT | flags),
            "{instruction:?} {a:#x} {b:#x} fpcr {fpcr:#x}"
        );
    }
}

/// FPMulAdd's NaNs and infinities: the addend's signaling NaN first, then the multiplicands' in order, then the quiet
/// ones in the same order; a quiet NaN addend with an infinity times a zero gives the default NaN with Invalid
/// Operation; an infinity times a zero, or an infinite addend with an infinite product of the other sign, the default
/// NaN; FMSUB and FNMADD negate a NaN multiplicand or addend before it is processed.
#[test]
fn special_operands_of_fused_sums_give_what_arm_gives() {
    let width = 64;
    let (quiet, signaling) = (0x7FF8_0000_0000_0001_u64, 0x7FF0_0000_0000_0002_u64);
    let (other_quiet, other_signaling) = (0x7FF8_0000_0000_0004_u64, 0x7FF0_0000_0000_0005_u64);
    let infinity = 0x7FF0_0000_0000_0000_u64;
    let default = 0x7FF8_0000_0000_0000_u64;
    let (one, two, zero) = (1.0_f64.to_bits(), 2.0_f64.to_bits(), 0_u64);
    let sign = 1_u64 << 63;
    use Instruction as I;
    // (instruction, Vn, Vm, Va, result, flags)
    let cases = [
        (
            I::FmaddDouble,
            signaling,
            other_signaling,
            quiet,
            signaling | (1 << 51),
            IOC,
        ),
        (
            I::FmaddDouble,
            quiet,
            other_signaling,
            quiet,
            other_signaling | (1 << 51),
            IOC,
        ),
        (
            I::FmaddDouble,
            quiet,
            other_quiet,
            signaling,
            signaling | (1 << 51),
            IOC,
        ),
        (I::FmaddDouble, other_quiet, quiet, one, other_quiet, 0),
        (I::FmaddDouble, one, quiet, other_quiet, other_quiet, 0),
        (I::FmaddDouble, infinity, zero, quiet, default, IOC),
        (I::FmaddDouble, zero, infinity, one, default, IOC),
        (I::FmaddDouble, infinity, one, infinity | sign, default, IOC),
        (I::FmaddDouble, infinity, one, infinity, infinity, 0),
        (
            I::FmaddDouble,
            one,
            two,
            infinity | sign,
            infinity | sign,
            0,
        ),
        // An infinite product or addend, with the other finite, is the result.
        (I::FmaddDouble, one, two, infinity, infinity, 0),
        (I::FmaddDouble, infinity, one, two, infinity, 0),
        (
            I::FmaddDouble,
            one,
            infinity | sign,
            two,
            infinity | sign,
            0,
        ),
        // FMSUB negates Vn, a NaN too; FNMADD negates Vn and Va.
        (I::FmsubDouble, quiet, one, two, quiet | sign, 0),
        (I::FnmaddDouble, one, one, quiet, quiet | sign, 0),
        (
            I::FnmsubDouble,
            quiet,
            one,
            other_quiet,
            other_quiet | sign,
            0,
        ),
        (I::FmsubDouble, infinity, one, infinity, default, IOC),
        // -0 + (-0 * 1) is -0; +0 + (-0 * 1) is +0.
        (
            I::FmaddDouble,
            zero | sign,
            one,
            zero | sign,
            zero | sign,
            0,
        ),
        (I::FmaddDouble, zero | sign, one, zero, zero, 0),
    ];
    for (instruction, n, m, a, expected, flags) in cases {
        assert_eq!(
            run(instruction, n, m, a, width, 0),
            (u128::from(expected), KEPT | flags),
            "{instruction:?} {n:#x} {m:#x} {a:#x}"
        );
    }
}

/// FZ flushes denormal operands of every source to zero with Input Denormal, and a tiny result to zero with Underflow;
/// FZ16 flushes half-precision ones without Input Denormal:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPUnpackBase.3
#[test]
fn flush_to_zero_flushes_every_source_and_tiny_sums() {
    use Instruction as I;
    let (one, smallest_normal) = (1.0_f64.to_bits(), f64::MIN_POSITIVE.to_bits());
    // A denormal plus one: one, with Input Denormal.
    assert_eq!(
        run(I::FaddDouble, 1, one, 0, 64, FZ),
        (u128::from(one), KEPT | IDC)
    );
    assert_eq!(
        run(I::FaddDouble, one, 1, 0, 64, FZ),
        (u128::from(one), KEPT | IDC)
    );
    assert_eq!(
        run(I::FmaddDouble, one, one, 1, 64, FZ),
        (u128::from(one), KEPT | IDC)
    );
    assert_eq!(
        run(I::FmaddDouble, 1, one, one, 64, FZ),
        (u128::from(one), KEPT | IDC)
    );
    assert_eq!(
        run(I::FmaddDouble, one, 1, one, 64, FZ),
        (u128::from(one), KEPT | IDC)
    );
    // Without FZ the denormal counts: 1 + 2^-1074 to nearest is 1, inexact.
    assert_eq!(
        run(I::FaddDouble, 1, one, 0, 64, 0),
        (u128::from(one), KEPT | IXC)
    );
    // 1.5 * 2^-1022 less 2^-1022 is 2^-1023, tiny: flushed under FZ with Underflow and no Inexact. The smallest normal
    // less the smallest denormal is a denormal, exact, so it raises nothing without FZ.
    let difference = smallest_normal - 1;
    assert_eq!(
        run(
            I::FsubDouble,
            0x0018_0000_0000_0000,
            smallest_normal,
            0,
            64,
            FZ
        ),
        (0, KEPT | UFC)
    );
    assert_eq!(
        run(I::FsubDouble, smallest_normal, 1, 0, 64, 0),
        (u128::from(difference), KEPT)
    );
    // A denormal flushed against a denormal of the other sign: +0 + -0 is +0, with Input Denormal.
    assert_eq!(
        run(I::FaddDouble, 1, 1 | (1 << 63), 0, 64, FZ),
        (0, KEPT | IDC)
    );
    // Half precision: FZ16 flushes a denormal without Input Denormal; FZ does not flush halves.
    assert_eq!(
        run(I::FaddHalf, 0x0001, 0x3C00, 0, 16, FZ16),
        (0x3C00, KEPT)
    );
    assert_eq!(run(I::FaddHalf, 0x0001, 0x0001, 0, 16, FZ), (0x0002, KEPT));
    assert_eq!(
        run(I::FmaddHalf, 0x0001, 0x3C00, 0x0001, 16, FZ16),
        (0, KEPT)
    );
}

/// Half precision against values worked out by hand from IEEE 754 binary16: 1 + 2^-11 is a tie between 1 and 1 + 2^-10,
/// to nearest 1 (even) and toward plus infinity 1 + 2^-10; 65504 + 16 overflows to nearest; 1.5 * 1.5 + 0.25 is 2.5
/// exactly; 2^-14 * 2^-1 is the denormal 0x0200 exactly; ftype 10 is UNDEFINED.
#[test]
fn half_precision_sums() {
    use Instruction as I;
    let up = 1 << RMODE_SHIFT;
    assert_eq!(
        run(I::FaddHalf, 0x3C00, 0x1000, 0, 16, 0),
        (0x3C00, KEPT | IXC)
    );
    assert_eq!(
        run(I::FaddHalf, 0x3C00, 0x1000, 0, 16, up),
        (0x3C01, KEPT | IXC)
    );
    assert_eq!(
        run(I::FaddHalf, 0x7BFF, 0x4C00, 0, 16, 0),
        (0x7C00, KEPT | OFC | IXC)
    );
    assert_eq!(
        run(I::FsubHalf, 0x3C00, 0x3C00, 0, 16, 2 << RMODE_SHIFT),
        (0x8000, KEPT)
    );
    assert_eq!(
        run(I::FmaddHalf, 0x3E00, 0x3E00, 0x3400, 16, 0),
        (0x4100, KEPT)
    );
    assert_eq!(
        run(I::FnmaddHalf, 0x3E00, 0x3E00, 0x3400, 16, 0),
        (0xC100, KEPT)
    );
    assert_eq!(run(I::FmaddHalf, 0x0400, 0x3800, 0, 16, 0), (0x0200, KEPT));
    // ftype 10 with the double's encoding is UNDEFINED and changes nothing.
    for instruction in [I::FaddDouble, I::FmaddDouble] {
        let word = (instruction.to_fixed_bits().value & !(0b11 << 22)) | (0b10 << 22);
        let mut processor = ZERO_PROCESSOR;
        assert_eq!(
            simulate_stated(instruction, &mut processor, word),
            Some(Err(crate::Exception::UndefinedInstruction))
        );
        assert_eq!(processor, ZERO_PROCESSOR);
    }
}

/// With any one of FPCR's FEAT_AFP fields FIZ<0>, AH<1>, NEP<2> or trap enables IOE<8>, DZE<9>, OFE<10>, UFE<11>,
/// IXE<12>, IDE<15> set, named from Arm's register description, FADD, FSUB, FMADD, FMSUB, FNMADD and FNMSUB of each
/// precision state no step and leave the processor as it was; with any other single bit set that they do not read (all
/// but FZ16, RMode, FZ and DN), the step is the one with FPCR zero:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register
#[test]
fn a_feature_field_or_trap_enable_states_no_step() {
    use Instruction as I;
    // 1.5, 3.0 and 0.25 in each precision, from IEEE 754's binary16, binary32 and binary64.
    let half = (0x3E00, 0x4200, 0x3400);
    let single = (0x3FC0_0000, 0x4040_0000, 0x3E80_0000);
    let double = (
        0x3FF8_0000_0000_0000,
        0x4008_0000_0000_0000,
        0x3FD0_0000_0000_0000,
    );
    let cases = [
        (I::FaddHalf, half),
        (I::FsubHalf, half),
        (I::FmaddHalf, half),
        (I::FmsubHalf, half),
        (I::FnmaddHalf, half),
        (I::FnmsubHalf, half),
        (I::FaddSingle, single),
        (I::FsubSingle, single),
        (I::FmaddSingle, single),
        (I::FmsubSingle, single),
        (I::FnmaddSingle, single),
        (I::FnmsubSingle, single),
        (I::FaddDouble, double),
        (I::FsubDouble, double),
        (I::FmaddDouble, double),
        (I::FmsubDouble, double),
        (I::FnmaddDouble, double),
        (I::FnmsubDouble, double),
    ];
    // Rd<4:0> 0, Rn<9:5> 1, Rm<20:16> 2 and, for the three-source forms, Ra<14:10> 3, from Arm's encodings.
    let stepped = |instruction: Instruction<Infallible>, (n, m, a): (u64, u64, u64), fpcr: u64| {
        let fixed = instruction.to_fixed_bits();
        let addend = if fixed.mask & (0x1F << 10) == 0 {
            3 << 10
        } else {
            0
        };
        let word = fixed.value | (1 << 5) | (2 << 16) | addend;
        let mut processor = ZERO_PROCESSOR;
        processor.vector_registers[0] = u128::MAX;
        processor.vector_registers[1] = u128::from(n);
        processor.vector_registers[2] = u128::from(m);
        processor.vector_registers[3] = u128::from(a);
        processor.floating_point_control = fpcr;
        processor.floating_point_status = KEPT;
        let before = processor.clone();
        let outcome = simulate_stated(instruction, &mut processor, word);
        (outcome, before, processor)
    };
    let mut unstated = 0;
    for (instruction, operands) in cases {
        for (name, bit) in UNSTATED_CONTROLS {
            let (outcome, before, after) = stepped(instruction, operands, bit);
            assert_eq!(outcome, None, "{instruction:?} {name}");
            assert_eq!(after, before, "{instruction:?} {name}");
            unstated += 1;
        }
        let (outcome, _, after) = stepped(instruction, operands, 0);
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        let unread = UNSTATED_CONTROLS
            .iter()
            .fold(READ_CONTROLS, |bits, (_, bit)| bits | bit);
        for bit in (0..u64::BITS).map(|shift| 1_u64 << shift) {
            if unread & bit != 0 {
                continue;
            }
            let (other_outcome, _, mut other) = stepped(instruction, operands, bit);
            assert_eq!(other.floating_point_control, bit);
            other.floating_point_control = 0;
            assert_eq!(other_outcome, outcome, "{instruction:?} fpcr {bit:#x}");
            assert_eq!(other, after, "{instruction:?} fpcr {bit:#x}");
        }
    }
    assert_eq!(unstated, 18 * 9);
}
