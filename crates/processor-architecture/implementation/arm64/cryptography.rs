//! The cryptography instructions of Advanced SIMD registers: AES, SHA-1, SHA-256, SHA-512 and SHA-3, each a
//! transcription of Arm's pseudocode on its page (linked at each operation).

use core::convert::Infallible;

use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
use crate::encoding::{Field, RD, RM, RN};
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
use crate::{Exception, Instruction, Processor};

vstd::prelude::verus! {

/// The bytes of an AES state, four columns of four.
const AES_STATE_BYTES: u32 = 16;
const AES_COLUMN_BYTES: u32 = 4;
/// The polynomial x^8 + x^4 + x^3 + x + 1 of AES's field, without its x^8.
pub const AES_REDUCTION: u8 = 0x1B;
/// The constant the S-box adds after its affine map.
pub const AES_AFFINE_CONSTANT: u8 = 0x63;
/// The constant the inverse affine map adds.
pub const AES_INVERSE_AFFINE_CONSTANT: u8 = 0x05;

/// What one cryptography instruction computes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CryptographyOperation {
    /// [AESE](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/AESE--AES-single-round-encryption-)
    AesEncrypt,
    /// [AESD](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/AESD--AES-single-round-decryption-)
    AesDecrypt,
    /// [AESMC](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/AESMC--AES-mix-columns-)
    AesMixColumns,
    /// [AESIMC](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/AESIMC--AES-inverse-mix-columns-)
    AesInverseMixColumns,
    /// [SHA1C](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA1C--SHA1-hash-update--choose--),
    /// SHA1P and SHA1M: four rounds with the choose, parity or majority function.
    Sha1Hash(Sha1Function),
    /// [SHA1H](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA1H--SHA1-fixed-rotate-)
    Sha1FixedRotate,
    /// [SHA1SU0](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA1SU0--SHA1-schedule-update-0-)
    Sha1ScheduleUpdate0,
    /// [SHA1SU1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA1SU1--SHA1-schedule-update-1-)
    Sha1ScheduleUpdate1,
    /// [SHA256H](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA256H--SHA256-hash-update--part-1--)
    /// and SHA256H2, which keeps the other half of the state.
    Sha256Hash { first_part: bool },
    /// [SHA256SU0](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA256SU0--SHA256-schedule-update-0-)
    Sha256ScheduleUpdate0,
    /// [SHA256SU1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA256SU1--SHA256-schedule-update-1-)
    Sha256ScheduleUpdate1,
    /// [SHA512H](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512H--SHA512-hash-update-part-1-)
    Sha512Hash,
    /// [SHA512H2](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512H2--SHA512-hash-update-part-2-)
    Sha512Hash2,
    /// [SHA512SU0](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512SU0--SHA512-schedule-update-0-)
    Sha512ScheduleUpdate0,
    /// [SHA512SU1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512SU1--SHA512-schedule-update-1-)
    Sha512ScheduleUpdate1,
    /// [RAX1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/RAX1--Rotate-and-exclusive-OR-)
    RotateAndExclusiveOr,
    /// [EOR3](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/EOR3--Three-way-exclusive-OR-)
    ThreeWayExclusiveOr,
    /// [BCAX](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/BCAX--Bit-clear-and-exclusive-OR-)
    BitClearAndExclusiveOr,
    /// [XAR](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/XAR--Exclusive-OR-and-rotate-)
    ExclusiveOrAndRotate,
}

/// The function of three words each SHA-1 hash round applies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sha1Function {
    Choose,
    Parity,
    Majority,
}

} // verus!

/// The operation of each modeled cryptography instruction, none for every other instruction.
macro_rules! cryptography_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::AeseVectorRr => Some(CryptographyOperation::AesEncrypt),
            Instruction::AesdVectorRr => Some(CryptographyOperation::AesDecrypt),
            Instruction::AesmcVectorRr => Some(CryptographyOperation::AesMixColumns),
            Instruction::AesimcVectorRr => Some(CryptographyOperation::AesInverseMixColumns),
            Instruction::Sha1c => Some(CryptographyOperation::Sha1Hash(Sha1Function::Choose)),
            Instruction::Sha1p => Some(CryptographyOperation::Sha1Hash(Sha1Function::Parity)),
            Instruction::Sha1m => Some(CryptographyOperation::Sha1Hash(Sha1Function::Majority)),
            Instruction::Sha1h => Some(CryptographyOperation::Sha1FixedRotate),
            Instruction::Sha1su0 => Some(CryptographyOperation::Sha1ScheduleUpdate0),
            Instruction::Sha1su1 => Some(CryptographyOperation::Sha1ScheduleUpdate1),
            Instruction::Sha256h => Some(CryptographyOperation::Sha256Hash { first_part: true }),
            Instruction::Sha256h2 => Some(CryptographyOperation::Sha256Hash { first_part: false }),
            Instruction::Sha256su0 => Some(CryptographyOperation::Sha256ScheduleUpdate0),
            Instruction::Sha256su1 => Some(CryptographyOperation::Sha256ScheduleUpdate1),
            Instruction::Sha512h => Some(CryptographyOperation::Sha512Hash),
            Instruction::Sha512h2 => Some(CryptographyOperation::Sha512Hash2),
            Instruction::Sha512su0 => Some(CryptographyOperation::Sha512ScheduleUpdate0),
            Instruction::Sha512su1 => Some(CryptographyOperation::Sha512ScheduleUpdate1),
            Instruction::Rax1Vector => Some(CryptographyOperation::RotateAndExclusiveOr),
            Instruction::Eor3Vector => Some(CryptographyOperation::ThreeWayExclusiveOr),
            Instruction::BcaxVector => Some(CryptographyOperation::BitClearAndExclusiveOr),
            Instruction::XarVector => Some(CryptographyOperation::ExclusiveOrAndRotate),
            _ => None,
        }
    };
}

