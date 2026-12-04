//! The planted bugs of the floating-point lanes, each doing what its `what` says: with the bug planted, the value the
//! description gives; with none, the value Arm's pseudocode gives. A process of its own, since a plant holds for the
//! whole process.

use std::borrow::Cow;
use std::convert::Infallible;

use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, Simulator};
use wcontainers_processor_architecture_arm64::advanced_simd::ADVANCED_SIMD_PLANTED_BUGS;
use wcontainers_processor_architecture_arm64::encoding::{Field, RD, RM, RN};
use wcontainers_processor_architecture_arm64::planted::{self, PlantedBug};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, DocumentedInstruction, Instruction, InstructionFetch, PagePermission,
    PreciseInstruction, Processor, User, ZERO_PROCESSOR,
};

const CODE: u64 = 1 << 12;
const Q: Field = Field::new(30, 1);

/// Four singles in a vector register, the first in the lowest 32 bits.
fn to_singles(values: [f32; 4]) -> u128 {
    values.iter().rev().fold(0, |vector, single| {
        vector << 32 | u128::from(single.to_bits())
    })
}

/// Runs the instruction with the fields, Rd naming V0 and Rn V1, on V0 to V2 holding the values; gives V0 and FPSR
/// after.
fn run(
    instruction: Instruction<Infallible>,
    fields: &[(Field, u32)],
    vectors: [u128; 3],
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
    processor.vector_registers[..3].copy_from_slice(&vectors);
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

/// Each case: the bug, its fields, the vectors V0 to V2, V0 and FPSR as Arm gives them, and as the bug's description
/// gives them.
#[test]
fn each_planted_lane_bug_does_what_it_says() {
    let n = to_singles([1.0, 2.0, 3.0, 4.0]);
    let m = to_singles([10.0, 20.0, 30.0, 40.0]);
    let quad: &[(Field, u32)] = &[(Q, 1), (RM, 2)];
    let cases: [(u32, &[(Field, u32)], [u128; 3], u128, u128); 3] = [
        // FADDP (vector) adds the adjacent pairs of Vn, then of Vm; "every pair is taken from the first source"
        // adds those of Vn twice.
        (
            3029,
            quad,
            [0, n, m],
            to_singles([3.0, 7.0, 30.0, 70.0]),
            to_singles([3.0, 7.0, 3.0, 7.0]),
        ),
        // FMAXNMV of four singles: the largest of the four, 7.5 in lane 2; "only the lower half is reduced" gives the
        // largest of lanes 0 and 1.
        (
            3030,
            &[],
            [0, to_singles([1.0, 2.0, 7.5, 0.5]), 0],
            u128::from(7.5_f32.to_bits()),
            u128::from(2.0_f32.to_bits()),
        ),
        // FMLS (vector): Vd - Vn * Vm; "negates the addend instead of the first source" gives Vn * Vm - Vd. Signs
        // of both kinds in Vn and Vd, so a sign set is told from a sign turned.
        (
            3042,
            quad,
            [
                to_singles([1.0, -1.0, 1.0, -1.0]),
                to_singles([1.0, -2.0, 3.0, -4.0]),
                m,
            ],
            to_singles([-9.0, 39.0, -89.0, 159.0]),
            to_singles([9.0, -39.0, 89.0, -159.0]),
        ),
    ];
    for (number, fields, vectors, right, planted_value) in cases {
        let bug = bug(number);
        planted::plant(planted::NONE);
        assert_eq!(
            run(bug.instruction, fields, vectors).0,
            right,
            "{number} unplanted"
        );
        planted::plant(number);
        let value = run(bug.instruction, fields, vectors).0;
        planted::plant(planted::NONE);
        assert_eq!(value, planted_value, "{number}: {}", bug.what);
    }
}
