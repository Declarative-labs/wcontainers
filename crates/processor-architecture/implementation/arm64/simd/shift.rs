//! The Advanced SIMD shifts by an immediate that neither saturate nor convert, as Arm's pseudocode gives them
//! ([SSHR](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SSHR--Signed-shift-right--immediate--),
//! USHR, SRSHR, URSHR, SSRA, USRA, SRSRA, URSRA,
//! [SHL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHL--Shift-left--immediate--),
//! [SLI](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SLI--Shift-left-and-insert--immediate--),
//! [SRI](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRI--Shift-right-and-insert--immediate--),
//! of vectors and of a doubleword scalar;
//! [SHRN and RSHRN](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHRN--SHRN2--Shift-right-narrow--immediate--);
//! [SSHLL and USHLL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SSHLL--SSHLL2--Signed-shift-left-long--immediate--)):
//! esize from the highest set bit of immh, the shift from immh:immb.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u128_shl_is_mul;
use vstd::prelude::*;

use super::{Q, to_element, to_integer, to_masked, to_shifted, to_truncated};
#[cfg(verus_keep_ghost)]
use super::{element_of, integer_of, is_element_size, lemma_powers, shifted};
use crate::Processor;
use crate::advanced_simd::{AdvancedSimdOperation, Narrowing, ShiftOperation};
use crate::encoding::{Field, RD, RN};
use crate::operand::Signedness;
#[cfg(verus_keep_ghost)]
use crate::pseudocode::uint;

