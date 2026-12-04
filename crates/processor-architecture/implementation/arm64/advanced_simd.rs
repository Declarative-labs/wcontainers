//! The Advanced SIMD instructions `simd.rs` does not take: each family reads its fields from the word and loops over
//! the elements as Arm's pseudocode for its encoding class does (the classes of the
//! [SIMD and floating-point instructions](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions)).

use core::convert::Infallible;

use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::lanes::{LaneComparison, LaneOperation, compute_lane};
use crate::floating_point::{
    FloatingPointOperation, Precision, Rounding, WITHIN_DOUBLEWORD, WITHIN_WORD,
};
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
use crate::operand::RegisterThirtyOne;
use crate::registers::{read_register, write_register};
use crate::{Exception, Instruction, Processor};

const Q: Field = Field::new(30, 1);
const SIZE: Field = Field::new(22, 2);
const SZ: Field = Field::new(22, 1);
/// Bit 28 sets a scalar encoding class apart from its vector one.
const SCALAR: Field = Field::new(28, 1);
const IMMH: Field = Field::new(19, 4);
const IMMH_IMMB: Field = Field::new(16, 7);
const IMM5: Field = Field::new(16, 5);
const IMM4: Field = Field::new(11, 4);
const ELEMENT_H: Field = Field::new(11, 1);
const ELEMENT_L: Field = Field::new(21, 1);
const ELEMENT_M: Field = Field::new(20, 1);
const ELEMENT_RM: Field = Field::new(16, 4);
const CMODE: Field = Field::new(12, 4);
const IMMEDIATE_OP: Field = Field::new(29, 1);
const O2: Field = Field::new(11, 1);
const ABC: Field = Field::new(16, 3);
const DEFGH: Field = Field::new(5, 5);
const FCMLA_ROTATION: Field = Field::new(11, 2);
const FCMLA_ELEMENT_ROTATION: Field = Field::new(13, 2);
const FCADD_ROTATION: Field = Field::new(12, 1);
const VECTOR_BITS: u32 = u128::BITS;
const HALF_VECTOR_BITS: u32 = u64::BITS;
/// FPSR.QC, the cumulative saturation flag.
const SATURATION: u64 = 1 << 27;
/// The bits of a byte of a dot product's group, and how many bytes one group holds.
const DOT_GROUP: u32 = 4;

verus! {

/// Whether an integer element is read as signed or unsigned.
type Unsigned = bool;

/// The bitwise selects of three registers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Select {
    /// BSL: the first source where the destination has a one.
    ByDestination,
    /// BIT: the first source where the second has a one.
    WhereSecond,
    /// BIF: the first source where the second has a zero.
    WhereNotSecond,
}

/// Three registers of one arrangement, or their scalar form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SameOperation {
    SaturatingAdd(Unsigned),
    SaturatingSubtract(Unsigned),
    /// SQSHL, UQSHL, SQRSHL and UQRSHL by the signed low byte of the second element.
    SaturatingShift {
        unsigned: Unsigned,
        rounding: bool,
    },
    AbsoluteDifferenceAccumulate(Unsigned),
    MultiplyAccumulate {
        subtract: bool,
    },
    /// SQDMULH and SQRDMULH.
    DoublingMultiplyHigh {
        rounding: bool,
    },
    /// SQRDMLAH and SQRDMLSH.
    RoundingDoublingMultiplyAccumulate {
        subtract: bool,
    },
    BitwiseSelect(Select),
}

/// Three registers whose elements differ in size: long, wide and narrow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DifferentOperation {
    AddLong(Unsigned),
    SubtractLong(Unsigned),
    AddWide(Unsigned),
    SubtractWide(Unsigned),
    AddHighNarrow {
        rounding: bool,
    },
    SubtractHighNarrow {
        rounding: bool,
    },
    AbsoluteDifferenceLong {
        unsigned: Unsigned,
        accumulate: bool,
    },
    MultiplyLong {
        unsigned: Unsigned,
        accumulate: Accumulate,
    },
    SaturatingDoublingMultiplyLong(Accumulate),
    PolynomialMultiplyLong,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accumulate {
    None,
    Add,
    Subtract,
}

/// Two registers of one arrangement, or their scalar form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MiscOperation {
    /// REV16, REV32 and REV64: the elements reversed inside containers of these bits.
    Reverse(u32),
    AddPairwiseLong {
        unsigned: Unsigned,
        accumulate: bool,
    },
    /// SUQADD (false) and USQADD (true): the source as the other signedness, added to the destination.
    SaturatingAccumulate(Unsigned),
    CountLeadingSignBits,
    CountLeadingZeros,
    CountBits,
    Not,
    ReverseBits,
    SaturatingAbsolute,
    SaturatingNegate,
    /// XTN, SQXTN, SQXTUN and UQXTN: from a signed or unsigned source, saturated to a signed or unsigned result.
    ExtractNarrow(Narrowing),
    ShiftLeftLongByElementSize,
    UnsignedReciprocalEstimate,
    UnsignedReciprocalSquareRootEstimate,
}

/// How a narrowing reads its source and saturates its result.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Narrowing {
    Truncate,
    Signed,
    SignedToUnsigned,
    Unsigned,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AcrossOperation {
    AddLong(Unsigned),
    Maximum(Unsigned),
    Minimum(Unsigned),
    Add,
}

/// A register, the second operand an element of another register.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ElementOperation {
    Multiply(Accumulate),
    MultiplyLong {
        unsigned: Unsigned,
        accumulate: Accumulate,
    },
    SaturatingDoublingMultiplyLong(Accumulate),
    DoublingMultiplyHigh {
        rounding: bool,
    },
    RoundingDoublingMultiplyAccumulate {
        subtract: bool,
    },
    /// SDOT, UDOT, SUDOT and USDOT: whether the first and the second source are unsigned.
    Dot {
        first: Unsigned,
        second: Unsigned,
    },
}

/// A shift by an immediate: esize from the highest set bit of immh.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShiftOperation {
    ShiftRight {
        unsigned: Unsigned,
        rounding: bool,
        accumulate: bool,
    },
    ShiftLeft,
    /// SQSHL (signed to signed), SQSHLU (signed to unsigned) and UQSHL (unsigned to unsigned).
    SaturatingShiftLeft {
        source: Unsigned,
        result: Unsigned,
    },
    ShiftRightNarrow {
        rounding: bool,
        narrowing: Narrowing,
    },
    ShiftLeftLong(Unsigned),
    /// SRI (false) and SLI (true): the shifted element inserted over the destination's.
    Insert {
        left: bool,
    },
    /// FCVTZS and FCVTZU to fixed point.
    ToFixed(Unsigned),
    /// SCVTF and UCVTF from fixed point.
    FromFixed(Unsigned),
}

/// How a floating-point instruction takes its lanes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatingPointShape {
    /// Two sources of one arrangement, or their scalar form.
    Same,
    /// The destination as the third source, the addend.
    Accumulating,
    /// One source.
    Misc,
    /// Neighbouring pairs of the second source above the first.
    Pairwise,
    /// The two lanes of one source, to a scalar.
    ScalarPairwise,
    /// Every lane of one source, to a scalar, as a tree of halves.
    Across,
    /// The second source one element of a register, the destination the addend where it accumulates.
    Element { accumulating: bool },
}

/// The precision a floating-point encoding names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrecisionField {
    /// sz at bit 22: single or double.
    Size,
    Half,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdvancedSimdOperation {
    Same(SameOperation),
    Different(DifferentOperation),
    Misc(MiscOperation),
    Across(AcrossOperation),
    /// ADDP (scalar): the two doublewords added.
    ScalarAddPairwise,
    Element(ElementOperation),
    Shift(ShiftOperation),
    /// TBL and TBX of one to four table registers.
    Table {
        registers: u32,
        extension: bool,
    },
    Extract,
    DuplicateElement,
    DuplicateGeneral,
    /// DUP (element) to a scalar, the alias MOV.
    DuplicateToScalar,
    /// SMOV (true) and UMOV (false).
    MoveToGeneral {
        signed: bool,
        doubleword: bool,
    },
    InsertGeneral,
    InsertElement,
    /// MOVI, MVNI, ORR, BIC and FMOV of an immediate, as op and cmode choose.
    ModifiedImmediate,
    Dot {
        first: Unsigned,
        second: Unsigned,
    },
    MatrixMultiply {
        first: Unsigned,
        second: Unsigned,
    },
    FloatingPoint {
        shape: FloatingPointShape,
        precision: PrecisionField,
        operation: LaneOperation,
    },
    /// FCVTL: to twice the precision of the lower or upper half.
    ConvertLonger,
    /// FCVTN (false) and FCVTXN (true): to half the precision, into the lower or upper half.
    ConvertNarrower {
        to_odd: bool,
    },
    /// FCMLA by a rotation.
    ComplexMultiplyAccumulate {
        element: bool,
    },
    /// FCADD by a rotation.
    ComplexAdd,
    /// BFCVTN: singles to BFloat16, into the lower or upper half.
    ConvertToBrainFloat,
    /// BFDOT: each pair of BFloat16 products added to a single.
    BrainFloatDot {
        element: bool,
    },
    /// BFMLALB and BFMLALT: the even or odd BFloat16 lanes widened, their product added to a single.
    BrainFloatMultiplyAccumulate {
        element: bool,
    },
    /// BFMMLA: a 2x4 by 4x2 BFloat16 matrix product added to a 2x2 matrix of singles.
    BrainFloatMatrixMultiply,
    /// FMLAL, FMLSL, FMLAL2 and FMLSL2: half-precision products added to singles.
    WideningMultiplyAccumulate {
        subtract: bool,
        upper: bool,
        element: bool,
    },
}

} // verus!

/// The feature some encodings of an Advanced SIMD instruction need beyond the one its list row names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionalEncoding {
    /// immh 001x, half precision: [FEAT_FP16](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-2-architecture-extension#:~:text=FEAT_FP16), as the decode of
    /// [SCVTF (vector, fixed-point)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SCVTF--vector--fixed-point---Signed-fixed-point-convert-to-floating-point--vector--) has it.
    HalfPrecisionFixedPoint,
    /// size 11, 64-bit elements: [FEAT_PMULL](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-0-architecture-extension#:~:text=FEAT_PMULL), as the decode of
    /// [PMULL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/PMULL--PMULL2--Polynomial-multiply-long-) has it.
    PolynomialMultiplyLongOfDoublewords,
}

/// The immh of a half-precision fixed-point conversion, its low bit aside.
const HALF_PRECISION_IMMH: u32 = 0b0010;
/// The size of PMULL of 64-bit elements.
const DOUBLEWORD_SIZE: u32 = 0b11;

/// The optional encodings of each instruction that has some, none for every other instruction.
pub const fn to_optional_encoding(
    instruction: Instruction<Infallible>,
) -> Option<OptionalEncoding> {
    use Instruction as I;
    Some(match instruction {
        I::ScvtfScalarImmediate
        | I::UcvtfScalarImmediate
        | I::FcvtzsScalarImmediate
        | I::FcvtzuScalarImmediate
        | I::ScvtfVectorImmediateImmediate
        | I::UcvtfVectorImmediateImmediate
        | I::FcvtzsVectorImmediateImmediate
        | I::FcvtzuVectorImmediateImmediate => OptionalEncoding::HalfPrecisionFixedPoint,
        I::PmullAsimddiffL => OptionalEncoding::PolynomialMultiplyLongOfDoublewords,
        _ => return None,
    })
}

/// Whether the word is one of the instruction's optional encodings.
pub const fn is_optional_encoding(instruction: Instruction<Infallible>, word: u32) -> bool {
    match to_optional_encoding(instruction) {
        Some(OptionalEncoding::HalfPrecisionFixedPoint) => {
            IMMH.read(word) & !1 == HALF_PRECISION_IMMH
        }
        Some(OptionalEncoding::PolynomialMultiplyLongOfDoublewords) => {
            SIZE.read(word) == DOUBLEWORD_SIZE
        }
        None => false,
    }
}

