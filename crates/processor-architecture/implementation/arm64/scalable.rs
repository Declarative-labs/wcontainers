//! The SVE and SVE2 instructions of the second half of the work list at a 128-bit vector length, where a Z register
//! is the V register of its number: COMPACT here, transcribed from Arm's pseudocode
//! ([COMPACT](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/COMPACT--Copy-active-vector-elements-to-lower-numbered-elements-)),
//! integer in `scalable_integer` and floating point in `scalable_floating_point`.
//!
//! Each modeled instruction names its operands by field here, since the list leaves SVE operands unmodeled.

use core::convert::Infallible;

use vstd::prelude::*;

use crate::encoding::Field;
#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
use crate::floating_point::scalable_elements::{Conversion, ElementComparison, ElementOperation};
use crate::floating_point::{FloatingPointOperation, Precision, Rounding};
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
use crate::operand::Signedness;
use crate::scalable_floating_point::{
    FloatingPointForm, VectorRole, floating_point_form_table, list_floating_point_operands,
    simulate_floating_point_form,
};
use crate::scalable_integer::{
    IntegerForm, integer_form_table, list_integer_operands, simulate_integer_form,
};
use crate::scalable_integer::{IntegerOperation, IntegerShape};
use crate::{Exception, Instruction, PREDICATE_REGISTERS, Processor, VECTOR_REGISTERS};

/// The bits of a Z register at a 128-bit vector length.
pub const VECTOR_BITS: u32 = u128::BITS;

pub const ZD: Field = Field::new(0, 5);
pub const ZN: Field = Field::new(5, 5);
pub const ZM: Field = Field::new(16, 5);
/// The governing predicate of most predicated forms, P0 to P7.
pub const PG: Field = Field::new(10, 3);
/// The element size: a byte shifted left by it.
pub const SIZE: Field = Field::new(22, 2);
/// COMPACT's element size: a word shifted left by it.
const SIZE_WORD_OR_DOUBLEWORD: Field = Field::new(22, 1);

/// One operand of a modeled SVE instruction, by the field that encodes it, in the order of the assembler syntax.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScalableOperand {
    /// The field of the element size.
    ElementSize(Field),
    /// Z registers the instruction reads, `registers` consecutive ones from the field's, wrapping after Z31.
    VectorSource { number: Field, registers: u32 },
    /// A Z register the instruction writes without reading it.
    VectorDestination(Field),
    /// A Z register the instruction reads and then writes.
    VectorSourceDestination(Field),
    /// A predicate the instruction reads, governing or not.
    PredicateSource(Field),
    /// A Z register of floating-point elements of the size the size field gives, read and also written where it is
    /// the destination's field.
    FloatingPointSource { number: Field, role: VectorRole },
    /// The Z register a conversion reads, its lanes as the instruction gives them.
    ConvertedSource(Field),
    /// A predicate the instruction writes without reading it.
    PredicateDestination(Field),
    /// The bit that chooses an immediate form's constant.
    ImmediateChoice(Field),
    /// FPCR, as an arithmetic instruction or a conversion between precisions reads it, and FPSR before.
    FloatingPointControl { conversion: bool },
}

vstd::prelude::verus! {

/// What a modeled permute computes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PermuteOperation {
    /// COMPACT: the active elements, from the first element up, and zero above them.
    Compact,
}

/// What a modeled SVE instruction of this module computes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScalableOperation {
    Permute(PermuteOperation),
    FloatingPoint(FloatingPointForm),
    Integer(IntegerForm),
}

} // verus!

/// The permute of each SVE instruction this module models, none for every other instruction.
macro_rules! permute_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::CompactZPZ64 => Some(PermuteOperation::Compact),
            _ => None,
        }
    };
}

