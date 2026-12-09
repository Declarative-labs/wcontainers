//! The step relation's own executable reference against what chips did: the fetch of a word from every kind of address,
//! and the committed recordings of the first slice.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use wcontainers_behavior_source_recording::{
    FETCH_PAGE, FETCHED_INSTRUCTION, FETCHED_WORD, HALF_WORD, ONE_BYTE, PAGE, Recording,
    UNMAPPED_PAGE, UPPER_HALF, to_fetch_states,
};
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_precise_instruction_set_apple_m5::AppleM5;
use wcontainers_precise_instruction_set_neoverse_v2::NeoverseV2;
use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture, Simulator};
use wcontainers_processor_architecture_arm64::encoding::FixedBits;
use wcontainers_processor_architecture_arm64::{
    Arm64, Exception, FaultStatus, INSTRUCTION_SIZE, InstructionClass, LoadStoreChoices,
    LoadStoreInstruction, PreciseInstruction, User, to_lacking_encodings,
};

mod step_relation;

/// What a Neoverse V2 under KVM did with each fetch state, written by `record -- <folder> fetch`.
const COMMITTED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/neoverse-v2-fetch");

/// The committed recordings of the first slice, one for each chip.
const FIRST_SLICE: [&str; 2] = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/neoverse-v2"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/apple-m5"),
];

/// The Arm features of the Apple M5 the recordings were made on that the list's feature column or an optional encoding
/// (FEAT_PMULL's PMULL of doublewords) names: each one macOS shows (`sysctl hw.optional.arm`), and FEAT_FP, which its
/// FEAT_AdvSIMD needs.
const APPLE_M5_FEATURES: [&str; 39] = [
    "FEAT_CRC32",
    "FEAT_FlagM",
    "FEAT_FlagM2",
    "FEAT_FHM",
    "FEAT_DotProd",
    "FEAT_SHA3",
    "FEAT_RDM",
    "FEAT_LSE",
    "FEAT_SHA256",
    "FEAT_SHA512",
    "FEAT_SHA1",
    "FEAT_AES",
    "FEAT_PMULL",
    "FEAT_SB",
    "FEAT_FRINTTS",
    "FEAT_LRCPC",
    "FEAT_LRCPC2",
    "FEAT_FCMA",
    "FEAT_JSCVT",
    "FEAT_PAuth",
    "FEAT_BF16",
    "FEAT_I8MM",
    "FEAT_WFxT",
    "FEAT_CSSC",
    "FEAT_HBC",
    "FEAT_AdvSIMD",
    "FEAT_FP16",
    "FEAT_BTI",
    "FEAT_SME",
    "FEAT_SME2",
    "FEAT_SME2p1",
    "FEAT_MTE",
    "FEAT_MTE2",
    "FEAT_SME_F64F64",
    "FEAT_SME_I16I64",
    "FEAT_SME_F16F16",
    "FEAT_SME_B16B16",
    "FEAT_SVE_B16B16",
    "FEAT_FP",
];

/// The features of each chip of the first slice, in the order of `FIRST_SLICE`.
const FIRST_SLICE_FEATURES: [&[&str]; 2] =
    [&step_relation::NEOVERSE_V2_FEATURES, &APPLE_M5_FEATURES];

/// The fetch recording every test reads: made now from this host's chip where it has one, else the committed one.
static FOLDER: LazyLock<PathBuf> =
    LazyLock::new(|| record_chip().unwrap_or_else(|| PathBuf::from(COMMITTED)));

