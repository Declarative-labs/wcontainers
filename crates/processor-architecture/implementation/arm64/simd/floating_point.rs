//! The Advanced SIMD floating-point instructions that compute each lane with a scalar instruction's formula, as Arm's
//! pseudocode loops over the elements: of two vectors of one arrangement
//! ([FADD (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADD--vector---Floating-point-add--vector--),
//! FSUB, FMUL, FDIV, FMAX, FMIN, FMAXNM, FMINNM), accumulating into the destination
//! ([FMLA (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLA--vector---Floating-point-fused-multiply-add-to-accumulator--vector--)
//! and FMLS), of one vector ([FSQRT (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FSQRT--vector---Floating-point-square-root--vector--)),
//! and with the second source one element of a register
//! ([FMLA (by element)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLA--by-element---Floating-point-fused-multiply-add-to-accumulator--by-element--),
//! FMLS and FMUL, of vectors and scalar). Each lane is `operated` of the scalar instructions on the lane's elements, and
//! FPSR gains every flag a lane raises. With them, the lanes only the Advanced SIMD forms have, vector and scalar:
//! [FMULX](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMULX--Floating-point-multiply-extended-)
//! (also by element) with [FPMulX](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMulX.3),
//! [FABD](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FABD--Floating-point-absolute-difference--vector--)
//! (FPAbs of FPSub), and the compares FCMEQ, FCMGE, FCMGT, FACGE and FACGT of two registers and FCMEQ, FCMGE, FCMGT,
//! FCMLE and FCMLT with zero, with [FPCompareEQ, FPCompareGE and FPCompareGT](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPCompareGE.3);
//! the pairwise forms (FADDP, FMAXP, FMINP, FMAXNMP, FMINNMP, vector and scalar) and the reductions across the lanes
//! (FMAXV, FMINV, FMAXNMV, FMINNMV); and the conversions
//! [FCVTL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTL--FCVTL2--Floating-point-convert-to-higher-precision-long--vector--)
//! and [FCVTN](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTN--FCVTN2--Floating-point-convert-to-lower-precision-narrow--vector--),
//! each lane FPConvert (`converted`), and [FCVTXN](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTXN--FCVTXN2--Floating-point-convert-to-lower-precision-narrow--rounding-to-odd--vector--),
//! vector and scalar, each lane FPConvert rounding to odd.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u128_shl_is_mul;
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use super::shift::highest_set_bit;
use super::shift::{IMMH, IMMH_IMMB};
use super::{Q, to_element, to_element_mask};
#[cfg(verus_keep_ghost)]
use super::{element_of, is_element_size, lemma_masked, lemma_powers};
use crate::Processor;
use crate::advanced_simd::{
    AdvancedSimdOperation, FloatingPointShape, PrecisionField, ShiftOperation,
};
use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::Rounding;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::from_fixed;
use crate::floating_point::arithmetic::to_operated;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{
    added, infinity, is_arithmetic, multiplied, operated, processed_nans, quiet_bit,
    unpacked_magnitude,
};
use crate::floating_point::arithmetic::{
    to_added, to_mantissa, to_minimum, to_multiplied, to_processed_nans,
};
#[cfg(verus_keep_ghost)]
use crate::floating_point::convert::converted;
use crate::floating_point::convert::to_converted;
#[cfg(verus_keep_ghost)]
use crate::floating_point::estimate::{
    reciprocal_estimated, reciprocal_exponent, reciprocal_square_root_estimated,
};
use crate::floating_point::estimate::{
    to_reciprocal_estimated, to_reciprocal_exponent, to_reciprocal_square_root_estimated,
};
#[cfg(verus_keep_ghost)]
use crate::floating_point::fixed::fixed;
use crate::floating_point::fixed::to_fixed;
use crate::floating_point::lanes::{LaneComparison, LaneOperation};
#[cfg(verus_keep_ghost)]
use crate::floating_point::rounded::minimum_exponent;
use crate::floating_point::rounded::to_rounded;
use crate::floating_point::sum::{Term, to_rounded_sum};
#[cfg(verus_keep_ghost)]
use crate::floating_point::sum::{rounded_sum, signed};
use crate::floating_point::unrounded::{
    FloatingPointType, to_compared, to_unpacked_type, to_widths,
};
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{
    compared, exponent_width, fraction_width, is_nan, is_stated_control, lemma_widths, low_ones,
    raises_input_denormal, sign_bit, unpacked_type, value_order, width,
};
use crate::floating_point::{
    ALTERNATE_HANDLING, FloatingPointOperation, INPUT_DENORMAL, INVALID_OPERATION, Precision,
    TRAP_ENABLES,
};
#[cfg(verus_keep_ghost)]
use crate::pseudocode::{sint, uint};