verus! {

/// The signedness U gives an SVE2 integer form: 0 signed, 1 unsigned.
pub open spec fn form_signedness(u: bool) -> Signedness {
    if u {
        Signedness::Unsigned
    } else {
        Signedness::Signed
    }
}

/// SVE2 integer forms of 01000101<31:24> with 0<21>, by bits<15:10> and size<23:22>: add and subtract long (00, op<13>,
/// S<12>, U<11>, T<10>), add and subtract wide (010, S, U, T), multiply long (011, op<12>, U, T), interleaved long
/// (1000, S<11>, tb<10>) and absolute difference accumulate long (1100, U<11>, T).
pub open spec fn decoded_long(bits: nat, size: Option<nat>) -> Option<IntegerForm> {
    let high = bits / 8;
    let (s, u, t) = ((bits / 4) % 2 == 1, (bits / 2) % 2 == 1, bits % 2 == 1);
    let long = IntegerShape::Long { first_top: t, second_top: t };
    let add_or_subtract = if s { IntegerOperation::Subtract } else { IntegerOperation::Add };
    // SADDLB, SADDLT, UADDLB, UADDLT, SSUBLB, SSUBLT, USUBLB, USUBLT.
    if high == 0b000 {
        Some(IntegerForm::Elements { operation: add_or_subtract, shape: long, signedness: form_signedness(u) })
    // SABDLB, SABDLT, UABDLB, UABDLT: op = 1 with S = 1.
    } else if high == 0b001 && s {
        Some(IntegerForm::Elements { operation: IntegerOperation::AbsoluteDifference, shape: long, signedness: form_signedness(u) })
    // SADDWB, SADDWT, UADDWB, UADDWT, SSUBWB, SSUBWT, USUBWB, USUBWT.
    } else if high == 0b010 {
        Some(IntegerForm::Elements { operation: add_or_subtract, shape: IntegerShape::Wide { top: t }, signedness: form_signedness(u) })
    // SMULLB, SMULLT, UMULLB, UMULLT (op<12> = 1); SQDMULLB and SQDMULLT (op 0, U 0); PMULLB and PMULLT of doublewords
    // (op 0, U 1, size 00).
    } else if high == 0b011 {
        if s {
            Some(IntegerForm::Elements { operation: IntegerOperation::Multiply, shape: long, signedness: form_signedness(u) })
        } else if !u {
            Some(IntegerForm::Elements { operation: IntegerOperation::SaturatingDoublingMultiply, shape: long, signedness: Signedness::Signed })
        } else if size == Some(0nat) {
            Some(IntegerForm::PolynomialQuadword { top: t })
        } else {
            None
        }
    // SADDLBT (S<11> 0, tb<10> 0), SSUBLBT (1, 0) and SSUBLTB (1, 1).
    } else if bits / 4 == 0b1000 && (u || !t) {
        Some(IntegerForm::Elements {
            operation: if u { IntegerOperation::Subtract } else { IntegerOperation::Add },
            shape: IntegerShape::Long { first_top: t, second_top: !t },
            signedness: Signedness::Signed,
        })
    // SABALB, SABALT, UABALB, UABALT: U<11>, T<10>.
    } else if bits / 4 == 0b1100 {
        Some(IntegerForm::Elements {
            operation: IntegerOperation::AbsoluteDifference,
            shape: IntegerShape::LongAccumulate { first_top: t, second_top: t, subtract: false, saturating: false },
            signedness: form_signedness(u),
        })
    } else {
        None
    }
}

/// SVE2 integer forms of 01000100<31:24> with 0<21>, by bits<15:10>: multiply-add long (010, S<12>, U<11>, T<10>),
/// saturating multiply-add long (0110, S<11>, T<10>) and saturating multiply-add interleaved long (00001, S<10>).
pub open spec fn decoded_accumulate(bits: nat) -> Option<IntegerForm> {
    let (s, u, t) = ((bits / 4) % 2 == 1, (bits / 2) % 2 == 1, bits % 2 == 1);
    if bits / 8 == 0b010 {
        Some(IntegerForm::Elements {
            operation: IntegerOperation::Multiply,
            shape: IntegerShape::LongAccumulate { first_top: t, second_top: t, subtract: s, saturating: false },
            signedness: form_signedness(u),
        })
    } else if bits / 4 == 0b0110 {
        Some(IntegerForm::Elements {
            operation: IntegerOperation::SaturatingDoublingMultiply,
            shape: IntegerShape::LongAccumulate { first_top: t, second_top: t, subtract: u, saturating: true },
            signedness: Signedness::Signed,
        })
    } else if bits / 2 == 0b0_0001 {
        Some(IntegerForm::Elements {
            operation: IntegerOperation::SaturatingDoublingMultiply,
            shape: IntegerShape::LongAccumulate { first_top: false, second_top: true, subtract: t, saturating: true },
            signedness: Signedness::Signed,
        })
    } else {
        None
    }
}

/// SVE2 integer add and subtract narrow high part, 01000101<31:24> with 1<21>, 011<15:13>, S<12>, R<11>, T<10>: ADDHNB,
/// ADDHNT, RADDHNB, RADDHNT, SUBHNB, SUBHNT, RSUBHNB, RSUBHNT.
pub open spec fn decoded_narrow(bits: nat) -> Option<IntegerForm> {
    let (s, r, t) = ((bits / 4) % 2 == 1, (bits / 2) % 2 == 1, bits % 2 == 1);
    if bits / 8 == 0b011 {
        Some(IntegerForm::Elements {
            operation: if s { IntegerOperation::Subtract } else { IntegerOperation::Add },
            shape: IntegerShape::NarrowHigh { top: t, rounding: r },
            signedness: Signedness::Unsigned,
        })
    } else {
        None
    }
}

/// SVE floating-point arithmetic (predicated), opc<19:16>: FADD, FSUB, FMUL, FSUBR, FMAXNM, FMINNM, FMAX, FMIN, FABD,
/// FSCALE, FMULX, -, FDIVR, FDIV.
pub open spec fn predicated_arithmetic(opc: nat) -> Option<ElementOperation> {
    let scalar = |operation: FloatingPointOperation| Some(ElementOperation::Scalar(operation));
    if opc == 0b0000 {
        scalar(FloatingPointOperation::Add)
    } else if opc == 0b0001 {
        scalar(FloatingPointOperation::Subtract)
    } else if opc == 0b0010 {
        scalar(FloatingPointOperation::Multiply)
    } else if opc == 0b0011 {
        Some(ElementOperation::Reversed(FloatingPointOperation::Subtract))
    } else if opc == 0b0100 {
        scalar(FloatingPointOperation::MaximumNumber)
    } else if opc == 0b0101 {
        scalar(FloatingPointOperation::MinimumNumber)
    } else if opc == 0b0110 {
        scalar(FloatingPointOperation::Maximum)
    } else if opc == 0b0111 {
        scalar(FloatingPointOperation::Minimum)
    } else if opc == 0b1000 {
        Some(ElementOperation::AbsoluteDifference)
    } else if opc == 0b1001 {
        Some(ElementOperation::Scale)
    } else if opc == 0b1010 {
        Some(ElementOperation::MultiplyExtended)
    } else if opc == 0b1100 {
        Some(ElementOperation::Reversed(FloatingPointOperation::Divide))
    } else if opc == 0b1101 {
        scalar(FloatingPointOperation::Divide)
    } else {
        None
    }
}

/// SVE floating-point arithmetic with immediate, opc<18:16>, with its two constants, each two to an exponent or zero:
/// FADD, FSUB and FSUBR (0.5 or 1.0), FMUL (0.5 or 2.0), FMAXNM, FMINNM, FMAX and FMIN (0.0 or 1.0).
pub open spec fn immediate_arithmetic(opc: nat) -> FloatingPointForm {
    let half_one = (Some(-1i32), Some(0i32));
    let zero_one = (None, Some(0i32));
    if opc == 0b000 {
        FloatingPointForm::Immediate { operation: ElementOperation::Scalar(FloatingPointOperation::Add), constants: half_one }
    } else if opc == 0b001 {
        FloatingPointForm::Immediate { operation: ElementOperation::Scalar(FloatingPointOperation::Subtract), constants: half_one }
    } else if opc == 0b010 {
        FloatingPointForm::Immediate {
            operation: ElementOperation::Scalar(FloatingPointOperation::Multiply),
            constants: (Some(-1i32), Some(1i32)),
        }
    } else if opc == 0b011 {
        FloatingPointForm::Immediate { operation: ElementOperation::Reversed(FloatingPointOperation::Subtract), constants: half_one }
    } else if opc == 0b100 {
        FloatingPointForm::Immediate { operation: ElementOperation::Scalar(FloatingPointOperation::MaximumNumber), constants: zero_one }
    } else if opc == 0b101 {
        FloatingPointForm::Immediate { operation: ElementOperation::Scalar(FloatingPointOperation::MinimumNumber), constants: zero_one }
    } else if opc == 0b110 {
        FloatingPointForm::Immediate { operation: ElementOperation::Scalar(FloatingPointOperation::Maximum), constants: zero_one }
    } else {
        FloatingPointForm::Immediate { operation: ElementOperation::Scalar(FloatingPointOperation::Minimum), constants: zero_one }
    }
}

/// SVE floating-point round to integral value, opc<18:16> with 000<21:19>, and the unary operations, opc<17:16> with
/// 0011<20:17>... read as opc<20:16>: FRINTN, FRINTP, FRINTM, FRINTZ, FRINTA, -, FRINTX, FRINTI; 01100 FRECPX, 01101
/// FSQRT.
pub open spec fn unary(opc: nat) -> Option<FloatingPointForm> {
    let round = |rounding: Option<Rounding>, exact: bool| Some(
        FloatingPointForm::Unary(ElementOperation::Scalar(FloatingPointOperation::RoundToIntegral { rounding, exact })),
    );
    if opc == 0b0_0000 {
        round(Some(Rounding::TiesToEven), false)
    } else if opc == 0b0_0001 {
        round(Some(Rounding::TowardPlusInfinity), false)
    } else if opc == 0b0_0010 {
        round(Some(Rounding::TowardMinusInfinity), false)
    } else if opc == 0b0_0011 {
        round(Some(Rounding::TowardZero), false)
    } else if opc == 0b0_0100 {
        round(Some(Rounding::TiesAway), false)
    } else if opc == 0b0_0110 {
        round(None, true)
    } else if opc == 0b0_0111 {
        round(None, false)
    } else if opc == 0b0_1100 {
        Some(FloatingPointForm::Unary(ElementOperation::ReciprocalExponent))
    } else if opc == 0b0_1101 {
        Some(FloatingPointForm::Unary(ElementOperation::Scalar(FloatingPointOperation::SquareRoot)))
    } else {
        None
    }
}

/// SVE floating-point convert precision, opc<23:22> with opc2<17:16>: single to half (10, 00), half to single (10, 01),
/// double to half (11, 00), half to double (11, 01), double to single (11, 10), single to double (11, 11).
pub open spec fn convert_precision(opc: nat, opc2: nat) -> Option<FloatingPointForm> {
    let convert = |from: Precision, to: Precision| Some(FloatingPointForm::Convert(Conversion::Precision { from, to }));
    if opc == 0b10 && opc2 == 0b00 {
        convert(Precision::Single, Precision::Half)
    } else if opc == 0b10 && opc2 == 0b01 {
        convert(Precision::Half, Precision::Single)
    } else if opc == 0b11 && opc2 == 0b00 {
        convert(Precision::Double, Precision::Half)
    } else if opc == 0b11 && opc2 == 0b01 {
        convert(Precision::Half, Precision::Double)
    } else if opc == 0b11 && opc2 == 0b10 {
        convert(Precision::Double, Precision::Single)
    } else if opc == 0b11 && opc2 == 0b11 {
        convert(Precision::Single, Precision::Double)
    } else {
        None
    }
}

/// The precision and the integer width of SCVTF, UCVTF, FCVTZS and FCVTZU by opc<23:22> and opc2<18:17>: (01, 01) half
/// and 16 bits, (01, 10) half and 32, (01, 11) half and 64, (10, 10) single and 32, (11, 00) double and 32, (11, 10)
/// single and 64, (11, 11) double and 64.
pub open spec fn integer_conversion_lanes(opc: nat, opc2: nat) -> Option<(Precision, u32)> {
    if opc == 0b01 && opc2 == 0b01 {
        Some((Precision::Half, 16u32))
    } else if opc == 0b01 && opc2 == 0b10 {
        Some((Precision::Half, 32u32))
    } else if opc == 0b01 && opc2 == 0b11 {
        Some((Precision::Half, 64u32))
    } else if opc == 0b10 && opc2 == 0b10 {
        Some((Precision::Single, 32u32))
    } else if opc == 0b11 && opc2 == 0b00 {
        Some((Precision::Double, 32u32))
    } else if opc == 0b11 && opc2 == 0b10 {
        Some((Precision::Single, 64u32))
    } else if opc == 0b11 && opc2 == 0b11 {
        Some((Precision::Double, 64u32))
    } else {
        None
    }
}

/// SVE floating-point compare vectors, by op<15>, o2<13> and o3<4>: FCMGE, FCMGT, FCMEQ, FCMNE, FCMUO, FACGE, -, FACGT.
pub open spec fn compare_vectors(op: nat, o2: nat, o3: nat) -> Option<ElementComparison> {
    if op == 0 && o2 == 0 {
        Some(if o3 == 0 { ElementComparison::GreaterOrEqual } else { ElementComparison::Greater })
    } else if op == 0 {
        Some(if o3 == 0 { ElementComparison::Equal } else { ElementComparison::NotEqual })
    } else if o2 == 0 {
        Some(if o3 == 0 { ElementComparison::Unordered } else { ElementComparison::AbsoluteGreaterOrEqual })
    } else if o3 == 1 {
        Some(ElementComparison::AbsoluteGreater)
    } else {
        None
    }
}

/// SVE floating-point compare with zero, by eq<17>, lt<16> and ne<4>: FCMGE, FCMGT, FCMLT, FCMLE, FCMEQ, FCMNE; the
/// comparison and whether it compares zero with the element.
pub open spec fn compare_zero(eq: nat, lt: nat, ne: nat) -> Option<(ElementComparison, bool)> {
    if eq == 0 && lt == 0 {
        Some((if ne == 0 { ElementComparison::GreaterOrEqual } else { ElementComparison::Greater }, false))
    } else if eq == 0 {
        Some((if ne == 0 { ElementComparison::Greater } else { ElementComparison::GreaterOrEqual }, true))
    } else if ne == 0 {
        Some((if lt == 0 { ElementComparison::Equal } else { ElementComparison::NotEqual }, false))
    } else {
        None
    }
}

/// The SVE floating-point forms of 01100101<31:24> Arm's decode gives these fixed bits.
pub open spec fn decoded_floating_point_form(fixed: FixedBits) -> Option<FloatingPointForm> {
    // size<23:22> 00 is no precision: the BFloat16 forms of FEAT_SVE_B16B16 or unallocated, and no conversion's opc.
    if fixed.holds(23, 22, 0) {
        None
    // Multiply-add: 1<21>; FMLA, FMLS, FNMLA, FNMLS (0<15>, opc<14:13>) and FMAD, FMSB, FNMAD, FNMSB (1<15>).
    } else if fixed.holds(21, 21, 1) {
        match (fixed.field(15, 15), fixed.field(14, 13)) {
            (Some(o), Some(opc)) => Some(FloatingPointForm::MultiplyAdd {
                negate_product: (opc / 2) != (opc % 2),
                negate_addend: opc / 2 == 1,
                addend_is_destination: o == 0,
            }),
            _ => None,
        }
    } else if !fixed.holds(21, 21, 0) {
        None
    // Arithmetic (unpredicated): 000<15:13>, opc<12:10>: FADD, FSUB, FMUL, FTSMUL, -, -, FRECPS, FRSQRTS.
    } else if fixed.holds(15, 13, 0b000) {
        match fixed.field(12, 10) {
            Some(opc) => if opc == 0b000 {
                Some(FloatingPointForm::Unpredicated(ElementOperation::Scalar(FloatingPointOperation::Add)))
            } else if opc == 0b001 {
                Some(FloatingPointForm::Unpredicated(ElementOperation::Scalar(FloatingPointOperation::Subtract)))
            } else if opc == 0b010 {
                Some(FloatingPointForm::Unpredicated(ElementOperation::Scalar(FloatingPointOperation::Multiply)))
            } else if opc == 0b110 {
                Some(FloatingPointForm::Unpredicated(ElementOperation::ReciprocalStep))
            } else if opc == 0b111 {
                Some(FloatingPointForm::Unpredicated(ElementOperation::ReciprocalSquareRootStep))
            } else {
                None
            },
            None => None,
        }
    // Arithmetic (predicated): 0<20>, opc<19:16>, 100<15:13>; with immediate: 11<20:19>, opc<18:16>, 100<15:13>,
    // 0000<9:6>, i1<5>.
    } else if fixed.holds(15, 13, 0b100) && fixed.holds(20, 20, 0) {
        match fixed.field(19, 16) {
            Some(opc) => match predicated_arithmetic(opc) {
                Some(operation) => Some(FloatingPointForm::Predicated(operation)),
                None => None,
            },
            None => None,
        }
    } else if fixed.holds(15, 13, 0b100) && fixed.holds(20, 19, 0b11) && fixed.holds(9, 6, 0) {
        match fixed.field(18, 16) {
            Some(opc) => Some(immediate_arithmetic(opc)),
            None => None,
        }
    // 101<15:13>: round to integral and unary (00<20:19>), convert precision (0010<20:17>), convert from (010<21:19>)
    // and to (011<21:19>) an integer.
    } else if fixed.holds(15, 13, 0b101) {
        match (fixed.field(23, 22), fixed.field(20, 16)) {
            (opc, Some(low)) => if low < 0b0_1000 || low == 0b0_1100 || low == 0b0_1101 {
                unary(low)
            } else if low / 4 == 0b010 && opc is Some {
                convert_precision(opc->0, low % 4)
            } else if low >= 0b1_0000 && opc is Some {
                match integer_conversion_lanes(opc->0, (low / 2) % 4) {
                    Some((precision, bits)) => Some(
                        FloatingPointForm::Convert(
                            if low < 0b1_1000 {
                                Conversion::FromInteger { bits, unsigned: low % 2 == 1, to: precision }
                            } else {
                                Conversion::ToInteger { from: precision, bits, unsigned: low % 2 == 1 }
                            },
                        ),
                    ),
                    None => None,
                }
            } else {
                None
            },
            _ => None,
        }
    // Compare with zero: 100<20:18>, eq<17>, lt<16>, 001<15:13>, ne<4>.
    } else if fixed.holds(15, 13, 0b001) && fixed.holds(20, 18, 0b100) {
        match (fixed.field(17, 17), fixed.field(16, 16), fixed.field(4, 4)) {
            (Some(eq), Some(lt), Some(ne)) => match compare_zero(eq, lt, ne) {
                Some((comparison, swapped)) => Some(FloatingPointForm::Compare { comparison, with_zero: true, swapped }),
                None => None,
            },
            _ => None,
        }
    // Compare vectors: op<15>, 1<14>, o2<13>, o3<4>.
    } else if fixed.holds(14, 14, 1) {
        match (fixed.field(15, 15), fixed.field(13, 13), fixed.field(4, 4)) {
            (Some(op), Some(o2), Some(o3)) => match compare_vectors(op, o2, o3) {
                Some(comparison) => Some(FloatingPointForm::Compare { comparison, with_zero: false, swapped: false }),
                None => None,
            },
            _ => None,
        }
    } else {
        None
    }
}

/// The operation Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s SVE classes this
/// module models: COMPACT, the SVE2 integer long, wide and narrow forms, and the floating-point arithmetic, compares,
/// multiply-adds and conversions; none for an encoding of no operation this module models.
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_scalable(fixed: FixedBits) -> Option<ScalableOperation> {
    let size = fixed.field(23, 22);
    // The encoding index's op0<28:25> = 0010, SVE; op0<31:29> 000, 010 and 011 hold these classes.
    if !fixed.holds(28, 25, 0b0010) {
        None
    // COMPACT: 00000101<31:24>, 1<23>, sz<22>, 1<21>, 00001<20:16>, 100<15:13>.
    } else if fixed.holds(31, 23, 0b0000_0101_1) && fixed.holds(21, 13, 0b1_0000_1100) {
        Some(ScalableOperation::Permute(PermuteOperation::Compact))
    } else if fixed.holds(31, 24, 0b0100_0101) && fixed.holds(21, 21, 0) {
        match fixed.field(15, 10) {
            Some(bits) => match decoded_long(bits, size) {
                Some(form) => Some(ScalableOperation::Integer(form)),
                None => None,
            },
            None => None,
        }
    } else if fixed.holds(31, 24, 0b0100_0101) && fixed.holds(21, 21, 1) {
        match fixed.field(15, 10) {
            Some(bits) => match decoded_narrow(bits) {
                Some(form) => Some(ScalableOperation::Integer(form)),
                None => None,
            },
            None => None,
        }
    } else if fixed.holds(31, 24, 0b0100_0100) && fixed.holds(21, 21, 0) {
        match fixed.field(15, 10) {
            Some(bits) => match decoded_accumulate(bits) {
                Some(form) => Some(ScalableOperation::Integer(form)),
                None => None,
            },
            None => None,
        }
    } else if fixed.holds(31, 24, 0b0110_0101) {
        match decoded_floating_point_form(fixed) {
            Some(form) => Some(ScalableOperation::FloatingPoint(form)),
            None => None,
        }
    } else {
        None
    }
}

/// The operation the three tables give the instruction, in the order `to_scalable_operation` asks them.
spec fn scalable_family(instruction: Instruction<Infallible>) -> Option<ScalableOperation> {
    match permute_table!(instruction) {
        Some(permute) => Some(ScalableOperation::Permute(permute)),
        None => match integer_form_table!(instruction) {
            Some(form) => Some(ScalableOperation::Integer(form)),
            None => match floating_point_form_table!(instruction) {
                Some(form) => Some(ScalableOperation::FloatingPoint(form)),
                None => None,
            },
        },
    }
}

/// Whether the tables give the instruction the operation Arm's decode gives its fixed bits.
spec fn is_scalable_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| scalable_family(instruction) == decoded_scalable(fixed)
}

