//! FMOV of a register's bits, between the floating-point and general-purpose registers too, to and from a vector
//! register's upper doubleword, and of an immediate, as Arm's pseudocode gives them
//! ([FMOV (general)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMOV--general---Floating-point-move-to-or-from-general-purpose-register-without-conversion-),
//! [FMOV (register)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMOV--register---Floating-point-move-register-without-conversion-)
//! and [FMOV (scalar, immediate)](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMOV--scalar--immediate---Floating-point-move-immediate--scalar--)).
//! None of them reads FPCR or raises a floating-point exception.

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::{lemma2_to64, pow2};
use vstd::prelude::*;

use crate::encoding::{RD, RN};
use crate::floating_point::{FloatingPointOperation, Precision};
use crate::operand::{Operand, OperandAccess, RegisterThirtyOne, RegisterWidth};
#[cfg(verus_keep_ghost)]
use crate::pseudocode::uint;
use crate::registers::{read_register, write_register};
#[cfg(verus_keep_ghost)]
use crate::registers::{register_file_written, register_read, stack_pointer_written};
use crate::{Exception, Processor};

verus! {

/// Where a move puts its value: the low bits of a SIMD and floating-point register, of a precision, the bits above
/// zero; or a general-purpose register, of a width.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveTarget {
    FloatingPoint { number: u32, precision: Precision },
    General { number: u32, width: RegisterWidth },
}

/// The bits of a precision: `N` of the pseudocode.
pub open spec fn precision_bits(precision: Precision) -> nat {
    match precision {
        Precision::Half | Precision::BFloat16 => 16,
        Precision::Single => 32,
        Precision::Double => 64,
    }
}

/// The registers a move's operands name, in the order of the syntax: the one it writes, and the value of each register
/// or immediate it reads, the low bits of a register's precision or width (`V[n, fltsize]`, `X[n, intsize]`); none where
/// an operand's field does not fit, where a SIMD and floating-point register's names none, where a second source is
/// read, and for an operand no move has.
pub open spec fn move_operands<L>(processor: Processor<L>, word: u32, operands: Seq<Operand>) -> Option<
    (Option<MoveTarget>, Seq<u64>),
>
    decreases operands.len(),
{
    if operands.len() == 0 {
        Some((None, Seq::empty()))
    } else {
        match move_operands(processor, word, operands.drop_last()) {
            None => None,
            Some((target, sources)) => {
                let operand = operands.last();
                if !operand.fits() {
                    None
                } else {
                    match operand {
                        Operand::FloatingPointRegister { number, precision, access } => if number.value(word) >= 32 {
                            None
                        } else {
                            match access {
                                OperandAccess::Written => Some(
                                    (Some(MoveTarget::FloatingPoint { number: number.value(word) as u32, precision }), sources),
                                ),
                                OperandAccess::Read => if sources.len() == 0 {
                                    Some((
                                        target,
                                        sources.push(
                                            uint(
                                                processor.vector_registers@[number.value(word) as int] as int,
                                                precision_bits(precision),
                                            ) as u64,
                                        ),
                                    ))
                                } else {
                                    None
                                },
                            }
                        },
                        Operand::GeneralPurposeRegister { number, width, access, .. } => match access {
                            OperandAccess::Written => Some(
                                (Some(MoveTarget::General { number: number.value(word) as u32, width }), sources),
                            ),
                            OperandAccess::Read => if sources.len() == 0 {
                                Some((
                                    target,
                                    sources.push(
                                        uint(
                                            register_read(
                                                processor.general_purpose_registers@,
                                                processor.stack_pointer,
                                                number.value(word),
                                                RegisterThirtyOne::ZeroRegister,
                                            ) as int,
                                            width.bits(),
                                        ) as u64,
                                    ),
                                ))
                            } else {
                                None
                            },
                        },
                        Operand::UnsignedImmediate(field) => if sources.len() == 0 {
                            Some((target, sources.push(field.value(word) as u64)))
                        } else {
                            None
                        },
                        _ => None,
                    }
                }
            },
        }
    }
}