verus! {

/// Cryptographic three-register SHA, by opcode<14:12>: SHA1C, SHA1P, SHA1M, SHA1SU0, SHA256H, SHA256H2, SHA256SU1.
pub open spec fn three_register_sha(opcode: Option<nat>) -> Option<CryptographyOperation> {
    if opcode == Some(0nat) {
        Some(CryptographyOperation::Sha1Hash(Sha1Function::Choose))
    } else if opcode == Some(1nat) {
        Some(CryptographyOperation::Sha1Hash(Sha1Function::Parity))
    } else if opcode == Some(2nat) {
        Some(CryptographyOperation::Sha1Hash(Sha1Function::Majority))
    } else if opcode == Some(3nat) {
        Some(CryptographyOperation::Sha1ScheduleUpdate0)
    } else if opcode == Some(4nat) {
        Some(CryptographyOperation::Sha256Hash { first_part: true })
    } else if opcode == Some(5nat) {
        Some(CryptographyOperation::Sha256Hash { first_part: false })
    } else if opcode == Some(6nat) {
        Some(CryptographyOperation::Sha256ScheduleUpdate1)
    } else {
        None
    }
}

/// The operation Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s cryptographic
/// classes; none for an encoding of no operation this module models.
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_cryptography(fixed: FixedBits) -> Option<CryptographyOperation> {
    // Cryptographic AES: 01001110<31:24>, size 00<23:22>, 10100<21:17>, opcode<16:12>, 10<11:10>: AESE (00100), AESD
    // (00101), AESMC (00110), AESIMC (00111).
    if fixed.holds(31, 24, 0b0100_1110) && fixed.holds(23, 17, 0b001_0100) && fixed.holds(11, 10, 0b10) {
        if fixed.holds(16, 12, 0b00100) {
            Some(CryptographyOperation::AesEncrypt)
        } else if fixed.holds(16, 12, 0b00101) {
            Some(CryptographyOperation::AesDecrypt)
        } else if fixed.holds(16, 12, 0b00110) {
            Some(CryptographyOperation::AesMixColumns)
        } else if fixed.holds(16, 12, 0b00111) {
            Some(CryptographyOperation::AesInverseMixColumns)
        } else {
            None
        }
    // Cryptographic three-register SHA: 01011110<31:24>, size 00<23:22>, 0<21>, 0<15>, opcode<14:12>, 00<11:10>.
    } else if fixed.holds(31, 24, 0b0101_1110) && fixed.holds(23, 21, 0) && fixed.holds(15, 15, 0) && fixed.holds(11, 10, 0) {
        three_register_sha(fixed.field(14, 12))
    // Cryptographic two-register SHA: 01011110<31:24>, size 00<23:22>, 10100<21:17>, opcode<16:12>, 10<11:10>: SHA1H
    // (00000), SHA1SU1 (00001), SHA256SU0 (00010).
    } else if fixed.holds(31, 24, 0b0101_1110) && fixed.holds(23, 17, 0b001_0100) && fixed.holds(11, 10, 0b10) {
        if fixed.holds(16, 12, 0b00000) {
            Some(CryptographyOperation::Sha1FixedRotate)
        } else if fixed.holds(16, 12, 0b00001) {
            Some(CryptographyOperation::Sha1ScheduleUpdate1)
        } else if fixed.holds(16, 12, 0b00010) {
            Some(CryptographyOperation::Sha256ScheduleUpdate0)
        } else {
            None
        }
    // Cryptographic three-register SHA512: 11001110011<31:21>, 1<15>, O 0<14>, 00<13:12>, opcode<11:10>: SHA512H (00),
    // SHA512H2 (01), SHA512SU1 (10), RAX1 (11).
    } else if fixed.holds(31, 21, 0b1100_1110_011) && fixed.holds(15, 12, 0b1000) {
        if fixed.holds(11, 10, 0b00) {
            Some(CryptographyOperation::Sha512Hash)
        } else if fixed.holds(11, 10, 0b01) {
            Some(CryptographyOperation::Sha512Hash2)
        } else if fixed.holds(11, 10, 0b10) {
            Some(CryptographyOperation::Sha512ScheduleUpdate1)
        } else if fixed.holds(11, 10, 0b11) {
            Some(CryptographyOperation::RotateAndExclusiveOr)
        } else {
            None
        }
    // Cryptographic two-register SHA512: 11001110110000001000<31:12>, opcode<11:10>: SHA512SU0 (00).
    } else if fixed.holds(31, 12, 0b1100_1110_1100_0000_1000) && fixed.holds(11, 10, 0b00) {
        Some(CryptographyOperation::Sha512ScheduleUpdate0)
    // Cryptographic four-register: 110011100<31:23>, Op0<22:21>, 0<15>: EOR3 (00), BCAX (01).
    } else if fixed.holds(31, 23, 0b1100_1110_0) && fixed.holds(15, 15, 0) {
        if fixed.holds(22, 21, 0b00) {
            Some(CryptographyOperation::ThreeWayExclusiveOr)
        } else if fixed.holds(22, 21, 0b01) {
            Some(CryptographyOperation::BitClearAndExclusiveOr)
        } else {
            None
        }
    // Cryptographic three-register, imm6: 11001110100<31:21>: XAR.
    } else if fixed.holds(31, 21, 0b1100_1110_100) {
        Some(CryptographyOperation::ExclusiveOrAndRotate)
    } else {
        None
    }
}

/// Whether the table gives the instruction the operation Arm's decode gives its fixed bits.
spec fn is_cryptography_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| cryptography_table!(instruction) == decoded_cryptography(fixed)
}

/// The table gives every instruction the operation Arm's decode gives its fixed bits: Verus's interpreter evaluates both
/// for every listed variant with its fixed bits.
proof fn lemma_cryptography_table(instruction: Instruction<Infallible>)
    ensures
        cryptography_table!(instruction) == decoded_cryptography(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_cryptography_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_cryptography_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_cryptography_decoded())) by (compute_only);
    }
    assert(is_cryptography_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_cryptography(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_cryptography_decoded(), instruction);
    }
}

/// The operation of each modeled cryptography instruction, none for every other instruction.
pub const fn to_cryptography_operation(instruction: Instruction<Infallible>) -> (operation: Option<CryptographyOperation>)
    ensures
        operation == decoded_cryptography(fixed_bits(instruction)),
{
    proof {
        lemma_cryptography_table(instruction);
    }
    cryptography_table!(instruction)
}

/// The third source of EOR3 and BCAX.
pub const RA: Field = Field { lowest_bit: 10, width: 5 };
/// The rotation of XAR.
pub const ROTATION: Field = Field { lowest_bit: 10, width: 6 };

/// The low doubleword of a vector register.
pub open spec fn low_doubleword(vector: u128) -> u64 {
    vector as u64
}

/// The high doubleword of a vector register.
pub open spec fn high_doubleword(vector: u128) -> u64 {
    (vector >> 64u128) as u64
}

/// The vector register of the two doublewords.
pub open spec fn joined_doublewords(low: u64, high: u64) -> u128 {
    (low as u128) | ((high as u128) << 64u128)
}

/// `ROL(value, 1)` of a doubleword.
pub open spec fn rotated_left_once(value: u64) -> u64 {
    (value << 1u64) | (value >> 63u64)
}

/// `ROR(value, rotation)` of a doubleword, the rotation below 64.
pub open spec fn rotated_right(value: u64, rotation: u64) -> u64 {
    if rotation == 0 {
        value
    } else {
        (value >> rotation) | (value << (64 - rotation) as u64)
    }
}

/// Byte `index` of an AES state, the lowest first: row `index % 4` of column `index / 4`, as a load of the block
/// places it.
pub open spec fn aes_byte(state: u128, index: int) -> u8 {
    (state >> (8 * index) as u128) as u8
}

/// `xtime` of [FIPS 197](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197-upd1.pdf), 4.2.1: the element times x,
/// reduced by AES's polynomial where x^8 appears.
pub open spec fn aes_times_x(byte: u8) -> u8 {
    if byte & 0x80u8 == 0 {
        byte << 1u8
    } else {
        (byte << 1u8) ^ AES_REDUCTION
    }
}

/// The element times x to the power: `xtime` that many times.
pub open spec fn aes_times_x_power(byte: u8, power: nat) -> u8
    decreases power,
{
    if power == 0 {
        byte
    } else {
        aes_times_x(aes_times_x_power(byte, (power - 1) as nat))
    }
}

/// The product of the first element by the lowest `bits` bits of the second in AES's field (FIPS 197, 4.2): the
/// exclusive OR of the first times x^i for each bit i of the second that is set.
pub open spec fn aes_product(first: u8, second: u8, bits: nat) -> u8
    decreases bits,
{
    if bits == 0 {
        0
    } else {
        let below = aes_product(first, second, (bits - 1) as nat);
        if (second >> (bits - 1) as u8) & 1u8 == 1u8 {
            below ^ aes_times_x_power(first, (bits - 1) as nat)
        } else {
            below
        }
    }
}

/// The product of two elements of AES's field.
pub open spec fn aes_multiply(first: u8, second: u8) -> u8 {
    aes_product(first, second, 8)
}

/// The element to the power in AES's field.
pub open spec fn aes_power(byte: u8, power: nat) -> u8
    decreases power,
{
    if power == 0 {
        1
    } else {
        aes_multiply(aes_power(byte, (power - 1) as nat), byte)
    }
}

/// The multiplicative inverse in AES's field, with 0 taken to 0 (FIPS 197, 5.1.1): the element to the 254th power,
/// since every nonzero element to the 255th is 1.
pub open spec fn aes_inverse(byte: u8) -> u8 {
    aes_power(byte, 254)
}

/// The byte rotated left, the rotation from 1 to 7.
pub open spec fn rotated_byte(byte: u8, rotation: u8) -> u8 {
    (byte << rotation) | (byte >> (8 - rotation) as u8)
}

