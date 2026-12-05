//! The Advanced SIMD instructions of three registers of one arrangement: element by element, pairwise or permuting,
//! as Arm's pseudocode loops over the elements (for example [ADD (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/ADD--vector---Add--vector--)).

use core::convert::Infallible;

use vstd::prelude::*;

use crate::encoding::Field;
#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
use crate::operand::{Operand, OperandAccess, Signedness};
use crate::{Exception, Instruction, Processor};

/// Q: whether the operation uses the whole register or its low 64 bits.
const Q: Field = Field::new(30, 1);
/// size: the element is a byte shifted left by it.
const SIZE: Field = Field::new(22, 2);
const VECTOR_BITS: u32 = u128::BITS;
const HALF_VECTOR_BITS: u32 = u64::BITS;

verus! {

/// Which half of the elements a permutation takes, or where it starts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(
    feature = "bake",
    derive(databake::Bake),
    databake(path = wcontainers_processor_architecture_arm64::simd)
)]
pub enum Part {
    First,
    Second,
}

/// What one element of the result is made of, and how the elements are taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VectorOperation {
    Add,
    Subtract,
    Multiply,
    /// [PMUL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/PMUL--Polynomial-multiply-): the low byte of the carry-less product of bytes.
    PolynomialMultiply,
    And,
    /// The first operand and the second's complement.
    BitClear,
    Or,
    OrNot,
    ExclusiveOr,
    /// All ones where the elements are equal.
    CompareEqual,
    CompareGreater(Signedness),
    CompareGreaterOrEqual(Signedness),
    /// All ones where the first element is less than the second, as signed integers.
    CompareLess,
    CompareLessOrEqual,
    /// The absolute value of the first element, as a signed integer; the most negative stays as it is.
    Absolute,
    Negate,
    /// The first element shifted left by the signed low byte of the second, right and rounded where it is negative.
    RoundingShift(Signedness),
    /// All ones where the elements share a set bit.
    TestBits,
    Maximum(Signedness),
    Minimum(Signedness),
    AbsoluteDifference(Signedness),
    HalvingAdd(Signedness),
    HalvingSubtract(Signedness),
    RoundingHalvingAdd(Signedness),
    /// The first element shifted left by the signed low byte of the second, right where it is negative.
    Shift(Signedness),
    /// The operation on two neighbouring elements of the second operand above the first.
    Pairwise(PairwiseOperation),
    /// UZP1 and UZP2: the even or odd elements of the second operand above the first.
    Unzip(Part),
    /// TRN1 and TRN2: the even or odd elements of each operand, interleaved.
    Transpose(Part),
    /// ZIP1 and ZIP2: the lower or upper half of each operand, interleaved.
    Zip(Part),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PairwiseOperation {
    Add,
    Maximum(Signedness),
    Minimum(Signedness),
}

} // verus!

