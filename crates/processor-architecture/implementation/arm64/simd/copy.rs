//! The Advanced SIMD copy class, DUP, INS, UMOV and SMOV, and the modified immediate class, MOVI, MVNI, ORR, BIC and
//! FMOV of an immediate, as Arm's pseudocode gives them (for example
//! [DUP (general)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/DUP--general---Duplicate-general-purpose-register-to-vector-),
//! [INS (element)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/INS--element---Insert-vector-element-from-another-vector-element-),
//! [SMOV](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SMOV--Signed-move-vector-element-to-general-purpose-register-)
//! and [AdvSIMDExpandImm](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-vector#impl-aarch64.AdvSIMDExpandImm.3)).
//! None of them reads FPCR or raises a floating-point exception.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{
    lemma_pow2_adds, lemma_pow2_pos, lemma_pow2_strictly_increases, lemma2_to64, pow2,
};
#[cfg(verus_keep_ghost)]
use vstd::bits::lemma_u128_shl_is_mul;
use vstd::prelude::*;

use super::{Q, to_element, to_integer, to_masked, to_truncated};
#[cfg(verus_keep_ghost)]
use super::{element_of, is_element_size, lemma_powers};
use crate::Processor;
use crate::advanced_simd::AdvancedSimdOperation;
use crate::encoding::{Field, RD, RN};
use crate::operand::{RegisterThirtyOne, Signedness};
#[cfg(verus_keep_ghost)]
use crate::pseudocode::{sint, uint};
use crate::registers::{read_register, write_register};
#[cfg(verus_keep_ghost)]
use crate::registers::{register_file_written, register_read, stack_pointer_written};

verus! {

/// imm5<20:16>: an element's size, by its lowest set bit, and its index above that bit.
pub const IMM5: Field = Field { lowest_bit: 16, width: 5 };

/// imm4<14:11>: the source index of INS (element), above the element size's bits.
pub const IMM4: Field = Field { lowest_bit: 11, width: 4 };

/// op<29> of a modified immediate.
pub const OP: Field = Field { lowest_bit: 29, width: 1 };

/// cmode<15:12> of a modified immediate.
pub const CMODE: Field = Field { lowest_bit: 12, width: 4 };

/// o2<11> of a modified immediate.
pub const O2: Field = Field { lowest_bit: 11, width: 1 };

/// a:b:c<18:16>, the high three bits of a modified immediate's imm8.
pub const ABC: Field = Field { lowest_bit: 16, width: 3 };

/// d:e:f:g:h<9:5>, the low five bits of a modified immediate's imm8.
pub const DEFGH: Field = Field { lowest_bit: 5, width: 5 };

/// What a modified immediate does with the immediate, as the encoding index names its op and cmode: MOVI and FMOV move
/// it, MVNI moves its complement, ORR sets its bits in Vd and BIC clears them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ImmediateOperation {
    Move,
    MoveNot,
    Or,
    BitClear,
}

/// LowestSetBitNZ of imm5's low four bits, where one is set.
pub open spec fn lowest_set_bit(imm5: u32) -> u32 {
    if imm5 & 1 != 0 {
        0
    } else if imm5 & 2 != 0 {
        1
    } else if imm5 & 4 != 0 {
        2
    } else {
        3
    }
}

/// esize: `8 << size`.
pub open spec fn element_bits(size: u32) -> nat {
    if size == 0 {
        8
    } else if size == 1 {
        16
    } else if size == 2 {
        32
    } else {
        64
    }
}

/// `count` copies of the element, `esize` bits apart: `result[e*:esize] = element` for each e below count.
pub open spec fn copies(element: int, esize: nat, count: nat) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        copies(element, esize, (count - 1) as nat) + element * pow2(((count - 1) * esize) as nat)
    }
}

/// The first `count` elements of the vector with the element at the index in place of its own: `result[index*:esize] =
/// element`.
pub open spec fn inserted(vector: u128, index: nat, element: int, esize: nat, count: nat) -> int
    decreases count,
{
    if count == 0 {
        0
    } else {
        inserted(vector, index, element, esize, (count - 1) as nat) + (if count - 1 == index {
            element
        } else {
            element_of(vector, (count - 1) as nat, esize)
        }) * pow2(((count - 1) * esize) as nat)
    }
}

/// `Replicate{64}` of a word.
pub open spec fn replicated_32(value: u64) -> u64 {
    value | (value << 32u64)
}

