//! The checked loading's read-back: once a state is prepared in the resident pages the guest holds exactly its bytes
//! and permissions, a value inside a page and a page under tables of every level included, and each way the guest can
//! hold anything else is found alone, on the pages it is found on: a byte, a leaf, a mapped page without a frame, and a
//! page the tables and the machine disagree on.

use std::borrow::Cow;
use std::panic::{AssertUnwindSafe, catch_unwind};

use wcontainers_abi::PAGE_SIZE;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta};
use wcontainers_processor_architecture_arm64::{
    Arm64, ConditionFlags, DataAccess, InstructionFetch, PagePermission, User,
};

use crate::guest_layout::LEAF_LEVEL;
use crate::tests::{BREAKPOINT, CODE, DATA, to_machine, to_state};
use crate::{
    GuestDifferences, KvmSingleStepMachine, MemoryLoading, Resolved, count_resident_pages,
    resolve_memory, to_page_entry, to_unmapped_entry,
};

/// A page past [`DATA`] that the state neither maps nor gives a value.
const UNTOUCHED: u64 = DATA + 4 * PAGE_SIZE;

/// Where the state gives bytes inside the writable page, away from its start, and the bytes.
const VALUE_START: u64 = DATA + 16;
const VALUE: [u8; 4] = [5, 6, 7, 8];

/// A page the state leaves unmapped yet gives bytes on, away from its start, which the guest holds all the same.
const UNMAPPED_VALUE_PAGE: u64 = DATA + 6 * PAGE_SIZE;
const UNMAPPED_VALUE_START: u64 = UNMAPPED_VALUE_PAGE + 8;

/// The unmapped page after [`UNMAPPED_VALUE_PAGE`], on which the state gives bytes that are all zero.
const ZERO_VALUE_PAGE: u64 = UNMAPPED_VALUE_PAGE + PAGE_SIZE;

/// A read-only page whose index is not zero at any level of a 4 KiB granule with four levels: 1 at level 0 (bits
/// 47:39), 2 at level 1 (38:30), 3 at level 2 (29:21) and 4 at level 3 (20:12). The state gives it no bytes.
const FAR: u64 = 1 << 39 | 2 << 30 | 3 << 21 | 4 << 12;

/// Ways the guest can hold other memory than the prepared state's.
#[derive(Clone, Copy, Debug)]
enum Corruption {
    /// None: the guest holds the state.
    Nothing,
    /// The first byte of the code page differs from the word's.
    CodeByte,
    /// A byte of the writable page, which the state leaves zero, is one.
    DataByte,
    /// The first byte the state gives inside the writable page differs.
    ValueByte,
    /// A byte of the far page, which the state leaves zero, is one.
    FarByte,
    /// The unmapped page the state gives bytes on has lost its frame, so the guest holds zeros there.
    LostValueFrame,
    /// A page the state does not touch has a frame holding a byte that is not zero.
    UntouchedFrame,
    /// The unmapped page the state gives only zeros on has lost its frame: the guest holds zeros there all the same.
    LostZeroFrame,
    /// The writable page's entry is read-only.
    Permission,
    /// The far page's entry leads to another frame, which holds the same zeros as its own.
    OtherFrame,
    /// The tables map the untouched page, which has a zeroed frame, and the machine knows it does.
    ExtraLeaf,
    /// The far page is unmapped, and the machine knows it is, yet keeps its frame.
    MissingLeaf,
    /// The far page is unmapped and has no frame, and the machine knows it is unmapped: only the frame is missing.
    FarFrameless,
    /// The writable page is unmapped and has no frame, and the machine knows it is unmapped; its value is lost too.
    DataFrameless,
    /// The machine believes it maps a page the tables do not map.
    UnknownMapping,
    /// The machine has forgotten that it maps the far page.
    ForgottenMapping,
}

