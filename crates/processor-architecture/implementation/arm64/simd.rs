//! The Advanced SIMD instructions of three registers of one arrangement: element by element, pairwise or permuting,
//! as Arm's pseudocode loops over the elements (for example [ADD (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/ADD--vector---Add--vector--)).

use core::convert::Infallible;

use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, lemma2_to64_rest,
    pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::{
    lemma_u128_low_bits_mask_is_mod, lemma_u128_shl_is_mul, lemma_u128_shr_is_div,
    lemma_unsigned_int_max_is_pow2_minus_1, low_bits_mask,
};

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
#[cfg(verus_keep_ghost)]
use crate::pseudocode::{ones, sint, uint};
use crate::{Exception, Instruction, Processor};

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

verus! {

/// Q<30>: whether a vector form uses the whole register or its low 64 bits.
pub const Q: Field = Field { lowest_bit: 30, width: 1 };

/// size<23:22>: a vector form's element is a byte shifted left by it.
pub const SIZE: Field = Field { lowest_bit: 22, width: 2 };

/// The bits of a byte and of a half and a whole vector register.
const BYTE_BITS: u32 = 8;
const HALF_VECTOR_BITS: u32 = 64;
const VECTOR_BITS: u32 = 128;

/// 2^66, a multiple of every element's 2^esize and above every integer an element operation makes.
const BIAS: i128 = 0x4_0000_0000_0000_0000;

/// Whether the size is one of an element's: a byte, halfword, word or doubleword.
pub open spec fn is_element_size(esize: nat) -> bool {
    esize == 8 || esize == 16 || esize == 32 || esize == 64
}

/// The registers a vector instruction's operands name, in the order of the syntax: the one it writes, whether it names
/// them as one floating-point precision (a scalar form), and the value of each one it reads; none where a register
/// operand's field does not fit or names no register, or where a third one is read.
pub open spec fn vector_operands<L>(processor: Processor<L>, word: u32, operands: Seq<Operand>) -> Option<
    (Option<u32>, bool, Seq<u128>),
>
    decreases operands.len(),
{
    if operands.len() == 0 {
        Some((None, false, Seq::empty()))
    } else {
        match vector_operands(processor, word, operands.drop_last()) {
            None => None,
            Some((destination, scalar, sources)) => match operands.last() {
                Operand::VectorRegister { number, access } =>
                    register_named(processor, word, number, access, destination, scalar, sources),
                Operand::FloatingPointRegister { number, access, .. } =>
                    register_named(processor, word, number, access, destination, true, sources),
                _ => Some((destination, scalar, sources)),
            },
        }
    }
}

/// The registers named so far with one more register operand: the register it writes, or its value after the ones it
/// reads; none where its field does not fit or names no register, or where it is a third one read.
pub open spec fn register_named<L>(
    processor: Processor<L>,
    word: u32,
    number: Field,
    access: OperandAccess,
    destination: Option<u32>,
    scalar: bool,
    sources: Seq<u128>,
) -> Option<(Option<u32>, bool, Seq<u128>)> {
    if !number.fits() || number.value(word) >= 32 {
        None
    } else {
        match access {
            OperandAccess::Read => if sources.len() < 2 {
                Some((destination, scalar, sources.push(processor.vector_registers@[number.value(word) as int])))
            } else {
                None
            },
            OperandAccess::Written => Some((Some(number.value(word) as u32), scalar, sources)),
        }
    }
}

/// Whether the operation takes its operands bit by bit, as one string of bytes: AND, BIC, ORR, ORN, EOR and PMUL.
pub open spec fn is_bitwise(operation: VectorOperation) -> bool {
    operation is And || operation is BitClear || operation is Or || operation is OrNot || operation is ExclusiveOr
        || operation is PolynomialMultiply
}

/// Whether the operation moves elements around rather than computing each from the operands' elements at its index.
pub open spec fn is_rearranging(operation: VectorOperation) -> bool {
    operation is Pairwise || operation is Unzip || operation is Transpose || operation is Zip
}

/// datasize: 128 where a vector form's Q is 1, else 64, which a scalar form always uses.
pub open spec fn data_size(word: u32, scalar: bool) -> nat {
    if Q.value(word) != 0 && !scalar {
        128
    } else {
        64
    }
}

/// esize: 8 for the bitwise operations, 64 for a scalar form, else `8 << UInt(size)`.
pub open spec fn element_size(operation: VectorOperation, word: u32, scalar: bool) -> nat {
    if is_bitwise(operation) {
        8
    } else if scalar {
        64
    } else {
        8 * pow2(SIZE.value(word))
    }
}

/// `Elem[vector, index, esize]`, as an unsigned value.
pub open spec fn element_of(vector: u128, index: nat, esize: nat) -> int {
    uint(vector as int / (pow2(index * esize) as int), esize)
}

/// `Int(element, unsigned)`: the element's value as a signed or unsigned integer.
pub open spec fn integer_of(element: int, esize: nat, signedness: Signedness) -> int {
    match signedness {
        Signedness::Signed => sint(element, esize),
        Signedness::Unsigned => element,
    }
}

/// All ones where the comparison holds, else zero.
pub open spec fn ones_where(holds: bool, esize: nat) -> int {
    if holds {
        ones(esize)
    } else {
        0
    }
}

/// `Abs(value)`.
pub open spec fn absolute(value: int) -> int {
    if value < 0 {
        -value
    } else {
        value
    }
}

/// `Max(first, second)`.
pub open spec fn maximum(first: int, second: int) -> int {
    if first >= second {
        first
    } else {
        second
    }
}

/// `Min(first, second)`.
pub open spec fn minimum(first: int, second: int) -> int {
    if first <= second {
        first
    } else {
        second
    }
}

/// The shift of SSHL, USHL, SRSHL and URSHL: `SInt(element<7:0>)`.
pub open spec fn shift_of(element: int) -> int {
    sint(element, 8)
}

/// `(value + round_const) << shift` of an integer, a negative shift moving it right and rounding down, with
/// `round_const` `1 << (-shift - 1)` where the shift rounds and is negative, else 0.
pub open spec fn shifted(value: int, shift: int, rounding: bool) -> int {
    if shift >= 0 {
        value * pow2(shift as nat)
    } else {
        (value + if rounding {
            pow2((-shift - 1) as nat) as int
        } else {
            0
        }) / (pow2((-shift) as nat) as int)
    }
}

/// [PolynomialMult](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-crypto#impl-shared.PolynomialMult.2)
/// over the first `bits` bits of `first`: the second shifted left by each set bit's index, joined by exclusive OR.
pub open spec fn polynomial_product(first: u128, second: u128, bits: nat) -> u128
    decreases bits,
{
    if bits == 0 {
        0
    } else {
        polynomial_product(first, second, (bits - 1) as nat) ^ if (first >> ((bits - 1) as u128)) & 1 == 1 {
            second << ((bits - 1) as u128)
        } else {
            0
        }
    }
}

/// The element an element-by-element operation makes of one element of each operand, `esize` bits each, as its
/// pseudocode's loop body assigns `Elem[result, e, esize]`; a second operand the instruction does not name is zero.
pub open spec fn element_value(operation: VectorOperation, first: int, second: int, esize: nat) -> int {
    let signed = (sint(first, esize), sint(second, esize));
    match operation {
        VectorOperation::Add => uint(first + second, esize),
        VectorOperation::Subtract => uint(first - second, esize),
        VectorOperation::Multiply => uint(first * second, esize),
        VectorOperation::PolynomialMultiply => uint(polynomial_product(first as u128, second as u128, esize) as int, esize),
        VectorOperation::And => uint(((first as u128) & (second as u128)) as int, esize),
        VectorOperation::BitClear => uint(((first as u128) & !(second as u128)) as int, esize),
        VectorOperation::Or => uint(((first as u128) | (second as u128)) as int, esize),
        VectorOperation::OrNot => uint(((first as u128) | !(second as u128)) as int, esize),
        VectorOperation::ExclusiveOr => uint(((first as u128) ^ (second as u128)) as int, esize),
        VectorOperation::CompareEqual => ones_where(first == second, esize),
        VectorOperation::CompareGreater(signedness) => ones_where(
            integer_of(first, esize, signedness) > integer_of(second, esize, signedness),
            esize,
        ),
        VectorOperation::CompareGreaterOrEqual(signedness) => ones_where(
            integer_of(first, esize, signedness) >= integer_of(second, esize, signedness),
            esize,
        ),
        VectorOperation::CompareLess => ones_where(signed.0 < signed.1, esize),
        VectorOperation::CompareLessOrEqual => ones_where(signed.0 <= signed.1, esize),
        VectorOperation::Absolute => uint(absolute(signed.0), esize),
        VectorOperation::Negate => uint(-signed.0, esize),
        VectorOperation::RoundingShift(signedness) => uint(
            shifted(integer_of(first, esize, signedness), shift_of(second), true),
            esize,
        ),
        VectorOperation::TestBits => ones_where(((first as u128) & (second as u128)) != 0, esize),
        VectorOperation::Maximum(signedness) => uint(
            maximum(integer_of(first, esize, signedness), integer_of(second, esize, signedness)),
            esize,
        ),
        VectorOperation::Minimum(signedness) => uint(
            minimum(integer_of(first, esize, signedness), integer_of(second, esize, signedness)),
            esize,
        ),
        VectorOperation::AbsoluteDifference(signedness) => uint(
            absolute(integer_of(first, esize, signedness) - integer_of(second, esize, signedness)),
            esize,
        ),
        VectorOperation::HalvingAdd(signedness) => uint(
            (integer_of(first, esize, signedness) + integer_of(second, esize, signedness)) / 2,
            esize,
        ),
        VectorOperation::HalvingSubtract(signedness) => uint(
            (integer_of(first, esize, signedness) - integer_of(second, esize, signedness)) / 2,
            esize,
        ),
        VectorOperation::RoundingHalvingAdd(signedness) => uint(
            (integer_of(first, esize, signedness) + integer_of(second, esize, signedness) + 1) / 2,
            esize,
        ),
        VectorOperation::Shift(signedness) => uint(
            shifted(integer_of(first, esize, signedness), shift_of(second), false),
            esize,
        ),
        // Taken whole by `result_element`.
        VectorOperation::Pairwise(_) | VectorOperation::Unzip(_) | VectorOperation::Transpose(_)
        | VectorOperation::Zip(_) => 0,
    }
}

/// The element-by-element operation a pairwise one applies to two neighbouring elements.
pub open spec fn pairwise_operation(operation: PairwiseOperation) -> VectorOperation {
    match operation {
        PairwiseOperation::Add => VectorOperation::Add,
        PairwiseOperation::Maximum(signedness) => VectorOperation::Maximum(signedness),
        PairwiseOperation::Minimum(signedness) => VectorOperation::Minimum(signedness),
    }
}

/// 0 for the first part, 1 for the second.
pub open spec fn part_index(part: Part) -> nat {
    match part {
        Part::First => 0,
        Part::Second => 1,
    }
}

/// `Elem[operand2:operand1, index, esize]`: the elements of the second operand above the first's.
pub open spec fn joined_element(first: u128, second: u128, index: nat, elements: nat, esize: nat) -> int {
    if index < elements {
        element_of(first, index, esize)
    } else {
        element_of(second, (index - elements) as nat, esize)
    }
}

/// `Elem[result, index, esize]` as the operation's pseudocode assigns it, of `elements` elements: from the operands'
/// elements at the index; for a pairwise one from two neighbouring elements of the second operand above the first; for
/// UZP1 and UZP2 the even or odd element of the second above the first; for TRN1 and TRN2 the even or odd element of
/// each operand in turn; for ZIP1 and ZIP2 one element of the lower or upper half of each in turn (zero above the
/// pairs where the count is odd).
pub open spec fn result_element(
    operation: VectorOperation,
    first: u128,
    second: u128,
    index: nat,
    elements: nat,
    esize: nat,
) -> int {
    let pairs = elements / 2;
    match operation {
        VectorOperation::Pairwise(pairwise) => element_value(
            pairwise_operation(pairwise),
            joined_element(first, second, 2 * index, elements, esize),
            joined_element(first, second, 2 * index + 1, elements, esize),
            esize,
        ),
        VectorOperation::Unzip(part) => joined_element(first, second, 2 * index + part_index(part), elements, esize),
        VectorOperation::Transpose(part) => if index >= 2 * pairs {
            0
        } else if index % 2 == 0 {
            element_of(first, 2 * (index / 2) + part_index(part), esize)
        } else {
            element_of(second, 2 * (index / 2) + part_index(part), esize)
        },
        VectorOperation::Zip(part) => if index >= 2 * pairs {
            0
        } else if index % 2 == 0 {
            element_of(first, part_index(part) * pairs + index / 2, esize)
        } else {
            element_of(second, part_index(part) * pairs + index / 2, esize)
        },
        _ => element_value(operation, element_of(first, index, esize), element_of(second, index, esize), esize),
    }
}

/// The result of the first `count` elements: each at its place, `esize` bits apart, the rest zero.
pub open spec fn vector_result(
    operation: VectorOperation,
    first: u128,
    second: u128,
    elements: nat,
    esize: nat,
    count: nat,
) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        vector_result(operation, first, second, elements, esize, (count - 1) as nat) + result_element(
            operation,
            first,
            second,
            (count - 1) as nat,
            elements,
            esize,
        ) * pow2(((count - 1) * esize) as nat)
    }
}

