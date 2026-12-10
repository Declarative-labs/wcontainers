//! The Advanced SIMD adds and subtracts long and wide, as Arm's pseudocode gives them:
//! [SADDL, SADDL2](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SADDL--SADDL2--Signed-add-long--vector--),
//! UADDL, SSUBL and USUBL with their second forms, each element of the lower (Q clear) or upper (Q set) halves of both
//! sources; and [SADDW, SADDW2](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SADDW--SADDW2--Signed-add-wide-),
//! UADDW, SSUBW and USUBW with their second forms, each element of the first source, twice as wide, with an element of
//! the second's half: read as signed or unsigned integers, added or subtracted, and kept to twice the element size.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u128_shl_is_mul;
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use super::polynomial::part_of;
use super::polynomial::to_part;
#[cfg(verus_keep_ghost)]
use super::shift::signedness_of;
use super::{SIZE, to_element, to_integer, to_truncated};
#[cfg(verus_keep_ghost)]
use super::{element_of, integer_of, lemma_powers};
use crate::Processor;
use crate::advanced_simd::{AdvancedSimdOperation, DifferentOperation};
use crate::encoding::{RD, RM, RN};
use crate::operand::Signedness;
#[cfg(verus_keep_ghost)]
use crate::pseudocode::uint;

verus! {

/// `Elem[result, e, 2 * esize]`: `Int(element1, unsigned)` plus or minus `Int(element2, unsigned)`, its low `2 * esize`
/// bits, where `element2 = Elem[Vpart[m, part], e, esize]` and `element1` is `Elem[Vpart[n, part], e, esize]` (the long
/// forms) or `Elem[V[n], e, 2 * esize]` (the wide forms).
pub open spec fn widened_element<L>(
    processor: Processor<L>,
    word: u32,
    wide: bool,
    subtract: bool,
    unsigned: bool,
    esize: nat,
    index: nat,
) -> int {
    let signedness = signedness_of(unsigned);
    let first = if wide {
        integer_of(element_of(processor.vector_registers@[RN.value(word) as int], index, 2 * esize), 2 * esize, signedness)
    } else {
        integer_of(element_of(part_of(processor, word, RN.value(word)), index, esize), esize, signedness)
    };
    let second = integer_of(element_of(part_of(processor, word, RM.value(word)), index, esize), esize, signedness);
    uint(
        if subtract {
            first - second
        } else {
            first + second
        },
        2 * esize,
    )
}

/// The first `count` elements of the result, each at its place, the rest zero.
pub open spec fn widened_elements<L>(
    processor: Processor<L>,
    word: u32,
    wide: bool,
    subtract: bool,
    unsigned: bool,
    esize: nat,
    count: nat,
) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        widened_elements(processor, word, wide, subtract, unsigned, esize, (count - 1) as nat) + widened_element(
            processor,
            word,
            wide,
            subtract,
            unsigned,
            esize,
            (count - 1) as nat,
        ) * pow2(((count - 1) * 2 * esize) as nat)
    }
}

/// One of these instructions: none (UNDEFINED) for size 11, else `V[d] = result` of `64 / esize` elements, esize
/// `8 << UInt(size)`.
pub open spec fn widened<L>(processor: Processor<L>, word: u32, wide: bool, subtract: bool, unsigned: bool) -> Option<
    (u32, u128),
> {
    if SIZE.value(word) == 3 {
        None
    } else {
        let esize = 8 * pow2(SIZE.value(word));
        Some(
            (
                RD.value(word) as u32,
                widened_elements(processor, word, wide, subtract, unsigned, esize, 64nat / esize) as u128,
            ),
        )
    }
}

/// What an add or subtract long or wide does with the word: none for any other operation.
pub open spec fn widening_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<(u32, u128)>,
> {
    match operation {
        AdvancedSimdOperation::Different(DifferentOperation::AddLong(unsigned)) => Some(
            widened(processor, word, false, false, unsigned),
        ),
        AdvancedSimdOperation::Different(DifferentOperation::SubtractLong(unsigned)) => Some(
            widened(processor, word, false, true, unsigned),
        ),
        AdvancedSimdOperation::Different(DifferentOperation::AddWide(unsigned)) => Some(
            widened(processor, word, true, false, unsigned),
        ),
        AdvancedSimdOperation::Different(DifferentOperation::SubtractWide(unsigned)) => Some(
            widened(processor, word, true, true, unsigned),
        ),
        _ => None,
    }
}