verus! {

/// sz<22>: doubles where set, singles where clear, for an encoding whose precision field is sz.
pub const SZ: Field = Field { lowest_bit: 22, width: 1 };

/// Bit 28: set for a scalar encoding (01, U, 1111x<28:24>), clear for its vector one (0, Q, U, 0111x<28:24>).
pub const SCALAR: Field = Field { lowest_bit: 28, width: 1 };

/// H<11> of a by-element encoding: the top bit of the element's index.
pub const ELEMENT_H: Field = Field { lowest_bit: 11, width: 1 };

/// L<21> of a by-element encoding: the index's next bit for halves and singles.
pub const ELEMENT_L: Field = Field { lowest_bit: 21, width: 1 };

/// M<20> of a by-element encoding: the index's lowest bit for halves, else the register's top bit.
pub const ELEMENT_M: Field = Field { lowest_bit: 20, width: 1 };

/// Rm<19:16> of a by-element encoding: the register's low four bits.
pub const ELEMENT_RM: Field = Field { lowest_bit: 16, width: 4 };

/// Whether the lanes of the shape take a formula of this file: of a scalar operation, FADD, FSUB, FMUL, FDIV, FMAX, FMIN,
/// FMAXNM and FMINNM of one arrangement; FMLA and FMLS accumulating (FPMulAdd of the destination's element, the first
/// source's negated for FMLS); FSQRT of one source; FMUL, FMLA and FMLS by element; FADDP, FMAXP, FMINP, FMAXNMP and
/// FMINNMP of neighbouring pairs, vector and scalar; and FMAXV, FMINV, FMAXNMV and FMINNMV across the lanes. Of the lanes only these forms
/// have, FMULX of one arrangement and by element, FABD and the compares of one arrangement, the compares with zero of
/// one source, the conversions to and from an integer as wide as the lane, FRECPS and FRSQRTS of one arrangement, and
/// FRECPE, FRSQRTE and FRECPX of one source.
pub open spec fn is_lanewise(shape: FloatingPointShape, operation: LaneOperation) -> bool {
    match operation {
        LaneOperation::Scalar(operation) => match shape {
            FloatingPointShape::Same => operation is Add || operation is Subtract || operation is Multiply || operation
                is Divide || operation is Maximum || operation is Minimum || operation is MaximumNumber || operation
                is MinimumNumber,
            FloatingPointShape::Accumulating | FloatingPointShape::Element { accumulating: true } => operation
                is MultiplyAdd && !operation->negate_addend,
            FloatingPointShape::Element { accumulating: false } => operation is Multiply,
            FloatingPointShape::Misc => operation is SquareRoot,
            FloatingPointShape::Pairwise | FloatingPointShape::ScalarPairwise => operation is Add || operation
                is Maximum || operation is Minimum || operation is MaximumNumber || operation is MinimumNumber,
            FloatingPointShape::Across => operation is Maximum || operation is Minimum || operation is MaximumNumber
                || operation is MinimumNumber,
        },
        LaneOperation::MultiplyExtended => shape is Same || shape == (FloatingPointShape::Element { accumulating: false }),
        LaneOperation::AbsoluteDifference => shape is Same,
        LaneOperation::Compare(_) => shape is Same || shape is Misc,
        LaneOperation::CompareZeroWith(_) => shape is Misc,
        LaneOperation::ToInteger { fraction_bits, .. } | LaneOperation::FromInteger { fraction_bits, .. } => shape is Misc
            && fraction_bits <= 64,
        LaneOperation::ReciprocalStep | LaneOperation::ReciprocalSquareRootStep => shape is Same,
        LaneOperation::ReciprocalEstimate | LaneOperation::ReciprocalSquareRootEstimate
        | LaneOperation::ReciprocalExponent => shape is Misc,
        _ => false,
    }
}

/// FPTwo of the sign: the sign, then an exponent of its top bit alone and a zero fraction.
pub open spec fn two(sign: bool, precision: Precision) -> u64 {
    (if sign {
        sign_bit(precision)
    } else {
        0
    }) | ((1u64 << ((exponent_width(precision) - 1) as u64)) << fraction_width(precision))
}

/// FPMulX: its bits and the FPSR flags it raises: FPMul's, but an infinity times a zero is two with the two signs'
/// exclusive or, raising only Input Denormal where an operand's FPUnpack raises it.
pub open spec fn multiplied_extended(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (u64, u64) {
    let (type1, type2) = (unpacked_type(op1, precision, fpcr), unpacked_type(op2, precision, fpcr));
    if (type1 is Infinity && type2 is Zero) || (type1 is Zero && type2 is Infinity) {
        (
            two((op1 & sign_bit(precision) != 0) != (op2 & sign_bit(precision) != 0), precision),
            if raises_input_denormal(op1, precision, fpcr) || raises_input_denormal(op2, precision, fpcr) {
                INPUT_DENORMAL
            } else {
                0
            },
        )
    } else {
        multiplied(op1, op2, precision, fpcr)
    }
}

/// FPOnePointFive of a positive sign: an exponent of the bias, ones below a zero top bit, and only the fraction's top
/// bit.
pub open spec fn one_point_five(precision: Precision) -> u64 {
    (low_ones((exponent_width(precision) - 1) as u64) << fraction_width(precision)) | quiet_bit(precision)
}

/// FPRecipStepFused, or FPRSqrtStepFused where `square_root`: its bits and the FPSR flags it raises. The first operand
/// is negated by FPNeg (with FPCR.AH clear, a NaN's sign too) before anything else; each operand's FPUnpack may raise
/// Input Denormal; then a NaN as FPProcessNaNs gives it; for an infinity times a zero, two (or one and a half); for an
/// infinity, the infinity of the two signs' exclusive or; else two (or three) plus the exact product, halved for the
/// square root's step, rounded once as `rounded_sum` gives it (an exact zero negative only toward minus infinity).
pub open spec fn stepped(op1: u64, op2: u64, square_root: bool, precision: Precision, fpcr: u64) -> (u64, u64) {
    let negated = op1 ^ sign_bit(precision);
    let (type1, type2) = (unpacked_type(negated, precision, fpcr), unpacked_type(op2, precision, fpcr));
    let denormal = if raises_input_denormal(negated, precision, fpcr) || raises_input_denormal(op2, precision, fpcr) {
        INPUT_DENORMAL
    } else {
        0
    };
    let sign = (negated & sign_bit(precision) != 0) != (op2 & sign_bit(precision) != 0);
    let units = (fraction_width(precision) - minimum_exponent(precision)) as nat;
    let (result, raised) = match processed_nans(negated, op2, precision, fpcr) {
        Some(processed) => processed,
        None => if (type1 is Infinity && type2 is Zero) || (type1 is Zero && type2 is Infinity) {
            (
                if square_root {
                    one_point_five(precision)
                } else {
                    two(false, precision)
                },
                0,
            )
        } else if type1 is Infinity || type2 is Infinity {
            (infinity(sign, precision), 0)
        } else {
            rounded_sum(
                (if square_root {
                    3int
                } else {
                    2int
                }) * pow2(2 * units) + signed(
                    sign,
                    unpacked_magnitude(negated, precision, fpcr) * unpacked_magnitude(op2, precision, fpcr),
                ),
                -2 * units - if square_root {
                    1int
                } else {
                    0int
                },
                precision,
                fpcr,
            )
        },
    };
    (result, raised | denormal)
}

/// FPCompareEQ, FPCompareGE and FPCompareGT of a lane, of the operands' FPAbs (their sign cleared, a NaN's too, with
/// FPCR.AH clear) for FACGE and FACGT: every bit of the lane set where the comparison holds, which it never does with a
/// NaN, else none; and the FPSR flags FPCompare raises: Input Denormal of an operand's FPUnpack, Invalid Operation for
/// a signaling NaN, and for a quiet one too where the comparison is GE or GT.
pub open spec fn lane_compared(comparison: LaneComparison, op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (
    u64,
    u64,
) {
    let absolute = comparison is AbsoluteGreaterOrEqual || comparison is AbsoluteGreater;
    let (first, second) = if absolute {
        (op1 & !sign_bit(precision), op2 & !sign_bit(precision))
    } else {
        (op1, op2)
    };
    let unordered = is_nan(unpacked_type(first, precision, fpcr)) || is_nan(unpacked_type(second, precision, fpcr));
    let order = value_order(first, second, precision, fpcr);
    let holds = !unordered && match comparison {
        LaneComparison::Equal => order == 0,
        LaneComparison::GreaterOrEqual | LaneComparison::AbsoluteGreaterOrEqual => order >= 0,
        _ => order > 0,
    };
    (
        if holds {
            u64::MAX >> ((64 - width(precision)) as u64)
        } else {
            0
        },
        compared(first, second, precision, !(comparison is Equal), fpcr).1,
    )
}

/// What a lane makes of its operands of the precision, the first `op1`, the second `op2` (zero for a compare with zero)
/// and the destination's `op3`: its bits and the FPSR flags it raises. A scalar operation's is `operated`; FMULX's
/// FPMulX; FABD's FPAbs of FPSub, which clears the sign of a NaN too with FPCR.AH clear; a compare's `lane_compared` of
/// the two, a compare of zero with the operand (FCMLE and FCMLT) of zero and the first; a conversion to an integer as
/// wide as the lane FPToFixed of the first in the instruction's rounding; a conversion from one FixedToFP of the first
/// as `SInt` or `UInt`; FRECPS's FPRecipStepFused and FRSQRTS's FPRSqrtStepFused of the two (`stepped`); FRECPE's
/// FPRecipEstimate, FRSQRTE's FPRSqrtEstimate and FRECPX's FPRecpX of the first.
pub open spec fn lane_operated(
    operation: LaneOperation,
    op1: u64,
    op2: u64,
    op3: u64,
    precision: Precision,
    fpcr: u64,
) -> (u64, u64) {
    match operation {
        LaneOperation::Scalar(scalar) => operated(scalar, op1, op2, op3, precision, fpcr),
        LaneOperation::MultiplyExtended => multiplied_extended(op1, op2, precision, fpcr),
        LaneOperation::AbsoluteDifference => {
            let (difference, raised) = added(op1, op2, true, precision, fpcr);
            (difference & !sign_bit(precision), raised)
        },
        LaneOperation::Compare(comparison) => lane_compared(comparison, op1, op2, precision, fpcr),
        LaneOperation::CompareZeroWith(comparison) => lane_compared(comparison, 0, op1, precision, fpcr),
        LaneOperation::ToInteger { rounding, unsigned, fraction_bits } => fixed(
            op1,
            precision,
            fraction_bits as nat,
            unsigned,
            match rounding {
                Some(rounding) => rounding,
                None => Rounding::TowardZero,
            },
            width(precision) as nat,
            fpcr,
        ),
        LaneOperation::FromInteger { unsigned, fraction_bits } => from_fixed(
            if unsigned {
                op1 as int
            } else {
                sint(op1 as int, width(precision) as nat)
            },
            fraction_bits as nat,
            precision,
            fpcr,
        ),
        LaneOperation::ReciprocalStep => stepped(op1, op2, false, precision, fpcr),
        LaneOperation::ReciprocalSquareRootStep => stepped(op1, op2, true, precision, fpcr),
        LaneOperation::ReciprocalEstimate => reciprocal_estimated(op1, precision, fpcr),
        LaneOperation::ReciprocalSquareRootEstimate => reciprocal_square_root_estimated(op1, precision, fpcr),
        LaneOperation::ReciprocalExponent => reciprocal_exponent(op1, precision, fpcr),
        _ => (0, 0),
    }
}

/// The precision, esize and count of elements the decode gives: half precision for an FP16 encoding, else single or
/// double as sz says; `datasize` 128 where Q is set, else 64, but one element for a scalar encoding. None (UNDEFINED)
/// for doubles of a vector of 64 bits (sz:Q 10), and for doubles by element where L is set (sz:L 11).
pub open spec fn lane_shape(word: u32, shape: FloatingPointShape, field: PrecisionField) -> Option<(Precision, nat, nat)> {
    let double = field is Size && SZ.value(word) == 1;
    let precision = if field is Half {
        Precision::Half
    } else if double {
        Precision::Double
    } else {
        Precision::Single
    };
    let esize = width(precision) as nat;
    let scalar = SCALAR.value(word) == 1;
    if double && !scalar && Q.value(word) == 0 {
        None
    } else if double && shape is Element && ELEMENT_L.value(word) == 1 {
        None
    } else if scalar {
        Some((precision, esize, 1))
    } else {
        Some((precision, esize, 64 * (Q.value(word) + 1) / esize))
    }
}

/// The register and index of the element a by-element encoding names for its esize: Rm<19:16> and H:L:M for halves,
/// M:Rm and H:L for singles, M:Rm and H for doubles.
pub open spec fn element_operand(word: u32, esize: nat) -> (nat, nat) {
    let (h, l, m, rm) = (ELEMENT_H.value(word), ELEMENT_L.value(word), ELEMENT_M.value(word), ELEMENT_RM.value(word));
    if esize == 16 {
        (rm, 4 * h + 2 * l + m)
    } else if esize == 32 {
        (16 * m + rm, 2 * h + l)
    } else {
        (16 * m + rm, h)
    }
}

/// `Elem[concat, at, esize]` of a pairwise instruction's `concat = operand2:operand1`: the element of V[n] below
/// `elements`, of V[m] from there.
pub open spec fn paired<L>(processor: Processor<L>, word: u32, at: nat, elements: nat, esize: nat) -> int {
    let registers = processor.vector_registers@;
    if at < elements {
        element_of(registers[RN.value(word) as int], at, esize)
    } else {
        element_of(registers[RM.value(word) as int], (at - elements) as nat, esize)
    }
}

/// The lane at the index of `elements`: `lane_operated` of its two sources and the destination's `Elem[V[d], index,
/// esize]`, which only FMLA and FMLS read, as their addend. The sources: `Elem[V[n], index, esize]` and the second
/// source's element (`Elem[V[m], index, esize]`, by element the one element `element_operand` names, and zero for one
/// source, which a compare with zero compares with); of neighbouring pairs, the pair `paired` gives at 2 * index; of a
/// scalar pair, the two lowest elements of V[n].
pub open spec fn lane<L>(
    processor: Processor<L>,
    word: u32,
    shape: FloatingPointShape,
    operation: LaneOperation,
    precision: Precision,
    esize: nat,
    elements: nat,
    index: nat,
) -> (u64, u64) {
    let registers = processor.vector_registers@;
    let n = registers[RN.value(word) as int];
    let (first, second) = if shape is Pairwise {
        (paired(processor, word, 2 * index, elements, esize), paired(processor, word, 2 * index + 1, elements, esize))
    } else if shape is ScalarPairwise {
        (element_of(n, 0, esize), element_of(n, 1, esize))
    } else if shape is Misc {
        (element_of(n, index, esize), 0)
    } else if shape is Element {
        let (m, at) = element_operand(word, esize);
        (element_of(n, index, esize), element_of(registers[m as int], at, esize))
    } else {
        (element_of(n, index, esize), element_of(registers[RM.value(word) as int], index, esize))
    };
    lane_operated(
        operation,
        first as u64,
        second as u64,
        element_of(registers[RD.value(word) as int], index, esize) as u64,
        precision,
        processor.floating_point_control,
    )
}

/// The first `count` lanes of `elements`: the result with each lane's value in its place, the rest zero, and the flags
/// they raise.
pub open spec fn lanes<L>(
    processor: Processor<L>,
    word: u32,
    shape: FloatingPointShape,
    operation: LaneOperation,
    precision: Precision,
    esize: nat,
    elements: nat,
    count: nat,
) -> (int, u64)
    decreases count,
{
    if count == 0 {
        (0, 0)
    } else {
        let (value, raised) = lanes(processor, word, shape, operation, precision, esize, elements, (count - 1) as nat);
        let (bits, flags) = lane(processor, word, shape, operation, precision, esize, elements, (count - 1) as nat);
        (value + uint(bits as int, esize) * pow2(((count - 1) * esize) as nat), raised | flags)
    }
}

/// Reduce of the `count` elements of V[n] from `low`, the operation of the reduction of the lower half and of the upper:
/// its bits and the flags every operation raises. Arm's Reduce halves its input down to one element and returns
/// `op(lo, hi)`.
pub open spec fn reduced<L>(
    processor: Processor<L>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
    esize: nat,
    low: nat,
    count: nat,
) -> (u64, u64)
    decreases count,
{
    if count <= 1 {
        (element_of(processor.vector_registers@[RN.value(word) as int], low, esize) as u64, 0)
    } else {
        let half = count / 2;
        let (lo, lo_raised) = reduced(processor, word, operation, precision, esize, low, half);
        let (hi, hi_raised) = reduced(processor, word, operation, precision, esize, low + half, (count - half) as nat);
        let (result, raised) = operated(operation, lo, hi, 0, precision, processor.floating_point_control);
        (result, lo_raised | hi_raised | raised)
    }
}

/// The precisions FCVTL converts from and to, by sz<22>: halves to singles, or singles to doubles; FCVTN the other way.
pub open spec fn conversion_precisions(word: u32, narrowing: bool) -> (Precision, Precision) {
    let (narrow, wide) = if SZ.value(word) == 0 {
        (Precision::Half, Precision::Single)
    } else {
        (Precision::Single, Precision::Double)
    };
    if narrowing {
        (wide, narrow)
    } else {
        (narrow, wide)
    }
}

/// The first `count` lanes of FPConvert of the elements of the source from `first` on, each from one precision to the
/// other, rounding to odd where `odd`: the result with each lane's value in its place, the rest zero, and the flags
/// they raise.
pub open spec fn converted_lanes(
    source: u128,
    first: nat,
    from: Precision,
    to: Precision,
    fpcr: u64,
    odd: bool,
    count: nat,
) -> (int, u64)
    decreases count,
{
    if count == 0 {
        (0, 0)
    } else {
        let (value, raised) = converted_lanes(source, first, from, to, fpcr, odd, (count - 1) as nat);
        let (bits, flags) = converted(
            element_of(source, (first + count - 1) as nat, width(from) as nat) as u64,
            from,
            to,
            fpcr,
            odd,
        );
        (value + uint(bits as int, width(to) as nat) * pow2(((count - 1) * width(to)) as nat), raised | flags)
    }
}

/// What FCVTL, FCVTN and FCVTXN do with the word: none for another operation; inside, none where FPCR's FEAT_AFP fields
/// or trap enables are set (no step stated), else `V[d]` and FPSR with every flag a lane raises. FCVTL converts the
/// 64-bit half of V[n] that Q names (the upper for FCVTL2), each element to twice its width, into all of V[d]; FCVTN
/// converts each element of V[n] to half its width, and FCVTXN each double to a single rounding to odd, into a 64-bit
/// result, which is V[d] (FCVTN, FCVTXN), or its upper half with the lower kept (FCVTN2, FCVTXN2, Q set); the scalar
/// FCVTXN converts the lowest element alone into V[d].
pub open spec fn conversion_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<((u32, u128), u64)>,
> {
    let (narrowing, odd) = match operation {
        AdvancedSimdOperation::ConvertNarrower { to_odd } => (true, to_odd),
        _ => (false, false),
    };
    if !(operation is ConvertLonger || narrowing) {
        None
    } else if !is_stated_control(processor.floating_point_control) {
        Some(None)
    } else {
        let (from, to) = conversion_precisions(word, narrowing);
        let registers = processor.vector_registers@;
        let scalar = SCALAR.value(word) == 1;
        let count: nat = if scalar {
            1
        } else if narrowing {
            (128int / (width(from) as int)) as nat
        } else {
            (64int / (width(from) as int)) as nat
        };
        let first = if narrowing {
            0
        } else {
            Q.value(word) * count
        };
        let (value, raised) = converted_lanes(
            registers[RN.value(word) as int],
            first,
            from,
            to,
            processor.floating_point_control,
            odd,
            count,
        );
        let destination = registers[RD.value(word) as int] as int;
        Some(
            Some(
                (
                    (
                        RD.value(word) as u32,
                        (if narrowing && !scalar && Q.value(word) == 1 {
                            value * pow2(64) + destination % (pow2(64) as int)
                        } else {
                            value
                        }) as u128,
                    ),
                    processor.floating_point_status | raised,
                ),
            ),
        )
    }
}

/// What the instruction does with the word: none for an operation not of this file; inside, none (UNDEFINED) where
/// `lane_shape` refuses, else none where FPCR's FEAT_AFP fields or trap enables are set (no step stated), else `V[d] =
/// result`, which zeroes the bits above it, and FPSR with every flag a lane raises: the lanes, or across the lanes the
/// one element Reduce gives.
pub open spec fn lanewise_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<Option<((u32, u128), u64)>>,
> {
    match operation {
        AdvancedSimdOperation::FloatingPoint { shape, precision: field, operation: lane_operation } => if !is_lanewise(
            shape,
            lane_operation,
        ) {
            None
        } else {
            Some(
                match lane_shape(word, shape, field) {
                    None => None,
                    Some((precision, esize, elements)) => Some(
                        if is_stated_control(processor.floating_point_control) {
                            let (value, raised) = if shape is Across {
                                let (bits, raised) = reduced(
                                    processor,
                                    word,
                                    lane_operation->Scalar_0,
                                    precision,
                                    esize,
                                    0,
                                    elements,
                                );
                                (uint(bits as int, esize), raised)
                            } else {
                                lanes(processor, word, shape, lane_operation, precision, esize, elements, elements)
                            };
                            Some(((RD.value(word) as u32, value as u128), processor.floating_point_status | raised))
                        } else {
                            None
                        },
                    ),
                },
            )
        },
        _ => match fixed_point_effect(processor, word, operation) {
            Some(effect) => Some(effect),
            None => match conversion_effect(processor, word, operation) {
                Some(effect) => Some(Some(effect)),
                None => None,
            },
        },
    }
}

/// The precision, esize, fraction bits and count of elements of a conversion to or from fixed point by an immediate
/// (FCVTZS, FCVTZU, SCVTF and UCVTF (vector, fixed-point), vector and scalar), for a nonzero immh: esize
/// `8 << HighestSetBit(immh)`, its precision half for 16, single for 32 and double for 64; fracbits
/// `2 * esize - UInt(immh:immb)`; one element as a scalar, `64 << Q` bits of them as a vector; none (UNDEFINED) for an
/// esize of 8 (immh 0001) and for a vector of 64 bits with immh<3> set.
pub open spec fn fixed_point_shape(word: u32) -> Option<(Precision, nat, nat, nat)> {
    let immh = IMMH.value(word);
    let esize = 8 * pow2(highest_set_bit(immh));
    let precision = if esize == 16 {
        Precision::Half
    } else if esize == 32 {
        Precision::Single
    } else {
        Precision::Double
    };
    let fraction_bits = (2 * esize - IMMH_IMMB.value(word)) as nat;
    if esize == 8 {
        None
    } else if SCALAR.value(word) == 1 {
        Some((precision, esize, fraction_bits, 1))
    } else if immh >= 8 && Q.value(word) == 0 {
        None
    } else {
        Some((precision, esize, fraction_bits, (64nat * (Q.value(word) + 1)) / esize))
    }
}

/// A fixed-point conversion's lane: FPToFixed of `fracbits` fraction bits toward zero (FCVTZS, FCVTZU) or FixedToFP of
/// them in FPCR's mode (SCVTF, UCVTF), unsigned or signed, of an integer as wide as the lane.
pub open spec fn fixed_point_lane(to_fixed: bool, unsigned: bool, fraction_bits: nat) -> LaneOperation {
    if to_fixed {
        LaneOperation::ToInteger { rounding: Some(Rounding::TowardZero), unsigned, fraction_bits: fraction_bits as u32 }
    } else {
        LaneOperation::FromInteger { unsigned, fraction_bits: fraction_bits as u32 }
    }
}

/// What a conversion to or from fixed point by an immediate does with the word, as `lanewise_effect` gives it: none for
/// another operation.
pub open spec fn fixed_point_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<Option<((u32, u128), u64)>>,
> {
    match operation {
        AdvancedSimdOperation::Shift(ShiftOperation::ToFixed(unsigned)) => fixed_point_conversion(processor, word, true, unsigned),
        AdvancedSimdOperation::Shift(ShiftOperation::FromFixed(unsigned)) => fixed_point_conversion(
            processor,
            word,
            false,
            unsigned,
        ),
        _ => None,
    }
}

/// FCVTZS and FCVTZU (to fixed point) or SCVTF and UCVTF of the word: none for immh 0000, a modified immediate's word
/// (`SEE(asimdimm)`); inside, none (UNDEFINED) where `fixed_point_shape` refuses, else none where FPCR's FEAT_AFP fields
/// or trap enables are set (no step stated), else `V[d] = result` of each lane's `fixed_point_lane`, which zeroes the
/// bits above it, and FPSR with every flag a lane raises.
pub open spec fn fixed_point_conversion<L>(processor: Processor<L>, word: u32, to_fixed: bool, unsigned: bool) -> Option<
    Option<Option<((u32, u128), u64)>>,
> {
    if IMMH.value(word) == 0 {
        None
    } else {
        Some(
            match fixed_point_shape(word) {
                None => None,
                Some((precision, esize, fraction_bits, elements)) => Some(
                    if is_stated_control(processor.floating_point_control) {
                        let (value, raised) = lanes(
                            processor,
                            word,
                            FloatingPointShape::Misc,
                            fixed_point_lane(to_fixed, unsigned, fraction_bits),
                            precision,
                            esize,
                            elements,
                            elements,
                        );
                        Some(((RD.value(word) as u32, value as u128), processor.floating_point_status | raised))
                    } else {
                        None
                    },
                ),
            },
        )
    }
}

/// A lanewise scalar operation is one of the scalar instructions' `operated` takes.
proof fn lemma_lanewise_is_arithmetic(shape: FloatingPointShape, operation: LaneOperation)
    requires
        is_lanewise(shape, operation),
    ensures
        operation is Scalar ==> is_arithmetic(operation->Scalar_0) && !(operation->Scalar_0 is ConvertFromInteger),
{
}

/// FPMulX, as `multiplied_extended` states.
fn to_multiplied_extended(op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == multiplied_extended(op1, op2, precision, fpcr),
{
    let (type1, denormal1) = to_unpacked_type(op1, precision, fpcr);
    let (type2, denormal2) = to_unpacked_type(op2, precision, fpcr);
    let infinity_times_zero = (matches!(type1, FloatingPointType::Infinity) && matches!(type2, FloatingPointType::Zero))
        || (matches!(type1, FloatingPointType::Zero) && matches!(type2, FloatingPointType::Infinity));
    if !infinity_times_zero {
        return to_multiplied(op1, op2, precision, fpcr);
    }
    let (n, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
    }
    let sign = 1u64 << (n - 1);
    let raised = if denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    };
    // The planted bug gives the default NaN, as FPMul does.
    if crate::planted::is(3031) {
        return ((((1u64 << e) - 1) << f) | (1u64 << (f - 1)), raised);
    }
    let negative = (op1 & sign != 0) != (op2 & sign != 0);
    (
        (if negative {
            sign
        } else {
            0
        }) | ((1u64 << (e - 1)) << f),
        raised,
    )
}

/// A lane's compare, as `lane_compared` states.
fn to_lane_compared(comparison: LaneComparison, op1: u64, op2: u64, precision: Precision, fpcr: u64) -> (result: (
    u64,
    u64,
))
    requires
        !(precision is BFloat16),
    ensures
        result == lane_compared(comparison, op1, op2, precision, fpcr),
{
    let (n, _, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
    }
    let sign = 1u64 << (n - 1);
    // The planted bug compares FACGT's operands with their signs.
    let absolute = matches!(comparison, LaneComparison::AbsoluteGreaterOrEqual | LaneComparison::AbsoluteGreater)
        && !(crate::planted::is(3034) && matches!(comparison, LaneComparison::AbsoluteGreater));
    let (first, second) = if absolute {
        (op1 & !sign, op2 & !sign)
    } else {
        (op1, op2)
    };
    // The planted bug raises nothing for a quiet NaN in FCMGE.
    let signal_nans = !matches!(comparison, LaneComparison::Equal) && !(crate::planted::is(3033) && matches!(
        comparison,
        LaneComparison::GreaterOrEqual,
    ));
    let (flags, raised) = to_compared(first, second, precision, signal_nans, fpcr);
    // FPCompare's flags: 0110 equal, 1000 less, 0010 greater, 0011 unordered.
    let holds = match comparison {
        LaneComparison::Equal => flags.zero,
        LaneComparison::GreaterOrEqual | LaneComparison::AbsoluteGreaterOrEqual => flags.carry && !flags.overflow,
        _ => flags.carry && !flags.zero && !flags.overflow,
    };
    (
        if holds {
            u64::MAX >> (64 - n)
        } else {
            0
        },
        raised,
    )
}

/// A lane's operation, as `lane_operated` states.
pub(crate) fn to_lane_operated(operation: LaneOperation, op1: u64, op2: u64, op3: u64, precision: Precision, fpcr: u64) -> (result: (
    u64,
    u64,
))
    requires
        !(precision is BFloat16),
        operation is Scalar ==> is_arithmetic(operation->Scalar_0) && !(operation->Scalar_0 is ConvertFromInteger),
        operation matches LaneOperation::ToInteger { fraction_bits, .. } ==> fraction_bits <= 64,
        operation matches LaneOperation::FromInteger { fraction_bits, .. } ==> fraction_bits <= 64,
        op1 < pow2(width(precision) as nat),
    ensures
        result == lane_operated(operation, op1, op2, op3, precision, fpcr),
{
    match operation {
        LaneOperation::Scalar(scalar) => to_operated(scalar, op1, op2, op3, precision, fpcr),
        LaneOperation::MultiplyExtended => to_multiplied_extended(op1, op2, precision, fpcr),
        LaneOperation::AbsoluteDifference => {
            let (difference, raised) = to_added(op1, op2, true, precision, fpcr);
            let (n, f, e) = to_widths(precision);
            proof {
                lemma_widths(precision);
            }
            let sign = 1u64 << (n - 1);
            // The planted bug keeps a NaN difference's sign.
            if crate::planted::is(3065) {
                let exponent = ((1u64 << e) - 1) << f;
                if difference & exponent == exponent && difference & ((1u64 << f) - 1) != 0 {
                    return (difference, raised);
                }
            }
            (difference & !sign, raised)
        },
        LaneOperation::Compare(comparison) => to_lane_compared(comparison, op1, op2, precision, fpcr),
        LaneOperation::CompareZeroWith(comparison) => to_lane_compared(comparison, 0, op1, precision, fpcr),
        LaneOperation::ToInteger { rounding, unsigned, fraction_bits } => {
            let (bits, _, _) = to_widths(precision);
            proof {
                lemma_widths(precision);
            }
            let rounding = match rounding {
                Some(rounding) => rounding,
                None => Rounding::TowardZero,
            };
            let (result, raised) = to_fixed(op1, precision, fraction_bits, unsigned, rounding, bits as u32, fpcr);
            // The planted bug raises no Invalid Operation where a lane saturates.
            if crate::planted::is(3037) {
                (result, raised & !INVALID_OPERATION)
            } else {
                (result, raised)
            }
        },
        LaneOperation::FromInteger { unsigned, fraction_bits } => to_from_lane(op1, unsigned, fraction_bits, precision, fpcr),
        LaneOperation::ReciprocalStep => to_stepped(op1, op2, false, precision, fpcr),
        LaneOperation::ReciprocalSquareRootStep => to_stepped(op1, op2, true, precision, fpcr),
        LaneOperation::ReciprocalEstimate => to_reciprocal_estimated(op1, precision, fpcr),
        LaneOperation::ReciprocalSquareRootEstimate => to_reciprocal_square_root_estimated(op1, precision, fpcr),
        LaneOperation::ReciprocalExponent => to_reciprocal_exponent(op1, precision, fpcr),
        _ => (0, 0),
    }
}

/// FPRecipStepFused or FPRSqrtStepFused, as `stepped` states.
#[verifier::spinoff_prover]
fn to_stepped(op1: u64, op2: u64, square_root: bool, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
    ensures
        result == stepped(op1, op2, square_root, precision, fpcr),
{
    let (bits, f, e) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
        assert(1u64 << e >= 2 && 1u64 << f >= 2 && 1u64 << ((e - 1) as u64) >= 1) by (bit_vector)
            requires
                2 <= e < 64,
                2 <= f < 64,
        ;
    }
    let sign_mask = 1u64 << (bits - 1);
    // The planted bug leaves the first operand as it is.
    let negated = if crate::planted::is(3032) {
        op1
    } else {
        op1 ^ sign_mask
    };
    let (type1, denormal1) = to_unpacked_type(negated, precision, fpcr);
    let (type2, denormal2) = to_unpacked_type(op2, precision, fpcr);
    let denormal = if denormal1 || denormal2 {
        INPUT_DENORMAL
    } else {
        0
    };
    let infinite1 = matches!(type1, FloatingPointType::Infinity);
    let infinite2 = matches!(type2, FloatingPointType::Infinity);
    let zero1 = matches!(type1, FloatingPointType::Zero);
    let zero2 = matches!(type2, FloatingPointType::Zero);
    let sign = (negated & sign_mask != 0) != (op2 & sign_mask != 0);
    let ones = ((1u64 << e) - 1) << f;
    let two_bits = (1u64 << (e - 1)) << f;
    proof {
        assert(0u64 | ones == ones && 0u64 | two_bits == two_bits) by (bit_vector);
        assert(sign_mask == sign_bit(precision));
    }
    let (result, raised) = if let Some(processed) = to_processed_nans(negated, op2, precision, fpcr) {
        processed
    } else if (infinite1 && zero2) || (zero1 && infinite2) {
        (
            if square_root {
                (((1u64 << (e - 1)) - 1) << f) | (1u64 << (f - 1))
            } else {
                two_bits
            },
            0,
        )
    } else if infinite1 || infinite2 {
        (
            if sign {
                sign_mask | ones
            } else {
                ones
            },
            0,
        )
    } else {
        let minimum = to_minimum(precision);
        let (mp, kp): (u128, u32) = if zero1 || zero2 {
            proof {
                assert(0 * pow2(0) == 0);
            }
            (0, 0)
        } else {
            let (m1, k1) = to_mantissa(negated, precision);
            let (m2, k2) = to_mantissa(op2, precision);
            proof {
                vstd::arithmetic::power2::lemma2_to64_rest();
                lemma_pow2_adds(f as nat + 1, f as nat + 1);
                lemma_pow2_strictly_increases(2 * (f as nat + 1), 110);
                lemma_pow2_strictly_increases(110, 128);
                vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
                assert(m1 * m2 < pow2(2 * (f as nat + 1))) by (nonlinear_arith)
                    requires
                        m1 < pow2(f as nat + 1),
                        m2 < pow2(f as nat + 1),
                        pow2(2 * (f as nat + 1)) == pow2(f as nat + 1) * pow2(f as nat + 1),
                ;
                lemma_pow2_adds(k1 as nat, k2 as nat);
                assert(unpacked_magnitude(negated, precision, fpcr) * unpacked_magnitude(op2, precision, fpcr) == (m1
                    * m2) * pow2((k1 + k2) as nat)) by (nonlinear_arith)
                    requires
                        unpacked_magnitude(negated, precision, fpcr) == m1 * pow2(k1 as nat),
                        unpacked_magnitude(op2, precision, fpcr) == m2 * pow2(k2 as nat),
                        pow2((k1 + k2) as nat) == pow2(k1 as nat) * pow2(k2 as nat),
                ;
            }
            (m1 as u128 * m2 as u128, (k1 + k2) as u32)
        };
        let units = (f as i64 - minimum) as u32;
        let constant: u128 = if square_root {
            3
        } else {
            2
        };
        let halved: i64 = if square_root {
            1
        } else {
            0
        };
        proof {
            lemma_pow2_strictly_increases(f as nat + 1, 110);
            lemma_pow2_strictly_increases(2, 110);
            vstd::arithmetic::power2::lemma2_to64_rest();
            lemma_pow2_strictly_increases(2 * (f as nat + 1), 110);
            assert(mp < pow2(110));
            assert(constant < pow2(110));
            assert(units as int == fraction_width(precision) - minimum_exponent(precision));
            assert((2 * units) as nat == 2 * ((fraction_width(precision) - minimum_exponent(precision)) as nat));
        }
        to_rounded_sum(
            Term { negative: false, mantissa: constant, exponent: 2 * units },
            Term { negative: sign, mantissa: mp, exponent: kp },
            -2 * units as i64 - halved,
            precision,
            fpcr,
        )
    };
    (result, raised | denormal)
}

/// FixedToFP of a lane of the precision's width read as `SInt` or `UInt`, as `lane_operated` states.
fn to_from_lane(op: u64, unsigned: bool, fraction_bits: u32, precision: Precision, fpcr: u64) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
        fraction_bits <= 64,
        op < pow2(width(precision) as nat),
    ensures
        result == from_fixed(
            if unsigned {
                op as int
            } else {
                sint(op as int, width(precision) as nat)
            },
            fraction_bits as nat,
            precision,
            fpcr,
        ),
{
    let (bits, _, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        lemma_pow2_adds((bits - 1) as nat, 1);
        lemma_u128_shl_is_mul(1, bits as u128);
        lemma_u128_shl_is_mul(1, (bits - 1) as u128);
        vstd::arithmetic::div_mod::lemma_small_mod(op as nat, pow2(bits as nat));
    }
    let limit = 1u128 << (bits as u128);
    let half = 1u128 << ((bits - 1) as u128);
    // The planted bug reads the integer unsigned.
    let (negative, magnitude): (bool, u128) = if !unsigned && !crate::planted::is(3038) && op as u128 >= half {
        (true, limit - op as u128)
    } else {
        (false, op as u128)
    };
    if magnitude == 0 {
        (0, 0)
    } else {
        to_rounded(negative, magnitude, -(fraction_bits as i64), precision, fpcr)
    }
}

/// The precision, esize and count of elements, as `lane_shape` states, with the bounds the lane loop needs.
fn to_lane_shape(word: u32, shape: FloatingPointShape, field: PrecisionField) -> (decoded: Option<(Precision, u32, u32)>)
    ensures
        match decoded {
            None => lane_shape(word, shape, field) is None,
            Some((precision, esize, elements)) => {
                &&& lane_shape(word, shape, field) == Some((precision, esize as nat, elements as nat))
                &&& !(precision is BFloat16)
                &&& is_element_size(esize as nat)
                &&& elements * esize <= 128
                &&& elements >= 1
                &&& shape is Element ==> esize >= 16
            },
        },
{
    proof {
        SZ.lemma_value_below(word, 1);
        Q.lemma_value_below(word, 1);
        SCALAR.lemma_value_below(word, 1);
        ELEMENT_L.lemma_value_below(word, 1);
        lemma2_to64();
    }
    let double = matches!(field, PrecisionField::Size) && SZ.read(word) == 1;
    let (precision, esize) = if matches!(field, PrecisionField::Half) {
        (Precision::Half, 16)
    } else if double {
        (Precision::Double, 64)
    } else {
        (Precision::Single, 32)
    };
    let element = matches!(shape, FloatingPointShape::Element { .. });
    let scalar = SCALAR.read(word) == 1;
    if double && !scalar && Q.read(word) == 0 {
        return None;
    }
    if double && element && ELEMENT_L.read(word) == 1 {
        return None;
    }
    if scalar {
        return Some((precision, esize, 1));
    }
    let datasize: u32 = if Q.read(word) == 1 {
        128
    } else {
        64
    };
    proof {
        assert(datasize == 64 * (Q.value(word) + 1));
    }
    Some((precision, esize, datasize / esize))
}

/// The register and index of the by-element encoding's element, as `element_operand` states, each in range.
fn to_element_operand(word: u32, esize: u32) -> (operand: (u32, u32))
    requires
        esize == 16 || esize == 32 || esize == 64,
    ensures
        (operand.0 as nat, operand.1 as nat) == element_operand(word, esize as nat),
        operand.0 < 32,
        (operand.1 + 1) * esize <= 128,
{
    proof {
        ELEMENT_H.lemma_value_below(word, 1);
        ELEMENT_L.lemma_value_below(word, 1);
        ELEMENT_M.lemma_value_below(word, 1);
        ELEMENT_RM.lemma_value_below(word, 4);
        lemma2_to64();
    }
    let (h, l, m, rm) = (ELEMENT_H.read(word), ELEMENT_L.read(word), ELEMENT_M.read(word), ELEMENT_RM.read(word));
    // The planted bug leaves L out of a single's index.
    let l = if crate::planted::is(3041) && esize == 32 {
        0
    } else {
        l
    };
    if esize == 16 {
        (rm, 4 * h + 2 * l + m)
    } else if esize == 32 {
        (16 * m + rm, 2 * h + l)
    } else {
        (16 * m + rm, h)
    }
}

/// `Elem[concat, at, esize]` of a pairwise instruction, as `paired` states.
fn to_paired<LevelSpecific>(processor: &Processor<LevelSpecific>, word: u32, at: u32, elements: u32, esize: u32) -> (element: u128)
    requires
        is_element_size(esize as nat),
        at < 2 * elements,
        elements * esize <= 128,
    ensures
        element as int == paired(*processor, word, at as nat, elements as nat, esize as nat),
{
    proof {
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        lemma2_to64();
    }
    // The planted bug takes every pair from V[n].
    if crate::planted::is(3029) {
        return to_element(processor.vector_registers[RN.read(word) as usize], at % elements, esize);
    }
    if at < elements {
        proof {
            assert((at + 1) * esize <= 128) by (nonlinear_arith)
                requires
                    at + 1 <= elements,
                    elements * esize <= 128,
                    esize >= 0,
            ;
        }
        to_element(processor.vector_registers[RN.read(word) as usize], at, esize)
    } else {
        proof {
            assert((at - elements + 1) * esize <= 128) by (nonlinear_arith)
                requires
                    at - elements + 1 <= elements,
                    elements * esize <= 128,
                    esize >= 0,
            ;
        }
        to_element(processor.vector_registers[RM.read(word) as usize], at - elements, esize)
    }
}

/// The lane at the index, as `lane` states.
fn to_lane<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    shape: FloatingPointShape,
    operation: LaneOperation,
    precision: Precision,
    elements: u32,
    index: u32,
) -> (result: (u64, u64))
    requires
        is_lanewise(shape, operation),
        !(precision is BFloat16),
        index < elements,
        elements * width(precision) <= 128,
        (index + 1) * width(precision) <= 128,
    ensures
        result == lane(
            *processor,
            word,
            shape,
            operation,
            precision,
            width(precision) as nat,
            elements as nat,
            index as nat,
        ),
{
    let (wide, _, _) = to_widths(precision);
    proof {
        lemma_widths(precision);
    }
    let esize = wide as u32;
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        lemma2_to64();
        lemma_powers();
        lemma_lanewise_is_arithmetic(shape, operation);
        assert(elements <= 8) by (nonlinear_arith)
            requires
                elements * esize <= 128,
                esize >= 16,
        ;
    }
    let n = processor.vector_registers[RN.read(word) as usize];
    let (first, second) = if matches!(shape, FloatingPointShape::Pairwise) {
        (to_paired(processor, word, 2 * index, elements, esize), to_paired(processor, word, 2 * index + 1, elements, esize))
    } else if matches!(shape, FloatingPointShape::ScalarPairwise) {
        // The planted bug takes the third element of a scalar pair, not the second.
        let second = if crate::planted::is(3064) && esize < 64 {
            2
        } else {
            1
        };
        (to_element(n, 0, esize), to_element(n, second, esize))
    } else if matches!(shape, FloatingPointShape::Misc) {
        (to_element(n, index, esize), 0)
    } else if matches!(shape, FloatingPointShape::Element { .. }) {
        let (m, at) = to_element_operand(word, esize);
        (to_element(n, index, esize), to_element(processor.vector_registers[m as usize], at, esize))
    } else {
        (to_element(n, index, esize), to_element(processor.vector_registers[RM.read(word) as usize], index, esize))
    };
    let addend = to_element(processor.vector_registers[RD.read(word) as usize], index, esize);
    // The planted bug negates the addend of FMLS instead of its first source.
    let (first, addend) = if crate::planted::is(3042) && matches!(
        operation,
        LaneOperation::Scalar(FloatingPointOperation::MultiplyAdd { negate_product: true, .. })
    ) {
        let sign = 1u128 << (esize - 1);
        (first ^ sign, addend ^ sign)
    } else {
        (first, addend)
    };
    to_lane_operated(operation, first as u64, second as u64, addend as u64, precision, processor.floating_point_control)
}

/// The lanes, each at its place, and the flags they raise, as `lanes` states.
fn to_lanes<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    shape: FloatingPointShape,
    operation: LaneOperation,
    precision: Precision,
    esize: u32,
    elements: u32,
) -> (result: (u128, u64))
    requires
        is_lanewise(shape, operation),
        !(precision is BFloat16),
        is_element_size(esize as nat),
        esize as u64 == width(precision),
        elements * esize <= 128,
    ensures
        ({
            let (value, raised) = lanes(
                *processor,
                word,
                shape,
                operation,
                precision,
                esize as nat,
                elements as nat,
                elements as nat,
            );
            result.0 as int == value && result.1 == raised
        }),
{
    let mut result: u128 = 0;
    let mut flags: u64 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
        lemma2_to64();
    }
    while index < elements
        invariant
            is_lanewise(shape, operation),
            !(precision is BFloat16),
            is_element_size(esize as nat),
            esize as u64 == width(precision),
            elements * esize <= 128,
            index <= elements,
            result as int == lanes(
                *processor,
                word,
                shape,
                operation,
                precision,
                esize as nat,
                elements as nat,
                index as nat,
            ).0,
            flags == lanes(*processor, word, shape, operation, precision, esize as nat, elements as nat, index as nat).1,
            result < pow2((index * esize) as nat),
        decreases elements - index,
    {
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, elements as int, esize as int);
            assert(index * esize <= 128) by (nonlinear_arith)
                requires
                    (index + 1) * esize <= 128,
                    esize >= 0,
            ;
        }
        let (bits, raised) = to_lane(processor, word, shape, operation, precision, elements, index);
        let element = (bits as u128) & to_element_mask(esize);
        proof {
            lemma_masked(bits as u128, esize);
        }
        let place = (index * esize) as u128;
        proof {
            let (low, step) = (pow2(place as nat) as int, pow2(esize as nat) as int);
            lemma_powers();
            lemma_pow2_adds(place as nat, esize as nat);
            assert((index + 1) * esize == index * esize + esize) by (nonlinear_arith);
            lemma_pow2_pos(place as nat);
            if place + esize < 128 {
                lemma_pow2_strictly_increases((place + esize) as nat, 128);
            }
            assert(result as int + element as int * low < low * step) by (nonlinear_arith)
                requires
                    result < low,
                    element < step,
                    low > 0,
            ;
            assert(element as int * low <= u128::MAX) by (nonlinear_arith)
                requires
                    result as int + element as int * low < low * step,
                    low * step <= pow2(128),
                    pow2(128) == u128::MAX + 1,
                    0 <= result,
            ;
            lemma_u128_shl_is_mul(element, place);
        }
        result += element << place;
        flags |= raised;
        index += 1;
    }
    (result, flags)
}

