//! How each loading mode makes the guest hold a state, seen from the instruction: an incremental load writes only where
//! what the guest holds differs, unless the changes are more than are paired; a state that fills the arena runs on
//! exactly its pages and one page more is refused with its count; a state that fills the resident pages runs on
//! exactly them and one page more runs in the arena; held resident pages stay while the next state fits exactly and
//! are reset one page over; resident pages too few for the next state are reset; and a store is one change across
//! writable ranges that meet, wherever their frames lie.

use std::borrow::Cow;
use std::collections::BTreeSet;

use wcontainers_abi::PAGE_SIZE;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta};
use wcontainers_processor_architecture_arm64::{
    Arm64, ConditionFlags, DataAccess, Exception, InstructionFetch, PagePermission, User,
};

use crate::table_walk_tests::{OUTPUT_ADDRESS, TABLE_BASE, Walk, read_descriptor, read_page, walk};
use crate::tests::{CODE, DATA, to_machine, to_state};
use crate::{EntryPath, KvmSingleStepMachine, MemoryLoading, Refusal};

/// Where the arena lies, written out from the layout: from the page after the boot map's two tables, the handler's
/// page, its stack's page and the three unmapped tables, which follow each other from the start of guest memory at
/// 1 GiB, for 384 MiB.
const ARENA_FIRST: u64 = 0x4000_7000;
const ARENA_END: u64 = 0x5800_7000;

/// Where the resident pages lie, written out from the layout: the last 64 MiB of the 1 GiB of guest memory from 1 GiB,
/// their slot first, then their top-level table, then the pages frames and lower tables take.
const RESIDENT_FIRST: u64 = 0x7C00_0000;
const RESIDENT_END: u64 = 0x8000_0000;
const RESIDENT_FREE: u64 = RESIDENT_FIRST + 2 * PAGE_SIZE;

/// Walks the tables a slot's TTBR0_EL1 names, which lie on the page after the slot, and gives what they map.
fn walk_slot(chip: &KvmSingleStepMachine, slot: u64) -> Walk {
    let top = read_descriptor(chip, slot) & TABLE_BASE;
    assert_eq!(top, slot + PAGE_SIZE, "the slot's top-level table");
    let mut found = Walk::default();
    walk(chip, top, 0, 0, &mut found);
    assert_eq!(found.unexpected, Vec::new());
    found
}

/// Every page the walked tables take: each lower table and each page's frame.
fn to_used_pages(found: &Walk) -> BTreeSet<u64> {
    let frames = found
        .pages
        .values()
        .map(|descriptor| descriptor & OUTPUT_ADDRESS);
    frames.chain(found.tables.iter().copied()).collect()
}

/// Each page from the first to the end.
fn to_each_page(first: u64, end: u64) -> BTreeSet<u64> {
    (first..end).step_by(PAGE_SIZE as usize).collect()
}

/// [LDR X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--immediate---Load-register--immediate--).
const LOAD: u32 = 0xF940_0020;
/// [STR X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const STORE: u32 = 0xF900_0020;
/// What X0 holds in the states that store, a value with no zero byte.
const STORED: u64 = 0x0102_0304_0506_0708;

/// The byte written behind the machine's back into a frame of a page the guest holds.
const PLANTED: u8 = 0x5A;

const LOADINGS: [MemoryLoading; 3] = [
    MemoryLoading::Full,
    MemoryLoading::Incremental,
    MemoryLoading::Checked,
];

fn mapped(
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

fn run(
    chip: &mut KvmSingleStepMachine,
    state: ExecutionState<'static, Arm64<User>>,
) -> ExecutionState<'static, Arm64<User>> {
    match chip.execute_single_instruction(state) {
        Ok(after) => after,
        Err(refusal) => panic!("the chip refused a state it runs: {refusal:?}"),
    }
}

/// The state with only its code page, LDR X0 from 8 bytes on in it, and `changes` deltas in all: the ones past the
/// first two give zeros to bytes of the code page past the word.
fn to_load_from_code(changes: usize) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(LOAD, CODE + 8, ConditionFlags::empty());
    // Only the code page's permission and the word.
    state.memory_mutations.truncate(2);
    state.memory_mutations.extend(
        (2..changes as u64).map(|place| MemoryDelta::ValueAssignment {
            start: CODE + 64 + place,
            bytes: Cow::Owned(vec![0]),
        }),
    );
    assert_eq!(state.memory_mutations.len(), changes);
    state
}

