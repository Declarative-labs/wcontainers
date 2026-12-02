//! The step relation's own executable reference against what chips did: the fetch of a word from every kind of address,
//! and the committed recordings of the first slice.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use wcontainers_behavior_source_recording::{FETCHED_INSTRUCTION, Recording, to_fetch_states};
use wcontainers_processor_architecture::{ProcessorArchitecture, Simulator};
use wcontainers_processor_architecture_arm64::{Arm64, InstructionClass, User};

mod step_relation;

/// What a Neoverse V2 under KVM did with each fetch state, written by `record -- <folder> fetch`.
const COMMITTED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/neoverse-v2-fetch");

/// The committed recordings of the first slice, one for each chip.
const FIRST_SLICE: [&str; 2] = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/neoverse-v2"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/apple-m5"),
];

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
    let stepped = step_relation::check_recording(&recording);
    eprintln!("{stepped:?}");
    let states = to_fetch_states().len();
    // A fetch that faults is a step of its own; a fetched ADD is integer, which the relation states.
    assert_eq!(stepped.cases, states);
    assert_eq!(stepped.stepped(), states);
    assert_eq!(stepped.by_list, states);
    assert_eq!(stepped.fetch_faults, states - FETCHED_STATES);
    // ADD X1, X1, #1 decodes as no other listed instruction.
    assert_eq!(stepped.other_decodings, 0);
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

/// The cases of each first slice recording the relation states the step of: those of ADD (shifted register), ADDS
/// (shifted register) and CSEL, which are integer; LDR, STR, STP, BRK, RDVL and MRS of CTR_EL0 it leaves to the
/// Simulator.
const FIRST_SLICE_STEPPED: [usize; 2] = [17280, 17280];

#[test]
fn every_state_of_the_first_slice_steps_through_the_step_relation_as_each_chip_did() {
    let stepped =
        FIRST_SLICE.map(|folder| step_relation::check_recording(&read(Path::new(folder))));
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
    }
}
