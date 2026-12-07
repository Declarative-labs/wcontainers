//! The Advanced SIMD instructions that take each byte of the result from one byte of their operands: EXT, TBL and
//! TBX, REV16, REV32 and REV64, NOT, RBIT and CNT, as Arm's pseudocode gives them (for example
//! [EXT](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/EXT--Extract-vector-from-pair-of-vectors-),
//! [TBL](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/TBL--Table-vector-lookup-)
//! and [REV64](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/REV64--Reverse-elements-in-64-bit-doublewords--vector--)).
//! None of them reads FPCR or raises a floating-point exception.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u128_shl_is_mul;
use vstd::prelude::*;

use super::copy::IMM4;
use super::{Q, SIZE, to_element};
#[cfg(verus_keep_ghost)]
use super::{element_of, lemma_powers};
use crate::Processor;
use crate::advanced_simd::{AdvancedSimdOperation, MiscOperation};
use crate::encoding::{Field, RD, RM, RN};

verus! {

/// op<12> of TBL and TBX: TBX (1) keeps Vd's byte where an index is past the table.
pub const TABLE_KEEPS: Field = Field { lowest_bit: 12, width: 1 };

/// len<14:13>: the table's registers less one.
pub const TABLE_LENGTH: Field = Field { lowest_bit: 13, width: 2 };

/// o0<12> of REV16, REV32 and REV64: with U<29>, the container is `64 >> UInt(o0::U)` bits.
pub const REVERSE_O0: Field = Field { lowest_bit: 12, width: 1 };

/// U<29> of REV16, REV32 and REV64.
pub const REVERSE_U: Field = Field { lowest_bit: 29, width: 1 };

/// The instructions this file states, each taking every byte of its result from one byte of its operands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bytewise {
    /// NOT.
    Not,
    /// RBIT.
    ReverseBits,
    /// CNT.
    CountBits,
    /// REV16, REV32 and REV64.
    Reverse,
    /// EXT.
    Extract,
    /// TBL and TBX.
    Table,
}

/// The instruction of this file the Advanced SIMD operation is, none for any other.
pub open spec fn bytewise_of(operation: AdvancedSimdOperation) -> Option<Bytewise> {
    match operation {
        AdvancedSimdOperation::Extract => Some(Bytewise::Extract),
        AdvancedSimdOperation::Table { .. } => Some(Bytewise::Table),
        AdvancedSimdOperation::Misc(MiscOperation::Reverse(_)) => Some(Bytewise::Reverse),
        AdvancedSimdOperation::Misc(MiscOperation::Not) => Some(Bytewise::Not),
        AdvancedSimdOperation::Misc(MiscOperation::ReverseBits) => Some(Bytewise::ReverseBits),
        AdvancedSimdOperation::Misc(MiscOperation::CountBits) => Some(Bytewise::CountBits),
        _ => None,
    }
}

/// csize DIV 8 of REV: `64 >> UInt(o0::U)` bits.
pub open spec fn container_bytes(word: u32) -> nat {
    let o0_u = REVERSE_O0.value(word) * 2 + REVERSE_U.value(word);
    if o0_u == 0 {
        8
    } else if o0_u == 1 {
        4
    } else if o0_u == 2 {
        2
    } else {
        1
    }
}

/// esize DIV 8 of REV: `8 << UInt(size)` bits.
pub open spec fn element_bytes(word: u32) -> nat {
    if SIZE.value(word) == 0 {
        1
    } else if SIZE.value(word) == 1 {
        2
    } else if SIZE.value(word) == 2 {
        4
    } else {
        8
    }
}

/// Where the decode ends as UNDEFINED: EXT with Q clear and imm4<3> set, CNT with a size other than 00, and REV whose
/// container is no larger than its element.
pub open spec fn is_refused(word: u32, bytewise: Bytewise) -> bool {
    match bytewise {
        Bytewise::Extract => Q.value(word) == 0 && IMM4.value(word) >= 8,
        Bytewise::CountBits => SIZE.value(word) != 0,
        Bytewise::Reverse => container_bytes(word) <= element_bytes(word),
        Bytewise::Not | Bytewise::ReverseBits | Bytewise::Table => false,
    }
}