/// The tables give every instruction the operation Arm's decode gives its fixed bits: Verus's interpreter evaluates both
/// for every listed variant with its fixed bits.
proof fn lemma_scalable_table(instruction: Instruction<Infallible>)
    ensures
        scalable_family(instruction) == decoded_scalable(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_scalable_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_scalable_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_scalable_decoded())) by (compute_only);
    }
    assert(is_scalable_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_scalable(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_scalable_decoded(), instruction);
    }
}

/// The operation of each SVE instruction this module models, none for every other instruction.
pub const fn to_scalable_operation(instruction: Instruction<Infallible>) -> (operation: Option<ScalableOperation>)
    ensures
        operation == decoded_scalable(fixed_bits(instruction)),
{
    proof {
        lemma_scalable_table(instruction);
    }
    match permute_table!(instruction) {
        Some(permute) => Some(ScalableOperation::Permute(permute)),
        None => match integer_form_table!(instruction) {
            Some(form) => Some(ScalableOperation::Integer(form)),
            None => match floating_point_form_table!(instruction) {
                Some(form) => Some(ScalableOperation::FloatingPoint(form)),
                None => None,
            },
        },
    }
}

} // verus!

/// Whether the word is unallocated for a modeled SVE instruction: its element size has no encoding.
pub fn is_unallocated(instruction: Instruction<Infallible>, word: u32) -> bool {
    to_scalable_operation(instruction)
        .is_some_and(|operation| to_element_bits(operation, word).is_none())
        || crate::load_store::scalable_access::to_scalable_access(instruction)
            .is_some_and(|access| access.to_element_bits(word).is_none())
        || crate::sve_remaining::to_remaining_operation(instruction).is_some_and(|operation| {
            crate::sve_remaining::to_element_bits(operation, word).is_none()
        })
}

