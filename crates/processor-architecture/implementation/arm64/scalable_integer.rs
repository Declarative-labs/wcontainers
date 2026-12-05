//! The SVE2 integer instructions of three registers at a 128-bit vector length: long, wide and narrowing arithmetic
//! of the bottom (even) or top (odd) half-width elements, multiplies and accumulates, as Arm's pseudocode loops over
//! the elements (for example
//! [SADDLB](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/SADDLB--Signed-add-long--bottom--)).
//!
//! SVE's saturating instructions leave FPSR.QC alone.

use crate::operand::Signedness;
use crate::scalable::{SIZE, ScalableOperand, VECTOR_BITS, ZD, ZM, ZN, read_element, read_vector};
use crate::{Exception, Processor};

vstd::prelude::verus! {

/// What one element of the result is made of its sources, as integers wide enough to hold any of them exactly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntegerOperation {
    Add,
    Subtract,
    AbsoluteDifference,
    Multiply,
    /// SQDMULL: twice the product, saturated at the result's size.
    SaturatingDoublingMultiply,
}

/// How the sources' elements are taken and the result written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntegerShape {
    /// Each element from the two sources' half-width elements, each the bottom (even) or the top (odd) one.
    Long { first_top: bool, second_top: bool },
    /// Each element from the first source's of the same size and the second's half-width bottom or top one.
    Wide { top: bool },
    /// The destination's element plus or minus the long result, saturated where `saturating`.
    LongAccumulate {
        first_top: bool,
        second_top: bool,
        subtract: bool,
        saturating: bool,
    },
    /// The high half of each result in the bottom or top half-width element; the bottom form zeroes the top ones,
    /// the top form keeps the bottom ones.
    NarrowHigh { top: bool, rounding: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntegerForm {
    Elements {
        operation: IntegerOperation,
        shape: IntegerShape,
        signedness: Signedness,
    },
    /// PMULLB and PMULLT of doublewords into one 128-bit product.
    PolynomialQuadword { top: bool },
}

} // verus!

