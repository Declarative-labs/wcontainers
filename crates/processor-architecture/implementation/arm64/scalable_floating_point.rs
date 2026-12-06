//! The SVE floating-point instructions at a 128-bit vector length: arithmetic, compares, fused multiplies and
//! conversions, element by element as Arm's pseudocode loops (for example
//! [FADD (vectors, predicated)](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/FADD--vectors--predicated---Floating-point-add-vector--predicated--)),
//! each element computed by `floating_point::scalable_elements`.
//!
//! An inactive element of a merging form keeps the destination's, of a compare is false, and raises no flag.

use crate::encoding::Field;
use crate::floating_point::Precision;
use crate::floating_point::scalable_elements::{
    Conversion, ElementComparison, ElementOperation, compare_elements, compute_element,
    convert_element, multiply_add_element, to_constant,
};
use crate::scalable::{
    PG, SIZE, ScalableOperand, VECTOR_BITS, ZD, ZM, ZN, is_active, read_element, read_predicate,
    read_vector,
};
use crate::{Exception, Processor};

/// The destination predicate of a compare.
pub const PD: Field = Field::new(0, 4);
/// The bit that chooses one of an immediate form's two constants.
pub const IMMEDIATE_CHOICE: Field = Field::new(5, 1);

/// What the elements of a Z register an SVE instruction reads are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LaneKind {
    FloatingPoint(Precision),
    Integer { bits: u32 },
}

impl LaneKind {
    /// The bits of one value.
    pub const fn to_bits(self) -> u32 {
        match self {
            Self::FloatingPoint(precision) => precision.to_bits(),
            Self::Integer { bits } => bits,
        }
    }
}

/// The lanes of a Z register: what each holds in its low bits, and the container each lies in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lanes {
    pub kind: LaneKind,
    pub container_bits: u32,
}

/// How a source's critical values place the values of their kind in its lanes: once each over a few registers, or
/// every value in the first lane with the others following it, so that two sources of the two roles pair every value
/// of one with every value of the other in some lane.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VectorRole {
    Packed,
    Rotated,
}

vstd::prelude::verus! {

/// The shape of a modeled SVE floating-point instruction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatingPointForm {
    /// Every element of the destination from the two sources' elements.
    Unpredicated(ElementOperation),
    /// The active elements of the first source, which is the destination, from it and the second source.
    Predicated(ElementOperation),
    /// The active elements of the destination from the source's.
    Unary(ElementOperation),
    /// As `Predicated`, with one of two constants, each two to an exponent or zero where none, as the second source.
    Immediate {
        operation: ElementOperation,
        constants: (Option<i32>, Option<i32>),
    },
    /// The active elements of the destination predicate, true where the compare holds; `swapped` compares zero with
    /// the source.
    Compare {
        comparison: ElementComparison,
        with_zero: bool,
        swapped: bool,
    },
    /// FMLA and its forms, the addend the destination, or FMAD and its, the addend the register at bits 20 to 16.
    MultiplyAdd {
        negate_product: bool,
        negate_addend: bool,
        addend_is_destination: bool,
    },
    Convert(Conversion),
}

} // verus!