/// Reduce of the elements of V[n] from `low`, as `reduced` states.
fn to_reduced<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    operation: FloatingPointOperation,
    precision: Precision,
    esize: u32,
    low: u32,
    count: u32,
) -> (result: (u64, u64))
    requires
        !(precision is BFloat16),
        operation is Maximum || operation is Minimum || operation is MaximumNumber || operation is MinimumNumber,
        is_element_size(esize as nat),
        (low + count) * esize <= 128,
        count >= 1,
    ensures
        result == reduced(*processor, word, operation, precision, esize as nat, low as nat, count as nat),
    decreases count,
{
    if count <= 1 {
        proof {
            RN.lemma_value_below(word, 5);
            lemma2_to64();
        }
        let element = to_element(processor.vector_registers[RN.read(word) as usize], low, esize);
        return (element as u64, 0);
    }
    let half = count / 2;
    proof {
        assert((low + half) * esize <= 128 && (low + half + (count - half)) * esize <= 128) by (nonlinear_arith)
            requires
                (low + count) * esize <= 128,
                half <= count,
                esize >= 0,
        ;
    }
    let (lo, lo_raised) = to_reduced(processor, word, operation, precision, esize, low, half);
    let (hi, hi_raised) = to_reduced(processor, word, operation, precision, esize, low + half, count - half);
    let (result, raised) = to_operated(operation, lo, hi, 0, precision, processor.floating_point_control);
    (result, lo_raised | hi_raised | raised)
}