/// The affine map of the S-box (FIPS 197, 5.1.1): each bit with the four above it, cyclically, and the constant.
pub open spec fn aes_affine(byte: u8) -> u8 {
    byte ^ rotated_byte(byte, 1) ^ rotated_byte(byte, 2) ^ rotated_byte(byte, 3) ^ rotated_byte(byte, 4)
        ^ AES_AFFINE_CONSTANT
}

/// The inverse of the affine map (FIPS 197, 5.3.2): bits i + 2, i + 5 and i + 7 of the byte, cyclically, and 0x05.
pub open spec fn aes_inverse_affine(byte: u8) -> u8 {
    rotated_byte(byte, 1) ^ rotated_byte(byte, 3) ^ rotated_byte(byte, 6) ^ AES_INVERSE_AFFINE_CONSTANT
}

/// The S-box of [AESSubBytes](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-crypto#impl-shared.AESSubBytes.1),
/// or of AESInvSubBytes, as FIPS 197 defines it.
pub open spec fn aes_substituted(byte: u8, inverse: bool) -> u8 {
    if inverse {
        aes_inverse(aes_inverse_affine(byte))
    } else {
        aes_affine(aes_inverse(byte))
    }
}

/// The byte [AESShiftRows](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-crypto#impl-shared.AESShiftRows.1)
/// moves to `index`: row r of column c comes from column (c + r) mod 4, or (c - r) mod 4 for AESInvShiftRows.
pub open spec fn aes_shifted_index(index: int, inverse: bool) -> int {
    let (row, column) = (index % 4, index / 4);
    row + 4 * if inverse {
        (column + 4 - row) % 4
    } else {
        (column + row) % 4
    }
}

/// The coefficient [AESMixColumns](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-crypto#impl-shared.AESMixColumns.1)
/// gives a column's byte `place` rows below the one it makes: {02, 03, 01, 01}, or {0E, 0B, 0D, 09} for
/// AESInvMixColumns (FIPS 197, 5.1.3 and 5.3.3).
pub open spec fn aes_coefficient(place: int, inverse: bool) -> u8 {
    if inverse {
        if place == 0 {
            0x0Eu8
        } else if place == 1 {
            0x0Bu8
        } else if place == 2 {
            0x0Du8
        } else {
            0x09u8
        }
    } else if place == 0 {
        0x02u8
    } else if place == 1 {
        0x03u8
    } else {
        0x01u8
    }
}

/// Byte `index` of AESMixColumns (or AESInvMixColumns) of the state: for row r of column c, the exclusive OR over the
/// column's rows p of the coefficient at (p - r) mod 4 times byte p.
pub open spec fn aes_mixed(state: u128, index: int, inverse: bool) -> u8 {
    let (row, column) = (index % 4, index / 4);
    aes_multiply(aes_coefficient((4 - row) % 4, inverse), aes_byte(state, 4 * column))
        ^ aes_multiply(aes_coefficient((5 - row) % 4, inverse), aes_byte(state, 1 + 4 * column))
        ^ aes_multiply(aes_coefficient((6 - row) % 4, inverse), aes_byte(state, 2 + 4 * column))
        ^ aes_multiply(aes_coefficient((7 - row) % 4, inverse), aes_byte(state, 3 + 4 * column))
}

/// Byte `index` of what the AES operation makes of its input: AESE AESSubBytes(AESShiftRows(input)), AESD
/// AESInvSubBytes(AESInvShiftRows(input)), AESMC AESMixColumns(input) and AESIMC AESInvMixColumns(input).
pub open spec fn aes_output_byte(operation: CryptographyOperation, input: u128, index: int) -> u8 {
    match operation {
        CryptographyOperation::AesEncrypt => aes_substituted(aes_byte(input, aes_shifted_index(index, false)), false),
        CryptographyOperation::AesDecrypt => aes_substituted(aes_byte(input, aes_shifted_index(index, true)), true),
        CryptographyOperation::AesMixColumns => aes_mixed(input, index, false),
        _ => aes_mixed(input, index, true),
    }
}

/// The lowest `count` bytes of what the AES operation makes of its input, the rest zero.
pub open spec fn aes_output(operation: CryptographyOperation, input: u128, count: nat) -> u128
    decreases count,
{
    if count == 0 {
        0
    } else {
        aes_output(operation, input, (count - 1) as nat)
            | ((aes_output_byte(operation, input, count - 1) as u128) << (8 * (count - 1)) as u128)
    }
}

/// Word `index` of a vector register, `Elem[vector, index, 32]`.
pub open spec fn vector_word(vector: u128, index: int) -> u32 {
    (vector >> (32 * index) as u128) as u32
}

/// The vector register with word `index` replaced by the value.
pub open spec fn with_vector_word(vector: u128, index: int, value: u32) -> u128 {
    (vector & !(0xFFFF_FFFFu128 << (32 * index) as u128)) | ((value as u128) << (32 * index) as u128)
}

/// The vector register of the four words, the first lowest.
pub open spec fn joined_words(first: u32, second: u32, third: u32, fourth: u32) -> u128 {
    (first as u128) | ((second as u128) << 32u128) | ((third as u128) << 64u128) | ((fourth as u128) << 96u128)
}

/// `ROL(value, rotation)` of a word, the rotation from 1 to 31.
pub open spec fn word_rotated_left(value: u32, rotation: u32) -> u32 {
    (value << rotation) | (value >> (32 - rotation) as u32)
}

/// `ROR(value, rotation)` of a word, the rotation from 1 to 31.
pub open spec fn word_rotated_right(value: u32, rotation: u32) -> u32 {
    (value >> rotation) | (value << (32 - rotation) as u32)
}

/// [SHAchoose](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-crypto#impl-shared.SHAchoose.3),
/// SHAparity and SHAmajority.
pub open spec fn sha1_function(function: Sha1Function, x: u32, y: u32, z: u32) -> u32 {
    match function {
        Sha1Function::Choose => ((y ^ z) & x) ^ z,
        Sha1Function::Parity => x ^ y ^ z,
        Sha1Function::Majority => (x & y) | ((x | y) & z),
    }
}

/// Round `round` of SHA1C, SHA1P or SHA1M: X (128 bits) and Y (32) after `t = f(X<63:32>, X<95:64>, X<127:96>)`,
/// `Y = Y + ROL(X<31:0>, 5) + t + Elem[W, round, 32]`, `X<63:32> = ROL(X<63:32>, 30)` and
/// `<Y, X> = ROL(Y : X, 32)`.
pub open spec fn sha1_round(x: u128, y: u32, w: u128, function: Sha1Function, round: int) -> (u128, u32) {
    let t = sha1_function(function, vector_word(x, 1), vector_word(x, 2), vector_word(x, 3));
    let sum = y.wrapping_add(word_rotated_left(vector_word(x, 0), 5)).wrapping_add(t).wrapping_add(vector_word(w, round));
    let rotated = with_vector_word(x, 1, word_rotated_left(vector_word(x, 1), 30));
    ((rotated << 32u128) | (sum as u128), vector_word(rotated, 3))
}

/// X and Y after the first `count` rounds of SHA1C, SHA1P or SHA1M.
pub open spec fn sha1_rounds(x: u128, y: u32, w: u128, function: Sha1Function, count: nat) -> (u128, u32)
    decreases count,
{
    if count == 0 {
        (x, y)
    } else {
        let (x, y) = sha1_rounds(x, y, w, function, (count - 1) as nat);
        sha1_round(x, y, w, function, count - 1)
    }
}

/// [SHA1SU1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA1SU1--SHA1-schedule-update-1-):
/// `T = X EOR LSR(Y, 32)`, each word of T rotated left by 1, the top one also with `ROL(T<31:0>, 2)`.
pub open spec fn sha1_schedule_1(x: u128, y: u128) -> u128 {
    let t = x ^ (y >> 32u128);
    joined_words(
        word_rotated_left(vector_word(t, 0), 1),
        word_rotated_left(vector_word(t, 1), 1),
        word_rotated_left(vector_word(t, 2), 1),
        word_rotated_left(vector_word(t, 3), 1) ^ word_rotated_left(vector_word(t, 0), 2),
    )
}