/// What the vector instruction does with its operands in the word: UNDEFINED where an operand names no register, else
/// the register it writes and its value, `V[d, datasize] = result` with the bits above datasize zero, where it writes
/// one. Arm's pseudocode for each encoding class (for example
/// [ADD (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/ADD--vector---Add--vector--))
/// reads `operand1 = V[n, datasize]` and `operand2 = V[m, datasize]` (zero for a compare with zero, ABS and NEG) and
/// loops over `datasize DIV esize` elements.
pub open spec fn vector_effect<L>(processor: Processor<L>, word: u32, operands: Seq<Operand>, operation: VectorOperation)
    -> Result<Option<(u32, u128)>, Exception>
{
    match vector_operands(processor, word, operands) {
        None => Err(Exception::UndefinedInstruction),
        Some((None, _, _)) => Ok(None),
        Some((Some(number), scalar, sources)) => {
            let first = if sources.len() > 0 { sources[0] } else { 0 };
            let second = if sources.len() > 1 { sources[1] } else { 0 };
            let esize = element_size(operation, word, scalar);
            let elements = data_size(word, scalar) / esize;
            Ok(Some((number, vector_result(operation, first, second, elements, esize, elements) as u128)))
        },
    }
}

/// A refusal anywhere in the operands refuses the whole list.
proof fn lemma_vector_operands_refused<L>(processor: Processor<L>, word: u32, operands: Seq<Operand>, at: int)
    requires
        0 <= at <= operands.len(),
        vector_operands(processor, word, operands.take(at)) is None,
    ensures
        vector_operands(processor, word, operands) is None,
    decreases operands.len() - at,
{
    if at < operands.len() {
        assert(operands.take(at + 1).drop_last() =~= operands.take(at));
        lemma_vector_operands_refused(processor, word, operands, at + 1);
    } else {
        assert(operands.take(at) =~= operands);
    }
}

