//! Every reserved pattern of every listed instruction, against what a chip did with a word of it: Arm makes such a word
//! [undefined](https://developer.arm.com/documentation/ddi0487/latest/#:~:text=UNALLOCATED), and every known behavior of
//! the instruction must give what the chip gave.

use std::path::PathBuf;
use std::sync::LazyLock;

use wcontainers_behavior_source_recording::{RESERVED_WORD_ADDRESS, Recording};
use wcontainers_processor_architecture::{
    ExecutionState, MemoryDelta, ProcessorArchitecture, Simulator,
};
use wcontainers_processor_architecture_arm64::{Arm64, Exception, Processor, User};

mod step_relation;

/// What a Neoverse V2 under KVM did with a word of each reserved pattern, written by `record -- <folder> reserved`.
const COMMITTED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/recordings/neoverse-v2-reserved"
);

/// The reserved patterns `list/a64-instructions.tsv` holds, over all its rows.
const LISTED_PATTERNS: usize = 1222;

/// Of those, the patterns every word of which matches another pattern of its row, such as Rm = 31 of ST1B (scalar plus
/// scalar) beside its four patterns of Rm = 31 with each value of bits 22:21.
const COVERED_PATTERNS: usize = 37;

/// The recording every test reads: made now from this host's chip where it has one, else the committed one.
static FOLDER: LazyLock<PathBuf> =
    LazyLock::new(|| record_chip().unwrap_or_else(|| PathBuf::from(COMMITTED)));

/// Records a word of each reserved pattern of every listed instruction on this host's chip into a folder of the
/// test's own.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
fn record_chip() -> Option<PathBuf> {
    use std::path::Path;

    use wcontainers_behavior_source_kvm_single_step::KvmSingleStepMachine;

    let mut chip = KvmSingleStepMachine::new().ok()?;
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("recording-chip-reserved");
    if let Err(error) = std::fs::remove_dir_all(&folder)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        panic!("emptying {}: {error}", folder.display());
    }
    if let Err(error) = std::fs::create_dir_all(&folder) {
        panic!("making {}: {error}", folder.display());
    }
    let recording = match Recording::record_reserved(&mut chip, Arm64::<User>::list_instructions())
    {
        Ok(recording) => recording,
        Err(refusal) => panic!("the chip did not run a reserved word: {refusal:?}"),
    };
    if let Err(error) = recording.write(&folder) {
        panic!("writing into {}: {error}", folder.display());
    }
    eprintln!(
        "recorded {} reserved words of this host's chip into {}",
        recording.count_cases(),
        folder.display()
    );
    Some(folder)
}

#[cfg(not(all(target_arch = "aarch64", target_os = "linux")))]
fn record_chip() -> Option<PathBuf> {
    None
}

fn recording() -> Recording {
    match Recording::read(&FOLDER) {
        Ok(recording) => recording,
        Err(error) => panic!("reading {}: {error}", FOLDER.display()),
    }
}

/// The word the state before holds at its program counter.
fn to_word(before: &ExecutionState<'_, Arm64<User>>) -> u32 {
    let program_counter = before.processor.program_counter;
    let found = before
        .memory_mutations
        .iter()
        .find_map(|mutation| match mutation {
            MemoryDelta::ValueAssignment { start, bytes } if *start == program_counter => {
                <[u8; 4]>::try_from(bytes.as_ref()).ok()
            }
            _ => None,
        });
    match found {
        Some(bytes) => u32::from_le_bytes(bytes),
        None => panic!("no word at {program_counter:#x}"),
    }
}