/// SHAhashSIGMA0 of SHA-256.
pub open spec fn sha256_sigma0(x: u32) -> u32 {
    word_rotated_right(x, 2) ^ word_rotated_right(x, 13) ^ word_rotated_right(x, 22)
}

/// SHAhashSIGMA1 of SHA-256.
pub open spec fn sha256_sigma1(x: u32) -> u32 {
    word_rotated_right(x, 6) ^ word_rotated_right(x, 11) ^ word_rotated_right(x, 25)
}

/// Round `round` of [SHA256hash](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-crypto#impl-shared.SHA256hash.4):
/// X and Y after `T1 = Y<127:96> + SIGMA1(Y<31:0>) + choose(Y<31:0>, Y<63:32>, Y<95:64>) + Elem[W, round, 32]`,
/// `X<127:96> = T1 + X<127:96>`, `Y<127:96> = T1 + SIGMA0(X<31:0>) + majority(X<31:0>, X<63:32>, X<95:64>)` and
/// `<Y, X> = ROL(Y : X, 32)`.
pub open spec fn sha256_round(x: u128, y: u128, w: u128, round: int) -> (u128, u128) {
    let choose = sha1_function(Sha1Function::Choose, vector_word(y, 0), vector_word(y, 1), vector_word(y, 2));
    let majority = sha1_function(Sha1Function::Majority, vector_word(x, 0), vector_word(x, 1), vector_word(x, 2));
    let t1 = vector_word(y, 3).wrapping_add(sha256_sigma1(vector_word(y, 0))).wrapping_add(choose).wrapping_add(
        vector_word(w, round),
    );
    let x = with_vector_word(x, 3, t1.wrapping_add(vector_word(x, 3)));
    let y = with_vector_word(y, 3, t1.wrapping_add(sha256_sigma0(vector_word(x, 0))).wrapping_add(majority));
    ((x << 32u128) | (vector_word(y, 3) as u128), (y << 32u128) | (vector_word(x, 3) as u128))
}

/// X and Y after the first `count` rounds of SHA256hash.
pub open spec fn sha256_rounds(x: u128, y: u128, w: u128, count: nat) -> (u128, u128)
    decreases count,
{
    if count == 0 {
        (x, y)
    } else {
        let (x, y) = sha256_rounds(x, y, w, (count - 1) as nat);
        sha256_round(x, y, w, count - 1)
    }
}

/// The small sigma 0 of SHA-256's schedule: `ROR(x, 7) EOR ROR(x, 18) EOR LSR(x, 3)`.
pub open spec fn sha256_schedule_sigma0(x: u32) -> u32 {
    word_rotated_right(x, 7) ^ word_rotated_right(x, 18) ^ (x >> 3u32)
}

/// The small sigma 1 of SHA-256's schedule: `ROR(x, 17) EOR ROR(x, 19) EOR LSR(x, 10)`.
pub open spec fn sha256_schedule_sigma1(x: u32) -> u32 {
    word_rotated_right(x, 17) ^ word_rotated_right(x, 19) ^ (x >> 10u32)
}

/// [SHA256SU0](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA256SU0--SHA256-schedule-update-0-):
/// with `T = Vn<31:0> : Vd<127:32>`, word e is `sigma0(Elem[T, e, 32]) + Elem[Vd, e, 32]`.
pub open spec fn sha256_schedule_0(d: u128, n: u128) -> u128 {
    let t = (d >> 32u128) | ((vector_word(n, 0) as u128) << 96u128);
    joined_words(
        sha256_schedule_sigma0(vector_word(t, 0)).wrapping_add(vector_word(d, 0)),
        sha256_schedule_sigma0(vector_word(t, 1)).wrapping_add(vector_word(d, 1)),
        sha256_schedule_sigma0(vector_word(t, 2)).wrapping_add(vector_word(d, 2)),
        sha256_schedule_sigma0(vector_word(t, 3)).wrapping_add(vector_word(d, 3)),
    )
}

/// [SHA256SU1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA256SU1--SHA256-schedule-update-1-):
/// with `T0 = Vm<31:0> : Vn<127:32>`, words 0 and 1 are `sigma1(Elem[Vm, e + 2, 32]) + Elem[Vd, e, 32] +
/// Elem[T0, e, 32]`, and words 2 and 3 the same with sigma1 of words 0 and 1 of the result.
pub open spec fn sha256_schedule_1(d: u128, n: u128, m: u128) -> u128 {
    let t0 = (n >> 32u128) | ((vector_word(m, 0) as u128) << 96u128);
    let first = sha256_schedule_sigma1(vector_word(m, 2)).wrapping_add(vector_word(d, 0)).wrapping_add(vector_word(t0, 0));
    let second = sha256_schedule_sigma1(vector_word(m, 3)).wrapping_add(vector_word(d, 1)).wrapping_add(vector_word(t0, 1));
    joined_words(
        first,
        second,
        sha256_schedule_sigma1(first).wrapping_add(vector_word(d, 2)).wrapping_add(vector_word(t0, 2)),
        sha256_schedule_sigma1(second).wrapping_add(vector_word(d, 3)).wrapping_add(vector_word(t0, 3)),
    )
}

/// SHA-512's big sigma 1: `ROR(x, 14) EOR ROR(x, 18) EOR ROR(x, 41)`.
pub open spec fn sha512_sigma1(x: u64) -> u64 {
    rotated_right(x, 14) ^ rotated_right(x, 18) ^ rotated_right(x, 41)
}

/// SHA-512's big sigma 0: `ROR(x, 28) EOR ROR(x, 34) EOR ROR(x, 39)`.
pub open spec fn sha512_sigma0(x: u64) -> u64 {
    rotated_right(x, 28) ^ rotated_right(x, 34) ^ rotated_right(x, 39)
}

/// [SHA512H](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512H--SHA512-hash-update-part-1-)
/// with X = Vn, Y = Vm and W = Vd: `Vtmp<127:64> = (Y<127:64> AND X<63:0>) EOR (NOT(Y<127:64>) AND X<127:64>) +
/// sigma1(Y<127:64>) + W<127:64>`; with `tmp = Vtmp<127:64> + Y<63:0>`, `Vtmp<63:0> = (tmp AND Y<127:64>) EOR
/// (NOT(tmp) AND X<63:0>) + sigma1(tmp) + W<63:0>`.
pub open spec fn sha512_hash(x: u128, y: u128, w: u128) -> u128 {
    let (x_low, x_high) = (low_doubleword(x), high_doubleword(x));
    let (y_low, y_high) = (low_doubleword(y), high_doubleword(y));
    let high = ((y_high & x_low) ^ (!y_high & x_high)).wrapping_add(sha512_sigma1(y_high)).wrapping_add(
        high_doubleword(w),
    );
    let tmp = high.wrapping_add(y_low);
    let low = ((tmp & y_high) ^ (!tmp & x_low)).wrapping_add(sha512_sigma1(tmp)).wrapping_add(low_doubleword(w));
    joined_doublewords(low, high)
}

/// [SHA512H2](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512H2--SHA512-hash-update-part-2-)
/// with X = Vn, Y = Vm and W = Vd: `Vtmp<127:64> = (X<63:0> AND Y<127:64>) EOR (X<63:0> AND Y<63:0>) EOR
/// (Y<127:64> AND Y<63:0>) + sigma0(Y<63:0>) + W<127:64>`; `Vtmp<63:0> = (Vtmp<127:64> AND Y<63:0>) EOR
/// (Vtmp<127:64> AND Y<127:64>) EOR (Y<127:64> AND Y<63:0>) + sigma0(Vtmp<127:64>) + W<63:0>`.
pub open spec fn sha512_hash_2(x: u128, y: u128, w: u128) -> u128 {
    let x_low = low_doubleword(x);
    let (y_low, y_high) = (low_doubleword(y), high_doubleword(y));
    let high = ((x_low & y_high) ^ (x_low & y_low) ^ (y_high & y_low)).wrapping_add(sha512_sigma0(y_low)).wrapping_add(
        high_doubleword(w),
    );
    let low = ((high & y_low) ^ (high & y_high) ^ (y_high & y_low)).wrapping_add(sha512_sigma0(high)).wrapping_add(
        low_doubleword(w),
    );
    joined_doublewords(low, high)
}

