//! The scalar floating-point instructions that round nothing, each through the step relation's simulation, against
//! Rust's own `f64` and `f32` ordering, sign operations and `is_subnormal`, which share no code with the model; half
//! precision against the IEEE 754 binary16 value, worked out here.

use alloc::format;
use core::cmp::Ordering;
use core::convert::Infallible;

use crate::condition_flags::Nzcv;
use crate::encoding::{RD, RM, RN};
use crate::floating_point::{
    ALTERNATE_HANDLING, FLUSH_HALF_TO_ZERO, FLUSH_TO_ZERO, INPUT_DENORMAL, INVALID_OPERATION,
    TRAP_ENABLES,
};
use crate::step::simulate_stated;
use crate::{Exception, Instruction, Processor, ZERO_PROCESSOR};

/// The fields of Arm's encodings the tests set, written out here rather than taken from the model: ftype<23:22>,
/// cond<15:12> and nzcv<3:0>.
const FTYPE: crate::encoding::Field = crate::encoding::Field::new(22, 2);
const CONDITION: crate::encoding::Field = crate::encoding::Field::new(12, 4);
const FLAGS_IMMEDIATE: crate::encoding::Field = crate::encoding::Field::new(0, 4);

/// A bit of FPSR no instruction here raises, which each keeps.
const KEPT: u64 = 1 << 31;
/// Bits above every precision in the destination before, which a scalar write clears.
const ABOVE: u128 = 0xA5A5_A5A5_A5A5_A5A5_A5A5_A5A5_A5A5_A5A5;

/// The operand values of each test, as doubles: zeros, the smallest and largest denormal, one, the largest normal,
/// infinities, a quiet NaN, a negative quiet NaN and a signaling NaN.
fn double_values() -> [u64; 15] {
    [
        0.0_f64.to_bits(),
        (-0.0_f64).to_bits(),
        1,
        (1_u64 << 63) | 1,
        0x000F_FFFF_FFFF_FFFF,
        1.0_f64.to_bits(),
        (-1.0_f64).to_bits(),
        1.5_f64.to_bits(),
        f64::MAX.to_bits(),
        f64::MIN.to_bits(),
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::NAN.to_bits(),
        f64::NAN.to_bits() | (1 << 63),
        0x7FF0_0000_0000_0001,
    ]
}

/// The same values as singles.
fn single_values() -> [u64; 15] {
    [
        0.0_f32.to_bits(),
        (-0.0_f32).to_bits(),
        1,
        (1 << 31) | 1,
        0x007F_FFFF,
        1.0_f32.to_bits(),
        (-1.0_f32).to_bits(),
        1.5_f32.to_bits(),
        f32::MAX.to_bits(),
        f32::MIN.to_bits(),
        f32::INFINITY.to_bits(),
        f32::NEG_INFINITY.to_bits(),
        f32::NAN.to_bits(),
        f32::NAN.to_bits() | (1 << 31),
        0x7F80_0001,
    ]
    .map(u64::from)
}

/// The same values as halves.
fn half_values() -> [u64; 15] {
    [
        0x0000, 0x8000, 0x0001, 0x8001, 0x03FF, 0x3C00, 0xBC00, 0x3E00, 0x7BFF, 0xFBFF, 0x7C00,
        0xFC00, 0x7E00, 0xFE00, 0x7C01,
    ]
}

/// The IEEE 754 binary16 value of the bits, exactly, as a double: `(-1)^s * 2^-24 * frac` for a zero exponent,
/// `(-1)^s * 2^(exp - 25) * (1024 + frac)` up to 30, infinity or NaN for 31.
fn half_value(bits: u64) -> f64 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let (exp, frac) = (((bits >> 10) & 0x1F) as i32, (bits & 0x3FF) as f64);
    sign * match exp {
        0 => frac * 2.0_f64.powi(-24),
        31 if frac == 0.0 => f64::INFINITY,
        31 => f64::NAN,
        _ => (1024.0 + frac) * 2.0_f64.powi(exp - 25),
    }
}