/// The concrete powers of two an element's arithmetic uses.
proof fn lemma_powers()
    ensures
        pow2(66) == 0x4_0000_0000_0000_0000,
        pow2(128) == 0x1_0000_0000_0000_0000_0000_0000_0000_0000,
        pow2(1) == 2,
        pow2(8) == 0x100,
        pow2(7) == 0x80,
        pow2(15) == 0x8000,
        pow2(16) == 0x1_0000,
        pow2(31) == 0x8000_0000,
        pow2(32) == 0x1_0000_0000,
        pow2(63) == 0x8000_0000_0000_0000,
        pow2(64) == 0x1_0000_0000_0000_0000,
{
    lemma2_to64();
    lemma2_to64_rest();
    lemma_pow2_adds(64, 2);
    lemma_unsigned_int_max_is_pow2_minus_1();
}

/// An element's mask, its `esize` low bits set.
fn to_element_mask(esize: u32) -> (mask: u128)
    requires
        is_element_size(esize as nat),
    ensures
        mask as int == ones(esize as nat),
        mask == low_bits_mask(esize as nat) as u128,
{
    proof {
        lemma_powers();
    }
    if esize == u8::BITS {
        0xFF
    } else if esize == u16::BITS {
        0xFFFF
    } else if esize == u32::BITS {
        0xFFFF_FFFF
    } else {
        0xFFFF_FFFF_FFFF_FFFF
    }
}

/// A value's low `esize` bits: the mask is the value modulo 2^esize, below 2^esize.
proof fn lemma_masked(value: u128, esize: u32)
    requires
        is_element_size(esize as nat),
    ensures
        (value & (low_bits_mask(esize as nat) as u128)) as int == uint(value as int, esize as nat),
        (value & (low_bits_mask(esize as nat) as u128)) < pow2(esize as nat),
{
    lemma_powers();
    lemma_u128_low_bits_mask_is_mod(value, esize as nat);
    lemma_pow2_pos(esize as nat);
    vstd::arithmetic::div_mod::lemma_mod_pos_bound(value as int, pow2(esize as nat) as int);
}