verus! {

/// immh<22:19>, whose highest set bit gives the element size.
pub const IMMH: Field = Field { lowest_bit: 19, width: 4 };

/// immh:immb<22:16>, from which the shift is taken.
pub const IMMH_IMMB: Field = Field { lowest_bit: 16, width: 7 };

/// Bit 28: set for the scalar class (01, U, 11111<28:24>), clear for the vector class (0, Q, U, 01111<28:24>).
pub const SCALAR: Field = Field { lowest_bit: 28, width: 1 };

/// `HighestSetBit(immh)` of a nonzero immh.
pub open spec fn highest_set_bit(immh: nat) -> nat {
    if immh >= 8 {
        3
    } else if immh >= 4 {
        2
    } else if immh >= 2 {
        1
    } else {
        0
    }
}

/// The signedness of `Int(element, unsigned)`.
pub open spec fn signedness_of(unsigned: bool) -> Signedness {
    if unsigned {
        Signedness::Unsigned
    } else {
        Signedness::Signed
    }
}

/// Whether the shift is one of this file's: every right shift, SHL, SLI, SRI, SSHLL, USHLL, SHRN and RSHRN.
pub open spec fn is_plain_shift(operation: ShiftOperation) -> bool {
    match operation {
        ShiftOperation::ShiftRight { .. } | ShiftOperation::ShiftLeft | ShiftOperation::Insert { .. }
        | ShiftOperation::ShiftLeftLong(_) => true,
        ShiftOperation::ShiftRightNarrow { narrowing, .. } => narrowing is Truncate,
        _ => false,
    }
}

/// Whether the shift moves left: SHL, SLI, SSHLL and USHLL, whose shift is `UInt(immh:immb) - esize`; the others move
/// right by `2 * esize - UInt(immh:immb)`.
pub open spec fn is_left(operation: ShiftOperation) -> bool {
    match operation {
        ShiftOperation::ShiftLeft | ShiftOperation::ShiftLeftLong(_) => true,
        ShiftOperation::Insert { left } => left,
        _ => false,
    }
}

/// The esize, shift and count of elements the decode gives for a nonzero immh: none (UNDEFINED) for a narrowing or a
/// widening where immh<3> is set; for a doubleword scalar where it is clear; and for a vector of 64 bits where it is
/// set. The narrowing and the widening take 64 bits; a vector `64 << Q` bits; the scalar one doubleword.
pub open spec fn shift_shape(word: u32, operation: ShiftOperation) -> Option<(nat, nat, nat)> {
    let immh = IMMH.value(word);
    let esize = 8 * pow2(highest_set_bit(immh));
    let immediate = IMMH_IMMB.value(word);
    let shift = if is_left(operation) {
        immediate - esize
    } else {
        2 * esize - immediate
    };
    if operation is ShiftRightNarrow || operation is ShiftLeftLong {
        if immh >= 8 {
            None
        } else {
            Some((esize, shift as nat, 64nat / esize))
        }
    } else if SCALAR.value(word) == 1 {
        if immh < 8 {
            None
        } else {
            Some((esize, shift as nat, 1))
        }
    } else if immh >= 8 && Q.value(word) == 0 {
        None
    } else {
        Some((esize, shift as nat, (64nat * (Q.value(word) + 1)) / esize))
    }
}

/// `Elem[result, index, esize]` (2 * esize for a widening) as each instruction's loop gives it: a right shift
/// `(Int(Elem[operand], unsigned) + round_const) >> shift`, added to `Elem[V[d]]` where it accumulates; SHL
/// `LSL(Elem[operand], shift)`; SLI and SRI `(Elem[V[d]] AND NOT(mask)) OR shifted`, the mask `LSL(Ones(esize), shift)`
/// or `LSR(Ones(esize), shift)` and shifted the element moved alike; a narrowing `(UInt(Elem[operand, 2 * esize]) +
/// round_const) >> shift`; a widening `Int(Elem[Vpart[n, part]], unsigned) << shift`; each its low bits.
pub open spec fn shift_element<L>(
    processor: Processor<L>,
    word: u32,
    operation: ShiftOperation,
    esize: nat,
    shift: nat,
    elements: nat,
    index: nat,
) -> int {
    let operand = processor.vector_registers@[RN.value(word) as int];
    let destination = processor.vector_registers@[RD.value(word) as int];
    match operation {
        ShiftOperation::ShiftRight { unsigned, rounding, accumulate } => uint(
            (if accumulate {
                element_of(destination, index, esize)
            } else {
                0
            }) + shifted(integer_of(element_of(operand, index, esize), esize, signedness_of(unsigned)), -shift, rounding),
            esize,
        ),
        ShiftOperation::ShiftLeft => uint(element_of(operand, index, esize) * pow2(shift), esize),
        ShiftOperation::Insert { left } => {
            let ones = uint(-1, esize) as u128;
            let element = element_of(operand, index, esize) as u128;
            let (mask, moved) = if left {
                ((ones << (shift as u128)) & ones, (element << (shift as u128)) & ones)
            } else {
                (ones >> (shift as u128), element >> (shift as u128))
            };
            ((element_of(destination, index, esize) as u128 & !mask) | moved) as int
        },
        ShiftOperation::ShiftRightNarrow { rounding, .. } => uint(
            shifted(element_of(operand, index, 2 * esize), -shift, rounding),
            esize,
        ),
        ShiftOperation::ShiftLeftLong(unsigned) => uint(
            integer_of(element_of(operand, Q.value(word) * elements + index, esize), esize, signedness_of(unsigned))
                * pow2(shift),
            2 * esize,
        ),
        _ => 0,
    }
}

/// The bits of each element of the result: twice esize for a widening, esize otherwise.
pub open spec fn result_bits(operation: ShiftOperation, esize: nat) -> nat {
    if operation is ShiftLeftLong {
        2 * esize
    } else {
        esize
    }
}

/// The result's first `count` elements, each at its place, the rest zero.
pub open spec fn shifted_elements<L>(
    processor: Processor<L>,
    word: u32,
    operation: ShiftOperation,
    esize: nat,
    shift: nat,
    elements: nat,
    count: nat,
) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        shifted_elements(processor, word, operation, esize, shift, elements, (count - 1) as nat) + shift_element(
            processor,
            word,
            operation,
            esize,
            shift,
            elements,
            (count - 1) as nat,
        ) * pow2(((count - 1) * result_bits(operation, esize)) as nat)
    }
}

/// What the shift does with the word: none for an operation not of this file, and for immh 0000, which is a modified
/// immediate's word (`SEE(asimdimm)`); inside, none (UNDEFINED) where `shift_shape` refuses, else `V[d] = result`, which zeroes the bits above it, but for SHRN2 and RSHRN2 (Q set),
/// whose `Vpart[d, 1] = result` keeps the lower doubleword.
pub open spec fn shift_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<(u32, u128)>,
> {
    match operation {
        AdvancedSimdOperation::Shift(shift) => if !is_plain_shift(shift) || IMMH.value(word) == 0 {
            None
        } else {
            Some(
                match shift_shape(word, shift) {
                    None => None,
                    Some((esize, amount, elements)) => {
                        let d = RD.value(word);
                        let result = shifted_elements(processor, word, shift, esize, amount, elements, elements);
                        Some(
                            (
                                d as u32,
                                if shift is ShiftRightNarrow && Q.value(word) == 1 {
                                    result * pow2(64) + processor.vector_registers@[d as int] as int % pow2(64) as int
                                } else {
                                    result
                                } as u128,
                            ),
                        )
                    },
                },
            )
        },
        _ => None,
    }
}