/// The byte of REV's operand that lands at the index: `Reverse{csize}(container, esize)` puts the container's elements
/// in the opposite order, so the byte at offset `within` of a container comes from the element `elements - 1 - within
/// DIV element` of the same container, at the same offset inside its element.
pub open spec fn reversed_index(index: nat, container: nat, element: nat) -> nat {
    let within = index % container;
    (index - within + ((container / element - 1 - within / element) * element + within % element)) as nat
}

/// `BitCount` of a byte.
pub open spec fn bits_counted(byte: u8) -> int {
    (byte & 1) as int + ((byte >> 1u8) & 1) as int + ((byte >> 2u8) & 1) as int + ((byte >> 3u8) & 1) as int
        + ((byte >> 4u8) & 1) as int + ((byte >> 5u8) & 1) as int + ((byte >> 6u8) & 1) as int + ((byte >> 7u8) & 1) as int
}

/// RBIT of a byte: `rev[(esize-1)-i] = element[i]` for each bit i.
pub open spec fn bits_reversed(byte: u8) -> u8 {
    ((byte & 1) << 7u8) | (((byte >> 1u8) & 1) << 6u8) | (((byte >> 2u8) & 1) << 5u8) | (((byte >> 3u8) & 1)
        << 4u8) | (((byte >> 4u8) & 1) << 3u8) | (((byte >> 5u8) & 1) << 2u8) | (((byte >> 6u8) & 1) << 1u8) | ((byte
        >> 7u8) & 1)
}

/// `result[index*:8]` as the instruction's pseudocode assigns it: NOT, RBIT and CNT of the operand's byte at the index;
/// REV the byte its container's reversal puts there; EXT the byte at the index plus imm4 of `hi::lo`, `V{datasize}(m)`
/// above `V{datasize}(n)`; TBL and TBX the table byte the index's byte of Vm names, the table V(n) to V((n + len) MOD
/// 32) from the lowest byte up, and past the table zero for TBL and Vd's byte for TBX.
pub open spec fn rearranged_byte<L>(processor: Processor<L>, word: u32, bytewise: Bytewise, index: nat) -> int {
    let (d, n, m) = (RD.value(word), RN.value(word), RM.value(word));
    let operand = processor.vector_registers@[n as int];
    let byte = element_of(operand, index, 8);
    match bytewise {
        Bytewise::Not => 255 - byte,
        Bytewise::ReverseBits => bits_reversed(byte as u8) as int,
        Bytewise::CountBits => bits_counted(byte as u8),
        Bytewise::Reverse => element_of(
            operand,
            reversed_index(index, container_bytes(word), element_bytes(word)),
            8,
        ),
        Bytewise::Extract => {
            let bytes: nat = if Q.value(word) == 1 {
                16
            } else {
                8
            };
            let source = index + IMM4.value(word);
            if source < bytes {
                element_of(operand, source, 8)
            } else {
                element_of(processor.vector_registers@[m as int], (source - bytes) as nat, 8)
            }
        },
        Bytewise::Table => {
            let table_index = element_of(processor.vector_registers@[m as int], index, 8);
            if table_index < 16 * (TABLE_LENGTH.value(word) + 1) {
                element_of(processor.vector_registers@[((n + table_index / 16) % 32) as int], (table_index % 16) as nat, 8)
            } else if TABLE_KEEPS.value(word) == 1 {
                element_of(processor.vector_registers@[d as int], index, 8)
            } else {
                0
            }
        },
    }
}

/// The first `count` bytes of the result, each at its place, the rest zero.
pub open spec fn rearranged_bytes<L>(processor: Processor<L>, word: u32, bytewise: Bytewise, count: nat) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        rearranged_bytes(processor, word, bytewise, (count - 1) as nat) + rearranged_byte(
            processor,
            word,
            bytewise,
            (count - 1) as nat,
        ) * pow2(((count - 1) * 8) as nat)
    }
}

