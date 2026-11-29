//! The SVE and SVE2 integer instructions of `sve_remaining`, element by element as Arm's pseudocode loops over them (for
//! example [SQRDMLAH (indexed)](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/SQRDMLAH--indexed---Signed-saturating-rounding-doubling-multiply-add-high-to-accumulate--indexed--)).
//!
//! SVE's saturating instructions leave FPSR.QC alone.

use core::convert::Infallible;

use vstd::prelude::*;

use crate::cryptography::{CryptographyOperation, simulate_cryptography};
use crate::encoding::Field;
#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
use crate::planted::is as planted;
#[cfg(verus_keep_ghost)]
use crate::sve_remaining::fixed_bit;
use crate::sve_remaining::{
    IndexLayout, SIZE, VECTOR_BITS, ZD, ZM, ZN, is_active, read_lane, read_predicate, read_vector,
    saturate, to_integer, to_mask, write_lane,
};
use crate::{Exception, Instruction, Processor};

/// The size bit of an encoding whose elements are words or doublewords.
pub const SZ: Field = Field::new(22, 1);
/// The rotation of CMLA, SQRDCMLAH and CDOT.
pub const ROTATION: Field = Field::new(10, 2);
/// The rotation of CADD and SQCADD.
pub const ADD_ROTATION: Field = Field::new(10, 1);
/// tszh and tszl of a shift by an immediate, which give its element size.
pub const TSZH: Field = Field::new(22, 1);
pub const TSZL: Field = Field::new(19, 2);
/// The low bits of a shift by an immediate.
pub const IMM3: Field = Field::new(16, 3);
/// ADR's shift of its offsets.
pub const MSZ: Field = Field::new(10, 2);

vstd::prelude::verus! {

/// The element a multiply takes from its second source: the same element, or the one an index names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SecondElement {
    Vector,
    Indexed(IndexLayout),
}

/// What a multiply of elements of one size does with the product.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SameMultiply {
    /// MLA and MLS.
    Accumulate {
        subtract: bool,
    },
    Multiply,
    /// SQRDMLAH and SQRDMLSH: the destination above the doubled product, rounded to its high half and saturated.
    RoundingDoublingAccumulate {
        subtract: bool,
    },
    /// SQDMULH and SQRDMULH.
    DoublingHigh {
        rounding: bool,
    },
}

/// What a multiply of half-width elements into elements twice as wide does with the product.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LongMultiply {
    /// SMLALB and its forms.
    Accumulate {
        subtract: bool,
    },
    /// SMULLB and its forms.
    Multiply,
    /// SQDMLALB and its forms: the doubled product saturated, then the sum.
    SaturatingDoublingAccumulate {
        subtract: bool,
    },
    SaturatingDoubling,
}

/// How a narrowing shift or extract saturates its result.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Narrowing {
    /// The low half of the unsigned result: SHRN and RSHRN.
    Truncating,
    /// A signed source to a signed result.
    Signed,
    /// A signed source to an unsigned result.
    SignedToUnsigned,
    Unsigned,
}

/// What a bit permute does with each element.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BitPermute {
    Extract,
    Deposit,
    Group,
}

/// How ADR takes its offsets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AddressOffset {
    /// Elements of the size bit's size, the offset unsigned.
    Same,
    /// Doublewords, the offset the low word, signed or unsigned.
    LowWord { signed: bool },
}

/// One AES step of the cryptography module.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AesStep {
    Encrypt,
    Decrypt,
    MixColumns,
    InverseMixColumns,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemainingInteger {
    /// MLA, MLS, MUL, SQRDMLAH, SQRDMLSH, SQDMULH and SQRDMULH by element, and SQRDMLAH and SQRDMLSH of vectors.
    Multiply {
        operation: SameMultiply,
        second: SecondElement,
        bits: Option<u32>,
    },
    /// The long multiplies by element: the bottom (even) or top (odd) half-width elements of the first source.
    MultiplyLong {
        operation: LongMultiply,
        layout: IndexLayout,
        narrow_bits: u32,
        signed: bool,
        top: bool,
    },
    /// SDOT, UDOT, USDOT and SUDOT: each element plus the four products of the quarter-width elements in it.
    Dot {
        first_signed: bool,
        second_signed: bool,
        second: SecondElement,
        bits: Option<u32>,
    },
    /// CDOT: each element plus the complex products of the two pairs of quarter-width elements in it.
    ComplexDot {
        second: SecondElement,
        bits: Option<u32>,
    },
    /// CMLA and SQRDCMLAH, of vectors or by element.
    ComplexMultiplyAccumulate {
        saturating: bool,
        second: SecondElement,
        bits: Option<u32>,
    },
    /// SMMLA, USMMLA and UMMLA: a 2 by 8 matrix of bytes times an 8 by 2 one, added to a 2 by 2 one of words.
    MatrixMultiply {
        first_signed: bool,
        second_signed: bool,
    },
    /// SSHLLB, SSHLLT, USHLLB and USHLLT.
    ShiftLeftLong {
        signed: bool,
        top: bool,
    },
    /// The narrowing shifts right by an immediate.
    ShiftRightNarrow {
        narrowing: Narrowing,
        rounding: bool,
        top: bool,
    },
    /// SQXTNB and its forms.
    ExtractNarrow {
        narrowing: Narrowing,
        top: bool,
    },
    Address(AddressOffset),
    /// PMULLB and PMULLT of bytes into halfwords or words into doublewords.
    PolynomialMultiplyLong {
        top: bool,
    },
    BitPermute(BitPermute),
    /// ADCLB, ADCLT, SBCLB and SBCLT.
    LongCarry {
        subtract: bool,
        top: bool,
    },
    /// CADD and SQCADD.
    ComplexAdd {
        saturating: bool,
    },
    HistogramSegment,
    HistogramCount,
    Aes(AesStep),
    /// RAX1.
    RotateAndExclusiveOr,
}

} // verus!