/// `Replicate{64}` of a halfword.
pub open spec fn replicated_16(value: u64) -> u64 {
    replicated_32(value | (value << 16u64))
}

/// `Replicate{64}` of a byte.
pub open spec fn replicated_8(value: u64) -> u64 {
    replicated_16(value | (value << 8u64))
}

/// `Replicate{8}(imm8[bit])`.
pub open spec fn byte_of_bit(imm8: u64, bit: u64) -> u64 {
    if (imm8 >> bit) & 1 == 1 {
        0xFF
    } else {
        0
    }
}

/// `imm8a::imm8b::imm8c::imm8d::imm8e::imm8f::imm8g::imm8h`, each byte `Replicate{8}` of one bit of imm8, bit 7 the
/// highest byte.
pub open spec fn bytes_of_bits(imm8: u64) -> u64 {
    (byte_of_bit(imm8, 7) << 56u64) | (byte_of_bit(imm8, 6) << 48u64) | (byte_of_bit(imm8, 5) << 40u64) | (byte_of_bit(
        imm8,
        4,
    ) << 32u64) | (byte_of_bit(imm8, 3) << 24u64) | (byte_of_bit(imm8, 2) << 16u64) | (byte_of_bit(imm8, 1) << 8u64)
        | byte_of_bit(imm8, 0)
}

/// `Replicate{n}(imm8[6])`, of n bits.
pub open spec fn sixth_bit_replicated(imm8: u64, ones: u64) -> u64 {
    if (imm8 >> 6u64) & 1 == 1 {
        ones
    } else {
        0
    }
}

/// `imm8[7]::NOT(imm8[6])::Replicate{5}(imm8[6])::imm8[5:0]::Zeros{19}`.
pub open spec fn single_immediate(imm8: u64) -> u64 {
    (((imm8 >> 7u64) & 1) << 31u64) | ((((imm8 >> 6u64) & 1) ^ 1) << 30u64) | (sixth_bit_replicated(imm8, 0x1F) << 25u64)
        | ((imm8 & 0x3F) << 19u64)
}

/// `imm8[7]::NOT(imm8[6])::Replicate{8}(imm8[6])::imm8[5:0]::Zeros{48}`.
pub open spec fn double_immediate(imm8: u64) -> u64 {
    (((imm8 >> 7u64) & 1) << 63u64) | ((((imm8 >> 6u64) & 1) ^ 1) << 62u64) | (sixth_bit_replicated(imm8, 0xFF) << 54u64)
        | ((imm8 & 0x3F) << 48u64)
}

/// FMOV (vector, immediate)'s half precision `imm8[7]::NOT(imm8[6])::Replicate{2}(imm8[6])::imm8[5:0]::Zeros{6}`.
pub open spec fn half_immediate(imm8: u64) -> u64 {
    (((imm8 >> 7u64) & 1) << 15u64) | ((((imm8 >> 6u64) & 1) ^ 1) << 14u64) | (sixth_bit_replicated(imm8, 0b11) << 12u64)
        | ((imm8 & 0x3F) << 6u64)
}

/// AdvSIMDExpandImm(op, cmode, imm8), case by case of cmode[3:1].
pub open spec fn expanded(op: u64, cmode: u64, imm8: u64) -> u64 {
    let high = cmode >> 1u64;
    if high == 0 {
        replicated_32(imm8)
    } else if high == 1 {
        replicated_32(imm8 << 8u64)
    } else if high == 2 {
        replicated_32(imm8 << 16u64)
    } else if high == 3 {
        replicated_32(imm8 << 24u64)
    } else if high == 4 {
        replicated_16(imm8)
    } else if high == 5 {
        replicated_16(imm8 << 8u64)
    } else if high == 6 {
        if cmode & 1 == 0 {
            replicated_32((imm8 << 8u64) | 0xFF)
        } else {
            replicated_32((imm8 << 16u64) | 0xFFFF)
        }
    } else if cmode & 1 == 0 && op == 0 {
        replicated_8(imm8)
    } else if cmode & 1 == 0 {
        bytes_of_bits(imm8)
    } else if op == 0 {
        replicated_32(single_immediate(imm8))
    } else {
        double_immediate(imm8)
    }
}