/// The form of each modeled SVE2 integer instruction, none for every other instruction: written once, for
/// `scalable_family` to state and `to_scalable_operation` to run.
macro_rules! integer_form_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::Saddlb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Saddlt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Ssublb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Ssublt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Sabdlb => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Sabdlt => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Uaddlb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Uaddlt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Usublb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Usublt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Uabdlb => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Uabdlt => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Saddlbt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Ssublbt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Ssubltb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SmullbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SmulltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::UmullbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::UmulltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::SqdmullbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::Long {
                    first_top: false,
                    second_top: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SqdmulltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::Long {
                    first_top: true,
                    second_top: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::PmullbZZZ128 => Some(IntegerForm::PolynomialQuadword { top: false }),
            Instruction::PmulltZZZ128 => Some(IntegerForm::PolynomialQuadword { top: true }),
            Instruction::Saddwb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Wide { top: false },
                signedness: Signedness::Signed,
            }),
            Instruction::Saddwt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Wide { top: true },
                signedness: Signedness::Signed,
            }),
            Instruction::Ssubwb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Wide { top: false },
                signedness: Signedness::Signed,
            }),
            Instruction::Ssubwt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Wide { top: true },
                signedness: Signedness::Signed,
            }),
            Instruction::Uaddwb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Wide { top: false },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Uaddwt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::Wide { top: true },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Usubwb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Wide { top: false },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Usubwt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::Wide { top: true },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Sabalb => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Sabalt => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Uabalb => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Uabalt => Some(IntegerForm::Elements {
                operation: IntegerOperation::AbsoluteDifference,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::SmlalbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SmlaltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SmlslbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: true,
                    saturating: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SmlsltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: true,
                    saturating: false,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::UmlalbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::UmlaltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: false,
                    saturating: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::UmlslbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: true,
                    saturating: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::UmlsltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::Multiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: true,
                    saturating: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::SqdmlalbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: false,
                    saturating: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SqdmlaltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: false,
                    saturating: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SqdmlslbZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: false,
                    subtract: true,
                    saturating: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::SqdmlsltZZZ => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: true,
                    second_top: true,
                    subtract: true,
                    saturating: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Sqdmlalbt => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: true,
                    subtract: false,
                    saturating: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Sqdmlslbt => Some(IntegerForm::Elements {
                operation: IntegerOperation::SaturatingDoublingMultiply,
                shape: IntegerShape::LongAccumulate {
                    first_top: false,
                    second_top: true,
                    subtract: true,
                    saturating: true,
                },
                signedness: Signedness::Signed,
            }),
            Instruction::Addhnb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::NarrowHigh {
                    top: false,
                    rounding: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Addhnt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::NarrowHigh {
                    top: true,
                    rounding: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Raddhnb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::NarrowHigh {
                    top: false,
                    rounding: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Raddhnt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Add,
                shape: IntegerShape::NarrowHigh {
                    top: true,
                    rounding: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Subhnb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::NarrowHigh {
                    top: false,
                    rounding: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Subhnt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::NarrowHigh {
                    top: true,
                    rounding: false,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Rsubhnb => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::NarrowHigh {
                    top: false,
                    rounding: true,
                },
                signedness: Signedness::Unsigned,
            }),
            Instruction::Rsubhnt => Some(IntegerForm::Elements {
                operation: IntegerOperation::Subtract,
                shape: IntegerShape::NarrowHigh {
                    top: true,
                    rounding: true,
                },
                signedness: Signedness::Unsigned,
            }),
            _ => None,
        }
    };
}

pub(crate) use integer_form_table;

/// The operands of a form in the order of its syntax.
pub fn list_integer_operands(form: IntegerForm) -> &'static [ScalableOperand] {
    use ScalableOperand as O;
    const fn source(number: crate::encoding::Field) -> ScalableOperand {
        ScalableOperand::VectorSource {
            number,
            registers: 1,
        }
    }
    const THREE: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        O::VectorDestination(ZD),
        source(ZN),
        source(ZM),
    ];
    const READ_DESTINATION: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        O::VectorSourceDestination(ZD),
        source(ZN),
        source(ZM),
    ];
    const BYTES: &[ScalableOperand] = &[O::VectorDestination(ZD), source(ZN), source(ZM)];
    match form {
        IntegerForm::Elements { shape, .. } => match shape {
            IntegerShape::Long { .. } | IntegerShape::Wide { .. } => THREE,
            IntegerShape::NarrowHigh { top: false, .. } => THREE,
            IntegerShape::LongAccumulate { .. } | IntegerShape::NarrowHigh { top: true, .. } => {
                READ_DESTINATION
            }
        },
        IntegerForm::PolynomialQuadword { .. } => BYTES,
    }
}

/// The bits of a form's wide elements, none where the size field is unallocated for it.
pub fn to_element_bits(form: IntegerForm, word: u32) -> Option<u32> {
    let size = SIZE.read(word);
    match form {
        IntegerForm::PolynomialQuadword { .. } => Some(u128::BITS),
        // A long or narrowing form has no byte-sized wide element.
        IntegerForm::Elements { .. } => (size != 0).then(|| u8::BITS << size),
    }
}

/// The value of the element as an integer, signed or not.
fn to_integer(value: u128, bits: u32, signedness: Signedness) -> i128 {
    match signedness {
        Signedness::Unsigned => value as i128,
        Signedness::Signed => ((value << (u128::BITS - bits)) as i128) >> (u128::BITS - bits),
    }
}

/// The value saturated to a signed integer of the bits.
fn saturate(value: i128, bits: u32) -> i128 {
    let limit = 1_i128 << (bits - 1);
    value.clamp(-limit, limit - 1)
}

fn polynomial_multiply(first: u128, second: u128, bits: u32) -> u128 {
    (0..bits)
        .filter(|bit| second >> bit & 1 != 0)
        .fold(0, |product, bit| product ^ (first << bit))
}

