//! The lanewise floating-point instructions through the step relation's simulation. Each lane's value is checked against
//! the chip's own IEEE 754 arithmetic (`f32` and `f64`, round to nearest with no flushing, as FPCR zero asks), and the
//! cases that the host cannot give (half precision, flags, NaNs, the decode's choices) against values worked out here by
//! hand from Arm's text. None of it shares code with the model.

use alloc::vec::Vec;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{AH, AHP, DN, FZ, FZ16, IDC, IOC, IXC, OFC};
use crate::step::simulate_stated;
use crate::{Exception, Instruction, Processor, ZERO_PROCESSOR};

/// FPSR.DZC, Divide by Zero's cumulative flag, bit 1:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPSR--Floating-point-Status-Register
const DZC: u64 = 1 << 1;

/// A bit of FPSR no lane raises, which every step keeps.
const KEPT: u64 = 1 << 31;

/// The registers the tests name: d, n, m.
const D: u32 = 3;
const N: u32 = 1;
const M: u32 = 2;

/// The word of a three-registers-of-one-arrangement encoding from its fixed bits: Q<30>, sz<22>, Rm<20:16>, Rn<9:5>,
/// Rd<4:0>.
fn three_same(fixed: u32, q: u32, sz: u32) -> u32 {
    fixed | (q << 30) | (sz << 22) | (M << 16) | (N << 5) | D
}

/// The processor the tests start from: every register holding bits of its own (so that a lane read from a wrong register
/// shows), then the registers given, FPCR as given and FPSR holding `KEPT`.
fn start(registers: &[(u32, u128)], fpcr: u64) -> Processor<()> {
    let mut processor = ZERO_PROCESSOR;
    for (index, register) in processor.vector_registers.iter_mut().enumerate() {
        *register = 0x0F0E_0D0C_0B0A_0908_0706_0504_0302_0100_u128.rotate_left(9 * index as u32);
    }
    for &(number, value) in registers {
        processor.vector_registers[number as usize] = value;
    }
    processor.floating_point_control = fpcr;
    processor.floating_point_status = KEPT;
    processor
}

/// The instruction applied to the word from `start`.
fn stepped(
    instruction: Instruction<Infallible>,
    word: u32,
    registers: &[(u32, u128)],
    fpcr: u64,
) -> (Option<Result<Option<u64>, Exception>>, Processor<()>) {
    let mut processor = start(registers, fpcr);
    let outcome = simulate_stated(instruction, &mut processor, word);
    (outcome, processor)
}

/// The lanes of `esize` bits joined, the first lowest.
fn joined(lanes: &[u64], esize: u32) -> u128 {
    lanes
        .iter()
        .enumerate()
        .map(|(index, lane)| u128::from(*lane) << (index as u32 * esize))
        .sum()
}

/// A run of bit patterns from xorshift64, each a finite value of the format (its exponent not all ones).
struct Finite(u64);

impl Finite {
    fn next(&mut self, esize: u32) -> u64 {
        loop {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            let bits = if esize == 32 {
                self.0 & 0xFFFF_FFFF
            } else {
                self.0
            };
            let exponent = if esize == 32 {
                (bits >> 23) & 0xFF == 0xFF
            } else {
                (bits >> 52) & 0x7FF == 0x7FF
            };
            if !exponent {
                return bits;
            }
        }
    }
}

/// The ten instructions, each with what the host's own arithmetic gives for a lane: `f32` and `f64` operations each
/// round once to nearest, as FPCR zero asks.
const INSTRUCTIONS: [Instruction<Infallible>; 10] = [
    Instruction::FaddVectorRegister,
    Instruction::FsubVectorRegister,
    Instruction::FmulVectorRegister,
    Instruction::FdivVectorRegister,
    Instruction::FmaxVectorRegister,
    Instruction::FminVectorRegister,
    Instruction::FmaxnmVectorRegister,
    Instruction::FminnmVectorRegister,
    Instruction::FmlaVectorRegister,
    Instruction::FmlsVectorRegister,
];

/// The host's value of a lane of (n, m, d) in its own precision; none where it is a NaN, whose bits IEEE 754 leaves to
/// the chip, or where Max and Min meet two zeros, whose order IEEE 754 leaves open. FMLA is FPMulAdd(d, n, m), the
/// exact product added and rounded once, which `mul_add` is; FMLS the same of -n. Without NaNs FMAX and FMAXNM are both
/// IEEE 754's maximum, FMIN and FMINNM its minimum.
macro_rules! host {
    ($instruction:expr, $n:expr, $m:expr, $d:expr) => {{
        let (n, m, d) = ($n, $m, $d);
        let value = match $instruction {
            Instruction::FaddVectorRegister => n + m,
            Instruction::FsubVectorRegister => n - m,
            Instruction::FmulVectorRegister => n * m,
            Instruction::FdivVectorRegister => n / m,
            Instruction::FmaxVectorRegister | Instruction::FmaxnmVectorRegister => n.max(m),
            Instruction::FminVectorRegister | Instruction::FminnmVectorRegister => n.min(m),
            Instruction::FmlaVectorRegister => n.mul_add(m, d),
            _ => (-n).mul_add(m, d),
        };
        let unordered = n == 0.0
            && m == 0.0
            && !matches!(
                $instruction,
                Instruction::FaddVectorRegister
                    | Instruction::FsubVectorRegister
                    | Instruction::FmulVectorRegister
                    | Instruction::FdivVectorRegister
                    | Instruction::FmlaVectorRegister
                    | Instruction::FmlsVectorRegister
            );
        (!value.is_nan() && !unordered).then_some(value)
    }};
}

/// The host's lane of singles or doubles, as `host!` gives it, in the lane's bits.
fn host_lane(
    instruction: Instruction<Infallible>,
    esize: u32,
    n: u64,
    m: u64,
    d: u64,
) -> Option<u64> {
    if esize == 32 {
        let single = |bits: u64| f32::from_bits(bits as u32);
        host!(instruction, single(n), single(m), single(d)).map(|value| u64::from(value.to_bits()))
    } else {
        host!(
            instruction,
            f64::from_bits(n),
            f64::from_bits(m),
            f64::from_bits(d)
        )
        .map(f64::to_bits)
    }
}