/// The operation the encoding index's modified immediate class gives op and cmode: ORR and BIC for an odd cmode below
/// 1100, MVNI for op 1 and any other cmode below 1110, MOVI and FMOV for the rest.
pub open spec fn immediate_operation(op: u64, cmode: u64) -> ImmediateOperation {
    if cmode < 0b1100 && cmode & 1 == 1 {
        if op == 0 {
            ImmediateOperation::Or
        } else {
            ImmediateOperation::BitClear
        }
    } else if op == 1 && cmode < 0b1110 {
        ImmediateOperation::MoveNot
    } else {
        ImmediateOperation::Move
    }
}

/// imm8, `a::b::c::d::e::f::g::h`.
pub open spec fn immediate_bits(word: u32) -> u64 {
    (ABC.value(word) * 32 + DEFGH.value(word)) as u64
}

/// Vd after the modified immediate, `V{datasize}(rd) = result` with datasize `64 << UInt(Q)` and `imm =
/// Replicate{datasize}(imm64)`: imm, NOT(imm), `operand OR imm` or `operand AND NOT(imm)`; none (UNDEFINED) where o2 is
/// set other than for FMOV of a half precision immediate (op 0, cmode 1111), an encoding the index leaves unallocated,
/// or where cmode:op is 11111 and Q is clear.
pub open spec fn immediate_result(destination: u128, word: u32) -> Option<u128> {
    let (op, cmode, q) = (OP.value(word) as u64, CMODE.value(word) as u64, Q.value(word));
    let imm8 = immediate_bits(word);
    if (O2.value(word) == 1 && !(op == 0 && cmode == 0b1111)) || (O2.value(word) == 0 && op == 1 && cmode == 0b1111
        && q == 0) {
        None
    } else {
        let imm64 = if O2.value(word) == 1 {
            replicated_16(half_immediate(imm8))
        } else {
            expanded(op, cmode, imm8)
        };
        let mask: u128 = if q == 1 {
            u128::MAX
        } else {
            0xFFFF_FFFF_FFFF_FFFF
        };
        let imm = if q == 1 {
            (imm64 as u128) | ((imm64 as u128) << 64u128)
        } else {
            imm64 as u128
        };
        let operand = destination & mask;
        Some(
            match immediate_operation(op, cmode) {
                ImmediateOperation::Move => imm,
                ImmediateOperation::MoveNot => !imm & mask,
                ImmediateOperation::Or => operand | imm,
                ImmediateOperation::BitClear => operand & !imm,
            },
        )
    }
}

/// What the copy or modified immediate does with the word: the general-purpose register it writes and the SIMD and
/// floating-point register it writes whole, each where it writes one; none inside (UNDEFINED) where its decode ends so:
/// an imm5 whose low four bits are zero (for SMOV low three), a DUP of a doubleword to 64 bits, a UMOV or SMOV element
/// its datasize (`32 << UInt(Q)`) does not take, or the modified immediates `immediate_result` refuses; none for any
/// other Advanced SIMD operation.
/// DUP writes `V{datasize}(d)` with each element the element of `X{esize}(n)` or `V(n)[index*:esize]`; DUP to a scalar
/// writes `V{esize}(d)`; INS writes `V{128}(d)` with one element replaced; UMOV and SMOV write `X{datasize}(d)`, the
/// element zero or sign extended.
pub open spec fn copy_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<(Option<(u32, u64, RegisterThirtyOne)>, Option<(u32, u128)>)>,
> {
    let (d, n, imm5, q) = (RD.value(word), RN.value(word), IMM5.value(word) as u32, Q.value(word));
    let size = lowest_set_bit(imm5);
    let esize = element_bits(size);
    let index = (imm5 >> ((size + 1) as u32)) as nat;
    let vector = processor.vector_registers@[n as int];
    let general = register_read(
        processor.general_purpose_registers@,
        processor.stack_pointer,
        n,
        RegisterThirtyOne::ZeroRegister,
    );
    let no_size = imm5 & 0xF == 0;
    match operation {
        AdvancedSimdOperation::DuplicateGeneral | AdvancedSimdOperation::DuplicateElement => Some(
            if no_size || (imm5 & 0xF == 8 && q == 0) {
                None
            } else {
                let element = if operation is DuplicateGeneral {
                    uint(general as int, esize)
                } else {
                    element_of(vector, index, esize)
                };
                let datasize: nat = if q == 1 {
                    128
                } else {
                    64
                };
                Some((None, Some((d as u32, copies(element, esize, datasize / esize) as u128))))
            },
        ),
        AdvancedSimdOperation::DuplicateToScalar => Some(
            if no_size {
                None
            } else {
                Some((None, Some((d as u32, element_of(vector, index, esize) as u128))))
            },
        ),
        AdvancedSimdOperation::InsertGeneral | AdvancedSimdOperation::InsertElement => Some(
            if no_size {
                None
            } else {
                let element = if operation is InsertGeneral {
                    uint(general as int, esize)
                } else {
                    element_of(vector, ((IMM4.value(word) as u32) >> size) as nat, esize)
                };
                Some(
                    (
                        None,
                        Some(
                            (
                                d as u32,
                                inserted(processor.vector_registers@[d as int], index, element, esize, 128nat / esize) as u128,
                            ),
                        ),
                    ),
                )
            },
        ),
        AdvancedSimdOperation::MoveToGeneral { signed, .. } => {
            let datasize: nat = if q == 1 {
                64
            } else {
                32
            };
            let element = element_of(vector, index, esize);
            Some(
                if signed {
                    if imm5 & 7 == 0 || datasize <= esize {
                        None
                    } else {
                        Some(
                            (
                                Some((d as u32, uint(sint(element, esize), datasize) as u64, RegisterThirtyOne::ZeroRegister)),
                                None,
                            ),
                        )
                    }
                } else if no_size || (datasize == 64 && esize < 64) || (datasize == 32 && esize >= 64) {
                    None
                } else {
                    Some((Some((d as u32, element as u64, RegisterThirtyOne::ZeroRegister)), None))
                },
            )
        },
        AdvancedSimdOperation::ModifiedImmediate => Some(
            match immediate_result(processor.vector_registers@[d as int], word) {
                Some(value) => Some((None, Some((d as u32, value)))),
                None => None,
            },
        ),
        _ => None,
    }
}

