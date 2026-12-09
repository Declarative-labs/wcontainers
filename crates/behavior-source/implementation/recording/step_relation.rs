//! The step relation's own executable reference, `step_reference`, run on what a chip did. Wherever it states a step,
//! the state it gives must be the state the chip gave, memory included: through the recorded instruction alone, through
//! every other listed instruction whose fixed bits the word holds (the relation admits each it decodes as: one no other
//! listed instruction holding the word takes precedence over), through the whole list, and through the one listed
//! instruction Arm's decode gives the word; each on a chip that lacks the encodings the recording chip's features leave
//! out and decides the open cases of the loads and stores it is given choices for.

use std::collections::BTreeMap;
use std::convert::Infallible;

use wcontainers_behavior_source_recording::Recording;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta};
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::step::{
    ChipChoices, fetch, step_reference, step_word,
};
use wcontainers_processor_architecture_arm64::system_register::SystemRegisterChoices;
use wcontainers_processor_architecture_arm64::{
    Arm64, Instruction, InstructionClass, LISTED_INSTRUCTIONS, LoadStoreChoices, User,
    to_lacking_encodings,
};

/// The Arm features of the Neoverse V2 r0p1 (an AWS Graviton4) the recordings were made on that the list's feature
/// column or an optional encoding (FEAT_PMULL's PMULL of doublewords) names: each one Linux shows (`/proc/cpuinfo`), LOR and RAS, which Armv8.1 and Armv8.2 make mandatory and
/// Linux shows neither of,
/// [MTE](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-5-architecture-extension#:~:text=FEAT_MTE%2C%20Memory%20Tagging%20Extension),
/// whose instructions alone it has, and SPE and TRF, which the core's
/// [technical reference manual](https://developer.arm.com/documentation/102375/latest) lists and Linux shows neither of.
pub const NEOVERSE_V2_FEATURES: [&str; 38] = [
    "FEAT_FP",
    "FEAT_AdvSIMD",
    "FEAT_AES",
    "FEAT_PMULL",
    "FEAT_SHA1",
    "FEAT_SHA256",
    "FEAT_CRC32",
    "FEAT_LSE",
    "FEAT_FP16",
    "FEAT_RDM",
    "FEAT_JSCVT",
    "FEAT_FCMA",
    "FEAT_LRCPC",
    "FEAT_SHA3",
    "FEAT_DotProd",
    "FEAT_SHA512",
    "FEAT_SVE",
    "FEAT_FHM",
    "FEAT_LRCPC2",
    "FEAT_FlagM",
    "FEAT_SB",
    "FEAT_PAuth",
    "FEAT_SVE2",
    "FEAT_SVE_AES",
    "FEAT_SVE_PMULL128",
    "FEAT_SVE_BitPerm",
    "FEAT_SVE_SHA3",
    "FEAT_FlagM2",
    "FEAT_FRINTTS",
    "FEAT_I8MM",
    "FEAT_BF16",
    "FEAT_DGH",
    "FEAT_BTI",
    "FEAT_LOR",
    "FEAT_RAS",
    "FEAT_MTE",
    "FEAT_SPE",
    "FEAT_TRF",
];

/// What the reference did with a recording's cases.
#[derive(Default, Debug)]
pub struct Stepped {
    pub cases: usize,
    /// The cases the reference steps with the recorded instruction alone as its table, by the instruction's class.
    pub by_class: BTreeMap<InstructionClass, usize>,
    /// Of those, the cases whose instruction the chip lacks.
    pub lacked: usize,
    /// Of those, the cases whose fetch faulted.
    pub fetch_faults: usize,
    /// The other listed instructions a recorded word decodes as whose step the reference states.
    pub other_decodings: usize,
    /// The cases the reference steps with the whole list as its table.
    pub by_list: usize,
    /// The cases the reference steps with the instruction Arm's decode gives the word as its table.
    pub by_decode: usize,
}

impl Stepped {
    pub fn stepped(&self) -> usize {
        self.by_class.values().sum()
    }
}

/// The state the reference gives from the state before, its memory with the changes the reference made, where it
/// states a step; none where it does not, which `step_reference` proves changes nothing.
fn to_reference_after(
    before: &ExecutionState<'static, Arm64<User>>,
    stepped: bool,
    processor: Processor,
    changes: Vec<MemoryDelta<'static, Arm64<User>>>,
) -> Option<ExecutionState<'static, Arm64<User>>> {
    if !stepped {
        return None;
    }
    let mut memory_mutations = before.memory_mutations.clone();
    memory_mutations.extend(changes);
    Some(ExecutionState {
        processor,
        memory_mutations,
    })
}

type Processor = wcontainers_processor_architecture_arm64::Processor<()>;

/// A step's changes apply after the state's own, every one in order, as the relation's `apply_all` applies them: two
/// overlapping writes leave the second one's bytes where they overlap, and no step leaves none.
#[test]
fn the_reference_state_takes_every_change_of_a_step_in_order() {
    use std::borrow::Cow;
    use wcontainers_processor_architecture_arm64::{
        DataAccess, InstructionFetch, PagePermission, ZERO_PROCESSOR,
    };
    let page = MemoryDelta::PermissionAssignment {
        addresses: 0x1000..0x2000,
        permission: PagePermission::Mapped {
            data_access: DataAccess::ReadWrite,
            instruction_fetch: InstructionFetch::Forbidden,
        },
    };
    let write = |start: u64, bytes: &[u8]| MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Owned(bytes.to_vec()),
    };
    let before = ExecutionState::<'static, Arm64<User>> {
        processor: ZERO_PROCESSOR,
        memory_mutations: vec![page.clone(), write(0x1000, &[7; 8])],
    };
    let after = Processor {
        program_counter: 4,
        ..ZERO_PROCESSOR
    };
    let changes = vec![write(0x1001, &[1, 2, 3, 4]), write(0x1003, &[9, 9])];
    let expected = ExecutionState::<'static, Arm64<User>> {
        processor: after.clone(),
        memory_mutations: vec![page, write(0x1000, &[7, 1, 2, 9, 9, 7, 7, 7])],
    };
    assert!(to_reference_after(&before, true, after.clone(), changes.clone()) == Some(expected));
    assert!(to_reference_after(&before, false, after, changes).is_none());
}