/// The operation of each modeled instruction of this module, none for every other instruction: written once, for
/// `advanced_simd_family` to state and `to_advanced_simd_operation` to run.
macro_rules! advanced_simd_table {
    ($instruction:expr) => {
        match $instruction {
            // Integer, three registers of one arrangement.
            Instruction::SqaddVector | Instruction::SqaddScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingAdd(false)),
            ),
            Instruction::UqaddVector | Instruction::UqaddScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingAdd(true)),
            ),
            Instruction::SqsubVector | Instruction::SqsubScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingSubtract(false)),
            ),
            Instruction::UqsubVector | Instruction::UqsubScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingSubtract(true)),
            ),
            Instruction::SqshlVector | Instruction::SqshlScalarRegister => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingShift {
                    unsigned: false,
                    rounding: false,
                }),
            ),
            Instruction::UqshlVector | Instruction::UqshlScalarRegister => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingShift {
                    unsigned: true,
                    rounding: false,
                }),
            ),
            Instruction::SqrshlVector | Instruction::SqrshlScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingShift {
                    unsigned: false,
                    rounding: true,
                }),
            ),
            Instruction::UqrshlVector | Instruction::UqrshlScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::SaturatingShift {
                    unsigned: true,
                    rounding: true,
                }),
            ),
            Instruction::SabaVector => Some(AdvancedSimdOperation::Same(
                SameOperation::AbsoluteDifferenceAccumulate(false),
            )),
            Instruction::UabaVector => Some(AdvancedSimdOperation::Same(
                SameOperation::AbsoluteDifferenceAccumulate(true),
            )),
            Instruction::MlaVector => Some(AdvancedSimdOperation::Same(
                SameOperation::MultiplyAccumulate { subtract: false },
            )),
            Instruction::MlsVector => Some(AdvancedSimdOperation::Same(
                SameOperation::MultiplyAccumulate { subtract: true },
            )),
            Instruction::SqdmulhVector | Instruction::SqdmulhScalar => {
                Some(AdvancedSimdOperation::Same(
                    SameOperation::DoublingMultiplyHigh { rounding: false },
                ))
            }
            Instruction::SqrdmulhVector | Instruction::SqrdmulhScalar => Some(
                AdvancedSimdOperation::Same(SameOperation::DoublingMultiplyHigh { rounding: true }),
            ),
            Instruction::SqrdmlahVector | Instruction::SqrdmlahScalar => {
                Some(AdvancedSimdOperation::Same(
                    SameOperation::RoundingDoublingMultiplyAccumulate { subtract: false },
                ))
            }
            Instruction::SqrdmlshVector | Instruction::SqrdmlshScalar => {
                Some(AdvancedSimdOperation::Same(
                    SameOperation::RoundingDoublingMultiplyAccumulate { subtract: true },
                ))
            }
            Instruction::BslVector => Some(AdvancedSimdOperation::Same(
                SameOperation::BitwiseSelect(Select::ByDestination),
            )),
            Instruction::Bit => Some(AdvancedSimdOperation::Same(SameOperation::BitwiseSelect(
                Select::WhereSecond,
            ))),
            Instruction::Bif => Some(AdvancedSimdOperation::Same(SameOperation::BitwiseSelect(
                Select::WhereNotSecond,
            ))),
            // Integer, three registers of different arrangements.
            Instruction::Saddl => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AddLong(false),
            )),
            Instruction::Uaddl => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AddLong(true),
            )),
            Instruction::Ssubl => Some(AdvancedSimdOperation::Different(
                DifferentOperation::SubtractLong(false),
            )),
            Instruction::Usubl => Some(AdvancedSimdOperation::Different(
                DifferentOperation::SubtractLong(true),
            )),
            Instruction::Saddw => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AddWide(false),
            )),
            Instruction::Uaddw => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AddWide(true),
            )),
            Instruction::Ssubw => Some(AdvancedSimdOperation::Different(
                DifferentOperation::SubtractWide(false),
            )),
            Instruction::Usubw => Some(AdvancedSimdOperation::Different(
                DifferentOperation::SubtractWide(true),
            )),
            Instruction::Addhn => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AddHighNarrow { rounding: false },
            )),
            Instruction::Raddhn => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AddHighNarrow { rounding: true },
            )),
            Instruction::Subhn => Some(AdvancedSimdOperation::Different(
                DifferentOperation::SubtractHighNarrow { rounding: false },
            )),
            Instruction::Rsubhn => Some(AdvancedSimdOperation::Different(
                DifferentOperation::SubtractHighNarrow { rounding: true },
            )),
            Instruction::Sabdl => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AbsoluteDifferenceLong {
                    unsigned: false,
                    accumulate: false,
                },
            )),
            Instruction::Uabdl => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AbsoluteDifferenceLong {
                    unsigned: true,
                    accumulate: false,
                },
            )),
            Instruction::SabalVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AbsoluteDifferenceLong {
                    unsigned: false,
                    accumulate: true,
                },
            )),
            Instruction::UabalVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::AbsoluteDifferenceLong {
                    unsigned: true,
                    accumulate: true,
                },
            )),
            Instruction::SmullVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::MultiplyLong {
                    unsigned: false,
                    accumulate: Accumulate::None,
                },
            )),
            Instruction::UmullVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::MultiplyLong {
                    unsigned: true,
                    accumulate: Accumulate::None,
                },
            )),
            Instruction::SmlalVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::MultiplyLong {
                    unsigned: false,
                    accumulate: Accumulate::Add,
                },
            )),
            Instruction::UmlalVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::MultiplyLong {
                    unsigned: true,
                    accumulate: Accumulate::Add,
                },
            )),
            Instruction::SmlslVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::MultiplyLong {
                    unsigned: false,
                    accumulate: Accumulate::Subtract,
                },
            )),
            Instruction::UmlslVector => Some(AdvancedSimdOperation::Different(
                DifferentOperation::MultiplyLong {
                    unsigned: true,
                    accumulate: Accumulate::Subtract,
                },
            )),
            Instruction::SqdmullVector | Instruction::SqdmullScalar => {
                Some(AdvancedSimdOperation::Different(
                    DifferentOperation::SaturatingDoublingMultiplyLong(Accumulate::None),
                ))
            }
            Instruction::SqdmlalVector | Instruction::SqdmlalScalar => {
                Some(AdvancedSimdOperation::Different(
                    DifferentOperation::SaturatingDoublingMultiplyLong(Accumulate::Add),
                ))
            }
            Instruction::SqdmlslVector | Instruction::SqdmlslScalar => {
                Some(AdvancedSimdOperation::Different(
                    DifferentOperation::SaturatingDoublingMultiplyLong(Accumulate::Subtract),
                ))
            }
            Instruction::PmullAsimddiffL => Some(AdvancedSimdOperation::Different(
                DifferentOperation::PolynomialMultiplyLong,
            )),
            // Integer, two registers.
            Instruction::Rev64VectorRegister => {
                Some(AdvancedSimdOperation::Misc(MiscOperation::Reverse(64)))
            }
            Instruction::Rev32Vector => {
                Some(AdvancedSimdOperation::Misc(MiscOperation::Reverse(32)))
            }
            Instruction::Rev16Vector => {
                Some(AdvancedSimdOperation::Misc(MiscOperation::Reverse(16)))
            }
            Instruction::Saddlp => Some(AdvancedSimdOperation::Misc(
                MiscOperation::AddPairwiseLong {
                    unsigned: false,
                    accumulate: false,
                },
            )),
            Instruction::Uaddlp => Some(AdvancedSimdOperation::Misc(
                MiscOperation::AddPairwiseLong {
                    unsigned: true,
                    accumulate: false,
                },
            )),
            Instruction::SadalpVector => Some(AdvancedSimdOperation::Misc(
                MiscOperation::AddPairwiseLong {
                    unsigned: false,
                    accumulate: true,
                },
            )),
            Instruction::UadalpVector => Some(AdvancedSimdOperation::Misc(
                MiscOperation::AddPairwiseLong {
                    unsigned: true,
                    accumulate: true,
                },
            )),
            Instruction::SuqaddVector | Instruction::SuqaddScalar => Some(
                AdvancedSimdOperation::Misc(MiscOperation::SaturatingAccumulate(false)),
            ),
            Instruction::UsqaddVector | Instruction::UsqaddScalar => Some(
                AdvancedSimdOperation::Misc(MiscOperation::SaturatingAccumulate(true)),
            ),
            Instruction::ClsVector => Some(AdvancedSimdOperation::Misc(
                MiscOperation::CountLeadingSignBits,
            )),
            Instruction::ClzVector => Some(AdvancedSimdOperation::Misc(
                MiscOperation::CountLeadingZeros,
            )),
            Instruction::CntVector => Some(AdvancedSimdOperation::Misc(MiscOperation::CountBits)),
            Instruction::NotVector => Some(AdvancedSimdOperation::Misc(MiscOperation::Not)),
            Instruction::RbitVector => {
                Some(AdvancedSimdOperation::Misc(MiscOperation::ReverseBits))
            }
            Instruction::SqabsVector | Instruction::SqabsScalar => Some(
                AdvancedSimdOperation::Misc(MiscOperation::SaturatingAbsolute),
            ),
            Instruction::SqnegVector | Instruction::SqnegScalar => {
                Some(AdvancedSimdOperation::Misc(MiscOperation::SaturatingNegate))
            }
            Instruction::Xtn => Some(AdvancedSimdOperation::Misc(MiscOperation::ExtractNarrow(
                Narrowing::Truncate,
            ))),
            Instruction::SqxtnVector | Instruction::SqxtnScalar => Some(
                AdvancedSimdOperation::Misc(MiscOperation::ExtractNarrow(Narrowing::Signed)),
            ),
            Instruction::SqxtunVector | Instruction::SqxtunScalar => {
                Some(AdvancedSimdOperation::Misc(MiscOperation::ExtractNarrow(
                    Narrowing::SignedToUnsigned,
                )))
            }
            Instruction::UqxtnVector | Instruction::UqxtnScalar => Some(
                AdvancedSimdOperation::Misc(MiscOperation::ExtractNarrow(Narrowing::Unsigned)),
            ),
            Instruction::ShllAsimdmiscS => Some(AdvancedSimdOperation::Misc(
                MiscOperation::ShiftLeftLongByElementSize,
            )),
            Instruction::UrecpeVector => Some(AdvancedSimdOperation::Misc(
                MiscOperation::UnsignedReciprocalEstimate,
            )),
            Instruction::UrsqrteVector => Some(AdvancedSimdOperation::Misc(
                MiscOperation::UnsignedReciprocalSquareRootEstimate,
            )),
            // Integer, across lanes and pairwise to a scalar.
            Instruction::Saddlv => Some(AdvancedSimdOperation::Across(AcrossOperation::AddLong(
                false,
            ))),
            Instruction::Uaddlv => Some(AdvancedSimdOperation::Across(AcrossOperation::AddLong(
                true,
            ))),
            Instruction::SmaxvScalarV => Some(AdvancedSimdOperation::Across(
                AcrossOperation::Maximum(false),
            )),
            Instruction::UmaxvScalarV => Some(AdvancedSimdOperation::Across(
                AcrossOperation::Maximum(true),
            )),
            Instruction::SminvScalarV => Some(AdvancedSimdOperation::Across(
                AcrossOperation::Minimum(false),
            )),
            Instruction::UminvScalarV => Some(AdvancedSimdOperation::Across(
                AcrossOperation::Minimum(true),
            )),
            Instruction::Addv => Some(AdvancedSimdOperation::Across(AcrossOperation::Add)),
            Instruction::AddpScalarP => Some(AdvancedSimdOperation::ScalarAddPairwise),
            // Integer, by element.
            Instruction::MulAsimdelemR => Some(AdvancedSimdOperation::Element(
                ElementOperation::Multiply(Accumulate::None),
            )),
            Instruction::MlaAsimdelemR => Some(AdvancedSimdOperation::Element(
                ElementOperation::Multiply(Accumulate::Add),
            )),
            Instruction::MlsAsimdelemR => Some(AdvancedSimdOperation::Element(
                ElementOperation::Multiply(Accumulate::Subtract),
            )),
            Instruction::SmullAsimdelemL => Some(AdvancedSimdOperation::Element(
                ElementOperation::MultiplyLong {
                    unsigned: false,
                    accumulate: Accumulate::None,
                },
            )),
            Instruction::UmullAsimdelemL => Some(AdvancedSimdOperation::Element(
                ElementOperation::MultiplyLong {
                    unsigned: true,
                    accumulate: Accumulate::None,
                },
            )),
            Instruction::SmlalAsimdelemL => Some(AdvancedSimdOperation::Element(
                ElementOperation::MultiplyLong {
                    unsigned: false,
                    accumulate: Accumulate::Add,
                },
            )),
            Instruction::UmlalAsimdelemL => Some(AdvancedSimdOperation::Element(
                ElementOperation::MultiplyLong {
                    unsigned: true,
                    accumulate: Accumulate::Add,
                },
            )),
            Instruction::SmlslAsimdelemL => Some(AdvancedSimdOperation::Element(
                ElementOperation::MultiplyLong {
                    unsigned: false,
                    accumulate: Accumulate::Subtract,
                },
            )),
            Instruction::UmlslAsimdelemL => Some(AdvancedSimdOperation::Element(
                ElementOperation::MultiplyLong {
                    unsigned: true,
                    accumulate: Accumulate::Subtract,
                },
            )),
            Instruction::SqdmullAsimdelemL | Instruction::SqdmullAsisdelemL => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::SaturatingDoublingMultiplyLong(Accumulate::None),
                ))
            }
            Instruction::SqdmlalAsimdelemL | Instruction::SqdmlalAsisdelemL => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::SaturatingDoublingMultiplyLong(Accumulate::Add),
                ))
            }
            Instruction::SqdmlslAsimdelemL | Instruction::SqdmlslAsisdelemL => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::SaturatingDoublingMultiplyLong(Accumulate::Subtract),
                ))
            }
            Instruction::SqdmulhAsimdelemR | Instruction::SqdmulhAsisdelemR => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::DoublingMultiplyHigh { rounding: false },
                ))
            }
            Instruction::SqrdmulhAsimdelemR | Instruction::SqrdmulhAsisdelemR => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::DoublingMultiplyHigh { rounding: true },
                ))
            }
            Instruction::SqrdmlahAsimdelemR | Instruction::SqrdmlahAsisdelemR => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::RoundingDoublingMultiplyAccumulate { subtract: false },
                ))
            }
            Instruction::SqrdmlshAsimdelemR | Instruction::SqrdmlshAsisdelemR => {
                Some(AdvancedSimdOperation::Element(
                    ElementOperation::RoundingDoublingMultiplyAccumulate { subtract: true },
                ))
            }
            Instruction::SdotVectorElement => {
                Some(AdvancedSimdOperation::Element(ElementOperation::Dot {
                    first: false,
                    second: false,
                }))
            }
            Instruction::UdotVectorElement => {
                Some(AdvancedSimdOperation::Element(ElementOperation::Dot {
                    first: true,
                    second: true,
                }))
            }
            Instruction::SudotVectorElement => {
                Some(AdvancedSimdOperation::Element(ElementOperation::Dot {
                    first: false,
                    second: true,
                }))
            }
            Instruction::UsdotVectorElement => {
                Some(AdvancedSimdOperation::Element(ElementOperation::Dot {
                    first: true,
                    second: false,
                }))
            }
            Instruction::SdotVector => Some(AdvancedSimdOperation::Dot {
                first: false,
                second: false,
            }),
            Instruction::UdotVector => Some(AdvancedSimdOperation::Dot {
                first: true,
                second: true,
            }),
            Instruction::UsdotVector => Some(AdvancedSimdOperation::Dot {
                first: true,
                second: false,
            }),
            Instruction::SmmlaVector => Some(AdvancedSimdOperation::MatrixMultiply {
                first: false,
                second: false,
            }),
            Instruction::UmmlaVector => Some(AdvancedSimdOperation::MatrixMultiply {
                first: true,
                second: true,
            }),
            Instruction::UsmmlaVector => Some(AdvancedSimdOperation::MatrixMultiply {
                first: true,
                second: false,
            }),
            // Shifts by an immediate.
            Instruction::SshrVectorImmediate | Instruction::SshrScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: false,
                    rounding: false,
                    accumulate: false,
                }))
            }
            Instruction::UshrVectorImmediate | Instruction::UshrScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: true,
                    rounding: false,
                    accumulate: false,
                }))
            }
            Instruction::SrshrVectorImmediate | Instruction::SrshrScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: false,
                    rounding: true,
                    accumulate: false,
                }))
            }
            Instruction::UrshrVectorImmediate | Instruction::UrshrScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: true,
                    rounding: true,
                    accumulate: false,
                }))
            }
            Instruction::SsraVectorImmediate | Instruction::SsraScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: false,
                    rounding: false,
                    accumulate: true,
                }))
            }
            Instruction::UsraVectorImmediate | Instruction::UsraScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: true,
                    rounding: false,
                    accumulate: true,
                }))
            }
            Instruction::SrsraVectorImmediate | Instruction::SrsraScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: false,
                    rounding: true,
                    accumulate: true,
                }))
            }
            Instruction::UrsraVectorImmediate | Instruction::UrsraScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftRight {
                    unsigned: true,
                    rounding: true,
                    accumulate: true,
                }))
            }
            Instruction::ShlVectorImmediate | Instruction::ShlScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ShiftLeft))
            }
            Instruction::SqshlVectorImmediate | Instruction::SqshlScalarImmediate => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::SaturatingShiftLeft {
                    source: false,
                    result: false,
                }),
            ),
            Instruction::SqshluVectorImmediate | Instruction::SqshluScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::SaturatingShiftLeft {
                    source: false,
                    result: true,
                }),
            ),
            Instruction::UqshlVectorImmediate | Instruction::UqshlScalarImmediate => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::SaturatingShiftLeft {
                    source: true,
                    result: true,
                }),
            ),
            Instruction::Shrn => Some(AdvancedSimdOperation::Shift(
                ShiftOperation::ShiftRightNarrow {
                    rounding: false,
                    narrowing: Narrowing::Truncate,
                },
            )),
            Instruction::Rshrn => Some(AdvancedSimdOperation::Shift(
                ShiftOperation::ShiftRightNarrow {
                    rounding: true,
                    narrowing: Narrowing::Truncate,
                },
            )),
            Instruction::SqshrnVectorImmediate | Instruction::SqshrnScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::ShiftRightNarrow {
                    rounding: false,
                    narrowing: Narrowing::Signed,
                }),
            ),
            Instruction::SqrshrnVectorImmediate | Instruction::SqrshrnScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::ShiftRightNarrow {
                    rounding: true,
                    narrowing: Narrowing::Signed,
                }),
            ),
            Instruction::SqshrunVectorImmediate | Instruction::SqshrunScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::ShiftRightNarrow {
                    rounding: false,
                    narrowing: Narrowing::SignedToUnsigned,
                }),
            ),
            Instruction::SqrshrunVectorImmediate | Instruction::SqrshrunScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::ShiftRightNarrow {
                    rounding: true,
                    narrowing: Narrowing::SignedToUnsigned,
                }),
            ),
            Instruction::UqshrnVectorImmediate | Instruction::UqshrnScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::ShiftRightNarrow {
                    rounding: false,
                    narrowing: Narrowing::Unsigned,
                }),
            ),
            Instruction::UqrshrnVectorImmediate | Instruction::UqrshrnScalar => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::ShiftRightNarrow {
                    rounding: true,
                    narrowing: Narrowing::Unsigned,
                }),
            ),
            Instruction::Sshll => Some(AdvancedSimdOperation::Shift(
                ShiftOperation::ShiftLeftLong(false),
            )),
            Instruction::Ushll => Some(AdvancedSimdOperation::Shift(
                ShiftOperation::ShiftLeftLong(true),
            )),
            Instruction::SriVectorImmediate | Instruction::SriScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::Insert {
                    left: false,
                }))
            }
            Instruction::SliVectorImmediate | Instruction::SliScalarD => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::Insert {
                    left: true,
                }))
            }
            Instruction::FcvtzsVectorImmediateImmediate | Instruction::FcvtzsScalarImmediate => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ToFixed(false)))
            }
            Instruction::FcvtzuVectorImmediateImmediate | Instruction::FcvtzuScalarImmediate => {
                Some(AdvancedSimdOperation::Shift(ShiftOperation::ToFixed(true)))
            }
            Instruction::ScvtfVectorImmediateImmediate | Instruction::ScvtfScalarImmediate => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::FromFixed(false)),
            ),
            Instruction::UcvtfVectorImmediateImmediate | Instruction::UcvtfScalarImmediate => Some(
                AdvancedSimdOperation::Shift(ShiftOperation::FromFixed(true)),
            ),
            // Permutes, copies and immediates.
            Instruction::TblVectorOne => Some(AdvancedSimdOperation::Table {
                registers: 1,
                extension: false,
            }),
            Instruction::TblVectorTwo => Some(AdvancedSimdOperation::Table {
                registers: 2,
                extension: false,
            }),
            Instruction::TblVectorThree => Some(AdvancedSimdOperation::Table {
                registers: 3,
                extension: false,
            }),
            Instruction::TblVectorFour => Some(AdvancedSimdOperation::Table {
                registers: 4,
                extension: false,
            }),
            Instruction::TbxVectorOne => Some(AdvancedSimdOperation::Table {
                registers: 1,
                extension: true,
            }),
            Instruction::TbxVectorTwo => Some(AdvancedSimdOperation::Table {
                registers: 2,
                extension: true,
            }),
            Instruction::TbxVectorThree => Some(AdvancedSimdOperation::Table {
                registers: 3,
                extension: true,
            }),
            Instruction::TbxVectorFour => Some(AdvancedSimdOperation::Table {
                registers: 4,
                extension: true,
            }),
            Instruction::ExtVector => Some(AdvancedSimdOperation::Extract),
            Instruction::DupVectorElement => Some(AdvancedSimdOperation::DuplicateElement),
            Instruction::DupVectorGeneral32 => Some(AdvancedSimdOperation::DuplicateGeneral),
            Instruction::Mov => Some(AdvancedSimdOperation::DuplicateToScalar),
            Instruction::SmovScalar32 => Some(AdvancedSimdOperation::MoveToGeneral {
                signed: true,
                doubleword: false,
            }),
            Instruction::SmovScalar64 => Some(AdvancedSimdOperation::MoveToGeneral {
                signed: true,
                doubleword: true,
            }),
            Instruction::UmovScalar32 => Some(AdvancedSimdOperation::MoveToGeneral {
                signed: false,
                doubleword: false,
            }),
            Instruction::UmovScalarVi64_64 => Some(AdvancedSimdOperation::MoveToGeneral {
                signed: false,
                doubleword: true,
            }),
            Instruction::InsVector32 => Some(AdvancedSimdOperation::InsertGeneral),
            Instruction::InsVector => Some(AdvancedSimdOperation::InsertElement),
            Instruction::MoviVectorImmediate32
            | Instruction::OrrVectorImmediate32
            | Instruction::MoviVectorImmediate16
            | Instruction::OrrVectorImmediate16
            | Instruction::MoviVectorSMsl
            | Instruction::MoviVectorNs
            | Instruction::FmovVectorImmediateNs32
            | Instruction::MvniVectorImmediate32
            | Instruction::BicVectorImmediate32
            | Instruction::MvniVectorImmediate16
            | Instruction::BicVectorImmediate16
            | Instruction::MvniVectorSMsl
            | Instruction::MoviScalar64
            | Instruction::MoviVectorDNs
            | Instruction::FmovVectorImmediateNs64
            | Instruction::FmovVectorImmediateNs16 => {
                Some(AdvancedSimdOperation::ModifiedImmediate)
            }
            // Floating point, two sources.
            Instruction::FaddVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Add),
            }),
            Instruction::FaddVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Add),
            }),
            Instruction::FsubVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Subtract),
            }),
            Instruction::FsubVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Subtract),
            }),
            Instruction::FmulVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Multiply),
            }),
            Instruction::FmulVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Multiply),
            }),
            Instruction::FdivVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Divide),
            }),
            Instruction::FdivVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Divide),
            }),
            Instruction::FmaxVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FmaxVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FminVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FminVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FmaxnmVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FmaxnmVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FminnmVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FminnmVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Same,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FmulxVectorRegister | Instruction::FmulxScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::MultiplyExtended,
                })
            }
            Instruction::FmulxVectorRegister16 | Instruction::FmulxScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::MultiplyExtended,
                })
            }
            Instruction::FabdVectorRegister | Instruction::FabdScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::AbsoluteDifference,
                })
            }
            Instruction::FabdVectorRegister16 | Instruction::FabdScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::AbsoluteDifference,
                })
            }
            Instruction::FrecpsVectorRegister | Instruction::FrecpsScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ReciprocalStep,
                })
            }
            Instruction::FrecpsVectorRegister16 | Instruction::FrecpsScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ReciprocalStep,
                })
            }
            Instruction::FrsqrtsVectorRegister | Instruction::FrsqrtsScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ReciprocalSquareRootStep,
                })
            }
            Instruction::FrsqrtsVectorRegister16 | Instruction::FrsqrtsScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ReciprocalSquareRootStep,
                })
            }
            Instruction::FcmeqVectorRegister | Instruction::FcmeqScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::Equal),
                })
            }
            Instruction::FcmeqVectorRegister16 | Instruction::FcmeqScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::Equal),
                })
            }
            Instruction::FcmgeVectorRegister | Instruction::FcmgeScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::GreaterOrEqual),
                })
            }
            Instruction::FcmgeVectorRegister16 | Instruction::FcmgeScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::GreaterOrEqual),
                })
            }
            Instruction::FcmgtVectorRegister | Instruction::FcmgtScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::Greater),
                })
            }
            Instruction::FcmgtVectorRegister16 | Instruction::FcmgtScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::Greater),
                })
            }
            Instruction::FacgeVectorRegister | Instruction::FacgeScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::AbsoluteGreaterOrEqual),
                })
            }
            Instruction::FacgeVectorRegister16 | Instruction::FacgeScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::AbsoluteGreaterOrEqual),
                })
            }
            Instruction::FacgtVectorRegister | Instruction::FacgtScalar => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::AbsoluteGreater),
                })
            }
            Instruction::FacgtVectorRegister16 | Instruction::FacgtScalar16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Same,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::AbsoluteGreater),
                })
            }
            Instruction::FmlaVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Accumulating,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                    negate_product: false,
                    negate_addend: false,
                }),
            }),
            Instruction::FmlaVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Accumulating,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                    negate_product: false,
                    negate_addend: false,
                }),
            }),
            Instruction::FmlsVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Accumulating,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                    negate_product: true,
                    negate_addend: false,
                }),
            }),
            Instruction::FmlsVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Accumulating,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                    negate_product: true,
                    negate_addend: false,
                }),
            }),
            // Floating point, pairwise and across lanes.
            Instruction::FaddpVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Add),
            }),
            Instruction::FaddpVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Add),
            }),
            Instruction::FmaxpVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FmaxpVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FminpVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FminpVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FmaxnmpVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FmaxnmpVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FminnmpVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FminnmpVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Pairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FaddpScalarRegisterP => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Add),
            }),
            Instruction::FaddpScalarRegisterP16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Add),
            }),
            Instruction::FmaxpScalarRegisterP => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FmaxpScalarRegisterP16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FminpScalarRegisterP => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FminpScalarRegisterP16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FmaxnmpScalarRegisterP => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FmaxnmpScalarRegisterP16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FminnmpScalarRegisterP => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FminnmpScalarRegisterP16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::ScalarPairwise,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FmaxvScalarRegisterV32 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FmaxvScalarRegisterV16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Maximum),
            }),
            Instruction::FminvScalarRegisterV32 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FminvScalarRegisterV16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Minimum),
            }),
            Instruction::FmaxnmvScalarRegisterV32 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FmaxnmvScalarRegisterV16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MaximumNumber),
            }),
            Instruction::FminnmvScalarRegisterV32 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            Instruction::FminnmvScalarRegisterV16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Across,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::MinimumNumber),
            }),
            // Floating point, by element.
            Instruction::FmulVectorRegisterElement | Instruction::FmulScalarRegisterElement => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element {
                        accumulating: false,
                    },
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Scalar(FloatingPointOperation::Multiply),
                })
            }
            Instruction::FmulVectorRegisterElement16 | Instruction::FmulScalarRegisterElement16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element {
                        accumulating: false,
                    },
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Scalar(FloatingPointOperation::Multiply),
                })
            }
            Instruction::FmulxVectorRegisterElement | Instruction::FmulxScalarRegisterElement => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element {
                        accumulating: false,
                    },
                    precision: PrecisionField::Size,
                    operation: LaneOperation::MultiplyExtended,
                })
            }
            Instruction::FmulxVectorRegisterElement16
            | Instruction::FmulxScalarRegisterElement16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element {
                        accumulating: false,
                    },
                    precision: PrecisionField::Half,
                    operation: LaneOperation::MultiplyExtended,
                })
            }
            Instruction::FmlaVectorRegisterElement | Instruction::FmlaScalarRegisterElement => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element { accumulating: true },
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                        negate_product: false,
                        negate_addend: false,
                    }),
                })
            }
            Instruction::FmlaVectorRegisterElement16 | Instruction::FmlaScalarRegisterElement16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element { accumulating: true },
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                        negate_product: false,
                        negate_addend: false,
                    }),
                })
            }
            Instruction::FmlsVectorRegisterElement | Instruction::FmlsScalarRegisterElement => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element { accumulating: true },
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                        negate_product: true,
                        negate_addend: false,
                    }),
                })
            }
            Instruction::FmlsVectorRegisterElement16 | Instruction::FmlsScalarRegisterElement16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Element { accumulating: true },
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                        negate_product: true,
                        negate_addend: false,
                    }),
                })
            }
            // Floating point, one source.
            Instruction::FabsVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Absolute),
            }),
            Instruction::FabsVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Absolute),
            }),
            Instruction::FnegVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::Negate),
            }),
            Instruction::FnegVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::Negate),
            }),
            Instruction::FsqrtVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::SquareRoot),
            }),
            Instruction::FsqrtVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::SquareRoot),
            }),
            Instruction::FrintnVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TiesToEven),
                    exact: false,
                }),
            }),
            Instruction::FrintnVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TiesToEven),
                    exact: false,
                }),
            }),
            Instruction::FrintpVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardPlusInfinity),
                    exact: false,
                }),
            }),
            Instruction::FrintpVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardPlusInfinity),
                    exact: false,
                }),
            }),
            Instruction::FrintmVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardMinusInfinity),
                    exact: false,
                }),
            }),
            Instruction::FrintmVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardMinusInfinity),
                    exact: false,
                }),
            }),
            Instruction::FrintzVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardZero),
                    exact: false,
                }),
            }),
            Instruction::FrintzVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TowardZero),
                    exact: false,
                }),
            }),
            Instruction::FrintaVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TiesAway),
                    exact: false,
                }),
            }),
            Instruction::FrintaVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: Some(Rounding::TiesAway),
                    exact: false,
                }),
            }),
            Instruction::FrintxVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: None,
                    exact: true,
                }),
            }),
            Instruction::FrintxVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: None,
                    exact: true,
                }),
            }),
            Instruction::FrintiVectorRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: None,
                    exact: false,
                }),
            }),
            Instruction::FrintiVectorRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegral {
                    rounding: None,
                    exact: false,
                }),
            }),
            Instruction::Frint32xVector => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegralWithin {
                    bits: WITHIN_WORD,
                    rounding: None,
                }),
            }),
            Instruction::Frint32zVector => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegralWithin {
                    bits: WITHIN_WORD,
                    rounding: Some(Rounding::TowardZero),
                }),
            }),
            Instruction::Frint64xVector => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegralWithin {
                    bits: WITHIN_DOUBLEWORD,
                    rounding: None,
                }),
            }),
            Instruction::Frint64zVector => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::Scalar(FloatingPointOperation::RoundToIntegralWithin {
                    bits: WITHIN_DOUBLEWORD,
                    rounding: Some(Rounding::TowardZero),
                }),
            }),
            Instruction::FcvtnsVectorRegister | Instruction::FcvtnsScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesToEven),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtnsVectorRegister16 | Instruction::FcvtnsScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesToEven),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtnuVectorRegister | Instruction::FcvtnuScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesToEven),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtnuVectorRegister16 | Instruction::FcvtnuScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesToEven),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtmsVectorRegister | Instruction::FcvtmsScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardMinusInfinity),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtmsVectorRegister16 | Instruction::FcvtmsScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardMinusInfinity),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtmuVectorRegister | Instruction::FcvtmuScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardMinusInfinity),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtmuVectorRegister16 | Instruction::FcvtmuScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardMinusInfinity),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtpsVectorRegister | Instruction::FcvtpsScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardPlusInfinity),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtpsVectorRegister16 | Instruction::FcvtpsScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardPlusInfinity),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtpuVectorRegister | Instruction::FcvtpuScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardPlusInfinity),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtpuVectorRegister16 | Instruction::FcvtpuScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardPlusInfinity),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtzsVectorRegister | Instruction::FcvtzsScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardZero),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtzsVectorRegister16 | Instruction::FcvtzsScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardZero),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtzuVectorRegister | Instruction::FcvtzuScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardZero),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtzuVectorRegister16 | Instruction::FcvtzuScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TowardZero),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtasVectorRegister | Instruction::FcvtasScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesAway),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtasVectorRegister16 | Instruction::FcvtasScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesAway),
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtauVectorRegister | Instruction::FcvtauScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesAway),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcvtauVectorRegister16 | Instruction::FcvtauScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ToInteger {
                        rounding: Some(Rounding::TiesAway),
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::ScvtfVectorRegister | Instruction::ScvtfScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::FromInteger {
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::ScvtfVectorRegister16 | Instruction::ScvtfScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::FromInteger {
                        unsigned: false,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::UcvtfVectorRegister | Instruction::UcvtfScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::FromInteger {
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::UcvtfVectorRegister16 | Instruction::UcvtfScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::FromInteger {
                        unsigned: true,
                        fraction_bits: 0,
                    },
                })
            }
            Instruction::FcmeqVectorRegisterZero | Instruction::FcmeqScalarRegisterZero => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::Equal),
                })
            }
            Instruction::FcmeqVectorRegisterZero16 | Instruction::FcmeqScalarRegisterZero16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::Equal),
                })
            }
            Instruction::FcmgeVectorRegisterZero | Instruction::FcmgeScalarRegisterZero => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::GreaterOrEqual),
                })
            }
            Instruction::FcmgeVectorRegisterZero16 | Instruction::FcmgeScalarRegisterZero16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::GreaterOrEqual),
                })
            }
            Instruction::FcmgtVectorRegisterZero | Instruction::FcmgtScalarRegisterZero => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::Compare(LaneComparison::Greater),
                })
            }
            Instruction::FcmgtVectorRegisterZero16 | Instruction::FcmgtScalarRegisterZero16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::Compare(LaneComparison::Greater),
                })
            }
            Instruction::FcmleVectorRegisterZero | Instruction::FcmleScalarRegisterZero => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::CompareZeroWith(LaneComparison::GreaterOrEqual),
                })
            }
            Instruction::FcmleVectorRegisterZero16 | Instruction::FcmleScalarRegisterZero16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::CompareZeroWith(LaneComparison::GreaterOrEqual),
                })
            }
            Instruction::FcmltVectorRegisterZero | Instruction::FcmltScalarRegisterZero => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::CompareZeroWith(LaneComparison::Greater),
                })
            }
            Instruction::FcmltVectorRegisterZero16 | Instruction::FcmltScalarRegisterZero16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::CompareZeroWith(LaneComparison::Greater),
                })
            }
            Instruction::FrecpeVectorRegister | Instruction::FrecpeScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ReciprocalEstimate,
                })
            }
            Instruction::FrecpeVectorRegister16 | Instruction::FrecpeScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ReciprocalEstimate,
                })
            }
            Instruction::FrsqrteVectorRegister | Instruction::FrsqrteScalarRegister => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Size,
                    operation: LaneOperation::ReciprocalSquareRootEstimate,
                })
            }
            Instruction::FrsqrteVectorRegister16 | Instruction::FrsqrteScalarRegister16 => {
                Some(AdvancedSimdOperation::FloatingPoint {
                    shape: FloatingPointShape::Misc,
                    precision: PrecisionField::Half,
                    operation: LaneOperation::ReciprocalSquareRootEstimate,
                })
            }
            Instruction::FrecpxScalarRegister => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Size,
                operation: LaneOperation::ReciprocalExponent,
            }),
            Instruction::FrecpxScalarRegister16 => Some(AdvancedSimdOperation::FloatingPoint {
                shape: FloatingPointShape::Misc,
                precision: PrecisionField::Half,
                operation: LaneOperation::ReciprocalExponent,
            }),
            Instruction::FcvtlVector => Some(AdvancedSimdOperation::ConvertLonger),
            Instruction::FcvtnVectorRegister => {
                Some(AdvancedSimdOperation::ConvertNarrower { to_odd: false })
            }
            Instruction::FcvtxnVector | Instruction::FcvtxnScalar => {
                Some(AdvancedSimdOperation::ConvertNarrower { to_odd: true })
            }
            Instruction::FcmlaAsimdsame2C => {
                Some(AdvancedSimdOperation::ComplexMultiplyAccumulate { element: false })
            }
            Instruction::FcmlaAdvsimdElt => {
                Some(AdvancedSimdOperation::ComplexMultiplyAccumulate { element: true })
            }
            Instruction::FcaddAsimdsame2C => Some(AdvancedSimdOperation::ComplexAdd),
            Instruction::BfcvtnVector => Some(AdvancedSimdOperation::ConvertToBrainFloat),
            Instruction::BfdotVector => {
                Some(AdvancedSimdOperation::BrainFloatDot { element: false })
            }
            Instruction::BfdotVectorBF16DOTlane => {
                Some(AdvancedSimdOperation::BrainFloatDot { element: true })
            }
            Instruction::BfmlalAsimdsame2F => {
                Some(AdvancedSimdOperation::BrainFloatMultiplyAccumulate { element: false })
            }
            Instruction::BfmlalAsimdelemF => {
                Some(AdvancedSimdOperation::BrainFloatMultiplyAccumulate { element: true })
            }
            Instruction::BfmmlaVector => Some(AdvancedSimdOperation::BrainFloatMatrixMultiply),
            Instruction::FmlalVector => Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                subtract: false,
                upper: false,
                element: false,
            }),
            Instruction::FmlslVector => Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                subtract: true,
                upper: false,
                element: false,
            }),
            Instruction::Fmlal2Vector => Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                subtract: false,
                upper: true,
                element: false,
            }),
            Instruction::Fmlsl2Vector => Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                subtract: true,
                upper: true,
                element: false,
            }),
            Instruction::FmlalVectorElement => {
                Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                    subtract: false,
                    upper: false,
                    element: true,
                })
            }
            Instruction::FmlslVectorElement => {
                Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                    subtract: true,
                    upper: false,
                    element: true,
                })
            }
            Instruction::Fmlal2VectorElement => {
                Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                    subtract: false,
                    upper: true,
                    element: true,
                })
            }
            Instruction::Fmlsl2VectorElement => {
                Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                    subtract: true,
                    upper: true,
                    element: true,
                })
            }
            _ => None,
        }
    };
}