/// esize, the shift and the count of elements, as `shift_shape` states, with the bounds the element loop needs.
fn to_shift_shape(word: u32, operation: ShiftOperation) -> (shape: Option<(u32, u32, u32)>)
    requires
        IMMH.value(word) != 0,
    ensures
        match shape {
            None => shift_shape(word, operation) is None,
            Some((esize, shift, elements)) => {
                &&& shift_shape(word, operation) == Some((esize as nat, shift as nat, elements as nat))
                &&& is_element_size(esize as nat)
                &&& elements * result_bits(operation, esize as nat) <= 128
                &&& elements >= 1
                &&& if is_left(operation) {
                    shift < esize
                } else {
                    1 <= shift <= esize
                }
                &&& (operation is ShiftRightNarrow || operation is ShiftLeftLong) ==> esize <= 32 && elements * esize
                    == 64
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
    let esize: u32 = if immh >= 8 {
        64
    } else if immh >= 4 {
        32
    } else if immh >= 2 {
        16
    } else {
        8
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
    let left = matches!(operation, ShiftOperation::ShiftLeft | ShiftOperation::ShiftLeftLong(_) | ShiftOperation::Insert {
        left: true,
    });
    let shift = if left {
        immediate - esize
    } else {
        2 * esize - immediate
    };
    let narrow_or_long = matches!(operation, ShiftOperation::ShiftRightNarrow { .. } | ShiftOperation::ShiftLeftLong(_));
    if narrow_or_long {
        if immh >= 8 {
            return None;
        }
        return Some((esize, shift, 64 / esize));
    }
    if SCALAR.read(word) == 1 {
        if immh < 8 {
            return None;
        }
        return Some((esize, shift, 1));
    }
    if immh >= 8 && Q.read(word) == 0 {
        return None;
    }
    Some((esize, shift, (64 * (Q.read(word) + 1)) / esize))
}

/// A value below 2^esize is its own low esize bits.
proof fn lemma_own_bits(value: int, esize: nat)
    requires
        0 <= value < pow2(esize),
    ensures
        uint(value, esize) == value,
{
    vstd::arithmetic::div_mod::lemma_small_mod(value as nat, pow2(esize));
}

/// esize ones as `uint(-1, esize)` gives them: 2^esize - 1.
proof fn lemma_ones(esize: nat)
    ensures
        uint(-1, esize) == pow2(esize) - 1,
{
    lemma_pow2_pos(esize);
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse(-1, pow2(esize) as int, -1, pow2(esize) - 1);
}

/// One element of the result, as `shift_element` states, below 2^result_bits.
fn to_shift_element<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    operation: ShiftOperation,
    esize: u32,
    shift: u32,
    elements: u32,
    index: u32,
) -> (element: u128)
    requires
        is_plain_shift(operation),
        is_element_size(esize as nat),
        elements * result_bits(operation, esize as nat) <= 128,
        index < elements,
        if is_left(operation) {
            shift < esize
        } else {
            1 <= shift <= esize
        },
        (operation is ShiftRightNarrow || operation is ShiftLeftLong) ==> esize <= 32 && elements * esize == 64,
    ensures
        element as int == shift_element(*processor, word, operation, esize as nat, shift as nat, elements as nat, index as nat),
        element < pow2(result_bits(operation, esize as nat)),
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        Q.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_powers();
        lemma_pow2_pos(esize as nat);
        vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, elements as int, result_bits(operation, esize as nat) as int);
    }
    let operand = processor.vector_registers[RN.read(word) as usize];
    let destination = processor.vector_registers[RD.read(word) as usize];
    match operation {
        ShiftOperation::ShiftRight { unsigned, rounding, accumulate } => {
            proof {
                assert((index + 1) * esize <= 128);
            }
            let element = to_element(operand, index, esize);
            let signedness = if unsigned {
                Signedness::Unsigned
            } else {
                Signedness::Signed
            };
            let value = to_integer(element, esize, signedness);
            // The planted bug gives zero for a shift by the whole element.
            let moved = if crate::planted::is(3012) && shift == esize {
                0
            } else {
                to_shifted(element, value, -(shift as i128), rounding, esize)
            };
            // The planted bug leaves out the accumulator.
            if accumulate && !crate::planted::is(3013) {
                let accumulator = to_element(destination, index, esize);
                proof {
                    vstd::arithmetic::div_mod::lemma_add_mod_noop_right(
                        accumulator as int,
                        shifted(value as int, -(shift as int), rounding),
                        pow2(esize as nat) as int,
                    );
                    lemma_pow2_strictly_increases(esize as nat, 128);
                }
                to_masked(accumulator + moved, esize)
            } else {
                proof {
                    assert(0 + shifted(value as int, -(shift as int), rounding) == shifted(value as int, -(shift as int), rounding));
                }
                moved
            }
        },
        ShiftOperation::ShiftLeft => {
            proof {
                assert((index + 1) * esize <= 128);
            }
            let element = to_element(operand, index, esize);
            proof {
                lemma_own_bits(element as int, esize as nat);
            }
            to_shifted(element, element as i128, shift as i128, false, esize)
        },
        ShiftOperation::Insert { left } => {
            proof {
                assert((index + 1) * esize <= 128);
                lemma_ones(esize as nat);
            }
            let element = to_element(operand, index, esize);
            let accumulator = to_element(destination, index, esize);
            let ones = super::to_element_mask(esize);
            let amount = shift as u128;
            // The planted bug clears the whole element for SRI by esize.
            let (mask, moved) = if left {
                ((ones << amount) & ones, (element << amount) & ones)
            } else if crate::planted::is(3014) && shift == esize {
                (ones, 0)
            } else {
                (ones >> amount, element >> amount)
            };
            let result = (accumulator & !mask) | moved;
            proof {
                assert(ones == (uint(-1, esize as nat) as u128));
                assert(accumulator <= ones && element <= ones);
                assert((accumulator & !mask) | moved <= ones) by (bit_vector)
                    requires
                        accumulator <= ones,
                        element <= ones,
                        ones == 0xFF || ones == 0xFFFF || ones == 0xFFFF_FFFF || ones == 0xFFFF_FFFF_FFFF_FFFF,
                        moved == (element << amount) & ones || moved == element >> amount || moved == 0,
                ;
            }
            result
        },
        ShiftOperation::ShiftRightNarrow { rounding, .. } => {
            let wide_size = 2 * esize;
            proof {
                assert((index + 1) * wide_size <= 128) by (nonlinear_arith)
                    requires
                        index < elements,
                        elements * esize == 64,
                        wide_size == 2 * esize,
                ;
                lemma_pow2_adds(esize as nat, esize as nat);
            }
            let wide = to_element(operand, index, wide_size);
            proof {
                lemma_own_bits(wide as int, wide_size as nat);
                lemma_pow2_pos(wide_size as nat);
            }
            // The planted bug rounds every narrowing.
            let moved = to_shifted(wide, wide as i128, -(shift as i128), rounding || crate::planted::is(3015), wide_size);
            proof {
                vstd::arithmetic::div_mod::lemma_mod_mod(
                    shifted(wide as int, -(shift as int), rounding),
                    pow2(esize as nat) as int,
                    pow2(esize as nat) as int,
                );
                assert(pow2(wide_size as nat) == pow2(esize as nat) * pow2(esize as nat));
            }
            to_masked(moved, esize)
        },
        _ => {
            // SSHLL and USHLL: the elements of Vpart[n, part] widened.
            let ShiftOperation::ShiftLeftLong(unsigned) = operation else {
                proof {
                    assert(false);
                }
                return 0;
            };
            let part = Q.read(word);
            let place = part * elements + index;
            proof {
                assert((place + 1) * esize <= 128) by (nonlinear_arith)
                    requires
                        index < elements,
                        elements * esize == 64,
                        part <= 1,
                        place == part * elements + index,
                ;
            }
            let element = to_element(operand, place, esize);
            // The planted bug widens with zeros whatever the instruction.
            let signedness = if unsigned || crate::planted::is(3016) {
                Signedness::Unsigned
            } else {
                Signedness::Signed
            };
            let value = to_integer(element, esize, signedness);
            proof {
                lemma_pow2_strictly_increases(shift as nat, 32);
                lemma_u128_shl_is_mul(1, shift as u128);
                assert(-0x1_0000_0000_0000_0000 < value * pow2(shift as nat) < 0x1_0000_0000_0000_0000) by (nonlinear_arith)
                    requires
                        -0x8000_0000 <= value < 0x1_0000_0000,
                        0 < pow2(shift as nat) < 0x1_0000_0000,
                ;
            }
            let factor = (1u128 << (shift as u128)) as i128;
            to_truncated(value * factor, 2 * esize)
        },
    }
}

