//! The lanewise floating-point instructions through the step relation's simulation. Each lane's value is checked against
//! the chip's own IEEE 754 arithmetic (`f32` and `f64`, round to nearest with no flushing, as FPCR zero asks), and the
//! cases that the host cannot give (half precision, flags, NaNs, the decode's choices) against values worked out here by
//! hand from Arm's text. None of it shares code with the model.

use alloc::vec::Vec;
use core::convert::Infallible;

use crate::floating_point::documented_bits::{AH, DN, IOC, IXC, OFC};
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