/// `Replicate{64}` of a word, as `replicated_32` states.
fn to_replicated_32(value: u64) -> (replicated: u64)
    ensures
        replicated == replicated_32(value),
{
    value | (value << 32u64)
}

/// `Replicate{64}` of a halfword, as `replicated_16` states.
fn to_replicated_16(value: u64) -> (replicated: u64)
    ensures
        replicated == replicated_16(value),
{
    to_replicated_32(value | (value << 16u64))
}

/// `Replicate{64}` of a byte, as `replicated_8` states.
fn to_replicated_8(value: u64) -> (replicated: u64)
    ensures
        replicated == replicated_8(value),
{
    to_replicated_16(value | (value << 8u64))
}

/// `Replicate{8}(imm8[bit])`, as `byte_of_bit` states.
fn to_byte_of_bit(imm8: u64, bit: u64) -> (byte: u64)
    requires
        bit < 8,
    ensures
        byte == byte_of_bit(imm8, bit),
{
    if (imm8 >> bit) & 1 == 1 {
        0xFF
    } else {
        0
    }
}

/// Each byte of a doubleword `Replicate{8}` of one bit of imm8, as `bytes_of_bits` states.
fn to_bytes_of_bits(imm8: u64) -> (bytes: u64)
    ensures
        bytes == bytes_of_bits(imm8),
{
    (to_byte_of_bit(imm8, 7) << 56u64) | (to_byte_of_bit(imm8, 6) << 48u64) | (to_byte_of_bit(imm8, 5) << 40u64) | (
    to_byte_of_bit(imm8, 4) << 32u64) | (to_byte_of_bit(imm8, 3) << 24u64) | (to_byte_of_bit(imm8, 2) << 16u64) | (
    to_byte_of_bit(imm8, 1) << 8u64) | to_byte_of_bit(imm8, 0)
}

/// `Replicate{n}(imm8[6])`, as `sixth_bit_replicated` states.
fn to_sixth_bit_replicated(imm8: u64, ones: u64) -> (replicated: u64)
    ensures
        replicated == sixth_bit_replicated(imm8, ones),
{
    if (imm8 >> 6u64) & 1 == 1 {
        ones
    } else {
        0
    }
}

/// The single precision immediate of AdvSIMDExpandImm, as `single_immediate` states.
fn to_single_immediate(imm8: u64) -> (value: u64)
    ensures
        value == single_immediate(imm8),
{
    (((imm8 >> 7u64) & 1) << 31u64) | ((((imm8 >> 6u64) & 1) ^ 1) << 30u64) | (to_sixth_bit_replicated(imm8, 0x1F) << 25u64)
        | ((imm8 & 0x3F) << 19u64)
}