verus! {

/// FMLA's and FMLS's fused product, the second negated for FMLS.
pub open spec fn fused(subtract: bool) -> LaneOperation {
    LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd { negate_product: subtract, negate_addend: false })
}

/// A floating-point instruction's operation, taking its lanes as the shape says.
pub open spec fn lanes(
    shape: FloatingPointShape,
    precision: PrecisionField,
    operation: LaneOperation,
) -> AdvancedSimdOperation {
    AdvancedSimdOperation::FloatingPoint { shape, precision, operation }
}

/// The floating-point opcodes of Advanced SIMD three same, 11<15:14> and opcode<13:11>, and of three same (FP16),
/// opcode<13:11>, by U<29> and a<23>: the shape and the operation of each lane.
pub open spec fn floating_point_same(u: nat, a: nat, opcode: nat) -> Option<(FloatingPointShape, LaneOperation)> {
    let same = FloatingPointShape::Same;
    let pairwise = FloatingPointShape::Pairwise;
    let scalar = |operation: FloatingPointOperation| LaneOperation::Scalar(operation);
    if u == 0 && a == 0 {
        // FMAXNM, FMLA, FADD, FMULX, FCMEQ, -, FMAX, FRECPS.
        if opcode == 0b000 {
            Some((same, scalar(FloatingPointOperation::MaximumNumber)))
        } else if opcode == 0b001 {
            Some((FloatingPointShape::Accumulating, fused(false)))
        } else if opcode == 0b010 {
            Some((same, scalar(FloatingPointOperation::Add)))
        } else if opcode == 0b011 {
            Some((same, LaneOperation::MultiplyExtended))
        } else if opcode == 0b100 {
            Some((same, LaneOperation::Compare(LaneComparison::Equal)))
        } else if opcode == 0b110 {
            Some((same, scalar(FloatingPointOperation::Maximum)))
        } else if opcode == 0b111 {
            Some((same, LaneOperation::ReciprocalStep))
        } else {
            None
        }
    } else if u == 0 {
        // FMINNM, FMLS, FSUB, -, -, -, FMIN, FRSQRTS.
        if opcode == 0b000 {
            Some((same, scalar(FloatingPointOperation::MinimumNumber)))
        } else if opcode == 0b001 {
            Some((FloatingPointShape::Accumulating, fused(true)))
        } else if opcode == 0b010 {
            Some((same, scalar(FloatingPointOperation::Subtract)))
        } else if opcode == 0b110 {
            Some((same, scalar(FloatingPointOperation::Minimum)))
        } else if opcode == 0b111 {
            Some((same, LaneOperation::ReciprocalSquareRootStep))
        } else {
            None
        }
    } else if a == 0 {
        // FMAXNMP, -, FADDP, FMUL, FCMGE, FACGE, FMAXP, FDIV.
        if opcode == 0b000 {
            Some((pairwise, scalar(FloatingPointOperation::MaximumNumber)))
        } else if opcode == 0b010 {
            Some((pairwise, scalar(FloatingPointOperation::Add)))
        } else if opcode == 0b011 {
            Some((same, scalar(FloatingPointOperation::Multiply)))
        } else if opcode == 0b100 {
            Some((same, LaneOperation::Compare(LaneComparison::GreaterOrEqual)))
        } else if opcode == 0b101 {
            Some((same, LaneOperation::Compare(LaneComparison::AbsoluteGreaterOrEqual)))
        } else if opcode == 0b110 {
            Some((pairwise, scalar(FloatingPointOperation::Maximum)))
        } else if opcode == 0b111 {
            Some((same, scalar(FloatingPointOperation::Divide)))
        } else {
            None
        }
    } else {
        // FMINNMP, -, FABD, -, FCMGT, FACGT, FMINP, -.
        if opcode == 0b000 {
            Some((pairwise, scalar(FloatingPointOperation::MinimumNumber)))
        } else if opcode == 0b010 {
            Some((same, LaneOperation::AbsoluteDifference))
        } else if opcode == 0b100 {
            Some((same, LaneOperation::Compare(LaneComparison::Greater)))
        } else if opcode == 0b101 {
            Some((same, LaneOperation::Compare(LaneComparison::AbsoluteGreater)))
        } else if opcode == 0b110 {
            Some((pairwise, scalar(FloatingPointOperation::Minimum)))
        } else {
            None
        }
    }
}

/// Whether a floating-point opcode of three same has a scalar form: FMULX, FCMEQ, FRECPS, FRSQRTS, FCMGE, FACGE, FABD,
/// FCMGT and FACGT.
pub open spec fn has_scalar_same(u: nat, a: nat, opcode: nat) -> bool {
    if u == 0 && a == 0 {
        opcode == 0b011 || opcode == 0b100 || opcode == 0b111
    } else if u == 0 {
        opcode == 0b111
    } else if a == 0 {
        opcode == 0b100 || opcode == 0b101
    } else {
        opcode == 0b010 || opcode == 0b100 || opcode == 0b101
    }
}

/// The floating-point opcodes of Advanced SIMD two-register miscellaneous, and of its FP16 and scalar forms, by U<29>,
/// a<23> and opcode<16:12>: the operation of each lane.
pub open spec fn floating_point_misc(u: nat, a: nat, opcode: nat) -> Option<LaneOperation> {
    let unsigned = u == 1;
    let round = |rounding: Option<Rounding>, exact: bool| LaneOperation::Scalar(
        FloatingPointOperation::RoundToIntegral { rounding, exact },
    );
    let to_integer = |rounding: Rounding| LaneOperation::ToInteger { rounding: Some(rounding), unsigned, fraction_bits: 0 };
    if a == 0 {
        // FRINTN and FRINTA, FRINTM and FRINTX, FCVTN<s|u>, FCVTM<s|u>, FCVTA<s|u>, SCVTF and UCVTF, FRINT32Z and
        // FRINT32X, FRINT64Z and FRINT64X.
        if opcode == 0b1_1000 {
            Some(if u == 0 { round(Some(Rounding::TiesToEven), false) } else { round(Some(Rounding::TiesAway), false) })
        } else if opcode == 0b1_1001 {
            Some(if u == 0 { round(Some(Rounding::TowardMinusInfinity), false) } else { round(None, true) })
        } else if opcode == 0b1_1010 {
            Some(to_integer(Rounding::TiesToEven))
        } else if opcode == 0b1_1011 {
            Some(to_integer(Rounding::TowardMinusInfinity))
        } else if opcode == 0b1_1100 {
            Some(to_integer(Rounding::TiesAway))
        } else if opcode == 0b1_1101 {
            Some(LaneOperation::FromInteger { unsigned, fraction_bits: 0 })
        } else if opcode == 0b1_1110 || opcode == 0b1_1111 {
            Some(
                LaneOperation::Scalar(
                    FloatingPointOperation::RoundToIntegralWithin {
                        bits: if opcode == 0b1_1110 { 32 } else { 64 },
                        rounding: if u == 0 { Some(Rounding::TowardZero) } else { None },
                    },
                ),
            )
        } else {
            None
        }
    // FCMGT and FCMGE with zero, FCMEQ and FCMLE with zero, FCMLT with zero, FABS and FNEG.
    } else if opcode == 0b0_1100 {
        Some(LaneOperation::Compare(if u == 0 { LaneComparison::Greater } else { LaneComparison::GreaterOrEqual }))
    } else if opcode == 0b0_1101 {
        Some(
            if u == 0 {
                LaneOperation::Compare(LaneComparison::Equal)
            } else {
                LaneOperation::CompareZeroWith(LaneComparison::GreaterOrEqual)
            },
        )
    } else if opcode == 0b0_1110 && u == 0 {
        Some(LaneOperation::CompareZeroWith(LaneComparison::Greater))
    } else if opcode == 0b0_1111 {
        Some(LaneOperation::Scalar(if u == 0 { FloatingPointOperation::Absolute } else { FloatingPointOperation::Negate }))
    // FRINTP, FRINTZ and FRINTI, FCVTP<s|u>, FCVTZ<s|u>, FRECPE and FRSQRTE, FRECPX and FSQRT.
    } else if opcode == 0b1_1000 && u == 0 {
        Some(round(Some(Rounding::TowardPlusInfinity), false))
    } else if opcode == 0b1_1001 {
        Some(if u == 0 { round(Some(Rounding::TowardZero), false) } else { round(None, false) })
    } else if opcode == 0b1_1010 {
        Some(to_integer(Rounding::TowardPlusInfinity))
    } else if opcode == 0b1_1011 {
        Some(to_integer(Rounding::TowardZero))
    } else if opcode == 0b1_1101 {
        Some(if u == 0 { LaneOperation::ReciprocalEstimate } else { LaneOperation::ReciprocalSquareRootEstimate })
    } else if opcode == 0b1_1111 {
        Some(if u == 0 { LaneOperation::ReciprocalExponent } else { LaneOperation::Scalar(FloatingPointOperation::SquareRoot) })
    } else {
        None
    }
}

/// Whether a floating-point opcode of two-register miscellaneous is allocated in this form: FRECPX only as a scalar;
/// a scalar only for the conversions with an integer, the compares with zero and the estimates; FP16 without FRINT32
/// and FRINT64.
pub open spec fn has_misc(u: nat, a: nat, opcode: nat, scalar: bool, half: bool) -> bool {
    let reciprocal_exponent = u == 0 && a == 1 && opcode == 0b1_1111;
    if scalar {
        reciprocal_exponent || (opcode >= 0b1_1010 && opcode <= 0b1_1100 && (a == 0 || opcode != 0b1_1100)) || (a == 0
            && opcode == 0b1_1101) || (a == 1 && opcode >= 0b0_1100 && opcode <= 0b0_1110) || (a == 1 && opcode
            == 0b1_1101)
    } else {
        !reciprocal_exponent && !(half && a == 0 && opcode >= 0b1_1110)
    }
}

/// The integer opcodes of Advanced SIMD three same, vector and scalar, this module models, by U<29>, size<23:22> and
/// opcode<15:11>.
pub open spec fn integer_same(u: nat, size: Option<nat>, opcode: nat, scalar: bool) -> Option<AdvancedSimdOperation> {
    let unsigned = u == 1;
    if opcode == 0b0_0001 {
        Some(AdvancedSimdOperation::Same(SameOperation::SaturatingAdd(unsigned)))
    } else if opcode == 0b0_0101 {
        Some(AdvancedSimdOperation::Same(SameOperation::SaturatingSubtract(unsigned)))
    } else if opcode == 0b0_1001 || opcode == 0b0_1011 {
        Some(AdvancedSimdOperation::Same(SameOperation::SaturatingShift { unsigned, rounding: opcode == 0b0_1011 }))
    } else if opcode == 0b1_0110 {
        Some(AdvancedSimdOperation::Same(SameOperation::DoublingMultiplyHigh { rounding: unsigned }))
    } else if scalar {
        None
    } else if opcode == 0b0_1111 {
        Some(AdvancedSimdOperation::Same(SameOperation::AbsoluteDifferenceAccumulate(unsigned)))
    } else if opcode == 0b1_0010 {
        Some(AdvancedSimdOperation::Same(SameOperation::MultiplyAccumulate { subtract: unsigned }))
    // BSL, BIT and BIF: U = 1, size 01, 10 and 11.
    } else if opcode == 0b0_0011 && u == 1 && size == Some(1nat) {
        Some(AdvancedSimdOperation::Same(SameOperation::BitwiseSelect(Select::ByDestination)))
    } else if opcode == 0b0_0011 && u == 1 && size == Some(2nat) {
        Some(AdvancedSimdOperation::Same(SameOperation::BitwiseSelect(Select::WhereSecond)))
    } else if opcode == 0b0_0011 && u == 1 && size == Some(3nat) {
        Some(AdvancedSimdOperation::Same(SameOperation::BitwiseSelect(Select::WhereNotSecond)))
    } else {
        None
    }
}