/// [immh](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding/Data-Processing----Scalar-Floating-Point-and-Advanced-SIMD?lang=en#asimdshf),
/// never 0000 in an Advanced SIMD shift by immediate: those words are the modified immediate class's.
const IMMH: Field = Field::new(19, 4);

/// Of the listed instructions the word decodes as, the one Arm's decode gives it: the one inside each other one (it
/// fixes every bit the other fixes, and more), or, of an Advanced SIMD modified immediate and a shift by immediate,
/// the modified immediate, which fixes immh to 0000 where a shift by immediate leaves some of it free and requires it
/// not to be 0000.
///
/// # Panics
///
/// Where no one listed instruction the word decodes as wins over every other.
fn to_decoded(word: u32) -> Instruction<Infallible> {
    let immh = IMMH.to_bits(u32::MAX);
    let wins = |inner: FixedBits, outer: FixedBits| {
        inner.mask & outer.mask == outer.mask
            || (inner.mask & immh == immh
                && IMMH.read(inner.value) == 0
                && outer.mask & immh != immh)
    };
    let decodings: Vec<(Instruction<Infallible>, FixedBits)> = LISTED_INSTRUCTIONS
        .iter()
        .filter_map(|instruction| Some((*instruction, instruction.to_record()?.fixed_bits)))
        .filter(|(_, bits)| bits.is_matching(word))
        .collect();
    match decodings
        .iter()
        .find(|(_, bits)| decodings.iter().all(|(_, other)| wins(*bits, *other)))
    {
        Some((instruction, _)) => *instruction,
        None => panic!("{word:#010x} decodes as {decodings:?}, none inside every other"),
    }
}

/// Checks that wherever the reference states a step of a recorded state on a chip with these features, deciding the open
/// cases of the loads and stores of `decided` with their choices and the system registers with `system`, it gives the
/// state the chip gave, memory included; returns what it stepped.
pub fn check_recording(
    recording: &Recording,
    features: &[&str],
    decided: &[(FixedBits, LoadStoreChoices)],
    system: Option<SystemRegisterChoices>,
) -> Stepped {
    let lacking = to_lacking_encodings(features);
    let mut stepped = Stepped::default();
    for (instruction, before, after) in recording.cases() {
        stepped.cases += 1;
        let agrees =
            |table: &[Instruction<Infallible>],
             reference: Option<ExecutionState<'static, Arm64<User>>>| {
                if let Some(reference) = &reference {
                    assert!(
                        reference == after,
                        "{instruction:?} at {:#x}, table {:?}: the reference gives {:?}, the chip {:?}",
                        before.processor.program_counter,
                        &table[..table.len().min(2)],
                        reference.processor,
                        after.processor
                    );
                }
                reference.is_some()
            };
        // The reference on the state from memory, and on the fetched word, with the table: whether it states a step,
        // which must then be the chip's.
        let from_memory = |table: &[Instruction<Infallible>]| {
            let mut processor = before.processor.clone();
            let mut changes = Vec::new();
            let is_stepped = step_reference(
                &ChipChoices {
                    lacking: &lacking,
                    decided,
                    system,
                },
                &mut processor,
                &before.memory_mutations,
                table,
                &mut changes,
            );
            agrees(
                table,
                to_reference_after(before, is_stepped, processor, changes),
            )
        };
        let from_word = |table: &[Instruction<Infallible>], word| {
            let mut processor = before.processor.clone();
            let mut changes = Vec::new();
            let is_stepped = step_word(
                &ChipChoices {
                    lacking: &lacking,
                    decided,
                    system,
                },
                &mut processor,
                &before.memory_mutations,
                word,
                table,
                &mut changes,
            );
            agrees(
                table,
                to_reference_after(before, is_stepped, processor, changes),
            )
        };
        if from_memory(&[instruction]) {
            let Some(class) = instruction.to_record().map(|record| record.class) else {
                panic!("{instruction:?} is recorded but not listed");
            };
            *stepped.by_class.entry(class).or_default() += 1;
            stepped.lacked += usize::from(!instruction.is_implemented_with(features));
        }
        stepped.by_list += usize::from(from_memory(&LISTED_INSTRUCTIONS));
        let Ok(word) = fetch(&before.memory_mutations, before.processor.program_counter) else {
            stepped.fetch_faults += 1;
            continue;
        };
        stepped.by_decode += usize::from(from_word(&[to_decoded(word)], word));
        for other in LISTED_INSTRUCTIONS {
            if other == instruction
                || other
                    .to_record()
                    .is_none_or(|record| !record.fixed_bits.is_matching(word))
            {
                continue;
            }
            stepped.other_decodings += usize::from(from_word(&[other], word));
        }
    }
    stepped
}