/// [VFPExpandImm](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-vfpexpandimm)
/// of the 8-bit immediate for N bits, `E` of them the exponent's and `F` the fraction's: `sign:exp:frac`, with `sign =
/// imm8<7>`, `exp = NOT(imm8<6>):Replicate(imm8<6>, E-3):imm8<5:4>` and `frac = imm8<3:0>:Zeros(F-4)`.
pub open spec fn expanded_immediate(imm8: u64, n: u64, e: u64, f: u64) -> u64 {
    let sign = (imm8 >> 7u64) & 1;
    let six = (imm8 >> 6u64) & 1;
    let replicated = if six == 1 {
        ((1u64 << ((e - 3) as u64)) - 1) as u64
    } else {
        0
    };
    let exp = ((six ^ 1) << ((e - 1) as u64)) | (replicated << 2u64) | ((imm8 >> 4u64) & 3);
    let frac = (imm8 & 0xF) << ((f - 4) as u64);
    (sign << ((n - 1) as u64)) | (exp << f) | frac
}

/// VFPExpandImm of the immediate for the precision: E is 5, 8 and 11 for N 16, 32 and 64; none for BFloat16, which
/// no FMOV takes.
pub open spec fn precision_immediate(imm8: u64, precision: Precision) -> Option<u64> {
    match precision {
        Precision::Half => Some(expanded_immediate(imm8, 16, 5, 10)),
        Precision::Single => Some(expanded_immediate(imm8, 32, 8, 23)),
        Precision::Double => Some(expanded_immediate(imm8, 64, 11, 52)),
        Precision::BFloat16 => None,
    }
}

/// The write of the value to the target: `V[d, fltsize] = value<fltsize-1:0>`, which zeroes the register's bits above,
/// or `X[d, intsize] = ZeroExtend(value, intsize)`, 31 naming the zero register.
pub open spec fn move_written(target: MoveTarget, value: u64) -> (Option<(u32, u64, RegisterThirtyOne)>, Option<(u32, u128)>) {
    match target {
        MoveTarget::FloatingPoint { number, precision } => (
            None,
            Some((number, uint(value as int, precision_bits(precision)) as u128)),
        ),
        MoveTarget::General { number, width } => (
            Some((number, uint(value as int, width.bits()) as u64, RegisterThirtyOne::ZeroRegister)),
            None,
        ),
    }
}

/// What the move does with its operands in the word: the general-purpose register it writes and the SIMD and
/// floating-point register it writes whole, each where it writes one; UNDEFINED where its operands are not one source
/// and one target (an immediate's target a register of a precision FMOV takes); none for an operation that is no move.
/// FMOV to a vector's upper doubleword, `Elem[V[d], 1, 64] = X[n]`, keeps the lower one; FMOV from one is
/// `X[d] = Elem[V[n], 1, 64]`.
pub open spec fn move_effect<L>(processor: Processor<L>, word: u32, operands: Seq<Operand>, operation: FloatingPointOperation)
    -> Option<Result<(Option<(u32, u64, RegisterThirtyOne)>, Option<(u32, u128)>), Exception>>
{
    match operation {
        FloatingPointOperation::Move => Some(
            match move_operands(processor, word, operands) {
                Some((Some(target), sources)) if sources.len() == 1 => Ok(move_written(target, sources[0])),
                _ => Err(Exception::UndefinedInstruction),
            },
        ),
        FloatingPointOperation::MoveImmediate => Some(
            match move_operands(processor, word, operands) {
                Some((Some(MoveTarget::FloatingPoint { number, precision }), sources)) if sources.len() == 1 =>
                    match precision_immediate(sources[0], precision) {
                        Some(value) => Ok(move_written(MoveTarget::FloatingPoint { number, precision }, value)),
                        None => Err(Exception::UndefinedInstruction),
                    },
                _ => Err(Exception::UndefinedInstruction),
            },
        ),
        FloatingPointOperation::MoveUpperDoubleword { to_vector } => {
            let (d, n) = (RD.value(word), RN.value(word));
            Some(
                Ok(
                    if to_vector {
                        let kept = processor.vector_registers@[d as int] % 0x1_0000_0000_0000_0000;
                        let value = register_read(
                            processor.general_purpose_registers@,
                            processor.stack_pointer,
                            n,
                            RegisterThirtyOne::ZeroRegister,
                        );
                        (None, Some((d as u32, (value as int * 0x1_0000_0000_0000_0000 + kept) as u128)))
                    } else {
                        (
                            Some(
                                (
                                    d as u32,
                                    (processor.vector_registers@[n as int] / 0x1_0000_0000_0000_0000) as u64,
                                    RegisterThirtyOne::ZeroRegister,
                                ),
                            ),
                            None,
                        )
                    },
                ),
            )
        },
        _ => None,
    }
}