/// The lanes of FPConvert, as `converted_lanes` states.
fn to_converted_lanes(source: u128, first: u32, from: Precision, to: Precision, fpcr: u64, odd: bool, count: u32) -> (result: (u128, u64))
    requires
        !(from is BFloat16),
        !(to is BFloat16),
        (first + count) * width(from) <= 128,
        count * width(to) <= 128,
    ensures
        ({
            let (value, raised) = converted_lanes(source, first as nat, from, to, fpcr, odd, count as nat);
            result.0 as int == value && result.1 == raised
        }),
        result.0 < pow2((count * width(to)) as nat),
{
    let (from_wide, _, _) = to_widths(from);
    let (to_wide, _, _) = to_widths(to);
    proof {
        lemma_widths(from);
        lemma_widths(to);
        lemma_powers();
        lemma2_to64();
    }
    let (from_bits, to_bits) = (from_wide as u32, to_wide as u32);
    let mut result: u128 = 0;
    let mut flags: u64 = 0;
    let mut index: u32 = 0;
    while index < count
        invariant
            !(from is BFloat16),
            !(to is BFloat16),
            from_bits as u64 == width(from),
            to_bits as u64 == width(to),
            is_element_size(from_bits as nat),
            is_element_size(to_bits as nat),
            (first + count) * from_bits <= 128,
            count * to_bits <= 128,
            index <= count,
            result as int == converted_lanes(source, first as nat, from, to, fpcr, odd, index as nat).0,
            flags == converted_lanes(source, first as nat, from, to, fpcr, odd, index as nat).1,
            result < pow2((index * to_bits) as nat),
        decreases count - index,
    {
        proof {
            assert((first + index + 1) * from_bits <= 128 && (index + 1) * to_bits <= 128 && index * to_bits <= 128) by (
            nonlinear_arith)
                requires
                    index < count,
                    (first + count) * from_bits <= 128,
                    count * to_bits <= 128,
                    from_bits >= 0,
                    to_bits >= 0,
            ;
        }
        let element = to_element(source, first + index, from_bits);
        let (bits, raised) = to_converted(element as u64, from, to, fpcr, odd);
        let lane = (bits as u128) & to_element_mask(to_bits);
        proof {
            lemma_masked(bits as u128, to_bits);
        }
        let place = (index * to_bits) as u128;
        proof {
            lemma_powers();
            let (low, step) = (pow2(place as nat) as int, pow2(to_bits as nat) as int);
            lemma_pow2_adds(place as nat, to_bits as nat);
            assert((index + 1) * to_bits == index * to_bits + to_bits) by (nonlinear_arith);
            lemma_pow2_pos(place as nat);
            if place + to_bits < 128 {
                lemma_pow2_strictly_increases((place + to_bits) as nat, 128);
            }
            assert(result as int + lane as int * low < low * step) by (nonlinear_arith)
                requires
                    result < low,
                    lane < step,
                    low > 0,
            ;
            assert(lane as int * low <= u128::MAX) by (nonlinear_arith)
                requires
                    result as int + lane as int * low < low * step,
                    low * step <= pow2(128),
                    pow2(128) == u128::MAX + 1,
                    0 <= result,
            ;
            lemma_u128_shl_is_mul(lane, place);
        }
        result += lane << place;
        flags |= raised;
        index += 1;
    }
    (result, flags)
}