/// For each of the ten instructions, of four singles, two singles and two doubles (Q and sz), on 300 vectors of finite
/// values: every lane is the host's IEEE 754 result of that lane's elements, the bits above the vector's are zero, no
/// other register changes, and the step completes.
#[test]
fn every_lane_of_each_instruction_is_the_hosts_ieee_result() {
    let mut values = Finite(0x9E37_79B9_7F4A_7C15);
    let mut checked = 0;
    for instruction in INSTRUCTIONS {
        let fixed = instruction.to_fixed_bits().value;
        for (q, sz) in [(1, 0), (0, 0), (1, 1)] {
            let esize = if sz == 1 { 64 } else { 32 };
            let count = (64 << q) / esize;
            for _ in 0..300 {
                let lanes: [[u64; 4]; 3] =
                    core::array::from_fn(|_| core::array::from_fn(|_| values.next(esize)));
                let expected: Option<Vec<u64>> = (0..count as usize)
                    .map(|lane| {
                        host_lane(
                            instruction,
                            esize,
                            lanes[0][lane],
                            lanes[1][lane],
                            lanes[2][lane],
                        )
                    })
                    .collect();
                let Some(expected) = expected else {
                    continue;
                };
                let word = three_same(fixed, q, sz);
                // Of a vector of 64 bits, the destination's upper half is set, so a result that keeps it shows.
                let above = if q == 0 { u128::MAX << 64 } else { 0 };
                let registers = [
                    (N, joined(&lanes[0][..count as usize], esize)),
                    (M, joined(&lanes[1][..count as usize], esize)),
                    (D, joined(&lanes[2][..count as usize], esize) | above),
                ];
                let (outcome, after) = stepped(instruction, word, &registers, 0);
                let before = start(&registers, 0);
                assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {word:#x}");
                assert_eq!(
                    after.vector_registers[D as usize],
                    joined(&expected, esize),
                    "{instruction:?} {word:#x} {lanes:x?}"
                );
                let mut others = after.clone();
                others.vector_registers[D as usize] = before.vector_registers[D as usize];
                others.floating_point_status = before.floating_point_status;
                assert_eq!(others, before, "{instruction:?}");
                assert_eq!(after.floating_point_status & KEPT, KEPT);
                checked += 1;
            }
        }
    }
    // Most of the 10 * 3 * 300 tries have no NaN lane (a NaN only from 0 / 0 or Max and Min of two zeros), so nearly all
    // are checked.
    assert!(checked > 8_900, "{checked}");
}

/// Four lanes of FDIV (vector) of singles, each raising one flag set, and FPSR after them with every one and its own
/// bit kept: 1 / 0 Divide by Zero, 1 / 3 Inexact, 0 / 0 Invalid Operation and the default NaN, 6 / 3 nothing; and of
/// doubles, the largest double times two (FMUL) Overflow and Inexact, to infinity:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPDiv.3
#[test]
fn each_lane_raises_its_own_flags_into_fpsr() {
    let (one, zero, three, six) = (0x3F80_0000, 0, 0x4040_0000, 0x40C0_0000);
    let word = three_same(Instruction::FdivVectorRegister.to_fixed_bits().value, 1, 0);
    let (outcome, after) = stepped(
        Instruction::FdivVectorRegister,
        word,
        &[
            (N, joined(&[one, one, zero, six], 32)),
            (M, joined(&[zero, three, zero, three], 32)),
        ],
        0,
    );
    assert_eq!(outcome, Some(Ok(None)));
    // Infinity, 1/3 to nearest (0x3EAAAAAB), the default NaN and 2.
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x7F80_0000, 0x3EAA_AAAB, 0x7FC0_0000, 0x4000_0000], 32)
    );
    assert_eq!(after.floating_point_status, KEPT | DZC | IXC | IOC);
    let word = three_same(Instruction::FmulVectorRegister.to_fixed_bits().value, 1, 1);
    let (_, after) = stepped(
        Instruction::FmulVectorRegister,
        word,
        &[
            (
                N,
                joined(&[0x7FEF_FFFF_FFFF_FFFF, 0x3FF0_0000_0000_0000], 64),
            ),
            (
                M,
                joined(&[0x4000_0000_0000_0000, 0x4000_0000_0000_0000], 64),
            ),
        ],
        0,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x7FF0_0000_0000_0000, 0x4000_0000_0000_0000], 64)
    );
    assert_eq!(after.floating_point_status, KEPT | OFC | IXC);
}

/// Eight half-precision lanes, worked out by hand from IEEE 754's binary16 layout (sign, 5 exponent bits biased by 15,
/// 10 fraction bits): FADD 1 + 2 = 3, 65504 + 65504 overflows to infinity, the two smallest denormals add exactly to
/// 2^-23, -0.5 + 0.5 is +0, 1 + 2^-11 ties to even (1), a signaling NaN is made quiet with Invalid Operation, 2 + -1 = 1,
/// and a quiet NaN plus a number is that NaN.
#[test]
fn eight_half_precision_lanes_add_as_binary16_does() {
    let first = [
        0x3C00, 0x7BFF, 0x0001, 0xB800, 0x3C00, 0x7D01, 0x4000, 0x7E05,
    ];
    let second = [
        0x4000, 0x7BFF, 0x0001, 0x3800, 0x1000, 0x3C00, 0xBC00, 0x3C00,
    ];
    let expected = [
        0x4200, 0x7C00, 0x0002, 0x0000, 0x3C00, 0x7F01, 0x3C00, 0x7E05,
    ];
    let word = three_same(
        Instruction::FaddVectorRegister16.to_fixed_bits().value,
        1,
        0,
    );
    let (outcome, after) = stepped(
        Instruction::FaddVectorRegister16,
        word,
        &[(N, joined(&first, 16)), (M, joined(&second, 16))],
        0,
    );
    assert_eq!(outcome, Some(Ok(None)));
    assert_eq!(after.vector_registers[D as usize], joined(&expected, 16));
    assert_eq!(after.floating_point_status, KEPT | OFC | IXC | IOC);
    // Under DN, only the two NaN lanes change, each to the default NaN 0x7E00.
    let (_, after) = stepped(
        Instruction::FaddVectorRegister16,
        word,
        &[(N, joined(&first, 16)), (M, joined(&second, 16))],
        DN,
    );
    let mut with_default = expected;
    with_default[5] = 0x7E00;
    with_default[7] = 0x7E00;
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&with_default, 16)
    );
}

/// FMLA and FMLS of halves: 1 * 2 + 10 = 12 and -(1) * 2 + 10 = 8, the addend the destination's lane, the product's
/// first source negated (FPNeg of element1), never the addend.
#[test]
fn fmls_negates_the_first_source_and_keeps_the_addend() {
    for (instruction, result) in [
        (Instruction::FmlaVectorRegister16, 0x4A00),
        (Instruction::FmlsVectorRegister16, 0x4800),
    ] {
        let word = three_same(instruction.to_fixed_bits().value, 0, 0);
        let (outcome, after) = stepped(
            instruction,
            word,
            &[
                (N, joined(&[0x3C00; 4], 16)),
                (M, joined(&[0x4000; 4], 16)),
                (D, joined(&[0x4900; 4], 16)),
            ],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)));
        assert_eq!(after.vector_registers[D as usize], joined(&[result; 4], 16));
    }
}

/// The decode of doubles in a vector of 64 bits (sz:Q 10) ends as UNDEFINED, changing nothing; FPCR.AH set states no
/// step, changing nothing:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADD--vector---Floating-point-add--vector--
#[test]
fn one_double_is_undefined_and_ah_states_no_step() {
    for instruction in INSTRUCTIONS {
        let fixed = instruction.to_fixed_bits().value;
        let before = start(&[], 0);
        let (outcome, after) = stepped(instruction, three_same(fixed, 0, 1), &[], 0);
        assert_eq!(
            (outcome, after),
            (Some(Err(Exception::UndefinedInstruction)), before.clone())
        );
        let (outcome, after) = stepped(instruction, three_same(fixed, 1, 0), &[], AH);
        let mut with_ah = before;
        with_ah.floating_point_control = AH;
        assert_eq!((outcome, after), (None, with_ah));
    }
}