/// `Elem[vector, index, esize]`, as an unsigned value below 2^esize.
fn to_element(vector: u128, index: u32, esize: u32) -> (element: u128)
    requires
        is_element_size(esize as nat),
        (index + 1) * esize <= 128,
    ensures
        element as int == element_of(vector, index as nat, esize as nat),
        element < pow2(esize as nat),
{
    proof {
        assert(index * esize < 128) by (nonlinear_arith)
            requires
                (index + 1) * esize <= 128,
                esize > 0;
    }
    let shift = (index * esize) as u128;
    proof {
        lemma_u128_shr_is_div(vector, shift);
        lemma_masked(vector >> shift, esize);
    }
    (vector >> shift) & to_element_mask(esize)
}

/// `value<esize-1:0>` of an integer, as an unsigned value below 2^esize.
fn to_truncated(value: i128, esize: u32) -> (truncated: u128)
    requires
        is_element_size(esize as nat),
        -BIAS <= value < 2 * BIAS,
    ensures
        truncated as int == uint(value as int, esize as nat),
        truncated < pow2(esize as nat),
{
    let biased = (value + BIAS) as u128;
    proof {
        lemma_powers();
        lemma_masked(biased, esize);
        lemma_pow2_adds(esize as nat, (66 - esize) as nat);
        lemma_pow2_pos(esize as nat);
        vstd::arithmetic::div_mod::lemma_mod_multiples_vanish(
            pow2((66 - esize) as nat) as int,
            value as int,
            pow2(esize as nat) as int,
        );
        assert(pow2(esize as nat) * pow2((66 - esize) as nat) == pow2(66));
        assert(pow2(esize as nat) as int * pow2((66 - esize) as nat) as int + value as int == biased as int);
    }
    biased & to_element_mask(esize)
}

/// `Int(element, unsigned)` of an element below 2^esize.
fn to_integer(element: u128, esize: u32, signedness: Signedness) -> (value: i128)
    requires
        is_element_size(esize as nat),
        element < pow2(esize as nat),
    ensures
        value as int == integer_of(element as int, esize as nat, signedness),
        -0x8000_0000_0000_0000 <= value < 0x1_0000_0000_0000_0000,
        uint(value as int, esize as nat) == element as int,
{
    proof {
        lemma_powers();
        lemma_pow2_pos(esize as nat);
        vstd::arithmetic::div_mod::lemma_small_mod(element as nat, pow2(esize as nat));
    }
    let full = to_element_mask(esize) as i128 + 1;
    match signedness {
        Signedness::Unsigned => element as i128,
        Signedness::Signed => if element as i128 >= full / 2 {
            proof {
                vstd::arithmetic::div_mod::lemma_mod_multiples_vanish(1, element as int - full, full as int);
            }
            element as i128 - full
        } else {
            element as i128
        },
    }
}

/// `value >> shift` of an integer, its quotient by 2^shift rounded down, for a shift up to 64.
fn to_divided(value: i128, shift: u32) -> (quotient: i128)
    requires
        shift <= 64,
        -BIAS <= value < BIAS,
    ensures
        quotient as int == value as int / (pow2(shift as nat) as int),
        -BIAS <= quotient < 2 * BIAS,
{
    proof {
        lemma_powers();
        lemma_pow2_pos(shift as nat);
        lemma_pow2_pos((66 - shift) as nat);
        lemma_pow2_adds((66 - shift) as nat, shift as nat);
        if shift > 0 {
            lemma_pow2_strictly_increases((66 - shift) as nat, 66);
        }
        lemma_u128_shl_is_mul(1, (66 - shift) as u128);
        // (value + 2^(66 - shift) * 2^shift) / 2^shift is value / 2^shift + 2^(66 - shift).
        vstd::arithmetic::div_mod::lemma_hoist_over_denominator(
            value as int,
            pow2((66 - shift) as nat) as int,
            pow2(shift as nat),
        );
    }
    let biased = (value + BIAS) as u128;
    let amount = shift as u128;
    let step = 1u128 << ((66 - shift) as u128);
    proof {
        lemma_u128_shr_is_div(biased, amount);
        assert(biased >> amount <= biased) by (bit_vector);
    }
    (biased >> amount) as i128 - step as i128
}

/// SSHL, USHL, SRSHL or URSHL of one element: `(Int(element, unsigned) + round_const) << shift`, its low `esize`
/// bits.
fn to_shifted(element: u128, value: i128, shift: i128, rounding: bool, esize: u32) -> (result: u128)
    requires
        is_element_size(esize as nat),
        element < pow2(esize as nat),
        uint(value as int, esize as nat) == element as int,
        -0x8000_0000_0000_0000 <= value < 0x1_0000_0000_0000_0000,
        -128 <= shift < 128,
    ensures
        result as int == uint(shifted(value as int, shift as int, rounding), esize as nat),
        result < pow2(esize as nat),
{
    proof {
        lemma_powers();
        lemma_pow2_pos(esize as nat);
    }
    let mask = to_element_mask(esize);
    if shift >= 0 {
        if shift >= esize as i128 {
            proof {
                // value * 2^shift is value * 2^(shift - esize) times 2^esize.
                let (m, rest) = (pow2(esize as nat) as int, pow2((shift - esize) as nat) as int);
                lemma_pow2_adds(esize as nat, (shift - esize) as nat);
                vstd::arithmetic::mul::lemma_mul_is_associative(value as int, rest, m);
                vstd::arithmetic::div_mod::lemma_mod_multiples_basic(value as int * rest, m);
                assert(pow2(shift as nat) == rest * m);
            }
            0
        } else {
            let amount = shift as u128;
            proof {
                let (m, factor) = (pow2(esize as nat) as int, pow2(shift as nat) as int);
                lemma_pow2_adds(esize as nat, shift as nat);
                lemma_pow2_strictly_increases((esize + shift) as nat, 128);
                lemma_pow2_pos(shift as nat);
                vstd::arithmetic::mul::lemma_mul_strict_inequality(element as int, m, factor);
                lemma_u128_shl_is_mul(element, amount);
                lemma_masked(element << amount, esize);
                vstd::arithmetic::div_mod::lemma_mul_mod_noop_left(value as int, factor, m);
            }
            (element << amount) & mask
        }
    } else {
        let right = (-shift) as u32;
        if right > 64 {
            proof {
                let d = pow2(right as nat) as int;
                lemma_pow2_strictly_increases(64, right as nat);
                if right - 1 > 64 {
                    lemma_pow2_strictly_increases(64, (right - 1) as nat);
                }
                lemma2_to64();
                if rounding {
                    lemma_pow2_adds((right - 1) as nat, 1);
                    vstd::arithmetic::div_mod::lemma_basic_div(value as int + pow2((right - 1) as nat) as int, d);
                    vstd::arithmetic::div_mod::lemma_small_mod(0, pow2(esize as nat));
                } else if value < 0 {
                    vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(value as int, d, -1, value as int + d);
                    vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(
                        -1,
                        pow2(esize as nat) as int,
                        -1,
                        pow2(esize as nat) - 1,
                    );
                } else {
                    vstd::arithmetic::div_mod::lemma_basic_div(value as int, d);
                    vstd::arithmetic::div_mod::lemma_small_mod(0, pow2(esize as nat));
                }
            }
            if !rounding && value < 0 {
                mask
            } else {
                0
            }
        } else {
            let round = if rounding {
                proof {
                    lemma_pow2_strictly_increases((right - 1) as nat, 64);
                    lemma_u128_shl_is_mul(1, (right - 1) as u128);
                    if right - 1 < 63 {
                        lemma_pow2_strictly_increases((right - 1) as nat, 63);
                    }
                }
                (1u128 << ((right - 1) as u128)) as i128
            } else {
                0
            };
            to_truncated(to_divided(value + round, right), esize)
        }
    }
}

