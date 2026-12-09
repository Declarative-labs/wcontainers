//! The Advanced SIMD floating-point instructions that compute each lane with a scalar instruction's formula, as Arm's
//! pseudocode loops over the elements: of two vectors of one arrangement
//! ([FADD (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADD--vector---Floating-point-add--vector--),
//! FSUB, FMUL, FDIV, FMAX, FMIN, FMAXNM, FMINNM), accumulating into the destination
//! ([FMLA (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLA--vector---Floating-point-fused-multiply-add-to-accumulator--vector--)
//! and FMLS), of one vector ([FSQRT (vector)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FSQRT--vector---Floating-point-square-root--vector--)),
//! and with the second source one element of a register
//! ([FMLA (by element)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLA--by-element---Floating-point-fused-multiply-add-to-accumulator--by-element--),
//! FMLS and FMUL, of vectors and scalar). Each lane is `operated` of the scalar instructions on the lane's elements, and
//! FPSR gains every flag a lane raises.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u128_shl_is_mul;
use vstd::prelude::*;

use super::{Q, to_element, to_element_mask};
#[cfg(verus_keep_ghost)]
use super::{element_of, is_element_size, lemma_masked, lemma_powers};
use crate::Processor;
use crate::advanced_simd::{AdvancedSimdOperation, FloatingPointShape, PrecisionField};
use crate::encoding::{Field, RD, RM, RN};
use crate::floating_point::arithmetic::to_operated;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::{is_arithmetic, operated};
use crate::floating_point::lanes::LaneOperation;
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::{is_stated_control, width};
use crate::floating_point::{ALTERNATE_HANDLING, FloatingPointOperation, Precision, TRAP_ENABLES};
#[cfg(verus_keep_ghost)]
use crate::pseudocode::uint;

verus! {

/// sz<22>: doubles where set, singles where clear, for an encoding whose precision field is sz.
pub const SZ: Field = Field { lowest_bit: 22, width: 1 };

/// Bit 28: set for a scalar by-element encoding (01, U, 11111<28:24>), clear for its vector one (0, Q, U, 01111<28:24>).
pub const SCALAR: Field = Field { lowest_bit: 28, width: 1 };

/// H<11> of a by-element encoding: the top bit of the element's index.
pub const ELEMENT_H: Field = Field { lowest_bit: 11, width: 1 };

/// L<21> of a by-element encoding: the index's next bit for halves and singles.
pub const ELEMENT_L: Field = Field { lowest_bit: 21, width: 1 };

/// M<20> of a by-element encoding: the index's lowest bit for halves, else the register's top bit.
pub const ELEMENT_M: Field = Field { lowest_bit: 20, width: 1 };

/// Rm<19:16> of a by-element encoding: the register's low four bits.
pub const ELEMENT_RM: Field = Field { lowest_bit: 16, width: 4 };

/// Whether the lanes of the shape take the scalar operation's formula in this file: FADD, FSUB, FMUL, FDIV, FMAX, FMIN,
/// FMAXNM and FMINNM of one arrangement; FMLA and FMLS accumulating (FPMulAdd of the destination's element, the first
/// source's negated for FMLS); FSQRT of one source; and FMUL, FMLA and FMLS by element.
pub open spec fn is_lanewise(shape: FloatingPointShape, operation: FloatingPointOperation) -> bool {
    match shape {
        FloatingPointShape::Same => operation is Add || operation is Subtract || operation is Multiply || operation is Divide
            || operation is Maximum || operation is Minimum || operation is MaximumNumber || operation is MinimumNumber,
        FloatingPointShape::Accumulating | FloatingPointShape::Element { accumulating: true } => operation is MultiplyAdd
            && !operation->negate_addend,
        FloatingPointShape::Element { accumulating: false } => operation is Multiply,
        FloatingPointShape::Misc => operation is SquareRoot,
        _ => false,
    }
}

/// The precision, esize and count of elements the decode gives: half precision for an FP16 encoding, else single or
/// double as sz says; `datasize` 128 where Q is set, else 64, but one element for a scalar by-element encoding. None
/// (UNDEFINED) for doubles of a vector of 64 bits (sz:Q 10), and for doubles by element where L is set (sz:L 11).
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
    let scalar = shape is Element && SCALAR.value(word) == 1;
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

/// The lane at the index: `operated` of `Elem[V[n], index, esize]`, the second source's element (`Elem[V[m], index,
/// esize]`, or by element the one element `element_operand` names) and the destination's `Elem[V[d], index, esize]`,
/// which only FMLA and FMLS read, as their addend.
pub open spec fn lane<L>(
    processor: Processor<L>,
    word: u32,
    shape: FloatingPointShape,
    operation: FloatingPointOperation,
    precision: Precision,
    esize: nat,
    index: nat,
) -> (u64, u64) {
    let registers = processor.vector_registers@;
    let second = if shape is Element {
        let (m, at) = element_operand(word, esize);
        element_of(registers[m as int], at, esize)
    } else {
        element_of(registers[RM.value(word) as int], index, esize)
    };
    operated(
        operation,
        element_of(registers[RN.value(word) as int], index, esize) as u64,
        second as u64,
        element_of(registers[RD.value(word) as int], index, esize) as u64,
        precision,
        processor.floating_point_control,
    )
}

/// The first `count` lanes: the result with each lane's value in its place, the rest zero, and the flags they raise.
pub open spec fn lanes<L>(
    processor: Processor<L>,
    word: u32,
    shape: FloatingPointShape,
    operation: FloatingPointOperation,
    precision: Precision,
    esize: nat,
    count: nat,
) -> (int, u64)
    decreases count,
{
    if count == 0 {
        (0, 0)
    } else {
        let (value, raised) = lanes(processor, word, shape, operation, precision, esize, (count - 1) as nat);
        let (bits, flags) = lane(processor, word, shape, operation, precision, esize, (count - 1) as nat);
        (value + uint(bits as int, esize) * pow2(((count - 1) * esize) as nat), raised | flags)
    }
}

/// What the instruction does with the word: none for an operation not of this file; inside, none (UNDEFINED) where
/// `lane_shape` refuses, else none where FPCR's FEAT_AFP fields or trap enables are set (no step stated), else `V[d] =
/// result`, which zeroes the bits above it, and FPSR with every flag a lane raises.
pub open spec fn lanewise_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<Option<((u32, u128), u64)>>,
> {
    match operation {
        AdvancedSimdOperation::FloatingPoint { shape, precision: field, operation: lane_operation } => match lane_operation {
            LaneOperation::Scalar(scalar) => if !is_lanewise(shape, scalar) {
                None
            } else {
                Some(
                    match lane_shape(word, shape, field) {
                        None => None,
                        Some((precision, esize, elements)) => Some(
                            if is_stated_control(processor.floating_point_control) {
                                let (value, raised) = lanes(processor, word, shape, scalar, precision, esize, elements);
                                Some(((RD.value(word) as u32, value as u128), processor.floating_point_status | raised))
                            } else {
                                None
                            },
                        ),
                    },
                )
            },
            _ => None,
        },
        _ => None,
    }
}

/// A lanewise operation is one of the scalar instructions' `operated` takes.
proof fn lemma_lanewise_is_arithmetic(shape: FloatingPointShape, operation: FloatingPointOperation)
    requires
        is_lanewise(shape, operation),
    ensures
        is_arithmetic(operation),
        !(operation is ConvertFromInteger),
{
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
                &&& shape is Element ==> esize >= 16 && elements >= 1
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
    let scalar = element && SCALAR.read(word) == 1;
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

/// The lane at the index, as `lane` states.
fn to_lane<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    shape: FloatingPointShape,
    operation: FloatingPointOperation,
    precision: Precision,
    esize: u32,
    index: u32,
) -> (result: (u64, u64))
    requires
        is_lanewise(shape, operation),
        !(precision is BFloat16),
        is_element_size(esize as nat),
        shape is Element ==> esize >= 16,
        (index + 1) * esize <= 128,
    ensures
        result == lane(*processor, word, shape, operation, precision, esize as nat, index as nat),
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        lemma2_to64();
        lemma_powers();
        lemma_lanewise_is_arithmetic(shape, operation);
    }
    let first = to_element(processor.vector_registers[RN.read(word) as usize], index, esize);
    let second = if matches!(shape, FloatingPointShape::Element { .. }) {
        let (m, at) = to_element_operand(word, esize);
        to_element(processor.vector_registers[m as usize], at, esize)
    } else {
        to_element(processor.vector_registers[RM.read(word) as usize], index, esize)
    };
    let addend = to_element(processor.vector_registers[RD.read(word) as usize], index, esize);
    // The planted bug negates the addend of FMLS instead of its first source.
    let (first, addend) = if crate::planted::is(3042) && matches!(
        operation,
        FloatingPointOperation::MultiplyAdd { negate_product: true, .. }
    ) {
        let sign = 1u128 << (esize - 1);
        (first ^ sign, addend ^ sign)
    } else {
        (first, addend)
    };
    to_operated(operation, first as u64, second as u64, addend as u64, precision, processor.floating_point_control)
}