/// The operation of each modeled instruction of this kind, none for every other instruction: written once, for
/// `vector_family` to state and `to_vector_operation` to run.
macro_rules! vector_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::AddVector => Some(VectorOperation::Add),
            Instruction::SubVector => Some(VectorOperation::Subtract),
            Instruction::MulVector => Some(VectorOperation::Multiply),
            Instruction::PmulVector => Some(VectorOperation::PolynomialMultiply),
            Instruction::AndVector => Some(VectorOperation::And),
            Instruction::BicVectorRegister8 => Some(VectorOperation::BitClear),
            Instruction::OrrVectorRegister8 => Some(VectorOperation::Or),
            Instruction::OrnVector => Some(VectorOperation::OrNot),
            Instruction::EorVector => Some(VectorOperation::ExclusiveOr),
            Instruction::CmeqVector => Some(VectorOperation::CompareEqual),
            Instruction::CmgtVector => Some(VectorOperation::CompareGreater(Signedness::Signed)),
            Instruction::CmhiVector => Some(VectorOperation::CompareGreater(Signedness::Unsigned)),
            Instruction::CmgeVector => Some(VectorOperation::CompareGreaterOrEqual(Signedness::Signed)),
            Instruction::CmhsVector => Some(VectorOperation::CompareGreaterOrEqual(Signedness::Unsigned)),
            Instruction::CmtstVector => Some(VectorOperation::TestBits),
            Instruction::SmaxVector => Some(VectorOperation::Maximum(Signedness::Signed)),
            Instruction::UmaxVector => Some(VectorOperation::Maximum(Signedness::Unsigned)),
            Instruction::SminVector => Some(VectorOperation::Minimum(Signedness::Signed)),
            Instruction::UminVector => Some(VectorOperation::Minimum(Signedness::Unsigned)),
            Instruction::SabdVector => Some(VectorOperation::AbsoluteDifference(Signedness::Signed)),
            Instruction::UabdVector => Some(VectorOperation::AbsoluteDifference(Signedness::Unsigned)),
            Instruction::ShaddVector => Some(VectorOperation::HalvingAdd(Signedness::Signed)),
            Instruction::UhaddVector => Some(VectorOperation::HalvingAdd(Signedness::Unsigned)),
            Instruction::ShsubVector => Some(VectorOperation::HalvingSubtract(Signedness::Signed)),
            Instruction::UhsubVector => Some(VectorOperation::HalvingSubtract(Signedness::Unsigned)),
            Instruction::SrhaddVector => Some(VectorOperation::RoundingHalvingAdd(Signedness::Signed)),
            Instruction::UrhaddVector => Some(VectorOperation::RoundingHalvingAdd(Signedness::Unsigned)),
            Instruction::SshlVector => Some(VectorOperation::Shift(Signedness::Signed)),
            Instruction::UshlVector => Some(VectorOperation::Shift(Signedness::Unsigned)),
            Instruction::AddpVector => Some(VectorOperation::Pairwise(PairwiseOperation::Add)),
            Instruction::SmaxpVector => Some(VectorOperation::Pairwise(PairwiseOperation::Maximum(Signedness::Signed))),
            Instruction::UmaxpVector => Some(VectorOperation::Pairwise(PairwiseOperation::Maximum(Signedness::Unsigned))),
            Instruction::SminpVector => Some(VectorOperation::Pairwise(PairwiseOperation::Minimum(Signedness::Signed))),
            Instruction::UminpVector => Some(VectorOperation::Pairwise(PairwiseOperation::Minimum(Signedness::Unsigned))),
            Instruction::Uzp1Vector => Some(VectorOperation::Unzip(Part::First)),
            Instruction::Uzp2Vector => Some(VectorOperation::Unzip(Part::Second)),
            Instruction::Trn1Vector => Some(VectorOperation::Transpose(Part::First)),
            Instruction::Trn2Vector => Some(VectorOperation::Transpose(Part::Second)),
            Instruction::Zip1Vector => Some(VectorOperation::Zip(Part::First)),
            Instruction::Zip2Vector => Some(VectorOperation::Zip(Part::Second)),
            // One register, compared with zero or negated, a missing second operand reading as zero.
            Instruction::CmgtVectorZero => Some(VectorOperation::CompareGreater(Signedness::Signed)),
            Instruction::CmeqVectorZero => Some(VectorOperation::CompareEqual),
            Instruction::CmgeVectorZero => Some(VectorOperation::CompareGreaterOrEqual(Signedness::Signed)),
            Instruction::CmltVectorZero => Some(VectorOperation::CompareLess),
            Instruction::CmleVectorZero => Some(VectorOperation::CompareLessOrEqual),
            Instruction::AbsVector => Some(VectorOperation::Absolute),
            Instruction::NegVector => Some(VectorOperation::Negate),
            Instruction::SrshlVector => Some(VectorOperation::RoundingShift(Signedness::Signed)),
            Instruction::UrshlVector => Some(VectorOperation::RoundingShift(Signedness::Unsigned)),
            Instruction::CmgtScalarZero => Some(VectorOperation::CompareGreater(Signedness::Signed)),
            Instruction::CmeqScalarZero => Some(VectorOperation::CompareEqual),
            Instruction::CmgeScalarZero => Some(VectorOperation::CompareGreaterOrEqual(Signedness::Signed)),
            Instruction::CmltScalarZero => Some(VectorOperation::CompareLess),
            Instruction::CmleScalarZero => Some(VectorOperation::CompareLessOrEqual),
            Instruction::AbsScalar => Some(VectorOperation::Absolute),
            Instruction::NegScalar => Some(VectorOperation::Negate),
            Instruction::SrshlScalar => Some(VectorOperation::RoundingShift(Signedness::Signed)),
            Instruction::UrshlScalar => Some(VectorOperation::RoundingShift(Signedness::Unsigned)),
            // The scalar forms: one doubleword element of the low 64 bits of each register.
            Instruction::AddScalar => Some(VectorOperation::Add),
            Instruction::SubScalar => Some(VectorOperation::Subtract),
            Instruction::CmeqScalar => Some(VectorOperation::CompareEqual),
            Instruction::CmgtScalar => Some(VectorOperation::CompareGreater(Signedness::Signed)),
            Instruction::CmhiScalar => Some(VectorOperation::CompareGreater(Signedness::Unsigned)),
            Instruction::CmgeScalar => Some(VectorOperation::CompareGreaterOrEqual(Signedness::Signed)),
            Instruction::CmhsScalar => Some(VectorOperation::CompareGreaterOrEqual(Signedness::Unsigned)),
            Instruction::CmtstScalar => Some(VectorOperation::TestBits),
            Instruction::SshlScalar => Some(VectorOperation::Shift(Signedness::Signed)),
            Instruction::UshlScalar => Some(VectorOperation::Shift(Signedness::Unsigned)),
            _ => None,
        }
    };
}