/// The operation of each modeled integer instruction, none for every other instruction.
macro_rules! remaining_integer_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::MlaZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Accumulate { subtract: false },
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::MlaZZZI32 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Accumulate { subtract: false },
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::MlaZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Accumulate { subtract: false },
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::MlsZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Accumulate { subtract: true },
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::MlsZZZI32 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Accumulate { subtract: true },
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::MlsZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Accumulate { subtract: true },
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::MulZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Multiply,
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::MulZZZI32 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Multiply,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::MulZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::Multiply,
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::SqrdmlahZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: false },
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::SqrdmlahZZZI => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: false },
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::SqrdmlahZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: false },
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::SqrdmlshZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: true },
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::SqrdmlshZZZI => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: true },
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::SqrdmlshZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: true },
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::SqdmulhZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::DoublingHigh { rounding: false },
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::SqdmulhZZZI => Some(RemainingInteger::Multiply {
                operation: SameMultiply::DoublingHigh { rounding: false },
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::SqdmulhZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::DoublingHigh { rounding: false },
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::SqrdmulhZZZI16 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::DoublingHigh { rounding: true },
                second: SecondElement::Indexed(IndexLayout::HighThree),
                bits: Some(16),
            }),
            Instruction::SqrdmulhZZZI => Some(RemainingInteger::Multiply {
                operation: SameMultiply::DoublingHigh { rounding: true },
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::SqrdmulhZZZI64 => Some(RemainingInteger::Multiply {
                operation: SameMultiply::DoublingHigh { rounding: true },
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::SqrdmlahZZZ => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: false },
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::SqrdmlshZZZ => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: true },
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::SmlalbZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: false,
            }),
            Instruction::SmlalbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: false,
            }),
            Instruction::SmlaltZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: true,
            }),
            Instruction::SmlaltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: true,
            }),
            Instruction::SmlslbZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: false,
            }),
            Instruction::SmlslbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: false,
            }),
            Instruction::SmlsltZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: true,
            }),
            Instruction::SmlsltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: true,
            }),
            Instruction::UmlalbZZZI32 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: false,
                top: false,
            }),
            Instruction::UmlalbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: false,
                top: false,
            }),
            Instruction::UmlaltZZZI32 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: false,
                top: true,
            }),
            Instruction::UmlaltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: false },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: false,
                top: true,
            }),
            Instruction::UmlslbZZZI32 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: false,
                top: false,
            }),
            Instruction::UmlslbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: false,
                top: false,
            }),
            Instruction::UmlsltZZZI32 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: false,
                top: true,
            }),
            Instruction::UmlsltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Accumulate { subtract: true },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: false,
                top: true,
            }),
            Instruction::SmullbZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: false,
            }),
            Instruction::SmullbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: false,
            }),
            Instruction::SmulltZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: true,
            }),
            Instruction::SmulltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: true,
            }),
            Instruction::UmullbZZZI32 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: false,
                top: false,
            }),
            Instruction::UmullbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: false,
                top: false,
            }),
            Instruction::UmulltZZZI32 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: false,
                top: true,
            }),
            Instruction::UmulltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::Multiply,
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: false,
                top: true,
            }),
            Instruction::SqdmlalbZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: false },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: false,
            }),
            Instruction::SqdmlalbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: false },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: false,
            }),
            Instruction::SqdmlaltZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: false },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: true,
            }),
            Instruction::SqdmlaltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: false },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: true,
            }),
            Instruction::SqdmlslbZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: true },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: false,
            }),
            Instruction::SqdmlslbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: true },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: false,
            }),
            Instruction::SqdmlsltZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: true },
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: true,
            }),
            Instruction::SqdmlsltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoublingAccumulate { subtract: true },
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: true,
            }),
            Instruction::SqdmullbZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoubling,
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: false,
            }),
            Instruction::SqdmullbZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoubling,
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: false,
            }),
            Instruction::SqdmulltZZZI => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoubling,
                layout: IndexLayout::LongThree,
                narrow_bits: 16,
                signed: true,
                top: true,
            }),
            Instruction::SqdmulltZZZI64 => Some(RemainingInteger::MultiplyLong {
                operation: LongMultiply::SaturatingDoubling,
                layout: IndexLayout::LongTwo,
                narrow_bits: 32,
                signed: true,
                top: true,
            }),
            Instruction::SdotZZZ => Some(RemainingInteger::Dot {
                first_signed: true,
                second_signed: true,
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::UdotZZZ => Some(RemainingInteger::Dot {
                first_signed: false,
                second_signed: false,
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::UsdotZZZ => Some(RemainingInteger::Dot {
                first_signed: false,
                second_signed: true,
                second: SecondElement::Vector,
                bits: Some(32),
            }),
            Instruction::SdotZZZIBtoS => Some(RemainingInteger::Dot {
                first_signed: true,
                second_signed: true,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::SdotZZZIHtoD => Some(RemainingInteger::Dot {
                first_signed: true,
                second_signed: true,
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::UdotZZZIBtoS => Some(RemainingInteger::Dot {
                first_signed: false,
                second_signed: false,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::UdotZZZIHtoD => Some(RemainingInteger::Dot {
                first_signed: false,
                second_signed: false,
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::UsdotZZZI => Some(RemainingInteger::Dot {
                first_signed: false,
                second_signed: true,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::SudotZZZI => Some(RemainingInteger::Dot {
                first_signed: true,
                second_signed: false,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::CdotZZZ => Some(RemainingInteger::ComplexDot {
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::CdotZZZI32 => Some(RemainingInteger::ComplexDot {
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32),
            }),
            Instruction::CdotZZZI64 => Some(RemainingInteger::ComplexDot {
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(64),
            }),
            Instruction::CmlaZZZ => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating: false,
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::CmlaZZZI16 => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating: false,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(16),
            }),
            Instruction::CmlaZZZI32 => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating: false,
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(32),
            }),
            Instruction::SqrdcmlahZZZ => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating: true,
                second: SecondElement::Vector,
                bits: None,
            }),
            Instruction::SqrdcmlahZZZI16 => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating: true,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(16),
            }),
            Instruction::SqrdcmlahZZZI => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating: true,
                second: SecondElement::Indexed(IndexLayout::One),
                bits: Some(32),
            }),
            Instruction::SmmlaZZZ => Some(RemainingInteger::MatrixMultiply {
                first_signed: true,
                second_signed: true,
            }),
            Instruction::UsmmlaZZZ => Some(RemainingInteger::MatrixMultiply {
                first_signed: false,
                second_signed: true,
            }),
            Instruction::UmmlaZZZ => Some(RemainingInteger::MatrixMultiply {
                first_signed: false,
                second_signed: false,
            }),
            Instruction::Sshllb => Some(RemainingInteger::ShiftLeftLong {
                signed: true,
                top: false,
            }),
            Instruction::Sshllt => Some(RemainingInteger::ShiftLeftLong {
                signed: true,
                top: true,
            }),
            Instruction::Ushllb => Some(RemainingInteger::ShiftLeftLong {
                signed: false,
                top: false,
            }),
            Instruction::Ushllt => Some(RemainingInteger::ShiftLeftLong {
                signed: false,
                top: true,
            }),
            Instruction::Shrnb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Truncating,
                rounding: false,
                top: false,
            }),
            Instruction::Shrnt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Truncating,
                rounding: false,
                top: true,
            }),
            Instruction::Rshrnb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Truncating,
                rounding: true,
                top: false,
            }),
            Instruction::Rshrnt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Truncating,
                rounding: true,
                top: true,
            }),
            Instruction::Sqshrnb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Signed,
                rounding: false,
                top: false,
            }),
            Instruction::Sqshrnt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Signed,
                rounding: false,
                top: true,
            }),
            Instruction::Sqrshrnb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Signed,
                rounding: true,
                top: false,
            }),
            Instruction::Sqrshrnt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Signed,
                rounding: true,
                top: true,
            }),
            Instruction::Sqshrunb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::SignedToUnsigned,
                rounding: false,
                top: false,
            }),
            Instruction::Sqshrunt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::SignedToUnsigned,
                rounding: false,
                top: true,
            }),
            Instruction::Sqrshrunb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::SignedToUnsigned,
                rounding: true,
                top: false,
            }),
            Instruction::Sqrshrunt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::SignedToUnsigned,
                rounding: true,
                top: true,
            }),
            Instruction::Uqshrnb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Unsigned,
                rounding: false,
                top: false,
            }),
            Instruction::Uqshrnt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Unsigned,
                rounding: false,
                top: true,
            }),
            Instruction::Uqrshrnb => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Unsigned,
                rounding: true,
                top: false,
            }),
            Instruction::Uqrshrnt => Some(RemainingInteger::ShiftRightNarrow {
                narrowing: Narrowing::Unsigned,
                rounding: true,
                top: true,
            }),
            Instruction::Sqxtnb => Some(RemainingInteger::ExtractNarrow {
                narrowing: Narrowing::Signed,
                top: false,
            }),
            Instruction::Sqxtnt => Some(RemainingInteger::ExtractNarrow {
                narrowing: Narrowing::Signed,
                top: true,
            }),
            Instruction::Sqxtunb => Some(RemainingInteger::ExtractNarrow {
                narrowing: Narrowing::SignedToUnsigned,
                top: false,
            }),
            Instruction::Sqxtunt => Some(RemainingInteger::ExtractNarrow {
                narrowing: Narrowing::SignedToUnsigned,
                top: true,
            }),
            Instruction::Uqxtnb => Some(RemainingInteger::ExtractNarrow {
                narrowing: Narrowing::Unsigned,
                top: false,
            }),
            Instruction::Uqxtnt => Some(RemainingInteger::ExtractNarrow {
                narrowing: Narrowing::Unsigned,
                top: true,
            }),
            Instruction::AdrZAzSdSameScaled => Some(RemainingInteger::Address(AddressOffset::Same)),
            Instruction::AdrZAzDS32Scaled => {
                Some(RemainingInteger::Address(AddressOffset::LowWord {
                    signed: true,
                }))
            }
            Instruction::AdrZAzDU32Scaled => {
                Some(RemainingInteger::Address(AddressOffset::LowWord {
                    signed: false,
                }))
            }
            Instruction::PmullbZZZ => Some(RemainingInteger::PolynomialMultiplyLong { top: false }),
            Instruction::PmulltZZZ => Some(RemainingInteger::PolynomialMultiplyLong { top: true }),
            Instruction::Bext => Some(RemainingInteger::BitPermute(BitPermute::Extract)),
            Instruction::Bdep => Some(RemainingInteger::BitPermute(BitPermute::Deposit)),
            Instruction::Bgrp => Some(RemainingInteger::BitPermute(BitPermute::Group)),
            Instruction::Adclb => Some(RemainingInteger::LongCarry {
                subtract: false,
                top: false,
            }),
            Instruction::Adclt => Some(RemainingInteger::LongCarry {
                subtract: false,
                top: true,
            }),
            Instruction::Sbclb => Some(RemainingInteger::LongCarry {
                subtract: true,
                top: false,
            }),
            Instruction::Sbclt => Some(RemainingInteger::LongCarry {
                subtract: true,
                top: true,
            }),
            Instruction::Cadd => Some(RemainingInteger::ComplexAdd { saturating: false }),
            Instruction::Sqcadd => Some(RemainingInteger::ComplexAdd { saturating: true }),
            Instruction::Histseg => Some(RemainingInteger::HistogramSegment),
            Instruction::Histcnt => Some(RemainingInteger::HistogramCount),
            Instruction::AeseZZZ8 => Some(RemainingInteger::Aes(AesStep::Encrypt)),
            Instruction::AesdZZZ8 => Some(RemainingInteger::Aes(AesStep::Decrypt)),
            Instruction::AesmcZZ8 => Some(RemainingInteger::Aes(AesStep::MixColumns)),
            Instruction::AesimcZZ8 => Some(RemainingInteger::Aes(AesStep::InverseMixColumns)),
            Instruction::Rax1ZZZ64 => Some(RemainingInteger::RotateAndExclusiveOr),
            _ => None,
        }
    };
}