/// What the instruction does with the word: `V{datasize}(d) = result`, datasize `64 << UInt(Q)`, where its decode goes
/// on; none inside (UNDEFINED) where `is_refused`; none for any other Advanced SIMD operation.
pub open spec fn rearranged_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<(u32, u128)>,
> {
    let bytes: nat = if Q.value(word) == 1 {
        16
    } else {
        8
    };
    match bytewise_of(operation) {
        None => None,
        Some(bytewise) => if is_refused(word, bytewise) {
            Some(None)
        } else {
            Some(Some((RD.value(word) as u32, rearranged_bytes(processor, word, bytewise, bytes) as u128)))
        },
    }
}

/// The byte REV takes lies in the same container, inside the register's first 16 bytes, for a container of 2, 4 or 8
/// bytes and an element smaller than it.
proof fn lemma_reversed_index(index: nat, container: nat, element: nat)
    requires
        index < 16,
        container == 2 || container == 4 || container == 8,
        element == 1 || element == 2 || element == 4,
        element < container,
    ensures
        index % container <= index,
        (index % container) / element < container / element,
        reversed_index(index, container, element) < 16,
        index < 8 ==> reversed_index(index, container, element) < 8,
{
    if container == 2 {
        lemma_reversed_index_of(index, 2, 1);
    } else if container == 4 && element == 1 {
        lemma_reversed_index_of(index, 4, 1);
    } else if container == 4 {
        lemma_reversed_index_of(index, 4, 2);
    } else if element == 1 {
        lemma_reversed_index_of(index, 8, 1);
    } else if element == 2 {
        lemma_reversed_index_of(index, 8, 2);
    } else {
        lemma_reversed_index_of(index, 8, 4);
    }
}

/// `lemma_reversed_index` for one container and element size.
proof fn lemma_reversed_index_of(index: nat, container: nat, element: nat)
    requires
        index < 16,
        (container == 2 && element == 1) || (container == 4 && (element == 1 || element == 2)) || (container == 8 && (
        element == 1 || element == 2 || element == 4)),
    ensures
        index % container <= index,
        (index % container) / element < container / element,
        reversed_index(index, container, element) < 16,
        index < 8 ==> reversed_index(index, container, element) < 8,
{
    let within = index % container;
    let reversed = (container / element - 1 - within / element) * element + within % element;
    assert(within <= index && within / element < container / element && index - within + reversed < 16 && (index < 8
        ==> index - within + reversed < 8)) by (nonlinear_arith)
        requires
            index < 16,
            (container == 2 && element == 1) || (container == 4 && (element == 1 || element == 2)) || (container == 8 && (
            element == 1 || element == 2 || element == 4)),
            within == index % container,
            reversed == (container / element - 1 - within / element) * element + within % element,
    ;
}

/// The byte REV takes, as `reversed_index` states.
fn to_reversed_index(index: u32, container: u32, element: u32) -> (source: u32)
    requires
        index < 16,
        container == 2 || container == 4 || container == 8,
        element == 1 || element == 2 || element == 4,
        element < container,
    ensures
        source as nat == reversed_index(index as nat, container as nat, element as nat),
        source < 16,
        index < 8 ==> source < 8,
{
    proof {
        lemma_reversed_index(index as nat, container as nat, element as nat);
    }
    let within = index % container;
    index - within + ((container / element - 1 - within / element) * element + within % element)
}

/// `BitCount` of a byte, as `bits_counted` states.
fn to_bits_counted(byte: u8) -> (count: u128)
    ensures
        count as int == bits_counted(byte),
        count <= 8,
{
    proof {
        assert(byte & 1 <= 1 && (byte >> 1u8) & 1 <= 1 && (byte >> 2u8) & 1 <= 1 && (byte >> 3u8) & 1 <= 1 && (byte
            >> 4u8) & 1 <= 1 && (byte >> 5u8) & 1 <= 1 && (byte >> 6u8) & 1 <= 1 && (byte >> 7u8) & 1 <= 1) by (bit_vector);
    }
    (byte & 1) as u128 + ((byte >> 1u8) & 1) as u128 + ((byte >> 2u8) & 1) as u128 + ((byte >> 3u8) & 1) as u128
        + ((byte >> 4u8) & 1) as u128 + ((byte >> 5u8) & 1) as u128 + ((byte >> 6u8) & 1) as u128 + ((byte >> 7u8) & 1)
        as u128
}