/// The by-element forms: the second source one element of a register, the same in every lane, named by H:L:M and a
/// 4-bit Rm for halves, H:L and M:Rm for singles, H and M:Rm for doubles (L set UNDEFINED); a scalar form one lane:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLA--by-element---Floating-point-fused-multiply-add-to-accumulator--by-element--
#[test]
fn by_element_takes_one_element_of_the_named_register() {
    // Every element of each source register is its own power of two, so the product names the element it took.
    let power = |exponent: i64, esize: u32| match esize {
        16 => ((exponent + 15) as u64) << 10,
        32 => ((exponent + 127) as u64) << 23,
        _ => ((exponent + 1023) as u64) << 52,
    };
    let by_element = |fixed: u32, q: u32, sz: u32, h: u32, l: u32, m: u32, rm: u32| {
        fixed
            | (q << 30)
            | (sz << 22)
            | (l << 21)
            | (m << 20)
            | (rm << 16)
            | (h << 11)
            | (N << 5)
            | D
    };
    // (instruction, esize, sz, H, L, M, Rm, the register named, the index named)
    let cases: [(
        Instruction<Infallible>,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
    ); 6] = [
        (
            Instruction::FmulVectorRegisterElement16,
            16,
            0,
            1,
            0,
            1,
            7,
            7,
            5,
        ),
        (
            Instruction::FmulVectorRegisterElement16,
            16,
            0,
            0,
            1,
            0,
            2,
            2,
            2,
        ),
        (
            Instruction::FmulVectorRegisterElement,
            32,
            0,
            1,
            1,
            1,
            4,
            20,
            3,
        ),
        (
            Instruction::FmulVectorRegisterElement,
            32,
            0,
            0,
            1,
            0,
            9,
            9,
            1,
        ),
        (
            Instruction::FmulVectorRegisterElement,
            64,
            1,
            1,
            0,
            1,
            2,
            18,
            1,
        ),
        (
            Instruction::FmulVectorRegisterElement,
            64,
            1,
            0,
            0,
            0,
            5,
            5,
            0,
        ),
    ];
    for (instruction, esize, sz, h, l, m, rm, register, index) in cases {
        let count = 128 / esize;
        let sources: Vec<u64> = (0..count)
            .map(|lane| power(i64::from(lane), esize))
            .collect();
        // Vn holds 2^lane in each lane, the register named 2^-(lane + 1), so each product is 2^(lane - index - 1).
        let named: Vec<u64> = (0..count)
            .map(|lane| power(-i64::from(lane) - 1, esize))
            .collect();
        let word = by_element(instruction.to_fixed_bits().value, 1, sz, h, l, m, rm);
        let (outcome, after) = stepped(
            instruction,
            word,
            &[
                (register, joined(&named, esize)),
                (N, joined(&sources, esize)),
            ],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {word:#x}");
        let expected: Vec<u64> = (0..count)
            .map(|lane| power(i64::from(lane) - i64::from(index) - 1, esize))
            .collect();
        assert_eq!(
            after.vector_registers[D as usize],
            joined(&expected, esize),
            "{instruction:?} {word:#x}"
        );
    }
    // Doubles with L set, and doubles in 64 bits, are UNDEFINED.
    let fixed = Instruction::FmlaVectorRegisterElement.to_fixed_bits().value;
    for word in [
        by_element(fixed, 1, 1, 0, 1, 0, 2),
        by_element(fixed, 0, 1, 0, 0, 0, 2),
    ] {
        let (outcome, _) = stepped(Instruction::FmlaVectorRegisterElement, word, &[], 0);
        assert_eq!(
            outcome,
            Some(Err(Exception::UndefinedInstruction)),
            "{word:#x}"
        );
    }
    // FMLA (by element, scalar) of a single: one lane, d = 3 + 2 * 4 = 11, the bits above it zero.
    let fixed = Instruction::FmlaScalarRegisterElement.to_fixed_bits().value;
    let word = by_element(fixed, 1, 0, 0, 1, 0, M);
    let (outcome, after) = stepped(
        Instruction::FmlaScalarRegisterElement,
        word,
        &[
            (N, joined(&[0x4000_0000, 0x4100_0000], 32)),
            (M, joined(&[0x3F80_0000, 0x4080_0000], 32)),
            (
                D,
                joined(&[0x4040_0000, 0x4100_0000, 0x4100_0000, 0x4100_0000], 32),
            ),
        ],
        0,
    );
    assert_eq!(outcome, Some(Ok(None)));
    assert_eq!(after.vector_registers[D as usize], 0x4130_0000);
}

/// FSQRT (vector) of two doubles: 4 to 2 and -1 to the default NaN with Invalid Operation.
#[test]
fn fsqrt_of_each_lane() {
    let fixed = Instruction::FsqrtVectorRegister.to_fixed_bits().value;
    let word = fixed | (1 << 30) | (1 << 22) | (N << 5) | D;
    let (outcome, after) = stepped(
        Instruction::FsqrtVectorRegister,
        word,
        &[(
            N,
            joined(&[0x4010_0000_0000_0000, 0xBFF0_0000_0000_0000], 64),
        )],
        0,
    );
    assert_eq!(outcome, Some(Ok(None)));
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x4000_0000_0000_0000, 0x7FF8_0000_0000_0000], 64)
    );
    assert_eq!(after.floating_point_status, KEPT | IOC);
}