/// One element of the result, as `widened_element` states.
fn to_widened_element<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    wide: bool,
    subtract: bool,
    unsigned: bool,
    esize: u32,
    index: u32,
) -> (element: u128)
    requires
        esize == 8 || esize == 16 || esize == 32,
        (index + 1) * esize <= 64,
    ensures
        element as int == widened_element(*processor, word, wide, subtract, unsigned, esize as nat, index as nat),
        element < pow2(2 * esize as nat),
{
    proof {
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        lemma2_to64();
        lemma_powers();
        assert((index + 1) * (2 * esize) <= 128 && (index + 1) * esize <= 128) by (nonlinear_arith)
            requires
                (index + 1) * esize <= 64,
        ;
    }
    let signedness = if unsigned {
        Signedness::Unsigned
    } else {
        Signedness::Signed
    };
    let wide_size = 2 * esize;
    let first = if wide {
        let element = to_element(processor.vector_registers[RN.read(word) as usize], index, wide_size);
        to_integer(element, wide_size, signedness)
    } else {
        let element = to_element(to_part(processor, word, RN.read(word)), index, esize);
        to_integer(element, esize, signedness)
    };
    // The planted bug reads the second source's lower half for the second form too.
    let second_part = if crate::planted::is(3008) {
        processor.vector_registers[RM.read(word) as usize] & 0xFFFF_FFFF_FFFF_FFFF
    } else {
        to_part(processor, word, RM.read(word))
    };
    let second_element = to_element(second_part, index, esize);
    let second = to_integer(second_element, esize, signedness);
    let value = if subtract {
        first - second
    } else {
        first + second
    };
    to_truncated(value, wide_size)
}

/// The result's elements, each at its place, as `widened_elements` states.
fn to_widened_elements<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    wide: bool,
    subtract: bool,
    unsigned: bool,
    esize: u32,
    elements: u32,
) -> (result: u128)
    requires
        esize == 8 || esize == 16 || esize == 32,
        elements * esize == 64,
    ensures
        result as int == widened_elements(*processor, word, wide, subtract, unsigned, esize as nat, elements as nat),
{
    let bits = 2 * esize;
    let mut result: u128 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
        lemma2_to64();
    }
    while index < elements
        invariant
            esize == 8 || esize == 16 || esize == 32,
            elements * esize == 64,
            bits == 2 * esize,
            index <= elements,
            result as int == widened_elements(*processor, word, wide, subtract, unsigned, esize as nat, index as nat),
            result < pow2((index * bits) as nat),
        decreases elements - index,
    {
        proof {
            assert((index + 1) * esize <= 64 && index * bits <= 128 - bits) by (nonlinear_arith)
                requires
                    index < elements,
                    elements * esize == 64,
                    bits == 2 * esize,
            ;
        }
        let element = to_widened_element(processor, word, wide, subtract, unsigned, esize, index);
        let place = index * bits;
        proof {
            lemma_powers();
            let (low, step) = (pow2(place as nat) as int, pow2(bits as nat) as int);
            lemma_pow2_adds(place as nat, bits as nat);
            assert((index + 1) * bits == index * bits + bits) by (nonlinear_arith);
            lemma_pow2_pos(place as nat);
            if place + bits < 128 {
                lemma_pow2_strictly_increases((place + bits) as nat, 128);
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
            lemma_u128_shl_is_mul(element, place as u128);
            assert(index * 2 * esize == index * bits) by (nonlinear_arith)
                requires
                    bits == 2 * esize,
            ;
        }
        result += element << (place as u128);
        index += 1;
    }
    result
}

/// Applies an add or subtract long or wide to the registers the word names, as `widening_effect` states, and gives
/// whether its decode goes on; none, changing nothing, for any other operation, and false, changing nothing, where its
/// decode ends as UNDEFINED.
pub fn simulate_stated_widening<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match widening_effect(*old(processor), word, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some((number, value))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            },
        },
{
    let (wide, subtract, unsigned) = match operation {
        AdvancedSimdOperation::Different(DifferentOperation::AddLong(unsigned)) => (false, false, unsigned),
        AdvancedSimdOperation::Different(DifferentOperation::SubtractLong(unsigned)) => (false, true, unsigned),
        AdvancedSimdOperation::Different(DifferentOperation::AddWide(unsigned)) => (true, false, unsigned),
        AdvancedSimdOperation::Different(DifferentOperation::SubtractWide(unsigned)) => (true, true, unsigned),
        _ => return None,
    };
    proof {
        SIZE.lemma_value_below(word, 2);
        RD.lemma_value_below(word, 5);
        lemma2_to64();
    }
    let size = SIZE.read(word);
    if size == 3 {
        return Some(false);
    }
    let esize: u32 = if size == 0 {
        8
    } else if size == 1 {
        16
    } else {
        32
    };
    proof {
        assert(esize == 8 * pow2(size as nat));
    }
    let elements = 64 / esize;
    let result = to_widened_elements(processor, word, wide, subtract, unsigned, esize, elements);
    processor.vector_registers[RD.read(word) as usize] = result;
    Some(true)
}

} // verus!

#[cfg(test)]
#[path = "widening_tests.rs"]
mod tests;