/// The double precision immediate of AdvSIMDExpandImm, as `double_immediate` states.
fn to_double_immediate(imm8: u64) -> (value: u64)
    ensures
        value == double_immediate(imm8),
{
    (((imm8 >> 7u64) & 1) << 63u64) | ((((imm8 >> 6u64) & 1) ^ 1) << 62u64) | (to_sixth_bit_replicated(imm8, 0xFF) << 54u64)
        | ((imm8 & 0x3F) << 48u64)
}

/// The half precision immediate of FMOV (vector, immediate), as `half_immediate` states.
fn to_half_immediate(imm8: u64) -> (value: u64)
    ensures
        value == half_immediate(imm8),
{
    (((imm8 >> 7u64) & 1) << 15u64) | ((((imm8 >> 6u64) & 1) ^ 1) << 14u64) | (to_sixth_bit_replicated(imm8, 0b11) << 12u64)
        | ((imm8 & 0x3F) << 6u64)
}

/// AdvSIMDExpandImm, as `expanded` states.
fn to_expanded(op: u64, cmode: u64, imm8: u64) -> (value: u64)
    ensures
        value == expanded(op, cmode, imm8),
{
    let high = cmode >> 1u64;
    if high == 0 {
        to_replicated_32(imm8)
    } else if high == 1 {
        to_replicated_32(imm8 << 8u64)
    } else if high == 2 {
        to_replicated_32(imm8 << 16u64)
    } else if high == 3 {
        to_replicated_32(imm8 << 24u64)
    } else if high == 4 {
        to_replicated_16(imm8)
    } else if high == 5 {
        to_replicated_16(imm8 << 8u64)
    } else if high == 6 {
        if cmode & 1 == 0 {
            // The planted bug shifts no ones in.
            if crate::planted::is(3027) {
                to_replicated_32(imm8 << 8u64)
            } else {
                to_replicated_32((imm8 << 8u64) | 0xFF)
            }
        } else {
            to_replicated_32((imm8 << 16u64) | 0xFFFF)
        }
    } else if cmode & 1 == 0 && op == 0 {
        to_replicated_8(imm8)
    } else if cmode & 1 == 0 {
        to_bytes_of_bits(imm8)
    } else if op == 0 {
        to_replicated_32(to_single_immediate(imm8))
    } else {
        to_double_immediate(imm8)
    }
}

/// The operation of op and cmode, as `immediate_operation` states.
fn to_immediate_operation(op: u64, cmode: u64) -> (operation: ImmediateOperation)
    ensures
        operation == immediate_operation(op, cmode),
{
    if cmode < 0b1100 && cmode & 1 == 1 {
        // The planted bug sets the bits BIC clears.
        if op == 0 || crate::planted::is(3028) {
            ImmediateOperation::Or
        } else {
            ImmediateOperation::BitClear
        }
    } else if op == 1 && cmode < 0b1110 {
        ImmediateOperation::MoveNot
    } else {
        ImmediateOperation::Move
    }
}

/// Vd after the modified immediate, as `immediate_result` states.
fn to_immediate_result(destination: u128, word: u32) -> (result: Option<u128>)
    ensures
        result == immediate_result(destination, word),
{
    proof {
        ABC.lemma_value_below(word, 3);
        DEFGH.lemma_value_below(word, 5);
        OP.lemma_value_below(word, 1);
        CMODE.lemma_value_below(word, 4);
        O2.lemma_value_below(word, 1);
        Q.lemma_value_below(word, 1);
        lemma2_to64();
    }
    let (op, cmode, o2, q) = (OP.read(word) as u64, CMODE.read(word) as u64, O2.read(word), Q.read(word));
    let imm8 = (ABC.read(word) * 32 + DEFGH.read(word)) as u64;
    if (o2 == 1 && !(op == 0 && cmode == 0b1111)) || (o2 == 0 && op == 1 && cmode == 0b1111 && q == 0) {
        return None;
    }
    let imm64 = if o2 == 1 {
        to_replicated_16(to_half_immediate(imm8))
    } else {
        to_expanded(op, cmode, imm8)
    };
    let mask: u128 = if q == 1 {
        u128::MAX
    } else {
        0xFFFF_FFFF_FFFF_FFFF
    };
    let imm = if q == 1 {
        (imm64 as u128) | ((imm64 as u128) << 64u128)
    } else {
        imm64 as u128
    };
    let operand = destination & mask;
    Some(
        match to_immediate_operation(op, cmode) {
            ImmediateOperation::Move => imm,
            ImmediateOperation::MoveNot => !imm & mask,
            ImmediateOperation::Or => operand | imm,
            ImmediateOperation::BitClear => operand & !imm,
        },
    )
}

