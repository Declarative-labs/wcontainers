//! Each loading mode gives the guest exactly the state's tables and frames, state after state: read back by a table
//! walker written here from Arm's VMSAv8-64 stage 1 descriptor format for a 4 KiB granule and four levels, against a
//! model that applies each change in order. Neither shares code with the machine's.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use wcontainers_abi::PAGE_SIZE;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta};
use wcontainers_processor_architecture_arm64::{
    Arm64, ConditionFlags, DataAccess, InstructionFetch, PagePermission, User,
};
use wcontainers_volatile_bytes::VolatileBytes;

use crate::paging_tests::{
    ACCESSED, EL0_ACCESS, INNER_SHAREABLE, NOT_GLOBAL, PXN, READ_ONLY, TABLE_OR_PAGE, UXN, VALID,
};
use crate::tests::{BREAKPOINT, CODE, DATA, to_machine, to_state};
use crate::{ARENA, KvmSingleStepMachine, MemoryLoading, RESIDENT_SLOT};

/// The guest-physical address guest memory starts at, where the machine asks KVM to put it.
const GUEST_MEMORY_START: u64 = 1 << 30;

/// Bits 47:12 of a table, block or page descriptor of a 4 KiB granule: the next table's or the output's address.
pub(crate) const OUTPUT_ADDRESS: u64 = 0x0000_FFFF_FFFF_F000;

/// TTBR0_EL1's ASID, bits 63:48, and its BADDR, bits 47:1 (the top table is 4 KiB aligned, so bits 11:1 are zero).
const ASID_SHIFT: u32 = 48;
pub(crate) const TABLE_BASE: u64 = 0x0000_FFFF_FFFF_FFFE;

/// Entries in a table of a 4 KiB granule, and the bits of address each level resolves: 47:39, 38:30, 29:21, 20:12.
const ENTRIES: u64 = 512;
const LEVEL_SHIFTS: [u32; 4] = [39, 30, 21, 12];

/// [STR X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const STORE: u32 = 0xF900_0020;
/// What X0 holds in the state that stores, a value with no zero byte, and where it stores it.
const STORED: u64 = 0x1122_3344_5566_7788;
const STORED_AT: u64 = DATA + 40;

/// Pages whose index differs from [`DATA`]'s at every level above the last, or at level 3 alone, so that the walk
/// passes through tables of each level that hold more than one entry.
const FAR: u64 = 1 << 39 | 2 << 30 | 3 << 21 | 4 << 12;
const FAR_TOO: u64 = FAR + PAGE_SIZE;
const OTHER_TABLE: u64 = 5 << 30 | 7 << 12;

/// The page after [`DATA`], which a value reaches across the end of [`DATA`].
const NEXT: u64 = DATA + PAGE_SIZE;

/// What the walk found under a translation table base.
#[derive(Debug, Default)]
pub(crate) struct Walk {
    /// Each page descriptor at level 3, by the virtual page it maps.
    pub(crate) pages: BTreeMap<u64, u64>,
    /// The tables that hold a valid page descriptor somewhere under them, each once.
    pub(crate) tables: BTreeSet<u64>,
    /// Tables under which no page descriptor lies, walked once each.
    pub(crate) empty: BTreeSet<u64>,
    /// Everything else the format allows that the guest's tables must not hold: a block at level 1 or 2 (bits 1:0 01),
    /// a block at level 0, and a table that holds pages reached twice, by the level and address of its descriptor.
    pub(crate) unexpected: Vec<(usize, u64)>,
}

/// Reads one 8-byte descriptor at a guest-physical address.
pub(crate) fn read_descriptor(chip: &KvmSingleStepMachine, at: u64) -> u64 {
    let mut bytes = [0; 8];
    assert_eq!(
        chip.memory.read_at(at - GUEST_MEMORY_START, &mut bytes),
        8,
        "{at:#x}"
    );
    u64::from_le_bytes(bytes)
}

/// Reads one page of guest-physical memory.
pub(crate) fn read_page(chip: &KvmSingleStepMachine, at: u64) -> Vec<u8> {
    let mut bytes = vec![0; PAGE_SIZE as usize];
    assert_eq!(
        chip.memory.read_at(at - GUEST_MEMORY_START, &mut bytes),
        PAGE_SIZE as usize,
        "{at:#x}"
    );
    bytes
}