/// [SHA512SU0](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512SU0--SHA512-schedule-update-0-)
/// with W = Vd and X = Vn: `W<63:0> + sig0(W<127:64>)` low and `W<127:64> + sig0(X<63:0>)` high, where
/// `sig0(x) = ROR(x, 1) EOR ROR(x, 8) EOR LSR(x, 7)`.
pub open spec fn sha512_schedule_0(w: u128, x: u128) -> u128 {
    joined_doublewords(
        low_doubleword(w).wrapping_add(sha512_schedule_sigma0(high_doubleword(w))),
        high_doubleword(w).wrapping_add(sha512_schedule_sigma0(low_doubleword(x))),
    )
}

/// SHA-512's small sigma 0: `ROR(x, 1) EOR ROR(x, 8) EOR LSR(x, 7)`.
pub open spec fn sha512_schedule_sigma0(x: u64) -> u64 {
    rotated_right(x, 1) ^ rotated_right(x, 8) ^ (x >> 7u64)
}

/// SHA-512's small sigma 1: `ROR(x, 19) EOR ROR(x, 61) EOR LSR(x, 6)`.
pub open spec fn sha512_schedule_sigma1(x: u64) -> u64 {
    rotated_right(x, 19) ^ rotated_right(x, 61) ^ (x >> 6u64)
}

/// [SHA512SU1](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512SU1--SHA512-schedule-update-1-)
/// with W = Vd, X = Vn and Y = Vm: each doubleword `W + sig1(X) + Y`.
pub open spec fn sha512_schedule_1(w: u128, x: u128, y: u128) -> u128 {
    joined_doublewords(
        low_doubleword(w).wrapping_add(sha512_schedule_sigma1(low_doubleword(x))).wrapping_add(low_doubleword(y)),
        high_doubleword(w).wrapping_add(sha512_schedule_sigma1(high_doubleword(x))).wrapping_add(high_doubleword(y)),
    )
}

/// What Vd holds after the operation, from Vd, Vn, Vm, Va and the rotation, as Arm's pseudocode gives it:
/// [EOR3](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/EOR3--Three-way-exclusive-OR-),
/// BCAX, RAX1 and XAR on each doubleword; SHA1H (`ROL(Sn, 30)`, the rest zero), SHA1SU0 and SHA1SU1; the four
/// rounds of SHA1C, SHA1P and SHA1M on Qd, Sn and Vm; SHA256H (X of SHA256hash(Qd, Qn, Vm)) and SHA256H2 (Y of
/// SHA256hash(Qn, Qd, Vm)), SHA256SU0 and SHA256SU1; SHA512H and SHA512H2 (X = Vn, Y = Vm, W = Vd), SHA512SU0 and
/// SHA512SU1; AESE and AESD of Vd EOR Vn, AESMC and AESIMC of Vn.
pub open spec fn cryptography_value(
    operation: CryptographyOperation,
    d: u128,
    n: u128,
    m: u128,
    a: u128,
    rotation: u64,
) -> u128 {
    match operation {
        CryptographyOperation::ThreeWayExclusiveOr => n ^ m ^ a,
        CryptographyOperation::BitClearAndExclusiveOr => n ^ (m & !a),
        CryptographyOperation::RotateAndExclusiveOr => joined_doublewords(
            low_doubleword(n) ^ rotated_left_once(low_doubleword(m)),
            high_doubleword(n) ^ rotated_left_once(high_doubleword(m)),
        ),
        CryptographyOperation::ExclusiveOrAndRotate => joined_doublewords(
            rotated_right(low_doubleword(n ^ m), rotation),
            rotated_right(high_doubleword(n ^ m), rotation),
        ),
        CryptographyOperation::Sha1FixedRotate => ((((n as u32) << 30u32) | ((n as u32) >> 2u32)) as u128),
        CryptographyOperation::Sha1ScheduleUpdate0 => ((d >> 64u128) | (n << 64u128)) ^ d ^ m,
        CryptographyOperation::Sha1ScheduleUpdate1 => sha1_schedule_1(d, n),
        CryptographyOperation::Sha1Hash(function) => sha1_rounds(d, n as u32, m, function, 4).0,
        CryptographyOperation::Sha256Hash { first_part: true } => sha256_rounds(d, n, m, 4).0,
        CryptographyOperation::Sha256Hash { first_part: false } => sha256_rounds(n, d, m, 4).1,
        CryptographyOperation::Sha256ScheduleUpdate0 => sha256_schedule_0(d, n),
        CryptographyOperation::Sha256ScheduleUpdate1 => sha256_schedule_1(d, n, m),
        CryptographyOperation::Sha512Hash => sha512_hash(n, m, d),
        CryptographyOperation::Sha512Hash2 => sha512_hash_2(n, m, d),
        CryptographyOperation::Sha512ScheduleUpdate0 => sha512_schedule_0(d, n),
        CryptographyOperation::Sha512ScheduleUpdate1 => sha512_schedule_1(d, n, m),
        CryptographyOperation::AesEncrypt | CryptographyOperation::AesDecrypt => aes_output(operation, d ^ n, 16),
        CryptographyOperation::AesMixColumns | CryptographyOperation::AesInverseMixColumns => aes_output(operation, n, 16),
    }
}

/// The register the operation writes, Vd, and the value it writes there.
pub open spec fn cryptography_effect<L>(processor: Processor<L>, word: u32, operation: CryptographyOperation) -> (u32, u128) {
    let registers = processor.vector_registers@;
    (
        RD.value(word) as u32,
        cryptography_value(
            operation,
            registers[RD.value(word) as int],
            registers[RN.value(word) as int],
            registers[RM.value(word) as int],
            registers[RA.value(word) as int],
            ROTATION.value(word) as u64,
        ),
    )
}

/// `ROR(value, rotation)` of a doubleword. Its halves have no bit in common, so an exclusive OR joins them.
fn rotate_doubleword_right(value: u64, rotation: u64) -> (rotated: u64)
    requires
        rotation < 64,
    ensures
        rotated == rotated_right(value, rotation),
{
    if rotation == 0 {
        return value;
    }
    proof {
        assert(((value >> rotation) ^ (value << (64 - rotation) as u64)) == ((value >> rotation) | (value << (64 - rotation) as u64)))
            by (bit_vector)
            requires
                0 < rotation < 64;
    }
    (value >> rotation) ^ (value << (64 - rotation))
}

/// `ROL(value, 1)` of a doubleword, which is `ROR(value, 63)`.
fn rotate_doubleword_left_once(value: u64) -> (rotated: u64)
    ensures
        rotated == rotated_left_once(value),
{
    proof {
        assert(((value >> 63u64) | (value << 1u64)) == ((value << 1u64) | (value >> 63u64))) by (bit_vector);
    }
    rotate_doubleword_right(value, 63)
}

/// Byte `index` of an AES state.
fn read_aes_byte(state: u128, index: u32) -> (byte: u8)
    requires
        index < AES_STATE_BYTES,
    ensures
        byte == aes_byte(state, index as int),
{
    (state >> (8 * index) as u128) as u8
}

/// `xtime`: the element times x in AES's field.
fn times_x_aes(byte: u8) -> (product: u8)
    ensures
        product == aes_times_x(byte),
{
    if byte & 0x80u8 == 0 {
        byte << 1u8
    } else {
        (byte << 1u8) ^ AES_REDUCTION
    }
}