/// Applies FCVTL, FCVTN or FCVTXN to the registers the word names, as `conversion_effect` states: none, changing
/// nothing, for another operation or where no step is stated.
#[verifier::spinoff_prover]
fn simulate_stated_conversion<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    requires
        !(operation is FloatingPoint),
    ensures
        match conversion_effect(*old(processor), word, operation) {
            None | Some(None) => outcome is None && *final(processor) == *old(processor),
            Some(Some(((number, value), status))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor {
                    vector_registers: final(processor).vector_registers,
                    floating_point_status: status,
                    ..*old(processor)
                })
            },
        },
{
    let (narrowing, odd) = match operation {
        AdvancedSimdOperation::ConvertLonger => (false, false),
        AdvancedSimdOperation::ConvertNarrower { to_odd } => (true, to_odd),
        _ => return None,
    };
    if processor.floating_point_control & (ALTERNATE_HANDLING | TRAP_ENABLES) != 0 {
        return None;
    }
    proof {
        SZ.lemma_value_below(word, 1);
        Q.lemma_value_below(word, 1);
        SCALAR.lemma_value_below(word, 1);
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        lemma2_to64();
        lemma_powers();
    }
    let (narrow, wide) = if SZ.read(word) == 0 {
        (Precision::Half, Precision::Single)
    } else {
        (Precision::Single, Precision::Double)
    };
    let (from, to) = if narrowing {
        (wide, narrow)
    } else {
        (narrow, wide)
    };
    // The scalar FCVTXN's one double; else four halves to singles or singles to halves, or two singles to doubles or
    // doubles to singles.
    let scalar = SCALAR.read(word) == 1;
    let count: u32 = if scalar {
        1
    } else if SZ.read(word) == 0 {
        4
    } else {
        2
    };
    proof {
        lemma_widths(from);
        lemma_widths(to);
        assert((from, to) == conversion_precisions(word, narrowing));
        assert(128int / 32int == 4 && 128int / 64int == 2 && 64int / 16int == 4 && 64int / 32int == 2) by (
        nonlinear_arith);
        if scalar {
            assert(count * width(from) <= 128 && count * width(to) <= 64);
        } else if narrowing {
            assert(count * width(from) == 128 && count * width(to) == 64);
            assert(count == 128int / (width(from) as int));
        } else {
            assert(count * width(from) == 64 && count * width(to) == 128);
            assert(count == 64int / (width(from) as int));
        }
    }
    // The planted bug converts the upper half of V[n] for FCVTL too.
    let first = if !narrowing && (Q.read(word) == 1 || crate::planted::is(3039)) {
        count
    } else {
        0
    };
    proof {
        // A widening reads at most half of V[n], from its lower or upper half.
        assert(!narrowing ==> count * width(from) <= 64);
        assert((first + count) * width(from) <= 128) by (nonlinear_arith)
            requires
                first == 0 || first == count,
                narrowing ==> first == 0,
                count * width(from) <= 128,
                !narrowing ==> count * width(from) <= 64,
        ;
    }
    let (value, raised) = to_converted_lanes(
        processor.vector_registers[RN.read(word) as usize],
        first,
        from,
        to,
        processor.floating_point_control,
        odd,
        count,
    );
    let d = RD.read(word) as usize;
    // The planted bug writes FCVTN2's result to the lower half.
    let result = if narrowing && !scalar && Q.read(word) == 1 && !crate::planted::is(3046) {
        let destination = processor.vector_registers[d];
        let kept = destination & to_element_mask(64);
        proof {
            lemma_masked(destination, 64);
            assert(count * width(to) == 64);
            assert(value * pow2(64) <= u128::MAX) by (nonlinear_arith)
                requires
                    value < pow2(64),
                    pow2(64) == 0x1_0000_0000_0000_0000,
            ;
            lemma_u128_shl_is_mul(value, 64);
        }
        kept + (value << 64u128)
    } else {
        value
    };
    processor.vector_registers[d] = result;
    processor.floating_point_status |= raised;
    Some(true)
}