/// PolynomialMult over the first `bits` bits of `first`.
fn to_polynomial_product(first: u128, second: u128, bits: u32) -> (product: u128)
    requires
        bits <= 128,
    ensures
        product == polynomial_product(first, second, bits as nat),
{
    let mut product: u128 = 0;
    let mut bit: u32 = 0;
    while bit < bits
        invariant
            bit <= bits <= 128,
            product == polynomial_product(first, second, bit as nat),
        decreases bits - bit,
    {
        if (first >> (bit as u128)) & 1 == 1 {
            product ^= second << (bit as u128);
        } else {
            proof {
                assert(product ^ 0u128 == product) by (bit_vector);
            }
        }
        bit += 1;
    }
    product
}

/// The value's low `esize` bits.
fn to_masked(bits: u128, esize: u32) -> (masked: u128)
    requires
        is_element_size(esize as nat),
    ensures
        masked as int == uint(bits as int, esize as nat),
        masked < pow2(esize as nat),
{
    proof {
        lemma_masked(bits, esize);
    }
    bits & to_element_mask(esize)
}

/// All ones of an element where the comparison holds, else zero.
fn to_ones_where_holds(holds: bool, esize: u32) -> (ones: u128)
    requires
        is_element_size(esize as nat),
    ensures
        ones as int == ones_where(holds, esize as nat),
        ones < pow2(esize as nat),
{
    proof {
        lemma_powers();
    }
    if holds {
        to_element_mask(esize)
    } else {
        0
    }
}

/// 0 for the first part, 1 for the second.
fn to_part_index(part: Part) -> (index: u32)
    ensures
        index as nat == part_index(part),
{
    match part {
        Part::First => 0,
        Part::Second => 1,
    }
}

/// Whether the operation compares the elements or tests their bits, giving all ones or zero.
pub open spec fn is_comparison(operation: VectorOperation) -> bool {
    operation is CompareEqual || operation is CompareGreater || operation is CompareGreaterOrEqual
        || operation is CompareLess || operation is CompareLessOrEqual || operation is TestBits
}

/// Whether the operation shifts by the second element's low byte.
pub open spec fn is_shift(operation: VectorOperation) -> bool {
    operation is Shift || operation is RoundingShift
}

/// The element of a product or a bitwise operation, as `element_value` states.
fn to_bitwise_element(operation: VectorOperation, first: u128, second: u128, esize: u32) -> (value: u128)
    requires
        is_element_size(esize as nat),
        first < pow2(esize as nat),
        second < pow2(esize as nat),
        operation is Multiply || is_bitwise(operation),
    ensures
        value as int == element_value(operation, first as int, second as int, esize as nat),
        value < pow2(esize as nat),
{
    use VectorOperation as O;
    proof {
        lemma_powers();
        lemma_pow2_pos(esize as nat);
    }
    match operation {
        O::Multiply => {
            proof {
                assert(first * second < 0x1_0000_0000_0000_0000_0000_0000_0000_0000) by (nonlinear_arith)
                    requires
                        first < 0x1_0000_0000_0000_0000,
                        second < 0x1_0000_0000_0000_0000;
            }
            if crate::planted::is(469) && esize == u16::BITS {
                to_masked((first & 0xFF) * (second & 0xFF), esize)
            } else {
                to_masked(first * second, esize)
            }
        },
        O::PolynomialMultiply => {
            let second = if crate::planted::is(468) {
                second & 0x7F
            } else {
                second
            };
            to_masked(to_polynomial_product(first, second, esize), esize)
        },
        O::And => to_masked(first & second, esize),
        O::BitClear => if crate::planted::is(473) {
            to_masked(!first & second, esize)
        } else {
            to_masked(first & !second, esize)
        },
        O::Or => to_masked(first | second, esize),
        O::OrNot => to_masked(first | !second, esize),
        O::ExclusiveOr => to_masked(first ^ second, esize),
        _ => 0,
    }
}

