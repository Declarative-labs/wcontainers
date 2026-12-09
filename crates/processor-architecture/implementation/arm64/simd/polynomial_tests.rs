//! PMULL and PMULL2 through the step relation, against a carry-less product written here (shift and exclusive OR, one
//! bit of the first factor at a time, as polynomial multiplication over GF(2) is defined), sharing no code with the
//! model; and against products worked out by hand.

use alloc::vec::Vec;
use core::convert::Infallible;

use wcontainers_processor_architecture::MemoryDelta;

use crate::listing::to_lacking_encodings;
use crate::step::{ChipChoices, simulate_stated, step_word};
use crate::{Arm64, Exception, Instruction, Processor, User, ZERO_PROCESSOR};

const D: u32 = 3;
const N: u32 = 1;
const M: u32 = 2;

/// PMULL's word: Q<30> (PMULL2 where set), size<23:22>, Rm, Rn, Rd.
fn pmull(q: u32, size: u32) -> u32 {
    Instruction::PmullAsimddiffL.to_fixed_bits().value
        | (q << 30)
        | (size << 22)
        | (M << 16)
        | (N << 5)
        | D
}

/// The carry-less product of two values below 2^64: for each set bit i of the first, the second shifted left by i,
/// joined by exclusive OR.
fn carry_less(first: u64, second: u64) -> u128 {
    (0..64)
        .filter(|bit| (first >> bit) & 1 == 1)
        .fold(0, |product, bit| product ^ (u128::from(second) << bit))
}

fn start(n: u128, m: u128) -> Processor<()> {
    let mut processor = ZERO_PROCESSOR;
    for (index, register) in processor.vector_registers.iter_mut().enumerate() {
        *register = 0xA5A5_5A5A_0F0F_F0F0_1234_5678_9ABC_DEF0_u128.rotate_left(11 * index as u32);
    }
    processor.vector_registers[N as usize] = n;
    processor.vector_registers[M as usize] = m;
    processor
}

fn stepped(word: u32, n: u128, m: u128) -> (Option<Result<Option<u64>, Exception>>, Processor<()>) {
    let mut processor = start(n, m);
    let outcome = simulate_stated(Instruction::PmullAsimddiffL, &mut processor, word);
    (outcome, processor)
}

/// A run of 128-bit values from xorshift64.
fn values(count: usize) -> Vec<u128> {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    (0..count)
        .map(|_| (u128::from(next()) << 64) | u128::from(next()))
        .collect()
}

/// PMULL and PMULL2 of bytes (size 00) and of doublewords (size 11), on 400 pairs of sources: each element of the result
/// (16 bits for bytes, 128 for doublewords) is the carry-less product of the elements of the lower half (PMULL) or the
/// upper half (PMULL2) of the sources at its index, the whole register written, nothing else changed.
#[test]
fn every_element_is_the_carry_less_product_of_the_named_halves() {
    let sources = values(800);
    for index in 0..400 {
        let (n, m) = (sources[2 * index], sources[2 * index + 1]);
        for q in 0..2 {
            let half = |value: u128| (value >> (64 * q)) as u64;
            let (first, second) = (half(n), half(m));
            let bytes = (0..8).fold(0, |result, index| {
                let byte = |value: u64| (value >> (8 * index)) & 0xFF;
                result | (carry_less(byte(first), byte(second)) << (16 * index))
            });
            for (size, expected) in [(0, bytes), (3, carry_less(first, second))] {
                let (outcome, after) = stepped(pmull(q, size), n, m);
                assert_eq!(outcome, Some(Ok(None)), "q {q} size {size}");
                let mut expected_after = start(n, m);
                expected_after.vector_registers[D as usize] = expected;
                assert_eq!(after, expected_after, "q {q} size {size} {n:#x} {m:#x}");
            }
        }
    }
}

/// Products worked out by hand: (x + 1)(x + 1) = x^2 + 1, so 3 * 3 is 5; 0xFF * 0xFF is 0x5555 (the square of a
/// polynomial over GF(2) spreads its bits apart); x^63 * x^63 = x^126; and size 01 and 10 are UNDEFINED, changing
/// nothing.
#[test]
fn products_worked_out_by_hand() {
    let (_, after) = stepped(pmull(0, 0), 0x03FF, 0x03FF);
    assert_eq!(after.vector_registers[D as usize], 0x0005_5555);
    let top = 1 << 63;
    let (_, after) = stepped(pmull(1, 3), top << 64, top << 64);
    assert_eq!(after.vector_registers[D as usize], 1 << 126);
    for size in [1, 2] {
        let (outcome, after) = stepped(pmull(0, size), 3, 3);
        assert_eq!(
            (outcome, after),
            (Some(Err(Exception::UndefinedInstruction)), start(3, 3))
        );
    }
}

/// A chip without FEAT_PMULL lacks PMULL of doublewords and only that: through the step relation with the encodings its
/// features leave out, the doubleword form is undefined and the byte form completes; with FEAT_PMULL both complete.
#[test]
fn a_chip_without_feat_pmull_lacks_only_the_doubleword_form() {
    let without: Vec<&str> = ["FEAT_FP", "FEAT_AdvSIMD", "FEAT_AES"].to_vec();
    let with: Vec<&str> = ["FEAT_FP", "FEAT_AdvSIMD", "FEAT_AES", "FEAT_PMULL"].to_vec();
    let memory: &[MemoryDelta<'static, Arm64<User>>] = &[];
    let step = |features: &[&str], word: u32| {
        let lacking = to_lacking_encodings(features);
        let mut processor = start(3, 3);
        let stepped = step_word(
            &ChipChoices {
                lacking: &lacking,
                decided: &[],
                system: None,
            },
            &mut processor,
            memory,
            word,
            &[Instruction::<Infallible>::PmullAsimddiffL],
            &mut Vec::new(),
        );
        (
            stepped,
            processor.exception,
            processor.vector_registers[D as usize],
        )
    };
    assert_eq!(
        step(&without, pmull(0, 3)),
        (
            true,
            Some(Exception::UndefinedInstruction),
            start(3, 3).vector_registers[D as usize]
        )
    );
    assert_eq!(step(&without, pmull(0, 0)), (true, None, 5));
    assert_eq!(step(&with, pmull(0, 3)), (true, None, 5));
    // The chip with the feature lacks one encoding fewer: PMULL of doublewords.
    assert_eq!(
        to_lacking_encodings(&without).len(),
        to_lacking_encodings(&with).len() + 1
    );
}