/// The precision, esize, fraction bits and count of elements of a fixed-point conversion, as `fixed_point_shape`
/// states, with the bounds the lane loop needs.
fn to_fixed_point_shape(word: u32) -> (shape: Option<(Precision, u32, u32, u32)>)
    requires
        IMMH.value(word) != 0,
    ensures
        match shape {
            None => fixed_point_shape(word) is None,
            Some((precision, esize, fraction_bits, elements)) => {
                &&& fixed_point_shape(word) == Some((precision, esize as nat, fraction_bits as nat, elements as nat))
                &&& !(precision is BFloat16)
                &&& is_element_size(esize as nat)
                &&& esize as u64 == width(precision)
                &&& elements * esize <= 128
                &&& elements >= 1
                &&& fraction_bits <= 64
            },
        },
{
    proof {
        IMMH.lemma_value_below(word, 4);
        IMMH_IMMB.lemma_value_below(word, 7);
        SCALAR.lemma_value_below(word, 1);
        Q.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_powers();
    }
    let immh = IMMH.read(word);
    let immediate = IMMH_IMMB.read(word);
    let (precision, esize) = if immh >= 8 {
        (Precision::Double, 64u32)
    } else if immh >= 4 {
        (Precision::Single, 32)
    } else if immh >= 2 {
        (Precision::Half, 16)
    } else {
        return None;
    };
    proof {
        // immh:immb is immh * 8 + immb, so it lies between esize and 2 * esize.
        let x = word as int / 65536;
        assert(pow2(16) == 65536 && pow2(19) == 524288 && pow2(7) == 128 && pow2(4) == 16 && pow2(3) == 8);
        vstd::arithmetic::div_mod::lemma_div_denominator(word as int, 65536, 8);
        vstd::arithmetic::div_mod::lemma_mod_breakdown(x, 8, 16);
        vstd::arithmetic::div_mod::lemma_mod_pos_bound(x, 8);
        assert(IMMH_IMMB.value(word) == IMMH.value(word) * 8 + x % 8);
    }
    // The planted bug takes the fraction bits as a left shift's amount.
    let fraction_bits = if crate::planted::is(3059) {
        immediate - esize
    } else {
        2 * esize - immediate
    };
    if SCALAR.read(word) == 1 {
        return Some((precision, esize, fraction_bits, 1));
    }
    if immh >= 8 && Q.read(word) == 0 {
        return None;
    }
    Some((precision, esize, fraction_bits, (64 * (Q.read(word) + 1)) / esize))
}