verus! {

/// Where a multiply (indexed) of elements of one size keeps its index, by size<23:22>: 0x halfwords (i3h<22>,
/// i3l<20:19>), 10 words (i2<20:19>) and 11 doublewords (i1<20>); and the element bits.
pub open spec fn same_size_index(fixed: FixedBits) -> Option<(IndexLayout, u32)> {
    if fixed.holds(23, 23, 0) {
        Some((IndexLayout::HighThree, 16u32))
    } else if fixed.holds(23, 22, 0b10) {
        Some((IndexLayout::Two, 32u32))
    } else if fixed.holds(23, 22, 0b11) {
        Some((IndexLayout::One, 64u32))
    } else {
        None
    }
}

/// Where a dot or complex form (indexed) keeps its index, by size<23:22>: 10 i2<20:19>, 11 i1<20>; and the element bits
/// of each, given.
pub open spec fn paired_index(fixed: FixedBits, smaller: u32, larger: u32) -> Option<(IndexLayout, u32)> {
    if fixed.holds(23, 22, 0b10) {
        Some((IndexLayout::Two, smaller))
    } else if fixed.holds(23, 22, 0b11) {
        Some((IndexLayout::One, larger))
    } else {
        None
    }
}

/// A multiply (indexed) of elements of one size.
pub open spec fn same_size_multiply(fixed: FixedBits, operation: SameMultiply) -> Option<RemainingInteger> {
    match same_size_index(fixed) {
        Some((layout, bits)) => Some(
            RemainingInteger::Multiply { operation, second: SecondElement::Indexed(layout), bits: Some(bits) },
        ),
        None => None,
    }
}

/// A long multiply (indexed), by size<23:22>: 10 halfwords into words (i3h<20:19>, i3l<11>, Zm<18:16>), 11 words into
/// doublewords (i2h<20>, i2l<11>, Zm<19:16>).
pub open spec fn long_multiply(fixed: FixedBits, operation: LongMultiply, signed: bool, top: bool) -> Option<RemainingInteger> {
    if fixed.holds(23, 22, 0b10) {
        Some(RemainingInteger::MultiplyLong { operation, layout: IndexLayout::LongThree, narrow_bits: 16u32, signed, top })
    } else if fixed.holds(23, 22, 0b11) {
        Some(RemainingInteger::MultiplyLong { operation, layout: IndexLayout::LongTwo, narrow_bits: 32u32, signed, top })
    } else {
        None
    }
}

/// SVE Multiply - Indexed, 01000100<31:24>, size<23:22>, 1<21>, by op0<15:10>: integer dot product (00000, U<10>), SVE2
/// integer multiply-add (00001, S<10>), saturating multiply-add high (00010, S<10>), mixed sign dot product (00011,
/// U<10>, size 10), saturating multiply-add long (001, S<12>, T<10>), complex integer dot product (0100), complex integer
/// multiply-add (011, op<12>), integer multiply-add long (10, S<13>, U<12>, T<10>), integer multiply long (110, U<12>,
/// T<10>), saturating multiply long (1110, T<10>), saturating multiply high (11110, R<10>) and integer multiply (111110).
pub open spec fn decoded_indexed(fixed: FixedBits) -> Option<RemainingInteger> {
    let (b13, b12, b10) = (fixed_bit(fixed, 13), fixed_bit(fixed, 12), fixed_bit(fixed, 10));
    if fixed.holds(15, 11, 0b00000) {
        match (b10, paired_index(fixed, 32u32, 64u32)) {
            (Some(u), Some((layout, bits))) => Some(RemainingInteger::Dot {
                first_signed: !u,
                second_signed: !u,
                second: SecondElement::Indexed(layout),
                bits: Some(bits),
            }),
            _ => None,
        }
    } else if fixed.holds(15, 11, 0b00001) {
        match b10 {
            Some(s) => same_size_multiply(fixed, SameMultiply::Accumulate { subtract: s }),
            None => None,
        }
    } else if fixed.holds(15, 11, 0b00010) {
        match b10 {
            Some(s) => same_size_multiply(fixed, SameMultiply::RoundingDoublingAccumulate { subtract: s }),
            None => None,
        }
    } else if fixed.holds(15, 11, 0b00011) && fixed.holds(23, 22, 0b10) {
        // USDOT (U 0): the first source unsigned, the second signed; SUDOT (U 1) the other way round.
        match b10 {
            Some(u) => Some(RemainingInteger::Dot {
                first_signed: u,
                second_signed: !u,
                second: SecondElement::Indexed(IndexLayout::Two),
                bits: Some(32u32),
            }),
            None => None,
        }
    } else if fixed.holds(15, 13, 0b001) {
        match (b12, b10) {
            (Some(s), Some(t)) => long_multiply(
                fixed,
                LongMultiply::SaturatingDoublingAccumulate { subtract: s },
                true,
                t,
            ),
            _ => None,
        }
    } else if fixed.holds(15, 12, 0b0100) {
        match paired_index(fixed, 32u32, 64u32) {
            Some((layout, bits)) => Some(
                RemainingInteger::ComplexDot { second: SecondElement::Indexed(layout), bits: Some(bits) },
            ),
            None => None,
        }
    } else if fixed.holds(15, 13, 0b011) {
        match (b12, paired_index(fixed, 16u32, 32u32)) {
            (Some(saturating), Some((layout, bits))) => Some(RemainingInteger::ComplexMultiplyAccumulate {
                saturating,
                second: SecondElement::Indexed(layout),
                bits: Some(bits),
            }),
            _ => None,
        }
    } else if fixed.holds(15, 14, 0b10) {
        match (b13, b12, b10) {
            (Some(s), Some(u), Some(t)) => long_multiply(fixed, LongMultiply::Accumulate { subtract: s }, !u, t),
            _ => None,
        }
    } else if fixed.holds(15, 13, 0b110) {
        match (b12, b10) {
            (Some(u), Some(t)) => long_multiply(fixed, LongMultiply::Multiply, !u, t),
            _ => None,
        }
    } else if fixed.holds(15, 12, 0b1110) {
        match b10 {
            Some(t) => long_multiply(fixed, LongMultiply::SaturatingDoubling, true, t),
            None => None,
        }
    } else if fixed.holds(15, 11, 0b11110) {
        match b10 {
            Some(r) => same_size_multiply(fixed, SameMultiply::DoublingHigh { rounding: r }),
            None => None,
        }
    } else if fixed.holds(15, 10, 0b111110) {
        same_size_multiply(fixed, SameMultiply::Multiply)
    } else {
        None
    }
}

/// 01000100<31:24> with 0<21>, by bits<15:10>: integer dot product (00000, U<10>, size 1x), complex integer dot product
/// (0001), complex integer multiply-add (001, op<12>), saturating multiply-add high (01110, S<10>) and mixed sign dot
/// product (011110, size 10).
pub open spec fn decoded_unindexed(fixed: FixedBits) -> Option<RemainingInteger> {
    if fixed.holds(15, 11, 0b00000) && fixed.holds(23, 23, 1) {
        match fixed_bit(fixed, 10) {
            Some(u) => Some(RemainingInteger::Dot {
                first_signed: !u,
                second_signed: !u,
                second: SecondElement::Vector,
                bits: None,
            }),
            None => None,
        }
    } else if fixed.holds(15, 12, 0b0001) {
        Some(RemainingInteger::ComplexDot { second: SecondElement::Vector, bits: None })
    } else if fixed.holds(15, 13, 0b001) {
        match fixed_bit(fixed, 12) {
            Some(saturating) => Some(
                RemainingInteger::ComplexMultiplyAccumulate { saturating, second: SecondElement::Vector, bits: None },
            ),
            None => None,
        }
    } else if fixed.holds(15, 11, 0b01110) {
        match fixed_bit(fixed, 10) {
            Some(s) => Some(RemainingInteger::Multiply {
                operation: SameMultiply::RoundingDoublingAccumulate { subtract: s },
                second: SecondElement::Vector,
                bits: None,
            }),
            None => None,
        }
    } else if fixed.holds(15, 10, 0b011110) && fixed.holds(23, 22, 0b10) {
        Some(RemainingInteger::Dot {
            first_signed: false,
            second_signed: true,
            second: SecondElement::Vector,
            bits: Some(32u32),
        })
    } else {
        None
    }
}

/// The narrowing of a shift right narrow by op<13> and U<12>: SQSHRUN (0, 0), SHRN (0, 1), SQSHRN (1, 0), UQSHRN (1, 1).
pub open spec fn shift_narrowing(op_u: nat) -> Narrowing {
    if op_u == 0 {
        Narrowing::SignedToUnsigned
    } else if op_u == 1 {
        Narrowing::Truncating
    } else if op_u == 2 {
        Narrowing::Signed
    } else {
        Narrowing::Unsigned
    }
}

/// 01000101<31:24> with 0<21>, by bits<15:10>: polynomial multiply long (01101, T<10>; size 00 is PMULLB's 128-bit form,
/// of `scalable`), integer matrix multiply (100110, uns<23:22>), bitwise shift left long (1010, U<11>, T<10>, 0<23>), bit
/// permute (1011, opc<11:10>), add/subtract long with carry (11010, S<23>, T<10>) and complex integer add (11011,
/// 0000<20:17>, op<16>).
pub open spec fn decoded_sve2_low(fixed: FixedBits) -> Option<RemainingInteger> {
    let b10 = fixed_bit(fixed, 10);
    if fixed.holds(15, 11, 0b01101) && !fixed.holds(23, 22, 0) {
        match b10 {
            Some(top) => Some(RemainingInteger::PolynomialMultiplyLong { top }),
            None => None,
        }
    } else if fixed.holds(15, 10, 0b100110) {
        // SMMLA (00), USMMLA (10), UMMLA (11).
        if fixed.holds(23, 22, 0b00) {
            Some(RemainingInteger::MatrixMultiply { first_signed: true, second_signed: true })
        } else if fixed.holds(23, 22, 0b10) {
            Some(RemainingInteger::MatrixMultiply { first_signed: false, second_signed: true })
        } else if fixed.holds(23, 22, 0b11) {
            Some(RemainingInteger::MatrixMultiply { first_signed: false, second_signed: false })
        } else {
            None
        }
    } else if fixed.holds(15, 12, 0b1010) && fixed.holds(23, 23, 0) {
        match (fixed_bit(fixed, 11), b10) {
            (Some(u), Some(top)) => Some(RemainingInteger::ShiftLeftLong { signed: !u, top }),
            _ => None,
        }
    } else if fixed.holds(15, 12, 0b1011) {
        if fixed.holds(11, 10, 0b00) {
            Some(RemainingInteger::BitPermute(BitPermute::Extract))
        } else if fixed.holds(11, 10, 0b01) {
            Some(RemainingInteger::BitPermute(BitPermute::Deposit))
        } else if fixed.holds(11, 10, 0b10) {
            Some(RemainingInteger::BitPermute(BitPermute::Group))
        } else {
            None
        }
    } else if fixed.holds(15, 11, 0b11010) {
        match (fixed_bit(fixed, 23), b10) {
            (Some(subtract), Some(top)) => Some(RemainingInteger::LongCarry { subtract, top }),
            _ => None,
        }
    } else if fixed.holds(15, 11, 0b11011) && fixed.holds(20, 17, 0) {
        match fixed_bit(fixed, 16) {
            Some(saturating) => Some(RemainingInteger::ComplexAdd { saturating }),
            None => None,
        }
    } else {
        None
    }
}

/// 01000101<31:24> with 1<21>, by bits<15:10>: bitwise shift right narrow (00, op<13>, U<12>, R<11>, T<10>, 0<23>),
/// saturating extract narrow (010, opc<12:11>, T<10>, 0<23>, 000<18:16>), histogram segments (101000, size 00), histogram
/// count (110), AES (11100 with size 00: AESE and AESD by op<10> with 00010<20:16>, AESMC and AESIMC by op<10> with
/// 00000<20:16> and 00000<9:5>) and RAX1 (111101, size 00).
pub open spec fn decoded_sve2_high(fixed: FixedBits) -> Option<RemainingInteger> {
    let b10 = fixed_bit(fixed, 10);
    if fixed.holds(15, 14, 0b00) && fixed.holds(23, 23, 0) {
        match (fixed.field(13, 12), fixed_bit(fixed, 11), b10) {
            (Some(op_u), Some(rounding), Some(top)) => Some(
                RemainingInteger::ShiftRightNarrow { narrowing: shift_narrowing(op_u), rounding, top },
            ),
            _ => None,
        }
    } else if fixed.holds(15, 13, 0b010) && fixed.holds(23, 23, 0) && fixed.holds(18, 16, 0) {
        // SQXTN (00), UQXTN (01), SQXTUN (10).
        let narrowing = if fixed.holds(12, 11, 0b00) {
            Some(Narrowing::Signed)
        } else if fixed.holds(12, 11, 0b01) {
            Some(Narrowing::Unsigned)
        } else if fixed.holds(12, 11, 0b10) {
            Some(Narrowing::SignedToUnsigned)
        } else {
            None
        };
        match (narrowing, b10) {
            (Some(narrowing), Some(top)) => Some(RemainingInteger::ExtractNarrow { narrowing, top }),
            _ => None,
        }
    } else if fixed.holds(15, 10, 0b101000) && fixed.holds(23, 22, 0) {
        Some(RemainingInteger::HistogramSegment)
    } else if fixed.holds(15, 13, 0b110) {
        Some(RemainingInteger::HistogramCount)
    } else if fixed.holds(15, 11, 0b11100) && fixed.holds(23, 22, 0) && fixed.holds(20, 16, 0b00010) {
        match b10 {
            Some(decrypt) => Some(RemainingInteger::Aes(if decrypt { AesStep::Decrypt } else { AesStep::Encrypt })),
            None => None,
        }
    } else if fixed.holds(15, 11, 0b11100) && fixed.holds(23, 22, 0) && fixed.holds(20, 16, 0) && fixed.holds(9, 5, 0) {
        match b10 {
            Some(inverse) => Some(
                RemainingInteger::Aes(if inverse { AesStep::InverseMixColumns } else { AesStep::MixColumns }),
            ),
            None => None,
        }
    } else if fixed.holds(15, 10, 0b111101) && fixed.holds(23, 22, 0) {
        Some(RemainingInteger::RotateAndExclusiveOr)
    } else {
        None
    }
}

/// The operation Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s SVE classes this
/// module models, none for an encoding of no operation this module models. ADR is 00000100<31:24>, opc<23:22>, 1<21>,
/// 1010<15:12>: SXTW (00), UXTW (01) and the same size (1x).
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_remaining_integer(fixed: FixedBits) -> Option<RemainingInteger> {
    if fixed.holds(31, 24, 0b0100_0100) && fixed.holds(21, 21, 1) {
        decoded_indexed(fixed)
    } else if fixed.holds(31, 24, 0b0100_0100) && fixed.holds(21, 21, 0) {
        decoded_unindexed(fixed)
    } else if fixed.holds(31, 24, 0b0100_0101) && fixed.holds(21, 21, 0) {
        decoded_sve2_low(fixed)
    } else if fixed.holds(31, 24, 0b0100_0101) && fixed.holds(21, 21, 1) {
        decoded_sve2_high(fixed)
    } else if fixed.holds(31, 24, 0b0000_0100) && fixed.holds(21, 21, 1) && fixed.holds(15, 12, 0b1010) {
        if fixed.holds(23, 23, 1) {
            Some(RemainingInteger::Address(AddressOffset::Same))
        } else {
            match (fixed_bit(fixed, 23), fixed_bit(fixed, 22)) {
                (Some(_), Some(unsigned)) => Some(RemainingInteger::Address(AddressOffset::LowWord { signed: !unsigned })),
                _ => None,
            }
        }
    } else {
        None
    }
}

/// Whether the table gives the instruction the operation Arm's decode gives its fixed bits.
spec fn is_integer_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| remaining_integer_table!(instruction) == decoded_remaining_integer(fixed)
}