/// imm5's element size, esize and index, as `lowest_set_bit`, `element_bits` and imm5[4:size+1] give them, where its
/// low four bits are not all zero; the index's element lies inside a vector register.
fn to_imm5_element(imm5: u32) -> (decoded: (u32, u32, u32))
    requires
        imm5 < 32,
        imm5 & 0xF != 0,
    ensures
        decoded.0 == lowest_set_bit(imm5),
        decoded.1 as nat == element_bits(decoded.0),
        decoded.2 == imm5 >> ((decoded.0 + 1) as u32),
        is_element_size(decoded.1 as nat),
        (decoded.2 + 1) * decoded.1 <= 128,
        decoded.0 <= 3,
{
    proof {
        assert(imm5 < 32 ==> (imm5 >> 1u32) < 16 && (imm5 >> 2u32) < 8 && (imm5 >> 3u32) < 4 && (imm5 >> 4u32) < 2)
            by (bit_vector);
        assert(imm5 & 0xF != 0 && imm5 & 1 == 0 && imm5 & 2 == 0 && imm5 & 4 == 0 ==> imm5 & 8 != 0) by (bit_vector);
    }
    if imm5 & 1 != 0 {
        (0, 8, imm5 >> 1u32)
    } else if imm5 & 2 != 0 {
        (1, 16, imm5 >> 2u32)
    } else if imm5 & 4 != 0 {
        (2, 32, imm5 >> 3u32)
    } else {
        (3, 64, imm5 >> 4u32)
    }
}

/// INS (element)'s source element, `imm4[3:size]`, lies inside a vector register.
proof fn lemma_source_index(imm4: u32, size: u32)
    requires
        imm4 < 16,
        size <= 3,
    ensures
        ((imm4 >> size) + 1) * element_bits(size) <= 128,
{
    assert(imm4 < 16 ==> (imm4 >> 0u32) < 16 && (imm4 >> 1u32) < 8 && (imm4 >> 2u32) < 4 && (imm4 >> 3u32) < 2)
        by (bit_vector);
    let source = imm4 >> size;
    if size == 0 {
        assert(source == imm4 >> 0u32 && element_bits(size) == 8);
        assert((source + 1) * 8 <= 128);
    } else if size == 1 {
        assert(source == imm4 >> 1u32 && element_bits(size) == 16);
        assert((source + 1) * 16 <= 128);
    } else if size == 2 {
        assert(source == imm4 >> 2u32 && element_bits(size) == 32);
        assert((source + 1) * 32 <= 128);
    } else {
        assert(source == imm4 >> 3u32 && element_bits(size) == 64);
        assert((source + 1) * 64 <= 128);
    }
}

/// A datasize holds a whole number of elements: `datasize DIV esize` of them fill it.
proof fn lemma_element_count(datasize: u32, esize: u32)
    requires
        datasize == 64 || datasize == 128,
        is_element_size(esize as nat),
    ensures
        (datasize / esize) * esize == datasize,
{
    if esize == 8 {
        assert(64u32 / 8 == 8 && 128u32 / 8 == 16);
    } else if esize == 16 {
        assert(64u32 / 16 == 4 && 128u32 / 16 == 8);
    } else if esize == 32 {
        assert(64u32 / 32 == 2 && 128u32 / 32 == 4);
    } else {
        assert(64u32 / 64 == 1 && 128u32 / 64 == 2);
    }
}

/// `count` copies of the element, as `copies` states.
fn to_copies(element: u128, esize: u32, count: u32) -> (result: u128)
    requires
        is_element_size(esize as nat),
        count * esize <= 128,
        element < pow2(esize as nat),
    ensures
        result as int == copies(element as int, esize as nat, count as nat),
{
    let mut result: u128 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
        lemma2_to64();
    }
    while index < count
        invariant
            is_element_size(esize as nat),
            count * esize <= 128,
            element < pow2(esize as nat),
            index <= count,
            result as int == copies(element as int, esize as nat, index as nat),
            result < pow2((index * esize) as nat),
        decreases count - index,
    {
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, count as int, esize as int);
            assert(index * esize <= 128) by (nonlinear_arith)
                requires
                    (index + 1) * esize <= 128,
                    esize >= 0,
            ;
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
                    low > 0,
            ;
            assert(element as int * low <= u128::MAX) by (nonlinear_arith)
                requires
                    result as int + element as int * low < low * step,
                    low * step <= pow2(128),
                    pow2(128) == u128::MAX + 1,
                    0 <= result,
            ;
            lemma_u128_shl_is_mul(element, shift);
        }
        result += element << shift;
        index += 1;
    }
    result
}