/// FMULX, FABD and the compares of two registers, vector and scalar, of singles and doubles, against the host's IEEE 754
/// arithmetic, on finite values: FMULX is a product rounded once (FPMulX differs from FPMul only for an infinity times a
/// zero), FABD the magnitude of a difference rounded once, and each compare every bit of the lane where the host's
/// comparison holds, else none (FACGE and FACGT of the magnitudes):
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMGE--register---Floating-point-compare-greater-than-or-equal--vector--
#[test]
fn fmulx_fabd_and_the_compares_are_the_hosts_ieee_results_in_each_lane() {
    // (vector instruction, scalar instruction, the host's lane of singles, of doubles, as bits): f32 and f64 round once
    // to nearest; a compare's lane is all ones where it holds.
    type Single = fn(f32, f32) -> u32;
    type Double = fn(f64, f64) -> u64;
    let cases: [(
        Instruction<Infallible>,
        Instruction<Infallible>,
        Single,
        Double,
    ); 7] = [
        (
            Instruction::FmulxVectorRegister,
            Instruction::FmulxScalar,
            |n, m| (n * m).to_bits(),
            |n, m| (n * m).to_bits(),
        ),
        (
            Instruction::FabdVectorRegister,
            Instruction::FabdScalar,
            |n, m| (n - m).abs().to_bits(),
            |n, m| (n - m).abs().to_bits(),
        ),
        (
            Instruction::FcmeqVectorRegister,
            Instruction::FcmeqScalar,
            |n, m| u32::from(n == m).wrapping_neg(),
            |n, m| u64::from(n == m).wrapping_neg(),
        ),
        (
            Instruction::FcmgeVectorRegister,
            Instruction::FcmgeScalar,
            |n, m| u32::from(n >= m).wrapping_neg(),
            |n, m| u64::from(n >= m).wrapping_neg(),
        ),
        (
            Instruction::FcmgtVectorRegister,
            Instruction::FcmgtScalar,
            |n, m| u32::from(n > m).wrapping_neg(),
            |n, m| u64::from(n > m).wrapping_neg(),
        ),
        (
            Instruction::FacgeVectorRegister,
            Instruction::FacgeScalar,
            |n, m| u32::from(n.abs() >= m.abs()).wrapping_neg(),
            |n, m| u64::from(n.abs() >= m.abs()).wrapping_neg(),
        ),
        (
            Instruction::FacgtVectorRegister,
            Instruction::FacgtScalar,
            |n, m| u32::from(n.abs() > m.abs()).wrapping_neg(),
            |n, m| u64::from(n.abs() > m.abs()).wrapping_neg(),
        ),
    ];
    let mut values = Finite(0x2545_F491_4F6C_DD1D);
    let mut checked = 0;
    for (vector, scalar, single, double) in cases {
        for (instruction, q, sz) in [
            (vector, 1, 0),
            (vector, 0, 0),
            (vector, 1, 1),
            (scalar, 1, 0),
            (scalar, 1, 1),
        ] {
            let esize = if sz == 1 { 64 } else { 32 };
            let count = if instruction == scalar {
                1
            } else {
                (64 << q) / esize
            };
            for draw in 0..200 {
                let mut lanes: [[u64; 4]; 2] =
                    core::array::from_fn(|_| core::array::from_fn(|_| values.next(esize)));
                // Every fourth try compares a value with itself and with its negation, so equal values show.
                if draw % 4 == 0 {
                    lanes[1][0] = lanes[0][0];
                    lanes[1][1] = lanes[0][1] ^ (1 << (esize - 1));
                }
                let expected: Vec<u64> = (0..count as usize)
                    .map(|lane| {
                        let (n, m) = (lanes[0][lane], lanes[1][lane]);
                        if esize == 32 {
                            u64::from(single(f32::from_bits(n as u32), f32::from_bits(m as u32)))
                        } else {
                            double(f64::from_bits(n), f64::from_bits(m))
                        }
                    })
                    .collect();
                let word = three_same(instruction.to_fixed_bits().value, q, sz);
                let registers = [
                    (N, joined(&lanes[0][..count as usize], esize)),
                    (M, joined(&lanes[1][..count as usize], esize)),
                    (D, u128::MAX),
                ];
                let (outcome, after) = stepped(instruction, word, &registers, 0);
                assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {word:#x}");
                assert_eq!(
                    after.vector_registers[D as usize],
                    joined(&expected, esize),
                    "{instruction:?} {word:#x} {lanes:x?}"
                );
                let before = start(&registers, 0);
                let mut others = after.clone();
                others.vector_registers[D as usize] = u128::MAX;
                others.floating_point_status = before.floating_point_status;
                assert_eq!(others, before, "{instruction:?}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 7 * 5 * 200);
}

/// The cases the host cannot give, worked out from Arm's text. FMULX: an infinity times a zero is two with the two
/// signs' exclusive or, raising nothing (FPTwo), where FMUL gives the default NaN with Invalid Operation; of halves too
/// (2.0 is 0x4000). FABD: FPAbs clears the sign of a NaN difference too (FPCR.AH clear), and 1 - 3 is 2:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPMulX.3
#[test]
fn fmulx_of_an_infinity_and_a_zero_is_two_and_fabd_clears_a_nans_sign() {
    // Singles: +inf * -0, -0 * -inf, +inf * +0, 3 * 2.
    let (infinity, zero, negative_zero, three, two) =
        (0x7F80_0000, 0, 0x8000_0000, 0x4040_0000, 0x4000_0000);
    let first = [infinity, negative_zero, infinity, three];
    let second = [negative_zero, infinity | 0x8000_0000, zero, two];
    for (instruction, expected, flags) in [
        (
            Instruction::FmulxVectorRegister,
            [0xC000_0000, 0x4000_0000, 0x4000_0000, 0x40C0_0000],
            0,
        ),
        (
            Instruction::FmulVectorRegister,
            [0x7FC0_0000, 0x7FC0_0000, 0x7FC0_0000, 0x40C0_0000],
            IOC,
        ),
    ] {
        let word = three_same(instruction.to_fixed_bits().value, 1, 0);
        let (outcome, after) = stepped(
            instruction,
            word,
            &[(N, joined(&first, 32)), (M, joined(&second, 32))],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        assert_eq!(
            after.vector_registers[D as usize],
            joined(&expected, 32),
            "{instruction:?}"
        );
        assert_eq!(after.floating_point_status, KEPT | flags, "{instruction:?}");
    }
    // Halves: -inf * +0 is -2, 0 * +inf is 2.
    let word = three_same(
        Instruction::FmulxVectorRegister16.to_fixed_bits().value,
        0,
        0,
    );
    let (_, after) = stepped(
        Instruction::FmulxVectorRegister16,
        word,
        &[
            (N, joined(&[0xFC00, 0x0000, 0x3C00, 0x4000], 16)),
            (M, joined(&[0x0000, 0x7C00, 0x3C00, 0x4000], 16)),
        ],
        0,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0xC000, 0x4000, 0x3C00, 0x4400], 16)
    );
    // FABD of singles: a quiet NaN of sign 1 minus 1 is that NaN with its sign cleared; 1 - 3 is 2; a signaling NaN of
    // sign 1 is made quiet, its sign cleared, with Invalid Operation; under DN that lane is the default NaN.
    let word = three_same(Instruction::FabdVectorRegister.to_fixed_bits().value, 1, 0);
    let first = [0xFFC0_0005, 0x3F80_0000, 0xFF80_0003, 0x4040_0000];
    let second = [0x3F80_0000, 0x4040_0000, 0x3F80_0000, 0x4040_0000];
    let (_, after) = stepped(
        Instruction::FabdVectorRegister,
        word,
        &[(N, joined(&first, 32)), (M, joined(&second, 32))],
        0,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x7FC0_0005, 0x4000_0000, 0x7FC0_0003, 0], 32)
    );
    assert_eq!(after.floating_point_status, KEPT | IOC);
    let (_, after) = stepped(
        Instruction::FabdVectorRegister,
        word,
        &[(N, joined(&first, 32)), (M, joined(&second, 32))],
        DN,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x7FC0_0000, 0x4000_0000, 0x7FC0_0000, 0], 32)
    );
}

/// The compares with NaNs, zeros and denormals, worked out from Arm's FPCompareEQ, FPCompareGE and FPCompareGT: a NaN
/// lane is never set; FCMEQ raises Invalid Operation only for a signaling NaN, FCMGE, FCMGT, FACGE and FACGT for a
/// quiet one too; +0 equals -0; under FZ a denormal compares as zero, raising Input Denormal; FACGT compares
/// magnitudes, FCMGT values. The compares with zero: FCMEQ, FCMGE and FCMGT compare the lane with +0, FCMLE and FCMLT
/// compare +0 with it (0 >= x and 0 > x); a scalar form writes one lane and zeroes the rest:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPCompareEQ.3
#[test]
fn the_compares_take_nans_zeros_and_denormals_as_arm_says() {
    const SET: u64 = 0xFFFF_FFFF;
    // Singles: a quiet NaN with 1, +0 with -0, -3 with 2, the denormal 1 with +0.
    let first = [0x7FC0_0000, 0x0000_0000, 0xC040_0000, 0x0000_0001];
    let second = [0x3F80_0000, 0x8000_0000, 0x4000_0000, 0x0000_0000];
    let signaling = [0x7F80_0001, 0x3F80_0000, 0x3F80_0000, 0x3F80_0000];
    // (instruction, lanes without FZ, flags with the quiet NaN, flags with a signaling NaN in lane 0)
    for (instruction, lanes, quiet_flags, signaling_flags) in [
        (Instruction::FcmeqVectorRegister, [0, SET, 0, 0], 0, IOC),
        (Instruction::FcmgeVectorRegister, [0, SET, 0, SET], IOC, IOC),
        (Instruction::FcmgtVectorRegister, [0, 0, 0, SET], IOC, IOC),
        (
            Instruction::FacgeVectorRegister,
            [0, SET, SET, SET],
            IOC,
            IOC,
        ),
        (Instruction::FacgtVectorRegister, [0, 0, SET, SET], IOC, IOC),
    ] {
        let word = three_same(instruction.to_fixed_bits().value, 1, 0);
        let (outcome, after) = stepped(
            instruction,
            word,
            &[(N, joined(&first, 32)), (M, joined(&second, 32))],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        assert_eq!(
            after.vector_registers[D as usize],
            joined(&lanes, 32),
            "{instruction:?}"
        );
        assert_eq!(
            after.floating_point_status,
            KEPT | quiet_flags,
            "{instruction:?}"
        );
        let (_, after) = stepped(
            instruction,
            word,
            &[(N, joined(&signaling, 32)), (M, joined(&second, 32))],
            0,
        );
        assert_eq!(
            after.floating_point_status & IOC,
            signaling_flags,
            "{instruction:?}"
        );
        // Under FZ the denormal is a zero equal to +0, raising Input Denormal.
        let (_, after) = stepped(
            instruction,
            word,
            &[(N, joined(&first, 32)), (M, joined(&second, 32))],
            FZ,
        );
        let equal = matches!(
            instruction,
            Instruction::FcmeqVectorRegister
                | Instruction::FcmgeVectorRegister
                | Instruction::FacgeVectorRegister
        );
        assert_eq!(
            (after.vector_registers[D as usize] >> 96) as u64,
            if equal { SET } else { 0 },
            "{instruction:?}"
        );
        assert_eq!(after.floating_point_status & IDC, IDC, "{instruction:?}");
    }
    // With zero, of four singles -1, -0, 2 and a quiet NaN.
    let source = [0xBF80_0000, 0x8000_0000, 0x4000_0000, 0x7FC0_0000];
    for (instruction, lanes) in [
        (Instruction::FcmeqVectorRegisterZero, [0, SET, 0, 0]),
        (Instruction::FcmgeVectorRegisterZero, [0, SET, SET, 0]),
        (Instruction::FcmgtVectorRegisterZero, [0, 0, SET, 0]),
        (Instruction::FcmleVectorRegisterZero, [SET, SET, 0, 0]),
        (Instruction::FcmltVectorRegisterZero, [SET, 0, 0, 0]),
    ] {
        let word = instruction.to_fixed_bits().value | (1 << 30) | (N << 5) | D;
        let (outcome, after) = stepped(instruction, word, &[(N, joined(&source, 32))], 0);
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        assert_eq!(
            after.vector_registers[D as usize],
            joined(&lanes, 32),
            "{instruction:?}"
        );
    }
    // FCMLE (zero, scalar) of the double -1: one lane set, the rest zero.
    let instruction = Instruction::FcmleScalarRegisterZero;
    let word = instruction.to_fixed_bits().value | (1 << 22) | (N << 5) | D;
    let (_, after) = stepped(
        instruction,
        word,
        &[(N, joined(&[0xBFF0_0000_0000_0000, 0], 64)), (D, u128::MAX)],
        0,
    );
    assert_eq!(after.vector_registers[D as usize], u128::from(u64::MAX));
    // FACGT of halves: |-3| > |2|, a half NaN lane never set.
    let instruction = Instruction::FacgtVectorRegister16;
    let word = three_same(instruction.to_fixed_bits().value, 0, 0);
    let (_, after) = stepped(
        instruction,
        word,
        &[
            (N, joined(&[0xC200, 0x7E00, 0x4000, 0x3C00], 16)),
            (M, joined(&[0x4000, 0x3C00, 0xC200, 0x3C00], 16)),
        ],
        0,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0xFFFF, 0, 0, 0], 16)
    );
}