/// The result's elements, each at its place, as `shifted_elements` states.
fn to_shifted_elements<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    operation: ShiftOperation,
    esize: u32,
    shift: u32,
    elements: u32,
) -> (result: u128)
    requires
        is_plain_shift(operation),
        is_element_size(esize as nat),
        elements * result_bits(operation, esize as nat) <= 128,
        if is_left(operation) {
            shift < esize
        } else {
            1 <= shift <= esize
        },
        (operation is ShiftRightNarrow || operation is ShiftLeftLong) ==> esize <= 32 && elements * esize == 64,
    ensures
        result as int == shifted_elements(*processor, word, operation, esize as nat, shift as nat, elements as nat, elements as nat),
        result < pow2((elements * result_bits(operation, esize as nat)) as nat),
{
    let bits = if matches!(operation, ShiftOperation::ShiftLeftLong(_)) {
        2 * esize
    } else {
        esize
    };
    let mut result: u128 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
        lemma2_to64();
    }
    while index < elements
        invariant
            is_plain_shift(operation),
            is_element_size(esize as nat),
            bits as nat == result_bits(operation, esize as nat),
            elements * bits <= 128,
            if is_left(operation) {
                shift < esize
            } else {
                1 <= shift <= esize
            },
            (operation is ShiftRightNarrow || operation is ShiftLeftLong) ==> esize <= 32 && elements * esize == 64,
            index <= elements,
            result as int == shifted_elements(*processor, word, operation, esize as nat, shift as nat, elements as nat, index as nat),
            result < pow2((index * bits) as nat),
        decreases elements - index,
    {
        let element = to_shift_element(processor, word, operation, esize, shift, elements, index);
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, elements as int, bits as int);
            assert(index * bits <= 128) by (nonlinear_arith)
                requires
                    (index + 1) * bits <= 128,
                    bits >= 0,
            ;
        }
        let place = (index * bits) as u128;
        proof {
            let (low, step) = (pow2(place as nat) as int, pow2(bits as nat) as int);
            lemma_powers();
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
            lemma_u128_shl_is_mul(element, place);
        }
        result += element << place;
        index += 1;
    }
    result
}