/// A refusal anywhere in the operands refuses the whole list.
proof fn lemma_move_operands_refused<L>(processor: Processor<L>, word: u32, operands: Seq<Operand>, at: int)
    requires
        0 <= at <= operands.len(),
        move_operands(processor, word, operands.take(at)) is None,
    ensures
        move_operands(processor, word, operands) is None,
    decreases operands.len() - at,
{
    if at < operands.len() {
        assert(operands.take(at + 1).drop_last() =~= operands.take(at));
        lemma_move_operands_refused(processor, word, operands, at + 1);
    } else {
        assert(operands.take(at) =~= operands);
    }
}

/// The bits of a precision.
fn to_precision_bits(precision: Precision) -> (bits: u32)
    ensures
        bits as nat == precision_bits(precision),
{
    match precision {
        Precision::Half | Precision::BFloat16 => u16::BITS,
        Precision::Single => u32::BITS,
        Precision::Double => u64::BITS,
    }
}

/// The value's low bits, as many as given, up to 64.
fn to_low_bits(value: u128, bits: u32) -> (low: u64)
    requires
        bits == 16 || bits == 32 || bits == 64,
    ensures
        low as int == uint(value as int, bits as nat),
{
    proof {
        lemma2_to64();
        vstd::bits::lemma_u128_low_bits_mask_is_mod(value, bits as nat);
        vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
    }
    let mask: u128 = if bits == u16::BITS {
        0xFFFF
    } else if bits == u32::BITS {
        0xFFFF_FFFF
    } else {
        0xFFFF_FFFF_FFFF_FFFF
    };
    proof {
        assert(mask == vstd::bits::low_bits_mask(bits as nat) as u128);
        vstd::arithmetic::div_mod::lemma_mod_pos_bound(value as int, pow2(bits as nat) as int);
    }
    (value & mask) as u64
}

/// VFPExpandImm, as `expanded_immediate` states it.
fn to_expanded_immediate(imm8: u64, n: u64, e: u64, f: u64) -> (value: u64)
    requires
        (n, e, f) == (16u64, 5u64, 10u64) || (n, e, f) == (32u64, 8u64, 23u64) || (n, e, f) == (64u64, 11u64, 52u64),
    ensures
        value == expanded_immediate(imm8, n, e, f),
{
    // The planted bug takes the sign from bit 6.
    let sign = (imm8 >> if crate::planted::is(340) {
        6u64
    } else {
        7u64
    }) & 1;
    let six = (imm8 >> 6u64) & 1;
    // The planted bug replicates one bit short.
    let amount = if crate::planted::is(88) {
        e - 4
    } else {
        e - 3
    };
    proof {
        assert(1u64 << amount >= 1) by (bit_vector)
            requires
                amount < 64;
    }
    let replicated = if six == 1 {
        (1u64 << amount) - 1
    } else {
        0
    };
    let low = (imm8 >> 4u64) & 3;
    // The planted bug swaps the exponent's two low bits.
    let low = if crate::planted::is(91) {
        ((low & 1) << 1u64) | (low >> 1u64)
    } else {
        low
    };
    let exp = ((six ^ 1) << (e - 1)) | (replicated << 2u64) | low;
    let frac = (imm8 & 0xF) << (f - 4);
    (sign << (n - 1)) | (exp << f) | frac
}

/// VFPExpandImm of the immediate for the precision, as `precision_immediate` states it.
fn to_precision_immediate(imm8: u64, precision: Precision) -> (value: Option<u64>)
    ensures
        value == precision_immediate(imm8, precision),
{
    match precision {
        Precision::Half => Some(to_expanded_immediate(imm8, 16, 5, 10)),
        Precision::Single => Some(to_expanded_immediate(imm8, 32, 8, 23)),
        Precision::Double => Some(to_expanded_immediate(imm8, 64, 11, 52)),
        Precision::BFloat16 => None,
    }
}