/// An incremental load writes only where the memory the guest holds differs from the next state's, so a byte written
/// behind its back on a page both states keep is still there: where the two states have at most 64 changes together.
/// With more, the load writes everything again and the byte is gone.
#[test]
#[ignore = "needs KVM"]
fn an_incremental_load_writes_only_where_the_held_memory_differs() {
    // (changes of the first state, of the second, whether the planted byte stays)
    for (first, second, stays) in [
        (2, 2, true),
        (2, 40, true),
        (24, 40, true),
        (25, 40, false),
        (40, 40, false),
    ] {
        let mut chip = to_machine(MemoryLoading::Incremental);
        let after = run(&mut chip, to_load_from_code(first));
        assert_eq!(after.processor.general_purpose_registers[0], 0);
        let frame = chip.resident.frames[&CODE];
        chip.write_bytes(frame + 8, &[PLANTED]);
        let after = run(&mut chip, to_load_from_code(second));
        let expected = if stays { u64::from(PLANTED) } else { 0 };
        assert_eq!(
            after.processor.general_purpose_registers[0], expected,
            "{first} then {second} changes"
        );
    }
}

/// The state about to store X0 at the address, its code page and the extra deltas alone.
fn to_store(
    address: u64,
    extra: Vec<MemoryDelta<'static, Arm64<User>>>,
) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(STORE, address, ConditionFlags::empty());
    state.memory_mutations.truncate(2);
    state.processor.general_purpose_registers[0] = STORED;
    state.memory_mutations.extend(extra);
    state
}

/// Gives each run of bytes the instruction changed, by where it starts.
fn to_changes(
    chip: &mut KvmSingleStepMachine,
    state: ExecutionState<'static, Arm64<User>>,
) -> Vec<(u64, Vec<u8>)> {
    let own = state.memory_mutations.len();
    let after = run(chip, state);
    assert_eq!(after.processor.exception, None);
    after.memory_mutations[own..]
        .iter()
        .map(|mutation| match mutation {
            MemoryDelta::ValueAssignment { start, bytes } => (*start, bytes.to_vec()),
            MemoryDelta::PermissionAssignment { .. } => panic!("the chip changed a permission"),
        })
        .collect()
}

/// A store is one change, at its address with its eight bytes: across two writable ranges that meet but differ in
/// instruction fetch, into the second of two writable ranges apart, and, after a state that gave the second of two
/// pages its frame first, across those two pages, whose frames then do not follow each other.
#[test]
#[ignore = "needs KVM"]
fn a_store_is_one_change_across_writable_ranges_wherever_their_frames_lie() {
    let first = DATA;
    let second = DATA + PAGE_SIZE;
    let apart = DATA + 5 * PAGE_SIZE;
    let writable = |page: u64, fetch| mapped(page..page + PAGE_SIZE, DataAccess::ReadWrite, fetch);
    let meeting = vec![
        writable(first, InstructionFetch::Forbidden),
        writable(second, InstructionFetch::Allowed),
    ];
    let separate = vec![
        writable(first, InstructionFetch::Forbidden),
        writable(apart, InstructionFetch::Forbidden),
    ];
    let stored = |address: u64| vec![(address, STORED.to_le_bytes().to_vec())];
    for loading in LOADINGS {
        let mut chip = to_machine(loading);
        assert_eq!(
            to_changes(&mut chip, to_store(second - 4, meeting.clone())),
            stored(second - 4),
            "{loading:?} meeting"
        );
        assert_eq!(
            to_changes(&mut chip, to_store(apart + 16, separate.clone())),
            stored(apart + 16),
            "{loading:?} apart"
        );
        // A fresh machine, whose resident pages give the second page its frame before the first.
        let mut chip = to_machine(loading);
        let second_alone = vec![writable(second, InstructionFetch::Forbidden)];
        assert_eq!(
            to_changes(&mut chip, to_store(second + 8, second_alone)),
            stored(second + 8),
            "{loading:?} second alone"
        );
        let both = vec![mapped(
            first..second + PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )];
        assert_eq!(
            to_changes(&mut chip, to_store(second - 4, both)),
            stored(second - 4),
            "{loading:?} both"
        );
    }
}