/// Applies a conversion to or from fixed point by an immediate to the registers the word names, as
/// `fixed_point_effect` states: none, changing nothing, for another operation or where no step is stated; false,
/// changing nothing, where its decode ends as UNDEFINED.
fn simulate_stated_fixed_point<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match fixed_point_effect(*old(processor), word, operation) {
            None | Some(Some(None)) => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some(Some(((number, value), status)))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor {
                    vector_registers: final(processor).vector_registers,
                    floating_point_status: status,
                    ..*old(processor)
                })
            },
        },
{
    let (to_fixed, unsigned) = match operation {
        AdvancedSimdOperation::Shift(ShiftOperation::ToFixed(unsigned)) => (true, unsigned),
        AdvancedSimdOperation::Shift(ShiftOperation::FromFixed(unsigned)) => (false, unsigned),
        _ => return None,
    };
    proof {
        IMMH.lemma_value_below(word, 4);
        lemma2_to64();
    }
    if IMMH.read(word) == 0 {
        return None;
    }
    let Some((precision, esize, fraction_bits, elements)) = to_fixed_point_shape(word) else {
        return Some(false);
    };
    if processor.floating_point_control & (ALTERNATE_HANDLING | TRAP_ENABLES) != 0 {
        return None;
    }
    let lane_operation = if to_fixed {
        LaneOperation::ToInteger { rounding: Some(Rounding::TowardZero), unsigned, fraction_bits }
    } else {
        LaneOperation::FromInteger { unsigned, fraction_bits }
    };
    let (result, raised) = to_lanes(processor, word, FloatingPointShape::Misc, lane_operation, precision, esize, elements);
    proof {
        RD.lemma_value_below(word, 5);
    }
    processor.vector_registers[RD.read(word) as usize] = result;
    processor.floating_point_status |= raised;
    Some(true)
}