/// The product of two elements of AES's field, bit by bit of the second.
fn multiply_aes(first: u8, second: u8) -> (product: u8)
    ensures
        product == aes_multiply(first, second),
{
    let mut product = 0u8;
    let mut power = first;
    let mut bit = 0u8;
    while bit < 8
        invariant
            bit <= 8,
            product == aes_product(first, second, bit as nat),
            power == aes_times_x_power(first, bit as nat),
        decreases 8 - bit,
    {
        if (second >> bit) & 1u8 == 1u8 {
            product ^= power;
        }
        power = times_x_aes(power);
        bit += 1;
    }
    product
}

/// The multiplicative inverse in AES's field, 0 for 0: the element to the 254th power.
fn invert_aes(byte: u8) -> (inverse: u8)
    ensures
        inverse == aes_inverse(byte),
{
    let mut result = 1u8;
    let mut power = 0u32;
    while power < 254
        invariant
            power <= 254,
            result == aes_power(byte, power as nat),
        decreases 254 - power,
    {
        result = multiply_aes(result, byte);
        power += 1;
    }
    result
}

/// The byte rotated left, the rotation from 1 to 7.
fn rotate_byte_left(byte: u8, rotation: u8) -> (rotated: u8)
    requires
        0 < rotation < 8,
    ensures
        rotated == rotated_byte(byte, rotation),
{
    // The two parts have no bit in common, so an exclusive OR joins them.
    proof {
        assert(((byte << rotation) ^ (byte >> (8 - rotation) as u8)) == ((byte << rotation) | (byte >> (8 - rotation) as u8)))
            by (bit_vector)
            requires
                0 < rotation < 8;
    }
    (byte << rotation) ^ (byte >> (8 - rotation))
}

/// The S-box of AESSubBytes, or of AESInvSubBytes.
fn substitute_aes_byte(byte: u8, inverse: bool) -> (substituted: u8)
    ensures
        substituted == aes_substituted(byte, inverse),
{
    if inverse {
        invert_aes(
            rotate_byte_left(byte, 1) ^ rotate_byte_left(byte, 3) ^ rotate_byte_left(byte, 6)
                ^ AES_INVERSE_AFFINE_CONSTANT,
        )
    } else {
        let inverted = invert_aes(byte);
        inverted ^ rotate_byte_left(inverted, 1) ^ rotate_byte_left(inverted, 2) ^ rotate_byte_left(inverted, 3)
            ^ rotate_byte_left(inverted, 4) ^ AES_AFFINE_CONSTANT
    }
}

/// The byte AESShiftRows (or AESInvShiftRows) moves to `index`.
fn shift_aes_index(index: u32, inverse: bool) -> (shifted: u32)
    requires
        index < AES_STATE_BYTES,
    ensures
        shifted == aes_shifted_index(index as int, inverse),
        shifted < AES_STATE_BYTES,
{
    let (row, column) = (index % AES_COLUMN_BYTES, index / AES_COLUMN_BYTES);
    let from = if inverse {
        (column + AES_COLUMN_BYTES - row) % AES_COLUMN_BYTES
    } else {
        (column + row) % AES_COLUMN_BYTES
    };
    row + AES_COLUMN_BYTES * from
}

/// The coefficient AESMixColumns (or AESInvMixColumns) gives a column's byte `place` rows below the one it makes.
fn aes_mix_coefficient(place: u32, inverse: bool) -> (coefficient: u8)
    ensures
        coefficient == aes_coefficient(place as int, inverse),
{
    if inverse {
        if place == 0 {
            0x0E
        } else if place == 1 {
            0x0B
        } else if place == 2 {
            0x0D
        } else {
            0x09
        }
    } else if place == 0 {
        0x02
    } else if place == 1 {
        0x03
    } else {
        0x01
    }
}

/// Byte `index` of AESMixColumns (or AESInvMixColumns) of the state.
fn mix_aes_byte(state: u128, index: u32, inverse: bool) -> (mixed: u8)
    requires
        index < AES_STATE_BYTES,
    ensures
        mixed == aes_mixed(state, index as int, inverse),
{
    let (row, column) = (index % AES_COLUMN_BYTES, index / AES_COLUMN_BYTES);
    let first = AES_COLUMN_BYTES * column;
    multiply_aes(aes_mix_coefficient((4 - row) % 4, inverse), read_aes_byte(state, first))
        ^ multiply_aes(aes_mix_coefficient((5 - row) % 4, inverse), read_aes_byte(state, first + 1))
        ^ multiply_aes(aes_mix_coefficient((6 - row) % 4, inverse), read_aes_byte(state, first + 2))
        ^ multiply_aes(aes_mix_coefficient((7 - row) % 4, inverse), read_aes_byte(state, first + 3))
}

/// Whether the operation is one of AES's four.
pub open spec fn is_aes(operation: CryptographyOperation) -> bool {
    operation is AesEncrypt || operation is AesDecrypt || operation is AesMixColumns || operation is AesInverseMixColumns
}

/// What AESE, AESD, AESMC or AESIMC writes to Vd, from Vd and Vn, byte by byte.
pub fn aes_value(operation: CryptographyOperation, d: u128, n: u128) -> (value: u128)
    requires
        is_aes(operation),
    ensures
        value == aes_output(operation, if operation is AesEncrypt || operation is AesDecrypt { d ^ n } else { n }, 16),
{
    let input = match operation {
        CryptographyOperation::AesEncrypt => if crate::planted::is(701) { d } else { d ^ n },
        CryptographyOperation::AesDecrypt => d ^ n,
        _ => n,
    };
    let mut value = 0u128;
    let mut index = 0u32;
    while index < AES_STATE_BYTES
        invariant
            index <= AES_STATE_BYTES,
            input == if operation is AesEncrypt || operation is AesDecrypt { d ^ n } else { n },
            value == aes_output(operation, input, index as nat),
        decreases AES_STATE_BYTES - index,
    {
        let byte = match operation {
            CryptographyOperation::AesEncrypt => {
                let from = if crate::planted::is(702) { index } else { shift_aes_index(index, false) };
                substitute_aes_byte(read_aes_byte(input, from), false)
            },
            CryptographyOperation::AesDecrypt => substitute_aes_byte(
                read_aes_byte(input, shift_aes_index(index, true)),
                !crate::planted::is(703),
            ),
            CryptographyOperation::AesMixColumns => mix_aes_byte(input, index, false),
            _ => mix_aes_byte(input, index, true),
        };
        value |= (byte as u128) << (8 * index) as u128;
        index += 1;
    }
    value
}

/// Word `index` of a vector register.
fn read_vector_word(vector: u128, index: u32) -> (word: u32)
    requires
        index < 4,
    ensures
        word == vector_word(vector, index as int),
{
    (vector >> (32 * index) as u128) as u32
}

/// The vector register with word `index` replaced by the value.
fn write_vector_word(vector: u128, index: u32, value: u32) -> (written: u128)
    requires
        index < 4,
    ensures
        written == with_vector_word(vector, index as int, value),
{
    (vector & !(0xFFFF_FFFFu128 << (32 * index) as u128)) | ((value as u128) << (32 * index) as u128)
}

/// The vector register of the four words, the first lowest.
fn join_words(first: u32, second: u32, third: u32, fourth: u32) -> (joined: u128)
    ensures
        joined == joined_words(first, second, third, fourth),
{
    (first as u128) | ((second as u128) << 32u128) | ((third as u128) << 64u128) | ((fourth as u128) << 96u128)
}