#[test]
fn every_reserved_pattern_has_a_recorded_word_that_matches_no_other_pattern_it_can_avoid() {
    let recording = recording();
    let mut patterns = 0;
    let mut covered = 0;
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        let words: Vec<u32> = recording
            .cases()
            .filter(|(recorded, _, _)| *recorded == instruction)
            .map(|(_, before, _)| to_word(before))
            .collect();
        // Every word of the row's is an encoding of it: it holds the row's fixed bits.
        for word in &words {
            assert!(
                record.fixed_bits.is_matching(*word),
                "{instruction:?}: {word:#010x} is outside its fixed bits"
            );
        }
        for (index, pattern) in record.reserved.iter().enumerate() {
            patterns += 1;
            let others: Vec<_> = record
                .reserved
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, other)| *other)
                .collect();
            let matches_another = |word: u32| others.iter().any(|other| other.is_matching(word));
            // The other patterns cover this one where every word of it, whatever the bits they test, matches one.
            let tested: Vec<u32> = (0..u32::BITS)
                .filter(|bit| {
                    let mask = 1 << bit;
                    others.iter().any(|other| other.mask & mask != 0)
                        && (record.fixed_bits.mask | pattern.mask) & mask == 0
                })
                .collect();
            let fixed = record.fixed_bits.value | pattern.value;
            let is_covered = (0..1u64 << tested.len()).all(|choice| {
                let word = tested.iter().enumerate().fold(fixed, |word, (place, bit)| {
                    word | (((choice >> place) & 1) as u32) << bit
                });
                matches_another(word)
            });
            covered += usize::from(is_covered);
            let is_its_own = |word: u32| {
                record.fixed_bits.is_matching(word)
                    && pattern.is_matching(word)
                    && (is_covered || !matches_another(word))
            };
            assert!(
                words.iter().any(|word| is_its_own(*word)),
                "{instruction:?}: no recorded word of its own for {pattern:x?} among {words:x?}"
            );
        }
    }
    assert_eq!(patterns, LISTED_PATTERNS);
    assert_eq!(covered, COVERED_PATTERNS);
}

#[test]
fn every_recorded_reserved_word_is_undefined_at_its_own_address_and_changes_nothing_else() {
    let mut cases = 0;
    for (instruction, before, after) in recording().cases() {
        cases += 1;
        assert_eq!(before.processor.program_counter, RESERVED_WORD_ADDRESS);
        let undefined = Processor {
            exception: Some(Exception::UndefinedInstruction),
            ..before.processor
        };
        assert!(
            after.processor == undefined,
            "{instruction:?} {:#010x}: the chip gave {:?}",
            to_word(before),
            after.processor.exception
        );
        assert!(after.memory_mutations == before.memory_mutations);
    }
    assert_eq!(cases, LISTED_PATTERNS);
}

#[test]
fn every_known_behavior_of_the_instruction_gives_what_the_chip_gave() {
    let mut checked = 0;
    for (instruction, before, after) in recording().cases() {
        for precise in Arm64::<User>::list_known_behaviors(instruction) {
            let Ok(expected) = precise.simulate_state(before.clone());
            checked += 1;
            assert!(
                after.meets_expectations(&expected),
                "{precise:?} {:#010x}: gives {:?}, the chip {:?}",
                to_word(before),
                expected.processor.processor.exception,
                after.processor.exception
            );
        }
    }
    assert!(checked >= LISTED_PATTERNS);
}

/// The listed instructions other than its own that a reserved word decodes as and whose step the relation states:
/// none, since a word decodes only as a listed instruction no other one it holds takes precedence over.
const OTHER_DECODINGS: usize = 0;

/// The reserved words of the 265 listed instructions the Neoverse V2 lacks, each undefined whether lacked or reserved.
const LACKED_CASES: usize = 420;

#[test]
fn every_reserved_word_steps_through_the_step_relation_as_the_chip_did() {
    let stepped = step_relation::check_recording(
        &recording(),
        &step_relation::NEOVERSE_V2_FEATURES,
        &[],
        None,
    );
    eprintln!("{stepped:?}");
    // The list marks every recorded word unallocated for its instruction, so the relation states its step: undefined.
    assert_eq!(stepped.cases, LISTED_PATTERNS);
    assert_eq!(stepped.stepped(), LISTED_PATTERNS);
    assert_eq!(stepped.lacked, LACKED_CASES);
    assert_eq!(stepped.fetch_faults, 0);
    // The first listed instruction each word decodes as is one it is reserved for, or one whose step gives the same.
    assert_eq!(stepped.by_list, LISTED_PATTERNS);
    assert_eq!(stepped.other_decodings, OTHER_DECODINGS);
    // The one instruction Arm's decode gives each word is one it is reserved for too.
    assert_eq!(stepped.by_decode, LISTED_PATTERNS);
}