/// Applies the shift to the registers the word names, as `shift_effect` states, and gives whether its decode goes on;
/// none, changing nothing, for an operation not of this file, and false, changing nothing, where its decode ends as
/// UNDEFINED.
pub fn simulate_stated_shift<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match shift_effect(*old(processor), word, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some((number, value))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            },
        },
{
    let AdvancedSimdOperation::Shift(shift) = operation else {
        return None;
    };
    let plain = match shift {
        ShiftOperation::ShiftRight { .. } | ShiftOperation::ShiftLeft | ShiftOperation::Insert { .. }
        | ShiftOperation::ShiftLeftLong(_) => true,
        ShiftOperation::ShiftRightNarrow { narrowing, .. } => matches!(narrowing, Narrowing::Truncate),
        _ => false,
    };
    proof {
        IMMH.lemma_value_below(word, 4);
        lemma2_to64();
    }
    if !plain || IMMH.read(word) == 0 {
        return None;
    }
    let Some((esize, amount, elements)) = to_shift_shape(word, shift) else {
        return Some(false);
    };
    let result = to_shifted_elements(processor, word, shift, esize, amount, elements);
    proof {
        RD.lemma_value_below(word, 5);
        Q.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_powers();
    }
    let d = RD.read(word);
    let value = if matches!(shift, ShiftOperation::ShiftRightNarrow { .. }) && Q.read(word) == 1 {
        let kept = processor.vector_registers[d as usize] & 0xFFFF_FFFF_FFFF_FFFF;
        proof {
            assert(elements * esize == 64);
            vstd::bits::lemma_u128_low_bits_mask_is_mod(processor.vector_registers[d as int], 64);
            vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
            assert(0xFFFF_FFFF_FFFF_FFFFu128 == vstd::bits::low_bits_mask(64) as u128);
            lemma_u128_shl_is_mul(result, 64);
            assert(result * 0x1_0000_0000_0000_0000 + kept <= u128::MAX) by (nonlinear_arith)
                requires
                    result < 0x1_0000_0000_0000_0000,
                    kept < 0x1_0000_0000_0000_0000,
            ;
        }
        (result << 64u128) + kept
    } else {
        result
    };
    processor.vector_registers[d as usize] = value;
    Some(true)
}

} // verus!

#[cfg(test)]
#[path = "shift_tests.rs"]
mod tests;