/// `ROL(value, rotation)` of a word. Its parts have no bit in common, so an exclusive OR joins them.
fn rotate_word_left(value: u32, rotation: u32) -> (rotated: u32)
    requires
        0 < rotation < 32,
    ensures
        rotated == word_rotated_left(value, rotation),
{
    proof {
        assert(((value << rotation) ^ (value >> (32 - rotation) as u32)) == ((value << rotation) | (value >> (32 - rotation) as u32)))
            by (bit_vector)
            requires
                0 < rotation < 32;
    }
    (value << rotation) ^ (value >> (32 - rotation))
}

/// `ROR(value, rotation)` of a word. Its parts have no bit in common, so an exclusive OR joins them.
fn rotate_word_right(value: u32, rotation: u32) -> (rotated: u32)
    requires
        0 < rotation < 32,
    ensures
        rotated == word_rotated_right(value, rotation),
{
    proof {
        assert(((value >> rotation) ^ (value << (32 - rotation) as u32)) == ((value >> rotation) | (value << (32 - rotation) as u32)))
            by (bit_vector)
            requires
                0 < rotation < 32;
    }
    (value >> rotation) ^ (value << (32 - rotation))
}

/// SHAchoose, SHAparity or SHAmajority.
fn apply_sha1_function(function: Sha1Function, x: u32, y: u32, z: u32) -> (result: u32)
    ensures
        result == sha1_function(function, x, y, z),
{
    match function {
        Sha1Function::Choose => ((y ^ z) & x) ^ z,
        Sha1Function::Parity => x ^ y ^ z,
        Sha1Function::Majority => (x & y) | ((x | y) & z),
    }
}

/// The four rounds of SHA1C, SHA1P or SHA1M on X, Y and W, giving X.
fn hash_sha1(x: u128, y: u32, w: u128, function: Sha1Function) -> (hashed: u128)
    ensures
        hashed == sha1_rounds(x, y, w, function, 4).0,
{
    let mut x_now = x;
    let mut y_now = y;
    let mut round = 0u32;
    while round < 4
        invariant
            round <= 4,
            (x_now, y_now) == sha1_rounds(x, y, w, function, round as nat),
        decreases 4 - round,
    {
        let t = apply_sha1_function(
            function,
            read_vector_word(x_now, 1),
            read_vector_word(x_now, 2),
            read_vector_word(x_now, 3),
        );
        let sum = y_now.wrapping_add(rotate_word_left(read_vector_word(x_now, 0), 5)).wrapping_add(t).wrapping_add(
            read_vector_word(w, round),
        );
        let rotated = write_vector_word(x_now, 1, rotate_word_left(read_vector_word(x_now, 1), 30));
        x_now = (rotated << 32u128) | (sum as u128);
        y_now = read_vector_word(rotated, 3);
        round += 1;
    }
    x_now
}

/// SHA1SU1 of X and Y.
fn schedule_sha1_1(x: u128, y: u128) -> (scheduled: u128)
    ensures
        scheduled == sha1_schedule_1(x, y),
{
    let t = x ^ (y >> 32u128);
    join_words(
        rotate_word_left(read_vector_word(t, 0), 1),
        rotate_word_left(read_vector_word(t, 1), 1),
        rotate_word_left(read_vector_word(t, 2), 1),
        rotate_word_left(read_vector_word(t, 3), 1) ^ rotate_word_left(read_vector_word(t, 0), 2),
    )
}

/// SHAhashSIGMA0 of SHA-256.
fn sigma0_sha256(x: u32) -> (sigma: u32)
    ensures
        sigma == sha256_sigma0(x),
{
    rotate_word_right(x, 2) ^ rotate_word_right(x, 13) ^ rotate_word_right(x, 22)
}

/// SHAhashSIGMA1 of SHA-256.
fn sigma1_sha256(x: u32) -> (sigma: u32)
    ensures
        sigma == sha256_sigma1(x),
{
    rotate_word_right(x, 6) ^ rotate_word_right(x, 11) ^ rotate_word_right(x, 25)
}

/// The four rounds of SHA256hash on X, Y and W, giving X and Y.
fn hash_sha256(x: u128, y: u128, w: u128) -> (hashed: (u128, u128))
    ensures
        hashed == sha256_rounds(x, y, w, 4),
{
    let mut x_now = x;
    let mut y_now = y;
    let mut round = 0u32;
    while round < 4
        invariant
            round <= 4,
            (x_now, y_now) == sha256_rounds(x, y, w, round as nat),
        decreases 4 - round,
    {
        let choose = apply_sha1_function(
            Sha1Function::Choose,
            read_vector_word(y_now, 0),
            read_vector_word(y_now, 1),
            read_vector_word(y_now, 2),
        );
        let majority = apply_sha1_function(
            Sha1Function::Majority,
            read_vector_word(x_now, 0),
            read_vector_word(x_now, 1),
            read_vector_word(x_now, 2),
        );
        let t1 = read_vector_word(y_now, 3).wrapping_add(sigma1_sha256(read_vector_word(y_now, 0))).wrapping_add(
            choose,
        ).wrapping_add(read_vector_word(w, round));
        let x_next = write_vector_word(x_now, 3, t1.wrapping_add(read_vector_word(x_now, 3)));
        let y_next = write_vector_word(
            y_now,
            3,
            t1.wrapping_add(sigma0_sha256(read_vector_word(x_next, 0))).wrapping_add(majority),
        );
        x_now = (x_next << 32u128) | (read_vector_word(y_next, 3) as u128);
        y_now = (y_next << 32u128) | (read_vector_word(x_next, 3) as u128);
        round += 1;
    }
    (x_now, y_now)
}

/// The small sigma 0 of SHA-256's schedule.
fn schedule_sigma0_sha256(x: u32) -> (sigma: u32)
    ensures
        sigma == sha256_schedule_sigma0(x),
{
    rotate_word_right(x, 7) ^ rotate_word_right(x, 18) ^ (x >> 3u32)
}

/// The small sigma 1 of SHA-256's schedule.
fn schedule_sigma1_sha256(x: u32) -> (sigma: u32)
    ensures
        sigma == sha256_schedule_sigma1(x),
{
    rotate_word_right(x, 17) ^ rotate_word_right(x, 19) ^ (x >> 10u32)
}

/// SHA256SU0 of Vd and Vn.
fn schedule_sha256_0(d: u128, n: u128) -> (scheduled: u128)
    ensures
        scheduled == sha256_schedule_0(d, n),
{
    let t = (d >> 32u128) | ((read_vector_word(n, 0) as u128) << 96u128);
    join_words(
        schedule_sigma0_sha256(read_vector_word(t, 0)).wrapping_add(read_vector_word(d, 0)),
        schedule_sigma0_sha256(read_vector_word(t, 1)).wrapping_add(read_vector_word(d, 1)),
        schedule_sigma0_sha256(read_vector_word(t, 2)).wrapping_add(read_vector_word(d, 2)),
        schedule_sigma0_sha256(read_vector_word(t, 3)).wrapping_add(read_vector_word(d, 3)),
    )
}

/// SHA256SU1 of Vd, Vn and Vm.
fn schedule_sha256_1(d: u128, n: u128, m: u128) -> (scheduled: u128)
    ensures
        scheduled == sha256_schedule_1(d, n, m),
{
    let t0 = (n >> 32u128) | ((read_vector_word(m, 0) as u128) << 96u128);
    let first = schedule_sigma1_sha256(read_vector_word(m, 2)).wrapping_add(read_vector_word(d, 0)).wrapping_add(
        read_vector_word(t0, 0),
    );
    let second = schedule_sigma1_sha256(read_vector_word(m, 3)).wrapping_add(read_vector_word(d, 1)).wrapping_add(
        read_vector_word(t0, 1),
    );
    join_words(
        first,
        second,
        schedule_sigma1_sha256(first).wrapping_add(read_vector_word(d, 2)).wrapping_add(read_vector_word(t0, 2)),
        schedule_sigma1_sha256(second).wrapping_add(read_vector_word(d, 3)).wrapping_add(read_vector_word(t0, 3)),
    )
}