/// Records the fetch states on this host's chip into a folder of the test's own.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
fn record_chip() -> Option<PathBuf> {
    use wcontainers_behavior_source_kvm_single_step::KvmSingleStepMachine;

    let mut chip = KvmSingleStepMachine::new().ok()?;
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("recording-chip-fetch");
    if let Err(error) = std::fs::remove_dir_all(&folder)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        panic!("emptying {}: {error}", folder.display());
    }
    if let Err(error) = std::fs::create_dir_all(&folder) {
        panic!("making {}: {error}", folder.display());
    }
    let recording = match Recording::record_fetch(&mut chip) {
        Ok(recording) => recording,
        Err(refusal) => panic!("the chip did not run a fetch state: {refusal:?}"),
    };
    if let Err(error) = recording.write(&folder) {
        panic!("writing into {}: {error}", folder.display());
    }
    eprintln!(
        "recorded {} fetch states of this host's chip into {}",
        recording.count_cases(),
        folder.display()
    );
    Some(folder)
}

#[cfg(not(all(target_arch = "aarch64", target_os = "linux")))]
fn record_chip() -> Option<PathBuf> {
    None
}

fn read(folder: &Path) -> Recording {
    match Recording::read(folder) {
        Ok(recording) => recording,
        Err(error) => panic!("reading {}: {error}", folder.display()),
    }
}

/// Of the fetch states, the ones whose word is fetched: at the first and at the last word of an executable page.
const FETCHED_STATES: usize = 2;

#[test]
fn every_fetch_state_steps_through_the_step_relation_as_the_chip_did() {
    let recording = read(&FOLDER);
    // The fetch states are a Neoverse V2's: this host's or the committed ones.
    let stepped =
        step_relation::check_recording(&recording, &step_relation::NEOVERSE_V2_FEATURES, &[], None);
    eprintln!("{stepped:?}");
    let states = to_fetch_states().len();
    // A fetch that faults is a step of its own; a fetched ADD is integer, which the relation states.
    assert_eq!(stepped.cases, states);
    assert_eq!(stepped.stepped(), states);
    assert_eq!(stepped.by_list, states);
    assert_eq!(stepped.by_decode, FETCHED_STATES);
    assert_eq!(stepped.fetch_faults, states - FETCHED_STATES);
    // Every chip has ADD, so no chip's features change a step of the fetch states.
    assert_eq!(stepped.lacked, 0);
    assert!(!FETCHED_INSTRUCTION.is_optional());
    // ADD X1, X1, #1 decodes as no other listed instruction.
    assert_eq!(stepped.other_decodings, 0);
}

/// What Arm documents for each fetch state, in order: the program counter, and the exception the fetch raises or none
/// where ADD X1, X1, #1 completes. A misaligned program counter is a PC alignment fault before any translation
/// ([AArch64.CheckPCAlignment](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-exclusive?lang=en#AArch64.CheckPCAlignment.0));
/// a page with no entry is a level 3 translation fault, one that forbids execution a level 3 permission fault, and an
/// address outside the lower 48 bits a level 0 translation fault, E0PD1 covering the upper half.
fn to_documented_outcomes() -> [(u64, Option<Exception>); 12] {
    let last = Arm64::<User>::ADDRESSABLE.end;
    let alignment = |address| Some(Exception::ProgramCounterAlignmentFault { address });
    let abort = |status, address| Some(Exception::InstructionAbort { status, address });
    let upper = UPPER_HALF + FETCH_PAGE;
    [
        (FETCH_PAGE, None),
        (FETCH_PAGE + PAGE - INSTRUCTION_SIZE, None),
        (FETCH_PAGE + HALF_WORD, alignment(FETCH_PAGE + HALF_WORD)),
        (FETCH_PAGE + ONE_BYTE, alignment(FETCH_PAGE + ONE_BYTE)),
        (
            UNMAPPED_PAGE,
            abort(FaultStatus::TranslationFaultLevel3, UNMAPPED_PAGE),
        ),
        (
            UNMAPPED_PAGE + HALF_WORD,
            alignment(UNMAPPED_PAGE + HALF_WORD),
        ),
        (
            FETCH_PAGE,
            abort(FaultStatus::PermissionFaultLevel3, FETCH_PAGE),
        ),
        (
            FETCH_PAGE,
            abort(FaultStatus::PermissionFaultLevel3, FETCH_PAGE),
        ),
        (last, abort(FaultStatus::TranslationFaultLevel0, last)),
        (last + HALF_WORD, alignment(last + HALF_WORD)),
        (upper, abort(FaultStatus::TranslationFaultLevel0, upper)),
        (upper + HALF_WORD, alignment(upper + HALF_WORD)),
    ]
}

