//! The planted bugs of the Advanced SIMD models, each doing what its `what` says: with the bug planted, the value the
//! description gives; with none, the value Arm's pseudocode gives. A process of its own, since a plant holds for the
//! whole process.

use std::borrow::Cow;
use std::convert::Infallible;

use wcontainers_processor_architecture::{
    ExecutionState, MemoryDelta, ProcessorArchitecture, Simulator,
};
use wcontainers_processor_architecture_arm64::advanced_simd::ADVANCED_SIMD_PLANTED_BUGS;
use wcontainers_processor_architecture_arm64::encoding::{Field, RD, RM, RN};
use wcontainers_processor_architecture_arm64::memory_tagging::{
    TagAccessChoices, TagAccessInstruction,
};
use wcontainers_processor_architecture_arm64::planted::{self, PlantedBug};
use wcontainers_processor_architecture_arm64::step::{ChipChoices, step_word};
use wcontainers_processor_architecture_arm64::{
    AccessDirection, Arm64, DataAccess, DocumentedInstruction, Exception, FaultAddressTag,
    FaultStatus, INSTRUCTION_SIZE, Instruction, InstructionFetch, MisalignedStackPointer, Nzcv,
    PagePermission, PreciseInstruction, Processor, User, ZERO_PROCESSOR,
};

const CODE: u64 = 1 << 12;
const Q: Field = Field::new(30, 1);
const SIZE: Field = Field::new(22, 2);
const ELEMENT_H: Field = Field::new(11, 1);
const ELEMENT_L: Field = Field::new(21, 1);
const ELEMENT_M: Field = Field::new(20, 1);
const ELEMENT_RM: Field = Field::new(16, 4);
const IMM5: Field = Field::new(16, 5);
const IMM4: Field = Field::new(11, 4);
const IMMH_IMMB: Field = Field::new(16, 7);
const ABC: Field = Field::new(16, 3);
const DEFGH: Field = Field::new(5, 5);
const CMODE_SHIFT_32: Field = Field::new(13, 2);
const CMODE_SHIFT_ONES: Field = Field::new(12, 1);
const ROTATION_90: Field = Field::new(11, 2);
const ROTATION_270: Field = Field::new(12, 1);
/// FPSR.QC.
const QC: u64 = 1 << 27;

/// Elements of `esize` bits, the first in the lowest bits; each value's low `esize` bits.
fn to_lanes(values: &[i128], esize: u32) -> u128 {
    values.iter().enumerate().fold(0, |vector, (index, value)| {
        vector | ((*value as u128) & ((1_u128 << esize) - 1)) << (index as u32 * esize)
    })
}

/// The bytes of a vector register, the first the lowest.
fn to_bytes(values: [u8; 16]) -> u128 {
    u128::from_le_bytes(values)
}

/// Four singles in a vector register, the first in the lowest 32 bits.
fn to_singles(values: [f32; 4]) -> u128 {
    values.iter().rev().fold(0, |vector, single| {
        vector << 32 | u128::from(single.to_bits())
    })
}

