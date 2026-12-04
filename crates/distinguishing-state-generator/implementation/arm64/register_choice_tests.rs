//! The two ways the register choices refuse an instruction, as their documentation says: more register operands of a
//! kind than the domain gives distinct numbers, and a number one operand of a kind takes that another has no value for.

use alloc::vec::Vec;

use wcontainers_instruction_input_domain_arm64::{Arm64InputDomain, OperandType, OperandValue};
use wcontainers_processor_architecture_arm64::encoding::Field;

use crate::to_register_assignments;

/// Register operands of one kind, each encoding a field of its own.
fn to_register_operands(count: usize) -> Vec<OperandType> {
    (0_u32..)
        .take(count)
        .map(|place| OperandType::RegisterNumber(Field::new(5 * place, 5)))
        .collect()
}

fn to_distinct(operand_type: OperandType) -> Vec<OperandValue> {
    Arm64InputDomain
        .generate_distinct_register_numbers(operand_type)
        .collect()
}

/// Two operands of a kind each take every distinct number: each names one of its own, and the choices where both name
/// one register name the first's own number, so neither refuses.
#[test]
fn two_operands_with_every_distinct_number_are_chosen() {
    let types = to_register_operands(2);
    let values: Vec<Vec<OperandValue>> = types.iter().map(|t| to_distinct(*t)).collect();
    let assignments = to_register_assignments(Arm64InputDomain, &types, &values);
    // Each on its own (the first two numbers), then both on the first's.
    assert_eq!(assignments, [[(0, 0), (1, 1)], [(0, 0), (1, 0)]]);
}

/// Where the second operand has every value but the number the first names on its own, the choice where both name the
/// first's register has no value for the second: the register choices refuse it.
#[test]
#[should_panic(expected = "is not a value of operand 1 in")]
fn a_number_another_operand_of_the_kind_has_no_value_for_is_refused() {
    let types = to_register_operands(2);
    let first = to_distinct(types[0]);
    let second: Vec<OperandValue> = to_distinct(types[1]).into_iter().skip(1).collect();
    to_register_assignments(Arm64InputDomain, &types, &[first, second]);
}

/// One register operand of a kind more than the domain gives distinct numbers: the register choices refuse it.
#[test]
#[should_panic(expected = "more registers of one kind than distinct numbers in")]
fn more_operands_of_a_kind_than_distinct_numbers_are_refused() {
    let count = to_distinct(OperandType::RegisterNumber(Field::new(0, 5))).len();
    let types = to_register_operands(count + 1);
    let values: Vec<Vec<OperandValue>> = types.iter().map(|t| to_distinct(*t)).collect();
    to_register_assignments(Arm64InputDomain, &types, &values);
}