/// The table gives every instruction the operation Arm's decode gives its fixed bits: Verus's interpreter evaluates both
/// for every listed variant with its fixed bits.
proof fn lemma_remaining_integer_table(instruction: Instruction<Infallible>)
    ensures
        remaining_integer_table!(instruction) == decoded_remaining_integer(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_integer_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_integer_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_integer_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_integer_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_integer_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_integer_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_integer_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_integer_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_integer_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_integer_decoded())) by (compute_only);
    }
    assert(is_integer_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_remaining_integer(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_integer_decoded(), instruction);
    }
}

/// The operation of each modeled integer instruction, none for every other instruction.
pub const fn to_remaining_integer(instruction: Instruction<Infallible>) -> (operation: Option<RemainingInteger>)
    ensures
        operation == decoded_remaining_integer(fixed_bits(instruction)),
{
    proof {
        lemma_remaining_integer_table(instruction);
    }
    remaining_integer_table!(instruction)
}

} // verus!

/// The bits of the size field's elements: a byte shifted left by it.
fn read_size_bits(word: u32) -> u32 {
    u8::BITS << SIZE.read(word)
}

/// The tsize of a shift by an immediate, tszh:tszl.
pub fn read_tsize(word: u32) -> u32 {
    (TSZH.read(word) << TSZL.width) | TSZL.read(word)
}