/// Runs the instruction with the fields, Rd naming V0 and Rn V1, on the vector registers holding the values; gives V0
/// and FPSR after.
fn run(
    instruction: Instruction<Infallible>,
    fields: &[(Field, u32)],
    registers: &[(usize, u128)],
) -> (u128, u64) {
    let word = [(RD, 0), (RN, 1)]
        .iter()
        .chain(fields)
        .fold(instruction.to_fixed_bits().value, |word, (field, value)| {
            word | field.to_bits(*value)
        });
    let Some(documented) = DocumentedInstruction::new(instruction) else {
        panic!("{instruction:?} has one documented behavior")
    };
    let mut processor = Processor {
        program_counter: CODE,
        ..ZERO_PROCESSOR
    };
    for (number, value) in registers {
        processor.vector_registers[*number] = *value;
    }
    let state: ExecutionState<'static, Arm64<User>> = ExecutionState {
        processor,
        memory_mutations: vec![
            MemoryDelta::PermissionAssignment {
                addresses: CODE..CODE + (1 << 12),
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
            MemoryDelta::ValueAssignment {
                start: CODE,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
        ],
    };
    let Ok(after) = PreciseInstruction::Documented(documented).simulate_state(state);
    let after = after.processor.processor;
    assert_eq!(after.exception, None, "{instruction:?}");
    assert_eq!(after.program_counter, CODE + 4, "{instruction:?}");
    (after.vector_registers[0], after.floating_point_status)
}

fn bug(number: u32) -> PlantedBug {
    match ADVANCED_SIMD_PLANTED_BUGS
        .iter()
        .find(|bug| bug.number == number)
    {
        Some(bug) => *bug,
        None => panic!("no planted bug {number}"),
    }
}

/// Each case: the bug, its fields, the vectors V0 to V2, then V0 and FPSR.QC as Arm gives them and as the bug's
/// description gives them. The values as Arm gives them are worked out in the model's own tests from Arm's pseudocode.
#[test]
fn each_planted_advanced_simd_bug_does_what_it_says() {
    let n = to_singles([1.0, 2.0, 3.0, 4.0]);
    let m = to_singles([10.0, 20.0, 30.0, 40.0]);
    let quad: &[(Field, u32)] = &[(Q, 1), (RM, 2)];
    let bytes = |values: &[i128]| to_lanes(values, 8);
    let halves = |values: &[i128]| to_lanes(values, 16);
    let words = |values: &[i128]| to_lanes(values, 32);
    let counting = to_bytes(core::array::from_fn(|byte| byte as u8));
    let table = to_bytes(core::array::from_fn(|byte| 0x20 + byte as u8));
    let second_table = to_bytes(core::array::from_fn(|byte| 0x30 + byte as u8));
    let indices = to_bytes([0, 15, 16, 31, 32, 255, 5, 17, 0, 0, 0, 0, 0, 0, 0, 0]);
    let kept = 0xBBBB_BBBB_BBBB_BBBB;
    let narrowed = 0x4444_4444_2222_2222;
    let doublewords = to_lanes(&[0x1111_1111_2222_2222, 0x3333_3333_4444_4444], 64);
    let sums = halves(&[0x1234, 0xFF, 0xFF80, 0x1280]);
    let addends = halves(&[0x0101, 1, 0x80, 0]);
    let mut looked_up = [0x20; 16];
    looked_up[..8].copy_from_slice(&[0x20, 0x2F, 0x30, 0x3F, 0, 0, 0x25, 0x31]);
    let mut first_only = looked_up;
    first_only[2..8].copy_from_slice(&[0x20, 0x2F, 0, 0, 0x25, 0x21]);
    let mut extended = [0x20; 16];
    extended[..8].copy_from_slice(&[0x20, 0x2F, 0xAA, 0xAA, 0xAA, 0xAA, 0x25, 0xAA]);
    let mut zeroed = extended;
    zeroed[2..8].copy_from_slice(&[0, 0, 0, 0, 0x25, 0]);
    let mut cls = [7; 16];
    cls[..6].copy_from_slice(&[7, 7, 6, 0, 1, 1]);
    let mut cls_with_sign = [8; 16];
    cls_with_sign[..6].copy_from_slice(&[8, 8, 7, 1, 2, 2]);
    let mut across = [1; 16];
    across[..3].copy_from_slice(&[-0x80, 0x7F, 5]);
    let across = bytes(&across);
    // BFloat16 1.0, 2.0, 3.0, 4.0, 0.5, -1.0.
    let (one, two, three, four, half, minus_one) = (0x3F80, 0x4000, 0x4040, 0x4080, 0x3F00, 0xBF80);
    let imm8_ab: &[(Field, u32)] = &[(ABC, 0b101), (DEFGH, 0b01011)];
    let cases: Vec<(u32, Vec<(Field, u32)>, [u128; 3], (u128, u64), (u128, u64))> = vec![
        // SQADD: 127 + 1 saturates and sets QC; "a saturated element leaves QC clear".
        (
            3001,
            vec![(Q, 1), (RM, 2)],
            [0, bytes(&[0x7F]), bytes(&[1])],
            (bytes(&[0x7F]), QC),
            (bytes(&[0x7F]), 0),
        ),
        // UQSUB: 0 - 1 saturates to 0; "wraps instead of saturating" gives 0xFF and no QC.
        (
            3002,
            vec![(Q, 1), (RM, 2)],
            [0, bytes(&[0, 5, 0xFF]), bytes(&[1, 3, 1])],
            (bytes(&[0, 2, 0xFE]), QC),
            (bytes(&[0xFF, 2, 0xFE]), 0),
        ),
        // SQSHL: 1 << 127 saturates to 127; wrapping the shift gives i128::MIN, which saturates to -128.
        (
            3003,
            vec![(Q, 1), (RM, 2)],
            [0, bytes(&[1]), bytes(&[0x7F])],
            (bytes(&[0x7F]), QC),
            (bytes(&[-0x80]), QC),
        ),
        // SQRDMULH without its rounding constant is SQDMULH.
        (
            3004,
            vec![(Q, 1), (SIZE, 1), (RM, 2)],
            [0, halves(&[-0x8000, 0x4000, -1]), halves(&[-0x8000, 3, 1])],
            (halves(&[0x7FFF, 2, 0]), QC),
            (halves(&[0x7FFF, 1, -1]), QC),
        ),
        // SQDMLAL: 2 * -32768 * -32768 not saturated is 0x8000_0000, which adds to 0 unsaturated.
        (
            3005,
            vec![(SIZE, 1), (RM, 2)],
            [
                words(&[0, 0x7FFF_FFF0]),
                halves(&[-0x8000, 3]),
                halves(&[-0x8000, 4]),
            ],
            (words(&[0x7FFF_FFFF, 0x7FFF_FFFF]), QC),
            (words(&[-0x8000_0000, 0x7FFF_FFFF]), QC),
        ),
        // ADDHN: the low bytes of the sums 0x1335, 0x0100, 0x1_0000 and 0x1280.
        (
            3006,
            vec![(RM, 2)],
            [u128::MAX, sums, addends],
            (bytes(&[0x13, 1, 0, 0x12]), 0),
            (bytes(&[0x35, 0, 0, 0x80]), 0),
        ),
        // RADDHN without its rounding constant is ADDHN.
        (
            3007,
            vec![(RM, 2)],
            [u128::MAX, sums, addends],
            (bytes(&[0x13, 1, 0, 0x13]), 0),
            (bytes(&[0x13, 1, 0, 0x12]), 0),
        ),
        // SADDW2 adds the upper words -1 and 7; the lower half's are -2 and 3.
        (
            3008,
            vec![(Q, 1), (SIZE, 2), (RM, 2)],
            [u128::MAX, to_lanes(&[10, -1], 64), words(&[-2, 3, -1, 7])],
            (to_lanes(&[9, 6], 64), 0),
            (to_lanes(&[8, 2], 64), 0),
        ),
        // SMLAL by halfword 6 (H 1, L 1) of V2, 16; leaving out H gives halfword 2, -5.
        (
            3009,
            vec![(SIZE, 1), (ELEMENT_H, 1), (ELEMENT_L, 1), (ELEMENT_RM, 2)],
            [
                words(&[100, 200]),
                halves(&[-2, 3]),
                halves(&[10, 11, -5, 13, 14, 15, 16, 17]),
            ],
            (words(&[68, 248]), 0),
            (words(&[110, 185]), 0),
        ),
        // XTN2 keeps the lower half of Vd.
        (
            3010,
            vec![(Q, 1), (SIZE, 2)],
            [kept, doublewords, 0],
            ((narrowed << 64) | kept, 0),
            (narrowed << 64, 0),
        ),
        // SQXTUN: -300 and -5 give 0; as their absolute values, 255 and 5.
        (
            3011,
            vec![],
            [u128::MAX, halves(&[300, -300, 5, -5]), 0],
            (bytes(&[0xFF, 0, 5, 0]), QC),
            (bytes(&[0xFF, 0xFF, 5, 5]), QC),
        ),
        // SSHR by 8: -16 gives -1.
        (
            3012,
            vec![(Q, 1), (IMMH_IMMB, 8)],
            [0, bytes(&[-16, 0x40]), 0],
            (bytes(&[-1]), 0),
            (0, 0),
        ),
        // URSRA by 3 onto 1 and 2; without the destination, 30 and 9.
        (
            3013,
            vec![(Q, 1), (IMMH_IMMB, 13)],
            [bytes(&[1, 2]), bytes(&[-16, 0x44]), 0],
            (bytes(&[0x1F, 11]), 0),
            (bytes(&[0x1E, 9]), 0),
        ),
        // SRI by 8 keeps Vd; clearing it gives 0.
        (
            3014,
            vec![(Q, 1), (IMMH_IMMB, 8)],
            [bytes(&[0xAB]), bytes(&[0xF0]), 0],
            (bytes(&[0xAB]), 0),
            (0, 0),
        ),
        // SQSHRN by 3 of 12 is 1; rounded, (12 + 4) >> 3 = 2.
        (
            3015,
            vec![(IMMH_IMMB, 13)],
            [u128::MAX, halves(&[12]), 0],
            (bytes(&[1]), 0),
            (bytes(&[2]), 0),
        ),
        // SSHLL by 2 of -1; extended with zeros, 0xFF << 2.
        (
            3016,
            vec![(IMMH_IMMB, 10)],
            [0, bytes(&[-1, 3]), 0],
            (halves(&[-4, 12]), 0),
            (halves(&[0x3FC, 12]), 0),
        ),
        // CLS counting the sign bit too counts one more.
        (
            3017,
            vec![(Q, 1)],
            [0, bytes(&[0, 0xFF, 1, 0x80, 0x3F, 0xC0]), 0],
            (to_bytes(cls), 0),
            (to_bytes(cls_with_sign), 0),
        ),
        // REV32 of halfwords; inside doublewords, as REV64.
        (
            3018,
            vec![(Q, 1), (SIZE, 1)],
            [0, counting, 0],
            (
                to_bytes([2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13]),
                0,
            ),
            (
                to_bytes([6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9]),
                0,
            ),
        ),
        // UADDLV: 273; wrapping at a byte, 0x11.
        (
            3019,
            vec![(Q, 1)],
            [u128::MAX, across, 0],
            (0x111, 0),
            (0x11, 0),
        ),
        // SMAXV: 127; unsigned, 0x80.
        (
            3020,
            vec![(Q, 1)],
            [u128::MAX, across, 0],
            (0x7F, 0),
            (0x80, 0),
        ),
        // TBL of V1 and V2 with the indices in V0: an index into V2 read from V1 instead.
        (
            3021,
            vec![(Q, 1), (RM, 0)],
            [indices, table, second_table],
            (to_bytes(looked_up), 0),
            (to_bytes(first_only), 0),
        ),
        // TBX: an index past the table keeps Vd's byte; writing zero instead.
        (
            3022,
            vec![(Q, 1), (RM, 2)],
            [to_bytes([0xAA; 16]), table, indices],
            (to_bytes(extended), 0),
            (to_bytes(zeroed), 0),
        ),
        // EXT from byte 3; one byte further, from byte 4.
        (
            3023,
            vec![(Q, 1), (RM, 2), (IMM4, 3)],
            [
                0,
                counting,
                to_bytes(core::array::from_fn(|byte| 0x10 + byte as u8)),
            ],
            (to_bytes(core::array::from_fn(|byte| byte as u8 + 3)), 0),
            (to_bytes(core::array::from_fn(|byte| byte as u8 + 4)), 0),
        ),
        // EXT from byte 15: one further would leave the register, so the plant keeps it.
        (
            3023,
            vec![(Q, 1), (RM, 2), (IMM4, 15)],
            [
                0,
                counting,
                to_bytes(core::array::from_fn(|byte| 0x10 + byte as u8)),
            ],
            (to_bytes(core::array::from_fn(|byte| byte as u8 + 15)), 0),
            (to_bytes(core::array::from_fn(|byte| byte as u8 + 15)), 0),
        ),
        // DUP of word 2; the one below, word 1.
        (
            3024,
            vec![(Q, 1), (IMM5, 0b10100)],
            [0, words(&[0x10, 0x11, 0x12, 0x13]), 0],
            (words(&[0x12; 4]), 0),
            (words(&[0x11; 4]), 0),
        ),
        // INS of word 3 (imm4 12) into word 1; imm4 as the index whatever the size, 12 % 4 = 0.
        (
            3026,
            vec![(IMM5, 0b01100), (IMM4, 12)],
            [
                words(&[0xA0, 0xA1, 0xA2, 0xA3]),
                words(&[0x10, 0x11, 0x12, 0x13]),
                0,
            ],
            (words(&[0xA0, 0x13, 0xA2, 0xA3]), 0),
            (words(&[0xA0, 0x10, 0xA2, 0xA3]), 0),
        ),
        // MOVI with ones shifted in by 8: 0xABFF; zeros shifted in, 0xAB00.
        (
            3027,
            [&[(Q, 1), (CMODE_SHIFT_ONES, 0)][..], imm8_ab].concat(),
            [0, 0, 0],
            (words(&[0xABFF; 4]), 0),
            (words(&[0xAB00; 4]), 0),
        ),
        // BIC of 0xAB << 24 from all ones; setting the bits instead leaves all ones.
        (
            3028,
            [&[(Q, 1), (CMODE_SHIFT_32, 3)][..], imm8_ab].concat(),
            [u128::MAX, 0, 0],
            (words(&[0x54FF_FFFF; 4]), 0),
            (u128::MAX, 0),
        ),
        // FADDP (vector) adds the adjacent pairs of Vn, then of Vm; "every pair is taken from the first source"
        // adds those of Vn twice.
        (
            3029,
            quad.to_vec(),
            [0, n, m],
            (to_singles([3.0, 7.0, 30.0, 70.0]), 0),
            (to_singles([3.0, 7.0, 3.0, 7.0]), 0),
        ),
        // FMAXNMV of four singles: the largest of the four, 7.5 in lane 2; "only the lower half is reduced" gives the
        // largest of lanes 0 and 1.
        (
            3030,
            vec![],
            [0, to_singles([1.0, 2.0, 7.5, 0.5]), 0],
            (u128::from(7.5_f32.to_bits()), 0),
            (u128::from(2.0_f32.to_bits()), 0),
        ),
        // FCVTL of the lower halves 1.0, -2.0, 0.5 and infinity; the upper halves are 2.0.
        (
            3039,
            vec![],
            [
                0,
                halves(&[
                    0x3C00, 0xC000, 0x3800, 0x7C00, 0x4000, 0x4000, 0x4000, 0x4000,
                ]),
                0,
            ],
            (to_singles([1.0, -2.0, 0.5, f32::INFINITY]), 0),
            (to_singles([2.0; 4]), 0),
        ),
        // FMLA by single 1 (L 1) of V2, 6.0; leaving out L gives single 0, 5.0.
        (
            3041,
            vec![(Q, 1), (ELEMENT_L, 1), (ELEMENT_RM, 2)],
            [to_singles([1.0; 4]), n, to_singles([5.0, 6.0, 7.0, 8.0])],
            (to_singles([7.0, 13.0, 19.0, 25.0]), 0),
            (to_singles([6.0, 11.0, 16.0, 21.0]), 0),
        ),
        // URECPE: below a half all ones; "an element of 0x7FFFFFFF takes an estimate", of its top bits 255:
        // RecipEstimate gives (2^19 / 511 + 1) / 2 = 513, whose low bits at 23 leave 0x0080_0000. 1 stays all ones.
        (
            3047,
            vec![(Q, 1)],
            [0, words(&[0x7FFF_FFFF, 1, 0x8000_0000, 0]), 0],
            (words(&[-1, -1, 0xFF80_0000, -1]), 0),
            (words(&[0x0080_0000, -1, 0xFF80_0000, -1]), 0),
        ),
        // URSQRTE: below a quarter all ones; 0x3FFFFFFF takes an estimate of its top bits 127: RecipSqrtEstimate
        // gives 513 too.
        (
            3048,
            vec![(Q, 1)],
            [0, words(&[0x3FFF_FFFF, 1, 0x4000_0000, 0]), 0],
            (words(&[-1, -1, 0xFF80_0000, -1]), 0),
            (words(&[0x0080_0000, -1, 0xFF80_0000, -1]), 0),
        ),
        // FMLS (vector): Vd - Vn * Vm; "negates the addend instead of the first source" gives Vn * Vm - Vd. Signs
        // of both kinds in Vn and Vd, so a sign set is told from a sign turned.
        (
            3042,
            quad.to_vec(),
            [
                to_singles([1.0, -1.0, 1.0, -1.0]),
                to_singles([1.0, -2.0, 3.0, -4.0]),
                m,
            ],
            (to_singles([-9.0, 39.0, -89.0, 159.0]), 0),
            (to_singles([9.0, -39.0, 89.0, -159.0]), 0),
        ),
        // FCMLA by 90 degrees: re += im * -m.im, im += im * m.re; with the real part, re += re * -m.im, im += re * m.re.
        (
            3043,
            vec![(Q, 1), (SIZE, 2), (RM, 2), (ROTATION_90, 1)],
            [
                to_singles([10.0, 20.0, 30.0, 40.0]),
                n,
                to_singles([5.0, 6.0, 7.0, 8.0]),
            ],
            (to_singles([-2.0, 30.0, -2.0, 68.0]), 0),
            (to_singles([4.0, 25.0, 6.0, 61.0]), 0),
        ),
        // FCADD by 270 degrees: re + m.im, im - m.re; always by 90, re - m.im, im + m.re.
        (
            3044,
            vec![(Q, 1), (SIZE, 2), (RM, 2), (ROTATION_270, 1)],
            [0, n, to_singles([5.0, 6.0, 7.0, 8.0])],
            (to_singles([7.0, -3.0, 11.0, -3.0]), 0),
            (to_singles([-5.0, 7.0, -5.0, 11.0]), 0),
        ),
        // FMLAL (Q clear) takes halves 0 and 1 (1.0, 2.0) times 2.0 onto 1.0; the upper lanes are halves 2 and 3.
        (
            3045,
            vec![(RM, 2)],
            [
                to_singles([1.0; 4]),
                halves(&[0x3C00, 0x4000, 0x4200, 0x4400]),
                halves(&[0x4000; 8]),
            ],
            (to_singles([3.0, 5.0, 0.0, 0.0]), 0),
            (to_singles([7.0, 9.0, 0.0, 0.0]), 0),
        ),
        // FCVTN2 writes the upper half, keeping the lower; the lower half instead, clearing the upper.
        (
            3046,
            vec![(Q, 1)],
            [kept, to_singles([1.0, -2.0, 0.5, 3.0]), 0],
            ((halves(&[0x3C00, 0xC000, 0x3800, 0x4200]) << 64) | kept, 0),
            (halves(&[0x3C00, 0xC000, 0x3800, 0x4200]), 0),
        ),
        // SDOT of [1, -2, 3, -4] and [5, 6, -7, 8] onto 100 is 40; unsigned, 4392.
        (
            3049,
            vec![(Q, 1), (RM, 2)],
            [
                words(&[100, -1]),
                bytes(&[1, -2, 3, -4, 2, 2, 2, 2]),
                bytes(&[5, 6, -7, 8, 3, 3, 3, 3]),
            ],
            (words(&[40, 23]), 0),
            (words(&[4392, 23]), 0),
        ),
        // USMMLA; the second matrix unsigned is UMMLA.
        (
            3050,
            vec![(RM, 2)],
            [
                words(&[10, 20, 30, 40]),
                bytes(&[1, 2, 3, 4, 5, 6, 7, 8, -1, -1, -1, -1, -1, -1, -1, -1]),
                bytes(&[1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, -1]),
            ],
            (words(&[46, 12, 2070, -215]), 0),
            (words(&[46, 2060, 2070, 65065]), 0),
        ),
        // BIF of Vd 0xCC, Vn 0xAA, Vm 0xF0 is 0xCA; as BIT, 0xAC.
        (
            3051,
            vec![(Q, 1), (RM, 2)],
            [
                to_bytes([0xCC; 16]),
                to_bytes([0xAA; 16]),
                to_bytes([0xF0; 16]),
            ],
            (to_bytes([0xCA; 16]), 0),
            (to_bytes([0xAC; 16]), 0),
        ),
        // SQABS of -128 saturates to 127; wrapping, 0x80 with no QC.
        (
            3052,
            vec![(Q, 1)],
            [0, bytes(&[-0x80, -5, 7]), 0],
            (bytes(&[0x7F, 5, 7]), QC),
            (bytes(&[-0x80, 5, 7]), 0),
        ),
        // SUQADD of 0xFF onto -100 is 155, saturated to 127; read signed, -1 onto -100.
        (
            3053,
            vec![(Q, 1)],
            [bytes(&[100, -100, 1]), bytes(&[100, 0xFF, 2]), 0],
            (bytes(&[0x7F, 0x7F, 3]), QC),
            (bytes(&[0x7F, -101, 3]), QC),
        ),
        // SADALP onto 10 and -5; without the destination, -3 and 200.
        (
            3054,
            vec![(Q, 1)],
            [halves(&[10, -5]), bytes(&[-1, -2, 100, 100]), 0],
            (halves(&[7, 195]), 0),
            (halves(&[-3, 200]), 0),
        ),
        // CNT; counting the clear bits.
        (
            3055,
            vec![(Q, 1)],
            [0, bytes(&[0xFF, 1, 0, 0xA5]), 0],
            (bytes(&[8, 1, 0, 4]), 0),
            (
                to_bytes([0, 7, 8, 4, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8]),
                0,
            ),
        ),
        // PMULL of doublewords keeps all 128 bits; keeping the low half, 3.
        (
            3056,
            vec![(SIZE, 3), (RM, 2)],
            [0, 0x8000_0000_0000_0001, 0x8000_0000_0000_0003],
            (0x4000_0000_0000_0001_0000_0000_0000_0003, 0),
            (3, 0),
        ),
        // SQRDMLAH: (2 * 16384 * 1 + 2^15) >> 16 = 1; without the rounding constant, 0.
        (
            3057,
            vec![(Q, 1), (SIZE, 1), (RM, 2)],
            [0, halves(&[0x4000]), halves(&[1])],
            (halves(&[1]), 0),
            (0, 0),
        ),
        // SHLL by 8; by 7.
        (
            3058,
            vec![],
            [0, bytes(&[1, 0xFF]), 0],
            (halves(&[0x100, 0xFF00]), 0),
            (halves(&[0x80, 0x7F80]), 0),
        ),
        // FCVTZS with 4 fraction bits (immh:immb 60 of words); with 60 - 32 = 28.
        (
            3059,
            vec![(IMMH_IMMB, 60)],
            [0, to_singles([1.5, -2.75, 0.0, 0.0]), 0],
            (words(&[24, -44]), 0),
            (words(&[402_653_184, -738_197_504]), 0),
        ),
        // BFMLALT takes the odd lanes (2 * 0.5 and 4 * -1 onto 1.0); the even ones are 1 * 3 and 3 * 1.
        (
            3062,
            vec![(Q, 1), (RM, 2)],
            [
                to_singles([1.0; 4]),
                halves(&[one, two, three, four]),
                halves(&[three, half, one, minus_one]),
            ],
            (to_singles([2.0, -3.0, 1.0, 1.0]), 0),
            (to_singles([4.0, 4.0, 1.0, 1.0]), 0),
        ),
        // BFMMLA: rows [1, 2, 3, 4] and [1, 1, 1, 1] by rows [1, 1, 1, 1] and [0.5, 0, 0, 2]; by columns the second
        // matrix's rows are lanes 0, 1, 4, 5 and 2, 3, 6, 7. Onto 100, 200, 300 and 400.
        (
            3063,
            vec![(RM, 2)],
            [
                to_singles([100.0, 200.0, 300.0, 400.0]),
                halves(&[one, two, three, four, one, one, one, one]),
                halves(&[one, one, one, one, half, 0, 0, two]),
            ],
            (to_singles([110.0, 208.5, 304.0, 402.5]), 0),
            (to_singles([104.5, 211.0, 302.5, 404.0]), 0),
        ),
        // FMAXP (scalar) of halves 1.0 and 2.0; with lane 2, 7.5.
        (
            3064,
            vec![],
            [0, halves(&[0x3C00, 0x4000, 0x4780]), 0],
            (0x4000, 0),
            (0x4780, 0),
        ),
    ];
    let mut cases: Vec<_> = cases
        .into_iter()
        .map(|(number, fields, vectors, right, planted_value)| {
            (number, fields, vectors, Vec::new(), right, planted_value)
        })
        .collect();
    // FMLA by single 3 (H 1, L 1) of V2, 8.0; leaving out L gives single 2, 7.0.
    cases.push((
        3041,
        vec![(Q, 1), (ELEMENT_H, 1), (ELEMENT_L, 1), (ELEMENT_RM, 2)],
        [to_singles([1.0; 4]), n, to_singles([5.0, 6.0, 7.0, 8.0])],
        Vec::new(),
        (to_singles([9.0, 17.0, 25.0, 33.0]), 0),
        (to_singles([8.0, 15.0, 22.0, 29.0]), 0),
    ));
    // SMLAL by halfword 7 (H 1, L 1, M 1) of V2, 17; leaving out H gives halfword 3, 13.
    cases.push((
        3009,
        vec![
            (SIZE, 1),
            (ELEMENT_H, 1),
            (ELEMENT_L, 1),
            (ELEMENT_M, 1),
            (ELEMENT_RM, 2),
        ],
        [
            to_lanes(&[100, 200], 32),
            to_lanes(&[-2, 3], 16),
            to_lanes(&[10, 11, -5, 13, 14, 15, 16, 17], 16),
        ],
        Vec::new(),
        (to_lanes(&[100 - 34, 200 + 51], 32), 0),
        (to_lanes(&[100 - 26, 200 + 39], 32), 0),
    ));
    // FMLA by single 1 (L 1) of V18 (M 1, Rm 2), 6.0; leaving out L gives single 0, 5.0. V2 is a decoy.
    cases.push((
        3041,
        vec![(Q, 1), (ELEMENT_L, 1), (ELEMENT_M, 1), (ELEMENT_RM, 2)],
        [to_singles([1.0; 4]), n, to_singles([100.0; 4])],
        vec![(18, to_singles([5.0, 6.0, 7.0, 8.0]))],
        (to_singles([7.0, 13.0, 19.0, 25.0]), 0),
        (to_singles([6.0, 11.0, 16.0, 21.0]), 0),
    ));
    let mut checked = 0;
    for (number, fields, vectors, extra, right, planted_value) in cases {
        let bug = bug(number);
        planted::plant(planted::NONE);
        let registers: Vec<_> = vectors.into_iter().enumerate().chain(extra).collect();
        let unplanted = run(bug.instruction, &fields, &registers);
        planted::plant(number);
        let value = run(bug.instruction, &fields, &registers);
        planted::plant(planted::NONE);
        assert_eq!((unplanted.0, unplanted.1 & QC), right, "{number} unplanted");
        assert_eq!(
            (value.0, value.1 & QC),
            planted_value,
            "{number}: {}",
            bug.what
        );
        checked += 1;
    }
    assert_eq!(checked, 56);
    each_planted_vector_bug_does_what_it_says();
    each_planted_lane_bug_does_what_it_says();
    each_planted_case_bug_does_what_it_says(include_str!("sve_predicate_cases.txt"), 15);
    each_planted_case_bug_does_what_it_says(include_str!("sve_count_cases.txt"), 6);
    each_planted_case_bug_does_what_it_says(include_str!("scalable_integer_cases.txt"), 4);
    each_planted_case_bug_does_what_it_says(include_str!("sve_move_cases.txt"), 4);
    each_planted_case_bug_does_what_it_says(include_str!("scalable_floating_point_cases.txt"), 20);
    each_planted_lacked_encoding_bug_does_what_it_says();
    each_planted_system_register_bug_does_what_it_says();
    each_planted_memory_tagging_bug_does_what_it_says();
    each_planted_structure_bug_does_what_it_says();
}

/// The planted bugs of MRS and MSR (register), each on a word and a processor where it changes the outcome: with no bug
/// planted, what the [register index](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers) gives;
/// with the bug, what its description gives. MRS and MSR through the step relation with the Neoverse V2's choices.
/// Called by the one test, since a plant holds for the whole process.
fn each_planted_system_register_bug_does_what_it_says() {
    use wcontainers_processor_architecture_arm64::system_register::NEOVERSE_V2_SYSTEM_REGISTERS;
    // MRS of (op0, op1, CRn, CRm, op2) into X5, and MSR (register) from X5.
    let mrs = |op0: u32, op1: u32, crn: u32, crm: u32, op2: u32| {
        0xD530_0000 | ((op0 - 2) << 19) | (op1 << 16) | (crn << 12) | (crm << 8) | (op2 << 5) | 5
    };
    let msr = |op0, op1, crn, crm, op2| mrs(op0, op1, crn, crm, op2) & !(1 << 21);
    let mut start: Processor<()> = Processor {
        program_counter: CODE,
        ..ZERO_PROCESSOR
    };
    start.general_purpose_registers[5] = 0xFEDC_BA98_7654_3210;
    start.condition_flags = Nzcv {
        negative: true,
        zero: false,
        carry: true,
        overflow: false,
    };
    start.process_state_controls = (1 << 12) | (1 << 24);
    let read = |word: u32| {
        let mut processor = start.clone();
        let memory: &[MemoryDelta<'_, Arm64<User>>] = &[];
        let stepped = step_word(
            &ChipChoices {
                lacking: &[],
                decided: &[],
                system: Some(NEOVERSE_V2_SYSTEM_REGISTERS),
            },
            &mut processor,
            memory,
            word,
            &[Instruction::Mrs],
            &mut Vec::new(),
        );
        (
            stepped,
            processor.general_purpose_registers[5],
            processor.exception,
        )
    };
    let write = |word: u32| {
        let mut processor = start.clone();
        let memory: &[MemoryDelta<'_, Arm64<User>>] = &[];
        let stepped = step_word(
            &ChipChoices {
                lacking: &[],
                decided: &[],
                system: Some(NEOVERSE_V2_SYSTEM_REGISTERS),
            },
            &mut processor,
            memory,
            word,
            &[Instruction::MsrRegister],
            &mut Vec::new(),
        );
        assert!(stepped, "{word:#010x}");
        (
            match processor.exception {
                Some(exception) => Err(exception),
                None => Ok(()),
            },
            processor.software_thread_id,
            processor.floating_point_status,
            processor.process_state_controls,
        )
    };
    let trapped = |op1, crm| {
        Some(Exception::SystemAccessTrapped(
            wcontainers_processor_architecture_arm64::SystemAccess {
                op0: 3,
                op1,
                crn: 0,
                crm,
                op2: 0,
                rt: 5,
                direction: AccessDirection::Read,
            },
        ))
    };
    let undefined = Some(Exception::UndefinedInstruction);
    // A read: (stepped, X5, exception) with no bug and with the bug.
    let reads = [
        // NZCV: N and C at bits 31 and 29; the bug's at bits 3 and 1.
        (
            428,
            mrs(3, 3, 4, 2, 0),
            (true, 0xA000_0000, None),
            (true, 0xA, None),
        ),
        // SSBS: its own bit 12; the bug's every other control, DIT's bit 24.
        (
            4702,
            mrs(3, 3, 4, 2, 6),
            (true, 1 << 12, None),
            (true, 1 << 24, None),
        ),
        // RNDR on a chip with FEAT_RNG: not stated; the bug's undefined.
        (
            509,
            mrs(3, 3, 2, 4, 0),
            (false, 0xFEDC_BA98_7654_3210, None),
            (true, 0xFEDC_BA98_7654_3210, undefined),
        ),
        // op1 2 of the ID registers' space: undefined; the bug's trapped.
        (
            429,
            mrs(3, 2, 0, 0, 0),
            (true, 0xFEDC_BA98_7654_3210, undefined),
            (true, 0xFEDC_BA98_7654_3210, trapped(2, 0)),
        ),
        // CRm 8 there: undefined; the bug's trapped.
        (
            507,
            mrs(3, 0, 0, 8, 0),
            (true, 0xFEDC_BA98_7654_3210, undefined),
            (true, 0xFEDC_BA98_7654_3210, trapped(0, 8)),
        ),
    ];
    for (number, word, right, planted_value) in reads {
        planted::plant(planted::NONE);
        let unplanted = read(word);
        planted::plant(number);
        let value = read(word);
        planted::plant(planted::NONE);
        assert_eq!(unplanted, right, "{number} unplanted");
        assert_eq!(value, planted_value, "{number}");
    }
    // A write: (result, TPIDR_EL0, FPSR, PSTATE controls) with no bug and with the bug; the controls start as SSBS<12>
    // and DIT<24>, and X5's bit 12 is set and bit 24 clear.
    let controls = (1 << 12) | (1 << 24);
    let writes = [
        // RNDR: undefined; the bug's changing nothing.
        (
            510,
            msr(3, 3, 2, 4, 0),
            (Err(Exception::UndefinedInstruction), 0, 0, controls),
            (Ok(()), 0, 0, controls),
        ),
        // TPIDR_EL0: the whole value; the bug's low word.
        (
            431,
            msr(3, 3, 13, 0, 2),
            (Ok(()), 0xFEDC_BA98_7654_3210, 0, controls),
            (Ok(()), 0x7654_3210, 0, controls),
        ),
        // FPSR: the bits the Neoverse V2 holds, 0xF800_009F; the bug's every bit.
        (
            430,
            msr(3, 3, 4, 4, 1),
            (Ok(()), 0, 0x7000_0010, controls),
            (Ok(()), 0, 0xFEDC_BA98_7654_3210, controls),
        ),
        // DIT from X5: cleared; the bug's changing nothing.
        (
            4703,
            msr(3, 3, 4, 2, 5),
            (Ok(()), 0, 0, 1 << 12),
            (Ok(()), 0, 0, controls),
        ),
        // SSBS from X5, which keeps it set, and from XZR, which clears it: the bug changes neither.
        (
            4703,
            msr(3, 3, 4, 2, 6),
            (Ok(()), 0, 0, controls),
            (Ok(()), 0, 0, controls),
        ),
        (
            4703,
            msr(3, 3, 4, 2, 6) | 31,
            (Ok(()), 0, 0, 1 << 24),
            (Ok(()), 0, 0, 1 << 24),
        ),
    ];
    for (number, word, right, planted_value) in writes {
        planted::plant(planted::NONE);
        let unplanted = write(word);
        planted::plant(number);
        let value = write(word);
        planted::plant(planted::NONE);
        assert_eq!(unplanted, right, "{number} unplanted");
        assert_eq!(value, planted_value, "{number}");
    }
}

/// Planted bugs 508 and 512 of a chip that lacks an encoding, on its fixed bits: with no bug planted, a hint the chip
/// lacks (PACM) completes changing nothing, and any other instruction it lacks (LD64B) is undefined
/// ([HINT](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/HINT--Hint-instruction-),
/// [LD64B](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LD64B--Single-copy-atomic-64-byte-Load-));
/// with the bug, what its description gives. Called by the one test, since a plant holds for the whole process.
fn each_planted_lacked_encoding_bug_does_what_it_says() {
    let step = |instruction: Instruction<Infallible>| {
        let Some(record) = instruction.to_record() else {
            panic!("{instruction:?} is listed")
        };
        let mut processor: Processor<()> = Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        };
        let memory: &[MemoryDelta<'_, Arm64<User>>] = &[];
        let stepped = step_word(
            &ChipChoices {
                lacking: &[record.fixed_bits],
                decided: &[],
                system: None,
            },
            &mut processor,
            memory,
            record.fixed_bits.value,
            &[instruction],
            &mut Vec::new(),
        );
        (stepped, processor)
    };
    let completed = Processor {
        program_counter: CODE + INSTRUCTION_SIZE,
        ..ZERO_PROCESSOR
    };
    let undefined = Processor {
        program_counter: CODE,
        exception: Some(Exception::UndefinedInstruction),
        ..ZERO_PROCESSOR
    };
    let cases = [
        (508, Instruction::Pacm, &completed, &undefined),
        (512, Instruction::Ld64b, &undefined, &completed),
    ];
    for (number, instruction, right, planted_value) in cases {
        let Some(bug) = planted::PLANTED_BUGS
            .iter()
            .find(|bug| bug.number == number)
        else {
            panic!("no planted bug {number}")
        };
        assert_eq!(bug.instruction, instruction, "{number}");
        planted::plant(planted::NONE);
        let unplanted = step(instruction);
        planted::plant(number);
        let value = step(instruction);
        planted::plant(planted::NONE);
        assert_eq!(unplanted, (true, right.clone()), "{number} unplanted");
        assert_eq!(
            value,
            (true, planted_value.clone()),
            "{number}: {}",
            bug.what
        );
    }
}

/// Each planted bug of `simd` (458 to 474), on vectors where it changes the result: Arm's value with no bug planted, the
/// bug's described value with it. Lanes are bytes unless the case says otherwise. Called by the one test, since a plant
/// holds for the whole process.
fn each_planted_vector_bug_does_what_it_says() {
    let bytes = |values: &[i128]| to_lanes(values, 8);
    let counting = |from: i128| bytes(&(from..from + 16).collect::<Vec<_>>());
    let lanes_of = |value: fn(i128) -> i128| bytes(&(0..16).map(value).collect::<Vec<_>>());
    let quad: &[(Field, u32)] = &[(Q, 1), (RM, 2)];
    let cases: Vec<(u32, &[(Field, u32)], [u128; 3], u128, u128)> = vec![
        // ADD of ones and ones: 2 in every lane; the last lane left out stays 0.
        (
            458,
            quad,
            [0, bytes(&[1; 16]), bytes(&[1; 16])],
            bytes(&[2; 16]),
            lanes_of(|lane| if lane == 15 { 0 } else { 2 }),
        ),
        // SUB of 0 to 15 from 10: 10 - i; with the second's lane one on, 10 - (i + 1), and 10 in the last.
        (
            459,
            quad,
            [0, bytes(&[10; 16]), counting(0)],
            lanes_of(|lane| 10 - lane),
            lanes_of(|lane| 10 - (lane + 1) % 16),
        ),
        // CMGT of -128 with 1: false; unsigned, 128 > 1.
        (
            460,
            quad,
            [0, bytes(&[-0x80]), bytes(&[1])],
            0,
            bytes(&[-1]),
        ),
        // UZP2 of 0 to 15 and 16 to 31: the odd elements 1, 3, ..., 31; the other way round 17, ..., 31, 1, ..., 15.
        (
            461,
            quad,
            [0, counting(0), counting(16)],
            lanes_of(|lane| 2 * lane + 1),
            lanes_of(|lane| (2 * lane + 17) % 32),
        ),
        // EOR of 64 bits: the upper half cleared; kept, it is V0's upper half.
        (
            462,
            &[(RM, 2)],
            [
                0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210,
                bytes(&[0x0F; 16]),
                bytes(&[0xF0; 16]),
            ],
            u128::from(u64::MAX),
            0x0123_4567_89AB_CDEF_FFFF_FFFF_FFFF_FFFF,
        ),
        // SSHL right by 2, 2, 1 and 128 of 6, 5, 3 and 6: 1, 1, 1, 0; rounded, 2, 1, 2, 0.
        (
            463,
            quad,
            [0, bytes(&[6, 5, 3, 6]), bytes(&[-2, -2, -1, -0x80])],
            bytes(&[1, 1, 1, 0]),
            bytes(&[2, 1, 2, 0]),
        ),
        // USHL right by 1, 4 and 128 of 0x80, 0xF0 and 0x80: 0x40, 0x0F and 0; arithmetic, 0xC0, 0xFF and 0xFF.
        (
            464,
            quad,
            [0, bytes(&[0x80, 0xF0, 0x80]), bytes(&[-1, -4, -0x80])],
            bytes(&[0x40, 0x0F, 0]),
            bytes(&[0xC0, 0xFF, 0xFF]),
        ),
        // ADDP of 0 to 15 above 16 to 31: lane i is the sum of elements 2i and 2i + 1 of the concatenation, 4i + 1; from
        // the first only, elements 2i and 2i + 1 modulo 16, 4i - 31 from lane 8 on.
        (
            465,
            quad,
            [0, counting(0), counting(16)],
            lanes_of(|lane| 4 * lane + 1),
            lanes_of(|lane| {
                if lane < 8 {
                    4 * lane + 1
                } else {
                    4 * lane - 31
                }
            }),
        ),
        // SMAXP of -128 and 1: 1; unsigned, 128.
        (
            466,
            quad,
            [0, bytes(&[-0x80, 1]), 0],
            bytes(&[1]),
            bytes(&[0x80]),
        ),
        // TRN1 of 0 to 15 and 16 to 31: 0, 16, 2, 18, ...; the second's lane one on, 0, 17, 2, 19, ....
        (
            467,
            quad,
            [0, counting(0), counting(16)],
            lanes_of(|lane| if lane % 2 == 0 { lane } else { 15 + lane }),
            lanes_of(|lane| if lane % 2 == 0 { lane } else { 16 + lane }),
        ),
        // PMUL of 1 by 0x80: 0x80; with 7 bits of the second, 0.
        (
            468,
            quad,
            [0, bytes(&[1]), bytes(&[0x80])],
            bytes(&[0x80]),
            0,
        ),
        // MUL of halfwords 0x0102 by 3: 0x0306; as bytes, 2 by 3.
        (
            469,
            &[(Q, 1), (SIZE, 1), (RM, 2)],
            [0, to_lanes(&[0x0102], 16), to_lanes(&[3], 16)],
            to_lanes(&[0x0306], 16),
            to_lanes(&[6], 16),
        ),
        // URHADD of 3 and 4: (3 + 4 + 1) >> 1 is 4; without rounding, 3.
        (
            470,
            quad,
            [0, bytes(&[3]), bytes(&[4])],
            bytes(&[4]),
            bytes(&[3]),
        ),
        // SABD of -128 and 1: 129; unsigned, 128 - 1.
        (
            471,
            quad,
            [0, bytes(&[-0x80]), bytes(&[1])],
            bytes(&[0x81]),
            bytes(&[0x7F]),
        ),
        // CMTST of 1 with 1 and 1 with 2: ones, then zeros everywhere; inverted, zeros, then ones everywhere.
        (
            472,
            quad,
            [0, bytes(&[1, 1]), bytes(&[1, 2])],
            bytes(&[-1]),
            lanes_of(|lane| if lane == 0 { 0 } else { -1 }),
        ),
        // BIC of 0b1100 and 0b1010: 0b0100; the first inverted, 0b0010.
        (
            473,
            quad,
            [0, bytes(&[0b1100]), bytes(&[0b1010])],
            bytes(&[0b0100]),
            bytes(&[0b0010]),
        ),
        // ZIP2 of 0 to 15 and 16 to 31: 8, 24, 9, 25, ...; a lane low, 7, 23, 8, 24, ....
        (
            474,
            quad,
            [0, counting(0), counting(16)],
            lanes_of(|lane| lane / 2 + if lane % 2 == 0 { 8 } else { 24 }),
            lanes_of(|lane| lane / 2 + if lane % 2 == 0 { 7 } else { 23 }),
        ),
    ];
    let mut checked = 0;
    for (number, fields, vectors, right, planted_value) in cases {
        let Some(bug) = planted::PLANTED_BUGS
            .iter()
            .find(|bug| bug.number == number)
        else {
            panic!("no planted bug {number}")
        };
        let registers: Vec<_> = vectors.into_iter().enumerate().collect();
        planted::plant(planted::NONE);
        let unplanted = run(bug.instruction, fields, &registers);
        planted::plant(number);
        let value = run(bug.instruction, fields, &registers);
        planted::plant(planted::NONE);
        assert_eq!(unplanted, (right, 0), "{number} unplanted");
        assert_eq!(value, (planted_value, 0), "{number}: {}", bug.what);
        checked += 1;
    }
    assert_eq!(checked, 17);
}

/// Each planted bug of the floating-point lanes not cased above, on lanes where it changes the result or FPSR: Arm's
/// with no bug planted (worked out from Arm's shared pseudocode), the bug's described one with it. Called by the one
/// test, since a plant holds for the whole process.
fn each_planted_lane_bug_does_what_it_says() {
    let words = |values: &[i128]| to_lanes(values, 32);
    let halves = |values: &[i128]| to_lanes(values, 16);
    let doublewords = |values: &[i128]| to_lanes(values, 64);
    let quad: &[(Field, u32)] = &[(Q, 1), (RM, 2)];
    let unary: &[(Field, u32)] = &[(Q, 1)];
    let (ioc, ofc, ixc) = (1, 4, 16);
    let (nan, negative_nan, infinity) = (0x7FC0_0000, 0xFFC0_0000, 0x7F80_0000);
    // Singles: 1.0, 2.0, 3.0, -3.0, 3.5, 0.5 and -1.0.
    let (one, two, three, minus_three, three_and_a_half, half, minus_one) = (
        0x3F80_0000,
        0x4000_0000,
        0x4040_0000,
        0xC040_0000,
        0x4060_0000,
        0x3F00_0000,
        0xBF80_0000,
    );
    let cases: Vec<(u32, &[(Field, u32)], [u128; 3], (u128, u64), (u128, u64))> = vec![
        // FMULX of infinity by zero: 2.0; the default NaN.
        (
            3031,
            quad,
            [0, words(&[infinity, one]), words(&[0, one])],
            (words(&[two, one]), 0),
            (words(&[nan, one]), 0),
        ),
        // FRECPS of 1.0 and 1.0: 2 - 1; not negated, 2 + 1.
        (
            3032,
            quad,
            [0, words(&[one; 4]), words(&[one; 4])],
            (words(&[one; 4]), 0),
            (words(&[three; 4]), 0),
        ),
        // FCMGE of a quiet NaN, 1.0, -1.0 and 0 with zero: false, true, false, true, and Invalid Operation; none.
        (
            3033,
            unary,
            [0, words(&[nan, one, minus_one, 0]), 0],
            (words(&[0, -1, 0, -1]), ioc),
            (words(&[0, -1, 0, -1]), 0),
        ),
        // FACGT of -3.0 and 2.0: |-3| > |2|; signed, -3 > 2 is false.
        (
            3034,
            quad,
            [0, words(&[minus_three]), words(&[two])],
            (words(&[-1]), 0),
            (0, 0),
        ),
        // FRECPE of 1.03125: RecipEstimate of 264 is (991 + 1) / 2, 496, so 0.96875; unrounded, 495.
        (
            3035,
            unary,
            [0, words(&[0x3F84_0000; 4]), 0],
            (words(&[0x3F78_0000; 4]), 0),
            (words(&[0x3F77_8000; 4]), 0),
        ),
        // FRSQRTE of 2.0, an odd exponent: 0x3F348000; taken as even, 0x3F7F8000.
        (
            3036,
            unary,
            [0, words(&[two; 4]), 0],
            (words(&[0x3F34_8000; 4]), 0),
            (words(&[0x3F7F_8000; 4]), 0),
        ),
        // FCVTZS of 1e10, 1.5, -1.5 and 0: saturated with Invalid Operation, 1 and -1 inexact; without Invalid Operation.
        (
            3037,
            unary,
            [0, words(&[0x5015_02F9, 0x3FC0_0000, 0xBFC0_0000, 0]), 0],
            (words(&[0x7FFF_FFFF, 1, -1, 0]), ioc | ixc),
            (words(&[0x7FFF_FFFF, 1, -1, 0]), ixc),
        ),
        // SCVTF of halfwords -1 and 1: -1.0 and 1.0; unsigned, 65535 rounds past the largest half to infinity.
        (
            3038,
            unary,
            [0, halves(&[-1, 1]), 0],
            (halves(&[0xBC00, 0x3C00]), 0),
            (halves(&[0x7C00, 0x3C00]), ofc | ixc),
        ),
        // FCVTXN of 1 + 2^-25 and 1.0: to odd, the lowest bit set; without it, 1.0.
        (
            3040,
            &[],
            [
                0,
                doublewords(&[0x3FF0_0000_1000_0000, 0x3FF0_0000_0000_0000]),
                0,
            ],
            (words(&[0x3F80_0001, one]), ixc),
            (words(&[one, one]), ixc),
        ),
        // BFDOT of 1.0 plus 1.0 times 2^-30: to odd, the lowest bit set; toward zero, 1.0.
        (
            3060,
            quad,
            [words(&[one]), halves(&[0x3F80]), halves(&[0x3080])],
            (words(&[0x3F80_0001]), 0),
            (words(&[one]), 0),
        ),
        // BFCVTN of 1.0 + 3 * 2^-9 under round to nearest: 1.0078125; toward zero, 1.0.
        (
            3061,
            &[],
            [0, words(&[0x3F80_C000]), 0],
            (halves(&[0x3F81]), ixc),
            (halves(&[0x3F80]), ixc),
        ),
        // FABD of a negative quiet NaN, minus infinity, -3.0 and 1.0 with 1.0, 1.0, 0.5 and 1.0: the NaN positive,
        // infinity, 3.5 and 0; the NaN keeping its sign.
        (
            3065,
            quad,
            [
                0,
                words(&[negative_nan, 0xFF80_0000, minus_three, one]),
                words(&[one, one, half, one]),
            ],
            (words(&[nan, infinity, three_and_a_half, 0]), 0),
            (words(&[negative_nan, infinity, three_and_a_half, 0]), 0),
        ),
    ];
    let mut checked = 0;
    for (number, fields, vectors, right, planted_value) in cases {
        let bug = bug(number);
        let registers: Vec<_> = vectors.into_iter().enumerate().collect();
        planted::plant(planted::NONE);
        let unplanted = run(bug.instruction, fields, &registers);
        planted::plant(number);
        let value = run(bug.instruction, fields, &registers);
        planted::plant(planted::NONE);
        assert_eq!(unplanted, right, "{number} unplanted");
        assert_eq!(value, planted_value, "{number}: {}", bug.what);
        checked += 1;
    }
    assert_eq!(checked, 12);
}

/// Sets the register a `name=value` token of a case file names.
fn assign(processor: &mut Processor<()>, token: &str) {
    let (name, value) = token.split_once('=').expect("name=value");
    let number = |text: &str| u128::from_str_radix(text, 16).expect("hexadecimal");
    let index = |text: &str| text.parse::<usize>().expect("a register number");
    match name {
        "p" => {
            for (register, value) in value.split(',').enumerate() {
                processor.predicate_registers[register] = number(value) as u16;
            }
        }
        "ffr" => processor.first_fault_register = number(value) as u16,
        "fpcr" => processor.floating_point_control = number(value) as u64,
        "fpsr" => processor.floating_point_status = number(value) as u64,
        "sp" => processor.stack_pointer = number(value) as u64,
        "nzcv" => {
            let flags = number(value);
            processor.condition_flags = Nzcv {
                negative: flags & 8 != 0,
                zero: flags & 4 != 0,
                carry: flags & 2 != 0,
                overflow: flags & 1 != 0,
            };
        }
        _ => match name.split_at(1) {
            ("p", register) => {
                processor.predicate_registers[index(register)] = number(value) as u16
            }
            ("x", register) => {
                processor.general_purpose_registers[index(register)] = number(value) as u64;
            }
            ("z", register) => processor.vector_registers[index(register)] = number(value),
            _ => panic!("no register {name}"),
        },
    }
}

/// Runs the word of a case on its state, by its SVE behavior, or else by the one behavior the instruction is listed
/// with on a chip that has it; gives the processor after.
fn run_case(
    instruction: Instruction<Infallible>,
    word: u32,
    before: &Processor<()>,
) -> Processor<()> {
    let state: ExecutionState<'static, Arm64<User>> = ExecutionState {
        processor: before.clone(),
        memory_mutations: vec![
            MemoryDelta::PermissionAssignment {
                addresses: CODE..CODE + (1 << 12),
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
            MemoryDelta::ValueAssignment {
                start: CODE,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
        ],
    };
    let behavior =
        match wcontainers_processor_architecture_arm64::sve::to_scalable_instruction(instruction) {
            Some(scalable) => PreciseInstruction::Scalable {
                instruction,
                operation: scalable.operation,
                trapped: None,
            },
            None => {
                let behaviors: Vec<PreciseInstruction<Infallible>> =
                    <Arm64<User> as ProcessorArchitecture>::list_known_behaviors(instruction)
                        .filter(|behavior| {
                            !matches!(behavior, PreciseInstruction::Unimplemented(_))
                        })
                        .collect();
                let [behavior] = &behaviors[..] else {
                    panic!("{instruction:?} has {} behaviors", behaviors.len())
                };
                *behavior
            }
        };
    let Ok(after) = behavior.simulate_state(state);
    after.processor.processor
}

/// Each planted bug of a case file (`sve_predicate_cases.txt`: 1001, 1003 to 1015 and 1039; `sve_count_cases.txt`: 1040
/// to 1045; `scalable_integer_cases.txt`: 2047, 2048, 2050 and 2051; `sve_move_cases.txt`: 1046, 1047, 1053 and 1056;
/// `scalable_floating_point_cases.txt`: 2015 to 2031, 2033 and 2034; 2031 at both immediate choices)
/// on the case it gives it: with no bug planted, the state of the case before it, worked out from Arm's
/// pseudocode; with the bug, the state the bug's description gives, worked out by the same transcription with the bug
/// written in. Called by the one test, since a plant holds for the whole process.
fn each_planted_case_bug_does_what_it_says(cases: &str, planted_cases: usize) {
    let lines: Vec<&str> = cases
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let mut checked = 0;
    for (index, line) in lines.iter().enumerate() {
        let [head, before, after] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a case of three parts: {line}")
        };
        let [name, word, number] = head.split(' ').collect::<Vec<_>>()[..] else {
            panic!("instruction, word and bug: {line}")
        };
        let number: u32 = number.parse().expect("a bug number");
        if number == planted::NONE {
            continue;
        }
        let Some(bug) = planted::PLANTED_BUGS
            .iter()
            .find(|bug| bug.number == number)
        else {
            panic!("no planted bug {number}")
        };
        assert_eq!(format!("{:?}", bug.instruction), name, "{number}");
        let [unplanted_head, unplanted_before, right] =
            lines[index - 1].split(" | ").collect::<Vec<_>>()[..]
        else {
            panic!("the unplanted case before {line}")
        };
        assert_eq!(
            (unplanted_head, unplanted_before),
            (format!("{name} {word} 0").as_str(), before),
            "{number}: the case before is the same state unplanted"
        );
        let word = u32::from_str_radix(word, 16).expect("hexadecimal");
        let mut processor = Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        };
        before
            .split(' ')
            .for_each(|token| assign(&mut processor, token));
        let expected = |changes: &str| {
            let mut expected = processor.clone();
            expected.program_counter = CODE + 4;
            changes
                .split(' ')
                .filter(|token| *token != "none")
                .for_each(|token| assign(&mut expected, token));
            expected
        };
        planted::plant(planted::NONE);
        let unplanted = run_case(bug.instruction, word, &processor);
        planted::plant(number);
        let value = run_case(bug.instruction, word, &processor);
        planted::plant(planted::NONE);
        assert_eq!(unplanted, expected(right), "{number} unplanted");
        assert_eq!(value, expected(after), "{number}: {}", bug.what);
        checked += 1;
    }
    assert_eq!(checked, planted_cases);
}

/// Each planted bug of `memory_tagging_cases.txt` (719 to 722) on the case it gives it, run against the data pages of
/// its `pages` line: with no bug planted, the state of the case before it, worked out from Arm's pseudocode; with the
/// bug, the state the bug's description gives, worked out by the same transcription with the bug written in. Called by
/// the one test, since a plant holds for the whole process.
fn each_planted_memory_tagging_bug_does_what_it_says() {
    let mut lines = include_str!("memory_tagging_cases.txt")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let pages: Vec<(u64, DataAccess)> = lines
        .next()
        .and_then(|line| line.strip_prefix("pages "))
        .expect("a pages line")
        .split(' ')
        .map(|page| {
            let (address, access) = page.split_once(':').expect("address:access");
            let access = match access {
                "rw" => DataAccess::ReadWrite,
                "r" => DataAccess::ReadOnly,
                "x" => DataAccess::Forbidden,
                _ => panic!("no access {access}"),
            };
            (
                u64::from_str_radix(address, 16).expect("hexadecimal"),
                access,
            )
        })
        .collect();
    let lines: Vec<&str> = lines.collect();
    let mut checked = 0;
    for (index, line) in lines.iter().enumerate() {
        let [head, before, after] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a case of three parts: {line}")
        };
        let [name, word, choices, number] = head.split(' ').collect::<Vec<_>>()[..] else {
            panic!("instruction, word, choices and bug: {line}")
        };
        let number: u32 = number.parse().expect("a bug number");
        if number == planted::NONE {
            continue;
        }
        let Some(bug) = planted::PLANTED_BUGS
            .iter()
            .find(|bug| bug.number == number)
        else {
            panic!("no planted bug {number}")
        };
        assert_eq!(format!("{:?}", bug.instruction), name, "{number}");
        let [unplanted_head, unplanted_before, right] =
            lines[index - 1].split(" | ").collect::<Vec<_>>()[..]
        else {
            panic!("the unplanted case before {line}")
        };
        assert_eq!(
            (unplanted_head, unplanted_before),
            (format!("{name} {word} {choices} 0").as_str(), before),
            "{number}: the case before is the same state unplanted"
        );
        let behavior = match choices {
            "-" => PreciseInstruction::Documented(
                DocumentedInstruction::new(bug.instruction).expect("documented"),
            ),
            _ => {
                let [stack_pointer, fault_address, across] =
                    choices.split(',').collect::<Vec<_>>()[..]
                else {
                    panic!("three choices: {choices}")
                };
                assert_eq!(across, "across=-", "{number}");
                PreciseInstruction::TagAccess {
                    instruction: TagAccessInstruction::new(bug.instruction).expect("a tag access"),
                    choices: TagAccessChoices {
                        misaligned_stack_pointer: match stack_pointer {
                            "sp=F" => MisalignedStackPointer::Faults,
                            "sp=A" => MisalignedStackPointer::Accesses,
                            _ => panic!("no choice {stack_pointer}"),
                        },
                        across_fault: None,
                        fault_address_tag: match fault_address {
                            "far=K" => FaultAddressTag::KeepsTopByte,
                            "far=C" => FaultAddressTag::ClearsTopNibble,
                            _ => panic!("no choice {fault_address}"),
                        },
                    },
                }
            }
        };
        let word = u32::from_str_radix(word, 16).expect("hexadecimal");
        let mut processor = Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        };
        before
            .split(' ')
            .for_each(|token| assign(&mut processor, token));
        let expected = |changes: &str| {
            let mut expected = processor.clone();
            expected.program_counter = CODE + INSTRUCTION_SIZE;
            for token in changes.split(' ').filter(|token| *token != "none") {
                match token.strip_prefix("abort=") {
                    Some(abort) => {
                        let [status, access, address] = abort.split(',').collect::<Vec<_>>()[..]
                        else {
                            panic!("status, access and address: {token}")
                        };
                        expected.program_counter = CODE;
                        expected.exception = Some(Exception::DataAbort {
                            status: match status {
                                "tl3" => FaultStatus::TranslationFaultLevel3,
                                "align" => FaultStatus::AlignmentFault,
                                _ => panic!("no status {status} in a planted case"),
                            },
                            access: match access {
                                "r" => AccessDirection::Read,
                                "w" => AccessDirection::Write,
                                _ => panic!("no access {access}"),
                            },
                            address: u64::from_str_radix(address, 16).expect("hexadecimal"),
                        });
                    }
                    None => assign(&mut expected, token),
                }
            }
            expected
        };
        let run = || {
            let mut memory = vec![
                MemoryDelta::PermissionAssignment {
                    addresses: CODE..CODE + (1 << 12),
                    permission: PagePermission::Mapped {
                        data_access: DataAccess::ReadOnly,
                        instruction_fetch: InstructionFetch::Allowed,
                    },
                },
                MemoryDelta::ValueAssignment {
                    start: CODE,
                    bytes: Cow::Owned(word.to_le_bytes().to_vec()),
                },
            ];
            for &(page, data_access) in &pages {
                memory.push(MemoryDelta::PermissionAssignment {
                    addresses: page..page + (1 << 12),
                    permission: PagePermission::Mapped {
                        data_access,
                        instruction_fetch: InstructionFetch::Forbidden,
                    },
                });
            }
            let written = memory.len();
            let state: ExecutionState<'static, Arm64<User>> = ExecutionState {
                processor: processor.clone(),
                memory_mutations: memory,
            };
            let Ok(after) = behavior.simulate_state(state);
            assert_eq!(
                after.memory_mutations.len(),
                written,
                "{number}: no planted case writes"
            );
            after.processor.processor
        };
        planted::plant(planted::NONE);
        let unplanted = run();
        planted::plant(number);
        let value = run();
        planted::plant(planted::NONE);
        assert_eq!(unplanted, expected(right), "{number} unplanted");
        assert_eq!(value, expected(after), "{number}: {}", bug.what);
        checked += 1;
    }
    assert_eq!(checked, 4);
}