/// The vector's elements with the element at the position in place of its own, as `inserted` states.
fn to_inserted(vector: u128, position: u32, element: u128, esize: u32) -> (result: u128)
    requires
        is_element_size(esize as nat),
        (position + 1) * esize <= 128,
        element < pow2(esize as nat),
    ensures
        result as int == inserted(vector, position as nat, element as int, esize as nat, (128u32 / esize) as nat),
{
    let count = 128 / esize;
    let mut result: u128 = 0;
    let mut index: u32 = 0;
    proof {
        lemma_powers();
        lemma2_to64();
        lemma_element_count(128, esize);
    }
    while index < count
        invariant
            is_element_size(esize as nat),
            count == 128u32 / esize,
            count * esize <= 128,
            element < pow2(esize as nat),
            index <= count,
            result as int == inserted(vector, position as nat, element as int, esize as nat, index as nat),
            result < pow2((index * esize) as nat),
        decreases count - index,
    {
        proof {
            vstd::arithmetic::mul::lemma_mul_inequality(index as int + 1, count as int, esize as int);
            assert(index * esize <= 128) by (nonlinear_arith)
                requires
                    (index + 1) * esize <= 128,
                    esize >= 0,
            ;
        }
        let value = if index == position {
            element
        } else {
            to_element(vector, index, esize)
        };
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
            assert(result as int + value as int * low < low * step) by (nonlinear_arith)
                requires
                    result < low,
                    value < step,
                    low > 0,
            ;
            assert(value as int * low <= u128::MAX) by (nonlinear_arith)
                requires
                    result as int + value as int * low < low * step,
                    low * step <= pow2(128),
                    pow2(128) == u128::MAX + 1,
                    0 <= result,
            ;
            lemma_u128_shl_is_mul(value, shift);
        }
        result += value << shift;
        index += 1;
    }
    result
}