/// The element of a comparison, as `element_value` states.
fn to_compared_element(operation: VectorOperation, first: u128, second: u128, esize: u32) -> (value: u128)
    requires
        is_element_size(esize as nat),
        first < pow2(esize as nat),
        second < pow2(esize as nat),
        is_comparison(operation),
    ensures
        value as int == element_value(operation, first as int, second as int, esize as nat),
        value < pow2(esize as nat),
{
    use VectorOperation as O;
    proof {
        lemma_powers();
        lemma_pow2_pos(esize as nat);
    }
    match operation {
        O::CompareEqual => to_ones_where_holds(first == second, esize),
        O::CompareGreater(signedness) => if crate::planted::is(460) {
            to_ones_where_holds(first > second, esize)
        } else {
            to_ones_where_holds(to_integer(first, esize, signedness) > to_integer(second, esize, signedness), esize)
        },
        O::CompareGreaterOrEqual(signedness) => to_ones_where_holds(
            to_integer(first, esize, signedness) >= to_integer(second, esize, signedness),
            esize,
        ),
        O::CompareLess => to_ones_where_holds(
            to_integer(first, esize, Signedness::Signed) < to_integer(second, esize, Signedness::Signed),
            esize,
        ),
        O::CompareLessOrEqual => to_ones_where_holds(
            to_integer(first, esize, Signedness::Signed) <= to_integer(second, esize, Signedness::Signed),
            esize,
        ),
        O::TestBits => if crate::planted::is(472) {
            to_ones_where_holds(first & second == 0, esize)
        } else {
            to_ones_where_holds(first & second != 0, esize)
        },
        _ => 0,
    }
}

/// The element of an operation on the elements as integers, as `element_value` states.
fn to_arithmetic_element(operation: VectorOperation, first: u128, second: u128, esize: u32) -> (value: u128)
    requires
        is_element_size(esize as nat),
        first < pow2(esize as nat),
        second < pow2(esize as nat),
        !(operation is Multiply || is_bitwise(operation) || is_comparison(operation) || is_shift(operation)
            || is_rearranging(operation)),
    ensures
        value as int == element_value(operation, first as int, second as int, esize as nat),
        value < pow2(esize as nat),
{
    use VectorOperation as O;
    proof {
        lemma_powers();
        lemma_pow2_pos(esize as nat);
    }
    match operation {
        O::Add => to_truncated(first as i128 + second as i128, esize),
        O::Subtract => to_truncated(first as i128 - second as i128, esize),
        O::Absolute => {
            let value = to_integer(first, esize, Signedness::Signed);
            to_truncated(if value < 0 { -value } else { value }, esize)
        },
        O::Negate => to_truncated(-to_integer(first, esize, Signedness::Signed), esize),
        O::Maximum(signedness) => {
            let (first, second) = (to_integer(first, esize, signedness), to_integer(second, esize, signedness));
            to_truncated(if first >= second { first } else { second }, esize)
        },
        O::Minimum(signedness) => {
            let (first, second) = (to_integer(first, esize, signedness), to_integer(second, esize, signedness));
            to_truncated(if first <= second { first } else { second }, esize)
        },
        O::AbsoluteDifference(signedness) => if crate::planted::is(471) {
            // The planted bug takes the unsigned distance of the elements' bits whatever their signedness.
            let (low, high) = if first <= second {
                (first, second)
            } else {
                (second, first)
            };
            to_masked(high - low, esize)
        } else {
            let difference = to_integer(first, esize, signedness) - to_integer(second, esize, signedness);
            to_truncated(if difference < 0 { -difference } else { difference }, esize)
        },
        O::HalvingAdd(signedness) => to_truncated(
            to_divided(to_integer(first, esize, signedness) + to_integer(second, esize, signedness), 1),
            esize,
        ),
        O::HalvingSubtract(signedness) => to_truncated(
            to_divided(to_integer(first, esize, signedness) - to_integer(second, esize, signedness), 1),
            esize,
        ),
        O::RoundingHalvingAdd(signedness) => {
            let rounding = if crate::planted::is(470) {
                0
            } else {
                1
            };
            to_truncated(
                to_divided(to_integer(first, esize, signedness) + to_integer(second, esize, signedness) + rounding, 1),
                esize,
            )
        },
        _ => 0,
    }
}

/// The element of SSHL, USHL, SRSHL or URSHL, as `element_value` states.
fn to_shifted_element(operation: VectorOperation, first: u128, second: u128, esize: u32) -> (value: u128)
    requires
        is_element_size(esize as nat),
        first < pow2(esize as nat),
        second < pow2(esize as nat),
        is_shift(operation),
    ensures
        value as int == element_value(operation, first as int, second as int, esize as nat),
        value < pow2(esize as nat),
{
    use VectorOperation as O;
    proof {
        lemma_powers();
        lemma_pow2_pos(esize as nat);
    }
    match operation {
        O::Shift(signedness) | O::RoundingShift(signedness) => {
            let low = (second & 0xFF) as i128;
            proof {
                lemma_masked(second, 8);
                assert(low_bits_mask(8) == 0xFF);
            }
            let shift = if low >= 0x80 {
                low - 0x100
            } else {
                low
            };
            let rounding = matches!(operation, O::RoundingShift(_)) || (crate::planted::is(463) && shift < 0);
            // The planted bug shifts an unsigned element right as a signed one.
            let signedness = if crate::planted::is(464) && shift < 0 {
                Signedness::Signed
            } else {
                signedness
            };
            to_shifted(first, to_integer(first, esize, signedness), shift, rounding, esize)
        },
        _ => 0,
    }
}

/// The operation's element of one element of each operand, as `element_value` states.
fn to_element_value(operation: VectorOperation, first: u128, second: u128, esize: u32) -> (value: u128)
    requires
        is_element_size(esize as nat),
        first < pow2(esize as nat),
        second < pow2(esize as nat),
        !is_rearranging(operation),
    ensures
        value as int == element_value(operation, first as int, second as int, esize as nat),
        value < pow2(esize as nat),
{
    use VectorOperation as O;
    if matches!(
        operation,
        O::Multiply | O::PolynomialMultiply | O::And | O::BitClear | O::Or | O::OrNot | O::ExclusiveOr
    ) {
        to_bitwise_element(operation, first, second, esize)
    } else if matches!(
        operation,
        O::CompareEqual | O::CompareGreater(_) | O::CompareGreaterOrEqual(_) | O::CompareLess | O::CompareLessOrEqual
            | O::TestBits
    ) {
        to_compared_element(operation, first, second, esize)
    } else if matches!(operation, O::Shift(_) | O::RoundingShift(_)) {
        to_shifted_element(operation, first, second, esize)
    } else {
        to_arithmetic_element(operation, first, second, esize)
    }
}