/// Pages from 2 MiB on that a state maps besides its code page so that, with its slot and top-level table and the
/// tables of levels 1 to 3 (1, 1, and 1 for the code page and 192 for these), it takes exactly the arena's 98304 pages.
const FILLING: u64 = 98106;
const FILLING_START: u64 = 2 << 20;

/// A state that takes exactly the arena runs, in every loading (an incremental one loads it in full, as its resident
/// pages are fewer): its slot, its top-level table, its frames and its lower tables are each page of the arena, and the
/// resident pages after it are untouched. One page more is refused, before anything is written, with the pages it takes
/// and the arena's.
#[test]
#[ignore = "needs KVM"]
fn a_state_that_fills_the_arena_runs_and_one_page_more_is_refused() {
    for loading in LOADINGS {
        let mut chip = to_machine(loading);
        let last = FILLING_START + (FILLING - 1) * PAGE_SIZE;
        let filling = vec![mapped(
            FILLING_START..FILLING_START + FILLING * PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )];
        assert_eq!(
            to_changes(&mut chip, to_store(last + 8, filling)),
            vec![(last + 8, STORED.to_le_bytes().to_vec())],
            "{loading:?}"
        );
        let found = walk_slot(&chip, ARENA_FIRST);
        // The code page and the filling ones.
        assert_eq!(found.pages.len() as u64, 1 + FILLING, "{loading:?}");
        let mut used = to_used_pages(&found);
        used.extend([ARENA_FIRST, ARENA_FIRST + PAGE_SIZE]);
        assert!(
            used == to_each_page(ARENA_FIRST, ARENA_END),
            "{loading:?}: the state takes other pages than the arena's"
        );
        assert!(
            read_page(&chip, RESIDENT_FIRST) == vec![0; PAGE_SIZE as usize],
            "{loading:?}: the resident slot was written"
        );
        let arena_last = read_page(&chip, ARENA_END - PAGE_SIZE);
        let more = vec![mapped(
            FILLING_START..FILLING_START + (FILLING + 1) * PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )];
        match chip.execute_single_instruction(to_store(last + 8, more)) {
            Err(Refusal::MorePagesThanTheGuestHas { pages, room }) => {
                assert_eq!((pages, room), (98305, 98304), "{loading:?}");
            }
            Err(other) => panic!("{loading:?}: {other:?}"),
            Ok(_) => panic!("{loading:?}: ran a state larger than the arena"),
        }
        assert!(
            read_page(&chip, ARENA_END - PAGE_SIZE) == arena_last,
            "{loading:?}: the refused state wrote the arena"
        );
    }
}

/// UDF #0, the word 0, at [`CODE`] and the pages from it readable and executable: the code page needs no value, so the
/// resident pages the state needs are exactly its frames and lower tables.
fn to_undefined(pages: u64) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(0, DATA, ConditionFlags::empty());
    state.memory_mutations = vec![mapped(
        CODE..CODE + pages * PAGE_SIZE,
        DataAccess::ReadOnly,
        InstructionFetch::Allowed,
    )];
    state
}

/// Pages from [`CODE`] that, with one lower table of levels 1 and 2 and 32 of level 3 (pages 1 to 16348 lie under
/// level 3 tables 0 to 31), take exactly the 16382 resident pages after the slot and the top-level table.
const RESIDENT_FILLING: u64 = 16348;