/// RBIT of a byte, as `bits_reversed` states.
fn to_bits_reversed(byte: u8) -> (reversed: u8)
    ensures
        reversed == bits_reversed(byte),
{
    ((byte & 1) << 7u8) | (((byte >> 1u8) & 1) << 6u8) | (((byte >> 2u8) & 1) << 5u8) | (((byte >> 3u8) & 1)
        << 4u8) | (((byte >> 4u8) & 1) << 3u8) | (((byte >> 5u8) & 1) << 2u8) | (((byte >> 6u8) & 1) << 1u8) | ((byte
        >> 7u8) & 1)
}

/// The instruction of this file the operation is, as `bytewise_of` states.
fn to_bytewise(operation: AdvancedSimdOperation) -> (bytewise: Option<Bytewise>)
    ensures
        bytewise == bytewise_of(operation),
{
    match operation {
        AdvancedSimdOperation::Extract => Some(Bytewise::Extract),
        AdvancedSimdOperation::Table { .. } => Some(Bytewise::Table),
        AdvancedSimdOperation::Misc(MiscOperation::Reverse(_)) => Some(Bytewise::Reverse),
        AdvancedSimdOperation::Misc(MiscOperation::Not) => Some(Bytewise::Not),
        AdvancedSimdOperation::Misc(MiscOperation::ReverseBits) => Some(Bytewise::ReverseBits),
        AdvancedSimdOperation::Misc(MiscOperation::CountBits) => Some(Bytewise::CountBits),
        _ => None,
    }
}

/// The result's byte at the index, as `rearranged_byte` states.
fn to_rearranged_byte<LevelSpecific>(
    processor: &Processor<LevelSpecific>,
    word: u32,
    bytewise: Bytewise,
    index: u32,
) -> (byte: u128)
    requires
        !is_refused(word, bytewise),
        index < 16,
        Q.value(word) == 0 ==> index < 8,
    ensures
        byte as int == rearranged_byte(*processor, word, bytewise, index as nat),
        byte < 256,
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        IMM4.lemma_value_below(word, 4);
        Q.lemma_value_below(word, 1);
        SIZE.lemma_value_below(word, 2);
        TABLE_LENGTH.lemma_value_below(word, 2);
        TABLE_KEEPS.lemma_value_below(word, 1);
        REVERSE_O0.lemma_value_below(word, 1);
        REVERSE_U.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_powers();
    }
    let (d, n, m) = (RD.read(word), RN.read(word), RM.read(word));
    let operand = processor.vector_registers[n as usize];
    match bytewise {
        Bytewise::Not => 255 - to_element(operand, index, 8),
        Bytewise::ReverseBits => to_bits_reversed(to_element(operand, index, 8) as u8) as u128,
        Bytewise::CountBits => {
            let count = to_bits_counted(to_element(operand, index, 8) as u8);
            // The planted bug counts the clear bits.
            if crate::planted::is(3055) {
                8 - count
            } else {
                count
            }
        },
        Bytewise::Reverse => {
            let o0_u = REVERSE_O0.read(word) * 2 + REVERSE_U.read(word);
            let container = if o0_u == 0 {
                8
            } else if o0_u == 1 {
                4
            } else if o0_u == 2 {
                2
            } else {
                1
            };
            // The planted bug reverses inside doublewords whatever the container.
            let container = if crate::planted::is(3018) {
                8
            } else {
                container
            };
            let size = SIZE.read(word);
            let element = if size == 0 {
                1
            } else if size == 1 {
                2
            } else if size == 2 {
                4
            } else {
                8
            };
            to_element(operand, to_reversed_index(index, container, element), 8)
        },
        Bytewise::Extract => {
            let bytes: u32 = if Q.read(word) == 1 {
                16
            } else {
                8
            };
            let position = IMM4.read(word);
            // The planted bug starts one byte later where that byte is inside the register.
            let position = if crate::planted::is(3023) && position + 1 < bytes {
                position + 1
            } else {
                position
            };
            let source = index + position;
            if source < bytes {
                to_element(operand, source, 8)
            } else {
                to_element(processor.vector_registers[m as usize], source - bytes, 8)
            }
        },
        Bytewise::Table => {
            let table_index = to_element(processor.vector_registers[m as usize], index, 8) as u32;
            if table_index < 16 * (TABLE_LENGTH.read(word) + 1) {
                // The planted bug takes every byte from the first register of the table.
                let offset = if crate::planted::is(3021) {
                    0
                } else {
                    table_index / 16
                };
                to_element(processor.vector_registers[((n + offset) % 32) as usize], table_index % 16, 8)
            } else if TABLE_KEEPS.read(word) == 1 && !crate::planted::is(3022) {
                to_element(processor.vector_registers[d as usize], index, 8)
            } else {
                0
            }
        },
    }
}