/// The form of each modeled SVE floating-point instruction, none for every other instruction: written once, for
/// `scalable_family` to state and `to_scalable_operation` to run.
macro_rules! floating_point_form_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::FaddZZZ => Some(FloatingPointForm::Unpredicated(
                ElementOperation::Scalar(FloatingPointOperation::Add),
            )),
            Instruction::FsubZZZ => Some(FloatingPointForm::Unpredicated(
                ElementOperation::Scalar(FloatingPointOperation::Subtract),
            )),
            Instruction::FmulZZZ => Some(FloatingPointForm::Unpredicated(
                ElementOperation::Scalar(FloatingPointOperation::Multiply),
            )),
            Instruction::FrecpsZZZ => Some(FloatingPointForm::Unpredicated(
                ElementOperation::ReciprocalStep,
            )),
            Instruction::FrsqrtsZZZ => Some(FloatingPointForm::Unpredicated(
                ElementOperation::ReciprocalSquareRootStep,
            )),
            Instruction::FaddZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scalar(
                FloatingPointOperation::Add,
            ))),
            Instruction::FsubZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scalar(
                FloatingPointOperation::Subtract,
            ))),
            Instruction::FmulZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scalar(
                FloatingPointOperation::Multiply,
            ))),
            Instruction::FsubrZPmZ => Some(FloatingPointForm::Predicated(
                ElementOperation::Reversed(FloatingPointOperation::Subtract),
            )),
            Instruction::FmaxnmZPmZ => Some(FloatingPointForm::Predicated(
                ElementOperation::Scalar(FloatingPointOperation::MaximumNumber),
            )),
            Instruction::FminnmZPmZ => Some(FloatingPointForm::Predicated(
                ElementOperation::Scalar(FloatingPointOperation::MinimumNumber),
            )),
            Instruction::FmaxZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scalar(
                FloatingPointOperation::Maximum,
            ))),
            Instruction::FminZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scalar(
                FloatingPointOperation::Minimum,
            ))),
            Instruction::FabdZPmZ => Some(FloatingPointForm::Predicated(
                ElementOperation::AbsoluteDifference,
            )),
            Instruction::FscaleZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scale)),
            Instruction::FmulxZPmZ => Some(FloatingPointForm::Predicated(
                ElementOperation::MultiplyExtended,
            )),
            Instruction::Fdivr => Some(FloatingPointForm::Predicated(ElementOperation::Reversed(
                FloatingPointOperation::Divide,
            ))),
            Instruction::FdivZPmZ => Some(FloatingPointForm::Predicated(ElementOperation::Scalar(
                FloatingPointOperation::Divide,
            ))),
            Instruction::FaddZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::Add),
                constants: (Some(-1), Some(0)),
            }),
            Instruction::FsubZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::Subtract),
                constants: (Some(-1), Some(0)),
            }),
            Instruction::FmulZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::Multiply),
                constants: (Some(-1), Some(1)),
            }),
            Instruction::FsubrZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Reversed(FloatingPointOperation::Subtract),
                constants: (Some(-1), Some(0)),
            }),
            Instruction::FmaxnmZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::MaximumNumber),
                constants: (None, Some(0)),
            }),
            Instruction::FminnmZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::MinimumNumber),
                constants: (None, Some(0)),
            }),
            Instruction::FmaxZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::Maximum),
                constants: (None, Some(0)),
            }),
            Instruction::FminZPmI => Some(FloatingPointForm::Immediate {
                operation: ElementOperation::Scalar(FloatingPointOperation::Minimum),
                constants: (None, Some(0)),
            }),
            Instruction::FrintnZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TiesToEven),
                    exact: false,
                },
            ))),
            Instruction::FrintpZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardPlusInfinity),
                    exact: false,
                },
            ))),
            Instruction::FrintmZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardMinusInfinity),
                    exact: false,
                },
            ))),
            Instruction::FrintzZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardZero),
                    exact: false,
                },
            ))),
            Instruction::FrintaZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TiesAway),
                    exact: false,
                },
            ))),
            Instruction::FrintxZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: None,
                    exact: true,
                },
            ))),
            Instruction::FrintiZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::RoundToIntegral {
                    rounding: None,
                    exact: false,
                },
            ))),
            Instruction::FsqrtZPmZ => Some(FloatingPointForm::Unary(ElementOperation::Scalar(
                FloatingPointOperation::SquareRoot,
            ))),
            Instruction::FrecpxZPmZ => Some(FloatingPointForm::Unary(
                ElementOperation::ReciprocalExponent,
            )),
            Instruction::FcmgePPzZZ => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::GreaterOrEqual,
                with_zero: false,
                swapped: false,
            }),
            Instruction::FcmgtPPzZZ => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::Greater,
                with_zero: false,
                swapped: false,
            }),
            Instruction::FcmeqPPzZZ => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::Equal,
                with_zero: false,
                swapped: false,
            }),
            Instruction::FcmnePPzZZ => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::NotEqual,
                with_zero: false,
                swapped: false,
            }),
            Instruction::Fcmuo => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::Unordered,
                with_zero: false,
                swapped: false,
            }),
            Instruction::FacgePPzZZ => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::AbsoluteGreaterOrEqual,
                with_zero: false,
                swapped: false,
            }),
            Instruction::FacgtPPzZZ => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::AbsoluteGreater,
                with_zero: false,
                swapped: false,
            }),
            Instruction::FcmgePPzZ0 => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::GreaterOrEqual,
                with_zero: true,
                swapped: false,
            }),
            Instruction::FcmgtPPzZ0 => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::Greater,
                with_zero: true,
                swapped: false,
            }),
            Instruction::FcmltPPzZ0 => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::Greater,
                with_zero: true,
                swapped: true,
            }),
            Instruction::FcmlePPzZ0 => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::GreaterOrEqual,
                with_zero: true,
                swapped: true,
            }),
            Instruction::FcmeqPPzZ0 => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::Equal,
                with_zero: true,
                swapped: false,
            }),
            Instruction::FcmnePPzZ0 => Some(FloatingPointForm::Compare {
                comparison: ElementComparison::NotEqual,
                with_zero: true,
                swapped: false,
            }),
            Instruction::FmlaZPmZZ => Some(FloatingPointForm::MultiplyAdd {
                negate_product: false,
                negate_addend: false,
                addend_is_destination: true,
            }),
            Instruction::FmlsZPmZZ => Some(FloatingPointForm::MultiplyAdd {
                negate_product: true,
                negate_addend: false,
                addend_is_destination: true,
            }),
            Instruction::Fnmla => Some(FloatingPointForm::MultiplyAdd {
                negate_product: true,
                negate_addend: true,
                addend_is_destination: true,
            }),
            Instruction::Fnmls => Some(FloatingPointForm::MultiplyAdd {
                negate_product: false,
                negate_addend: true,
                addend_is_destination: true,
            }),
            Instruction::Fmad => Some(FloatingPointForm::MultiplyAdd {
                negate_product: false,
                negate_addend: false,
                addend_is_destination: false,
            }),
            Instruction::Fmsb => Some(FloatingPointForm::MultiplyAdd {
                negate_product: true,
                negate_addend: false,
                addend_is_destination: false,
            }),
            Instruction::Fnmad => Some(FloatingPointForm::MultiplyAdd {
                negate_product: true,
                negate_addend: true,
                addend_is_destination: false,
            }),
            Instruction::Fnmsb => Some(FloatingPointForm::MultiplyAdd {
                negate_product: false,
                negate_addend: true,
                addend_is_destination: false,
            }),
            Instruction::FcvtZPmZStoH => Some(FloatingPointForm::Convert(Conversion::Precision {
                from: Precision::Single,
                to: Precision::Half,
            })),
            Instruction::FcvtZPmZHtoS => Some(FloatingPointForm::Convert(Conversion::Precision {
                from: Precision::Half,
                to: Precision::Single,
            })),
            Instruction::FcvtZPmZDtoH => Some(FloatingPointForm::Convert(Conversion::Precision {
                from: Precision::Double,
                to: Precision::Half,
            })),
            Instruction::FcvtZPmZHtoD => Some(FloatingPointForm::Convert(Conversion::Precision {
                from: Precision::Half,
                to: Precision::Double,
            })),
            Instruction::FcvtZPmZDtoS => Some(FloatingPointForm::Convert(Conversion::Precision {
                from: Precision::Double,
                to: Precision::Single,
            })),
            Instruction::FcvtZPmZStoD => Some(FloatingPointForm::Convert(Conversion::Precision {
                from: Precision::Single,
                to: Precision::Double,
            })),
            Instruction::ScvtfZPmZStoS => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 32,
                    unsigned: false,
                    to: Precision::Single,
                }))
            }
            Instruction::ScvtfZPmZStoD => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 32,
                    unsigned: false,
                    to: Precision::Double,
                }))
            }
            Instruction::ScvtfZPmZDtoS => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 64,
                    unsigned: false,
                    to: Precision::Single,
                }))
            }
            Instruction::ScvtfZPmZDtoD => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 64,
                    unsigned: false,
                    to: Precision::Double,
                }))
            }
            Instruction::ScvtfZPmZHtoH => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 16,
                    unsigned: false,
                    to: Precision::Half,
                }))
            }
            Instruction::ScvtfZPmZStoH => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 32,
                    unsigned: false,
                    to: Precision::Half,
                }))
            }
            Instruction::ScvtfZPmZDtoH => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 64,
                    unsigned: false,
                    to: Precision::Half,
                }))
            }
            Instruction::UcvtfZPmZStoS => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 32,
                    unsigned: true,
                    to: Precision::Single,
                }))
            }
            Instruction::UcvtfZPmZStoD => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 32,
                    unsigned: true,
                    to: Precision::Double,
                }))
            }
            Instruction::UcvtfZPmZDtoS => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 64,
                    unsigned: true,
                    to: Precision::Single,
                }))
            }
            Instruction::UcvtfZPmZDtoD => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 64,
                    unsigned: true,
                    to: Precision::Double,
                }))
            }
            Instruction::UcvtfZPmZHtoH => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 16,
                    unsigned: true,
                    to: Precision::Half,
                }))
            }
            Instruction::UcvtfZPmZStoH => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 32,
                    unsigned: true,
                    to: Precision::Half,
                }))
            }
            Instruction::UcvtfZPmZDtoH => {
                Some(FloatingPointForm::Convert(Conversion::FromInteger {
                    bits: 64,
                    unsigned: true,
                    to: Precision::Half,
                }))
            }
            Instruction::FcvtzsZPmZStoS => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Single,
                    bits: 32,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzsZPmZDtoS => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Double,
                    bits: 32,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzsZPmZStoD => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Single,
                    bits: 64,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzsZPmZDtoD => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Double,
                    bits: 64,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzsZPmZHtoH => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Half,
                    bits: 16,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzsZPmZHtoS => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Half,
                    bits: 32,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzsZPmZHtoD => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Half,
                    bits: 64,
                    unsigned: false,
                }))
            }
            Instruction::FcvtzuZPmZStoS => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Single,
                    bits: 32,
                    unsigned: true,
                }))
            }
            Instruction::FcvtzuZPmZDtoS => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Double,
                    bits: 32,
                    unsigned: true,
                }))
            }
            Instruction::FcvtzuZPmZStoD => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Single,
                    bits: 64,
                    unsigned: true,
                }))
            }
            Instruction::FcvtzuZPmZDtoD => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Double,
                    bits: 64,
                    unsigned: true,
                }))
            }
            Instruction::FcvtzuZPmZHtoH => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Half,
                    bits: 16,
                    unsigned: true,
                }))
            }
            Instruction::FcvtzuZPmZHtoS => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Half,
                    bits: 32,
                    unsigned: true,
                }))
            }
            Instruction::FcvtzuZPmZHtoD => {
                Some(FloatingPointForm::Convert(Conversion::ToInteger {
                    from: Precision::Half,
                    bits: 64,
                    unsigned: true,
                }))
            }
            _ => None,
        }
    };
}