verus! {

/// The signedness U<29> gives an integer operation: 0 signed, 1 unsigned.
pub open spec fn signedness(u: nat) -> Signedness {
    if u == 0 {
        Signedness::Signed
    } else {
        Signedness::Unsigned
    }
}

/// Advanced SIMD three same, integer opcodes: 0, Q<30>, U<29>, 01110<28:24>, size<23:22>, 1<21>, Rm, opcode<15:11>,
/// 1<10>, Rn, Rd.
pub open spec fn three_same(u: nat, opcode: nat, size: Option<nat>) -> Option<VectorOperation> {
    let signedness = signedness(u);
    if opcode == 0b0_0000 {
        Some(VectorOperation::HalvingAdd(signedness))
    } else if opcode == 0b0_0010 {
        Some(VectorOperation::RoundingHalvingAdd(signedness))
    // The logical operations, by size: AND, BIC, ORR and ORN with U = 0; EOR with U = 1 and size 00.
    } else if opcode == 0b0_0011 {
        match size {
            Some(size) => if u == 0 && size == 0b00 {
                Some(VectorOperation::And)
            } else if u == 0 && size == 0b01 {
                Some(VectorOperation::BitClear)
            } else if u == 0 && size == 0b10 {
                Some(VectorOperation::Or)
            } else if u == 0 && size == 0b11 {
                Some(VectorOperation::OrNot)
            } else if u == 1 && size == 0b00 {
                Some(VectorOperation::ExclusiveOr)
            } else {
                None
            },
            None => None,
        }
    } else if opcode == 0b0_0100 {
        Some(VectorOperation::HalvingSubtract(signedness))
    // CMGT and CMHI.
    } else if opcode == 0b0_0110 {
        Some(VectorOperation::CompareGreater(signedness))
    // CMGE and CMHS.
    } else if opcode == 0b0_0111 {
        Some(VectorOperation::CompareGreaterOrEqual(signedness))
    } else if opcode == 0b0_1000 {
        Some(VectorOperation::Shift(signedness))
    } else if opcode == 0b0_1010 {
        Some(VectorOperation::RoundingShift(signedness))
    } else if opcode == 0b0_1100 {
        Some(VectorOperation::Maximum(signedness))
    } else if opcode == 0b0_1101 {
        Some(VectorOperation::Minimum(signedness))
    } else if opcode == 0b0_1110 {
        Some(VectorOperation::AbsoluteDifference(signedness))
    // ADD and SUB.
    } else if opcode == 0b1_0000 {
        Some(if u == 0 { VectorOperation::Add } else { VectorOperation::Subtract })
    // CMTST and CMEQ.
    } else if opcode == 0b1_0001 {
        Some(if u == 0 { VectorOperation::TestBits } else { VectorOperation::CompareEqual })
    // MUL, and PMUL with size 00.
    } else if opcode == 0b1_0011 && u == 0 {
        Some(VectorOperation::Multiply)
    } else if opcode == 0b1_0011 && size == Some(0nat) {
        Some(VectorOperation::PolynomialMultiply)
    } else if opcode == 0b1_0100 {
        Some(VectorOperation::Pairwise(PairwiseOperation::Maximum(signedness)))
    } else if opcode == 0b1_0101 {
        Some(VectorOperation::Pairwise(PairwiseOperation::Minimum(signedness)))
    // ADDP, U = 0.
    } else if opcode == 0b1_0111 && u == 0 {
        Some(VectorOperation::Pairwise(PairwiseOperation::Add))
    } else {
        None
    }
}

/// Advanced SIMD two-register miscellaneous and its scalar form, the integer compares with zero, ABS and NEG: U<29>,
/// opcode<16:12>.
pub open spec fn two_register_miscellaneous(u: nat, opcode: nat) -> Option<VectorOperation> {
    // CMGT and CMGE with zero.
    if opcode == 0b0_1000 {
        Some(
            if u == 0 {
                VectorOperation::CompareGreater(Signedness::Signed)
            } else {
                VectorOperation::CompareGreaterOrEqual(Signedness::Signed)
            },
        )
    // CMEQ and CMLE with zero.
    } else if opcode == 0b0_1001 {
        Some(if u == 0 { VectorOperation::CompareEqual } else { VectorOperation::CompareLessOrEqual })
    // CMLT with zero, U = 0.
    } else if opcode == 0b0_1010 && u == 0 {
        Some(VectorOperation::CompareLess)
    // ABS and NEG.
    } else if opcode == 0b0_1011 {
        Some(if u == 0 { VectorOperation::Absolute } else { VectorOperation::Negate })
    } else {
        None
    }
}

/// Advanced SIMD scalar three same, integer opcodes with size 11: U<29>, opcode<15:11>.
pub open spec fn scalar_three_same(u: nat, opcode: nat) -> Option<VectorOperation> {
    let signedness = signedness(u);
    if opcode == 0b0_0110 {
        Some(VectorOperation::CompareGreater(signedness))
    } else if opcode == 0b0_0111 {
        Some(VectorOperation::CompareGreaterOrEqual(signedness))
    } else if opcode == 0b0_1000 {
        Some(VectorOperation::Shift(signedness))
    } else if opcode == 0b0_1010 {
        Some(VectorOperation::RoundingShift(signedness))
    } else if opcode == 0b1_0000 {
        Some(if u == 0 { VectorOperation::Add } else { VectorOperation::Subtract })
    } else if opcode == 0b1_0001 {
        Some(if u == 0 { VectorOperation::TestBits } else { VectorOperation::CompareEqual })
    } else {
        None
    }
}

/// Advanced SIMD permute: opcode<14:12> 001 UZP1, 010 TRN1, 011 ZIP1, 101 UZP2, 110 TRN2, 111 ZIP2.
pub open spec fn permute(opcode: nat) -> Option<VectorOperation> {
    let part = if opcode < 0b100 { Part::First } else { Part::Second };
    let low = opcode % 0b100;
    if low == 0b01 {
        Some(VectorOperation::Unzip(part))
    } else if low == 0b10 {
        Some(VectorOperation::Transpose(part))
    } else if low == 0b11 {
        Some(VectorOperation::Zip(part))
    } else {
        None
    }
}

/// The operation Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s Advanced SIMD three
/// same, two-register miscellaneous and permute classes and their scalar forms; none for an encoding of no operation
/// this file models.
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_vector(fixed: FixedBits) -> Option<VectorOperation> {
    let u = fixed.field(29, 29);
    // The encoding index's op0<28:25> = x111, Data Processing -- Scalar Floating-Point and Advanced SIMD; its op0<31:28>
    // 0xx0 is a vector class (01110<28:24>), 01x1 a scalar one (01, U, 11110<28:24>).
    let vector = fixed.holds(31, 31, 0) && fixed.holds(28, 24, 0b0_1110);
    let scalar = fixed.holds(31, 30, 0b01) && fixed.holds(28, 24, 0b1_1110);
    if !fixed.holds(27, 25, 0b111) {
        None
    // Advanced SIMD three same: 1<21>, opcode<15:11>, 1<10>.
    } else if vector && fixed.holds(21, 21, 1) && fixed.holds(10, 10, 1) {
        match (u, fixed.field(15, 11)) {
            (Some(u), Some(opcode)) => three_same(u, opcode, fixed.field(23, 22)),
            _ => None,
        }
    // Advanced SIMD two-register miscellaneous: 10000<21:17>, opcode<16:12>, 10<11:10>.
    } else if vector && fixed.holds(21, 17, 0b1_0000) && fixed.holds(11, 10, 0b10) {
        match (u, fixed.field(16, 12)) {
            (Some(u), Some(opcode)) => two_register_miscellaneous(u, opcode),
            _ => None,
        }
    // Advanced SIMD permute: U<29> = 0, 0<21>, 0<15>, opcode<14:12>, 10<11:10>.
    } else if vector && fixed.holds(29, 29, 0) && fixed.holds(21, 21, 0) && fixed.holds(15, 15, 0) && fixed.holds(
        11,
        10,
        0b10,
    ) {
        match fixed.field(14, 12) {
            Some(opcode) => permute(opcode),
            None => None,
        }
    // Advanced SIMD scalar three same with size<23:22> 11: 1<21>, opcode<15:11>, 1<10>.
    } else if scalar && fixed.holds(23, 21, 0b111) && fixed.holds(10, 10, 1) {
        match (u, fixed.field(15, 11)) {
            (Some(u), Some(opcode)) => scalar_three_same(u, opcode),
            _ => None,
        }
    // Advanced SIMD scalar two-register miscellaneous with size<23:22> 11: 10000<21:17>, opcode<16:12>, 10<11:10>.
    } else if scalar && fixed.holds(23, 17, 0b11_1_0000) && fixed.holds(11, 10, 0b10) {
        match (u, fixed.field(16, 12)) {
            (Some(u), Some(opcode)) => two_register_miscellaneous(u, opcode),
            _ => None,
        }
    } else {
        None
    }
}

/// The operation the vector table gives the instruction.
spec fn vector_family(instruction: Instruction<Infallible>) -> Option<VectorOperation> {
    vector_table!(instruction)
}

/// Whether the vector table gives the instruction the operation Arm's decode gives its fixed bits.
spec fn is_vector_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| vector_family(instruction) == decoded_vector(fixed)
}