/// The operands of a modeled SVE instruction in the order of its syntax, none for every other instruction.
pub fn list_scalable_operands(
    instruction: Instruction<Infallible>,
) -> Option<&'static [ScalableOperand]> {
    use ScalableOperand as O;
    let permute = match to_scalable_operation(instruction)? {
        ScalableOperation::Permute(permute) => permute,
        ScalableOperation::FloatingPoint(form) => return Some(list_floating_point_operands(form)),
        ScalableOperation::Integer(form) => return Some(list_integer_operands(form)),
    };
    Some(match permute {
        PermuteOperation::Compact => &[
            O::ElementSize(SIZE_WORD_OR_DOUBLEWORD),
            O::VectorDestination(ZD),
            O::PredicateSource(PG),
            O::VectorSource {
                number: ZN,
                registers: 1,
            },
        ],
    })
}

/// The element of `esize` bits at the index.
pub fn read_element(vector: u128, index: u32, esize: u32) -> u128 {
    (vector >> (index * esize)) & (u128::MAX >> (u128::BITS - esize))
}

/// Whether the predicate's element of `esize` bits at the index is active: its lowest bit.
pub fn is_active(predicate: u16, index: u32, esize: u32) -> bool {
    predicate >> (index * esize / u8::BITS) & 1 != 0
}