pub(crate) use floating_point_form_table;

/// The source and destination lanes of a conversion: each in a container of the larger size.
pub const fn to_conversion_lanes(conversion: Conversion) -> (Lanes, Lanes) {
    let (source, destination) = match conversion {
        Conversion::Precision { from, to } => {
            (LaneKind::FloatingPoint(from), LaneKind::FloatingPoint(to))
        }
        Conversion::ToInteger { from, bits, .. } => {
            (LaneKind::FloatingPoint(from), LaneKind::Integer { bits })
        }
        Conversion::FromInteger { bits, to, .. } => {
            (LaneKind::Integer { bits }, LaneKind::FloatingPoint(to))
        }
    };
    let container_bits = if source.to_bits() > destination.to_bits() {
        source.to_bits()
    } else {
        destination.to_bits()
    };
    (
        Lanes {
            kind: source,
            container_bits,
        },
        Lanes {
            kind: destination,
            container_bits,
        },
    )
}

/// The operands of a form in the order of its syntax, the control registers last.
pub fn list_floating_point_operands(form: FloatingPointForm) -> &'static [ScalableOperand] {
    use ScalableOperand as O;
    use VectorRole::{Packed, Rotated};
    const fn source(number: Field, role: VectorRole) -> ScalableOperand {
        ScalableOperand::FloatingPointSource { number, role }
    }
    const CONTROL: ScalableOperand = O::FloatingPointControl { conversion: false };
    const UNPREDICATED: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        O::VectorDestination(ZD),
        source(ZN, Packed),
        source(ZM, Rotated),
        CONTROL,
    ];
    const PREDICATED: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        source(ZD, Packed),
        O::PredicateSource(PG),
        source(ZN, Rotated),
        CONTROL,
    ];
    // FSCALE's second source holds signed integers.
    const SCALE: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        source(ZD, Packed),
        O::PredicateSource(PG),
        O::VectorSource {
            number: ZN,
            registers: 1,
        },
        CONTROL,
    ];
    const UNARY: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        O::VectorSourceDestination(ZD),
        O::PredicateSource(PG),
        source(ZN, Packed),
        CONTROL,
    ];
    const IMMEDIATE: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        source(ZD, Packed),
        O::PredicateSource(PG),
        O::ImmediateChoice(IMMEDIATE_CHOICE),
        CONTROL,
    ];
    const COMPARE: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        O::PredicateDestination(PD),
        O::PredicateSource(PG),
        source(ZN, Packed),
        source(ZM, Rotated),
        CONTROL,
    ];
    const COMPARE_ZERO: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        O::PredicateDestination(PD),
        O::PredicateSource(PG),
        source(ZN, Packed),
        CONTROL,
    ];
    const MULTIPLY_ADD: &[ScalableOperand] = &[
        O::ElementSize(SIZE),
        source(ZD, Packed),
        O::PredicateSource(PG),
        source(ZN, Rotated),
        source(ZM, Rotated),
        CONTROL,
    ];
    const CONVERT_PRECISION: &[ScalableOperand] = &[
        O::VectorSourceDestination(ZD),
        O::PredicateSource(PG),
        O::ConvertedSource(ZN),
        O::FloatingPointControl { conversion: true },
    ];
    const CONVERT_INTEGER: &[ScalableOperand] = &[
        O::VectorSourceDestination(ZD),
        O::PredicateSource(PG),
        O::ConvertedSource(ZN),
        CONTROL,
    ];
    match form {
        FloatingPointForm::Unpredicated(_) => UNPREDICATED,
        FloatingPointForm::Predicated(ElementOperation::Scale) => SCALE,
        FloatingPointForm::Predicated(_) => PREDICATED,
        FloatingPointForm::Unary(_) => UNARY,
        FloatingPointForm::Immediate { .. } => IMMEDIATE,
        FloatingPointForm::Compare {
            with_zero: false, ..
        } => COMPARE,
        FloatingPointForm::Compare {
            with_zero: true, ..
        } => COMPARE_ZERO,
        FloatingPointForm::MultiplyAdd { .. } => MULTIPLY_ADD,
        FloatingPointForm::Convert(Conversion::Precision { .. }) => CONVERT_PRECISION,
        FloatingPointForm::Convert(_) => CONVERT_INTEGER,
    }
}

