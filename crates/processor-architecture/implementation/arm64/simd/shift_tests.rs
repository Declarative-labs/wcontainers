//! The shifts by an immediate through the step relation's simulation, at every element size and shift, against each
//! lane worked out here from Arm's description of each instruction with whole numbers, sharing no code with the model.

use alloc::format;
use alloc::vec;
use core::convert::Infallible;

use crate::encoding::{Field, RD, RN};
use crate::step::simulate_stated;
use crate::{Exception, Instruction, ZERO_PROCESSOR};

/// The fields the tests set, written out from Arm's encoding: Q<30> and immh:immb<22:16>.
const Q: Field = Field::new(30, 1);
const IMMH_IMMB: Field = Field::new(16, 7);

/// What a shift does to each lane, as Arm describes it.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Right {
        unsigned: bool,
        rounding: bool,
        accumulate: bool,
    },
    Left,
    InsertRight,
    InsertLeft,
    Narrow {
        rounding: bool,
    },
    Long {
        unsigned: bool,
    },
}

fn kinds() -> [(
    Instruction<Infallible>,
    Option<Instruction<Infallible>>,
    Kind,
); 15] {
    use Instruction as I;
    let right = |unsigned, rounding, accumulate| Kind::Right {
        unsigned,
        rounding,
        accumulate,
    };
    [
        (
            I::SshrVectorImmediate,
            Some(I::SshrScalarD),
            right(false, false, false),
        ),
        (
            I::UshrVectorImmediate,
            Some(I::UshrScalarD),
            right(true, false, false),
        ),
        (
            I::SrshrVectorImmediate,
            Some(I::SrshrScalarD),
            right(false, true, false),
        ),
        (
            I::UrshrVectorImmediate,
            Some(I::UrshrScalarD),
            right(true, true, false),
        ),
        (
            I::SsraVectorImmediate,
            Some(I::SsraScalarD),
            right(false, false, true),
        ),
        (
            I::UsraVectorImmediate,
            Some(I::UsraScalarD),
            right(true, false, true),
        ),
        (
            I::SrsraVectorImmediate,
            Some(I::SrsraScalarD),
            right(false, true, true),
        ),
        (
            I::UrsraVectorImmediate,
            Some(I::UrsraScalarD),
            right(true, true, true),
        ),
        (I::ShlVectorImmediate, Some(I::ShlScalarD), Kind::Left),
        (
            I::SriVectorImmediate,
            Some(I::SriScalarD),
            Kind::InsertRight,
        ),
        (I::SliVectorImmediate, Some(I::SliScalarD), Kind::InsertLeft),
        (I::Shrn, None, Kind::Narrow { rounding: false }),
        (I::Rshrn, None, Kind::Narrow { rounding: true }),
        (I::Sshll, None, Kind::Long { unsigned: false }),
        (I::Ushll, None, Kind::Long { unsigned: true }),
    ]
}

/// The lane of `bits` bits at the index.
fn lane(vector: u128, index: u32, bits: u32) -> u128 {
    (vector >> (index * bits)) & (u128::MAX >> (128 - bits))
}

/// The lane as a signed or unsigned whole number.
fn value(vector: u128, index: u32, bits: u32, unsigned: bool) -> i128 {
    let lane = lane(vector, index, bits) as i128;
    if unsigned || lane < 1 << (bits - 1) {
        lane
    } else {
        lane - (1 << bits)
    }
}

/// V0 after the shift of V1 into V0 as Arm describes it: esize from the highest set bit of immh, a left shift of
/// `immh:immb - esize` and a right shift of `2 * esize - immh:immb`; `datasize` bits written, the rest of V0 zero, but
/// for the second narrowing, which writes the upper half and keeps the lower.
fn expected(
    kind: Kind,
    operand: u128,
    destination: u128,
    immediate: u32,
    datasize: u32,
    upper: bool,
) -> u128 {
    let esize = 8 << (31 - (immediate >> 3).leading_zeros());
    let (left, right) = (immediate - esize, 2 * esize - immediate);
    let ones = u128::MAX >> (128 - esize);
    let mut result = 0;
    match kind {
        Kind::Narrow { rounding } => {
            for index in 0..64 / esize {
                let wide = lane(operand, index, 2 * esize) as i128;
                let round = if rounding { 1 << (right - 1) } else { 0 };
                result |= ((((wide + round) >> right) as u128) & ones) << (index * esize);
            }
            return if upper {
                (result << 64) | (destination & u128::from(u64::MAX))
            } else {
                result
            };
        }
        Kind::Long { unsigned } => {
            let part = if upper { 64 } else { 0 };
            for index in 0..64 / esize {
                let widened = value(operand >> part, index, esize, unsigned) << left;
                result |=
                    ((widened as u128) & (u128::MAX >> (128 - 2 * esize))) << (index * 2 * esize);
            }
            return result;
        }
        _ => {}
    }
    for index in 0..datasize / esize {
        let element = lane(operand, index, esize);
        let old = lane(destination, index, esize);
        let lane_result = match kind {
            Kind::Right {
                unsigned,
                rounding,
                accumulate,
            } => {
                let round = if rounding { 1 << (right - 1) } else { 0 };
                let shifted = (value(operand, index, esize, unsigned) + round) >> right;
                let added = if accumulate {
                    shifted + old as i128
                } else {
                    shifted
                };
                (added as u128) & ones
            }
            Kind::Left => (element << left) & ones,
            Kind::InsertRight => (old & !(ones >> right)) | (element >> right),
            Kind::InsertLeft => (old & !((ones << left) & ones)) | ((element << left) & ones),
            _ => unreachable!("narrowings and widenings return above"),
        };
        result |= lane_result << (index * esize);
    }
    result
}