/// The vector table gives every instruction the operation Arm's decode gives its fixed bits: Verus's interpreter
/// evaluates both for every listed variant with its fixed bits.
proof fn lemma_vector_table(instruction: Instruction<Infallible>)
    ensures
        vector_family(instruction) == decoded_vector(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_vector_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_vector_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_vector_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_vector_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_vector_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_vector_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_vector_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_vector_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_vector_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_vector_decoded())) by (compute_only);
    }
    assert(is_vector_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_vector(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_vector_decoded(), instruction);
    }
}

/// The operation of each modeled instruction of this kind, none for every other instruction.
pub const fn to_vector_operation(instruction: Instruction<Infallible>) -> (operation: Option<VectorOperation>)
    ensures
        operation == decoded_vector(fixed_bits(instruction)),
{
    proof {
        lemma_vector_table(instruction);
    }
    vector_table!(instruction)
}

} // verus!

/// The element of `esize` bits at the index.
fn element(vector: u128, index: u32, esize: u32) -> u128 {
    (vector >> (index * esize)) & (u128::MAX >> (u128::BITS - esize))
}

/// The element as an integer, signed or not.
fn to_integer(value: u128, esize: u32, signedness: Signedness) -> i128 {
    match signedness {
        Signedness::Unsigned => value as i128,
        Signedness::Signed => ((value << (u128::BITS - esize)) as i128) >> (u128::BITS - esize),
    }
}