/// A state whose frames and tables take exactly the resident pages runs there, in incremental and checked loading, and
/// leaves what a full load does: an undefined instruction at [`CODE`]; its frames and lower tables are each resident page
/// after the slot and top-level table, so that none is left. Twice, the second from reset resident pages. One page more
/// runs in the arena and leaves what a full load does, the resident pages untouched: on a new machine, and after the
/// filling state.
#[test]
#[ignore = "needs KVM"]
fn a_state_that_fills_the_resident_pages_runs_there_and_one_page_more_in_the_arena() {
    let filling = to_undefined(RESIDENT_FILLING);
    let more = to_undefined(RESIDENT_FILLING + 1);
    let mut full = to_machine(MemoryLoading::Full);
    let expected_filling = run(&mut full, filling.clone());
    let expected_more = run(&mut full, more.clone());
    for expected in [&expected_filling, &expected_more] {
        assert_eq!(
            (
                expected.processor.program_counter,
                expected.processor.exception
            ),
            (CODE, Some(Exception::UndefinedInstruction))
        );
    }
    let same = |after: &ExecutionState<'static, Arm64<User>>,
                expected: &ExecutionState<'static, Arm64<User>>| {
        after.processor == expected.processor && after.memory_mutations == expected.memory_mutations
    };
    for loading in [MemoryLoading::Incremental, MemoryLoading::Checked] {
        let mut chip = to_machine(loading);
        assert!(
            same(&run(&mut chip, more.clone()), &expected_more),
            "{loading:?} more first"
        );
        assert_eq!(
            walk_slot(&chip, ARENA_FIRST).pages.len() as u64,
            RESIDENT_FILLING + 1
        );
        assert_eq!(chip.resident.next_free_page, RESIDENT_FREE, "{loading:?}");
        assert!(
            read_page(&chip, RESIDENT_FIRST) == vec![0; PAGE_SIZE as usize],
            "{loading:?}: the resident slot was written"
        );
        for time in 0..2 {
            assert!(
                same(&run(&mut chip, filling.clone()), &expected_filling),
                "{loading:?} filling {time}"
            );
            assert_eq!(
                chip.resident.next_free_page, RESIDENT_END,
                "{loading:?} {time}"
            );
            let found = walk_slot(&chip, RESIDENT_FIRST);
            assert_eq!(
                found.pages.len() as u64,
                RESIDENT_FILLING,
                "{loading:?} {time}"
            );
            assert!(
                to_used_pages(&found) == to_each_page(RESIDENT_FREE, RESIDENT_END),
                "{loading:?} {time}: the state takes other pages than the resident ones"
            );
        }
        assert!(
            same(&run(&mut chip, more.clone()), &expected_more),
            "{loading:?} more after"
        );
        assert_eq!(chip.resident.next_free_page, RESIDENT_END, "{loading:?}");
        let found = walk_slot(&chip, RESIDENT_FIRST);
        assert!(
            to_used_pages(&found) == to_each_page(RESIDENT_FREE, RESIDENT_END),
            "{loading:?}: the state in the arena changed the resident pages"
        );
    }
}

/// [NOP](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/NOP--No-operation-).
const NOP: u32 = 0xD503_201F;

/// Pages from [`CODE`] whose frames and tables (one table of levels 1 and 2, 32 of level 3) take 16378 resident pages
/// from empty ones: with the 4 the code page alone takes, exactly the 16382 after the slot and the top-level table.
const FITTING_AFTER_CODE: u64 = 16344;

/// After a state of the code page alone, which takes its frame and one table of levels 1 to 3, a state that needs
/// exactly the resident pages left is loaded into the held ones: a word written behind the machine's back into the
/// code page's frame, NOP, runs. One page more and the resident pages are reset first: the code page is zero again, UDF.
#[test]
#[ignore = "needs KVM"]
fn held_resident_pages_stay_while_the_next_state_fits_exactly_and_are_reset_one_page_over() {
    for (pages, kept) in [(FITTING_AFTER_CODE, true), (FITTING_AFTER_CODE + 1, false)] {
        let mut chip = to_machine(MemoryLoading::Incremental);
        let after = run(&mut chip, to_undefined(1));
        assert_eq!(
            after.processor.exception,
            Some(Exception::UndefinedInstruction)
        );
        assert_eq!(chip.resident.next_free_page, RESIDENT_FREE + 4 * PAGE_SIZE);
        let frame = chip.resident.frames[&CODE];
        chip.write_bytes(frame, &NOP.to_le_bytes());
        let after = run(&mut chip, to_undefined(pages));
        let expected = if kept {
            (CODE + 4, None)
        } else {
            (CODE, Some(Exception::UndefinedInstruction))
        };
        assert_eq!(
            (after.processor.program_counter, after.processor.exception),
            expected,
            "{pages} pages"
        );
    }
}

/// Pages each of two states maps, together more than the resident pages hold after their slot and top-level table
/// (16382), and each alone fewer.
const LARGE: u64 = 9000;

