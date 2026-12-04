//! Checks of the SVE models that need no chip.

use alloc::vec::Vec;

use crate::LISTED_INSTRUCTIONS;
use crate::encoding::Field;
use crate::floating_point::sve_remaining_elements::compute_logarithm;
use crate::floating_point::{INVALID_OPERATION, Precision};
use crate::sve::{ScalableOperand, to_scalable_instruction};

/// The fields an operand encodes.
fn to_fields(operand: ScalableOperand) -> Vec<Field> {
    match operand {
        ScalableOperand::ElementSize(field)
        | ScalableOperand::Selector(field)
        | ScalableOperand::Vector { field, .. }
        | ScalableOperand::Predicate { field, .. }
        | ScalableOperand::General { field, .. }
        | ScalableOperand::UnsignedImmediate(field)
        | ScalableOperand::SignedImmediate(field)
        | ScalableOperand::Pattern(field)
        | ScalableOperand::Bitmask(field) => [field].to_vec(),
        ScalableOperand::SplitImmediate(fields) => fields.to_vec(),
        ScalableOperand::ConditionFlags
        | ScalableOperand::WrittenConditionFlags
        | ScalableOperand::FirstFault
        | ScalableOperand::WrittenFirstFault => Vec::new(),
    }
}

/// Every field an SVE model's operands encode lies outside the instruction's fixed bits, so that each of its values
/// gives a word of the instruction, and apart from the other operands' fields.
#[test]
fn scalable_operands_lie_outside_fixed_bits() {
    for instruction in LISTED_INSTRUCTIONS {
        let Some(scalable) = to_scalable_instruction(instruction) else {
            continue;
        };
        let mut taken = instruction.to_fixed_bits().mask;
        let mut fields: Vec<Field> = Vec::new();
        for operand in scalable.operands {
            for field in to_fields(*operand) {
                // A register named twice, as a destination that is also a source, encodes one field.
                if fields.contains(&field) {
                    continue;
                }
                assert_eq!(
                    field.to_mask() & taken,
                    0,
                    "{instruction:?}: {operand:?} overlaps the fixed bits or another operand"
                );
                taken |= field.to_mask();
                fields.push(field);
            }
        }
    }
}

/// [FPLogB](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-sve#impl-aarch64.FPLogB.2)
/// gives the smallest integer of the element's width, with Invalid Operation, for a NaN and a zero, and the largest,
/// without it, for an infinity, at each width: 16, 32 and 64 bits.
#[test]
fn the_logarithm_of_a_nan_a_zero_and_an_infinity_is_an_end_of_the_width() {
    for (precision, nan, infinity, smallest, largest) in [
        (Precision::Half, 0x7E00, 0x7C00, 0x8000, 0x7FFF),
        (
            Precision::Single,
            0x7FC0_0000,
            0x7F80_0000,
            0x8000_0000,
            0x7FFF_FFFF,
        ),
        (
            Precision::Double,
            0x7FF8_0000_0000_0000,
            0x7FF0_0000_0000_0000,
            0x8000_0000_0000_0000,
            0x7FFF_FFFF_FFFF_FFFF,
        ),
    ] {
        for (bits, expected, invalid) in [
            (nan, smallest, true),
            (0, smallest, true),
            (infinity, largest, false),
        ] {
            let mut flags = 0;
            assert_eq!(
                compute_logarithm(bits, precision, 0, &mut flags),
                expected,
                "{precision:?} {bits:#x}"
            );
            assert_eq!(
                flags & INVALID_OPERATION != 0,
                invalid,
                "{precision:?} {bits:#x}"
            );
        }
    }
}