/// The Z register `offset` registers after the one the field names, wrapping after Z31.
pub fn read_vector(
    processor: &Processor<impl Sized>,
    word: u32,
    field: Field,
    offset: u32,
) -> u128 {
    processor.vector_registers[((field.read(word) + offset) % VECTOR_REGISTERS as u32) as usize]
}

pub fn read_predicate(processor: &Processor<impl Sized>, word: u32, field: Field) -> u16 {
    processor.predicate_registers[field.read(word) as usize % PREDICATE_REGISTERS]
}

/// The esize of a modeled instruction's elements in bits, none where its encoding is unallocated.
pub fn to_element_bits(operation: ScalableOperation, word: u32) -> Option<u32> {
    let permute = match operation {
        ScalableOperation::Permute(permute) => permute,
        ScalableOperation::FloatingPoint(form) => {
            return crate::scalable_floating_point::to_element_bits(form, word);
        }
        ScalableOperation::Integer(form) => {
            return crate::scalable_integer::to_element_bits(form, word);
        }
    };
    match permute {
        PermuteOperation::Compact => Some(u32::BITS << SIZE_WORD_OR_DOUBLEWORD.read(word)),
    }
}

/// Applies the operation to the registers the word names; changes nothing where it returns an exception.
pub fn simulate_scalable<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: ScalableOperation,
) -> Result<(), Exception> {
    let permute = match operation {
        ScalableOperation::Permute(permute) => permute,
        ScalableOperation::FloatingPoint(form) => {
            return simulate_floating_point_form(processor, word, form);
        }
        ScalableOperation::Integer(form) => {
            return simulate_integer_form(processor, word, form);
        }
    };
    let Some(esize) = to_element_bits(operation, word) else {
        return Err(Exception::UndefinedInstruction);
    };
    let result = permute_vectors(processor, word, permute, esize);
    processor.vector_registers[ZD.read(word) as usize] = result;
    Ok(())
}

/// The result of a permute of elements of `esize` bits.
fn permute_vectors<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    operation: PermuteOperation,
    esize: u32,
) -> u128 {
    use PermuteOperation as P;
    let elements = VECTOR_BITS / esize;
    let mut result = 0_u128;
    let mut put = |index: u32, value: u128| result |= value << (index * esize);
    let first = read_vector(processor, word, ZN, 0);
    match operation {
        P::Compact => {
            let predicate = read_predicate(processor, word, PG);
            let mut place = 0;
            for index in 0..elements {
                if is_active(predicate, index, esize) {
                    put(place, read_element(first, index, esize));
                    place += 1;
                }
            }
            if crate::planted::is(2014) {
                for index in place..elements {
                    put(index, read_element(first, index, esize));
                }
            }
        }
    }
    result
}