/// A precision's instructions here and its values: (FABS, FNEG, FCSEL, FCMP, FCMPE, FCMP with zero, FCMPE with zero,
/// FCCMP, FCCMPE), the bits of a value, the value of bits, whether bits are a signaling NaN, and whether a denormal
/// flushed by FPCR raises Input Denormal.
struct Precision {
    instructions: [Instruction<Infallible>; 9],
    values: [u64; 15],
    value: fn(u64) -> f64,
    sign: u64,
    quiet: u64,
    exponent: u64,
    flush: u64,
    raises_denormal: bool,
}

fn precisions() -> [Precision; 3] {
    use Instruction as I;
    [
        Precision {
            instructions: [
                I::FabsDouble,
                I::FnegDouble,
                I::FcselDouble,
                I::FcmpDouble,
                I::FcmpeDouble,
                I::FcmpImmediateDouble,
                I::FcmpeImmediateDouble,
                I::FccmpDouble,
                I::FccmpeDouble,
            ],
            values: double_values(),
            value: f64::from_bits,
            sign: 1 << 63,
            quiet: 1 << 51,
            exponent: 0x7FF0_0000_0000_0000,
            flush: FLUSH_TO_ZERO,
            raises_denormal: true,
        },
        Precision {
            instructions: [
                I::FabsSingle,
                I::FnegSingle,
                I::FcselSingle,
                I::FcmpSingle,
                I::FcmpeSingle,
                I::FcmpImmediateSingle,
                I::FcmpeImmediateSingle,
                I::FccmpSingle,
                I::FccmpeSingle,
            ],
            values: single_values(),
            value: |bits| f64::from(f32::from_bits(bits as u32)),
            sign: 1 << 31,
            quiet: 1 << 22,
            exponent: 0x7F80_0000,
            flush: FLUSH_TO_ZERO,
            raises_denormal: true,
        },
        Precision {
            instructions: [
                I::FabsHalf,
                I::FnegHalf,
                I::FcselHalf,
                I::FcmpHalf,
                I::FcmpeHalf,
                I::FcmpImmediateHalf,
                I::FcmpeImmediateHalf,
                I::FccmpHalf,
                I::FccmpeHalf,
            ],
            values: half_values(),
            value: half_value,
            sign: 1 << 15,
            quiet: 1 << 9,
            exponent: 0x7C00,
            flush: FLUSH_HALF_TO_ZERO,
            raises_denormal: false,
        },
    ]
}

impl Precision {
    fn is_nan(&self, bits: u64) -> bool {
        (self.value)(bits).is_nan()
    }

    fn is_signaling(&self, bits: u64) -> bool {
        self.is_nan(bits) && bits & self.quiet == 0
    }

    fn is_denormal(&self, bits: u64) -> bool {
        bits & self.exponent == 0 && bits & !self.sign != 0
    }
}

/// Runs the instruction with Rd 0, Rn 1 and Rm 2 holding the operands above `ABOVE`'s bits, and the fields given.
fn run(
    instruction: Instruction<Infallible>,
    fields: &[(crate::encoding::Field, u32)],
    first: u64,
    second: u64,
    fpcr: u64,
    flags: Nzcv,
) -> (Option<Result<Option<u64>, Exception>>, Processor<()>) {
    // A compare's bits 4:0 are its opcode and flags, not Rd.
    let fixed = instruction.to_fixed_bits();
    let destination = if fixed.mask & RD.to_bits(u32::MAX) == 0 {
        &[(RD, 0)][..]
    } else {
        &[]
    };
    let word = destination
        .iter()
        .chain(&[(RN, 1), (RM, 2)])
        .chain(fields)
        .fold(fixed.value, |word, (field, value)| {
            (word & !field.to_bits(u32::MAX)) | field.to_bits(*value)
        });
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = ABOVE;
    // Each operand register holds other bits above the precision's: ftype 00 single, 01 double, 11 half.
    let width = match FTYPE.read(word) {
        0b00 => 32,
        0b11 => 16,
        _ => 64,
    };
    let above = ABOVE & !((1_u128 << width) - 1);
    processor.vector_registers[1] = above | u128::from(first);
    processor.vector_registers[2] = above | u128::from(second);
    processor.floating_point_control = fpcr;
    processor.floating_point_status = KEPT;
    processor.condition_flags = flags;
    let outcome = simulate_stated(instruction, &mut processor, word);
    (outcome, processor)
}