/// Where the resident pages left free are fewer than the next state needs, the load starts from empty resident pages
/// and the state runs: each of two large states in turn, and the first again.
#[test]
#[ignore = "needs KVM"]
fn resident_pages_too_few_for_the_next_state_are_reset() {
    let large = |start: u64| {
        let last = start + (LARGE - 1) * PAGE_SIZE;
        let pages = vec![mapped(
            start..start + LARGE * PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )];
        (last + 8, pages)
    };
    for loading in [MemoryLoading::Incremental, MemoryLoading::Checked] {
        let mut chip = to_machine(loading);
        for start in [1 << 30, 3 << 30, 1 << 30] {
            let (address, pages) = large(start);
            assert_eq!(
                to_changes(&mut chip, to_store(address, pages)),
                vec![(address, STORED.to_le_bytes().to_vec())],
                "{loading:?} {start:#x}"
            );
        }
    }
}

/// PSTATE with EL2h, which KVM refuses for a CPU without nested virtualization.
const EL2_PSTATE: u64 = 0b1001;

/// Pages a state maps that are more than the resident pages hold, so that an incremental machine loads it in full, at
/// the arena's slot.
const BEYOND_RESIDENT: u64 = 20000;

/// With the CPU parked at the doorbell of the last run, the incremental entry writes neither the program counter nor
/// PSTATE, only TPIDR_EL1, the slot. So an entry and a PSTATE that would make either write fail change nothing, at the
/// same slot and from the resident slot to the arena's and back. The plain entry writes them every run, and fails.
#[test]
#[ignore = "needs KVM"]
fn the_incremental_entry_writes_only_the_slot_where_the_cpu_is_parked() {
    let writable = |pages: std::ops::Range<u64>| {
        vec![mapped(
            pages,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )]
    };
    let small = (DATA + 8, writable(DATA..DATA + PAGE_SIZE));
    let large_start = 1 << 30;
    let large = (
        large_start + 8,
        writable(large_start..large_start + BEYOND_RESIDENT * PAGE_SIZE),
    );
    for (entry_path, runs) in [(EntryPath::Incremental, true), (EntryPath::Plain, false)] {
        let mut chip = to_machine(MemoryLoading::Incremental);
        chip.entry_path = entry_path;
        let (address, pages) = small.clone();
        assert_eq!(
            to_changes(&mut chip, to_store(address, pages)),
            vec![(address, STORED.to_le_bytes().to_vec())]
        );
        chip.entry_pstate = EL2_PSTATE;
        chip.entry = 0;
        for (address, pages) in [small.clone(), large.clone(), large.clone(), small.clone()] {
            let state = to_store(address, pages);
            if runs {
                assert_eq!(
                    to_changes(&mut chip, state),
                    vec![(address, STORED.to_le_bytes().to_vec())],
                    "{entry_path:?} {address:#x}"
                );
            } else {
                match chip.execute_single_instruction(state) {
                    Err(Refusal::KvmFailed(_)) => break,
                    Err(other) => panic!("{entry_path:?}: {other:?}"),
                    Ok(_) => panic!("{entry_path:?}: ran with a PSTATE KVM refuses"),
                }
            }
        }
    }
}

/// Bytes of a writable run large enough to be compared in many windows: 32 MiB.
const LARGE_RUN: u64 = 32 << 20;

/// A writable run is compared 16 pages at a time, so the host holds a window of it and never the whole: after a store
/// into a 32 MiB run, the bytes held from before and after the instruction are one window each, 64 KiB, and the store
/// is one change, in every loading.
#[test]
#[ignore = "needs KVM"]
fn a_large_writable_run_is_compared_one_window_at_a_time() {
    for loading in LOADINGS {
        let mut chip = to_machine(loading);
        let address = DATA + LARGE_RUN / 2 + 12;
        let pages = vec![mapped(
            DATA..DATA + LARGE_RUN,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )];
        assert_eq!(
            to_changes(&mut chip, to_store(address, pages)),
            vec![(address, STORED.to_le_bytes().to_vec())],
            "{loading:?}"
        );
        assert_eq!(
            (chip.bytes_before.len(), chip.bytes_after.len()),
            (64 << 10, 64 << 10),
            "{loading:?}"
        );
    }
}

/// Pages one comparing window holds: 64 KiB.
const WINDOW_PAGES: u64 = 16;