/// SHA-512's big sigma 1.
fn sigma1_sha512(x: u64) -> (sigma: u64)
    ensures
        sigma == sha512_sigma1(x),
{
    rotate_doubleword_right(x, 14) ^ rotate_doubleword_right(x, 18) ^ rotate_doubleword_right(x, 41)
}

/// SHA-512's big sigma 0.
fn sigma0_sha512(x: u64) -> (sigma: u64)
    ensures
        sigma == sha512_sigma0(x),
{
    rotate_doubleword_right(x, 28) ^ rotate_doubleword_right(x, 34) ^ rotate_doubleword_right(x, 39)
}

/// SHA512H with X = Vn, Y = Vm and W = Vd.
fn hash_sha512(x: u128, y: u128, w: u128) -> (hashed: u128)
    ensures
        hashed == sha512_hash(x, y, w),
{
    let (x_low, x_high) = (x as u64, (x >> 64u128) as u64);
    let (y_low, y_high) = (y as u64, (y >> 64u128) as u64);
    let high = ((y_high & x_low) ^ (!y_high & x_high)).wrapping_add(sigma1_sha512(y_high)).wrapping_add(
        (w >> 64u128) as u64,
    );
    let tmp = high.wrapping_add(y_low);
    let low = ((tmp & y_high) ^ (!tmp & x_low)).wrapping_add(sigma1_sha512(tmp)).wrapping_add(w as u64);
    (low as u128) | ((high as u128) << 64u128)
}

/// SHA512H2 with X = Vn, Y = Vm and W = Vd.
fn hash_sha512_2(x: u128, y: u128, w: u128) -> (hashed: u128)
    ensures
        hashed == sha512_hash_2(x, y, w),
{
    let x_low = x as u64;
    let (y_low, y_high) = (y as u64, (y >> 64u128) as u64);
    let high = ((x_low & y_high) ^ (x_low & y_low) ^ (y_high & y_low)).wrapping_add(sigma0_sha512(y_low)).wrapping_add(
        (w >> 64u128) as u64,
    );
    let low = ((high & y_low) ^ (high & y_high) ^ (y_high & y_low)).wrapping_add(sigma0_sha512(high)).wrapping_add(
        w as u64,
    );
    (low as u128) | ((high as u128) << 64u128)
}

/// SHA-512's small sigma 0.
fn schedule_sigma0_sha512(x: u64) -> (sigma: u64)
    ensures
        sigma == sha512_schedule_sigma0(x),
{
    rotate_doubleword_right(x, 1) ^ rotate_doubleword_right(x, 8) ^ (x >> 7u64)
}

/// SHA512SU0 with W = Vd and X = Vn.
fn schedule_sha512_0(w: u128, x: u128) -> (scheduled: u128)
    ensures
        scheduled == sha512_schedule_0(w, x),
{
    let (w_low, w_high) = (w as u64, (w >> 64u128) as u64);
    let low = w_low.wrapping_add(schedule_sigma0_sha512(w_high));
    let high = w_high.wrapping_add(schedule_sigma0_sha512(x as u64));
    (low as u128) | ((high as u128) << 64u128)
}

/// SHA-512's small sigma 1, the shift of its last part as given.
fn schedule_sigma1_sha512(x: u64, shift: u64) -> (sigma: u64)
    requires
        shift < 64,
    ensures
        shift == 6 ==> sigma == sha512_schedule_sigma1(x),
{
    rotate_doubleword_right(x, 19) ^ rotate_doubleword_right(x, 61) ^ (x >> shift)
}

/// SHA512SU1 with W = Vd, X = Vn and Y = Vm.
fn schedule_sha512_1(w: u128, x: u128, y: u128) -> (scheduled: u128)
    ensures
        scheduled == sha512_schedule_1(w, x, y),
{
    let shift = if crate::planted::is(705) { 7 } else { 6 };
    let low = (w as u64).wrapping_add(schedule_sigma1_sha512(x as u64, shift)).wrapping_add(y as u64);
    let high = ((w >> 64u128) as u64).wrapping_add(schedule_sigma1_sha512((x >> 64u128) as u64, shift)).wrapping_add(
        (y >> 64u128) as u64,
    );
    (low as u128) | ((high as u128) << 64u128)
}

/// Applies the operation, writing Vd whole.
pub fn simulate_stated_cryptography<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: CryptographyOperation,
)
    ensures
        ({
            let (number, value) = cryptography_effect(*old(processor), word, operation);
            &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
            &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
        }),
{
    use CryptographyOperation as O;
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        RA.lemma_value_below(word, 5);
        ROTATION.lemma_value_below(word, 6);
        vstd::arithmetic::power2::lemma2_to64();
    }
    let destination = RD.read(word) as usize;
    let d = processor.vector_registers[destination];
    let n = processor.vector_registers[RN.read(word) as usize];
    let m = processor.vector_registers[RM.read(word) as usize];
    let a = processor.vector_registers[RA.read(word) as usize];
    let rotation = ROTATION.read(word) as u64;
    let value = match operation {
        O::ThreeWayExclusiveOr => if crate::planted::is(706) { n ^ m } else { n ^ m ^ a },
        O::BitClearAndExclusiveOr => n ^ (m & !a),
        O::RotateAndExclusiveOr => {
            let (n_low, n_high) = (n as u64, (n >> 64u128) as u64);
            let (m_low, m_high) = (m as u64, (m >> 64u128) as u64);
            let low = n_low ^ rotate_doubleword_left_once(m_low);
            let high = n_high ^ rotate_doubleword_left_once(m_high);
            (low as u128) | ((high as u128) << 64u128)
        },
        O::ExclusiveOrAndRotate => {
            let both = n ^ m;
            let (low, high) = (both as u64, (both >> 64u128) as u64);
            // The planted bug rotates left.
            let rotation = if crate::planted::is(707) { (64 - rotation) % 64 } else { rotation };
            let (low, high) = (rotate_doubleword_right(low, rotation), rotate_doubleword_right(high, rotation));
            (low as u128) | ((high as u128) << 64u128)
        },
        O::Sha1FixedRotate => {
            let low = n as u32;
            proof {
                assert(((low << 30u32) ^ (low >> 2u32)) == ((low << 30u32) | (low >> 2u32))) by (bit_vector);
            }
            ((low << 30u32) ^ (low >> 2u32)) as u128
        },
        O::Sha1ScheduleUpdate0 => ((d >> 64u128) | (n << 64u128)) ^ d ^ m,
        O::Sha1ScheduleUpdate1 => schedule_sha1_1(d, n),
        O::Sha1Hash(function) => {
            // The planted bug takes parity for choose.
            let function = if crate::planted::is(704) && matches!(function, Sha1Function::Choose) {
                Sha1Function::Parity
            } else {
                function
            };
            hash_sha1(d, n as u32, m, function)
        },
        O::Sha256Hash { first_part: true } => hash_sha256(d, n, m).0,
        O::Sha256Hash { first_part: false } => hash_sha256(n, d, m).1,
        O::Sha256ScheduleUpdate0 => schedule_sha256_0(d, n),
        O::Sha256ScheduleUpdate1 => schedule_sha256_1(d, n, m),
        O::Sha512Hash => hash_sha512(n, m, d),
        O::Sha512Hash2 => hash_sha512_2(n, m, d),
        O::Sha512ScheduleUpdate0 => schedule_sha512_0(d, n),
        O::Sha512ScheduleUpdate1 => schedule_sha512_1(d, n, m),
        O::AesEncrypt | O::AesDecrypt | O::AesMixColumns | O::AesInverseMixColumns => aes_value(operation, d, n),
    };
    processor.vector_registers[destination] = value;
}

} // verus!

/// Applies the operation to the registers the word names, writing Vd whole: [`simulate_stated_cryptography`], which
/// raises nothing.
pub fn simulate_cryptography<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: CryptographyOperation,
) -> Result<(), Exception> {
    simulate_stated_cryptography(processor, word, operation);
    Ok(())
}