/// Each corruption with the differences the check finds, page by page.
fn to_expected(corruption: Corruption) -> GuestDifferences {
    let mut expected = GuestDifferences::default();
    match corruption {
        Corruption::Nothing | Corruption::LostZeroFrame => {}
        Corruption::CodeByte => expected.bytes = vec![CODE],
        Corruption::DataByte | Corruption::ValueByte => expected.bytes = vec![DATA],
        Corruption::FarByte => expected.bytes = vec![FAR],
        Corruption::LostValueFrame => expected.bytes = vec![UNMAPPED_VALUE_PAGE],
        Corruption::UntouchedFrame => expected.bytes = vec![UNTOUCHED],
        Corruption::Permission => expected.leaves = vec![DATA],
        Corruption::OtherFrame | Corruption::MissingLeaf => expected.leaves = vec![FAR],
        Corruption::ExtraLeaf => expected.leaves = vec![UNTOUCHED],
        Corruption::FarFrameless => expected.frameless = vec![FAR],
        Corruption::DataFrameless => {
            expected.bytes = vec![DATA];
            expected.frameless = vec![DATA];
        }
        Corruption::UnknownMapping => expected.unknown_mappings = vec![UNTOUCHED],
        Corruption::ForgottenMapping => expected.unknown_mappings = vec![FAR],
    }
    expected
}

const CORRUPTIONS: [Corruption; 16] = [
    Corruption::Nothing,
    Corruption::CodeByte,
    Corruption::DataByte,
    Corruption::ValueByte,
    Corruption::FarByte,
    Corruption::LostValueFrame,
    Corruption::UntouchedFrame,
    Corruption::LostZeroFrame,
    Corruption::Permission,
    Corruption::OtherFrame,
    Corruption::ExtraLeaf,
    Corruption::MissingLeaf,
    Corruption::FarFrameless,
    Corruption::DataFrameless,
    Corruption::UnknownMapping,
    Corruption::ForgottenMapping,
];

/// Makes the tables leave a page unmapped, as the machine does, and the machine know it.
fn unmap(chip: &mut KvmSingleStepMachine, page: u64) {
    let leaf = chip.resident.mapped[&page];
    chip.write_entry(leaf, to_unmapped_entry(LEAF_LEVEL));
    chip.resident.mapped.remove(&page);
}

fn corrupt(chip: &mut KvmSingleStepMachine, corruption: Corruption) {
    let frame = |chip: &KvmSingleStepMachine, page: u64| chip.resident.frames[&page];
    match corruption {
        Corruption::Nothing => {}
        Corruption::CodeByte => {
            let at = frame(chip, CODE);
            chip.write_bytes(at, &[!BREAKPOINT.to_le_bytes()[0]]);
        }
        Corruption::DataByte => {
            let at = frame(chip, DATA) + 8;
            chip.write_bytes(at, &[1]);
        }
        Corruption::ValueByte => {
            let at = frame(chip, DATA) + (VALUE_START - DATA);
            chip.write_bytes(at, &[!VALUE[0]]);
        }
        Corruption::FarByte => {
            let at = frame(chip, FAR);
            chip.write_bytes(at, &[1]);
        }
        Corruption::LostValueFrame => {
            chip.resident.frames.remove(&UNMAPPED_VALUE_PAGE);
        }
        Corruption::UntouchedFrame => {
            let at = chip.find_frame(UNTOUCHED) + PAGE_SIZE - 1;
            chip.write_bytes(at, &[1]);
        }
        Corruption::LostZeroFrame => {
            chip.resident.frames.remove(&ZERO_VALUE_PAGE);
        }
        Corruption::Permission => {
            let leaf = chip.resident.mapped[&DATA];
            let entry = to_page_entry(
                frame(chip, DATA),
                DataAccess::ReadOnly,
                InstructionFetch::Forbidden,
            );
            chip.write_entry(leaf, entry);
        }
        Corruption::OtherFrame => {
            // A frame of a page the state does not touch, which holds zeros as the far page's does.
            let other = chip.find_frame(UNTOUCHED);
            chip.resident.frames.remove(&UNTOUCHED);
            let leaf = chip.resident.mapped[&FAR];
            let entry = to_page_entry(other, DataAccess::ReadOnly, InstructionFetch::Forbidden);
            chip.write_entry(leaf, entry);
        }
        Corruption::ExtraLeaf => {
            let permission = PagePermission::Mapped {
                data_access: DataAccess::ReadWrite,
                instruction_fetch: InstructionFetch::Forbidden,
            };
            chip.write_resident_permission(&(UNTOUCHED..UNTOUCHED + PAGE_SIZE), permission);
        }
        Corruption::MissingLeaf => unmap(chip, FAR),
        Corruption::FarFrameless => {
            unmap(chip, FAR);
            chip.resident.frames.remove(&FAR);
        }
        Corruption::DataFrameless => {
            unmap(chip, DATA);
            chip.resident.frames.remove(&DATA);
        }
        Corruption::UnknownMapping => {
            let leaf = chip.resident.mapped[&DATA];
            chip.resident.mapped.insert(UNTOUCHED, leaf);
        }
        Corruption::ForgottenMapping => {
            chip.resident.mapped.remove(&FAR);
        }
    }
}