/// The register ADD X1, X1, #1 writes.
const X1: usize = 1;

#[test]
fn every_fetch_state_gives_what_arm_documents() {
    let recording = read(&FOLDER);
    let cases: Vec<_> = recording.cases().collect();
    let outcomes = to_documented_outcomes();
    assert_eq!(cases.len(), outcomes.len());
    for ((_, before, after), (program_counter, exception)) in cases.into_iter().zip(outcomes) {
        assert_eq!(before.processor.program_counter, program_counter);
        // Only the code page is mapped, and it holds the word in each of its words.
        let [
            MemoryDelta::PermissionAssignment { addresses, .. },
            MemoryDelta::ValueAssignment { start, bytes },
        ] = &before.memory_mutations[..]
        else {
            panic!(
                "{program_counter:#x}: {} memory changes",
                before.memory_mutations.len()
            );
        };
        assert_eq!(
            (addresses.clone(), *start),
            (FETCH_PAGE..FETCH_PAGE + PAGE, FETCH_PAGE)
        );
        assert_eq!(bytes.len() as u64, PAGE);
        assert!(
            bytes
                .chunks(FETCHED_WORD.to_le_bytes().len())
                .all(|word| *word == FETCHED_WORD.to_le_bytes())
        );
        assert_eq!(after.processor.exception, exception, "{program_counter:#x}");
        let (next, x1) = match exception {
            None => (program_counter + INSTRUCTION_SIZE, 1),
            Some(_) => (program_counter, 0),
        };
        assert_eq!(
            (
                after.processor.program_counter,
                after.processor.general_purpose_registers[X1]
            ),
            (next, x1),
            "{program_counter:#x}"
        );
    }
}

#[test]
fn every_known_behavior_of_the_fetched_instruction_gives_what_the_chip_gave() {
    let mut checked = 0;
    for (instruction, before, after) in read(&FOLDER).cases() {
        assert!(instruction == FETCHED_INSTRUCTION);
        for precise in Arm64::<User>::list_known_behaviors(instruction) {
            let Ok(expected) = precise.simulate_state(before.clone());
            checked += 1;
            assert!(
                after.meets_expectations(&expected),
                "{precise:?} at {:#x}: gives {:?}, the chip {:?}",
                before.processor.program_counter,
                expected.processor.processor,
                after.processor
            );
        }
    }
    assert!(checked >= to_fetch_states().len());
}

/// The cases of each first slice recording the relation states the step of on a chip that decides no load or store:
/// those of ADD (shifted register), ADDS (shifted register) and CSEL, which are integer; LDR, STR, STP, BRK, RDVL and MRS
/// of CTR_EL0 it leaves to the Simulator.
const FIRST_SLICE_STEPPED: [usize; 2] = [17280, 17280];

/// The listed encodings each chip of the first slice lacks, by the list's feature column: 1835 on the Neoverse V2 and
/// 1319 on the Apple M5.
const FIRST_SLICE_LACKED: [usize; 2] = [1835, 1319];

#[test]
fn each_chip_lacks_the_encodings_its_features_leave_out() {
    assert_eq!(
        FIRST_SLICE_FEATURES.map(|features| to_lacking_encodings(features).len()),
        FIRST_SLICE_LACKED
    );
}

/// The check takes the recording chip's own features: on a chip without SVE and SME, RDVL is undefined, which the
/// Neoverse V2 of the first slice did not find it.
#[test]
#[should_panic(expected = "Rdvl at 0x1000, table [Rdvl]: the reference gives")]
fn a_chip_without_the_recording_chips_features_disagrees_with_its_recording() {
    step_relation::check_recording(&read(Path::new(FIRST_SLICE[0])), &[], &[], None);
}