/// The carry-less product's low byte.
fn polynomial_multiply(first: u128, second: u128) -> u128 {
    (0..u8::BITS)
        .filter(|bit| second >> bit & 1 != 0)
        .fold(0, |product, bit| product ^ (first << bit))
}

/// One element of the result from one element of each operand.
fn apply(operation: VectorOperation, first: u128, second: u128, esize: u32) -> u128 {
    use VectorOperation as O;
    let all_ones = u128::MAX >> (u128::BITS - esize);
    let ones_if = |holds: bool| if holds { all_ones } else { 0 };
    let integers = |signedness| {
        (
            to_integer(first, esize, signedness),
            to_integer(second, esize, signedness),
        )
    };
    let value = match operation {
        O::Multiply if crate::planted::is(469) && esize == u16::BITS => {
            (first & 0xFF).wrapping_mul(second & 0xFF)
        }
        O::PolynomialMultiply if crate::planted::is(468) => {
            polynomial_multiply(first, second & 0x7F)
        }
        O::CompareGreater(_) if crate::planted::is(460) => ones_if(first > second),
        O::RoundingHalvingAdd(signedness) if crate::planted::is(470) => {
            let (first, second) = integers(signedness);
            ((first + second) >> 1) as u128
        }
        O::AbsoluteDifference(_) if crate::planted::is(471) => first.abs_diff(second),
        O::TestBits if crate::planted::is(472) => ones_if(first & second == 0),
        O::BitClear if crate::planted::is(473) => !first & second,
        O::Shift(signedness) if crate::planted::any(&[463, 464]) => {
            let shift = to_integer(second & u128::from(u8::MAX), u8::BITS, Signedness::Signed);
            let value = to_integer(first, esize, signedness);
            if shift >= 0 {
                value.checked_shl(shift as u32).unwrap_or(0) as u128
            } else {
                let right = shift.unsigned_abs().min(u128::from(i128::BITS - 1)) as u32;
                if crate::planted::is(463) {
                    // As SRSHL: adds the rounding bit below the result.
                    ((value + (1 << (right - 1))) >> right) as u128
                } else {
                    (to_integer(first, esize, Signedness::Signed) >> right) as u128
                }
            }
        }
        O::Add => first.wrapping_add(second),
        O::Subtract => first.wrapping_sub(second),
        O::Multiply => first.wrapping_mul(second),
        O::PolynomialMultiply => polynomial_multiply(first, second),
        O::And => first & second,
        O::BitClear => first & !second,
        O::Or => first | second,
        O::OrNot => first | !second,
        O::ExclusiveOr => first ^ second,
        O::CompareEqual => ones_if(first == second),
        O::CompareGreater(signedness) => {
            let (first, second) = integers(signedness);
            ones_if(first > second)
        }
        O::CompareGreaterOrEqual(signedness) => {
            let (first, second) = integers(signedness);
            ones_if(first >= second)
        }
        O::CompareLess => {
            let (first, second) = integers(Signedness::Signed);
            ones_if(first < second)
        }
        O::CompareLessOrEqual => {
            let (first, second) = integers(Signedness::Signed);
            ones_if(first <= second)
        }
        O::Absolute => to_integer(first, esize, Signedness::Signed).unsigned_abs(),
        O::Negate => first.wrapping_neg(),
        O::RoundingShift(signedness) => {
            // [SRSHL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRSHL--Signed-rounding-shift-left--register--):
            // the element plus half of the last bit shifted out, shifted by the signed low byte of the second.
            let shift = to_integer(second & u128::from(u8::MAX), u8::BITS, Signedness::Signed);
            let value = to_integer(first, esize, signedness);
            if shift >= 0 {
                value.checked_shl(shift as u32).unwrap_or(0) as u128
            } else {
                // (value + 2^(right - 1)) >> right, as a shift by right - 1, the rounding bit added, and one more shift,
                // which no sum overflows for any right shift up to 128.
                let right = shift.unsigned_abs() as u32;
                (((value >> (right - 1)) + 1) >> 1) as u128
            }
        }
        O::TestBits => ones_if(first & second != 0),
        O::Maximum(signedness) => {
            let (low, high) = integers(signedness);
            low.max(high) as u128
        }
        O::Minimum(signedness) => {
            let (low, high) = integers(signedness);
            low.min(high) as u128
        }
        O::AbsoluteDifference(signedness) => {
            let (first, second) = integers(signedness);
            first.abs_diff(second)
        }
        O::HalvingAdd(signedness) => {
            let (first, second) = integers(signedness);
            ((first + second) >> 1) as u128
        }
        O::HalvingSubtract(signedness) => {
            let (first, second) = integers(signedness);
            ((first - second) >> 1) as u128
        }
        O::RoundingHalvingAdd(signedness) => {
            let (first, second) = integers(signedness);
            ((first + second + 1) >> 1) as u128
        }
        O::Shift(signedness) => {
            // The shift is the signed low byte of the second element.
            let shift = to_integer(second & u128::from(u8::MAX), u8::BITS, Signedness::Signed);
            let value = to_integer(first, esize, signedness);
            if shift >= 0 {
                value.checked_shl(shift as u32).unwrap_or(0) as u128
            } else {
                let right = shift.unsigned_abs().min(u128::from(i128::BITS - 1)) as u32;
                (value >> right) as u128
            }
        }
        O::Pairwise(_) | O::Unzip(_) | O::Transpose(_) | O::Zip(_) => {
            unreachable!("taken whole by `simulate_vector`")
        }
    };
    value & all_ones
}