/// The narrower element size of a shift by an immediate in bits, eight shifted left by tsize's highest set bit; none
/// where tsize is zero.
pub fn to_shift_narrow_bits(word: u32) -> Option<u32> {
    let tsize = read_tsize(word);
    (tsize != 0).then(|| u8::BITS << (u32::BITS - 1 - tsize.leading_zeros()))
}

/// The size of the elements the operation computes in bits (the wider for a long or narrowing form); none where the
/// word is unallocated.
pub fn to_integer_bits(operation: RemainingInteger, word: u32) -> Option<u32> {
    use RemainingInteger as R;
    match operation {
        R::Multiply {
            bits: Some(bits), ..
        }
        | R::Dot {
            bits: Some(bits), ..
        }
        | R::ComplexDot {
            bits: Some(bits), ..
        }
        | R::ComplexMultiplyAccumulate {
            bits: Some(bits), ..
        } => Some(bits),
        R::Multiply { bits: None, .. } | R::ComplexMultiplyAccumulate { bits: None, .. } => {
            Some(read_size_bits(word))
        }
        // The size bit beside a size<1> of one: words or doublewords.
        R::Dot { bits: None, .. } => Some(u32::BITS << SZ.read(word)),
        // A size of 0x is unallocated.
        R::ComplexDot { bits: None, .. } | R::HistogramCount => {
            (SIZE.read(word) >= 2).then(|| read_size_bits(word))
        }
        R::MultiplyLong { narrow_bits, .. } => Some(2 * narrow_bits),
        R::MatrixMultiply { .. } => Some(u32::BITS),
        R::ShiftLeftLong { .. } | R::ShiftRightNarrow { .. } => {
            to_shift_narrow_bits(word).map(|bits| 2 * bits)
        }
        R::ExtractNarrow { .. } => match read_tsize(word) {
            0b001 => Some(u16::BITS),
            0b010 => Some(u32::BITS),
            0b100 => Some(u64::BITS),
            _ => None,
        },
        R::Address(AddressOffset::Same) | R::LongCarry { .. } => Some(u32::BITS << SZ.read(word)),
        R::Address(AddressOffset::LowWord { .. }) | R::RotateAndExclusiveOr => Some(u64::BITS),
        // Size 01 gives halfwords of bytes and 11 doublewords of words; 10 is unallocated, and 00 is PMULLB's 128-bit
        // form, an encoding of its own.
        R::PolynomialMultiplyLong { .. } => match SIZE.read(word) {
            0b01 => Some(u16::BITS),
            0b11 => Some(u64::BITS),
            _ => None,
        },
        R::BitPermute(_) | R::ComplexAdd { .. } => Some(read_size_bits(word)),
        R::HistogramSegment | R::Aes(_) => Some(u8::BITS),
    }
}