/// Advanced SIMD three different, opcode<15:12>, by U<29>; the scalar form has only SQDMLAL, SQDMLSL and SQDMULL.
pub open spec fn different(u: nat, size: Option<nat>, opcode: nat, scalar: bool) -> Option<AdvancedSimdOperation> {
    let unsigned = u == 1;
    let multiply_long = |accumulate: Accumulate| Some(
        AdvancedSimdOperation::Different(DifferentOperation::MultiplyLong { unsigned, accumulate }),
    );
    let doubling = |accumulate: Accumulate| if u == 0 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::SaturatingDoublingMultiplyLong(accumulate)))
    } else {
        None
    };
    if opcode == 0b1001 {
        doubling(Accumulate::Add)
    } else if opcode == 0b1011 {
        doubling(Accumulate::Subtract)
    } else if opcode == 0b1101 {
        doubling(Accumulate::None)
    } else if scalar {
        None
    } else if opcode == 0b0000 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::AddLong(unsigned)))
    } else if opcode == 0b0001 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::AddWide(unsigned)))
    } else if opcode == 0b0010 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::SubtractLong(unsigned)))
    } else if opcode == 0b0011 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::SubtractWide(unsigned)))
    } else if opcode == 0b0100 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::AddHighNarrow { rounding: unsigned }))
    } else if opcode == 0b0101 || opcode == 0b0111 {
        Some(
            AdvancedSimdOperation::Different(
                DifferentOperation::AbsoluteDifferenceLong { unsigned, accumulate: opcode == 0b0101 },
            ),
        )
    } else if opcode == 0b0110 {
        Some(AdvancedSimdOperation::Different(DifferentOperation::SubtractHighNarrow { rounding: unsigned }))
    } else if opcode == 0b1000 {
        multiply_long(Accumulate::Add)
    } else if opcode == 0b1010 {
        multiply_long(Accumulate::Subtract)
    } else if opcode == 0b1100 {
        multiply_long(Accumulate::None)
    // PMULL: U = 0, size 00 or 11.
    } else if opcode == 0b1110 && u == 0 && size != Some(1nat) && size != Some(2nat) {
        Some(AdvancedSimdOperation::Different(DifferentOperation::PolynomialMultiplyLong))
    } else {
        None
    }
}

/// The integer opcodes of Advanced SIMD two-register miscellaneous this module models, by U<29>, size<23:22> and
/// opcode<16:12>; the scalar form has only SUQADD, USQADD, SQABS, SQNEG and the saturating narrowings.
pub open spec fn integer_misc(u: nat, a: Option<nat>, size: Option<nat>, opcode: nat, scalar: bool) -> Option<
    AdvancedSimdOperation,
> {
    let unsigned = u == 1;
    let misc = |operation: MiscOperation| Some(AdvancedSimdOperation::Misc(operation));
    if opcode == 0b0_0011 {
        misc(MiscOperation::SaturatingAccumulate(unsigned))
    } else if opcode == 0b0_0111 {
        misc(if u == 0 { MiscOperation::SaturatingAbsolute } else { MiscOperation::SaturatingNegate })
    } else if opcode == 0b1_0010 && u == 1 {
        misc(MiscOperation::ExtractNarrow(Narrowing::SignedToUnsigned))
    } else if opcode == 0b1_0100 {
        misc(MiscOperation::ExtractNarrow(if u == 0 { Narrowing::Signed } else { Narrowing::Unsigned }))
    } else if scalar {
        None
    // REV64 and REV32 (size 0x), REV16 (U = 0, size 00).
    } else if opcode == 0b0_0000 && u == 0 {
        misc(MiscOperation::Reverse(64))
    } else if opcode == 0b0_0000 && a == Some(0nat) {
        misc(MiscOperation::Reverse(32))
    } else if opcode == 0b0_0001 && u == 0 && size == Some(0nat) {
        misc(MiscOperation::Reverse(16))
    } else if opcode == 0b0_0010 || opcode == 0b0_0110 {
        misc(MiscOperation::AddPairwiseLong { unsigned, accumulate: opcode == 0b0_0110 })
    } else if opcode == 0b0_0100 {
        misc(if u == 0 { MiscOperation::CountLeadingSignBits } else { MiscOperation::CountLeadingZeros })
    // CNT and NOT (size 00), RBIT (U = 1, size 01).
    } else if opcode == 0b0_0101 && size == Some(0nat) {
        misc(if u == 0 { MiscOperation::CountBits } else { MiscOperation::Not })
    } else if opcode == 0b0_0101 && u == 1 && size == Some(1nat) {
        misc(MiscOperation::ReverseBits)
    } else if opcode == 0b1_0010 {
        misc(MiscOperation::ExtractNarrow(Narrowing::Truncate))
    } else if opcode == 0b1_0011 && u == 1 {
        misc(MiscOperation::ShiftLeftLongByElementSize)
    // URECPE and URSQRTE: size 10.
    } else if opcode == 0b1_1100 && size == Some(2nat) {
        misc(if u == 0 { MiscOperation::UnsignedReciprocalEstimate } else { MiscOperation::UnsignedReciprocalSquareRootEstimate })
    } else {
        None
    }
}

/// The conversions of two-register miscellaneous between precisions, by U<29>, a<23>, size<23:22> and opcode<16:12>:
/// FCVTN (size 0x) and BFCVTN (size 10), FCVTXN (U = 1, size 01), FCVTL (size 0x); the scalar form has only FCVTXN.
pub open spec fn conversion_misc(u: nat, a: Option<nat>, size: Option<nat>, opcode: nat, scalar: bool) -> Option<
    AdvancedSimdOperation,
> {
    if opcode == 0b1_0110 && u == 1 && size == Some(1nat) {
        Some(AdvancedSimdOperation::ConvertNarrower { to_odd: true })
    } else if scalar {
        None
    } else if opcode == 0b1_0110 && u == 0 && a == Some(0nat) {
        Some(AdvancedSimdOperation::ConvertNarrower { to_odd: false })
    } else if opcode == 0b1_0110 && u == 0 && size == Some(2nat) {
        Some(AdvancedSimdOperation::ConvertToBrainFloat)
    } else if opcode == 0b1_0111 && u == 0 && a == Some(0nat) {
        Some(AdvancedSimdOperation::ConvertLonger)
    } else {
        None
    }
}

/// Advanced SIMD across lanes, by U<29>, a<23> and opcode<16:12>: SADDLV and UADDLV, SMAXV and UMAXV, SMINV and UMINV,
/// ADDV; FMAXNMV, FMINNMV, FMAXV and FMINV, half precision with U = 0 and single with U = 1, sz<22> = 0.
pub open spec fn across(u: nat, a: Option<nat>, sz: Option<nat>, opcode: nat) -> Option<AdvancedSimdOperation> {
    let unsigned = u == 1;
    let precision = if u == 0 { PrecisionField::Half } else { PrecisionField::Size };
    let floating = |operation: FloatingPointOperation| if sz == Some(0nat) {
        Some(lanes(FloatingPointShape::Across, precision, LaneOperation::Scalar(operation)))
    } else {
        None
    };
    if opcode == 0b0_0011 {
        Some(AdvancedSimdOperation::Across(AcrossOperation::AddLong(unsigned)))
    } else if opcode == 0b0_1010 {
        Some(AdvancedSimdOperation::Across(AcrossOperation::Maximum(unsigned)))
    } else if opcode == 0b1_1010 {
        Some(AdvancedSimdOperation::Across(AcrossOperation::Minimum(unsigned)))
    } else if opcode == 0b1_1011 && u == 0 {
        Some(AdvancedSimdOperation::Across(AcrossOperation::Add))
    } else if opcode == 0b0_1100 && a is Some {
        floating(if a == Some(0nat) { FloatingPointOperation::MaximumNumber } else { FloatingPointOperation::MinimumNumber })
    } else if opcode == 0b0_1111 && a is Some {
        floating(if a == Some(0nat) { FloatingPointOperation::Maximum } else { FloatingPointOperation::Minimum })
    } else {
        None
    }
}

/// Advanced SIMD scalar pairwise, by U<29>, a<23> and opcode<16:12>: ADDP (U = 0, size 11); FMAXNMP, FMINNMP, FADDP,
/// FMAXP and FMINP, half precision with U = 0 (sz<22> = 0), single or double with U = 1.
pub open spec fn scalar_pairwise(u: nat, a: Option<nat>, size: Option<nat>, sz: Option<nat>, opcode: nat) -> Option<
    AdvancedSimdOperation,
> {
    let floating = |operation: FloatingPointOperation| if u == 1 || sz == Some(0nat) {
        Some(
            lanes(
                FloatingPointShape::ScalarPairwise,
                if u == 0 { PrecisionField::Half } else { PrecisionField::Size },
                LaneOperation::Scalar(operation),
            ),
        )
    } else {
        None
    };
    if opcode == 0b1_1011 && u == 0 && size == Some(3nat) {
        Some(AdvancedSimdOperation::ScalarAddPairwise)
    } else if opcode == 0b0_1100 && a is Some {
        floating(if a == Some(0nat) { FloatingPointOperation::MaximumNumber } else { FloatingPointOperation::MinimumNumber })
    } else if opcode == 0b0_1101 && a == Some(0nat) {
        floating(FloatingPointOperation::Add)
    } else if opcode == 0b0_1111 && a is Some {
        floating(if a == Some(0nat) { FloatingPointOperation::Maximum } else { FloatingPointOperation::Minimum })
    } else {
        None
    }
}

/// Advanced SIMD three same extra, by U<29>, size<23:22>, Q<30> and opcode<14:11>; the scalar form has only SQRDMLAH
/// and SQRDMLSH.
pub open spec fn same_extra(u: nat, size: Option<nat>, q: Option<nat>, opcode: nat, scalar: bool) -> Option<
    AdvancedSimdOperation,
> {
    let unsigned = u == 1;
    if (opcode == 0b0000 || opcode == 0b0001) && u == 1 {
        Some(AdvancedSimdOperation::Same(SameOperation::RoundingDoublingMultiplyAccumulate { subtract: opcode == 0b0001 }))
    } else if scalar {
        None
    // SDOT and UDOT, USDOT (U = 0): size 10.
    } else if opcode == 0b0010 && size == Some(2nat) {
        Some(AdvancedSimdOperation::Dot { first: unsigned, second: unsigned })
    } else if opcode == 0b0011 && u == 0 && size == Some(2nat) {
        Some(AdvancedSimdOperation::Dot { first: true, second: false })
    // SMMLA and UMMLA, USMMLA (U = 0): size 10, Q = 1.
    } else if opcode == 0b0100 && size == Some(2nat) && q == Some(1nat) {
        Some(AdvancedSimdOperation::MatrixMultiply { first: unsigned, second: unsigned })
    } else if opcode == 0b0101 && u == 0 && size == Some(2nat) && q == Some(1nat) {
        Some(AdvancedSimdOperation::MatrixMultiply { first: true, second: false })
    // BFMMLA: U = 1, size 01, Q = 1; BFDOT: U = 1, size 01; BFMLALB and BFMLALT: U = 1, size 11.
    } else if opcode == 0b1101 && u == 1 && size == Some(1nat) && q == Some(1nat) {
        Some(AdvancedSimdOperation::BrainFloatMatrixMultiply)
    } else if opcode == 0b1111 && u == 1 && size == Some(1nat) {
        Some(AdvancedSimdOperation::BrainFloatDot { element: false })
    } else if opcode == 0b1111 && u == 1 && size == Some(3nat) {
        Some(AdvancedSimdOperation::BrainFloatMultiplyAccumulate { element: false })
    } else {
        None
    }
}

/// Advanced SIMD shift by immediate, by U<29>, immh<22:19> and opcode<15:11>; the scalar form has the shifts of
/// doublewords (immh<3> = 1), the saturating shifts and narrowings, and the fixed-point conversions.
pub open spec fn shift(u: nat, doubleword: bool, opcode: nat, scalar: bool) -> Option<AdvancedSimdOperation> {
    let unsigned = u == 1;
    let shifts = |operation: ShiftOperation| Some(AdvancedSimdOperation::Shift(operation));
    let narrow = |rounding: bool, narrowing: Narrowing| shifts(ShiftOperation::ShiftRightNarrow { rounding, narrowing });
    // Every shift a scalar has of a doubleword only.
    if scalar && !doubleword && opcode <= 0b0_1010 {
        None
    // SSHR and USHR, SSRA and USRA, SRSHR and URSHR, SRSRA and URSRA.
    } else if opcode == 0b0_0000 || opcode == 0b0_0010 || opcode == 0b0_0100 || opcode == 0b0_0110 {
        shifts(ShiftOperation::ShiftRight {
            unsigned,
            rounding: opcode == 0b0_0100 || opcode == 0b0_0110,
            accumulate: opcode == 0b0_0010 || opcode == 0b0_0110,
        })
    } else if opcode == 0b0_1000 && u == 1 {
        shifts(ShiftOperation::Insert { left: false })
    } else if opcode == 0b0_1010 {
        shifts(if u == 0 { ShiftOperation::ShiftLeft } else { ShiftOperation::Insert { left: true } })
    } else if opcode == 0b0_1100 && u == 1 {
        shifts(ShiftOperation::SaturatingShiftLeft { source: false, result: true })
    } else if opcode == 0b0_1110 {
        shifts(ShiftOperation::SaturatingShiftLeft { source: unsigned, result: unsigned })
    // SHRN and SQSHRUN, RSHRN and SQRSHRUN; SHRN and RSHRN have no scalar form.
    } else if (opcode == 0b1_0000 || opcode == 0b1_0001) && (u == 1 || !scalar) {
        narrow(opcode == 0b1_0001, if u == 0 { Narrowing::Truncate } else { Narrowing::SignedToUnsigned })
    // SQSHRN and UQSHRN, SQRSHRN and UQRSHRN.
    } else if opcode == 0b1_0010 || opcode == 0b1_0011 {
        narrow(opcode == 0b1_0011, if u == 0 { Narrowing::Signed } else { Narrowing::Unsigned })
    } else if opcode == 0b1_0100 && !scalar {
        shifts(ShiftOperation::ShiftLeftLong(unsigned))
    } else if opcode == 0b1_1100 {
        shifts(ShiftOperation::FromFixed(unsigned))
    } else if opcode == 0b1_1111 {
        shifts(ShiftOperation::ToFixed(unsigned))
    } else {
        None
    }
}

/// Advanced SIMD vector x indexed element and its scalar form, by U<29>, size<23:22>, its high bit a<23> and
/// opcode<15:12>.
pub open spec fn indexed(u: nat, a: Option<nat>, size: Option<nat>, opcode: nat, scalar: bool) -> Option<
    AdvancedSimdOperation,
> {
    let unsigned = u == 1;
    let element = |operation: ElementOperation| Some(AdvancedSimdOperation::Element(operation));
    // The floating-point ones: size 00 half precision (FEAT_FP16), 1x single or double; 01 is unallocated.
    let floating = |accumulating: bool, operation: LaneOperation| if size == Some(0nat) {
        Some(lanes(FloatingPointShape::Element { accumulating }, PrecisionField::Half, operation))
    } else if a == Some(1nat) {
        Some(lanes(FloatingPointShape::Element { accumulating }, PrecisionField::Size, operation))
    } else {
        None
    };
    let widening = |subtract: bool, upper: bool| if size == Some(2nat) && !scalar {
        Some(AdvancedSimdOperation::WideningMultiplyAccumulate { subtract, upper, element: true })
    } else {
        None
    };
    if u == 0 {
        if opcode == 0b0000 {
            widening(false, false)
        } else if opcode == 0b0001 || opcode == 0b0101 {
            floating(true, fused(opcode == 0b0101))
        } else if opcode == 0b0011 {
            element(ElementOperation::SaturatingDoublingMultiplyLong(Accumulate::Add))
        } else if opcode == 0b0100 {
            widening(true, false)
        } else if opcode == 0b0111 {
            element(ElementOperation::SaturatingDoublingMultiplyLong(Accumulate::Subtract))
        } else if opcode == 0b1001 {
            floating(false, LaneOperation::Scalar(FloatingPointOperation::Multiply))
        } else if opcode == 0b1011 {
            element(ElementOperation::SaturatingDoublingMultiplyLong(Accumulate::None))
        } else if opcode == 0b1100 || opcode == 0b1101 {
            element(ElementOperation::DoublingMultiplyHigh { rounding: opcode == 0b1101 })
        } else if scalar {
            None
        } else if opcode == 0b0010 {
            element(ElementOperation::MultiplyLong { unsigned, accumulate: Accumulate::Add })
        } else if opcode == 0b0110 {
            element(ElementOperation::MultiplyLong { unsigned, accumulate: Accumulate::Subtract })
        } else if opcode == 0b1000 {
            element(ElementOperation::Multiply(Accumulate::None))
        } else if opcode == 0b1010 {
            element(ElementOperation::MultiplyLong { unsigned, accumulate: Accumulate::None })
        // SDOT: size 10.
        } else if opcode == 0b1110 && size == Some(2nat) {
            element(ElementOperation::Dot { first: false, second: false })
        // SUDOT (size 00), BFDOT (01), USDOT (10), BFMLALB and BFMLALT (11).
        } else if opcode == 0b1111 && size == Some(0nat) {
            element(ElementOperation::Dot { first: false, second: true })
        } else if opcode == 0b1111 && size == Some(1nat) {
            Some(AdvancedSimdOperation::BrainFloatDot { element: true })
        } else if opcode == 0b1111 && size == Some(2nat) {
            element(ElementOperation::Dot { first: true, second: false })
        } else if opcode == 0b1111 && size == Some(3nat) {
            Some(AdvancedSimdOperation::BrainFloatMultiplyAccumulate { element: true })
        } else {
            None
        }
    } else if opcode == 0b1001 {
        floating(false, LaneOperation::MultiplyExtended)
    } else if opcode == 0b1101 || opcode == 0b1111 {
        element(ElementOperation::RoundingDoublingMultiplyAccumulate { subtract: opcode == 0b1111 })
    } else if scalar {
        None
    } else if opcode == 0b0000 || opcode == 0b0100 {
        element(ElementOperation::Multiply(if opcode == 0b0000 { Accumulate::Add } else { Accumulate::Subtract }))
    } else if opcode == 0b0010 {
        element(ElementOperation::MultiplyLong { unsigned, accumulate: Accumulate::Add })
    } else if opcode == 0b0110 {
        element(ElementOperation::MultiplyLong { unsigned, accumulate: Accumulate::Subtract })
    } else if opcode == 0b1010 {
        element(ElementOperation::MultiplyLong { unsigned, accumulate: Accumulate::None })
    // FCMLA: 0<15>, rot<14:13>, 1<12>, size 01 or 10.
    } else if opcode == 0b1000 || opcode == 0b1100 {
        widening(opcode == 0b1100, true)
    // UDOT: size 10.
    } else if opcode == 0b1110 && size == Some(2nat) {
        element(ElementOperation::Dot { first: true, second: true })
    } else {
        None
    }
}

/// Advanced SIMD copy, by Q<30>, op<29> and imm4<14:11>: DUP (element) and DUP (general), SMOV, UMOV, INS (general);
/// INS (element) with op = 1.
pub open spec fn copy(fixed: FixedBits, q: Option<nat>, op: nat, imm4: Option<nat>) -> Option<AdvancedSimdOperation> {
    if op == 1 {
        if q == Some(1nat) { Some(AdvancedSimdOperation::InsertElement) } else { None }
    } else if imm4 == Some(0nat) {
        Some(AdvancedSimdOperation::DuplicateElement)
    } else if imm4 == Some(1nat) {
        Some(AdvancedSimdOperation::DuplicateGeneral)
    } else if imm4 == Some(0b0011nat) && q == Some(1nat) {
        Some(AdvancedSimdOperation::InsertGeneral)
    } else if imm4 == Some(0b0101nat) && q is Some {
        Some(AdvancedSimdOperation::MoveToGeneral { signed: true, doubleword: q == Some(1nat) })
    // UMOV to a doubleword moves a doubleword: imm5 x1000.
    } else if imm4 == Some(0b0111nat) && (q == Some(0nat) || (q == Some(1nat) && fixed.holds(19, 16, 0b1000))) {
        Some(AdvancedSimdOperation::MoveToGeneral { signed: false, doubleword: q == Some(1nat) })
    } else {
        None
    }
}

/// The operation Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s Advanced SIMD
/// classes, vector and scalar; none for an encoding of no operation this module models.
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_advanced_simd(fixed: FixedBits) -> Option<AdvancedSimdOperation> {
    // The encoding index's op0<28:25> = x111; op0<31:28> 0xx0 is a vector class, 01x1 a scalar one.
    let vector = fixed.holds(31, 31, 0) && fixed.holds(28, 28, 0);
    let scalar = fixed.holds(31, 30, 0b01) && fixed.holds(28, 28, 1);
    if !fixed.holds(27, 25, 0b111) || !(vector || scalar) {
        None
    } else {
        match fixed.field(29, 29) {
            Some(u) => decoded_advanced_simd_class(fixed, u, fixed.field(23, 23), fixed.field(23, 22), scalar),
            None => None,
        }
    }
}