/// Runs the instruction with Rd 0 and Rn 1 holding the given vectors; gives the outcome and V0 after.
fn run(
    instruction: Instruction<Infallible>,
    q: u32,
    immediate: u32,
    operand: u128,
    destination: u128,
) -> (Option<Result<Option<u64>, Exception>>, u128) {
    let word = [(RD, 0), (RN, 1), (Q, q), (IMMH_IMMB, immediate)]
        .iter()
        .fold(instruction.to_fixed_bits().value, |word, (field, value)| {
            (word & !field.to_bits(u32::MAX)) | field.to_bits(*value)
        });
    let mut processor = ZERO_PROCESSOR;
    processor.vector_registers[0] = destination;
    processor.vector_registers[1] = operand;
    let outcome = simulate_stated(instruction, &mut processor, word);
    (outcome, processor.vector_registers[0])
}

/// Every shift by an immediate, of every element size and shift its decode allows, of a vector of 64 and of 128 bits
/// and of a doubleword scalar, gives each lane Arm describes, on operands whose lanes are positive, negative, all ones
/// and zero:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SSHR--Signed-shift-right--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRI--Shift-right-and-insert--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHRN--SHRN2--Shift-right-narrow--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/USHLL--USHLL2--Unsigned-shift-left-long--immediate--
#[test]
fn every_shift_by_immediate_gives_each_lane_arm_describes() {
    let operands = [
        0x8000_0001_7FFF_FFFF_FEDC_BA98_0123_4567_u128,
        0xFFFF_FFFF_FFFF_FFFF_0000_0000_0000_0000,
        0x7F80_01FF_8001_7FFE_C3A5_5A3C_9669_F00F,
    ];
    let destination = 0x1234_5678_9ABC_DEF0_0FED_CBA9_8765_4321_u128;
    let mut cases = 0;
    for (vector, scalar, kind) in kinds() {
        let narrow_or_long = matches!(kind, Kind::Narrow { .. } | Kind::Long { .. });
        for immediate in 8..128 {
            for q in 0..2 {
                // A vector of one doubleword and a narrowing or widening of doublewords are UNDEFINED.
                if (immediate >= 64 && q == 0 && !narrow_or_long)
                    || (narrow_or_long && immediate >= 64)
                {
                    continue;
                }
                for operand in operands {
                    let datasize = if q == 1 { 128 } else { 64 };
                    let want = expected(kind, operand, destination, immediate, datasize, q == 1);
                    let (outcome, got) = run(vector, q, immediate, operand, destination);
                    let what = format!("{vector:?} Q {q} immh:immb {immediate} {operand:#x}");
                    assert_eq!(outcome, Some(Ok(None)), "{what}");
                    assert_eq!(got, want, "{what}");
                    cases += 1;
                }
            }
            if let (Some(scalar), true) = (scalar, immediate >= 64) {
                for operand in operands {
                    let want = expected(
                        kind,
                        operand & u128::from(u64::MAX),
                        destination & u128::from(u64::MAX),
                        immediate,
                        64,
                        false,
                    );
                    let (outcome, got) = run(scalar, 1, immediate, operand, destination);
                    let what = format!("{scalar:?} immh:immb {immediate} {operand:#x}");
                    assert_eq!(outcome, Some(Ok(None)), "{what}");
                    assert_eq!(got, want, "{what}");
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 8000, "{cases}");
}

/// The decode's UNDEFINED cases end so, changing nothing: a vector of one doubleword (immh<3> set, Q clear),
/// a scalar of a smaller element (immh<3> clear), and a narrowing or widening with immh<3> set:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SSHR--Signed-shift-right--immediate--
#[test]
fn undefined_shift_decodes_change_nothing() {
    let destination = 0x0123_4567_89AB_CDEF_0123_4567_89AB_CDEF_u128;
    for (vector, scalar, kind) in kinds() {
        let narrow_or_long = matches!(kind, Kind::Narrow { .. } | Kind::Long { .. });
        // immh 0000 is a modified immediate's word, whose step the shift states nothing of.
        let (outcome, got) = run(vector, 1, 0b000_0101, u128::MAX, destination);
        assert_eq!((outcome, got), (None, destination), "{vector:?}");
        let mut undefined = vec![(vector, 0, 0b100_0101)];
        if narrow_or_long {
            undefined.push((vector, 1, 0b100_0101));
        }
        if let Some(scalar) = scalar {
            undefined.push((scalar, 1, 0b010_0101));
        }
        for (instruction, q, immediate) in undefined {
            let (outcome, got) = run(instruction, q, immediate, u128::MAX, destination);
            assert_eq!(
                outcome,
                Some(Err(Exception::UndefinedInstruction)),
                "{instruction:?} Q {q} {immediate}"
            );
            assert_eq!(got, destination, "{instruction:?} Q {q} {immediate}");
        }
    }
}

/// The saturating shifts by an immediate as Arm describes them: SQSHL, SQSHLU and UQSHL take `Int(element, unsigned)
/// << (immh:immb - esize)`; SQSHRN, SQRSHRN, SQSHRUN, SQRSHRUN, UQSHRN and UQRSHRN take `(Int(element of 2 * esize,
/// unsigned) + round_const) >> (2 * esize - immh:immb)`; each clamped to `esize` bits, signed or not (`SatQ`), QC set
/// where any lane was clamped.
#[derive(Clone, Copy, Debug)]
struct Saturating {
    narrow: bool,
    rounding: bool,
    source_unsigned: bool,
    result_unsigned: bool,
}

/// Each saturating shift's vector and scalar encodings with what each lane does.
fn saturating_kinds() -> [(Instruction<Infallible>, Instruction<Infallible>, Saturating); 9] {
    use Instruction as I;
    let left = |source_unsigned, result_unsigned| Saturating {
        narrow: false,
        rounding: false,
        source_unsigned,
        result_unsigned,
    };
    let narrow = |rounding, source_unsigned, result_unsigned| Saturating {
        narrow: true,
        rounding,
        source_unsigned,
        result_unsigned,
    };
    [
        (
            I::SqshlVectorImmediate,
            I::SqshlScalarImmediate,
            left(false, false),
        ),
        (I::SqshluVectorImmediate, I::SqshluScalar, left(false, true)),
        (
            I::UqshlVectorImmediate,
            I::UqshlScalarImmediate,
            left(true, true),
        ),
        (
            I::SqshrnVectorImmediate,
            I::SqshrnScalar,
            narrow(false, false, false),
        ),
        (
            I::SqrshrnVectorImmediate,
            I::SqrshrnScalar,
            narrow(true, false, false),
        ),
        (
            I::SqshrunVectorImmediate,
            I::SqshrunScalar,
            narrow(false, false, true),
        ),
        (
            I::SqrshrunVectorImmediate,
            I::SqrshrunScalar,
            narrow(true, false, true),
        ),
        (
            I::UqshrnVectorImmediate,
            I::UqshrnScalar,
            narrow(false, true, true),
        ),
        (
            I::UqrshrnVectorImmediate,
            I::UqrshrnScalar,
            narrow(true, true, true),
        ),
    ]
}

/// V0 and whether any lane saturated, after the saturating shift of V1 into V0 as Arm describes it, of `elements` lanes;
/// the second narrowing (`upper`) writes the upper doubleword and keeps the lower.
fn expected_saturating(
    kind: Saturating,
    operand: u128,
    destination: u128,
    immediate: u32,
    elements: u32,
    upper: bool,
) -> (u128, bool) {
    let esize = 8 << (31 - (immediate >> 3).leading_zeros());
    let (left, right) = (immediate - esize, 2 * esize - immediate);
    let (minimum, maximum): (i128, i128) = if kind.result_unsigned {
        (0, (1 << esize) - 1)
    } else {
        (-(1 << (esize - 1)), (1 << (esize - 1)) - 1)
    };
    let (mut result, mut saturated) = (0_u128, false);
    for index in 0..elements {
        let unclamped = if kind.narrow {
            let round = if kind.rounding { 1 << (right - 1) } else { 0 };
            (value(operand, index, 2 * esize, kind.source_unsigned) + round) >> right
        } else {
            value(operand, index, esize, kind.source_unsigned) << left
        };
        let clamped = unclamped.clamp(minimum, maximum);
        saturated |= clamped != unclamped;
        result |= ((clamped as u128) & (u128::MAX >> (128 - esize))) << (index * esize);
    }
    if upper {
        result = (result << 64) | (destination & u128::from(u64::MAX));
    }
    (result, saturated)
}

/// Every saturating shift by an immediate, of every element size and shift its decode allows, of a vector of 64 and of
/// 128 bits and as a scalar of every element size, gives each lane Arm describes and sets FPSR.QC exactly where a lane
/// was clamped, on operands whose lanes are positive, negative, all ones and zero:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQSHL--immediate---Signed-saturating-shift-left--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQSHRN--SQSHRN2--Signed-saturating-shift-right-narrow--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQRSHRUN--SQRSHRUN2--Signed-saturating-rounded-shift-right-unsigned-narrow--immediate--
#[test]
fn every_saturating_shift_by_immediate_gives_each_lane_and_qc_arm_describes() {
    const QC: u64 = 1 << 27;
    let operands = [
        0x8000_0001_7FFF_FFFF_FEDC_BA98_0123_4567_u128,
        0xFFFF_FFFF_FFFF_FFFF_0000_0000_0000_0000,
        0x7F80_01FF_8001_7FFE_C3A5_5A3C_9669_F00F,
        0x0000_0001_0000_0002_0000_0003_0000_0004,
    ];
    let destination = 0x1234_5678_9ABC_DEF0_0FED_CBA9_8765_4321_u128;
    let run_saturating =
        |instruction: Instruction<Infallible>, q: u32, immediate: u32, operand: u128| {
            let word = [(RD, 0), (RN, 1), (Q, q), (IMMH_IMMB, immediate)]
                .iter()
                .fold(instruction.to_fixed_bits().value, |word, (field, value)| {
                    (word & !field.to_bits(u32::MAX)) | field.to_bits(*value)
                });
            let mut processor = ZERO_PROCESSOR;
            processor.vector_registers[0] = destination;
            processor.vector_registers[1] = operand;
            let outcome = simulate_stated(instruction, &mut processor, word);
            (
                outcome,
                processor.vector_registers[0],
                processor.floating_point_status,
            )
        };
    let (mut cases, mut saturations) = (0, 0);
    for (vector, scalar, kind) in saturating_kinds() {
        for immediate in 8..128_u32 {
            let esize = 8 << (31 - (immediate >> 3).leading_zeros());
            // A narrowing of doublewords, and a vector of one doubleword, are UNDEFINED.
            if kind.narrow && esize == 64 {
                continue;
            }
            for operand in operands {
                for q in 0..2 {
                    if !kind.narrow && esize == 64 && q == 0 {
                        continue;
                    }
                    let elements = if kind.narrow {
                        64 / esize
                    } else {
                        (64 << q) / esize
                    };
                    let (want, saturated) = expected_saturating(
                        kind,
                        operand,
                        destination,
                        immediate,
                        elements,
                        kind.narrow && q == 1,
                    );
                    let got = run_saturating(vector, q, immediate, operand);
                    let what = format!("{vector:?} Q {q} immh:immb {immediate} {operand:#x}");
                    assert_eq!(
                        got,
                        (Some(Ok(None)), want, if saturated { QC } else { 0 }),
                        "{what}"
                    );
                    saturations += usize::from(saturated);
                    cases += 1;
                }
                let (want, saturated) = expected_saturating(kind, operand, 0, immediate, 1, false);
                let got = run_saturating(scalar, 1, immediate, operand);
                let what = format!("{scalar:?} immh:immb {immediate} {operand:#x}");
                assert_eq!(
                    got,
                    (Some(Ok(None)), want, if saturated { QC } else { 0 }),
                    "{what}"
                );
                saturations += usize::from(saturated);
                cases += 1;
            }
        }
    }
    // Per left shift 120 immediates of 4 operands as a scalar, 120 as a vector of 128 bits and 56 of 64 bits; per
    // narrowing 56 of each of the three.
    assert_eq!(cases, 3 * 4 * (120 + 120 + 56) + 6 * 4 * 3 * 56);
    // Both outcomes are reached: some lanes clamp, some do not.
    assert!(
        saturations > 0 && saturations < cases,
        "{saturations} of {cases}"
    );
}

/// A saturating shift's UNDEFINED encodings end so, changing nothing, FPSR included: a vector of one doubleword shifted
/// left (immh<3> set, Q clear), and a narrowing with immh<3> set, as a vector and as a scalar.
#[test]
fn undefined_saturating_shifts_change_nothing() {
    let destination = 0x0123_4567_89AB_CDEF_0123_4567_89AB_CDEF_u128;
    for (vector, scalar, kind) in saturating_kinds() {
        let undefined: &[(Instruction<Infallible>, u32)] = if kind.narrow {
            &[(vector, 0), (vector, 1), (scalar, 1)]
        } else {
            &[(vector, 0)]
        };
        for (instruction, q) in undefined {
            let (outcome, got) = run(*instruction, *q, 0b100_0101, u128::MAX, destination);
            assert_eq!(
                (outcome, got),
                (Some(Err(Exception::UndefinedInstruction)), destination),
                "{instruction:?} Q {q}"
            );
        }
    }
}