/// `Elem[operand2:operand1, index, esize]`.
fn to_joined_element(first: u128, second: u128, index: u32, elements: u32, esize: u32) -> (element: u128)
    requires
        is_element_size(esize as nat),
        elements * esize <= 128,
        index < 2 * elements,
    ensures
        element as int == joined_element(first, second, index as nat, elements as nat, esize as nat),
        element < pow2(esize as nat),
{
    if index < elements {
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, elements as int, esize as int);
        }
        to_element(first, index, esize)
    } else {
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int - elements + 1, elements as int, esize as int);
        }
        to_element(second, index - elements, esize)
    }
}

/// The result's element at the index, as `result_element` states.
fn to_result_element(
    operation: VectorOperation,
    first: u128,
    second: u128,
    index: u32,
    elements: u32,
    esize: u32,
) -> (element: u128)
    requires
        is_element_size(esize as nat),
        elements * esize <= 128,
        index < elements,
    ensures
        element as int == result_element(operation, first, second, index as nat, elements as nat, esize as nat),
        element < pow2(esize as nat),
{
    use VectorOperation as O;
    proof {
        lemma_pow2_pos(esize as nat);
        vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, elements as int, esize as int);
        assert(elements <= 16) by (nonlinear_arith)
            requires
                elements * esize <= 128,
                esize >= 8;
    }
    let pairs = elements / 2;
    match operation {
        O::Pairwise(pairwise) => {
            let (low, high) = if crate::planted::is(465) {
                (to_element(first, (2 * index) % elements, esize), to_element(first, (2 * index + 1) % elements, esize))
            } else {
                (
                    to_joined_element(first, second, 2 * index, elements, esize),
                    to_joined_element(first, second, 2 * index + 1, elements, esize),
                )
            };
            let operation = match pairwise {
                PairwiseOperation::Add => O::Add,
                PairwiseOperation::Maximum(signedness) => O::Maximum(signedness),
                PairwiseOperation::Minimum(signedness) => O::Minimum(signedness),
            };
            if crate::planted::is(466) && matches!(pairwise, PairwiseOperation::Maximum(_)) {
                if low >= high {
                    low
                } else {
                    high
                }
            } else {
                to_element_value(operation, low, high, esize)
            }
        },
        O::Unzip(part) => {
            let taken = 2 * index + to_part_index(part);
            // The planted bug joins the operands the other way round: the first above the second.
            let taken = if crate::planted::is(461) {
                (taken + elements) % (2 * elements)
            } else {
                taken
            };
            to_joined_element(first, second, taken, elements, esize)
        },
        O::Transpose(part) => {
            if index >= 2 * pairs {
                return 0;
            }
            let taken = 2 * (index / 2) + to_part_index(part);
            proof {
                vstd::arithmetic::mul::lemma_mul_inequality(taken as int + 1, elements as int, esize as int);
            }
            if index.is_multiple_of(2) {
                to_element(first, taken, esize)
            } else if crate::planted::is(467) {
                to_element(second, taken + 1, esize)
            } else {
                to_element(second, taken, esize)
            }
        },
        O::Zip(part) => {
            if index >= 2 * pairs {
                return 0;
            }
            let base = if crate::planted::is(474) && matches!(part, Part::Second) {
                pairs - 1
            } else if matches!(part, Part::Second) {
                pairs
            } else {
                0
            };
            let taken = base + index / 2;
            proof {
                vstd::arithmetic::mul::lemma_mul_inequality(taken as int + 1, elements as int, esize as int);
            }
            if index.is_multiple_of(2) {
                to_element(first, taken, esize)
            } else {
                to_element(second, taken, esize)
            }
        },
        _ => {
            let second_index = if crate::planted::is(459) {
                (index + 1) % elements
            } else {
                index
            };
            to_element_value(operation, to_element(first, index, esize), to_element(second, second_index, esize), esize)
        },
    }
}

/// The result's elements, each at its place, as `vector_result` states.
fn to_vector_result(operation: VectorOperation, first: u128, second: u128, elements: u32, esize: u32) -> (result: u128)
    requires
        is_element_size(esize as nat),
        elements * esize <= 128,
    ensures
        result as int == vector_result(operation, first, second, elements as nat, esize as nat, elements as nat),
{
    let computed = if crate::planted::is(458) && !matches!(
        operation,
        VectorOperation::Pairwise(_) | VectorOperation::Unzip(_) | VectorOperation::Transpose(_) | VectorOperation::Zip(_)
    ) {
        elements - 1
    } else {
        elements
    };
    let mut result: u128 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
        lemma2_to64();
    }
    while index < computed
        invariant
            computed == elements,
            is_element_size(esize as nat),
            elements * esize <= 128,
            index <= elements,
            result as int == vector_result(operation, first, second, elements as nat, esize as nat, index as nat),
            result < pow2((index * esize) as nat),
        decreases elements - index,
    {
        let element = to_result_element(operation, first, second, index, elements, esize);
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, elements as int, esize as int);
            assert(index * esize <= 128) by (nonlinear_arith)
                requires
                    (index + 1) * esize <= 128,
                    esize >= 0;
        }
        let shift = (index * esize) as u128;
        proof {
            let (low, step) = (pow2(shift as nat) as int, pow2(esize as nat) as int);
            lemma_pow2_adds(shift as nat, esize as nat);
            lemma_powers();
            assert((index + 1) * esize == index * esize + esize) by (nonlinear_arith);
            lemma_pow2_pos(shift as nat);
            if shift + esize < 128 {
                lemma_pow2_strictly_increases((shift + esize) as nat, 128);
            }
            assert(result as int + element as int * low < low * step) by (nonlinear_arith)
                requires
                    result < low,
                    element < step,
                    low > 0;
            assert(element as int * low <= u128::MAX) by (nonlinear_arith)
                requires
                    result as int + element as int * low < low * step,
                    low * step <= pow2(128),
                    pow2(128) == u128::MAX + 1,
                    0 <= result;
            lemma_u128_shl_is_mul(element, shift);
        }
        result += element << shift;
        index += 1;
    }
    result
}