/// FADDP, FMAXP, FMINP, FMAXNMP and FMINNMP of vectors, of four singles, two singles and two doubles, against the host's
/// IEEE 754 arithmetic on finite values: lane e is the operation of elements 2e and 2e + 1 of `concat = Vm:Vn` (Vn the
/// lower half), rounded once; without NaNs FMAXP and FMAXNMP are IEEE 754's maximum, FMINP and FMINNMP its minimum, two
/// zeros left out (their order is open there):
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADDP--vector---Floating-point-add-pairwise--vector--
#[test]
fn each_pairwise_lane_is_the_hosts_result_of_its_pair_of_the_two_sources() {
    type Pair = fn(f64, f64) -> f64;
    let cases: [(Instruction<Infallible>, Pair, fn(f32, f32) -> f32); 5] = [
        (Instruction::FaddpVectorRegister, |a, b| a + b, |a, b| a + b),
        (Instruction::FmaxpVectorRegister, f64::max, f32::max),
        (Instruction::FminpVectorRegister, f64::min, f32::min),
        (Instruction::FmaxnmpVectorRegister, f64::max, f32::max),
        (Instruction::FminnmpVectorRegister, f64::min, f32::min),
    ];
    let mut values = Finite(0x1234_5678_9ABC_DEF1);
    let mut checked = 0;
    for (instruction, double, single) in cases {
        for (q, sz) in [(1, 0), (0, 0), (1, 1)] {
            let esize = if sz == 1 { 64 } else { 32 };
            let count = (64 << q) / esize;
            for _ in 0..200 {
                let lanes: [[u64; 4]; 2] =
                    core::array::from_fn(|_| core::array::from_fn(|_| values.next(esize)));
                let concat: Vec<u64> = lanes[0][..count as usize]
                    .iter()
                    .chain(&lanes[1][..count as usize])
                    .copied()
                    .collect();
                if concat.iter().all(|bits| bits & !(1 << (esize - 1)) == 0) {
                    continue;
                }
                let expected: Vec<u64> = (0..count as usize)
                    .map(|e| {
                        let (a, b) = (concat[2 * e], concat[2 * e + 1]);
                        if esize == 32 {
                            u64::from(
                                single(f32::from_bits(a as u32), f32::from_bits(b as u32))
                                    .to_bits(),
                            )
                        } else {
                            double(f64::from_bits(a), f64::from_bits(b)).to_bits()
                        }
                    })
                    .collect();
                let word = three_same(instruction.to_fixed_bits().value, q, sz);
                let registers = [
                    (N, joined(&lanes[0][..count as usize], esize)),
                    (M, joined(&lanes[1][..count as usize], esize)),
                    (D, u128::MAX),
                ];
                let (outcome, after) = stepped(instruction, word, &registers, 0);
                assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {word:#x}");
                assert_eq!(
                    after.vector_registers[D as usize],
                    joined(&expected, esize),
                    "{instruction:?} {word:#x} {lanes:x?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 2_950, "{checked}");
    // Doubles in a vector of 64 bits are UNDEFINED.
    let word = three_same(Instruction::FaddpVectorRegister.to_fixed_bits().value, 0, 1);
    let (outcome, _) = stepped(Instruction::FaddpVectorRegister, word, &[], 0);
    assert_eq!(outcome, Some(Err(Exception::UndefinedInstruction)));
}

/// The scalar pairwise forms take the two lowest elements of Vn and write one lane: FADDP of the doubles 1.5 and 2.25 is
/// 3.75, of the halves 1 and 2 is 3 (0x4200); FMAXNMP of a quiet NaN and 1 is 1 (FPMaxNum takes the number); the bits
/// above the lane are zero:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADDP--scalar---Floating-point-add-pair-of-elements--scalar--
#[test]
fn a_scalar_pair_is_the_two_lowest_elements() {
    let single_word = |instruction: Instruction<Infallible>, sz: u32| {
        instruction.to_fixed_bits().value | (sz << 22) | (N << 5) | D
    };
    for (instruction, sz, source, expected) in [
        (
            Instruction::FaddpScalarRegisterP,
            1,
            joined(&[0x3FF8_0000_0000_0000, 0x4002_0000_0000_0000], 64),
            0x400E_0000_0000_0000_u128,
        ),
        (
            Instruction::FaddpScalarRegisterP16,
            0,
            joined(&[0x3C00, 0x4000, 0x7C00, 0x7C00, 0, 0, 0, 0], 16),
            0x4200,
        ),
        (
            Instruction::FmaxnmpScalarRegisterP,
            0,
            joined(&[0x7FC0_0000, 0x3F80_0000, 0x4000_0000, 0x4000_0000], 32),
            0x3F80_0000,
        ),
    ] {
        let (outcome, after) = stepped(
            instruction,
            single_word(instruction, sz),
            &[(N, source), (D, u128::MAX)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        assert_eq!(
            after.vector_registers[D as usize], expected,
            "{instruction:?}"
        );
    }
    // FMAXP of four singles: a pair of two quiet NaNs gives the first (FPMax of element 2e and then 2e + 1), so the
    // order within each pair shows: [a, b, 1, 2] and [3, 4, b, a] give a, 2, 4 and b.
    let (a, b) = (0x7FC0_000A_u64, 0x7FC0_000B_u64);
    let fmaxp = Instruction::FmaxpVectorRegister;
    let (_, after) = stepped(
        fmaxp,
        three_same(fmaxp.to_fixed_bits().value, 1, 0),
        &[
            (N, joined(&[a, b, 0x3F80_0000, 0x4000_0000], 32)),
            (M, joined(&[0x4040_0000, 0x4080_0000, b, a], 32)),
        ],
        0,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[a, 0x4000_0000, 0x4080_0000, b], 32)
    );
}

/// Across the lanes, Arm's Reduce: the operation of the reduction of the lower half and of the upper, down to one
/// element. FMAXV of 1, 5, -2, 3 is 5; FMINNMV of eight halves with a quiet NaN is the least number; and FMAXV of 1, a
/// quiet NaN a, a signaling NaN b and 2 is a with Invalid Operation: FPMax(FPMax(1, a), FPMax(b, 2)) = FPMax(a, b
/// quieted), whose operands are both quiet, so the first is taken (a fold from the left would meet b signaling and give
/// it):
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-vector#impl-shared.Reduce.4
#[test]
fn across_the_lanes_reduces_halves_as_arms_reduce_does() {
    let word = |instruction: Instruction<Infallible>, q: u32| {
        instruction.to_fixed_bits().value | (q << 30) | (N << 5) | D
    };
    let fmaxv = Instruction::FmaxvScalarRegisterV32;
    for (source, expected, flags) in [
        (
            [0x3F80_0000, 0x40A0_0000, 0xC000_0000, 0x4040_0000],
            0x40A0_0000,
            0,
        ),
        (
            [0x3F80_0000, 0x7FC0_000A, 0x7F80_000B, 0x4000_0000],
            0x7FC0_000A,
            IOC,
        ),
    ] {
        let (outcome, after) = stepped(
            fmaxv,
            word(fmaxv, 1),
            &[(N, joined(&source, 32)), (D, u128::MAX)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)));
        assert_eq!(after.vector_registers[D as usize], expected, "{source:x?}");
        assert_eq!(after.floating_point_status, KEPT | flags, "{source:x?}");
    }
    // Halves 3, NaN, -1, 0.5, 2, -4, 7, 1: the least number is -4 (0xC400); of the lower four alone (Q clear) -1.
    let halves = [
        0x4200, 0x7E00, 0xBC00, 0x3800, 0x4000, 0xC400, 0x4700, 0x3C00,
    ];
    let fminnmv = Instruction::FminnmvScalarRegisterV16;
    for (q, expected) in [(1, 0xC400_u128), (0, 0xBC00)] {
        let (outcome, after) = stepped(
            fminnmv,
            word(fminnmv, q),
            &[(N, joined(&halves, 16)), (D, u128::MAX)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)));
        assert_eq!(after.vector_registers[D as usize], expected, "q {q}");
    }
}

/// FCVTL and FCVTN, worked out from IEEE 754's layouts and Arm's FPConvert. FCVTL of halves (sz clear) from the half Q
/// names (FCVTL2 the upper): 1 and -2 exactly, 65504 to 0x477FE000, the denormal 2^-24 to 0x33800000 whatever FZ and FZ16
/// say (FPUnpackCV flushes no half), and a quiet NaN's payload below its quiet bit moved to the top of a single's
/// (0x7E01 to 0x7FC02000). FCVTN of doubles: 1/3 to the nearest single 0x3EAAAAAB and 1e300 to infinity with Overflow
/// and Inexact, into the lower half with the upper zero, or for FCVTN2 into the upper half with the lower kept; of
/// singles to halves under AHP, the alternative format, an infinity to the largest value with Invalid Operation:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPConvert.3
#[test]
fn fcvtl_and_fcvtn_convert_each_lane_as_fpconvert_does() {
    let word = |instruction: Instruction<Infallible>, q: u32, sz: u32| {
        instruction.to_fixed_bits().value | (q << 30) | (sz << 22) | (N << 5) | D
    };
    let halves = joined(&[0x3C00, 0xC000, 0x7BFF, 0x7E01], 16);
    let denormal = joined(&[0x0001, 0x0001, 0x0001, 0x0001], 16);
    let singles = joined(&[0x3F80_0000, 0xC000_0000, 0x477F_E000, 0x7FC0_2000], 32);
    for (q, source) in [
        (0, (denormal << 64) | halves),
        (1, (halves << 64) | denormal),
    ] {
        let (outcome, after) = stepped(
            Instruction::FcvtlVector,
            word(Instruction::FcvtlVector, q, 0),
            &[(N, source)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "q {q}");
        assert_eq!(after.vector_registers[D as usize], singles, "q {q}");
        for fpcr in [0, FZ | FZ16] {
            let (_, after) = stepped(
                Instruction::FcvtlVector,
                word(Instruction::FcvtlVector, 1 - q, 0),
                &[(N, source)],
                fpcr,
            );
            assert_eq!(
                after.vector_registers[D as usize],
                joined(&[0x3380_0000; 4], 32),
                "q {q} fpcr {fpcr:#x}"
            );
            assert_eq!(after.floating_point_status, KEPT, "q {q} fpcr {fpcr:#x}");
        }
    }
    let doubles = joined(&[0x3FD5_5555_5555_5555, 0x7E37_E43C_8800_759C], 64);
    let narrowed = 0x7F80_0000_3EAA_AAAB_u128;
    let kept = 0x0123_4567_89AB_CDEF_u128;
    for (q, expected) in [(0, narrowed), (1, (narrowed << 64) | kept)] {
        let (outcome, after) = stepped(
            Instruction::FcvtnVectorRegister,
            word(Instruction::FcvtnVectorRegister, q, 1),
            &[(N, doubles), (D, (u128::MAX << 64) | kept)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "q {q}");
        assert_eq!(after.vector_registers[D as usize], expected, "q {q}");
        assert_eq!(after.floating_point_status, KEPT | OFC | IXC, "q {q}");
    }
    // Singles 1, infinity, -infinity and 0.5 to halves under AHP: 0x3C00, 0x7FFF, 0xFFFF and 0x3800.
    let (_, after) = stepped(
        Instruction::FcvtnVectorRegister,
        word(Instruction::FcvtnVectorRegister, 0, 0),
        &[(
            N,
            joined(&[0x3F80_0000, 0x7F80_0000, 0xFF80_0000, 0x3F00_0000], 32),
        )],
        AHP,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x3C00, 0x7FFF, 0xFFFF, 0x3800], 16)
    );
    assert_eq!(after.floating_point_status, KEPT | IOC);
}

/// The vector conversions to an integer as wide as the lane (FCVTNS, FCVTNU, FCVTPS, FCVTPU, FCVTMS, FCVTMU, FCVTZS,
/// FCVTZU, FCVTAS, FCVTAU) and from one (SCVTF, UCVTF), of singles and doubles, in each lane against the host: the
/// value rounded to an integral one as the instruction names (ties to even, toward plus infinity, toward minus
/// infinity, toward zero, ties away) and saturated as Rust's `as` saturates, a NaN zero; FPSR's IOC where the lane is
/// a NaN or saturates, else IXC where the rounding was inexact; and Rust's integer to float `as`, which rounds to
/// nearest with ties to even as FPCR zero asks, IXC where inexact:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTZS--vector--integer---Floating-point-convert-to-signed-integer--rounding-toward-zero--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SCVTF--vector--integer---Signed-integer-convert-to-floating-point--vector--
#[test]
fn vector_conversions_to_and_from_integers_are_the_hosts_in_each_lane() {
    use Instruction as I;
    type Round = fn(f64) -> f64;
    let to_integer: [(Instruction<Infallible>, u32, bool, Round); 10] = [
        (
            I::FcvtnsVectorRegister,
            0x0e21_a800,
            false,
            f64::round_ties_even,
        ),
        (
            I::FcvtnuVectorRegister,
            0x2e21_a800,
            true,
            f64::round_ties_even,
        ),
        (I::FcvtpsVectorRegister, 0x0ea1_a800, false, f64::ceil),
        (I::FcvtpuVectorRegister, 0x2ea1_a800, true, f64::ceil),
        (I::FcvtmsVectorRegister, 0x0e21_b800, false, f64::floor),
        (I::FcvtmuVectorRegister, 0x2e21_b800, true, f64::floor),
        (I::FcvtzsVectorRegister, 0x0ea1_b800, false, f64::trunc),
        (I::FcvtzuVectorRegister, 0x2ea1_b800, true, f64::trunc),
        (I::FcvtasVectorRegister, 0x0e21_c800, false, f64::round),
        (I::FcvtauVectorRegister, 0x2e21_c800, true, f64::round),
    ];
    let values = [
        1.5,
        -2.5,
        2.5,
        -0.4,
        0.0,
        7.0,
        3.0e9,
        -3.0e9,
        1.0e19,
        -1.0e19,
        4.0e20,
        f64::NAN,
    ];
    let mut checked = 0;
    for (instruction, fixed, unsigned, round) in to_integer {
        for double in [false, true] {
            let (esize, lanes) = if double { (64, 2) } else { (32, 4) };
            for chunk in values.chunks(lanes) {
                let bits: Vec<u64> = chunk
                    .iter()
                    .map(|&x| {
                        if double {
                            x.to_bits()
                        } else {
                            u64::from((x as f32).to_bits())
                        }
                    })
                    .collect();
                let (minimum, maximum): (f64, f64) = match (unsigned, double) {
                    (true, false) => (0.0, f64::from(u32::MAX)),
                    (true, true) => (0.0, u64::MAX as f64),
                    (false, false) => (f64::from(i32::MIN), f64::from(i32::MAX)),
                    (false, true) => (i64::MIN as f64, i64::MAX as f64),
                };
                let mut flags = 0;
                let expected: Vec<u64> = chunk
                    .iter()
                    .map(|&x| {
                        let x = if double { x } else { f64::from(x as f32) };
                        let rounded = round(x);
                        // A double rounded to an integer of 64 bits saturates from 2^63 (2^64 unsigned) on.
                        let saturated = x.is_nan()
                            || rounded < minimum
                            || rounded > maximum
                            || (double && rounded >= maximum);
                        if saturated {
                            flags |= IOC;
                        } else if rounded != x {
                            flags |= IXC;
                        }
                        match (unsigned, double) {
                            (true, false) => u64::from(rounded as u32),
                            (true, true) => rounded as u64,
                            (false, false) => u64::from((rounded as i32) as u32),
                            (false, true) => (rounded as i64) as u64,
                        }
                    })
                    .collect();
                if chunk.len() < lanes {
                    continue;
                }
                let word = fixed | (1 << 30) | (u32::from(double) << 22) | (N << 5) | D;
                let (outcome, after) = stepped(instruction, word, &[(N, joined(&bits, esize))], 0);
                assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {chunk:?}");
                assert_eq!(
                    after.vector_registers[D as usize],
                    joined(&expected, esize),
                    "{instruction:?} {chunk:?}"
                );
                assert_eq!(
                    after.floating_point_status,
                    KEPT | flags,
                    "{instruction:?} {chunk:?}"
                );
                checked += 1;
            }
        }
    }
    let from_integer = [
        (I::ScvtfVectorRegister, 0x0e21_d800, false),
        (I::UcvtfVectorRegister, 0x2e21_d800, true),
    ];
    let integers: [u64; 8] = [
        0,
        1,
        0xFFFF_FFFF_FFFF_FFFF,
        0x8000_0000_0000_0001,
        0x0000_0001_0000_0001,
        0x7FFF_FFFF,
        0x8000_0001,
        0x1234_5678_9ABC_DEF1,
    ];
    for (instruction, fixed, unsigned) in from_integer {
        for double in [false, true] {
            let (esize, lanes) = if double { (64, 2) } else { (32, 4) };
            for chunk in integers.chunks(lanes) {
                let source: Vec<u64> = chunk
                    .iter()
                    .map(|&value| if double { value } else { value & 0xFFFF_FFFF })
                    .collect();
                let mut flags = 0;
                let expected: Vec<u64> = source
                    .iter()
                    .map(|&value| {
                        let (bits, exact) = match (unsigned, double) {
                            (true, false) => {
                                let r = value as u32 as f32;
                                (u64::from(r.to_bits()), f64::from(r) == value as u32 as f64)
                            }
                            (false, false) => {
                                let r = value as u32 as i32 as f32;
                                (
                                    u64::from(r.to_bits()),
                                    f64::from(r) == f64::from(value as u32 as i32),
                                )
                            }
                            (true, true) => {
                                let r = value as f64;
                                (r.to_bits(), r as i128 == i128::from(value))
                            }
                            (false, true) => {
                                let r = value as i64 as f64;
                                (r.to_bits(), r as i128 == i128::from(value as i64))
                            }
                        };
                        if !exact {
                            flags |= IXC;
                        }
                        bits
                    })
                    .collect();
                let word = fixed | (1 << 30) | (u32::from(double) << 22) | (N << 5) | D;
                let (outcome, after) =
                    stepped(instruction, word, &[(N, joined(&source, esize))], 0);
                assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {chunk:x?}");
                assert_eq!(
                    after.vector_registers[D as usize],
                    joined(&expected, esize),
                    "{instruction:?} {chunk:x?}"
                );
                assert_eq!(
                    after.floating_point_status,
                    KEPT | flags,
                    "{instruction:?} {chunk:x?}"
                );
                checked += 1;
            }
        }
    }
    // Ten conversions to an integer of 12 values, 3 chunks of four singles and 6 of two doubles; two from one of 8
    // integers, 2 chunks of four and 4 of two.
    assert_eq!(checked, 10 * (3 + 6) + 2 * (2 + 4));
}

/// Two values the recording alone checked before, stated here from Arm's text. FMULX of an infinity and a denormal that
/// FZ flushes: FPUnpack gives the denormal as a zero and raises Input Denormal, then FPMulX gives two with the signs'
/// exclusive or, so the lane is two and IDC is set. FABD of two quiet NaNs: FPProcessNaNs gives the first operand's
/// NaN (FPSub(op1, op2) with op1 from Vn), and FPAbs clears its sign; with the sources swapped, the other's:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPUnpackBase.4
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.FPProcessNaNs.6
#[test]
fn fmulx_of_an_infinity_and_a_flushed_denormal_and_fabd_of_two_nans() {
    // Singles: +inf * the smallest denormal, and -inf * the largest one; under FZ each is 2 with the signs' exclusive
    // or and Input Denormal.
    let word = three_same(Instruction::FmulxVectorRegister.to_fixed_bits().value, 1, 0);
    let first = [0x7F80_0000, 0xFF80_0000, 0x7F80_0000, 0x4040_0000];
    let second = [0x0000_0001, 0x007F_FFFF, 0x8000_0001, 0x4000_0000];
    let (outcome, after) = stepped(
        Instruction::FmulxVectorRegister,
        word,
        &[(N, joined(&first, 32)), (M, joined(&second, 32))],
        FZ,
    );
    assert_eq!(outcome, Some(Ok(None)));
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x4000_0000, 0xC000_0000, 0xC000_0000, 0x40C0_0000], 32)
    );
    assert_eq!(after.floating_point_status, KEPT | IDC);
    // Without FZ a denormal is no zero: infinity times it is infinity, and nothing is raised.
    let (_, after) = stepped(
        Instruction::FmulxVectorRegister,
        word,
        &[(N, joined(&first, 32)), (M, joined(&second, 32))],
        0,
    );
    assert_eq!(
        after.vector_registers[D as usize],
        joined(&[0x7F80_0000, 0xFF80_0000, 0xFF80_0000, 0x40C0_0000], 32)
    );
    assert_eq!(after.floating_point_status, KEPT);
    // FABD of two quiet NaNs of sign 1: Vn's NaN, its sign cleared; Vn and Vm swapped, the other's.
    let word = three_same(Instruction::FabdVectorRegister.to_fixed_bits().value, 1, 0);
    let (nan_a, nan_b) = (0xFFC0_0011_u64, 0xFFC0_0022_u64);
    for (first, second, expected) in [(nan_a, nan_b, 0x7FC0_0011), (nan_b, nan_a, 0x7FC0_0022)] {
        let (_, after) = stepped(
            Instruction::FabdVectorRegister,
            word,
            &[(N, joined(&[first; 4], 32)), (M, joined(&[second; 4], 32))],
            0,
        );
        assert_eq!(
            after.vector_registers[D as usize],
            joined(&[expected; 4], 32)
        );
        assert_eq!(after.floating_point_status, KEPT);
    }
}

/// FCVTZS, FCVTZU, SCVTF and UCVTF by an immediate (fixed point), vector and scalar, of singles and doubles, against the
/// host: esize from immh's highest set bit (01xx single, 1xxx double) and `fracbits = 2 * esize - UInt(immh:immb)`;
/// FCVTZS and FCVTZU give each lane times `2^fracbits` rounded toward zero and saturated as Rust's `as` saturates, and
/// SCVTF and UCVTF each lane's integer over `2^fracbits`, which the host's `as` rounds once to the nearest (the scaling
/// by a power of two is exact). Half precision by hand: FCVTZS of 1.5 and -1.5 with 1 and 2 fraction bits is 3 and -6,
/// SCVTF of 3 with 1 fraction bit 1.5. And the decode's UNDEFINED cases, which change nothing: immh 0001 (an esize of 8),
/// and a 64-bit vector of doubles:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTZS--vector--fixed-point---Floating-point-convert-to-signed-fixed-point--rounding-toward-zero--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SCVTF--vector--fixed-point---Signed-fixed-point-convert-to-floating-point--vector--
#[test]
fn conversions_to_and_from_fixed_point_by_an_immediate_are_the_hosts() {
    use Instruction as I;
    let word = |instruction: Instruction<Infallible>, q: u32, immediate: u32| {
        let fixed = instruction.to_fixed_bits();
        fixed.value | (((q << 30) | (immediate << 16)) & !fixed.mask) | (N << 5) | D
    };
    // The host's lane of `bits` bits for the instruction and the fraction bits.
    let host = |instruction: Instruction<Infallible>, bits: u32, lane: u64, fraction: u32| -> u64 {
        let scale = 2f64.powi(fraction as i32);
        let to = matches!(
            instruction,
            I::FcvtzsVectorImmediateImmediate
                | I::FcvtzsScalarImmediate
                | I::FcvtzuVectorImmediateImmediate
                | I::FcvtzuScalarImmediate
        );
        let unsigned = matches!(
            instruction,
            I::FcvtzuVectorImmediateImmediate
                | I::FcvtzuScalarImmediate
                | I::UcvtfVectorImmediateImmediate
                | I::UcvtfScalarImmediate
        );
        match (bits, to, unsigned) {
            (32, true, false) => {
                u64::from((f64::from(f32::from_bits(lane as u32)) * scale) as i32 as u32)
            }
            (32, true, true) => u64::from((f64::from(f32::from_bits(lane as u32)) * scale) as u32),
            (32, false, false) => {
                u64::from(((f64::from(lane as u32 as i32) / scale) as f32).to_bits())
            }
            (32, false, true) => u64::from(((f64::from(lane as u32) / scale) as f32).to_bits()),
            (_, true, false) => (f64::from_bits(lane) * scale) as i64 as u64,
            (_, true, true) => (f64::from_bits(lane) * scale) as u64,
            (_, false, false) => ((lane as i64 as f64) / scale).to_bits(),
            (_, false, true) => ((lane as f64) / scale).to_bits(),
        }
    };
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut checked = 0;
    for (instruction, scalar) in [
        (I::FcvtzsVectorImmediateImmediate, false),
        (I::FcvtzuVectorImmediateImmediate, false),
        (I::ScvtfVectorImmediateImmediate, false),
        (I::UcvtfVectorImmediateImmediate, false),
        (I::FcvtzsScalarImmediate, true),
        (I::FcvtzuScalarImmediate, true),
        (I::ScvtfScalarImmediate, true),
        (I::UcvtfScalarImmediate, true),
    ] {
        let to = matches!(
            instruction,
            I::FcvtzsVectorImmediateImmediate
                | I::FcvtzsScalarImmediate
                | I::FcvtzuVectorImmediateImmediate
                | I::FcvtzuScalarImmediate
        );
        for (bits, q) in [(32u32, 1u32), (32, 0), (64, 1)] {
            for fraction in [1, bits / 2, bits] {
                let count = if scalar { 1 } else { (64 << q) / bits as usize };
                for _ in 0..40 {
                    // A float lane holds a value whose scaled magnitude the integer mostly holds; an integer lane any bits.
                    let lanes: [u64; 4] = core::array::from_fn(|_| {
                        let random = next();
                        if !to {
                            random >> (64 - bits)
                        } else if bits == 32 {
                            let exponent = 127 + (random % 40) as u32 - fraction.min(30);
                            u64::from((random as u32 & 0x807F_FFFF) | (exponent << 23))
                        } else {
                            let exponent = 1023 + (random % 72) - u64::from(fraction.min(60));
                            (random & 0x800F_FFFF_FFFF_FFFF) | (exponent << 52)
                        }
                    });
                    let expected: [u64; 4] =
                        core::array::from_fn(|lane| host(instruction, bits, lanes[lane], fraction));
                    let (outcome, after) = stepped(
                        instruction,
                        word(instruction, q, 2 * bits - fraction),
                        &[(N, joined(&lanes[..count], bits))],
                        0,
                    );
                    assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {bits} {fraction}");
                    assert_eq!(
                        after.vector_registers[D as usize],
                        joined(&expected[..count], bits),
                        "{instruction:?} {bits} q {q} fraction {fraction} {lanes:x?}"
                    );
                    checked += 1;
                }
            }
        }
        // immh 0001, of both forms, and immh 1xxx of a 64-bit vector are UNDEFINED.
        for (q, immediate) in [(1, 0b000_1011), (0, 0b100_0001)] {
            if scalar && q == 0 {
                continue;
            }
            let at = word(instruction, q, immediate);
            let (outcome, after) = stepped(instruction, at, &[(N, 0x3F80_0000)], 0);
            assert_eq!(
                outcome,
                Some(Err(Exception::UndefinedInstruction)),
                "{instruction:?} {at:#x}"
            );
            assert_eq!(
                after,
                start(&[(N, 0x3F80_0000)], 0),
                "{instruction:?} {at:#x}"
            );
            checked += 1;
        }
    }
    // Half precision (immh 001x).
    for (instruction, fraction, lane, expected) in [
        (I::FcvtzsScalarImmediate, 1, 0x3E00, 3),
        (I::FcvtzsScalarImmediate, 2, 0xBE00, 0xFFFA),
        (I::ScvtfScalarImmediate, 1, 3, 0x3E00),
    ] {
        let (outcome, after) = stepped(
            instruction,
            word(instruction, 1, 32 - fraction),
            &[(N, lane)],
            0,
        );
        assert_eq!(outcome, Some(Ok(None)), "{instruction:?}");
        assert_eq!(
            after.vector_registers[D as usize], expected,
            "{instruction:?} {lane:#x}"
        );
        checked += 1;
    }
    // 8 instructions with 3 shapes (scalars repeat one), 3 fraction counts and 40 vectors; 12 UNDEFINED words (two of
    // each vector form, one of each scalar one); 3 halves.
    assert_eq!(checked, 8 * 3 * 3 * 40 + 4 * 2 + 4 + 3);
}