/// Applies the operation to the registers the word names; changes nothing where it returns an exception.
pub fn simulate_remaining_integer<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: RemainingInteger,
) -> Result<(), Exception> {
    use RemainingInteger as R;
    let Some(bits) = to_integer_bits(operation, word) else {
        return Err(Exception::UndefinedInstruction);
    };
    let n = read_vector(processor, word, ZN);
    let m = read_vector(processor, word, ZM);
    let d = read_vector(processor, word, ZD);
    let lanes = VECTOR_BITS / bits;
    let result = match operation {
        R::Multiply {
            operation, second, ..
        } => {
            let (second_register, index) = read_second(processor, word, second, m);
            let mut result = 0;
            for lane in 0..lanes {
                let first = read_lane(n, lane, bits);
                let second = read_lane(second_register, index.unwrap_or(lane), bits);
                let addend = read_lane(d, lane, bits);
                write_lane(
                    &mut result,
                    lane,
                    bits,
                    multiply_same(operation, first, second, addend, bits),
                );
            }
            result
        }
        R::MultiplyLong {
            operation,
            layout,
            narrow_bits,
            signed,
            top,
        } => {
            let element = read_lane(
                layout.read_register(processor, word),
                layout.read_index(word),
                narrow_bits,
            );
            let mut result = 0;
            for lane in 0..lanes {
                let taken = 2 * lane + u32::from(top != planted(3201));
                let first = to_integer(read_lane(n, taken, narrow_bits), narrow_bits, signed);
                let second = to_integer(element, narrow_bits, signed);
                let addend = to_integer(read_lane(d, lane, bits), bits, true);
                write_lane(
                    &mut result,
                    lane,
                    bits,
                    multiply_long(operation, first, second, addend, bits),
                );
            }
            result
        }
        R::Dot {
            first_signed,
            second_signed,
            second,
            ..
        } => {
            let (second_register, index) = read_second(processor, word, second, m);
            let quarter = bits / 4;
            let mut result = 0;
            for lane in 0..lanes {
                let pair = index.unwrap_or(lane);
                let mut sum = read_lane(d, lane, bits) as i128;
                for place in 0..4 {
                    let first = to_integer(
                        read_lane(n, 4 * lane + place, quarter),
                        quarter,
                        first_signed,
                    );
                    let second_signed = second_signed != (planted(3202) && !first_signed);
                    let second = to_integer(
                        read_lane(second_register, 4 * pair + place, quarter),
                        quarter,
                        second_signed,
                    );
                    sum = sum.wrapping_add(first * second);
                }
                write_lane(&mut result, lane, bits, sum as u128);
            }
            result
        }
        R::ComplexDot { second, .. } => {
            let (second_register, index) = read_second(processor, word, second, m);
            let rotation = ROTATION.read(word);
            let first_part = rotation & 1;
            let subtracts = rotation & 1 == rotation >> 1;
            let quarter = bits / 4;
            let mut result = 0;
            for lane in 0..lanes {
                let pair = index.unwrap_or(lane);
                let mut sum = read_lane(d, lane, bits) as i128;
                for half in 0..2 {
                    let element = |vector: u128, base: u32, place: u32| {
                        to_integer(
                            read_lane(vector, 4 * base + 2 * half + place, quarter),
                            quarter,
                            true,
                        )
                    };
                    let real_part = element(n, lane, 0);
                    let imaginary = element(n, lane, 1);
                    let second_a = element(second_register, pair, first_part);
                    let second_b = element(second_register, pair, 1 - first_part);
                    sum = if subtracts && !planted(3203) {
                        sum.wrapping_add(real_part * second_a)
                            .wrapping_sub(imaginary * second_b)
                    } else {
                        sum.wrapping_add(real_part * second_a)
                            .wrapping_add(imaginary * second_b)
                    };
                }
                write_lane(&mut result, lane, bits, sum as u128);
            }
            result
        }
        R::ComplexMultiplyAccumulate {
            saturating, second, ..
        } => {
            let (second_register, index) = read_second(processor, word, second, m);
            let rotation = ROTATION.read(word);
            let first_part = rotation & 1;
            let subtract_real = (rotation & 1) != (rotation >> 1);
            let subtract_imaginary = rotation >> 1 == 1;
            let mut result = 0;
            for pair in 0..lanes / 2 {
                let other = index.unwrap_or(pair);
                let first = to_integer(read_lane(n, 2 * pair + first_part, bits), bits, true);
                let second_a = to_integer(
                    read_lane(second_register, 2 * other + first_part, bits),
                    bits,
                    true,
                );
                let second_b = to_integer(
                    read_lane(second_register, 2 * other + 1 - first_part, bits),
                    bits,
                    true,
                );
                let products = [first * second_a, first * second_b];
                let subtracts = [subtract_real, subtract_imaginary != planted(3204)];
                for part in 0..2 {
                    let addend = read_lane(d, 2 * pair + part, bits);
                    let product = if subtracts[part as usize] {
                        -products[part as usize]
                    } else {
                        products[part as usize]
                    };
                    let value = if saturating {
                        let addend = to_integer(addend, bits, true);
                        saturate(addend + round_high(product, bits), bits, true)
                    } else {
                        (addend as i128).wrapping_add(product) as u128
                    };
                    write_lane(&mut result, 2 * pair + part, bits, value);
                }
            }
            result
        }
        R::MatrixMultiply {
            first_signed,
            second_signed,
        } => {
            let mut result = 0;
            for row in 0..2 {
                for column in 0..2 {
                    let mut sum = read_lane(d, 2 * row + column, u32::BITS) as i128;
                    for place in 0..8 {
                        let first = to_integer(
                            read_lane(n, 8 * row + place, u8::BITS),
                            u8::BITS,
                            first_signed,
                        );
                        let second = to_integer(
                            read_lane(m, 8 * column + place, u8::BITS),
                            u8::BITS,
                            second_signed != planted(3205),
                        );
                        sum = sum.wrapping_add(first * second);
                    }
                    write_lane(&mut result, 2 * row + column, u32::BITS, sum as u128);
                }
            }
            result
        }
        R::ShiftLeftLong { signed, top } => {
            let narrow = bits / 2;
            let shift = ((read_tsize(word) << IMM3.width) | IMM3.read(word)) - narrow;
            let mut result = 0;
            for lane in 0..lanes {
                let value = to_integer(
                    read_lane(n, 2 * lane + u32::from(top), narrow),
                    narrow,
                    signed,
                );
                let shift = if planted(3206) { shift + 1 } else { shift };
                write_lane(&mut result, lane, bits, (value << shift) as u128);
            }
            result
        }
        R::ShiftRightNarrow {
            narrowing,
            rounding,
            top,
        } => {
            let narrow = bits / 2;
            let shift = 2 * narrow - ((read_tsize(word) << IMM3.width) | IMM3.read(word));
            let mut result = if top { d } else { 0 };
            for lane in 0..lanes {
                let signed = matches!(narrowing, Narrowing::Signed | Narrowing::SignedToUnsigned);
                let value = to_integer(read_lane(n, lane, bits), bits, signed);
                let rounded = if rounding && !planted(3207) {
                    value + (1 << (shift - 1))
                } else {
                    value
                };
                let shifted = rounded >> shift;
                write_lane(
                    &mut result,
                    2 * lane + u32::from(top),
                    narrow,
                    narrow_value(narrowing, shifted, narrow),
                );
            }
            result
        }
        R::ExtractNarrow { narrowing, top } => {
            let narrow = bits / 2;
            let mut result = if top { d } else { 0 };
            for lane in 0..lanes {
                let signed = matches!(narrowing, Narrowing::Signed | Narrowing::SignedToUnsigned);
                let value = to_integer(read_lane(n, lane, bits), bits, signed != planted(3208));
                write_lane(
                    &mut result,
                    2 * lane + u32::from(top),
                    narrow,
                    narrow_value(narrowing, value, narrow),
                );
            }
            result
        }
        R::Address(offset) => {
            let scale = MSZ.read(word);
            let (offset_bits, signed) = match offset {
                AddressOffset::Same => (bits, false),
                AddressOffset::LowWord { signed } => (u32::BITS, signed),
            };
            let mut result = 0;
            for lane in 0..lanes {
                let base = read_lane(n, lane, bits) as i128;
                let offset = to_integer(
                    read_lane(m, lane, bits),
                    offset_bits,
                    signed != planted(3209),
                );
                write_lane(
                    &mut result,
                    lane,
                    bits,
                    base.wrapping_add(offset << scale) as u128,
                );
            }
            result
        }
        R::PolynomialMultiplyLong { top } => {
            let narrow = bits / 2;
            let mut result = 0;
            for lane in 0..lanes {
                let taken = 2 * lane + u32::from(top);
                let first = read_lane(n, taken, narrow);
                let second = read_lane(m, taken, narrow);
                let product = (0..narrow).fold(0_u128, |product, place| {
                    if (first >> place) & 1 == 1 && !(planted(3210) && place == narrow - 1) {
                        product ^ (second << place)
                    } else {
                        product
                    }
                });
                write_lane(&mut result, lane, bits, product);
            }
            result
        }
        R::BitPermute(permute) => {
            let mut result = 0;
            for lane in 0..lanes {
                write_lane(
                    &mut result,
                    lane,
                    bits,
                    permute_bits(
                        permute,
                        read_lane(n, lane, bits),
                        read_lane(m, lane, bits),
                        bits,
                    ),
                );
            }
            result
        }
        R::LongCarry { subtract, top } => {
            let mut result = d;
            for pair in 0..lanes / 2 {
                let first = read_lane(d, 2 * pair, bits);
                let second = read_lane(n, 2 * pair + u32::from(top), bits);
                let second = if subtract {
                    !second & to_mask(bits)
                } else {
                    second
                };
                let carry_in = read_lane(m, 2 * pair + u32::from(!planted(3211)), bits) & 1;
                let sum = first + second + carry_in;
                write_lane(&mut result, 2 * pair, bits, sum);
                write_lane(&mut result, 2 * pair + 1, bits, sum >> bits);
            }
            result
        }
        R::ComplexAdd { saturating } => {
            let rotate_270 = ADD_ROTATION.read(word) == 1;
            let mut result = 0;
            for pair in 0..lanes / 2 {
                let element = |vector: u128, part: u32| {
                    to_integer(read_lane(vector, 2 * pair + part, bits), bits, true)
                };
                let (real_part, imaginary) = (element(d, 0), element(d, 1));
                let (second_real, second_imaginary) = (
                    element(m_low(processor, word), 0),
                    element(m_low(processor, word), 1),
                );
                let (real_part, imaginary) = if rotate_270 != planted(3212) {
                    (real_part + second_imaginary, imaginary - second_real)
                } else {
                    (real_part - second_imaginary, imaginary + second_real)
                };
                for (part, value) in [(0, real_part), (1, imaginary)] {
                    let value = if saturating {
                        saturate(value, bits, true)
                    } else {
                        value as u128
                    };
                    write_lane(&mut result, 2 * pair + part, bits, value);
                }
            }
            result
        }
        R::HistogramSegment => {
            let mut result = 0;
            for lane in 0..lanes {
                let first = read_lane(n, lane, bits);
                let count = (0..lanes)
                    .filter(|other| {
                        read_lane(m, *other, bits) == first && !(planted(3213) && *other == lane)
                    })
                    .count();
                write_lane(&mut result, lane, bits, count as u128);
            }
            result
        }
        R::HistogramCount => {
            let predicate = read_predicate(processor, word);
            let mut result = 0;
            for lane in (0..lanes).filter(|lane| is_active(predicate, *lane, bits)) {
                let first = read_lane(n, lane, bits);
                let last = if planted(3214) { lanes - 1 } else { lane };
                let count = (0..=last)
                    .filter(|other| {
                        is_active(predicate, *other, bits) && read_lane(m, *other, bits) == first
                    })
                    .count();
                write_lane(&mut result, lane, bits, count as u128);
            }
            result
        }
        R::Aes(step) => {
            // Zdn and Zm lie where the Advanced SIMD forms keep Vd and Vn; a mix of columns reads Zdn as Vn too.
            let (operation, word) = match step {
                AesStep::Encrypt => (CryptographyOperation::AesEncrypt, word),
                AesStep::Decrypt => (CryptographyOperation::AesDecrypt, word),
                AesStep::MixColumns if planted(3221) => {
                    (CryptographyOperation::AesMixColumns, word)
                }
                AesStep::MixColumns => (
                    CryptographyOperation::AesMixColumns,
                    with_source_destination(word),
                ),
                AesStep::InverseMixColumns => (
                    CryptographyOperation::AesInverseMixColumns,
                    with_source_destination(word),
                ),
            };
            return simulate_cryptography(processor, word, operation);
        }
        R::RotateAndExclusiveOr => {
            let mut result = 0;
            for lane in 0..lanes {
                let first = read_lane(n, lane, bits) as u64;
                let second = read_lane(m, lane, bits) as u64;
                let rotation = if planted(3215) { 2 } else { 1 };
                write_lane(
                    &mut result,
                    lane,
                    bits,
                    u128::from(first ^ second.rotate_left(rotation)),
                );
            }
            result
        }
    };
    processor.vector_registers[ZD.read(word) as usize] = result;
    Ok(())
}