/// The precision the size field gives the elements of a form other than a conversion, whose lanes
/// `to_conversion_lanes` gives; none where it is unallocated: a byte has none.
pub fn to_element_precision(word: u32) -> Option<Precision> {
    match SIZE.read(word) {
        1 => Some(Precision::Half),
        2 => Some(Precision::Single),
        3 => Some(Precision::Double),
        _ => None,
    }
}

/// The esize of a form's elements in bits, the container's for a conversion, none where it is unallocated.
pub fn to_element_bits(form: FloatingPointForm, word: u32) -> Option<u32> {
    match form {
        FloatingPointForm::Convert(conversion) => {
            Some(to_conversion_lanes(conversion).0.container_bits)
        }
        _ => to_element_precision(word).map(Precision::to_bits),
    }
}

/// Applies the form to the registers the word names, adding the flags its active elements raise to FPSR.
pub fn simulate_floating_point_form<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    form: FloatingPointForm,
) -> Result<(), Exception> {
    if let FloatingPointForm::Convert(conversion) = form {
        simulate_conversion(processor, word, conversion);
        return Ok(());
    }
    let Some(precision) = to_element_precision(word) else {
        return Err(Exception::UndefinedInstruction);
    };
    let esize = precision.to_bits();
    let fpcr = processor.floating_point_control;
    let mut flags = 0;
    let elements = VECTOR_BITS / esize;
    let predicate = read_predicate(processor, word, PG);
    let destination = read_vector(processor, word, ZD, 0);
    let first = read_vector(processor, word, ZN, 0);
    let second = read_vector(processor, word, ZM, 0);
    let element = |vector: u128, index: u32| read_element(vector, index, esize) as u64;
    let active = |index: u32| is_active(predicate, index, esize);
    let mut result = destination;
    let mut put = |index: u32, value: u64| {
        let mask = (u128::MAX >> (u128::BITS - esize)) << (index * esize);
        result = (result & !mask) | (u128::from(value) << (index * esize));
    };
    match form {
        FloatingPointForm::Unpredicated(operation) => {
            for index in 0..elements {
                if crate::planted::is(2034) {
                    flags = 0;
                }
                let sources = [element(first, index), element(second, index)];
                put(
                    index,
                    compute_element(operation, &sources, precision, fpcr, &mut flags),
                );
            }
        }
        FloatingPointForm::Predicated(operation) => {
            for index in (0..elements).filter(|index| active(*index) || crate::planted::is(2015)) {
                let sources = [element(destination, index), element(first, index)];
                put(
                    index,
                    compute_element(operation, &sources, precision, fpcr, &mut flags),
                );
            }
        }
        FloatingPointForm::Unary(operation) => {
            for index in (0..elements).filter(|index| active(*index)) {
                let sources = [element(first, index)];
                put(
                    index,
                    compute_element(operation, &sources, precision, fpcr, &mut flags),
                );
            }
        }
        FloatingPointForm::Immediate {
            operation,
            constants,
        } => {
            let choice = IMMEDIATE_CHOICE.read(word) ^ u32::from(crate::planted::is(2031));
            let constant = match if choice == 0 {
                constants.0
            } else {
                constants.1
            } {
                Some(exponent) => to_constant(exponent, false, precision),
                None => 0,
            };
            for index in (0..elements).filter(|index| active(*index)) {
                let sources = [element(destination, index), constant];
                put(
                    index,
                    compute_element(operation, &sources, precision, fpcr, &mut flags),
                );
            }
        }
        FloatingPointForm::Compare {
            comparison,
            with_zero,
            swapped,
        } => {
            let mut held = if crate::planted::is(2033) {
                processor.predicate_registers[PD.read(word) as usize]
                    & !(0..elements)
                        .filter(|index| active(*index))
                        .fold(0_u16, |mask, index| mask | 1 << (index * esize / u8::BITS))
            } else {
                0
            };
            for index in (0..elements).filter(|index| active(*index)) {
                let other = if with_zero { 0 } else { element(second, index) };
                let (left, right) = if swapped && !crate::planted::is(2024) {
                    (other, element(first, index))
                } else {
                    (element(first, index), other)
                };
                if compare_elements(comparison, left, right, precision, fpcr, &mut flags) {
                    held |= 1 << (index * esize / u8::BITS);
                }
            }
            processor.predicate_registers[PD.read(word) as usize] = held;
            processor.floating_point_status |= flags;
            return Ok(());
        }
        FloatingPointForm::MultiplyAdd {
            negate_product,
            negate_addend,
            addend_is_destination,
        } => {
            for index in (0..elements).filter(|index| active(*index)) {
                let sources = if addend_is_destination {
                    [
                        element(first, index),
                        element(second, index),
                        element(destination, index),
                    ]
                } else if crate::planted::is(2025) {
                    [
                        element(destination, index),
                        element(second, index),
                        element(first, index),
                    ]
                } else {
                    [
                        element(destination, index),
                        element(first, index),
                        element(second, index),
                    ]
                };
                put(
                    index,
                    multiply_add_element(
                        sources,
                        negate_product,
                        negate_addend && !crate::planted::is(2026),
                        precision,
                        fpcr,
                        &mut flags,
                    ),
                );
            }
        }
        FloatingPointForm::Convert(_) => unreachable!("a conversion is simulated apart"),
    }
    processor.vector_registers[ZD.read(word) as usize] = result;
    processor.floating_point_status |= flags;
    Ok(())
}