/// The lanes, each at its place, and the flags they raise, as `lanes` states.
fn to_lanes<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    shape: FloatingPointShape,
    operation: FloatingPointOperation,
    precision: Precision,
    esize: u32,
    elements: u32,
) -> (result: (u128, u64))
    requires
        is_lanewise(shape, operation),
        !(precision is BFloat16),
        is_element_size(esize as nat),
        shape is Element ==> esize >= 16,
        elements * esize <= 128,
    ensures
        ({
            let (value, raised) = lanes(*processor, word, shape, operation, precision, esize as nat, elements as nat);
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
            shape is Element ==> esize >= 16,
            elements * esize <= 128,
            index <= elements,
            result as int == lanes(*processor, word, shape, operation, precision, esize as nat, index as nat).0,
            flags == lanes(*processor, word, shape, operation, precision, esize as nat, index as nat).1,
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
        let (bits, raised) = to_lane(processor, word, shape, operation, precision, esize, index);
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
        AdvancedSimdOperation::FloatingPoint { shape: taken, precision, operation: LaneOperation::Scalar(scalar) } => (
            taken,
            precision,
            scalar,
        ),
        _ => return None,
    };
    let lanewise = match shape {
        FloatingPointShape::Same => matches!(
            scalar,
            FloatingPointOperation::Add | FloatingPointOperation::Subtract | FloatingPointOperation::Multiply
                | FloatingPointOperation::Divide | FloatingPointOperation::Maximum | FloatingPointOperation::Minimum
                | FloatingPointOperation::MaximumNumber | FloatingPointOperation::MinimumNumber
        ),
        FloatingPointShape::Accumulating | FloatingPointShape::Element { accumulating: true } => matches!(
            scalar,
            FloatingPointOperation::MultiplyAdd { negate_addend: false, .. }
        ),
        FloatingPointShape::Element { accumulating: false } => matches!(scalar, FloatingPointOperation::Multiply),
        FloatingPointShape::Misc => matches!(scalar, FloatingPointOperation::SquareRoot),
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
    let (result, raised) = to_lanes(processor, word, shape, scalar, precision, esize, elements);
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