/// The classes of `decoded_advanced_simd`, with U<29>, a<23>, size<23:22> and whether the class is scalar.
pub open spec fn decoded_advanced_simd_class(
    fixed: FixedBits,
    u: nat,
    a: Option<nat>,
    size: Option<nat>,
    scalar: bool,
) -> Option<AdvancedSimdOperation> {
    // sz<22> selects single or double precision.
    let precision = PrecisionField::Size;
    // 01110<28:24> for a vector class, 11110 for a scalar one; 01111 and 11111 are by element and by immediate.
    let register = fixed.holds(27, 24, 0b1110);
    let sz = fixed.field(22, 22);
    // Three same: 1<21>, opcode<15:11>, 1<10>.
    if register && fixed.holds(21, 21, 1) && fixed.holds(10, 10, 1) {
        match fixed.field(15, 11) {
            None => None,
            Some(opcode) => if opcode >= 0b1_1000 && a is Some {
                let a = a->0;
                // FMLAL (U = 0, opcode 11101) and FMLAL2 (U = 1, 11001) with size 00, FMLSL and FMLSL2 with 10.
                if !scalar && (size == Some(0nat) || size == Some(2nat)) && ((u == 0 && opcode == 0b1_1101) || (u == 1
                    && opcode == 0b1_1001)) {
                    Some(AdvancedSimdOperation::WideningMultiplyAccumulate {
                        subtract: size == Some(2nat),
                        upper: u == 1,
                        element: false,
                    })
                } else {
                    match floating_point_same(u, a, (opcode - 0b1_1000) as nat) {
                        Some((shape, operation)) => if !scalar {
                            Some(lanes(shape, precision, operation))
                        } else if has_scalar_same(u, a, (opcode - 0b1_1000) as nat) {
                            Some(lanes(shape, precision, operation))
                        } else {
                            None
                        },
                        None => None,
                    }
                }
            } else {
                integer_same(u, size, opcode, scalar)
            },
        }
    // Three same (FP16): 10<22:21>, 00<15:14>, opcode<13:11>, 1<10>.
    } else if register && fixed.holds(22, 21, 0b10) && fixed.holds(15, 14, 0) && fixed.holds(10, 10, 1) {
        match (fixed.field(13, 11), a) {
            (Some(opcode), Some(a)) => match floating_point_same(u, a, opcode) {
                Some((shape, operation)) => if !scalar || has_scalar_same(u, a, opcode) {
                    Some(lanes(shape, PrecisionField::Half, operation))
                } else {
                    None
                },
                None => None,
            },
            _ => None,
        }
    // Three same extra: 0<21>, 1<15>, opcode<14:11>, 1<10>. FCMLA: U = 1, 10<14:13>, rot<12:11>; FCADD: U = 1,
    // 11<14:13>, rot<12>, 0<11>; size 00 is unallocated for both.
    } else if register && fixed.holds(21, 21, 0) && fixed.holds(15, 15, 1) && fixed.holds(10, 10, 1) {
        if !scalar && u == 1 && size != Some(0nat) && fixed.holds(14, 13, 0b10) {
            Some(AdvancedSimdOperation::ComplexMultiplyAccumulate { element: false })
        } else if !scalar && u == 1 && size != Some(0nat) && fixed.holds(14, 13, 0b11) && fixed.holds(11, 11, 0) {
            Some(AdvancedSimdOperation::ComplexAdd)
        } else {
            match fixed.field(14, 11) {
                Some(opcode) => same_extra(u, size, fixed.field(30, 30), opcode, scalar),
                None => None,
            }
        }
    // Three different: 1<21>, opcode<15:12>, 00<11:10>.
    } else if register && fixed.holds(21, 21, 1) && fixed.holds(11, 10, 0) {
        match fixed.field(15, 12) {
            Some(opcode) => different(u, size, opcode, scalar),
            None => None,
        }
    // Two-register miscellaneous: 10000<21:17>, opcode<16:12>, 10<11:10>.
    } else if register && fixed.holds(21, 17, 0b1_0000) && fixed.holds(11, 10, 0b10) {
        match fixed.field(16, 12) {
            None => None,
            Some(opcode) => if opcode >= 0b1_0110 && opcode <= 0b1_0111 {
                conversion_misc(u, a, size, opcode, scalar)
            } else if (opcode >= 0b1_1000 || (opcode >= 0b0_1100 && opcode <= 0b0_1111)) && a is Some && !(opcode
                == 0b1_1100 && a == Some(1nat)) {
                let a = a->0;
                match floating_point_misc(u, a, opcode) {
                    Some(operation) => if has_misc(u, a, opcode, scalar, false) {
                        Some(lanes(FloatingPointShape::Misc, precision, operation))
                    } else {
                        None
                    },
                    None => None,
                }
            } else {
                integer_misc(u, a, size, opcode, scalar)
            },
        }
    // Two-register miscellaneous (FP16): 111100<22:17>, opcode<16:12>, 10<11:10>.
    } else if register && fixed.holds(22, 17, 0b11_1100) && fixed.holds(11, 10, 0b10) {
        match (fixed.field(16, 12), a) {
            (Some(opcode), Some(a)) => match floating_point_misc(u, a, opcode) {
                Some(operation) => if has_misc(u, a, opcode, scalar, true) && opcode >= 0b0_1100 {
                    Some(lanes(FloatingPointShape::Misc, PrecisionField::Half, operation))
                } else {
                    None
                },
                None => None,
            },
            _ => None,
        }
    // Across lanes (vector) and pairwise (scalar): 11000<21:17>, opcode<16:12>, 10<11:10>.
    } else if register && fixed.holds(21, 17, 0b1_1000) && fixed.holds(11, 10, 0b10) {
        match fixed.field(16, 12) {
            Some(opcode) => if scalar {
                scalar_pairwise(u, a, size, sz, opcode)
            } else {
                across(u, a, sz, opcode)
            },
            None => None,
        }
    // Copy: 0000<23:20> with 1<20>-free imm5<20:16>, 0<15>, imm4<14:11>, 1<10>; the scalar form is DUP (element).
    } else if register && fixed.holds(23, 21, 0) && fixed.holds(15, 15, 0) && fixed.holds(10, 10, 1) {
        if scalar {
            if u == 0 && fixed.holds(14, 11, 0) { Some(AdvancedSimdOperation::DuplicateToScalar) } else { None }
        } else {
            copy(fixed, fixed.field(30, 30), u, fixed.field(14, 11))
        }
    // Table lookup: U = 0, op2<23:22> = 00, 0<21>, 0<15>, len<14:13>, op<12>, 00<11:10>.
    } else if register && !scalar && u == 0 && fixed.holds(23, 21, 0) && fixed.holds(15, 15, 0) && fixed.holds(
        11,
        10,
        0,
    ) {
        match (fixed.field(14, 13), fixed.field(12, 12)) {
            (Some(length), Some(op)) => Some(AdvancedSimdOperation::Table { registers: (length + 1) as u32, extension: op == 1 }),
            _ => None,
        }
    // Extract: U = 1, op2<23:22> = 00, 0<21>, 0<15>, imm4<14:11>, 0<10>.
    } else if register && !scalar && u == 1 && fixed.holds(23, 21, 0) && fixed.holds(15, 15, 0) && fixed.holds(10, 10, 0) {
        Some(AdvancedSimdOperation::Extract)
    // Modified immediate: 0111100000<28:19>, cmode<15:12>, o2<11>, 1<10>: every MOVI, MVNI, ORR, BIC and FMOV.
    } else if !scalar && fixed.holds(28, 19, 0b01_1110_0000) && fixed.holds(10, 10, 1) {
        // Unallocated: op = 1 with cmode 1111 and Q = 0, and o2 = 1 other than FMOV (half precision), op = 0 with cmode 1111.
        if (fixed.holds(11, 11, 0) && (u == 0 || !fixed.holds(15, 12, 0b1111) || fixed.holds(30, 30, 1))) || (
        fixed.holds(11, 11, 1) && u == 0 && fixed.holds(15, 12, 0b1111)) {
            Some(AdvancedSimdOperation::ModifiedImmediate)
        } else {
            None
        }
    // Shift by immediate: 011110<28:23> or 111110, immh<22:19> other than 0000, opcode<15:11>, 1<10>.
    } else if fixed.holds(27, 23, 0b1_1110) && !fixed.holds(22, 19, 0) && fixed.holds(10, 10, 1) {
        match fixed.field(15, 11) {
            Some(opcode) => shift(u, fixed.holds(22, 22, 1), opcode, scalar),
            None => None,
        }
    // FCMLA (by element): U = 1, 01111<28:24>, size 01 or 10, 0<15>, rot<14:13>, 1<12>, 0<10>.
    } else if fixed.holds(27, 24, 0b1111) && fixed.holds(10, 10, 0) && !scalar && u == 1 && fixed.holds(15, 15, 0)
        && fixed.holds(12, 12, 1) && size != Some(0nat) && size != Some(3nat) {
        Some(AdvancedSimdOperation::ComplexMultiplyAccumulate { element: true })
    // Vector x indexed element and its scalar form: 01111<28:24> or 11111, opcode<15:12>, 0<10>.
    } else if fixed.holds(27, 24, 0b1111) && fixed.holds(10, 10, 0) {
        match fixed.field(15, 12) {
            Some(opcode) => indexed(u, a, size, opcode, scalar),
            None => None,
        }
    } else {
        None
    }
}

/// The operation the advanced SIMD table gives the instruction.
spec fn advanced_simd_family(instruction: Instruction<Infallible>) -> Option<AdvancedSimdOperation> {
    advanced_simd_table!(instruction)
}

/// Whether the advanced SIMD table gives the instruction the operation Arm's decode gives its fixed bits.
spec fn is_advanced_simd_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| advanced_simd_family(instruction) == decoded_advanced_simd(
        fixed,
    )
}

/// The advanced SIMD table gives every instruction the operation Arm's decode gives its fixed bits: Verus's interpreter
/// evaluates both for every listed variant with its fixed bits.
proof fn lemma_advanced_simd_table(instruction: Instruction<Infallible>)
    ensures
        advanced_simd_family(instruction) == decoded_advanced_simd(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_advanced_simd_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_advanced_simd_decoded())) by (compute_only);
    }
    assert(is_advanced_simd_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_advanced_simd(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_advanced_simd_decoded(), instruction);
    }
}

/// The operation of each modeled instruction of this module, none for every other instruction.
pub const fn to_advanced_simd_operation(instruction: Instruction<Infallible>) -> (operation: Option<
    AdvancedSimdOperation,
>)
    ensures
        operation == decoded_advanced_simd(fixed_bits(instruction)),
{
    proof {
        lemma_advanced_simd_table(instruction);
    }
    advanced_simd_table!(instruction)
}

} // verus!

impl AdvancedSimdOperation {
    /// Whether the operation reads FPCR.
    pub const fn reads_control(self) -> bool {
        match self {
            Self::FloatingPoint { operation, .. } => !matches!(
                operation,
                LaneOperation::Scalar(
                    FloatingPointOperation::Absolute | FloatingPointOperation::Negate
                )
            ),
            Self::Shift(ShiftOperation::ToFixed(_) | ShiftOperation::FromFixed(_))
            | Self::ConvertLonger
            | Self::ConvertNarrower { .. }
            | Self::ComplexMultiplyAccumulate { .. }
            | Self::ComplexAdd
            | Self::WideningMultiplyAccumulate { .. }
            | Self::ConvertToBrainFloat
            | Self::BrainFloatMultiplyAccumulate { .. } => true,
            _ => false,
        }
    }

    /// Whether the operation may set FPSR.QC, and so reads FPSR as the state it adds to.
    pub const fn saturates(self) -> bool {
        match self {
            Self::Same(operation) => matches!(
                operation,
                SameOperation::SaturatingAdd(_)
                    | SameOperation::SaturatingSubtract(_)
                    | SameOperation::SaturatingShift { .. }
                    | SameOperation::DoublingMultiplyHigh { .. }
                    | SameOperation::RoundingDoublingMultiplyAccumulate { .. }
            ),
            Self::Different(DifferentOperation::SaturatingDoublingMultiplyLong(_)) => true,
            Self::Misc(operation) => matches!(
                operation,
                MiscOperation::SaturatingAccumulate(_)
                    | MiscOperation::SaturatingAbsolute
                    | MiscOperation::SaturatingNegate
                    | MiscOperation::ExtractNarrow(
                        Narrowing::Signed | Narrowing::SignedToUnsigned | Narrowing::Unsigned
                    )
            ),
            Self::Element(operation) => matches!(
                operation,
                ElementOperation::SaturatingDoublingMultiplyLong(_)
                    | ElementOperation::DoublingMultiplyHigh { .. }
                    | ElementOperation::RoundingDoublingMultiplyAccumulate { .. }
            ),
            Self::Shift(operation) => matches!(
                operation,
                ShiftOperation::SaturatingShiftLeft { .. }
                    | ShiftOperation::ShiftRightNarrow {
                        narrowing: Narrowing::Signed
                            | Narrowing::SignedToUnsigned
                            | Narrowing::Unsigned,
                        ..
                    }
            ),
            _ => false,
        }
    }
}

/// Ones in the lowest `bits` bits, up to all 128.
const fn ones(bits: u32) -> u128 {
    if bits >= u128::BITS {
        u128::MAX
    } else {
        (1 << bits) - 1
    }
}

/// The element of `esize` bits at the index; zero for an element past the vector, so that no build wraps the shift.
pub(crate) const fn element(vector: u128, index: u32, esize: u32) -> u128 {
    match vector.checked_shr(index * esize) {
        Some(shifted) => shifted & ones(esize),
        None => 0,
    }
}

/// The vector with the element at the index replaced; unchanged for an element past the vector.
pub(crate) const fn with_element(vector: u128, index: u32, esize: u32, value: u128) -> u128 {
    match (
        ones(esize).checked_shl(index * esize),
        value.checked_shl(index * esize),
    ) {
        // The two parts hold apart bits, so they are added.
        (Some(mask), Some(shifted)) => (vector & !mask) + (shifted & mask),
        _ => vector,
    }
}

/// The element as an integer, signed or not.
const fn to_integer(value: u128, esize: u32, unsigned: Unsigned) -> i128 {
    if unsigned || esize >= u128::BITS {
        value as i128
    } else {
        ((value << (u128::BITS - esize)) as i128) >> (u128::BITS - esize)
    }
}

/// [SatQ](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-integer#impl-shared.SatQ.3): the value clamped to `bits` bits, and whether it had to be.
fn saturate(value: i128, bits: u32, unsigned: Unsigned) -> (u128, bool) {
    let (minimum, maximum) = if unsigned {
        (0, (1_i128 << bits) - 1)
    } else {
        (-(1_i128 << (bits - 1)), (1_i128 << (bits - 1)) - 1)
    };
    let clamped = value.clamp(minimum, maximum);
    (clamped as u128 & ones(bits), clamped != value)
}

/// The value shifted left by a signed amount, right where it is negative, rounding first where asked; a shift past
/// every element's width is taken as far as the result shows it.
fn shift_signed(value: i128, shift: i32, rounding: bool) -> i128 {
    if shift >= 0 {
        if value == 0 {
            return 0;
        }
        // An element of up to 64 bits shifted 64 or more saturates whatever its value, as this far beyond does.
        if shift >= u64::BITS as i32 && !crate::planted::is(3003) {
            return value.signum() << (u64::BITS + u8::BITS);
        }
        if shift >= u64::BITS as i32 {
            return value.wrapping_shl(shift as u32);
        }
        return value << shift;
    }
    let right = shift.unsigned_abs();
    if right > u64::BITS + 1 {
        // A value below two to the 64 with half of two to `right` added is below two to `right`.
        return if rounding {
            0
        } else {
            value >> (i128::BITS - 1)
        };
    }
    let rounded = if rounding {
        value + (1 << (right - 1))
    } else {
        value
    };
    rounded >> right
}

/// What the instruction leaves undefined: the elements of an encoding the pseudocode rejects.
const fn undefined() -> Result<(), Exception> {
    Err(Exception::UndefinedInstruction)
}

/// The registers an instruction names, the arrangement its Q and size give, and the flags its lanes raise.
struct Decoded {
    word: u32,
    d: usize,
    n: usize,
    m: usize,
    q: bool,
    size: u32,
    scalar: bool,
}

impl Decoded {
    fn new(word: u32) -> Self {
        Self {
            word,
            d: RD.read(word) as usize,
            n: RN.read(word) as usize,
            m: RM.read(word) as usize,
            q: Q.read(word) != 0,
            size: SIZE.read(word),
            scalar: SCALAR.read(word) != 0,
        }
    }

    const fn datasize(&self) -> u32 {
        if self.q {
            VECTOR_BITS
        } else {
            HALF_VECTOR_BITS
        }
    }

    /// The lower (Q clear) or upper half of a register, as Vpart reads it.
    const fn part(&self, vector: u128) -> u128 {
        if self.q {
            vector >> HALF_VECTOR_BITS
        } else {
            vector & ones(HALF_VECTOR_BITS)
        }
    }
}

/// Writes the low `bits` bits of the value to the register and clears the rest, as V[] does.
fn write<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    number: usize,
    value: u128,
    bits: u32,
) {
    processor.vector_registers[number] = value & ones(bits);
}

/// Writes 64 bits to the lower half of the register, clearing the upper, or to the upper, keeping the lower, as
/// Vpart[] does.
fn write_part<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    number: usize,
    value: u128,
    upper: bool,
) {
    let value = value & ones(HALF_VECTOR_BITS);
    processor.vector_registers[number] = if upper && crate::planted::is(3010) {
        value << HALF_VECTOR_BITS
    } else if upper {
        (processor.vector_registers[number] & ones(HALF_VECTOR_BITS)) | (value << HALF_VECTOR_BITS)
    } else {
        value
    };
}