/// The second source of CADD and SQCADD, at bits 9 to 5.
fn m_low<LevelSpecific>(processor: &Processor<LevelSpecific>, word: u32) -> u128 {
    read_vector(processor, word, ZN)
}

/// The word with Rn set to its Rd, so that an Advanced SIMD model of one source reads Zdn.
const fn with_source_destination(word: u32) -> u32 {
    let destination = word & ZD.to_mask();
    (word & !ZN.to_mask()) | (destination << ZN.lowest_bit)
}

/// The register a multiply takes its second elements from, and the index of the one element it takes, if any.
fn read_second<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    second: SecondElement,
    m: u128,
) -> (u128, Option<u32>) {
    match second {
        SecondElement::Vector => (m, None),
        SecondElement::Indexed(layout) => {
            let index = layout.read_index(word);
            let index = if planted(3216) && layout == IndexLayout::HighThree {
                index & 0b011
            } else {
                index
            };
            (layout.read_register(processor, word), Some(index))
        }
    }
}

/// The high half of twice the product, rounded to nearest with ties up: the shared step of SQRDMLAH and SQRDCMLAH,
/// floor((2 * product + 2 ^ (bits - 1)) / 2 ^ bits), written so that no step overflows at 64 bits.
fn round_high(product: i128, bits: u32) -> i128 {
    let rounding = if planted(3217) {
        0
    } else {
        1_i128 << (bits - 2)
    };
    (product + rounding) >> (bits - 1)
}

