//! The checked loading's read-back: once a state is prepared in the resident pages the guest holds exactly its bytes
//! and permissions, a value inside a page and a page under tables of every level included, and each way the guest can
//! hold anything else, a byte, a permission, a page without a frame or a page the machine does not know it maps, makes
//! the check fail.

use std::borrow::Cow;

use wcontainers_abi::PAGE_SIZE;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta};
use wcontainers_processor_architecture_arm64::{
    Arm64, ConditionFlags, DataAccess, InstructionFetch, PagePermission, User,
};

use crate::guest_layout::LEAF_LEVEL;
use crate::tests::{BREAKPOINT, CODE, DATA, to_machine, to_state};
use crate::{
    KvmSingleStepMachine, MemoryLoading, Resolved, count_resident_pages, resolve_memory,
    to_page_entry, to_unmapped_entry,
};

/// A page past [`DATA`] that the state neither maps nor gives a value.
const UNTOUCHED: u64 = DATA + 4 * PAGE_SIZE;

/// Where the state gives bytes inside the writable page, away from its start, and the bytes.
const VALUE_START: u64 = DATA + 16;
const VALUE: [u8; 4] = [5, 6, 7, 8];

/// A page the state leaves unmapped yet gives bytes on, away from its start, which the guest holds all the same.
const UNMAPPED_VALUE_PAGE: u64 = DATA + 6 * PAGE_SIZE;
const UNMAPPED_VALUE_START: u64 = UNMAPPED_VALUE_PAGE + 8;

/// A read-only page whose index is not zero at any level of a 4 KiB granule with four levels: 1 at level 0 (bits
/// 47:39), 2 at level 1 (38:30), 3 at level 2 (29:21) and 4 at level 3 (20:12).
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
    /// The writable page's entry is read-only.
    Permission,
    /// The writable page is unmapped and has no frame, while the state maps it.
    Frameless,
    /// The machine believes it maps a page the tables do not map.
    UnknownMapping,
}

const CORRUPTIONS: [(Corruption, bool); 10] = [
    (Corruption::Nothing, true),
    (Corruption::CodeByte, false),
    (Corruption::DataByte, false),
    (Corruption::ValueByte, false),
    (Corruption::FarByte, false),
    (Corruption::LostValueFrame, false),
    (Corruption::UntouchedFrame, false),
    (Corruption::Permission, false),
    (Corruption::Frameless, false),
    (Corruption::UnknownMapping, false),
];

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
        Corruption::Permission => {
            let leaf = chip.resident.mapped[&DATA];
            let entry = to_page_entry(
                frame(chip, DATA),
                DataAccess::ReadOnly,
                InstructionFetch::Forbidden,
            );
            chip.write_entry(leaf, entry);
        }
        Corruption::Frameless => {
            let leaf = chip.resident.mapped[&DATA];
            chip.write_entry(leaf, to_unmapped_entry(LEAF_LEVEL));
            chip.resident.mapped.remove(&DATA);
            chip.resident.frames.remove(&DATA);
        }
        Corruption::UnknownMapping => {
            let leaf = chip.resident.mapped[&DATA];
            chip.resident.mapped.insert(UNTOUCHED, leaf);
        }
    }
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
    chip.start_batch();
    chip.prepare(&state.processor, &state.memory_mutations, &resolved, pages);
    (chip, resolved)
}

#[test]
#[ignore = "needs KVM"]
fn the_guest_check_fails_on_each_way_the_guest_holds_other_memory() {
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
        MemoryDelta::PermissionAssignment {
            addresses: FAR..FAR + PAGE_SIZE,
            permission: PagePermission::Mapped {
                data_access: DataAccess::ReadOnly,
                instruction_fetch: InstructionFetch::Forbidden,
            },
        },
    ]);
    for (corruption, holds) in CORRUPTIONS {
        let (mut chip, resolved) = to_prepared(&state);
        corrupt(&mut chip, corruption);
        assert_eq!(
            chip.check_guest_holds(&state.memory_mutations, &resolved),
            holds,
            "{corruption:?}"
        );
    }
}