/// Walks the table at the level, whose first entry maps the virtual address, and gives whether a page lies under it.
pub(crate) fn walk(
    chip: &KvmSingleStepMachine,
    table: u64,
    level: usize,
    base: u64,
    found: &mut Walk,
) -> bool {
    let mut holds_pages = false;
    for index in 0..ENTRIES {
        let descriptor = read_descriptor(chip, table + 8 * index);
        let address = base | index << LEVEL_SHIFTS[level];
        if descriptor & VALID == 0 {
            continue;
        }
        let table_or_page = descriptor & TABLE_OR_PAGE != 0;
        if level == 3 {
            // Bits 1:0 01 at level 3 are reserved and translate as invalid.
            if table_or_page {
                found.pages.insert(address, descriptor);
                holds_pages = true;
            }
            continue;
        }
        if !table_or_page {
            found.unexpected.push((level, address));
            continue;
        }
        let next = descriptor & OUTPUT_ADDRESS;
        if found.empty.contains(&next) {
            continue;
        }
        if found.tables.contains(&next) {
            found.unexpected.push((level, address));
            continue;
        }
        if walk(chip, next, level + 1, address, found) {
            found.tables.insert(next);
            holds_pages = true;
        } else {
            found.empty.insert(next);
        }
    }
    holds_pages
}

/// The descriptor bits of a page of the permission, without its output address: valid, a page, attribute index 0,
/// inner shareable, accessed, not global, never executable at EL1, AP[2:1] and UXN as the permission has them.
fn to_page_bits(data_access: DataAccess, instruction_fetch: InstructionFetch) -> u64 {
    let access = match data_access {
        DataAccess::Forbidden => 0,
        DataAccess::ReadWrite => EL0_ACCESS,
        DataAccess::ReadOnly => EL0_ACCESS | READ_ONLY,
    };
    let fetch = match instruction_fetch {
        InstructionFetch::Forbidden => UXN,
        InstructionFetch::Allowed => 0,
    };
    VALID | TABLE_OR_PAGE | INNER_SHAREABLE | ACCESSED | NOT_GLOBAL | PXN | access | fetch
}

/// The memory a list of changes leaves, each applied in order: the permission of each mapped page, and the bytes of
/// each page a value reaches (every other byte is zero).
#[derive(Default)]
struct Model {
    mapped: BTreeMap<u64, (DataAccess, InstructionFetch)>,
    bytes: BTreeMap<u64, Vec<u8>>,
}

impl Model {
    fn apply(&mut self, delta: &MemoryDelta<'_, Arm64<User>>) {
        match delta {
            MemoryDelta::PermissionAssignment {
                addresses,
                permission,
            } => {
                let pages = addresses.start..addresses.end;
                match *permission {
                    PagePermission::Mapped {
                        data_access,
                        instruction_fetch,
                    } => {
                        for page in pages.step_by(PAGE_SIZE as usize) {
                            self.mapped.insert(page, (data_access, instruction_fetch));
                        }
                    }
                    PagePermission::Unmapped => self.mapped.retain(|page, _| !pages.contains(page)),
                }
            }
            MemoryDelta::ValueAssignment { start, bytes } => {
                for (offset, byte) in (0..).zip(bytes.iter()) {
                    let address = start + offset;
                    let page = address - address % PAGE_SIZE;
                    let held = self
                        .bytes
                        .entry(page)
                        .or_insert_with(|| vec![0; PAGE_SIZE as usize]);
                    held[(address % PAGE_SIZE) as usize] = *byte;
                }
            }
        }
    }

    fn page_bytes(&self, page: u64) -> Vec<u8> {
        self.bytes
            .get(&page)
            .cloned()
            .unwrap_or_else(|| vec![0; PAGE_SIZE as usize])
    }
}

fn value(start: u64, bytes: &[u8]) -> MemoryDelta<'static, Arm64<User>> {
    MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Owned(bytes.to_vec()),
    }
}

fn permission(
    pages: std::ops::Range<u64>,
    data_access: DataAccess,
    instruction_fetch: InstructionFetch,
) -> MemoryDelta<'static, Arm64<User>> {
    MemoryDelta::PermissionAssignment {
        addresses: pages,
        permission: PagePermission::Mapped {
            data_access,
            instruction_fetch,
        },
    }
}