/// The flags FPCompare gives an order: 0110 equal, 1000 less, 0010 greater, 0011 unordered.
fn to_flags(order: Option<Ordering>) -> Nzcv {
    let (negative, zero, carry, overflow) = match order {
        Some(Ordering::Equal) => (false, true, true, false),
        Some(Ordering::Less) => (true, false, false, false),
        Some(Ordering::Greater) => (false, false, true, false),
        None => (false, false, true, true),
    };
    Nzcv {
        negative,
        zero,
        carry,
        overflow,
    }
}

const NO_FLAGS: Nzcv = Nzcv {
    negative: false,
    zero: false,
    carry: false,
    overflow: false,
};

/// FCMP and FCMPE, with a register and with zero, set the flags of the operands' order, a flushed denormal a zero, and
/// raise Invalid Operation for a signaling NaN, or for any NaN for FCMPE, and Input Denormal for a flushed single or
/// double (FZ16 flushes a half without it):
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPCompare.4
#[test]
fn compares_set_the_flags_of_the_order_of_the_values() {
    let mut cases = 0;
    for precision in precisions() {
        for fpcr in [0, precision.flush] {
            let flushed = |bits: u64| {
                if fpcr != 0 && precision.is_denormal(bits) {
                    0.0
                } else {
                    (precision.value)(bits)
                }
            };
            for first in precision.values {
                for second in precision.values {
                    for (index, signals, with_zero) in [
                        (3, false, false),
                        (4, true, false),
                        (5, false, true),
                        (6, true, true),
                    ] {
                        let instruction = precision.instructions[index];
                        let second = if with_zero { 0 } else { second };
                        let (outcome, after) = run(instruction, &[], first, second, fpcr, NO_FLAGS);
                        let order = flushed(first).partial_cmp(&flushed(second));
                        let nan = precision.is_nan(first) || precision.is_nan(second);
                        let invalid = (nan && signals)
                            || precision.is_signaling(first)
                            || precision.is_signaling(second);
                        let denormal = fpcr != 0
                            && precision.raises_denormal
                            && (precision.is_denormal(first) || precision.is_denormal(second));
                        let status = KEPT
                            | if invalid { INVALID_OPERATION } else { 0 }
                            | if denormal { INPUT_DENORMAL } else { 0 };
                        let what = format!("{instruction:?} {first:#x} {second:#x} fpcr {fpcr:#x}");
                        assert_eq!(outcome, Some(Ok(None)), "{what}");
                        assert_eq!(after.condition_flags, to_flags(order), "{what}");
                        assert_eq!(after.floating_point_status, status, "{what}");
                        assert_eq!(after.vector_registers[0], ABOVE, "{what}");
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 3 * 2 * 15 * 15 * 4);
}

/// FCCMP and FCCMPE set the compare's flags where the condition holds and the immediate's where it fails, then raising
/// nothing: https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCCMP--Floating-point-conditional-quiet-compare--scalar--
#[test]
fn conditional_compares_take_the_immediate_where_the_condition_fails() {
    // EQ holds with Z set, fails with it clear; NV always holds.
    let zero = Nzcv {
        zero: true,
        ..NO_FLAGS
    };
    for precision in precisions() {
        for (index, signals) in [(7, false), (8, true)] {
            let instruction = precision.instructions[index];
            for first in precision.values {
                for second in precision.values {
                    let order = (precision.value)(first).partial_cmp(&(precision.value)(second));
                    let nan = precision.is_nan(first) || precision.is_nan(second);
                    let invalid = (nan && signals)
                        || precision.is_signaling(first)
                        || precision.is_signaling(second);
                    let what = format!("{instruction:?} {first:#x} {second:#x}");
                    for (condition, flags) in [(0, zero), (15, NO_FLAGS)] {
                        let (outcome, after) = run(
                            instruction,
                            &[(CONDITION, condition), (FLAGS_IMMEDIATE, 0b0101)],
                            first,
                            second,
                            0,
                            flags,
                        );
                        assert_eq!(outcome, Some(Ok(None)), "{what}");
                        assert_eq!(after.condition_flags, to_flags(order), "{what}");
                        assert_eq!(
                            after.floating_point_status,
                            KEPT | if invalid { INVALID_OPERATION } else { 0 },
                            "{what}"
                        );
                    }
                    let (_, after) = run(
                        instruction,
                        &[(CONDITION, 0), (FLAGS_IMMEDIATE, 0b0101)],
                        first,
                        second,
                        0,
                        NO_FLAGS,
                    );
                    assert_eq!(
                        after.condition_flags,
                        Nzcv {
                            zero: true,
                            overflow: true,
                            ..NO_FLAGS
                        },
                        "{what}"
                    );
                    assert_eq!(after.floating_point_status, KEPT, "{what}");
                }
            }
        }
    }
}

/// FABS clears the sign bit and FNEG inverts it, a NaN's too, and FCSEL takes Vn where the condition holds and Vm
/// where it fails; each writes the precision's bits and clears the register above them, raising nothing:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FABS--scalar---Floating-point-absolute-value--scalar--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCSEL--Floating-point-conditional-select--scalar--
#[test]
fn sign_operations_and_selects_write_the_bits_arm_gives() {
    let negative = Nzcv {
        negative: true,
        ..NO_FLAGS
    };
    for precision in precisions() {
        for first in precision.values {
            for (index, expected) in [(0, first & !precision.sign), (1, first ^ precision.sign)] {
                let instruction = precision.instructions[index];
                let (outcome, after) = run(instruction, &[], first, 0, 0, NO_FLAGS);
                assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {first:#x}");
                assert_eq!(
                    after.vector_registers[0],
                    u128::from(expected),
                    "{instruction:?} {first:#x}"
                );
                assert_eq!(
                    after.floating_point_status, KEPT,
                    "{instruction:?} {first:#x}"
                );
            }
            // MI holds with N set and fails with it clear.
            let second = precision.values[5];
            let select = precision.instructions[2];
            for (flags, expected) in [(negative, first), (NO_FLAGS, second)] {
                let (outcome, after) = run(select, &[(CONDITION, 4)], first, second, 0, flags);
                assert_eq!(outcome, Some(Ok(None)), "{first:#x}");
                assert_eq!(
                    after.vector_registers[0],
                    u128::from(expected),
                    "{first:#x}"
                );
            }
        }
    }
    // Rust's own sign operations agree on the doubles.
    for bits in double_values() {
        let (_, absolute) = run(Instruction::FabsDouble, &[], bits, 0, 0, NO_FLAGS);
        let (_, negated) = run(Instruction::FnegDouble, &[], bits, 0, 0, NO_FLAGS);
        assert_eq!(
            absolute.vector_registers[0],
            u128::from(f64::from_bits(bits).abs().to_bits())
        );
        assert_eq!(
            negated.vector_registers[0],
            u128::from((-f64::from_bits(bits)).to_bits())
        );
    }
}

/// ftype 10 is UNDEFINED, changing nothing; with any of FPCR's FEAT_AFP fields or trap enables set no step is stated,
/// and the processor is left as it was:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMP--Floating-point-quiet-compare--scalar--
#[test]
fn an_undefined_ftype_and_an_unstated_control_change_nothing() {
    for instruction in precisions()
        .iter()
        .flat_map(|precision| precision.instructions)
    {
        let (outcome, after) = run(instruction, &[(FTYPE, 0b10)], 1, 2, 0, NO_FLAGS);
        assert_eq!(
            outcome,
            Some(Err(Exception::UndefinedInstruction)),
            "{instruction:?}"
        );
        assert_eq!(after.vector_registers[0], ABOVE, "{instruction:?}");
        assert_eq!(after.floating_point_status, KEPT, "{instruction:?}");
        assert_eq!(after.condition_flags, NO_FLAGS, "{instruction:?}");
        for bit in (0..u64::BITS).map(|shift| 1_u64 << shift) {
            if (ALTERNATE_HANDLING | TRAP_ENABLES) & bit == 0 {
                continue;
            }
            let (outcome, after) = run(instruction, &[], 1, 2, bit, NO_FLAGS);
            assert_eq!(outcome, None, "{instruction:?} fpcr {bit:#x}");
            assert_eq!(
                after.vector_registers[0], ABOVE,
                "{instruction:?} fpcr {bit:#x}"
            );
            assert_eq!(
                after.floating_point_status, KEPT,
                "{instruction:?} fpcr {bit:#x}"
            );
            assert_eq!(
                after.condition_flags, NO_FLAGS,
                "{instruction:?} fpcr {bit:#x}"
            );
        }
    }
}