/// Applies the instruction to the registers the word names, as `rearranged_effect` states, and gives whether its decode
/// goes on; none, changing nothing, for any other Advanced SIMD operation, and false, changing nothing, where its decode
/// ends as UNDEFINED.
pub fn simulate_stated_rearranged<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match rearranged_effect(*old(processor), word, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some((number, value))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            },
        },
{
    proof {
        RD.lemma_value_below(word, 5);
        Q.lemma_value_below(word, 1);
        lemma2_to64();
    }
    let bytewise = to_bytewise(operation)?;
    let refused = match bytewise {
        Bytewise::Extract => Q.read(word) == 0 && IMM4.read(word) >= 8,
        Bytewise::CountBits => SIZE.read(word) != 0,
        Bytewise::Reverse => {
            let o0_u = REVERSE_O0.read(word) * 2 + REVERSE_U.read(word);
            let size = SIZE.read(word);
            // csize <= esize: a container of 64 >> o0_u bits and an element of 8 << size bits.
            (o0_u == 0 && size >= 3) || (o0_u == 1 && size >= 2) || (o0_u == 2 && size >= 1) || o0_u == 3
        },
        Bytewise::Not | Bytewise::ReverseBits | Bytewise::Table => false,
    };
    if refused {
        return Some(false);
    }
    let bytes: u32 = if Q.read(word) == 1 {
        16
    } else {
        8
    };
    let mut result: u128 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
    }
    while index < bytes
        invariant
            *processor == *old(processor),
            bytewise_of(operation) == Some(bytewise),
            !is_refused(word, bytewise),
            bytes == if Q.value(word) == 1 { 16u32 } else { 8u32 },
            index <= bytes,
            result as int == rearranged_bytes(*processor, word, bytewise, index as nat),
            result < pow2((index * 8) as nat),
        decreases bytes - index,
    {
        let byte = to_rearranged_byte(processor, word, bytewise, index);
        let shift = (index * 8) as u128;
        proof {
            lemma_powers();
            lemma2_to64();
            let (low, step) = (pow2(shift as nat) as int, pow2(8) as int);
            lemma_pow2_adds(shift as nat, 8);
            lemma_pow2_pos(shift as nat);
            if shift + 8 < 128 {
                lemma_pow2_strictly_increases((shift + 8) as nat, 128);
            }
            assert((index + 1) * 8 == index * 8 + 8);
            assert(result as int + byte as int * low < low * step) by (nonlinear_arith)
                requires
                    result < low,
                    byte < step,
                    low > 0,
            ;
            assert(byte as int * low <= u128::MAX) by (nonlinear_arith)
                requires
                    result as int + byte as int * low < low * step,
                    low * step <= pow2(128),
                    pow2(128) == u128::MAX + 1,
                    0 <= result,
            ;
            lemma_u128_shl_is_mul(byte, shift);
        }
        result += byte << shift;
        index += 1;
    }
    let destination = RD.read(word);
    processor.vector_registers[destination as usize] = result;
    Some(true)
}

} // verus!