/// Writes the value to the target, as `move_written` states.
fn write_moved<LevelSpecific>(processor: &mut Processor<LevelSpecific>, target: MoveTarget, value: u64)
    requires
        match target {
            MoveTarget::FloatingPoint { number, .. } => number < 32,
            MoveTarget::General { .. } => true,
        },
    ensures
        ({
            let (write, vector) = move_written(target, value);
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
        }),
{
    match target {
        MoveTarget::FloatingPoint { number, precision } => {
            let bits = to_precision_bits(precision);
            let low = if bits == u16::BITS || bits == u32::BITS || bits == u64::BITS {
                to_low_bits(value as u128, bits)
            } else {
                value
            };
            // The planted bug keeps the bits above the precision.
            let kept = if crate::planted::is(503) || crate::planted::is(339) {
                processor.vector_registers[number as usize] >> bits << bits
            } else {
                0
            };
            processor.vector_registers[number as usize] = if crate::planted::is(503) || crate::planted::is(339) {
                kept | low as u128
            } else {
                low as u128
            };
        },
        MoveTarget::General { number, width } => {
            let low = to_low_bits(value as u128, width.to_bits());
            write_register(processor, number, low, RegisterThirtyOne::ZeroRegister);
        },
    }
}

/// Applies the move to the registers the word and operands name, as `move_effect` states; none, changing nothing,
/// for an operation that is no move.
pub fn simulate_stated_move<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operands: &[Operand],
    operation: FloatingPointOperation,
) -> (outcome: Option<Result<(), Exception>>)
    ensures
        match move_effect(*old(processor), word, operands@, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(Err(exception)) => outcome == Some(Err::<(), Exception>(exception)) && *final(processor) == *old(processor),
            Some(Ok((write, vector))) => {
                &&& outcome == Some(Ok::<(), Exception>(()))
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
    let immediate = match operation {
        FloatingPointOperation::Move => false,
        FloatingPointOperation::MoveImmediate => true,
        FloatingPointOperation::MoveUpperDoubleword { to_vector } => {
            proof {
                RD.lemma_value_below(word, 5);
                RN.lemma_value_below(word, 5);
                lemma2_to64();
            }
            simulate_upper_doubleword(processor, word, to_vector);
            return Some(Ok(()));
        },
        _ => return None,
    };
    let mut target: Option<MoveTarget> = None;
    let mut source: Option<u64> = None;
    let mut index: usize = 0;
    while index < operands.len()
        invariant
            *processor == *old(processor),
            operation is Move || operation is MoveImmediate,
            immediate == (operation is MoveImmediate),
            index <= operands@.len(),
            match target {
                Some(MoveTarget::FloatingPoint { number, .. }) => number < 32,
                _ => true,
            },
            move_operands(*processor, word, operands@.take(index as int)) == Some(
                (
                    target,
                    match source {
                        Some(value) => seq![value],
                        None => Seq::<u64>::empty(),
                    },
                ),
            ),
        decreases operands@.len() - index,
    {
        let operand = operands[index];
        proof {
            assert(operands@.take(index + 1).drop_last() =~= operands@.take(index as int));
            assert(operands@.take(index + 1).last() == operand);
        }
        // VERUS: the operand lists are a table Verus does not read, so an operand whose field does not fit or names no
        // register, a second source or an operand no move has is refused as UNDEFINED, where it would have read past
        // its field or the registers.
        if !operand.is_well_formed() {
            proof {
                lemma_move_operands_refused(*processor, word, operands@, index + 1);
            }
            return Some(Err(Exception::UndefinedInstruction));
        }
        let read = match operand {
            Operand::FloatingPointRegister { number, precision, access } => {
                let register = number.read(word);
                if register >= 32 {
                    proof {
                        lemma_move_operands_refused(*processor, word, operands@, index + 1);
                    }
                    return Some(Err(Exception::UndefinedInstruction));
                }
                match access {
                    OperandAccess::Written => {
                        target = Some(MoveTarget::FloatingPoint { number: register, precision });
                        None
                    },
                    OperandAccess::Read => {
                        let bits = to_precision_bits(precision);
                        let value = processor.vector_registers[register as usize];
                        Some(
                            if bits == u16::BITS || bits == u32::BITS || bits == u64::BITS {
                                to_low_bits(value, bits)
                            } else {
                                0
                            },
                        )
                    },
                }
            },
            Operand::GeneralPurposeRegister { number, width, access, .. } => match access {
                OperandAccess::Written => {
                    target = Some(MoveTarget::General { number: number.read(word), width });
                    None
                },
                OperandAccess::Read => Some(
                    to_low_bits(
                        read_register(processor, number.read(word), RegisterThirtyOne::ZeroRegister) as u128,
                        width.to_bits(),
                    ),
                ),
            },
            Operand::UnsignedImmediate(field) => Some(field.read(word) as u64),
            _ => {
                proof {
                    lemma_move_operands_refused(*processor, word, operands@, index + 1);
                }
                return Some(Err(Exception::UndefinedInstruction));
            },
        };
        if let Some(value) = read {
            if source.is_some() {
                proof {
                    lemma_move_operands_refused(*processor, word, operands@, index + 1);
                }
                return Some(Err(Exception::UndefinedInstruction));
            }
            source = Some(value);
            proof {
                assert(seq![value] =~= Seq::<u64>::empty().push(value));
            }
        }
        index += 1;
    }
    proof {
        assert(operands@.take(operands@.len() as int) =~= operands@);
    }
    let (Some(target), Some(source)) = (target, source) else {
        return Some(Err(Exception::UndefinedInstruction));
    };
    let value = if immediate {
        let precision = match target {
            MoveTarget::FloatingPoint { precision, .. } => precision,
            MoveTarget::General { .. } => return Some(Err(Exception::UndefinedInstruction)),
        };
        let Some(value) = to_precision_immediate(source, precision) else {
            return Some(Err(Exception::UndefinedInstruction));
        };
        value
    } else if crate::planted::is(360) && source & 0x7FF0_0000_0000_0000 == 0x7FF0_0000_0000_0000
        && source & 0x000F_FFFF_FFFF_FFFF != 0
    {
        // The planted bug quiets a signaling NaN.
        source | 0x0008_0000_0000_0000
    } else {
        source
    };
    write_moved(processor, target, value);
    Some(Ok(()))
}

/// FMOV to or from a vector register's upper doubleword.
fn simulate_upper_doubleword<LevelSpecific>(processor: &mut Processor<LevelSpecific>, word: u32, to_vector: bool)
    ensures
        ({
            let (d, n) = (RD.value(word), RN.value(word));
            if to_vector {
                &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(
                    d as int,
                    (register_read(
                        old(processor).general_purpose_registers@,
                        old(processor).stack_pointer,
                        n,
                        RegisterThirtyOne::ZeroRegister,
                    ) as int * 0x1_0000_0000_0000_0000 + old(processor).vector_registers@[d as int] % 0x1_0000_0000_0000_0000) as u128,
                )
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            } else {
                let value = (old(processor).vector_registers@[n as int] / 0x1_0000_0000_0000_0000) as u64;
                &&& final(processor).general_purpose_registers@ == register_file_written(
                    old(processor).general_purpose_registers@,
                    d,
                    value,
                )
                &&& final(processor).stack_pointer == stack_pointer_written(
                    old(processor).stack_pointer,
                    d,
                    value,
                    RegisterThirtyOne::ZeroRegister,
                )
                &&& *final(processor) == (Processor {
                    general_purpose_registers: final(processor).general_purpose_registers,
                    stack_pointer: final(processor).stack_pointer,
                    ..*old(processor)
                })
            }
        }),
{
    let (destination, source) = (RD.read(word), RN.read(word));
    proof {
        RD.lemma_value_below(word, 5);
        RN.lemma_value_below(word, 5);
        lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
    }
    if to_vector {
        let value = read_register(processor, source, RegisterThirtyOne::ZeroRegister) as u128;
        let register = processor.vector_registers[destination as usize];
        let kept = if crate::planted::is(708) {
            0
        } else {
            register & 0xFFFF_FFFF_FFFF_FFFF
        };
        proof {
            vstd::bits::lemma_u128_low_bits_mask_is_mod(register, 64);
            vstd::bits::lemma_u128_shl_is_mul(value, 64);
            vstd::bits::lemma_unsigned_int_max_is_pow2_minus_1();
            assert(0xFFFF_FFFF_FFFF_FFFFu128 == vstd::bits::low_bits_mask(64) as u128);
            assert(value * 0x1_0000_0000_0000_0000 + kept <= u128::MAX) by (nonlinear_arith)
                requires
                    value <= 0xFFFF_FFFF_FFFF_FFFF,
                    kept < 0x1_0000_0000_0000_0000;
        }
        processor.vector_registers[destination as usize] = (value << 64u128) + kept;
    } else {
        let register = processor.vector_registers[source as usize];
        proof {
            vstd::bits::lemma_u128_shr_is_div(register, 64);
        }
        write_register(processor, destination, (register >> 64u128) as u64, RegisterThirtyOne::ZeroRegister);
    }
}

} // verus!
