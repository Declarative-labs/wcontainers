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
pub const PAGE: u64 = 0x1000;

/// The one page a fetch state maps.
pub const FETCH_PAGE: u64 = 0x1000;

/// A page no fetch state maps.
pub const UNMAPPED_PAGE: u64 = 0x3000;

/// The first address of the upper half.
pub const UPPER_HALF: u64 = 0xFFFF_0000_0000_0000;

/// An offset into a word that leaves the address misaligned: half a word, and one byte.
pub const HALF_WORD: u64 = INSTRUCTION_SIZE / 2;
pub const ONE_BYTE: u64 = 1;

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

/// The program counters of the fetch states, each with the permission of the one mapped page, which holds the word in
/// each of its words.
fn to_fetch_places() -> [(u64, PagePermission); 12] {
    let last = Arm64::<User>::ADDRESSABLE.end;
    let forbidden = |data_access| PagePermission::Mapped {
        data_access,
        instruction_fetch: InstructionFetch::Forbidden,
    };
    [
        // Fetched, at the first and the last word of the page.
        (FETCH_PAGE, EXECUTABLE),
        (FETCH_PAGE + PAGE - INSTRUCTION_SIZE, EXECUTABLE),
        // Misaligned.
        (FETCH_PAGE + HALF_WORD, EXECUTABLE),
        (FETCH_PAGE + ONE_BYTE, EXECUTABLE),
        // On a page no state maps, aligned and not.
        (UNMAPPED_PAGE, EXECUTABLE),
        (UNMAPPED_PAGE + HALF_WORD, EXECUTABLE),
        // On pages that forbid fetching.
        (FETCH_PAGE, forbidden(DataAccess::ReadWrite)),
        (FETCH_PAGE, forbidden(DataAccess::ReadOnly)),
        // Past the last address a program can use, aligned and not, and in the upper half.
        (last, EXECUTABLE),
        (last + HALF_WORD, EXECUTABLE),
        (UPPER_HALF + FETCH_PAGE, EXECUTABLE),
        (UPPER_HALF + FETCH_PAGE + HALF_WORD, EXECUTABLE),
    ]
}

/// The states that fetch the word from every kind of address: every register zero but the program counter, and only
/// the code page mapped, holding the word in each of its words.
pub fn to_fetch_states() -> Vec<ExecutionState<'static, Arm64<User>>> {
    let words = FETCHED_WORD
        .to_le_bytes()
        .repeat((PAGE / INSTRUCTION_SIZE) as usize);
    to_fetch_places()
        .into_iter()
        .map(|(program_counter, permission)| ExecutionState {
            processor: Processor {
                program_counter,
                ..ZERO_PROCESSOR
            },
            memory_mutations: vec![
                MemoryDelta::PermissionAssignment {
                    addresses: FETCH_PAGE..FETCH_PAGE + PAGE,
                    permission,
                },
                MemoryDelta::ValueAssignment {
                    start: FETCH_PAGE,
                    bytes: Cow::Owned(words.clone()),
                },
            ],
        })
        .collect()
}