/// The operation's result on two integers, at `result_bits` bits.
fn compute(operation: IntegerOperation, first: i128, second: i128, result_bits: u32) -> i128 {
    match operation {
        IntegerOperation::Add => first + second,
        IntegerOperation::Subtract => first - second,
        IntegerOperation::AbsoluteDifference if crate::planted::is(2050) => first - second,
        IntegerOperation::AbsoluteDifference => (first - second).abs(),
        IntegerOperation::Multiply => first.wrapping_mul(second),
        IntegerOperation::SaturatingDoublingMultiply => saturate(2 * first * second, result_bits),
    }
}

/// Applies the form to the registers the word names.
pub fn simulate_integer_form<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    form: IntegerForm,
) -> Result<(), Exception> {
    let Some(esize) = to_element_bits(form, word) else {
        return Err(Exception::UndefinedInstruction);
    };
    let elements = VECTOR_BITS / esize;
    let destination = read_vector(processor, word, ZD, 0);
    let first = read_vector(processor, word, ZN, 0);
    let second = read_vector(processor, word, ZM, 0);
    let mask = |bits: u32| u128::MAX >> (u128::BITS - bits);
    let mut result = 0_u128;
    let mut put =
        |index: u32, bits: u32, value: u128| result |= (value & mask(bits)) << (index * bits);
    match form {
        IntegerForm::PolynomialQuadword { top } => {
            let half = u64::BITS;
            let top = u32::from(top != crate::planted::is(2047));
            result = polynomial_multiply(
                read_element(first, top, half),
                read_element(second, top, half),
                half,
            );
        }
        IntegerForm::Elements {
            operation,
            shape,
            signedness,
        } => {
            let half = esize / 2;
            let narrow = |vector: u128, index: u32, top: bool| {
                let top = top != crate::planted::is(2047);
                to_integer(
                    read_element(vector, 2 * index + u32::from(top), half),
                    half,
                    signedness,
                )
            };
            let wide = |vector: u128, index: u32| {
                to_integer(read_element(vector, index, esize), esize, signedness)
            };
            match shape {
                IntegerShape::Long {
                    first_top,
                    second_top,
                } => {
                    for index in 0..elements {
                        let value = compute(
                            operation,
                            narrow(first, index, first_top),
                            narrow(second, index, second_top),
                            esize,
                        );
                        put(index, esize, value as u128);
                    }
                }
                IntegerShape::Wide { top } => {
                    for index in 0..elements {
                        let value = compute(
                            operation,
                            wide(first, index),
                            narrow(second, index, top),
                            esize,
                        );
                        put(index, esize, value as u128);
                    }
                }
                IntegerShape::LongAccumulate {
                    first_top,
                    second_top,
                    subtract,
                    saturating,
                } => {
                    for index in 0..elements {
                        let product = compute(
                            operation,
                            narrow(first, index, first_top),
                            narrow(second, index, second_top),
                            esize,
                        );
                        let product = if subtract { -product } else { product };
                        let accumulator = read_element(destination, index, esize);
                        let value = if saturating && !crate::planted::is(2048) {
                            saturate(
                                to_integer(accumulator, esize, Signedness::Signed) + product,
                                esize,
                            ) as u128
                        } else {
                            accumulator.wrapping_add(product as u128)
                        };
                        put(index, esize, value);
                    }
                }
                IntegerShape::NarrowHigh { top, rounding } => {
                    for index in 0..elements {
                        let value =
                            compute(operation, wide(first, index), wide(second, index), esize)
                                + if rounding { 1 << (half - 1) } else { 0 };
                        let high = ((value as u128) >> half) & mask(half);
                        let kept = read_element(destination, 2 * index, half);
                        let (low, upper) = if top {
                            (kept, high)
                        } else if crate::planted::is(2051) {
                            (high, read_element(destination, 2 * index + 1, half))
                        } else {
                            (high, 0)
                        };
                        put(index, esize, low | upper << half);
                    }
                }
            }
        }
    }
    processor.vector_registers[ZD.read(word) as usize] = result;
    Ok(())
}

#[cfg(test)]
#[path = "scalable_integer_tests.rs"]
mod tests;
