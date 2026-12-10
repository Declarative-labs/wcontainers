//! SADDL, UADDL, SSUBL, USUBL, SADDW, UADDW, SSUBW and USUBW, with their second forms, through the step relation's
//! simulation, against each element worked out here from Arm's description with Rust's own integer arithmetic, sharing
//! nothing with the model.

use core::convert::Infallible;

use crate::step::simulate_stated;
use crate::{Exception, Instruction, ZERO_PROCESSOR};

/// The registers the tests name: d, n, m.
const D: u32 = 3;
const N: u32 = 1;
const M: u32 = 2;

/// Element `index` of `bits` bits, the lowest first.
fn element(vector: u128, index: u32, bits: u32) -> u128 {
    (vector >> (index * bits)) & ((1u128 << bits) - 1)
}

/// The element as an unsigned or a two's complement signed integer of `bits` bits.
fn integer(value: u128, bits: u32, unsigned: bool) -> i128 {
    if unsigned {
        value as i128
    } else {
        ((value << (128 - bits)) as i128) >> (128 - bits)
    }
}

/// Bits from xorshift64, two at a time for a whole register.
struct Bits(u64);

impl Bits {
    fn next(&mut self) -> u128 {
        let mut half = || {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        };
        (u128::from(half()) << 64) | u128::from(half())
    }
}

/// For each of the eight instructions, of each size (bytes, halfwords, words) and both halves (Q), on 200 register
/// sets: `V[d]` holds each element of the lower or upper half of `V[m]` (of `esize` bits) added to or taken from the
/// element of the same half of `V[n]` (the long forms) or of all of `V[n]` at twice the size (the wide forms), both
/// read signed for SADD and SSUB and unsigned for UADD and USUB, kept to twice `esize` bits; no other register changes;
/// size 11 is UNDEFINED and changes nothing:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SSUBW--SSUBW2--Signed-subtract-wide-
#[test]
fn each_element_is_the_sum_or_difference_arm_describes() {
    use Instruction as I;
    // Each instruction with (wide, subtract, unsigned).
    let instructions: [(Instruction<Infallible>, bool, bool, bool); 8] = [
        (I::Saddl, false, false, false),
        (I::Uaddl, false, false, true),
        (I::Ssubl, false, true, false),
        (I::Usubl, false, true, true),
        (I::Saddw, true, false, false),
        (I::Uaddw, true, false, true),
        (I::Ssubw, true, true, false),
        (I::Usubw, true, true, true),
    ];
    let mut bits = Bits(0x9E37_79B9_7F4A_7C15);
    let mut checked = 0;
    for (instruction, wide, subtract, unsigned) in instructions {
        let fixed = instruction.to_fixed_bits().value;
        for q in 0..2u32 {
            for size in 0..4u32 {
                let word = fixed | (q << 30) | (size << 22) | (M << 16) | (N << 5) | D;
                for _ in 0..200 {
                    let mut start = ZERO_PROCESSOR;
                    for register in start.vector_registers.iter_mut() {
                        *register = bits.next();
                    }
                    let mut after = start.clone();
                    let outcome = simulate_stated(instruction, &mut after, word);
                    if size == 3 {
                        assert_eq!(
                            outcome,
                            Some(Err(Exception::UndefinedInstruction)),
                            "{instruction:?}"
                        );
                        assert_eq!(after, start, "{instruction:?}");
                        continue;
                    }
                    let esize = 8 << size;
                    let (n, m) = (
                        start.vector_registers[N as usize],
                        start.vector_registers[M as usize],
                    );
                    let half = |vector: u128| (vector >> (64 * q)) & u128::from(u64::MAX);
                    let expected = (0..64 / esize).fold(0u128, |result, index| {
                        let first = if wide {
                            integer(element(n, index, 2 * esize), 2 * esize, unsigned)
                        } else {
                            integer(element(half(n), index, esize), esize, unsigned)
                        };
                        let second = integer(element(half(m), index, esize), esize, unsigned);
                        let value = if subtract {
                            first - second
                        } else {
                            first + second
                        };
                        let kept = (value as u128) & ((1u128 << (2 * esize)) - 1);
                        result | (kept << (index * 2 * esize))
                    });
                    assert_eq!(outcome, Some(Ok(None)), "{instruction:?} {word:#x}");
                    let mut others = start.clone();
                    others.vector_registers[D as usize] = expected;
                    assert_eq!(after, others, "{instruction:?} {word:#x} {n:x} {m:x}");
                    checked += 1;
                }
            }
        }
    }
    // 8 instructions, 2 halves, 3 sizes, 200 register sets each.
    assert_eq!(checked, 8 * 2 * 3 * 200);
}