/// Applies a conversion to the active elements of the registers the word names, adding the flags they raise to FPSR.
fn simulate_conversion<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    conversion: Conversion,
) {
    let (source, target) = to_conversion_lanes(conversion);
    let esize = source.container_bits;
    let fpcr = processor.floating_point_control;
    let mut flags = 0;
    let elements = VECTOR_BITS / esize;
    let predicate = read_predicate(processor, word, PG);
    let first = read_vector(processor, word, ZN, 0);
    let element = |vector: u128, index: u32| read_element(vector, index, esize) as u64;
    let mut result = read_vector(processor, word, ZD, 0);
    let mut put = |index: u32, value: u64| {
        let mask = (u128::MAX >> (u128::BITS - esize)) << (index * esize);
        result = (result & !mask) | (u128::from(value) << (index * esize));
    };
    let source_bits = source.kind.to_bits();
    let conversion = match conversion {
        Conversion::FromInteger { unsigned, to, .. } if crate::planted::is(2029) => {
            Conversion::FromInteger {
                bits: esize,
                unsigned,
                to,
            }
        }
        other => other,
    };
    for index in (0..elements).filter(|index| is_active(predicate, *index, esize)) {
        let value = if crate::planted::is(2029) {
            element(first, index)
        } else {
            element(first, index) & (u64::MAX >> (u64::BITS - source_bits))
        };
        let converted = convert_element(conversion, value, fpcr, &mut flags);
        // A signed integer is sign-extended to its container; any other result is zero-extended.
        let converted = match (conversion, target.kind) {
            (
                Conversion::ToInteger {
                    unsigned: false, ..
                },
                LaneKind::Integer { bits },
            ) if !crate::planted::is(2028) => {
                (((converted << (u64::BITS - bits)) as i64) >> (u64::BITS - bits)) as u64
                    & (u64::MAX >> (u64::BITS - esize))
            }
            _ => converted,
        };
        put(index, converted);
    }
    processor.vector_registers[ZD.read(word) as usize] = result;
    processor.floating_point_status |= flags;
}

#[cfg(test)]
#[path = "scalable_floating_point_tests.rs"]
mod tests;
