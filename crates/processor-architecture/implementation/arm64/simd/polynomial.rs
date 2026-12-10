//! [PMULL and PMULL2](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/PMULL--PMULL2--Polynomial-multiply-long-),
//! as Arm's pseudocode gives them: the carry-less product of each pair of elements of the lower (PMULL) or upper
//! (PMULL2) halves of the sources, each twice as wide as its elements. A chip without FEAT_PMULL lacks the doubleword
//! form: the step relation takes it as a lacked encoding (`advanced_simd::to_optional_fixed_bits`).

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::{lemma_u128_shl_is_mul, lemma_u128_shr_is_div};
use vstd::prelude::*;

use super::{Q, SIZE, to_element, to_element_mask, to_polynomial_product};
#[cfg(verus_keep_ghost)]
use super::{element_of, lemma_masked, lemma_powers, polynomial_product};
use crate::Processor;
use crate::advanced_simd::{AdvancedSimdOperation, DifferentOperation};
use crate::encoding::{RD, RM, RN};
#[cfg(verus_keep_ghost)]
use crate::pseudocode::uint;

verus! {

/// The element size the decode gives: 8 for size 00, 64 for size 11 (FEAT_PMULL); none (UNDEFINED) for 01 and 10.
pub open spec fn polynomial_element_size(word: u32) -> Option<nat> {
    if SIZE.value(word) == 0 {
        Some(8)
    } else if SIZE.value(word) == 3 {
        Some(64)
    } else {
        None
    }
}

/// `Vpart[number, part]`: the register's lower doubleword for PMULL (Q clear), its upper one for PMULL2.
pub open spec fn part_of<L>(processor: Processor<L>, word: u32, number: nat) -> u128 {
    (processor.vector_registers@[number as int] as int / pow2(64 * Q.value(word)) as int % pow2(64) as int) as u128
}

/// The first `count` elements of the result: `Elem[result, e, 2 * esize] = PolynomialMult(element1, element2)` for
/// `element1 = Elem[operand1, e, esize]` and `element2 = Elem[operand2, e, esize]`, each at its place, the rest zero.
pub open spec fn polynomial_elements(first: u128, second: u128, esize: nat, count: nat) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        polynomial_elements(first, second, esize, (count - 1) as nat) + uint(
            polynomial_product(
                element_of(first, (count - 1) as nat, esize) as u128,
                element_of(second, (count - 1) as nat, esize) as u128,
                esize,
            ) as int,
            2 * esize,
        ) * pow2(((count - 1) * 2 * esize) as nat)
    }
}

/// What PMULL does with the word: none for any other operation; inside, none (UNDEFINED) where
/// `polynomial_element_size` refuses, else `V[d] = result` of `64 / esize` elements of `Vpart[n, part]` and `Vpart[m,
/// part]`.
pub open spec fn polynomial_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<(u32, u128)>,
> {
    match operation {
        AdvancedSimdOperation::Different(DifferentOperation::PolynomialMultiplyLong) => Some(
            match polynomial_element_size(word) {
                None => None,
                Some(esize) => Some(
                    (
                        RD.value(word) as u32,
                        polynomial_elements(
                            part_of(processor, word, RN.value(word)),
                            part_of(processor, word, RM.value(word)),
                            esize,
                            64nat / esize,
                        ) as u128,
                    ),
                ),
            },
        ),
        _ => None,
    }
}

/// `Vpart[number, part]`, as `part_of` states.
pub(crate) fn to_part<LevelSpecific>(processor: &Processor<LevelSpecific>, word: u32, number: u32) -> (part: u128)
    requires
        number < 32,
    ensures
        part == part_of(*processor, word, number as nat),
        part < pow2(64),
{
    proof {
        Q.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_powers();
    }
    let vector = processor.vector_registers[number as usize];
    let shift: u128 = if Q.read(word) == 1 {
        64
    } else {
        0
    };
    proof {
        lemma_u128_shr_is_div(vector, shift);
        lemma_masked(vector >> shift, 64);
        assert(pow2(64 * Q.value(word)) == pow2(shift as nat));
        vstd::arithmetic::power2::lemma_pow2_pos(64);
    }
    (vector >> shift) & to_element_mask(64)
}

/// The result's elements, each at its place, as `polynomial_elements` states.
fn to_polynomial_elements(first: u128, second: u128, esize: u32, elements: u32) -> (result: u128)
    requires
        (esize == 8 && elements == 8) || (esize == 64 && elements == 1),
    ensures
        result as int == polynomial_elements(first, second, esize as nat, elements as nat),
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
            (esize == 8 && elements == 8) || (esize == 64 && elements == 1),
            bits == 2 * esize,
            index <= elements,
            result as int == polynomial_elements(first, second, esize as nat, index as nat),
            result < pow2((index * bits) as nat),
        decreases elements - index,
    {
        proof {
            assert((index + 1) * esize <= 128) by (nonlinear_arith)
                requires
                    index < elements,
                    (esize == 8 && elements == 8) || (esize == 64 && elements == 1),
            ;
        }
        let first_element = to_element(first, index, esize);
        let second_element = to_element(second, index, esize);
        let product = to_polynomial_product(first_element, second_element, esize);
        // The planted bug keeps only the low half of a doubleword product.
        let product = if crate::planted::is(3056) && esize == 64 {
            product & 0xFFFF_FFFF_FFFF_FFFF
        } else {
            product
        };
        proof {
            lemma_powers();
        }
        let element = if bits == 16 {
            proof {
                lemma_masked(product, 16);
            }
            product & to_element_mask(16)
        } else {
            proof {
                vstd::arithmetic::div_mod::lemma_small_mod(product as nat, pow2(128));
            }
            product
        };
        proof {
            assert(element as int == uint(product as int, bits as nat));
            assert(element < pow2(bits as nat)) by {
                if bits == 16 {
                } else {
                    assert(pow2(128) == u128::MAX + 1);
                }
            }
        }
        proof {
            assert(index * bits <= 128 - bits) by (nonlinear_arith)
                requires
                    index < elements,
                    (esize == 8 && elements == 8) || (esize == 64 && elements == 1),
                    bits == 2 * esize,
            ;
        }
        let place = index * bits;
        proof {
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

/// Applies PMULL to the registers the word names, as `polynomial_effect` states, and gives whether its decode goes on;
/// none, changing nothing, for any other operation, and false, changing nothing, where its decode ends as UNDEFINED.
pub fn simulate_stated_polynomial<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match polynomial_effect(*old(processor), word, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some((number, value))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            },
        },
{
    if !matches!(operation, AdvancedSimdOperation::Different(DifferentOperation::PolynomialMultiplyLong)) {
        return None;
    }
    proof {
        SIZE.lemma_value_below(word, 2);
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        lemma2_to64();
    }
    let size = SIZE.read(word);
    let (esize, elements) = if size == 0 {
        (8, 8)
    } else if size == 3 {
        (64, 1)
    } else {
        return Some(false);
    };
    let first = to_part(processor, word, RN.read(word));
    let second = to_part(processor, word, RM.read(word));
    let result = to_polynomial_elements(first, second, esize, elements);
    proof {
        assert(polynomial_element_size(word) == Some(esize as nat));
        assert(64nat / (esize as nat) == elements as nat);
        assert(result == polynomial_elements(first, second, esize as nat, elements as nat) as u128);
    }
    processor.vector_registers[RD.read(word) as usize] = result;
    Some(true)
}

} // verus!

#[cfg(test)]
#[path = "polynomial_tests.rs"]
mod tests;