/// The datasize and esize of the operation in the word, each a power of two, and their count of elements.
proof fn lemma_sizes(operation: VectorOperation, word: u32, scalar: bool)
    ensures
        is_element_size(element_size(operation, word, scalar)),
        (data_size(word, scalar) / element_size(operation, word, scalar)) * element_size(operation, word, scalar)
            == data_size(word, scalar),
{
    lemma2_to64();
    SIZE.lemma_value_below(word, 2);
    let size = SIZE.value(word);
    let (datasize, esize) = (data_size(word, scalar), element_size(operation, word, scalar));
    assert(datasize == 64 || datasize == 128);
    assert(esize == 8 || esize == 16 || esize == 32 || esize == 64) by {
        if !is_bitwise(operation) && !scalar {
            assert(size == 0 || size == 1 || size == 2 || size == 3);
        }
    }
    assert((datasize / esize) * esize == datasize) by {
        if esize == 8 {
        } else if esize == 16 {
        } else if esize == 32 {
        } else {
        }
    }
}

/// Applies the operation to the registers the operands name, writing the destination whole, as `vector_effect`
/// states; changes nothing and raises UNDEFINED where an operand names no register.
pub fn simulate_stated_vector<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operands: &[Operand],
    operation: VectorOperation,
) -> (outcome: Result<(), Exception>)
    ensures
        match vector_effect(*old(processor), word, operands@, operation) {
            Err(exception) => outcome == Err::<(), Exception>(exception) && *final(processor) == *old(processor),
            Ok(None) => outcome == Ok::<(), Exception>(()) && *final(processor) == *old(processor),
            Ok(Some((number, value))) => {
                &&& outcome == Ok::<(), Exception>(())
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            },
        },
{
    let mut sources = [0_u128; 2];
    let mut count: usize = 0;
    let mut destination: Option<u32> = None;
    // A scalar form names its registers as one floating-point precision, a vector form as vectors.
    let mut scalar = false;
    let mut index: usize = 0;
    while index < operands.len()
        invariant
            *processor == *old(processor),
            index <= operands@.len(),
            count <= 2,
            match destination {
                Some(number) => number < 32,
                None => true,
            },
            vector_operands(*processor, word, operands@.take(index as int)) == Some(
                (destination, scalar, sources@.take(count as int)),
            ),
        decreases operands@.len() - index,
    {
        let operand = operands[index];
        proof {
            assert(operands@.take(index + 1).drop_last() =~= operands@.take(index as int));
            assert(operands@.take(index + 1).last() == operand);
        }
        let (number, access, names_scalar) = match operand {
            Operand::VectorRegister { number, access } => (number, access, false),
            Operand::FloatingPointRegister { number, access, .. } => (number, access, true),
            _ => {
                index += 1;
                continue;
            },
        };
        // VERUS: the operand lists are a table Verus does not read, so a register operand whose field does not fit or
        // names no register, or a third one read, is refused as UNDEFINED, where it would have read past its field or
        // the registers, or panicked.
        if !number.is_inside() {
            proof {
                lemma_vector_operands_refused(*processor, word, operands@, index + 1);
            }
            return Err(Exception::UndefinedInstruction);
        }
        let register = number.read(word);
        if register >= 32 || (count >= 2 && matches!(access, OperandAccess::Read)) {
            proof {
                lemma_vector_operands_refused(*processor, word, operands@, index + 1);
            }
            return Err(Exception::UndefinedInstruction);
        }
        scalar = scalar || names_scalar;
        match access {
            OperandAccess::Read => {
                let ghost before = sources@;
                sources[count] = processor.vector_registers[register as usize];
                proof {
                    assert(sources@.take(count + 1) =~= before.take(count as int).push(sources@[count as int]));
                }
                count += 1;
            },
            OperandAccess::Written => destination = Some(register),
        }
        index += 1;
    }
    proof {
        assert(operands@.take(operands@.len() as int) =~= operands@);
    }
    let Some(number) = destination else {
        return Ok(());
    };
    let first = if count > 0 {
        sources[0]
    } else {
        0
    };
    let second = if count > 1 {
        sources[1]
    } else {
        0
    };
    let datasize = if Q.read(word) != 0 && !scalar {
        VECTOR_BITS
    } else {
        HALF_VECTOR_BITS
    };
    let esize = if matches!(
        operation,
        VectorOperation::And | VectorOperation::BitClear | VectorOperation::Or | VectorOperation::OrNot
            | VectorOperation::ExclusiveOr | VectorOperation::PolynomialMultiply
    ) {
        BYTE_BITS
    } else if scalar {
        HALF_VECTOR_BITS
    } else {
        let size = SIZE.read(word);
        proof {
            SIZE.lemma_value_below(word, 2);
            lemma2_to64();
            vstd::bits::lemma_u32_shl_is_mul(BYTE_BITS, size);
        }
        BYTE_BITS << size
    };
    proof {
        lemma_sizes(operation, word, scalar);
    }
    let elements = datasize / esize;
    let result = to_vector_result(operation, first, second, elements, esize);
    // The planted bug keeps the register's upper half where it writes the lower.
    processor.vector_registers[number as usize] = if crate::planted::is(462) && datasize == HALF_VECTOR_BITS {
        result | (processor.vector_registers[number as usize] >> 64u128 << 64u128)
    } else {
        result
    };
    Ok(())
}

} // verus!
