//! A word of each reserved pattern of each listed instruction, run on a chip, so that every pattern Arm lists as
//! unallocated is checked against what the chip does with it and not against a second copy of the list.

use std::borrow::Cow;
use std::convert::Infallible;

use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, Instruction, InstructionFetch, PagePermission, Processor, User,
    ZERO_PROCESSOR,
};

use crate::{Cases, Recording, run_case};

/// Where the word runs from: the first byte of the only page that is mapped.
pub const RESERVED_WORD_ADDRESS: u64 = 0x1000;

/// The bytes of the page that holds the word.
const PAGE: u64 = 0x1000;

impl Recording {
    /// Runs, of each of the instructions, the state of each word `to_reserved_words` gives on the source, up to the
    /// first error; an instruction with no reserved pattern is left out.
    pub fn record_reserved<Source: BehaviorSource<Architecture = Arm64<User>>>(
        source: &mut Source,
        instructions: impl IntoIterator<Item = Instruction<Infallible>>,
    ) -> Result<Recording, Source::Error> {
        let mut recorded = Vec::new();
        for instruction in instructions {
            let words = to_reserved_words(instruction);
            if words.is_empty() {
                continue;
            }
            let cases = words
                .into_iter()
                .map(|word| run_case(source, to_reserved_state(word)))
                .collect::<Result<_, _>>()?;
            recorded.push((instruction, Cases::Written(cases)));
        }
        Ok(Recording::new(recorded))
    }
}

/// One word for each reserved pattern of the instruction's row of the list, in the row's order.
///
/// Each is the row's example word, or its fixed bits where it has none, with the pattern's bits, and with
/// the first choice, from all ones down, of the bits the other patterns test and these do not that matches none of the
/// other patterns; where every choice matches one, the other patterns cover this one, and the choice is all zeros.
pub fn to_reserved_words(instruction: Instruction<Infallible>) -> Vec<u32> {
    let Some(record) = instruction.to_record() else {
        return Vec::new();
    };
    // Every row without an example word has no should-be bits, so its fixed bits are a word of it.
    let base = record.example.unwrap_or(record.fixed_bits.value);
    let patterns = record.reserved;
    (0..patterns.len())
        .map(|index| {
            let pattern = patterns[index];
            let others = || {
                patterns
                    .iter()
                    .enumerate()
                    .filter(move |(other, _)| *other != index)
                    .map(|(_, other)| other)
            };
            let free = others().fold(0, |free, other| free | other.mask)
                & !record.fixed_bits.mask
                & !pattern.mask;
            // Each sum places bits where the other term holds none, so no sum carries.
            let word = (base & !pattern.mask) + pattern.value;
            let matches_no_other = |word: u32| others().all(|other| !other.is_matching(word));
            let mut choice = free;
            let mut candidate = (word & !free) + choice;
            while !matches_no_other(candidate) && choice != 0 {
                choice = (choice - 1) & free;
                candidate = (word & !free) + choice;
            }
            candidate
        })
        .collect()
}

/// The state that runs the word: every register zero, the program counter at the word, and only the word's page
/// mapped, readable and executable.
pub fn to_reserved_state(word: u32) -> ExecutionState<'static, Arm64<User>> {
    ExecutionState {
        processor: Processor {
            program_counter: RESERVED_WORD_ADDRESS,
            ..ZERO_PROCESSOR
        },
        memory_mutations: vec![
            MemoryDelta::PermissionAssignment {
                addresses: RESERVED_WORD_ADDRESS..RESERVED_WORD_ADDRESS + PAGE,
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
            MemoryDelta::ValueAssignment {
                start: RESERVED_WORD_ADDRESS,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
        ],
    }
}