fn multiply_same(
    operation: SameMultiply,
    first: u128,
    second: u128,
    addend: u128,
    bits: u32,
) -> u128 {
    let signed = |value: u128| to_integer(value, bits, true);
    match operation {
        SameMultiply::Accumulate { subtract } => {
            let product = first.wrapping_mul(second);
            if subtract {
                addend.wrapping_sub(product)
            } else {
                addend.wrapping_add(product)
            }
        }
        SameMultiply::Multiply => first.wrapping_mul(second),
        SameMultiply::RoundingDoublingAccumulate { subtract } => {
            let product = signed(first) * signed(second);
            let product = if subtract { -product } else { product };
            saturate(signed(addend) + round_high(product, bits), bits, true)
        }
        SameMultiply::DoublingHigh { rounding } => {
            let product = signed(first) * signed(second);
            let rounded = if rounding {
                round_high(product, bits)
            } else {
                product >> (bits - 1)
            };
            saturate(rounded, bits, !planted(3218))
        }
    }
}

fn multiply_long(
    operation: LongMultiply,
    first: i128,
    second: i128,
    addend: i128,
    bits: u32,
) -> u128 {
    let product = first * second;
    match operation {
        LongMultiply::Accumulate { subtract: false } => addend.wrapping_add(product) as u128,
        LongMultiply::Accumulate { subtract: true } => addend.wrapping_sub(product) as u128,
        LongMultiply::Multiply => product as u128,
        LongMultiply::SaturatingDoublingAccumulate { subtract } => {
            let doubled = to_integer(saturate(2 * product, bits, true), bits, true);
            let doubled = if planted(3219) { 2 * product } else { doubled };
            let sum = if subtract {
                addend - doubled
            } else {
                addend + doubled
            };
            saturate(sum, bits, true)
        }
        LongMultiply::SaturatingDoubling => saturate(2 * product, bits, true),
    }
}

/// A shifted or extracted value as its narrower element.
fn narrow_value(narrowing: Narrowing, value: i128, narrow: u32) -> u128 {
    match narrowing {
        Narrowing::Truncating => value as u128 & to_mask(narrow),
        Narrowing::Signed => saturate(value, narrow, true),
        Narrowing::SignedToUnsigned | Narrowing::Unsigned => saturate(value, narrow, false),
    }
}

/// [BitExtract](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-sve#impl-aarch64.BitExtract.2),
/// BitDeposit and BitGroup of one element.
fn permute_bits(permute: BitPermute, data: u128, mask: u128, bits: u32) -> u128 {
    let bit = |value: u128, place: u32| (value >> place) & 1;
    let mut result = 0;
    let mut placed = 0;
    match permute {
        BitPermute::Deposit => {
            for place in 0..bits {
                if bit(mask, place) == 1 {
                    result |= bit(data, placed) << place;
                    placed += 1;
                }
            }
        }
        BitPermute::Extract | BitPermute::Group => {
            for place in (0..bits).filter(|place| bit(mask, *place) == 1) {
                result |= bit(data, place) << placed;
                placed += 1;
            }
            if permute == BitPermute::Group && !planted(3220) {
                for place in (0..bits).filter(|place| bit(mask, *place) == 0) {
                    result |= bit(data, place) << placed;
                    placed += 1;
                }
            }
        }
    }
    result
}