/// Applies the operation to the registers the word names, setting FPSR.QC where it saturates and the cumulative
/// floating-point flags its lanes raise.
pub fn simulate_advanced_simd<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> Result<(), Exception> {
    let decoded = Decoded::new(word);
    let mut saturated = false;
    let mut flags = 0;
    let outcome = match operation {
        AdvancedSimdOperation::Same(operation) => {
            simulate_same(processor, &decoded, operation, &mut saturated)
        }
        AdvancedSimdOperation::Different(operation) => {
            simulate_different(processor, &decoded, operation, &mut saturated)
        }
        AdvancedSimdOperation::Misc(operation) => {
            simulate_misc(processor, &decoded, operation, &mut saturated)
        }
        AdvancedSimdOperation::Across(operation) => simulate_across(processor, &decoded, operation),
        AdvancedSimdOperation::ScalarAddPairwise => {
            let source = processor.vector_registers[decoded.n];
            let sum = element(source, 0, u64::BITS).wrapping_add(element(source, 1, u64::BITS));
            write(processor, decoded.d, sum, u64::BITS);
            Ok(())
        }
        AdvancedSimdOperation::Element(operation) => {
            simulate_element(processor, &decoded, operation, &mut saturated)
        }
        AdvancedSimdOperation::Shift(operation) => {
            simulate_shift(processor, &decoded, operation, &mut saturated, &mut flags)
        }
        AdvancedSimdOperation::Table {
            registers,
            extension,
        } => {
            let indices = processor.vector_registers[decoded.m];
            let mut result = if extension {
                processor.vector_registers[decoded.d]
            } else {
                0
            };
            for byte in 0..decoded.datasize() / u8::BITS {
                let index = element(indices, byte, u8::BITS) as u32;
                if index >= registers * VECTOR_BITS / u8::BITS && crate::planted::is(3022) {
                    result = with_element(result, byte, u8::BITS, 0);
                }
                if index < registers * VECTOR_BITS / u8::BITS {
                    let register_offset = if crate::planted::is(3021) {
                        0
                    } else {
                        index / (VECTOR_BITS / u8::BITS)
                    };
                    let register = (decoded.n + register_offset as usize) % 32;
                    let value = element(
                        processor.vector_registers[register],
                        index % (VECTOR_BITS / u8::BITS),
                        u8::BITS,
                    );
                    result = with_element(result, byte, u8::BITS, value);
                }
            }
            write(processor, decoded.d, result, decoded.datasize());
            Ok(())
        }
        AdvancedSimdOperation::Extract => {
            let position = IMM4.read(word);
            if !decoded.q && position >= u64::BITS / u8::BITS {
                return undefined();
            }
            let datasize = decoded.datasize();
            let low = processor.vector_registers[decoded.n] & ones(datasize);
            let high = processor.vector_registers[decoded.m] & ones(datasize);
            let position = if crate::planted::is(3023) && (position + 1) * u8::BITS < datasize {
                position + 1
            } else {
                position
            };
            let shift = position * u8::BITS;
            let result = if shift == 0 {
                low
            } else {
                (low >> shift) | (high << (datasize - shift))
            };
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        AdvancedSimdOperation::DuplicateElement
        | AdvancedSimdOperation::DuplicateToScalar
        | AdvancedSimdOperation::InsertElement => {
            let imm5 = IMM5.read(word);
            let Some((esize, index)) = to_imm5_element(imm5) else {
                return undefined();
            };
            match operation {
                AdvancedSimdOperation::InsertElement => {
                    let source_index = if crate::planted::is(3026) {
                        IMM4.read(word) % (VECTOR_BITS / esize)
                    } else {
                        IMM4.read(word) >> esize.trailing_zeros().saturating_sub(3)
                    };
                    let value = element(processor.vector_registers[decoded.n], source_index, esize);
                    let updated =
                        with_element(processor.vector_registers[decoded.d], index, esize, value);
                    write(processor, decoded.d, updated, VECTOR_BITS);
                }
                AdvancedSimdOperation::DuplicateToScalar => {
                    let value = element(processor.vector_registers[decoded.n], index, esize);
                    write(processor, decoded.d, value, esize);
                }
                _ => {
                    if esize == u64::BITS && !decoded.q {
                        return undefined();
                    }
                    let index = if crate::planted::is(3024) {
                        index.saturating_sub(1)
                    } else {
                        index
                    };
                    let value = element(processor.vector_registers[decoded.n], index, esize);
                    let result = (0..decoded.datasize() / esize)
                        .fold(0, |result, lane| with_element(result, lane, esize, value));
                    write(processor, decoded.d, result, decoded.datasize());
                }
            }
            Ok(())
        }
        AdvancedSimdOperation::DuplicateGeneral | AdvancedSimdOperation::InsertGeneral => {
            let Some((esize, index)) = to_imm5_element(IMM5.read(word)) else {
                return undefined();
            };
            let value = u128::from(read_register(
                processor,
                decoded.n as u32,
                RegisterThirtyOne::ZeroRegister,
            )) & ones(esize);
            if operation == AdvancedSimdOperation::InsertGeneral {
                let updated =
                    with_element(processor.vector_registers[decoded.d], index, esize, value);
                write(processor, decoded.d, updated, VECTOR_BITS);
            } else {
                if esize == u64::BITS && !decoded.q {
                    return undefined();
                }
                let result = (0..decoded.datasize() / esize)
                    .fold(0, |result, lane| with_element(result, lane, esize, value));
                write(processor, decoded.d, result, decoded.datasize());
            }
            Ok(())
        }
        AdvancedSimdOperation::MoveToGeneral { signed, doubleword } => {
            let Some((esize, index)) = to_imm5_element(IMM5.read(word)) else {
                return undefined();
            };
            let width = if doubleword { u64::BITS } else { u32::BITS };
            let allowed = match (signed, doubleword) {
                (true, false) => esize <= u16::BITS,
                (true, true) => esize <= u32::BITS,
                (false, false) => esize <= u32::BITS,
                (false, true) => esize == u64::BITS,
            };
            if !allowed {
                return undefined();
            }
            let value = element(processor.vector_registers[decoded.n], index, esize);
            let value = if signed && !crate::planted::is(3025) {
                to_integer(value, esize, false) as u128 & ones(width)
            } else {
                value
            };
            write_register(
                processor,
                decoded.d as u32,
                value as u64,
                RegisterThirtyOne::ZeroRegister,
            );
            Ok(())
        }
        AdvancedSimdOperation::ModifiedImmediate => {
            simulate_modified_immediate(processor, &decoded)
        }
        AdvancedSimdOperation::Dot { first, second } => {
            let (n, m) = (
                processor.vector_registers[decoded.n],
                processor.vector_registers[decoded.m],
            );
            let result = (0..decoded.datasize() / u32::BITS).fold(0, |result, lane| {
                let sum = dot(n, m, lane, lane, first, second);
                let accumulated = element(processor.vector_registers[decoded.d], lane, u32::BITS)
                    .wrapping_add(sum as u128);
                with_element(result, lane, u32::BITS, accumulated)
            });
            write(processor, decoded.d, result, decoded.datasize());
            Ok(())
        }
        AdvancedSimdOperation::MatrixMultiply { first, second } => {
            let (n, m) = (
                processor.vector_registers[decoded.n],
                processor.vector_registers[decoded.m],
            );
            let addend = processor.vector_registers[decoded.d];
            let mut result = 0;
            for row in 0..2 {
                for column in 0..2 {
                    let mut sum = to_integer(
                        element(addend, 2 * row + column, u32::BITS),
                        u32::BITS,
                        false,
                    );
                    for k in 0..8 {
                        sum += to_integer(element(n, 8 * row + k, u8::BITS), u8::BITS, first)
                            * to_integer(
                                element(m, 8 * column + k, u8::BITS),
                                u8::BITS,
                                second || crate::planted::is(3050),
                            );
                    }
                    result = with_element(result, 2 * row + column, u32::BITS, sum as u128);
                }
            }
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        AdvancedSimdOperation::FloatingPoint {
            shape,
            precision,
            operation,
        } => simulate_floating_point_lanes(
            processor, &decoded, shape, precision, operation, &mut flags,
        ),
        AdvancedSimdOperation::ConvertLonger => {
            let (from, to) = if SZ.read(word) == 0 {
                (Precision::Half, Precision::Single)
            } else {
                (Precision::Single, Precision::Double)
            };
            let source = if crate::planted::is(3039) {
                processor.vector_registers[decoded.n] >> HALF_VECTOR_BITS
            } else {
                decoded.part(processor.vector_registers[decoded.n])
            };
            let fpcr = processor.floating_point_control;
            let result = (0..VECTOR_BITS / to.to_bits()).fold(0, |result, lane| {
                let value = element(source, lane, from.to_bits()) as u64;
                let converted = compute_lane(
                    LaneOperation::ConvertTo(to),
                    &[value],
                    from,
                    fpcr,
                    &mut flags,
                );
                with_element(result, lane, to.to_bits(), u128::from(converted))
            });
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        AdvancedSimdOperation::ConvertNarrower { to_odd } => {
            let (from, to) = if SZ.read(word) == 0 {
                if to_odd {
                    return undefined();
                }
                (Precision::Single, Precision::Half)
            } else {
                (Precision::Double, Precision::Single)
            };
            let lane_operation = if to_odd {
                LaneOperation::ConvertToOdd
            } else {
                LaneOperation::ConvertTo(to)
            };
            let source = processor.vector_registers[decoded.n];
            let fpcr = processor.floating_point_control;
            let lanes = if decoded.scalar {
                1
            } else {
                VECTOR_BITS / from.to_bits()
            };
            let result = (0..lanes).fold(0, |result, lane| {
                let value = element(source, lane, from.to_bits()) as u64;
                let converted = compute_lane(lane_operation, &[value], from, fpcr, &mut flags);
                with_element(result, lane, to.to_bits(), u128::from(converted))
            });
            if decoded.scalar {
                write(processor, decoded.d, result, to.to_bits());
            } else {
                write_part(
                    processor,
                    decoded.d,
                    result,
                    decoded.q && !crate::planted::is(3046),
                );
            }
            Ok(())
        }
        AdvancedSimdOperation::ComplexMultiplyAccumulate {
            element: by_element,
        } => simulate_complex_multiply_accumulate(processor, &decoded, by_element, &mut flags),
        AdvancedSimdOperation::ComplexAdd => simulate_complex_add(processor, &decoded, &mut flags),
        AdvancedSimdOperation::ConvertToBrainFloat => {
            let source = processor.vector_registers[decoded.n];
            let fpcr = processor.floating_point_control;
            let result = (0..VECTOR_BITS / u32::BITS).fold(0, |result, lane| {
                let value = element(source, lane, u32::BITS) as u64;
                let converted =
                    crate::floating_point::lanes::convert_to_brain_float(value, fpcr, &mut flags);
                with_element(result, lane, u16::BITS, u128::from(converted))
            });
            write_part(processor, decoded.d, result, decoded.q);
            Ok(())
        }
        AdvancedSimdOperation::BrainFloatDot {
            element: by_element,
        } => {
            let n = processor.vector_registers[decoded.n];
            let d = processor.vector_registers[decoded.d];
            let (m, index) = if by_element {
                let (register, index) = to_element_operand(word, u32::BITS);
                (processor.vector_registers[register], Some(index))
            } else {
                (processor.vector_registers[decoded.m], None)
            };
            let datasize = decoded.datasize();
            let result = (0..datasize / u32::BITS).fold(0, |result, lane| {
                let pair = index.unwrap_or(lane);
                let first = [
                    element(n, 2 * lane, u16::BITS) as u64,
                    element(n, 2 * lane + 1, u16::BITS) as u64,
                ];
                let second = [
                    element(m, 2 * pair, u16::BITS) as u64,
                    element(m, 2 * pair + 1, u16::BITS) as u64,
                ];
                let sum = crate::floating_point::lanes::dot_add_brain(
                    element(d, lane, u32::BITS) as u64,
                    first,
                    second,
                );
                with_element(result, lane, u32::BITS, u128::from(sum))
            });
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        AdvancedSimdOperation::BrainFloatMultiplyAccumulate {
            element: by_element,
        } => {
            let n = processor.vector_registers[decoded.n];
            let d = processor.vector_registers[decoded.d];
            let odd = u32::from(decoded.q && !crate::planted::is(3062));
            let second_element = by_element.then(|| {
                let index = (ELEMENT_H.read(word) << 2)
                    | (ELEMENT_L.read(word) << 1)
                    | ELEMENT_M.read(word);
                element(
                    processor.vector_registers[ELEMENT_RM.read(word) as usize],
                    index,
                    u16::BITS,
                )
            });
            let m = processor.vector_registers[decoded.m];
            let fpcr = processor.floating_point_control;
            let result = (0..VECTOR_BITS / u32::BITS).fold(0, |result, lane| {
                let first = (element(n, 2 * lane + odd, u16::BITS) as u64) << u16::BITS;
                let second = (second_element
                    .unwrap_or_else(|| element(m, 2 * lane + odd, u16::BITS))
                    as u64)
                    << u16::BITS;
                let addend = element(d, lane, u32::BITS) as u64;
                let sum = compute_lane(
                    LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                        negate_product: false,
                        negate_addend: false,
                    }),
                    &[first, second, addend],
                    Precision::Single,
                    fpcr,
                    &mut flags,
                );
                with_element(result, lane, u32::BITS, u128::from(sum))
            });
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        AdvancedSimdOperation::BrainFloatMatrixMultiply => {
            let (n, m) = (
                processor.vector_registers[decoded.n],
                processor.vector_registers[decoded.m],
            );
            let addend = processor.vector_registers[decoded.d];
            let mut result = 0;
            for row in 0..2 {
                for column in 0..2 {
                    let mut sum = element(addend, 2 * row + column, u32::BITS) as u64;
                    for k in 0..2 {
                        let first = [
                            element(n, 4 * row + 2 * k, u16::BITS) as u64,
                            element(n, 4 * row + 2 * k + 1, u16::BITS) as u64,
                        ];
                        let second = [
                            element(m, to_matrix_lane(column, k), u16::BITS) as u64,
                            element(m, to_matrix_lane(column, k) + 1, u16::BITS) as u64,
                        ];
                        sum = crate::floating_point::lanes::dot_add_brain(sum, first, second);
                    }
                    result = with_element(result, 2 * row + column, u32::BITS, u128::from(sum));
                }
            }
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        AdvancedSimdOperation::WideningMultiplyAccumulate {
            subtract,
            upper,
            element: by_element,
        } => simulate_widening_multiply_accumulate(
            processor, &decoded, subtract, upper, by_element, &mut flags,
        ),
    };
    if outcome.is_ok() {
        if saturated && !crate::planted::is(3001) {
            processor.floating_point_status |= SATURATION;
        }
        processor.floating_point_status |= flags;
    }
    outcome
}

/// The first BFloat16 lane of row `row`, pair `pair` of BFMMLA's second matrix.
fn to_matrix_lane(row: u32, pair: u32) -> u32 {
    if crate::planted::is(3063) {
        2 * row + 4 * pair
    } else {
        4 * row + 2 * pair
    }
}

/// The element size and index imm5 names: its lowest set bit gives the size, the bits above it the index.
const fn to_imm5_element(imm5: u32) -> Option<(u32, u32)> {
    let size = imm5.trailing_zeros();
    if size > 3 {
        return None;
    }
    Some((u8::BITS << size, imm5 >> (size + 1)))
}

/// The sum of the products of the four bytes of lane `first_lane` of `n` and of lane `second_lane` of `m`.
fn dot(
    n: u128,
    m: u128,
    first_lane: u32,
    second_lane: u32,
    first: Unsigned,
    second: Unsigned,
) -> i128 {
    (0..DOT_GROUP)
        .map(|byte| {
            to_integer(
                element(n, DOT_GROUP * first_lane + byte, u8::BITS),
                u8::BITS,
                first || crate::planted::is(3049),
            ) * to_integer(
                element(m, DOT_GROUP * second_lane + byte, u8::BITS),
                u8::BITS,
                second || crate::planted::is(3049),
            )
        })
        .sum()
}

/// The element size, the number of elements and the width of the result of a form of one arrangement.
fn to_same_shape(decoded: &Decoded, esize: u32) -> (u32, u32) {
    let datasize = if decoded.scalar {
        esize
    } else {
        decoded.datasize()
    };
    (datasize, datasize / esize)
}

fn simulate_same<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    operation: SameOperation,
    saturated: &mut bool,
) -> Result<(), Exception> {
    let esize = u8::BITS << decoded.size;
    let (datasize, elements) = to_same_shape(decoded, esize);
    let n = processor.vector_registers[decoded.n];
    let m = processor.vector_registers[decoded.m];
    let d = processor.vector_registers[decoded.d];
    if let SameOperation::BitwiseSelect(select) = operation {
        let result = match select {
            Select::ByDestination => m ^ ((m ^ n) & d),
            Select::WhereSecond => d ^ ((d ^ n) & m),
            Select::WhereNotSecond if crate::planted::is(3051) => d ^ ((d ^ n) & m),
            Select::WhereNotSecond => d ^ ((d ^ n) & !m),
        };
        write(processor, decoded.d, result, datasize);
        return Ok(());
    }
    let doubling = matches!(
        operation,
        SameOperation::DoublingMultiplyHigh { .. }
            | SameOperation::RoundingDoublingMultiplyAccumulate { .. }
    );
    if doubling && (decoded.size == 0 || decoded.size == 3) {
        return undefined();
    }
    if matches!(
        operation,
        SameOperation::MultiplyAccumulate { .. } | SameOperation::AbsoluteDifferenceAccumulate(_)
    ) && decoded.size == 3
    {
        return undefined();
    }
    let mut result = 0;
    for index in 0..elements {
        let (first, second, third) = (
            element(n, index, esize),
            element(m, index, esize),
            element(d, index, esize),
        );
        let value = match operation {
            SameOperation::SaturatingAdd(unsigned)
            | SameOperation::SaturatingSubtract(unsigned) => {
                let (a, b) = (
                    to_integer(first, esize, unsigned),
                    to_integer(second, esize, unsigned),
                );
                let sum = if matches!(operation, SameOperation::SaturatingAdd(_)) {
                    a + b
                } else {
                    a - b
                };
                let (value, sat) = if crate::planted::is(3002) {
                    (sum as u128 & ones(esize), false)
                } else {
                    saturate(sum, esize, unsigned)
                };
                *saturated |= sat;
                value
            }
            SameOperation::SaturatingShift { unsigned, rounding } => {
                let shift = to_integer(second & 0xFF, u8::BITS, false) as i32;
                let shifted = shift_signed(to_integer(first, esize, unsigned), shift, rounding);
                let (value, sat) = saturate(shifted, esize, unsigned);
                *saturated |= sat;
                value
            }
            SameOperation::AbsoluteDifferenceAccumulate(unsigned) => {
                let difference = (to_integer(first, esize, unsigned)
                    - to_integer(second, esize, unsigned))
                .unsigned_abs();
                third.wrapping_add(difference)
            }
            SameOperation::MultiplyAccumulate { subtract } => {
                let product = first.wrapping_mul(second);
                if subtract {
                    third.wrapping_sub(product)
                } else {
                    third.wrapping_add(product)
                }
            }
            SameOperation::DoublingMultiplyHigh { rounding } => {
                let (value, sat) = doubling_multiply_high(first, second, esize, rounding);
                *saturated |= sat;
                value
            }
            SameOperation::RoundingDoublingMultiplyAccumulate { subtract } => {
                let (value, sat) =
                    rounding_doubling_multiply_accumulate(first, second, third, esize, subtract);
                *saturated |= sat;
                value
            }
            SameOperation::BitwiseSelect(_) => unreachable!("taken above"),
        };
        result = with_element(result, index, esize, value);
    }
    write(processor, decoded.d, result, datasize);
    Ok(())
}

/// SQDMULH and SQRDMULH of one element: twice the product's high half, rounded where asked.
fn doubling_multiply_high(first: u128, second: u128, esize: u32, rounding: bool) -> (u128, bool) {
    let product = 2 * to_integer(first, esize, false) * to_integer(second, esize, false);
    let rounded = if rounding && !crate::planted::is(3004) {
        product + (1 << (esize - 1))
    } else {
        product
    };
    saturate(rounded >> esize, esize, false)
}

/// SQRDMLAH and SQRDMLSH of one element.
fn rounding_doubling_multiply_accumulate(
    first: u128,
    second: u128,
    accumulator: u128,
    esize: u32,
    subtract: bool,
) -> (u128, bool) {
    let product = 2 * to_integer(first, esize, false) * to_integer(second, esize, false);
    let accumulator = to_integer(accumulator, esize, false) << esize;
    let sum = if subtract {
        accumulator - product
    } else {
        accumulator + product
    };
    let rounding = if crate::planted::is(3057) {
        0
    } else {
        1 << (esize - 1)
    };
    saturate((sum + rounding) >> esize, esize, false)
}

/// SQDMULL, and SQDMLAL and SQDMLSL with their accumulator, of one element: each step saturated to twice the size.
fn saturating_doubling_multiply_long(
    first: u128,
    second: u128,
    accumulator: u128,
    esize: u32,
    accumulate: Accumulate,
) -> (u128, bool) {
    let product = 2 * to_integer(first, esize, false) * to_integer(second, esize, false);
    let (product, first_saturated) = if crate::planted::is(3005) {
        (product as u128 & ones(2 * esize), false)
    } else {
        saturate(product, 2 * esize, false)
    };
    let product = to_integer(product, 2 * esize, false);
    let accumulator = to_integer(accumulator, 2 * esize, false);
    let (value, second_saturated) = match accumulate {
        Accumulate::None => (product as u128 & ones(2 * esize), false),
        Accumulate::Add => saturate(accumulator + product, 2 * esize, false),
        Accumulate::Subtract => saturate(accumulator - product, 2 * esize, false),
    };
    (value, first_saturated || second_saturated)
}

/// SMULL, UMULL and their accumulating forms, of one element, to twice its size.
fn multiply_long(
    first: u128,
    second: u128,
    accumulator: u128,
    esize: u32,
    unsigned: Unsigned,
    accumulate: Accumulate,
) -> u128 {
    let product =
        (to_integer(first, esize, unsigned) * to_integer(second, esize, unsigned)) as u128;
    match accumulate {
        Accumulate::None => product,
        Accumulate::Add => accumulator.wrapping_add(product),
        Accumulate::Subtract => accumulator.wrapping_sub(product),
    }
}

/// The carry-less product of two elements.
fn polynomial_multiply(first: u128, second: u128, esize: u32) -> u128 {
    (0..esize)
        .filter(|bit| second >> bit & 1 != 0)
        .fold(0, |product, bit| product ^ (first << bit))
}

fn simulate_different<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    operation: DifferentOperation,
    saturated: &mut bool,
) -> Result<(), Exception> {
    let esize = u8::BITS << decoded.size;
    let n = processor.vector_registers[decoded.n];
    let m = processor.vector_registers[decoded.m];
    let d = processor.vector_registers[decoded.d];
    match operation {
        DifferentOperation::PolynomialMultiplyLong => {
            if decoded.size == 1 || decoded.size == 2 {
                return undefined();
            }
            let (first, second) = (decoded.part(n), decoded.part(m));
            let result = (0..HALF_VECTOR_BITS / esize).fold(0, |result, index| {
                let product = polynomial_multiply(
                    element(first, index, esize),
                    element(second, index, esize),
                    esize,
                );
                let product = if crate::planted::is(3056) && esize == u64::BITS {
                    product & ones(u64::BITS)
                } else {
                    product
                };
                with_element(result, index, 2 * esize, product)
            });
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        DifferentOperation::AddHighNarrow { rounding }
        | DifferentOperation::SubtractHighNarrow { rounding } => {
            if decoded.size == 3 {
                return undefined();
            }
            let subtract = matches!(operation, DifferentOperation::SubtractHighNarrow { .. });
            let result = (0..HALF_VECTOR_BITS / esize).fold(0, |result, index| {
                let (first, second) = (element(n, index, 2 * esize), element(m, index, 2 * esize));
                let sum = if subtract {
                    first.wrapping_sub(second)
                } else {
                    first.wrapping_add(second)
                };
                let rounded = if rounding && !crate::planted::is(3007) {
                    sum.wrapping_add(1 << (esize - 1))
                } else {
                    sum
                };
                let high = if crate::planted::is(3006) {
                    rounded & ones(esize)
                } else {
                    (rounded & ones(2 * esize)) >> esize
                };
                with_element(result, index, esize, high)
            });
            write_part(processor, decoded.d, result, decoded.q);
            Ok(())
        }
        _ => {
            if decoded.size == 3 {
                return undefined();
            }
            let doubling = matches!(
                operation,
                DifferentOperation::SaturatingDoublingMultiplyLong(_)
            );
            if doubling && decoded.size == 0 {
                return undefined();
            }
            let wide = matches!(
                operation,
                DifferentOperation::AddWide(_) | DifferentOperation::SubtractWide(_)
            );
            let (first_source, second_source, elements) = if decoded.scalar {
                (n, m, 1)
            } else {
                let first = if wide { n } else { decoded.part(n) };
                let second = if crate::planted::is(3008) {
                    m & ones(HALF_VECTOR_BITS)
                } else {
                    decoded.part(m)
                };
                (first, second, HALF_VECTOR_BITS / esize)
            };
            let mut result = 0;
            for index in 0..elements {
                let first_size = if wide { 2 * esize } else { esize };
                let first = element(first_source, index, first_size);
                let second = element(second_source, index, esize);
                let accumulator = element(d, index, 2 * esize);
                let value = match operation {
                    DifferentOperation::AddLong(unsigned)
                    | DifferentOperation::SubtractLong(unsigned)
                    | DifferentOperation::AddWide(unsigned)
                    | DifferentOperation::SubtractWide(unsigned) => {
                        let a = to_integer(first, first_size, unsigned);
                        let b = to_integer(second, esize, unsigned);
                        let sum = if matches!(
                            operation,
                            DifferentOperation::AddLong(_) | DifferentOperation::AddWide(_)
                        ) {
                            a + b
                        } else {
                            a - b
                        };
                        sum as u128
                    }
                    DifferentOperation::AbsoluteDifferenceLong {
                        unsigned,
                        accumulate,
                    } => {
                        let difference = (to_integer(first, esize, unsigned)
                            - to_integer(second, esize, unsigned))
                        .unsigned_abs();
                        if accumulate {
                            accumulator.wrapping_add(difference)
                        } else {
                            difference
                        }
                    }
                    DifferentOperation::MultiplyLong {
                        unsigned,
                        accumulate,
                    } => multiply_long(first, second, accumulator, esize, unsigned, accumulate),
                    DifferentOperation::SaturatingDoublingMultiplyLong(accumulate) => {
                        let (value, sat) = saturating_doubling_multiply_long(
                            first,
                            second,
                            accumulator,
                            esize,
                            accumulate,
                        );
                        *saturated |= sat;
                        value
                    }
                    DifferentOperation::PolynomialMultiplyLong
                    | DifferentOperation::AddHighNarrow { .. }
                    | DifferentOperation::SubtractHighNarrow { .. } => unreachable!("taken above"),
                };
                result = with_element(result, index, 2 * esize, value);
            }
            let datasize = if decoded.scalar {
                2 * esize
            } else {
                VECTOR_BITS
            };
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
    }
}

fn simulate_misc<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    operation: MiscOperation,
    saturated: &mut bool,
) -> Result<(), Exception> {
    let esize = u8::BITS << decoded.size;
    let n = processor.vector_registers[decoded.n];
    let d = processor.vector_registers[decoded.d];
    match operation {
        MiscOperation::Reverse(container) => {
            let container = if crate::planted::is(3018) {
                u64::BITS
            } else {
                container
            };
            if esize >= container {
                return undefined();
            }
            let datasize = decoded.datasize();
            let per_container = container / esize;
            let result = (0..datasize / esize).fold(0, |result, index| {
                let reversed =
                    index - index % per_container + (per_container - 1 - index % per_container);
                with_element(result, index, esize, element(n, reversed, esize))
            });
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        MiscOperation::AddPairwiseLong {
            unsigned,
            accumulate,
        } => {
            if decoded.size == 3 {
                return undefined();
            }
            let datasize = decoded.datasize();
            let result = (0..datasize / (2 * esize)).fold(0, |result, index| {
                let sum = to_integer(element(n, 2 * index, esize), esize, unsigned)
                    + to_integer(element(n, 2 * index + 1, esize), esize, unsigned);
                let sum = if accumulate && !crate::planted::is(3054) {
                    element(d, index, 2 * esize).wrapping_add(sum as u128)
                } else {
                    sum as u128
                };
                with_element(result, index, 2 * esize, sum)
            });
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        MiscOperation::ExtractNarrow(narrowing) => {
            if decoded.size == 3 {
                return undefined();
            }
            let elements = if decoded.scalar {
                1
            } else {
                HALF_VECTOR_BITS / esize
            };
            let result = (0..elements).fold(0, |result, index| {
                let (value, sat) = narrow(
                    element(n, index, 2 * esize) as i128,
                    2 * esize,
                    esize,
                    narrowing,
                );
                *saturated |= sat;
                with_element(result, index, esize, value)
            });
            if decoded.scalar {
                write(processor, decoded.d, result, esize);
            } else {
                write_part(processor, decoded.d, result, decoded.q);
            }
            Ok(())
        }
        MiscOperation::ShiftLeftLongByElementSize => {
            if decoded.size == 3 {
                return undefined();
            }
            let source = decoded.part(n);
            let result = (0..HALF_VECTOR_BITS / esize).fold(0, |result, index| {
                let shift = esize - u32::from(crate::planted::is(3058));
                with_element(
                    result,
                    index,
                    2 * esize,
                    element(source, index, esize) << shift,
                )
            });
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        MiscOperation::UnsignedReciprocalEstimate
        | MiscOperation::UnsignedReciprocalSquareRootEstimate => {
            if SZ.read(decoded.word) != 0 {
                return undefined();
            }
            let datasize = decoded.datasize();
            let result = (0..datasize / u32::BITS).fold(0, |result, index| {
                let value = element(n, index, u32::BITS) as u64;
                let estimate = if operation == MiscOperation::UnsignedReciprocalEstimate {
                    if value >> 31 == 0 && !(crate::planted::is(3047) && value == 0x7FFF_FFFF) {
                        u64::from(u32::MAX)
                    } else {
                        crate::floating_point::lanes::estimate_reciprocal_fraction(
                            (value >> 23) & 0x1FF,
                        ) << 23
                    }
                } else if value >> 30 == 0 && !(crate::planted::is(3048) && value == 0x3FFF_FFFF) {
                    u64::from(u32::MAX)
                } else {
                    crate::floating_point::lanes::estimate_reciprocal_square_root_fraction(
                        (value >> 23) & 0x1FF,
                    ) << 23
                };
                with_element(result, index, u32::BITS, u128::from(estimate))
            });
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        _ => {
            // CNT, NOT and RBIT take bytes whatever their size field holds.
            let esize = if matches!(
                operation,
                MiscOperation::CountBits | MiscOperation::Not | MiscOperation::ReverseBits
            ) {
                u8::BITS
            } else {
                esize
            };
            let (datasize, elements) = to_same_shape(decoded, esize);
            let mut result = 0;
            for index in 0..elements {
                let value = element(n, index, esize);
                let signed = to_integer(value, esize, false);
                let lane = match operation {
                    MiscOperation::SaturatingAccumulate(unsigned) => {
                        let source =
                            to_integer(value, esize, !unsigned && !crate::planted::is(3053));
                        let accumulator = to_integer(element(d, index, esize), esize, unsigned);
                        let (value, sat) = saturate(source + accumulator, esize, unsigned);
                        *saturated |= sat;
                        value
                    }
                    MiscOperation::CountLeadingSignBits => {
                        let leading = if signed < 0 {
                            !value & ones(esize)
                        } else {
                            value
                        };
                        let count = u128::from(leading.leading_zeros() - (u128::BITS - esize));
                        if crate::planted::is(3017) {
                            count
                        } else {
                            count.saturating_sub(1)
                        }
                    }
                    MiscOperation::CountLeadingZeros => {
                        u128::from(value.leading_zeros() - (u128::BITS - esize))
                    }
                    MiscOperation::CountBits if crate::planted::is(3055) => {
                        u128::from(u8::BITS - value.count_ones())
                    }
                    MiscOperation::CountBits => u128::from(value.count_ones()),
                    MiscOperation::Not => !value,
                    MiscOperation::ReverseBits => value.reverse_bits() >> (u128::BITS - esize),
                    MiscOperation::SaturatingAbsolute | MiscOperation::SaturatingNegate => {
                        let changed = if operation == MiscOperation::SaturatingAbsolute {
                            signed.abs()
                        } else {
                            -signed
                        };
                        let (value, sat) = if crate::planted::is(3052) {
                            (changed as u128 & ones(esize), false)
                        } else {
                            saturate(changed, esize, false)
                        };
                        *saturated |= sat;
                        value
                    }
                    _ => unreachable!("taken above"),
                };
                result = with_element(result, index, esize, lane);
            }
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
    }
}

/// One element narrowed from `from` bits to `to`, read and saturated as the narrowing says.
fn narrow(value: i128, from: u32, to: u32, narrowing: Narrowing) -> (u128, bool) {
    let value = value as u128 & ones(from);
    match narrowing {
        Narrowing::Truncate => (value & ones(to), false),
        Narrowing::Signed => saturate(to_integer(value, from, false), to, false),
        Narrowing::SignedToUnsigned if crate::planted::is(3011) => {
            saturate(to_integer(value, from, false).abs(), to, true)
        }
        Narrowing::SignedToUnsigned => saturate(to_integer(value, from, false), to, true),
        Narrowing::Unsigned => saturate(to_integer(value, from, true), to, true),
    }
}

fn simulate_across<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    operation: AcrossOperation,
) -> Result<(), Exception> {
    let esize = u8::BITS << decoded.size;
    if decoded.size == 3 || (!decoded.q && decoded.size == 2) {
        return undefined();
    }
    let n = processor.vector_registers[decoded.n];
    let elements = decoded.datasize() / esize;
    let values = (0..elements).map(|index| element(n, index, esize));
    let (value, bits) = match operation {
        AcrossOperation::AddLong(unsigned) => (
            values
                .map(|value| to_integer(value, esize, unsigned))
                .sum::<i128>() as u128,
            if crate::planted::is(3019) {
                esize
            } else {
                2 * esize
            },
        ),
        AcrossOperation::Add => (values.fold(0_u128, u128::wrapping_add), esize),
        AcrossOperation::Maximum(unsigned) => (
            values
                .map(|value| to_integer(value, esize, unsigned || crate::planted::is(3020)))
                .max()
                .unwrap_or(0) as u128,
            esize,
        ),
        AcrossOperation::Minimum(unsigned) => (
            values
                .map(|value| to_integer(value, esize, unsigned))
                .min()
                .unwrap_or(0) as u128,
            esize,
        ),
    };
    write(processor, decoded.d, value, bits);
    Ok(())
}

/// The register and index of the element a by-element instruction of this element size names: H:L:M and a 4-bit Rm
/// for halfwords, H:L and M:Rm for words, H and M:Rm for doublewords.
fn to_element_operand(word: u32, esize: u32) -> (usize, u32) {
    let (h, l, m) = (
        ELEMENT_H.read(word),
        ELEMENT_L.read(word),
        ELEMENT_M.read(word),
    );
    let rm = ELEMENT_RM.read(word) as usize;
    match esize {
        16 if crate::planted::is(3009) => (rm, (l << 1) | m),
        16 => (rm, (h << 2) | (l << 1) | m),
        32 if crate::planted::is(3041) => (rm | ((m as usize) << 4), h << 1),
        32 => (rm | ((m as usize) << 4), (h << 1) | l),
        _ => (rm | ((m as usize) << 4), h),
    }
}

fn simulate_element<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    operation: ElementOperation,
    saturated: &mut bool,
) -> Result<(), Exception> {
    let word = decoded.word;
    if let ElementOperation::Dot { first, second } = operation {
        let (m, index) = to_element_operand(word, u32::BITS);
        let (n_value, m_value) = (
            processor.vector_registers[decoded.n],
            processor.vector_registers[m],
        );
        let d_value = processor.vector_registers[decoded.d];
        let result = (0..decoded.datasize() / u32::BITS).fold(0, |result, lane| {
            let sum = dot(n_value, m_value, lane, index, first, second);
            with_element(
                result,
                lane,
                u32::BITS,
                element(d_value, lane, u32::BITS).wrapping_add(sum as u128),
            )
        });
        write(processor, decoded.d, result, decoded.datasize());
        return Ok(());
    }
    if decoded.size == 0 || decoded.size == 3 {
        return undefined();
    }
    let esize = u8::BITS << decoded.size;
    let (m, index) = to_element_operand(word, esize);
    let second = element(processor.vector_registers[m], index, esize);
    let n = processor.vector_registers[decoded.n];
    let d = processor.vector_registers[decoded.d];
    let long = matches!(
        operation,
        ElementOperation::MultiplyLong { .. } | ElementOperation::SaturatingDoublingMultiplyLong(_)
    );
    let (source, elements) = if decoded.scalar {
        (n, 1)
    } else if long {
        (decoded.part(n), HALF_VECTOR_BITS / esize)
    } else {
        (n, decoded.datasize() / esize)
    };
    let result_size = if long { 2 * esize } else { esize };
    let mut result = 0;
    for lane in 0..elements {
        let first = element(source, lane, esize);
        let accumulator = element(d, lane, result_size);
        let value = match operation {
            ElementOperation::Multiply(accumulate) => {
                let product = first.wrapping_mul(second);
                match accumulate {
                    Accumulate::None => product,
                    Accumulate::Add => accumulator.wrapping_add(product),
                    Accumulate::Subtract => accumulator.wrapping_sub(product),
                }
            }
            ElementOperation::MultiplyLong {
                unsigned,
                accumulate,
            } => multiply_long(first, second, accumulator, esize, unsigned, accumulate),
            ElementOperation::SaturatingDoublingMultiplyLong(accumulate) => {
                let (value, sat) = saturating_doubling_multiply_long(
                    first,
                    second,
                    accumulator,
                    esize,
                    accumulate,
                );
                *saturated |= sat;
                value
            }
            ElementOperation::DoublingMultiplyHigh { rounding } => {
                let (value, sat) = doubling_multiply_high(first, second, esize, rounding);
                *saturated |= sat;
                value
            }
            ElementOperation::RoundingDoublingMultiplyAccumulate { subtract } => {
                let (value, sat) = rounding_doubling_multiply_accumulate(
                    first,
                    second,
                    accumulator,
                    esize,
                    subtract,
                );
                *saturated |= sat;
                value
            }
            ElementOperation::Dot { .. } => unreachable!("taken above"),
        };
        result = with_element(result, lane, result_size, value);
    }
    let datasize = if decoded.scalar {
        result_size
    } else if long {
        VECTOR_BITS
    } else {
        decoded.datasize()
    };
    write(processor, decoded.d, result, datasize);
    Ok(())
}

fn simulate_shift<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    operation: ShiftOperation,
    saturated: &mut bool,
    flags: &mut u64,
) -> Result<(), Exception> {
    let word = decoded.word;
    let immh = IMMH.read(word);
    if immh == 0 {
        return undefined();
    }
    let narrow_or_long = matches!(
        operation,
        ShiftOperation::ShiftRightNarrow { .. } | ShiftOperation::ShiftLeftLong(_)
    );
    if narrow_or_long && immh >= 8 {
        return undefined();
    }
    let esize = u8::BITS << (u32::BITS - 1 - immh.leading_zeros());
    if !decoded.scalar && !decoded.q && esize == u64::BITS && !narrow_or_long {
        return undefined();
    }
    let immediate = IMMH_IMMB.read(word);
    let right_shift = 2 * esize - immediate;
    let left_shift = immediate - esize;
    let n = processor.vector_registers[decoded.n];
    let d = processor.vector_registers[decoded.d];
    match operation {
        ShiftOperation::ShiftRightNarrow {
            rounding,
            narrowing,
        } => {
            let elements = if decoded.scalar {
                1
            } else {
                HALF_VECTOR_BITS / esize
            };
            let result = (0..elements).fold(0, |result, index| {
                let wide = to_integer(
                    element(n, index, 2 * esize),
                    2 * esize,
                    matches!(narrowing, Narrowing::Unsigned | Narrowing::Truncate),
                );
                let shifted = shift_signed(
                    wide,
                    -(right_shift as i32),
                    rounding || crate::planted::is(3015),
                );
                let (value, sat) = match narrowing {
                    Narrowing::Truncate => (shifted as u128 & ones(esize), false),
                    Narrowing::Signed => saturate(shifted, esize, false),
                    Narrowing::SignedToUnsigned | Narrowing::Unsigned => {
                        saturate(shifted, esize, true)
                    }
                };
                *saturated |= sat;
                with_element(result, index, esize, value)
            });
            if decoded.scalar {
                write(processor, decoded.d, result, esize);
            } else {
                write_part(processor, decoded.d, result, decoded.q);
            }
            Ok(())
        }
        ShiftOperation::ShiftLeftLong(unsigned) => {
            let source = decoded.part(n);
            let result = (0..HALF_VECTOR_BITS / esize).fold(0, |result, index| {
                let value = to_integer(
                    element(source, index, esize),
                    esize,
                    unsigned || crate::planted::is(3016),
                ) << left_shift;
                with_element(result, index, 2 * esize, value as u128)
            });
            write(processor, decoded.d, result, VECTOR_BITS);
            Ok(())
        }
        ShiftOperation::ToFixed(unsigned) | ShiftOperation::FromFixed(unsigned) => {
            if esize == u8::BITS {
                return undefined();
            }
            let precision = match esize {
                16 => Precision::Half,
                32 => Precision::Single,
                _ => Precision::Double,
            };
            let lane_operation = if matches!(operation, ShiftOperation::ToFixed(_)) {
                LaneOperation::ToInteger {
                    rounding: Some(Rounding::TowardZero),
                    unsigned,
                    fraction_bits: if crate::planted::is(3059) {
                        left_shift
                    } else {
                        right_shift
                    },
                }
            } else {
                LaneOperation::FromInteger {
                    unsigned,
                    fraction_bits: right_shift,
                }
            };
            let (datasize, elements) = to_same_shape(decoded, esize);
            let fpcr = processor.floating_point_control;
            let result = (0..elements).fold(0, |result, index| {
                let value = element(n, index, esize) as u64;
                let converted = compute_lane(lane_operation, &[value], precision, fpcr, flags);
                with_element(result, index, esize, u128::from(converted))
            });
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        _ => {
            let (datasize, elements) = to_same_shape(decoded, esize);
            let mut result = 0;
            for index in 0..elements {
                let value = element(n, index, esize);
                let accumulator = element(d, index, esize);
                let lane = match operation {
                    ShiftOperation::ShiftRight {
                        unsigned,
                        rounding,
                        accumulate,
                    } => {
                        let shifted = if crate::planted::is(3012) && right_shift == esize {
                            0
                        } else {
                            shift_signed(
                                to_integer(value, esize, unsigned),
                                -(right_shift as i32),
                                rounding,
                            )
                        } as u128;
                        if accumulate && !crate::planted::is(3013) {
                            accumulator.wrapping_add(shifted)
                        } else {
                            shifted
                        }
                    }
                    ShiftOperation::ShiftLeft => value << left_shift,
                    ShiftOperation::SaturatingShiftLeft { source, result } => {
                        let (value, sat) = saturate(
                            to_integer(value, esize, source) << left_shift,
                            esize,
                            result,
                        );
                        *saturated |= sat;
                        value
                    }
                    ShiftOperation::Insert { left } => {
                        let (mask, shifted) = if left {
                            (ones(esize) << left_shift, value << left_shift)
                        } else if right_shift >= esize && crate::planted::is(3014) {
                            (ones(esize), 0)
                        } else if right_shift >= esize {
                            (0, 0)
                        } else {
                            (ones(esize) >> right_shift, value >> right_shift)
                        };
                        (accumulator & !mask) | (shifted & mask)
                    }
                    _ => unreachable!("taken above"),
                };
                result = with_element(result, index, esize, lane);
            }
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
    }
}

/// [AdvSIMDExpandImm](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-vector#impl-aarch64.AdvSIMDExpandImm.3), and the operation op and cmode give it.
fn simulate_modified_immediate<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
) -> Result<(), Exception> {
    let word = decoded.word;
    let op = IMMEDIATE_OP.read(word);
    let cmode = CMODE.read(word);
    let imm8 = u64::from((ABC.read(word) << 5) | DEFGH.read(word));
    let replicate = |value: u64, bits: u32| {
        (0..u64::BITS / bits).fold(0, |all, place| all | (value << (place * bits)))
    };
    let bit = |index: u32| (imm8 >> index) & 1;
    let imm64 = match cmode >> 1 {
        0b000 => replicate(imm8, 32),
        0b001 => replicate(imm8 << 8, 32),
        0b010 => replicate(imm8 << 16, 32),
        0b011 => replicate(imm8 << 24, 32),
        0b100 => replicate(imm8, 16),
        0b101 => replicate(imm8 << 8, 16),
        0b110 if cmode & 1 == 0 && crate::planted::is(3027) => replicate(imm8 << 8, 32),
        0b110 if cmode & 1 == 0 => replicate((imm8 << 8) | 0xFF, 32),
        0b110 => replicate((imm8 << 16) | 0xFFFF, 32),
        _ => match (cmode & 1, op) {
            (0, 0) => replicate(imm8, 8),
            (0, _) => (0..8).fold(0, |all, index| all | ((bit(index) * 0xFF) << (index * 8))),
            (_, 0) if O2.read(word) == 1 => {
                let imm16 = (bit(7) << 15)
                    | ((bit(6) ^ 1) << 14)
                    | ((bit(6) * 0b11) << 12)
                    | ((imm8 & 0x3F) << 6);
                replicate(imm16, 16)
            }
            (_, 0) => {
                let imm32 = (bit(7) << 31)
                    | ((bit(6) ^ 1) << 30)
                    | ((bit(6) * 0b1_1111) << 25)
                    | ((imm8 & 0x3F) << 19);
                replicate(imm32, 32)
            }
            _ => {
                if !decoded.q {
                    return undefined();
                }
                (bit(7) << 63)
                    | ((bit(6) ^ 1) << 62)
                    | ((bit(6) * 0xFF) << 54)
                    | ((imm8 & 0x3F) << 48)
            }
        },
    };
    let imm = u128::from(imm64) | (u128::from(imm64) << HALF_VECTOR_BITS);
    let logical = cmode < 0b1100 && cmode & 1 == 1;
    let datasize = if cmode == 0b1110 && op == 1 && !decoded.q {
        u64::BITS
    } else {
        decoded.datasize()
    };
    let d = processor.vector_registers[decoded.d];
    let result = match (logical, op) {
        (true, 0) => d | imm,
        (true, _) if crate::planted::is(3028) => d | imm,
        (true, _) => d & !imm,
        (false, 1) if cmode != 0b1110 && cmode != 0b1111 => !imm,
        _ => imm,
    };
    write(processor, decoded.d, result, datasize);
    Ok(())
}

/// The precision a floating-point encoding names: half, or single or double as sz gives it.
fn to_precision(word: u32, field: PrecisionField) -> Precision {
    match field {
        PrecisionField::Half => Precision::Half,
        PrecisionField::Size if SZ.read(word) == 0 => Precision::Single,
        PrecisionField::Size => Precision::Double,
    }
}

fn simulate_floating_point_lanes<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    shape: FloatingPointShape,
    precision: PrecisionField,
    operation: LaneOperation,
    flags: &mut u64,
) -> Result<(), Exception> {
    let word = decoded.word;
    let precision = to_precision(word, precision);
    let esize = precision.to_bits();
    let fpcr = processor.floating_point_control;
    let n = processor.vector_registers[decoded.n];
    let m = processor.vector_registers[decoded.m];
    let d = processor.vector_registers[decoded.d];
    let mut lane = |sources: &[u128]| -> u128 {
        let bits: [u64; 3] =
            core::array::from_fn(|index| sources.get(index).copied().unwrap_or(0) as u64);
        u128::from(compute_lane(
            operation,
            &bits[..sources.len()],
            precision,
            fpcr,
            flags,
        ))
    };
    // A vector of one double is reserved; every scalar encoding sets Q (bit 30), so Q alone tells it.
    let vector_double = !decoded.q && esize == u64::BITS;
    match shape {
        FloatingPointShape::ScalarPairwise => {
            let second = if crate::planted::is(3064) { 2 } else { 1 };
            let value = lane(&[element(n, 0, esize), element(n, second, esize)]);
            write(processor, decoded.d, value, esize);
            Ok(())
        }
        FloatingPointShape::Across => {
            // FMAXV and its siblings fix Q and sz at four singles, or take four or eight halves: no other shape decodes.
            let elements = decoded.datasize() / esize;
            // Only the vector's own elements: eight halves, four singles.
            let mut values = [0; 8];
            for index in 0..elements {
                values[index as usize] = element(n, index, esize);
            }
            let mut count = if crate::planted::is(3030) {
                elements as usize / 2
            } else {
                elements as usize
            };
            // Reduce: the operation of the reductions of the lower and the upper half, down to one element, in as many
            // rounds as halvings.
            for _ in 0..count.trailing_zeros() {
                count /= 2;
                for index in 0..count {
                    values[index] = lane(&[values[2 * index], values[2 * index + 1]]);
                }
            }
            write(processor, decoded.d, values[0], esize);
            Ok(())
        }
        FloatingPointShape::Pairwise => {
            if vector_double {
                return undefined();
            }
            let datasize = decoded.datasize();
            let elements = datasize / esize;
            let joined = |index: u32| {
                if crate::planted::is(3029) {
                    element(n, index % elements, esize)
                } else if index < elements {
                    element(n, index, esize)
                } else {
                    element(m, index - elements, esize)
                }
            };
            let mut result = 0;
            for index in 0..elements {
                let value = lane(&[joined(2 * index), joined(2 * index + 1)]);
                result = with_element(result, index, esize, value);
            }
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
        _ => {
            if vector_double {
                return undefined();
            }
            let (datasize, elements) = to_same_shape(decoded, esize);
            let by_element = match shape {
                FloatingPointShape::Element { .. } => {
                    if esize == u64::BITS && ELEMENT_L.read(word) == 1 {
                        return undefined();
                    }
                    let (register, index) = to_element_operand(word, esize);
                    Some(element(processor.vector_registers[register], index, esize))
                }
                _ => None,
            };
            let mut result = 0;
            for index in 0..elements {
                let first = element(n, index, esize);
                let second = by_element.unwrap_or_else(|| element(m, index, esize));
                let addend = element(d, index, esize);
                let value = match shape {
                    FloatingPointShape::Misc => lane(&[first]),
                    FloatingPointShape::Same
                    | FloatingPointShape::Element {
                        accumulating: false,
                    } => lane(&[first, second]),
                    _ if crate::planted::is(3042) => {
                        let sign = 1 << (esize - 1);
                        lane(&[first ^ sign, second, addend ^ sign])
                    }
                    _ => lane(&[first, second, addend]),
                };
                result = with_element(result, index, esize, value);
            }
            write(processor, decoded.d, result, datasize);
            Ok(())
        }
    }
}

/// [FCMLA](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--Floating-point-complex-multiply-accumulate-): each pair of
/// lanes a complex number, the product of one part of the first by the second, rotated, added to the destination.
fn simulate_complex_multiply_accumulate<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    by_element: bool,
    flags: &mut u64,
) -> Result<(), Exception> {
    let word = decoded.word;
    let (precision, esize) = match decoded.size {
        1 => (Precision::Half, u16::BITS),
        2 => (Precision::Single, u32::BITS),
        3 if !by_element => (Precision::Double, u64::BITS),
        _ => return undefined(),
    };
    let datasize = decoded.datasize();
    if !decoded.q && esize == u64::BITS {
        return undefined();
    }
    let rotation = if by_element {
        FCMLA_ELEMENT_ROTATION.read(word)
    } else {
        FCMLA_ROTATION.read(word)
    };
    let n = processor.vector_registers[decoded.n];
    let d = processor.vector_registers[decoded.d];
    // By element, the second source is one complex pair: H:L for halves, H for singles, of a register of 4 or 5 bits.
    let element_pair = if by_element {
        let (h, l, m) = (
            ELEMENT_H.read(word),
            ELEMENT_L.read(word),
            ELEMENT_M.read(word),
        );
        let rm = ELEMENT_RM.read(word) as usize;
        let (register, index) = if esize == u16::BITS {
            (rm | ((m as usize) << 4), (h << 1) | l)
        } else {
            if l == 1 || !decoded.q {
                return undefined();
            }
            (rm | ((m as usize) << 4), h)
        };
        if esize == u16::BITS && !decoded.q && h == 1 {
            return undefined();
        }
        Some((processor.vector_registers[register], index))
    } else {
        None
    };
    let m = processor.vector_registers[decoded.m];
    let fpcr = processor.floating_point_control;
    let negate = |value: u128| value ^ (1 << (esize - 1));
    let mut result = 0;
    for pair in 0..datasize / (2 * esize) {
        let (second_real, second_imaginary) = match element_pair {
            Some((register, index)) => (
                element(register, 2 * index, esize),
                element(register, 2 * index + 1, esize),
            ),
            None => (element(m, 2 * pair, esize), element(m, 2 * pair + 1, esize)),
        };
        let first_real = element(n, 2 * pair, esize);
        let first_imaginary = element(n, 2 * pair + 1, esize);
        let (element1, element2, element3, element4) = match rotation {
            0 => (second_real, first_real, second_imaginary, first_real),
            1 if crate::planted::is(3043) => (
                negate(second_imaginary),
                first_real,
                second_real,
                first_real,
            ),
            1 => (
                negate(second_imaginary),
                first_imaginary,
                second_real,
                first_imaginary,
            ),
            2 => (
                negate(second_real),
                first_real,
                negate(second_imaginary),
                first_real,
            ),
            _ => (
                second_imaginary,
                first_imaginary,
                negate(second_real),
                first_imaginary,
            ),
        };
        let fma = |addend: u128, first: u128, second: u128, flags: &mut u64| {
            u128::from(compute_lane(
                LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd {
                    negate_product: false,
                    negate_addend: false,
                }),
                &[first as u64, second as u64, addend as u64],
                precision,
                fpcr,
                flags,
            ))
        };
        let real_part = fma(element(d, 2 * pair, esize), element2, element1, flags);
        let imaginary = fma(element(d, 2 * pair + 1, esize), element4, element3, flags);
        result = with_element(result, 2 * pair, esize, real_part);
        result = with_element(result, 2 * pair + 1, esize, imaginary);
    }
    write(processor, decoded.d, result, datasize);
    Ok(())
}

/// [FCADD](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCADD--Floating-point-complex-add-): the second source rotated by 90 or 270
/// degrees, added to the first.
fn simulate_complex_add<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    flags: &mut u64,
) -> Result<(), Exception> {
    let (precision, esize) = match decoded.size {
        1 => (Precision::Half, u16::BITS),
        2 => (Precision::Single, u32::BITS),
        3 => (Precision::Double, u64::BITS),
        _ => return undefined(),
    };
    if !decoded.q && esize == u64::BITS {
        return undefined();
    }
    let datasize = decoded.datasize();
    let rotate_270 = FCADD_ROTATION.read(decoded.word) == 1 && !crate::planted::is(3044);
    let n = processor.vector_registers[decoded.n];
    let m = processor.vector_registers[decoded.m];
    let fpcr = processor.floating_point_control;
    let negate = |value: u128| value ^ (1 << (esize - 1));
    let add = |first: u128, second: u128, flags: &mut u64| {
        u128::from(compute_lane(
            LaneOperation::Scalar(FloatingPointOperation::Add),
            &[first as u64, second as u64],
            precision,
            fpcr,
            flags,
        ))
    };
    let mut result = 0;
    for pair in 0..datasize / (2 * esize) {
        let (second_real, second_imaginary) =
            (element(m, 2 * pair, esize), element(m, 2 * pair + 1, esize));
        let (element1, element3) = if rotate_270 {
            (second_imaginary, negate(second_real))
        } else {
            (negate(second_imaginary), second_real)
        };
        let real_part = add(element(n, 2 * pair, esize), element1, flags);
        let imaginary = add(element(n, 2 * pair + 1, esize), element3, flags);
        result = with_element(result, 2 * pair, esize, real_part);
        result = with_element(result, 2 * pair + 1, esize, imaginary);
    }
    write(processor, decoded.d, result, datasize);
    Ok(())
}

/// FMLAL and its forms: each half-precision product, of the lower or upper half of the first source's lanes, added to
/// the single-precision destination with one rounding, as
/// [FPMulAddH](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#:~:text=FPMulAddH) does.
fn simulate_widening_multiply_accumulate<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    decoded: &Decoded,
    subtract: bool,
    upper: bool,
    by_element: bool,
    flags: &mut u64,
) -> Result<(), Exception> {
    let datasize = decoded.datasize();
    let elements = datasize / u32::BITS;
    let n = processor.vector_registers[decoded.n];
    let m = processor.vector_registers[decoded.m];
    let d = processor.vector_registers[decoded.d];
    let offset = if upper || crate::planted::is(3045) {
        elements
    } else {
        0
    };
    let element_value = if by_element {
        let (h, l, mm) = (
            ELEMENT_H.read(decoded.word),
            ELEMENT_L.read(decoded.word),
            ELEMENT_M.read(decoded.word),
        );
        let register = ELEMENT_RM.read(decoded.word) as usize;
        Some(element(
            processor.vector_registers[register],
            (h << 2) | (l << 1) | mm,
            u16::BITS,
        ))
    } else {
        None
    };
    let fpcr = processor.floating_point_control;
    let mut result = 0;
    for index in 0..elements {
        let first = element(n, index + offset, u16::BITS) as u64;
        let first = if subtract { first ^ (1 << 15) } else { first };
        let second = element_value.unwrap_or_else(|| element(m, index + offset, u16::BITS)) as u64;
        let addend = element(d, index, u32::BITS) as u64;
        let value =
            crate::floating_point::lanes::multiply_add_halves(addend, first, second, fpcr, flags);
        result = with_element(result, index, u32::BITS, u128::from(value));
    }
    write(processor, decoded.d, result, datasize);
    Ok(())
}

/// The bugs planted in this module's models, each caught where no state of its instruction agrees with the chip.
pub const ADVANCED_SIMD_PLANTED_BUGS: [crate::planted::PlantedBug; 65] = [
    crate::planted::PlantedBug {
        number: 3001,
        instruction: Instruction::SqaddVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a saturated element leaves QC clear",
    },
    crate::planted::PlantedBug {
        number: 3002,
        instruction: Instruction::UqsubVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a difference below zero wraps instead of saturating",
    },
    crate::planted::PlantedBug {
        number: 3003,
        instruction: Instruction::SqshlVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a left shift of 64 or more wraps instead of saturating",
    },
    crate::planted::PlantedBug {
        number: 3004,
        instruction: Instruction::SqrdmulhVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "no rounding constant",
    },
    crate::planted::PlantedBug {
        number: 3005,
        instruction: Instruction::SqdmlalVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the doubled product is not saturated before it is added",
    },
    crate::planted::PlantedBug {
        number: 3006,
        instruction: Instruction::Addhn,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the low half of each sum",
    },
    crate::planted::PlantedBug {
        number: 3007,
        instruction: Instruction::Raddhn,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "no rounding constant",
    },
    crate::planted::PlantedBug {
        number: 3008,
        instruction: Instruction::Saddw,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the 2 form reads the lower half of the second source",
    },
    crate::planted::PlantedBug {
        number: 3009,
        instruction: Instruction::SmlalAsimdelemL,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a halfword element's index leaves out H",
    },
    crate::planted::PlantedBug {
        number: 3010,
        instruction: Instruction::Xtn,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the 2 form clears the lower half",
    },
    crate::planted::PlantedBug {
        number: 3011,
        instruction: Instruction::SqxtunVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a negative element saturates as its absolute value",
    },
    crate::planted::PlantedBug {
        number: 3012,
        instruction: Instruction::SshrVectorImmediate,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a shift by the element size gives zero for a negative element",
    },
    crate::planted::PlantedBug {
        number: 3013,
        instruction: Instruction::UrsraVectorImmediate,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the destination is not added",
    },
    crate::planted::PlantedBug {
        number: 3014,
        instruction: Instruction::SriVectorImmediate,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a shift by the element size clears the destination",
    },
    crate::planted::PlantedBug {
        number: 3015,
        instruction: Instruction::SqshrnVectorImmediate,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "rounds as SQRSHRN",
    },
    crate::planted::PlantedBug {
        number: 3016,
        instruction: Instruction::Sshll,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the element is extended with zeros",
    },
    crate::planted::PlantedBug {
        number: 3017,
        instruction: Instruction::ClsVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the sign bit is counted too",
    },
    crate::planted::PlantedBug {
        number: 3018,
        instruction: Instruction::Rev32Vector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "reverses inside doublewords",
    },
    crate::planted::PlantedBug {
        number: 3019,
        instruction: Instruction::Uaddlv,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the sum wraps at the element size",
    },
    crate::planted::PlantedBug {
        number: 3020,
        instruction: Instruction::SmaxvScalarV,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "compares the elements unsigned",
    },
    crate::planted::PlantedBug {
        number: 3021,
        instruction: Instruction::TblVectorTwo,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "an index into the second register reads the first",
    },
    crate::planted::PlantedBug {
        number: 3022,
        instruction: Instruction::TbxVectorOne,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "an index past the table writes zero",
    },
    crate::planted::PlantedBug {
        number: 3023,
        instruction: Instruction::ExtVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the position is one byte further",
    },
    crate::planted::PlantedBug {
        number: 3024,
        instruction: Instruction::DupVectorElement,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the element one below the index",
    },
    crate::planted::PlantedBug {
        number: 3025,
        instruction: Instruction::SmovScalar32,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the element is extended with zeros",
    },
    crate::planted::PlantedBug {
        number: 3026,
        instruction: Instruction::InsVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the source index is imm4 whatever the element size",
    },
    crate::planted::PlantedBug {
        number: 3027,
        instruction: Instruction::MoviVectorSMsl,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the bits shifted in are zeros",
    },
    crate::planted::PlantedBug {
        number: 3028,
        instruction: Instruction::BicVectorImmediate32,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "sets the immediate's bits as ORR does",
    },
    crate::planted::PlantedBug {
        number: 3029,
        instruction: Instruction::FaddpVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "every pair is taken from the first source",
    },
    crate::planted::PlantedBug {
        number: 3030,
        instruction: Instruction::FmaxnmvScalarRegisterV32,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "only the lower half is reduced",
    },
    crate::planted::PlantedBug {
        number: 3031,
        instruction: Instruction::FmulxVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "an infinity times a zero is the default NaN",
    },
    crate::planted::PlantedBug {
        number: 3032,
        instruction: Instruction::FrecpsVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the first source is not negated",
    },
    crate::planted::PlantedBug {
        number: 3033,
        instruction: Instruction::FcmgeVectorRegisterZero,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a quiet NaN raises no Invalid Operation",
    },
    crate::planted::PlantedBug {
        number: 3034,
        instruction: Instruction::FacgtVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "compares the signed values",
    },
    crate::planted::PlantedBug {
        number: 3035,
        instruction: Instruction::FrecpeVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the estimate is not rounded",
    },
    crate::planted::PlantedBug {
        number: 3036,
        instruction: Instruction::FrsqrteVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the exponent's parity is taken the other way round",
    },
    crate::planted::PlantedBug {
        number: 3037,
        instruction: Instruction::FcvtzsVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "an out-of-range value raises no Invalid Operation",
    },
    crate::planted::PlantedBug {
        number: 3038,
        instruction: Instruction::ScvtfVectorRegister16,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the integer is read unsigned",
    },
    crate::planted::PlantedBug {
        number: 3039,
        instruction: Instruction::FcvtlVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the lower form reads the upper half",
    },
    crate::planted::PlantedBug {
        number: 3040,
        instruction: Instruction::FcvtxnVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "rounds to nearest instead of to odd",
    },
    crate::planted::PlantedBug {
        number: 3041,
        instruction: Instruction::FmlaVectorRegisterElement,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a single element's index leaves out L",
    },
    crate::planted::PlantedBug {
        number: 3042,
        instruction: Instruction::FmlsVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "negates the addend instead of the first source",
    },
    crate::planted::PlantedBug {
        number: 3043,
        instruction: Instruction::FcmlaAsimdsame2C,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a rotation of 90 degrees multiplies the real part of the first source",
    },
    crate::planted::PlantedBug {
        number: 3044,
        instruction: Instruction::FcaddAsimdsame2C,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the rotation is always 90 degrees",
    },
    crate::planted::PlantedBug {
        number: 3045,
        instruction: Instruction::FmlalVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "every form takes the upper lanes",
    },
    crate::planted::PlantedBug {
        number: 3046,
        instruction: Instruction::FcvtnVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the 2 form writes the lower half",
    },
    crate::planted::PlantedBug {
        number: 3047,
        instruction: Instruction::UrecpeVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "an element of 0x7FFFFFFF takes an estimate",
    },
    crate::planted::PlantedBug {
        number: 3048,
        instruction: Instruction::UrsqrteVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "an element of 0x3FFFFFFF takes an estimate",
    },
    crate::planted::PlantedBug {
        number: 3049,
        instruction: Instruction::SdotVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the products are unsigned",
    },
    crate::planted::PlantedBug {
        number: 3050,
        instruction: Instruction::UsmmlaVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the second matrix is read unsigned",
    },
    crate::planted::PlantedBug {
        number: 3051,
        instruction: Instruction::Bif,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "selects as BIT does",
    },
    crate::planted::PlantedBug {
        number: 3052,
        instruction: Instruction::SqabsVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the most negative element wraps",
    },
    crate::planted::PlantedBug {
        number: 3053,
        instruction: Instruction::SuqaddVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the source is read signed",
    },
    crate::planted::PlantedBug {
        number: 3054,
        instruction: Instruction::SadalpVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the destination is not added",
    },
    crate::planted::PlantedBug {
        number: 3055,
        instruction: Instruction::CntVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "counts the clear bits",
    },
    crate::planted::PlantedBug {
        number: 3056,
        instruction: Instruction::PmullAsimddiffL,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the 128-bit product keeps its low half",
    },
    crate::planted::PlantedBug {
        number: 3057,
        instruction: Instruction::SqrdmlahVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "no rounding constant",
    },
    crate::planted::PlantedBug {
        number: 3058,
        instruction: Instruction::ShllAsimdmiscS,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "shifts by one less than the element size",
    },
    crate::planted::PlantedBug {
        number: 3059,
        instruction: Instruction::FcvtzsVectorImmediateImmediate,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the fraction bits are immh:immb less the element size",
    },
    crate::planted::PlantedBug {
        number: 3060,
        instruction: Instruction::BfdotVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the sums round toward zero, not to odd",
    },
    crate::planted::PlantedBug {
        number: 3061,
        instruction: Instruction::BfcvtnVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "rounds toward zero whatever FPCR says",
    },
    crate::planted::PlantedBug {
        number: 3062,
        instruction: Instruction::BfmlalAsimdsame2F,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "BFMLALT takes the even lanes",
    },
    crate::planted::PlantedBug {
        number: 3063,
        instruction: Instruction::BfmmlaVector,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the second matrix is read by columns",
    },
    crate::planted::PlantedBug {
        number: 3064,
        instruction: Instruction::FmaxpScalarRegisterP16,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "the second lane is lane 2",
    },
    crate::planted::PlantedBug {
        number: 3065,
        instruction: Instruction::FabdVectorRegister,
        planted_by: crate::planted::PlantedBy::AdvancedSimd,
        what: "a NaN result keeps its sign",
    },
];