#[test]
fn every_state_of_the_first_slice_steps_through_the_step_relation_as_each_chip_did() {
    let stepped = std::array::from_fn::<_, 2, _>(|index| {
        step_relation::check_recording(
            &read(Path::new(FIRST_SLICE[index])),
            FIRST_SLICE_FEATURES[index],
            &[],
            None,
        )
    });
    eprintln!("{stepped:?}");
    for (folder, (stepped, expected)) in FIRST_SLICE
        .iter()
        .zip(stepped.iter().zip(FIRST_SLICE_STEPPED))
    {
        assert!(
            stepped
                .by_class
                .keys()
                .eq([InstructionClass::DataProcessingRegister].iter()),
            "{folder}"
        );
        assert_eq!(stepped.stepped(), expected, "{folder}");
        assert_eq!(
            (
                stepped.by_list,
                stepped.fetch_faults,
                stepped.other_decodings
            ),
            (expected, 0, 0),
            "{folder}"
        );
        assert_eq!(stepped.by_decode, expected, "{folder}");
        // Each chip has every instruction of the slice: RDVL through SVE on the one, SME on the other.
        assert_eq!(stepped.lacked, 0, "{folder}");
    }
}

/// The choices a chip's behaviors make in the open cases of each load or store of its recording, by its fixed bits.
fn to_decided(
    recording: &Recording,
    chip: &impl PreciseInstructionSet<Arm64<User>>,
) -> Vec<(FixedBits, LoadStoreChoices)> {
    let mut decided: Vec<(FixedBits, LoadStoreChoices)> = Vec::new();
    for (instruction, _, _) in recording.cases() {
        if let PreciseInstruction::LoadStore { choices, .. } = chip.to_precise(instruction)
            && let Some(record) = instruction.to_record()
            && !decided.iter().any(|(fixed, _)| *fixed == record.fixed_bits)
        {
            decided.push((record.fixed_bits, choices));
        }
    }
    decided
}

/// With each chip's choices for its loads and stores, the relation also states the step of every LDR, STR and STP case
/// of its first slice recording, and gives the state the chip gave, memory included.
#[test]
fn every_load_and_store_of_the_first_slice_steps_through_the_step_relation_with_its_chips_choices()
{
    let recordings = FIRST_SLICE.map(|folder| read(Path::new(folder)));
    let decided = [
        to_decided(&recordings[0], &NeoverseV2),
        to_decided(&recordings[1], &AppleM5),
    ];
    for (index, recording) in recordings.iter().enumerate() {
        let loads_and_stores = recording
            .cases()
            .filter(|(instruction, _, _)| LoadStoreInstruction::new(*instruction).is_some())
            .count();
        assert!(loads_and_stores > 0, "{}", FIRST_SLICE[index]);
        let stepped = step_relation::check_recording(
            recording,
            FIRST_SLICE_FEATURES[index],
            &decided[index],
            None,
        );
        assert_eq!(
            stepped.by_class.get(&InstructionClass::LoadsAndStores),
            Some(&loads_and_stores),
            "{}",
            FIRST_SLICE[index]
        );
        assert_eq!(
            stepped
                .by_class
                .get(&InstructionClass::DataProcessingRegister),
            Some(&FIRST_SLICE_STEPPED[index]),
            "{}",
            FIRST_SLICE[index]
        );
        let expected = loads_and_stores + FIRST_SLICE_STEPPED[index];
        assert_eq!(
            (
                stepped.stepped(),
                stepped.by_list,
                stepped.by_decode,
                stepped.fetch_faults,
                stepped.lacked
            ),
            (expected, expected, expected, 0, 0),
            "{}",
            FIRST_SLICE[index]
        );
    }
}