/// A writable run that exactly fills one window and one a page longer: a store in the last 8 bytes of the first, and one
/// across the end of the first window into the run's last page, are each one change at their address with their eight
/// bytes, in every loading; the bytes held from before and after are the last window's: 64 KiB, then one page.
#[test]
#[ignore = "needs KVM"]
fn a_store_at_the_end_of_a_window_is_one_change_in_a_run_that_fills_it_and_one_a_page_over() {
    let window_end = DATA + WINDOW_PAGES * PAGE_SIZE;
    for loading in LOADINGS {
        let mut chip = to_machine(loading);
        for (pages, address, last_window) in [
            (WINDOW_PAGES, window_end - 8, 64 << 10),
            (WINDOW_PAGES + 1, window_end - 4, 4 << 10),
        ] {
            let run_pages = vec![mapped(
                DATA..DATA + pages * PAGE_SIZE,
                DataAccess::ReadWrite,
                InstructionFetch::Forbidden,
            )];
            assert_eq!(
                to_changes(&mut chip, to_store(address, run_pages)),
                vec![(address, STORED.to_le_bytes().to_vec())],
                "{loading:?} {pages} pages"
            );
            assert_eq!(
                (chip.bytes_before.len(), chip.bytes_after.len()),
                (last_window, last_window),
                "{loading:?} {pages} pages"
            );
        }
    }
}

/// On a chip without SVE, which has no predicates or FFR, a state whose FFR or any predicate holds a set bit is refused
/// before the processor or the hook is written, and one whose predicates and FFR are all zero runs; with SVE each runs.
/// The chip's SVE is hidden from the source to stand for a chip without it.
#[test]
#[ignore = "needs KVM"]
fn a_chip_without_sve_refuses_a_state_with_a_set_predicate_or_ffr() {
    let plain = to_store(
        DATA + 8,
        vec![mapped(
            DATA..DATA + PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )],
    );
    let mut first_fault = plain.clone();
    first_fault.processor.first_fault_register = 1;
    let mut predicate = plain.clone();
    predicate.processor.predicate_registers[15] = 0x8000;
    let stored = vec![(DATA + 8, STORED.to_le_bytes().to_vec())];
    for scalable_vectors in [false, true] {
        let mut chip = to_machine(MemoryLoading::Full);
        chip.scalable_vectors = scalable_vectors;
        for state in [&first_fault, &predicate] {
            let mut processor = state.processor.clone();
            let mut mutations: Vec<MemoryDelta<'static, Arm64<User>>> = Vec::new();
            let result = chip.execute_single_instruction_in_place(
                &mut processor,
                state.memory(),
                &mut mutations,
            );
            if scalable_vectors {
                assert!(result.is_ok(), "{result:?}");
                assert_eq!(mutations.len(), 1);
            } else {
                assert!(
                    matches!(result, Err(Refusal::PredicatesWithoutScalableVectors)),
                    "{result:?}"
                );
                assert!(processor == state.processor && mutations.is_empty());
            }
        }
        assert_eq!(to_changes(&mut chip, plain.clone()), stored);
    }
}

/// Ranges a state assigns, each over two pages and the next one's first, so that the resolving takes room for each.
const MANY: u64 = 5000;

/// A state with very many changes runs, and gives back the room the resolving took for them: each of its buffers then
/// has room for fewer entries than the state needed, and so after the next state.
#[test]
#[ignore = "needs KVM"]
fn the_room_a_state_with_many_changes_took_is_given_back() {
    let mut chip = to_machine(MemoryLoading::Incremental);
    let large = to_store(
        DATA + 8,
        (0..MANY)
            .flat_map(|place| {
                let start = DATA + place * PAGE_SIZE;
                [
                    mapped(
                        start..start + 2 * PAGE_SIZE,
                        DataAccess::ReadWrite,
                        InstructionFetch::Forbidden,
                    ),
                    MemoryDelta::ValueAssignment {
                        start: start + 100,
                        bytes: Cow::Owned(vec![1; 200]),
                    },
                ]
            })
            .collect(),
    );
    let small = to_store(
        DATA + 8,
        vec![mapped(
            DATA..DATA + PAGE_SIZE,
            DataAccess::ReadWrite,
            InstructionFetch::Forbidden,
        )],
    );
    let stored = vec![(DATA + 8, STORED.to_le_bytes().to_vec())];
    for state in [large, small] {
        assert_eq!(to_changes(&mut chip, state), stored);
        let resolved = &chip.resolved;
        let room = [
            resolved.mapped.capacity(),
            resolved.values.capacity(),
            resolved.reaches.capacity(),
            resolved.latest.capacity(),
            resolved.bounds.capacity(),
            resolved.open.capacity(),
        ];
        assert!(room.iter().all(|room| *room < MANY as usize), "{room:?}");
    }
}