/// What the copy or modified immediate does with the word, as `copy_effect` states; a register it writes is one of
/// the 32.
fn to_copy_effect<LevelSpecific>(processor: &Processor<LevelSpecific>, word: u32, operation: AdvancedSimdOperation) -> (effect:
    Option<Option<(Option<(u32, u64, RegisterThirtyOne)>, Option<(u32, u128)>)>>)
    ensures
        effect == copy_effect(*processor, word, operation),
        match effect {
            Some(Some((_, Some((number, _))))) => number < 32,
            _ => true,
        },
{
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        IMM5.lemma_value_below(word, 5);
        IMM4.lemma_value_below(word, 4);
        Q.lemma_value_below(word, 1);
        lemma2_to64();
        lemma_powers();
    }
    let (d, n, imm5, q) = (RD.read(word), RN.read(word), IMM5.read(word), Q.read(word));
    let no_size = imm5 & 0xF == 0;
    match operation {
        AdvancedSimdOperation::ModifiedImmediate => {
            let Some(value) = to_immediate_result(processor.vector_registers[d as usize], word) else {
                return Some(None);
            };
            Some(Some((None, Some((d, value)))))
        },
        AdvancedSimdOperation::DuplicateGeneral | AdvancedSimdOperation::DuplicateElement => {
            if no_size || (imm5 & 0xF == 8 && q == 0) {
                return Some(None);
            }
            let (_, esize, index) = to_imm5_element(imm5);
            let element = if matches!(operation, AdvancedSimdOperation::DuplicateGeneral) {
                to_masked(read_register(processor, n, RegisterThirtyOne::ZeroRegister) as u128, esize)
            } else {
                // The planted bug duplicates the element below the one named.
                let index = if crate::planted::is(3024) && index > 0 {
                    index - 1
                } else {
                    index
                };
                to_element(processor.vector_registers[n as usize], index, esize)
            };
            let datasize: u32 = if q == 1 {
                128
            } else {
                64
            };
            proof {
                lemma_element_count(datasize, esize);
            }
            Some(Some((None, Some((d, to_copies(element, esize, datasize / esize))))))
        },
        AdvancedSimdOperation::DuplicateToScalar => {
            if no_size {
                return Some(None);
            }
            let (_, esize, index) = to_imm5_element(imm5);
            Some(Some((None, Some((d, to_element(processor.vector_registers[n as usize], index, esize))))))
        },
        AdvancedSimdOperation::InsertGeneral | AdvancedSimdOperation::InsertElement => {
            if no_size {
                return Some(None);
            }
            let (size, esize, index) = to_imm5_element(imm5);
            let element = if matches!(operation, AdvancedSimdOperation::InsertGeneral) {
                to_masked(read_register(processor, n, RegisterThirtyOne::ZeroRegister) as u128, esize)
            } else {
                let imm4 = IMM4.read(word);
                proof {
                    lemma_source_index(imm4, size);
                }
                // The planted bug takes the source index from imm4's low bits.
                let source = if crate::planted::is(3026) {
                    imm4 % (128 / esize)
                } else {
                    imm4 >> size
                };
                to_element(processor.vector_registers[n as usize], source, esize)
            };
            Some(Some((None, Some((d, to_inserted(processor.vector_registers[d as usize], index, element, esize))))))
        },
        AdvancedSimdOperation::MoveToGeneral { signed, .. } => {
            let datasize: u32 = if q == 1 {
                64
            } else {
                32
            };
            if signed {
                if imm5 & 7 == 0 {
                    return Some(None);
                }
                proof {
                    assert(imm5 & 7 != 0 ==> imm5 & 0xF != 0) by (bit_vector);
                }
                let (_, esize, index) = to_imm5_element(imm5);
                if datasize <= esize {
                    return Some(None);
                }
                let element = to_element(processor.vector_registers[n as usize], index, esize);
                // The planted bug extends the element with zeros.
                let value = if crate::planted::is(3025) {
                    element as u64
                } else {
                    to_truncated(to_integer(element, esize, Signedness::Signed), datasize) as u64
                };
                Some(Some((Some((d, value, RegisterThirtyOne::ZeroRegister)), None)))
            } else {
                if no_size {
                    return Some(None);
                }
                let (_, esize, index) = to_imm5_element(imm5);
                if (datasize == 64 && esize < 64) || (datasize == 32 && esize >= 64) {
                    return Some(None);
                }
                let element = to_element(processor.vector_registers[n as usize], index, esize);
                Some(Some((Some((d, element as u64, RegisterThirtyOne::ZeroRegister)), None)))
            }
        },
        _ => None,
    }
}

/// Applies the copy or modified immediate to the registers the word names, as `copy_effect` states, and gives whether
/// its decode goes on; none, changing nothing, for any other Advanced SIMD operation, and false, changing nothing, where
/// its decode ends as UNDEFINED.
pub fn simulate_stated_copy<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<bool>)
    ensures
        match copy_effect(*old(processor), word, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(false) && *final(processor) == *old(processor),
            Some(Some((write, vector))) => {
                &&& outcome == Some(true)
                &&& final(processor).vector_registers@ == match vector {
                    Some((number, value)) => old(processor).vector_registers@.update(number as int, value),
                    None => old(processor).vector_registers@,
                }
                &&& final(processor).general_purpose_registers@ == match write {
                    Some((number, value, _)) => register_file_written(old(processor).general_purpose_registers@, number as nat, value),
                    None => old(processor).general_purpose_registers@,
                }
                &&& final(processor).stack_pointer == match write {
                    Some((number, value, thirty_one)) => stack_pointer_written(old(processor).stack_pointer, number as nat, value, thirty_one),
                    None => old(processor).stack_pointer,
                }
                &&& *final(processor) == (Processor {
                    general_purpose_registers: final(processor).general_purpose_registers,
                    stack_pointer: final(processor).stack_pointer,
                    vector_registers: final(processor).vector_registers,
                    ..*old(processor)
                })
            },
        },
{
    let effect = to_copy_effect(processor, word, operation)?;
    let Some((write, vector)) = effect else {
        return Some(false);
    };
    if let Some((number, value)) = vector {
        processor.vector_registers[number as usize] = value;
    }
    if let Some((number, value, thirty_one)) = write {
        write_register(processor, number, value, thirty_one);
    }
    Some(true)
}

} // verus!