/// Applies the operation to the registers the operands name and writes the destination; changes nothing when the
/// encoding is undefined, which the list's reserved values already make it.
pub fn simulate_vector<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operands: &[Operand],
    operation: VectorOperation,
) -> Result<(), Exception> {
    use VectorOperation as O;
    let mut sources = [0_u128; 2];
    let mut count = 0;
    let mut destination = None;
    // A scalar form names its registers as one floating-point precision, a vector form as vectors.
    let mut scalar = false;
    for operand in operands {
        let (number, access) = match *operand {
            Operand::VectorRegister { number, access } => (number, access),
            Operand::FloatingPointRegister { number, access, .. } => {
                scalar = true;
                (number, access)
            }
            _ => continue,
        };
        match access {
            OperandAccess::Read => {
                sources[count] = processor.vector_registers[number.read(word) as usize];
                count += 1;
            }
            OperandAccess::Written => destination = Some(number.read(word)),
        }
    }
    // The syntax names Rn before Rm.
    let [first, second] = sources;
    let datasize = if Q.read(word) != 0 && !scalar {
        VECTOR_BITS
    } else {
        HALF_VECTOR_BITS
    };
    let bitwise = matches!(
        operation,
        O::And | O::BitClear | O::Or | O::OrNot | O::ExclusiveOr | O::PolynomialMultiply
    );
    let esize = if bitwise {
        u8::BITS
    } else if scalar {
        u64::BITS
    } else {
        u8::BITS << SIZE.read(word)
    };
    let elements = datasize / esize;
    let low = |vector: u128| vector & (u128::MAX >> (u128::BITS - datasize));
    let (first, second) = (low(first), low(second));
    let mut result = 0_u128;
    let mut put = |index: u32, value: u128| result |= value << (index * esize);
    // Elements counted over the second operand above the first, as the pseudocode's concatenation has them.
    let joined = |index: u32| {
        if index < elements {
            element(first, index, esize)
        } else {
            element(second, index - elements, esize)
        }
    };
    let half = elements / 2;
    match operation {
        O::Pairwise(pairwise) => {
            for index in 0..elements {
                let (low, high) = if crate::planted::is(465) {
                    (
                        element(first, (2 * index) % elements, esize),
                        element(first, (2 * index + 1) % elements, esize),
                    )
                } else {
                    (joined(2 * index), joined(2 * index + 1))
                };
                let value = match pairwise {
                    PairwiseOperation::Maximum(_) if crate::planted::is(466) => low.max(high),
                    PairwiseOperation::Add => apply(O::Add, low, high, esize),
                    PairwiseOperation::Maximum(signedness) => {
                        apply(O::Maximum(signedness), low, high, esize)
                    }
                    PairwiseOperation::Minimum(signedness) => {
                        apply(O::Minimum(signedness), low, high, esize)
                    }
                };
                put(index, value);
            }
        }
        O::Unzip(part) => {
            for index in 0..elements {
                let taken = 2 * index + u32::from(part == Part::Second);
                if crate::planted::is(461) {
                    // The concatenation the other way round: the first operand above the second.
                    let reversed = (taken + elements) % (2 * elements);
                    put(index, joined(reversed));
                } else {
                    put(index, joined(taken));
                }
            }
        }
        O::Transpose(part) => {
            for pair in 0..half {
                let taken = 2 * pair + u32::from(part == Part::Second);
                put(2 * pair, element(first, taken, esize));
                let second_taken = if crate::planted::is(467) {
                    taken + 1
                } else {
                    taken
                };
                put(2 * pair + 1, element(second, second_taken, esize));
            }
        }
        O::Zip(part) => {
            let base = if part == Part::Second { half } else { 0 };
            let base = if crate::planted::is(474) && part == Part::Second {
                base - 1
            } else {
                base
            };
            for pair in 0..half {
                put(2 * pair, element(first, base + pair, esize));
                put(2 * pair + 1, element(second, base + pair, esize));
            }
        }
        _ => {
            let computed = if crate::planted::is(458) {
                elements - 1
            } else {
                elements
            };
            for index in 0..computed {
                let second_index = if crate::planted::is(459) {
                    (index + 1) % elements
                } else {
                    index
                };
                put(
                    index,
                    apply(
                        operation,
                        element(first, index, esize),
                        element(second, second_index, esize),
                        esize,
                    ),
                );
            }
        }
    }
    if let Some(number) = destination {
        let kept = if crate::planted::is(462) && datasize == HALF_VECTOR_BITS {
            processor.vector_registers[number as usize] >> HALF_VECTOR_BITS << HALF_VECTOR_BITS
        } else {
            0
        };
        processor.vector_registers[number as usize] = result + kept;
    }
    Ok(())
}