/// The state the check is run on: [`BREAKPOINT`] at [`CODE`], the writable page with [`VALUE`] inside it, values on two
/// unmapped pages, one of them all zeros, and the far read-only page.
fn to_checked_state() -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(BREAKPOINT, DATA, ConditionFlags::empty());
    state.memory_mutations.extend([
        MemoryDelta::ValueAssignment {
            start: VALUE_START,
            bytes: Cow::Owned(VALUE.to_vec()),
        },
        MemoryDelta::ValueAssignment {
            start: UNMAPPED_VALUE_START,
            bytes: Cow::Owned(VALUE.to_vec()),
        },
        MemoryDelta::ValueAssignment {
            start: ZERO_VALUE_PAGE + 8,
            bytes: Cow::Owned(vec![0; 4]),
        },
        MemoryDelta::PermissionAssignment {
            addresses: FAR..FAR + PAGE_SIZE,
            permission: PagePermission::Mapped {
                data_access: DataAccess::ReadOnly,
                instruction_fetch: InstructionFetch::Forbidden,
            },
        },
    ]);
    state
}

/// Prepares the state in a checked machine's resident pages, as a run does before it checks them.
fn to_prepared(state: &ExecutionState<'static, Arm64<User>>) -> (KvmSingleStepMachine, Resolved) {
    let mut chip = to_machine(MemoryLoading::Checked);
    let mut resolved = Resolved::default();
    if let Err(refusal) = resolve_memory(&state.memory_mutations, &mut resolved) {
        panic!("the state resolves: {refusal:?}");
    }
    let Some(pages) = count_resident_pages(&state.memory_mutations, &resolved.mapped) else {
        panic!("the resident pages hold the state");
    };
    chip.prepare(&state.processor, &state.memory_mutations, &resolved, pages);
    (chip, resolved)
}

#[test]
#[ignore = "needs KVM"]
fn the_guest_check_finds_each_way_the_guest_holds_other_memory_alone() {
    let state = to_checked_state();
    for corruption in CORRUPTIONS {
        let (mut chip, resolved) = to_prepared(&state);
        corrupt(&mut chip, corruption);
        assert_eq!(
            chip.check_guest_holds(&state.memory_mutations, &resolved),
            to_expected(corruption),
            "{corruption:?}"
        );
    }
}

/// A checked machine stops with the differences where the guest holds other memory than the next state's: a byte of
/// a page both states keep, which the incremental load does not write again, is found before the instruction runs.
#[test]
#[ignore = "needs KVM"]
fn a_checked_run_stops_where_the_guest_holds_other_memory() {
    let state = to_checked_state();
    for (corrupted, stops) in [(false, false), (true, true)] {
        let mut chip = to_machine(MemoryLoading::Checked);
        if let Err(refusal) = chip.execute_single_instruction(state.clone()) {
            panic!("the chip refused a state it runs: {refusal:?}");
        }
        if corrupted {
            let at = chip.resident.frames[&FAR];
            chip.write_bytes(at, &[1]);
        }
        let ran = catch_unwind(AssertUnwindSafe(|| {
            chip.execute_single_instruction(state.clone()).is_ok()
        }));
        match ran {
            Ok(ran) => assert_eq!((ran, stops), (true, false), "corrupted {corrupted}"),
            Err(panic) => {
                let message = panic.downcast_ref::<String>().cloned().unwrap_or_default();
                assert!(stops, "corrupted {corrupted}: {message}");
                let found = GuestDifferences {
                    bytes: vec![FAR],
                    ..GuestDifferences::default()
                };
                assert_eq!(
                    message,
                    format!(
                        "checked loading: the guest holds memory other than the state's: {found:#x?}"
                    )
                );
            }
        }
    }
}