/// Applies the instruction to the registers the word names, as `lanewise_effect` states, and gives whether its decode
/// goes on: none, changing nothing, for an operation not of this file or where no step is stated; false, changing
/// nothing, where its decode ends as UNDEFINED.
pub fn simulate_stated_lanewise<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match lanewise_effect(*old(processor), word, operation) {
            None | Some(Some(None)) => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some(Some(((number, value), status)))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor {
                    vector_registers: final(processor).vector_registers,
                    floating_point_status: status,
                    ..*old(processor)
                })
            },
        },
{
    let (shape, field, scalar) = match operation {
        AdvancedSimdOperation::FloatingPoint { shape: taken, precision, operation: lane_operation } => (
            taken,
            precision,
            lane_operation,
        ),
        _ => {
            let fixed = simulate_stated_fixed_point(processor, word, operation);
            if fixed.is_some() {
                return fixed;
            }
            return simulate_stated_conversion(processor, word, operation);
        },
    };
    let lanewise = match scalar {
        LaneOperation::Scalar(scalar) => match shape {
            FloatingPointShape::Same => matches!(
                scalar,
                FloatingPointOperation::Add | FloatingPointOperation::Subtract | FloatingPointOperation::Multiply
                    | FloatingPointOperation::Divide | FloatingPointOperation::Maximum
                    | FloatingPointOperation::Minimum | FloatingPointOperation::MaximumNumber
                    | FloatingPointOperation::MinimumNumber
            ),
            FloatingPointShape::Accumulating | FloatingPointShape::Element { accumulating: true } => matches!(
                scalar,
                FloatingPointOperation::MultiplyAdd { negate_addend: false, .. }
            ),
            FloatingPointShape::Element { accumulating: false } => matches!(scalar, FloatingPointOperation::Multiply),
            FloatingPointShape::Misc => matches!(scalar, FloatingPointOperation::SquareRoot),
            FloatingPointShape::Pairwise | FloatingPointShape::ScalarPairwise => matches!(
                scalar,
                FloatingPointOperation::Add | FloatingPointOperation::Maximum | FloatingPointOperation::Minimum
                    | FloatingPointOperation::MaximumNumber | FloatingPointOperation::MinimumNumber
            ),
            FloatingPointShape::Across => matches!(
                scalar,
                FloatingPointOperation::Maximum | FloatingPointOperation::Minimum
                    | FloatingPointOperation::MaximumNumber | FloatingPointOperation::MinimumNumber
            ),
        },
        LaneOperation::MultiplyExtended => matches!(
            shape,
            FloatingPointShape::Same | FloatingPointShape::Element { accumulating: false }
        ),
        LaneOperation::AbsoluteDifference => matches!(shape, FloatingPointShape::Same),
        LaneOperation::Compare(_) => matches!(shape, FloatingPointShape::Same | FloatingPointShape::Misc),
        LaneOperation::CompareZeroWith(_) => matches!(shape, FloatingPointShape::Misc),
        LaneOperation::ToInteger { fraction_bits, .. } | LaneOperation::FromInteger { fraction_bits, .. } => matches!(
            shape,
            FloatingPointShape::Misc
        ) && fraction_bits <= 64,
        LaneOperation::ReciprocalStep | LaneOperation::ReciprocalSquareRootStep => matches!(
            shape,
            FloatingPointShape::Same
        ),
        LaneOperation::ReciprocalEstimate | LaneOperation::ReciprocalSquareRootEstimate
        | LaneOperation::ReciprocalExponent => matches!(shape, FloatingPointShape::Misc),
        _ => false,
    };
    if !lanewise {
        return None;
    }
    let Some((precision, esize, elements)) = to_lane_shape(word, shape, field) else {
        return Some(false);
    };
    if processor.floating_point_control & (ALTERNATE_HANDLING | TRAP_ENABLES) != 0 {
        return None;
    }
    let (result, raised) = if matches!(shape, FloatingPointShape::Across) {
        let LaneOperation::Scalar(reduction) = scalar else {
            return None;
        };
        // The planted bug reduces the lower half of the lanes alone.
        let count = if crate::planted::is(3030) {
            elements / 2
        } else {
            elements
        };
        let (bits, raised) = to_reduced(processor, word, reduction, precision, esize, 0, count);
        proof {
            lemma_masked(bits as u128, esize);
        }
        ((bits as u128) & to_element_mask(esize), raised)
    } else {
        to_lanes(processor, word, shape, scalar, precision, esize, elements)
    };
    proof {
        RD.lemma_value_below(word, 5);
        lemma2_to64();
    }
    processor.vector_registers[RD.read(word) as usize] = result;
    processor.floating_point_status |= raised;
    Some(true)
}

} // verus!

#[cfg(test)]
#[path = "floating_point_tests.rs"]
mod tests;
