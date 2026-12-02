//! A word's fetch from each kind of address a program counter can hold, run on a chip, so that what the step relation
//! states of an instruction fetch is checked against what the chip does.

use std::borrow::Cow;
use std::convert::Infallible;

use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, INSTRUCTION_SIZE, Instruction, InstructionFetch, PagePermission, Processor,
    User, ZERO_PROCESSOR,
};

use crate::{Cases, Recording, run_case};

/// The instruction each fetch state holds: [ADD X1, X1, #1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--immediate---Add-immediate-value-).
pub const FETCHED_INSTRUCTION: Instruction<Infallible> = Instruction::AddImmediate64;

/// ADD X1, X1, #1 as the manual encodes it.
pub const FETCHED_WORD: u32 = 0x9100_0421;

/// The bytes of a page.
const PAGE: u64 = 0x1000;

/// The page the word is fetched from where its page allows fetching.
const CODE: u64 = 0x1000;

/// A page no state maps.
const UNMAPPED: u64 = 0x3000;

/// The first address of the upper half.
const UPPER: u64 = 0xFFFF_0000_0000_0000;

/// An offset into a word that leaves the address misaligned: half a word, and one byte.
const HALF_WORD: u64 = INSTRUCTION_SIZE / 2;
const ONE_BYTE: u64 = 1;

const EXECUTABLE: PagePermission = PagePermission::Mapped {
    data_access: DataAccess::ReadOnly,
    instruction_fetch: InstructionFetch::Allowed,
};

impl Recording {
    /// Runs each state `to_fetch_states` gives on the source, up to the first error.
    pub fn record_fetch<Source: BehaviorSource<Architecture = Arm64<User>>>(
        source: &mut Source,
    ) -> Result<Recording, Source::Error> {
        let cases = to_fetch_states()
            .into_iter()
            .map(|before| run_case(source, before))
            .collect::<Result<_, _>>()?;
        Ok(Recording::new(vec![(
            FETCHED_INSTRUCTION,
            Cases::Written(cases),
        )]))
    }
}

/// The program counters and pages of the fetch states, each as (program counter, page of the word, permission of that
/// page); the word is written at the program counter rounded down to a word.
fn to_fetch_places() -> [(u64, u64, PagePermission); 12] {
    let last = Arm64::<User>::ADDRESSABLE.end;
    let forbidden = |data_access| PagePermission::Mapped {
        data_access,
        instruction_fetch: InstructionFetch::Forbidden,
    };
    [
        // Fetched, at the first and the last word of the page.
        (CODE, CODE, EXECUTABLE),
        (CODE + PAGE - INSTRUCTION_SIZE, CODE, EXECUTABLE),
        // Misaligned.
        (CODE + HALF_WORD, CODE, EXECUTABLE),
        (CODE + ONE_BYTE, CODE, EXECUTABLE),
        // On a page no state maps, aligned and not.
        (UNMAPPED, CODE, EXECUTABLE),
        (UNMAPPED + HALF_WORD, CODE, EXECUTABLE),
        // On pages that forbid fetching.
        (CODE, CODE, forbidden(DataAccess::ReadWrite)),
        (CODE, CODE, forbidden(DataAccess::ReadOnly)),
        // Past the last address a program can use, aligned and not, and in the upper half.
        (last, CODE, EXECUTABLE),
        (last + HALF_WORD, CODE, EXECUTABLE),
        (UPPER + CODE, CODE, EXECUTABLE),
        (UPPER + CODE + HALF_WORD, CODE, EXECUTABLE),
    ]
}

/// The states that fetch the word from every kind of address: every register zero but the program counter, and only
/// the word's page mapped.
pub fn to_fetch_states() -> Vec<ExecutionState<'static, Arm64<User>>> {
    to_fetch_places()
        .into_iter()
        .map(|(program_counter, page, permission)| {
            let word_address = program_counter - program_counter % INSTRUCTION_SIZE;
            let start = if (page..page + PAGE).contains(&word_address) {
                word_address
            } else {
                page
            };
            ExecutionState {
                processor: Processor {
                    program_counter,
                    ..ZERO_PROCESSOR
                },
                memory_mutations: vec![
                    MemoryDelta::PermissionAssignment {
                        addresses: page..page + PAGE,
                        permission,
                    },
                    MemoryDelta::ValueAssignment {
                        start,
                        bytes: Cow::Owned(FETCHED_WORD.to_le_bytes().to_vec()),
                    },
                ],
            }
        })
        .collect()
}