/// Planted bugs 714 to 717 of the structure loads and stores, on the case `structure_cases.txt` gives each: with no bug
/// planted, the registers and bytes written the case before it gives, worked out from Arm's pseudocode; with the bug,
/// those the bug's description gives, worked out by the same translation with the bug written in. Called by the one
/// test, since a plant holds for the whole process.
fn each_planted_structure_bug_does_what_it_says() {
    let lines: Vec<&str> = include_str!("structure_cases.txt")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("info "))
        .collect();
    let mut checked = 0;
    for (index, line) in lines.iter().enumerate() {
        let [head, before, after] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a case of three parts: {line}")
        };
        let [name, word, choice, number] = head.split(' ').collect::<Vec<_>>()[..] else {
            panic!("instruction, word, choice and bug: {line}")
        };
        let number: u32 = number.parse().expect("a bug number");
        if number == planted::NONE {
            continue;
        }
        let Some(bug) = planted::PLANTED_BUGS
            .iter()
            .find(|bug| bug.number == number)
        else {
            panic!("no planted bug {number}")
        };
        assert_eq!(format!("{:?}", bug.instruction), name, "{number}");
        let [unplanted_head, unplanted_before, right] =
            lines[index - 1].split(" | ").collect::<Vec<_>>()[..]
        else {
            panic!("the unplanted case before {line}")
        };
        assert_eq!(
            (unplanted_head, unplanted_before),
            (format!("{name} {word} {choice} 0").as_str(), before),
            "{number}: the case before is the same state unplanted"
        );
        let word = u32::from_str_radix(word, 16).expect("hexadecimal");
        let hexadecimal = |text: &str| u64::from_str_radix(text, 16).expect("hexadecimal");
        let bytes = |text: &str| -> Vec<u8> {
            (0..text.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hexadecimal"))
                .collect()
        };
        let mut processor = Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        };
        let mut memory = vec![
            MemoryDelta::PermissionAssignment {
                addresses: CODE..CODE + (1 << 12),
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
            MemoryDelta::ValueAssignment {
                start: CODE,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
            MemoryDelta::PermissionAssignment {
                addresses: 0x1_0000..0x1_2000,
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadWrite,
                    instruction_fetch: InstructionFetch::Forbidden,
                },
            },
        ];
        for token in before.split(' ') {
            match token.strip_prefix("m=") {
                Some(given) => {
                    let (start, given) = given.split_once(':').expect("address:bytes");
                    memory.push(MemoryDelta::ValueAssignment {
                        start: hexadecimal(start),
                        bytes: Cow::Owned(bytes(given)),
                    });
                }
                None => assign(&mut processor, &token.replacen('v', "z", 1)),
            }
        }
        // The registers and the bytes written that the after part of a case gives.
        let expected = |changes: &str| {
            let mut expected = processor.clone();
            expected.program_counter = CODE + INSTRUCTION_SIZE;
            let mut written = Vec::new();
            for token in changes.split(' ').filter(|token| *token != "none") {
                match token.strip_prefix("w=") {
                    Some(given) => {
                        let (start, given) = given.split_once(':').expect("address:bytes");
                        written.push((hexadecimal(start), bytes(given)));
                    }
                    None => assign(&mut expected, &token.replacen('v', "z", 1)),
                }
            }
            (expected, written)
        };
        let behavior = Arm64::<User>::list_known_behaviors(bug.instruction)
            .find(|behavior| matches!(behavior, PreciseInstruction::Structure { .. }))
            .expect("a structure behavior");
        let run = || {
            let state: ExecutionState<'static, Arm64<User>> = ExecutionState {
                processor: processor.clone(),
                memory_mutations: memory.clone(),
            };
            let Ok(after) = behavior.simulate_state(state);
            let written: Vec<(u64, Vec<u8>)> = after.memory_mutations[memory.len()..]
                .iter()
                .map(|change| match change {
                    MemoryDelta::ValueAssignment { start, bytes } => (*start, bytes.to_vec()),
                    _ => panic!("{number}: only bytes are written"),
                })
                .collect();
            (after.processor.processor, written)
        };
        planted::plant(planted::NONE);
        let unplanted = run();
        planted::plant(number);
        let value = run();
        planted::plant(planted::NONE);
        assert_eq!(unplanted, expected(right), "{number} unplanted");
        assert_eq!(value, expected(after), "{number}: {}", bug.what);
        checked += 1;
    }
    assert_eq!(checked, 4);
}