/// The states run one after another, each with what its instruction stores: BRK at [`CODE`] (nothing) unless named.
fn to_states() -> Vec<(ExecutionState<'static, Arm64<User>>, Option<(u64, u64)>)> {
    let breakpoint = || to_state(BREAKPOINT, DATA, ConditionFlags::empty());
    let mut first = breakpoint();
    first.memory_mutations.extend([
        value(DATA + 16, &[5, 6, 7, 8]),
        permission(
            FAR..FAR + PAGE_SIZE,
            DataAccess::ReadOnly,
            InstructionFetch::Forbidden,
        ),
        value(FAR + 100, &[9; 3]),
        // Bytes on an unmapped page: no instruction reaches them.
        value(DATA + 6 * PAGE_SIZE, &[1, 2]),
    ]);
    // Another permission for the writable page, the far page unmapped and its neighbor mapped, a page under another
    // level 1 entry, other bytes, and a value across the end of the data page onto a page with no data access.
    let mut second = breakpoint();
    second.memory_mutations.extend([
        permission(
            DATA..DATA + PAGE_SIZE,
            DataAccess::ReadOnly,
            InstructionFetch::Allowed,
        ),
        permission(
            FAR_TOO..FAR_TOO + PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Allowed,
        ),
        permission(
            OTHER_TABLE..OTHER_TABLE + PAGE_SIZE,
            DataAccess::Forbidden,
            InstructionFetch::Forbidden,
        ),
        permission(
            NEXT..NEXT + PAGE_SIZE,
            DataAccess::Forbidden,
            InstructionFetch::Allowed,
        ),
        value(DATA + 16, &[0xA, 0xB]),
        value(NEXT - 2, &[0xC1, 0xC2, 0xC3, 0xC4]),
        value(OTHER_TABLE + PAGE_SIZE - 1, &[0xEE]),
    ]);
    let mut store = to_state(STORE, STORED_AT, ConditionFlags::empty());
    store.processor.general_purpose_registers[0] = STORED;
    store.memory_mutations.push(value(DATA + 16, &[5, 6, 7, 8]));
    // More changes than the machine pairs with what the guest holds: one byte at each of 70 places.
    let mut many = breakpoint();
    many.memory_mutations
        .extend((0..70).map(|place| value(DATA + 50 * place, &[place as u8 + 1])));
    // Every address unmapped first, then the state's own pages.
    let mut unmapped_first = breakpoint();
    unmapped_first.memory_mutations.insert(
        0,
        MemoryDelta::PermissionAssignment {
            addresses: 0..u64::MAX,
            permission: PagePermission::Unmapped,
        },
    );
    vec![
        (first.clone(), None),
        (second.clone(), None),
        (store, Some((STORED_AT, STORED))),
        (breakpoint(), None),
        (many, None),
        (first, None),
        (second, None),
        (unmapped_first, None),
    ]
}

/// In every loading mode, after each state of a sequence runs, the tables the slot's TTBR0_EL1 names map exactly the
/// pages the state maps, each with the descriptor bits of its permission and a frame of its own that holds the bytes
/// the state and its instruction leave there; no block, no table reached twice, and no frame that is a table.
#[test]
#[ignore = "needs KVM"]
fn each_loading_gives_the_guest_exactly_the_tables_and_frames_of_the_state() {
    for loading in [
        MemoryLoading::Full,
        MemoryLoading::Incremental,
        MemoryLoading::Checked,
    ] {
        let mut chip = to_machine(loading);
        for (number, (state, stored)) in to_states().into_iter().enumerate() {
            let mut model = Model::default();
            for delta in &state.memory_mutations {
                model.apply(delta);
            }
            if let Some((address, stored)) = stored {
                model.apply(&value(address, &stored.to_le_bytes()));
            }
            let after = match chip.execute_single_instruction(state) {
                Ok(after) => after,
                Err(refusal) => panic!("{loading:?} state {number}: {refusal:?}"),
            };
            let expected_pc = if stored.is_some() { CODE + 4 } else { CODE };
            assert_eq!(
                after.processor.program_counter, expected_pc,
                "{loading:?} state {number}"
            );
            // A full load puts the slot at the start of the arena, the others in the first resident page.
            let slot = match loading {
                MemoryLoading::Full => ARENA.start,
                MemoryLoading::Incremental | MemoryLoading::Checked => RESIDENT_SLOT,
            };
            let translation_table = read_descriptor(&chip, slot);
            assert_eq!(
                translation_table >> ASID_SHIFT,
                0,
                "{loading:?} state {number}"
            );
            let top = translation_table & TABLE_BASE;
            let mut found = Walk::default();
            walk(&chip, top, 0, 0, &mut found);
            assert_eq!(found.unexpected, Vec::new(), "{loading:?} state {number}");
            let bits: BTreeMap<u64, u64> = found
                .pages
                .iter()
                .map(|(&page, &descriptor)| (page, descriptor & !OUTPUT_ADDRESS))
                .collect();
            let expected: BTreeMap<u64, u64> = model
                .mapped
                .iter()
                .map(|(&page, &(data_access, fetch))| (page, to_page_bits(data_access, fetch)))
                .collect();
            assert_eq!(bits, expected, "{loading:?} state {number}");
            let frames: BTreeSet<u64> = found
                .pages
                .values()
                .map(|descriptor| descriptor & OUTPUT_ADDRESS)
                .collect();
            assert_eq!(
                frames.len(),
                found.pages.len(),
                "{loading:?} state {number}: a frame twice"
            );
            for frame in &frames {
                let own_page = !found.tables.contains(frame)
                    && !found.empty.contains(frame)
                    && *frame != top
                    && *frame != slot;
                assert!(
                    own_page,
                    "{loading:?} state {number}: frame {frame:#x} is a table or the slot"
                );
            }
            for (&page, &descriptor) in &found.pages {
                assert!(
                    read_page(&chip, descriptor & OUTPUT_ADDRESS) == model.page_bytes(page),
                    "{loading:?} state {number}: the frame of page {page:#x} holds other bytes"
                );
            }
        }
    }
}
