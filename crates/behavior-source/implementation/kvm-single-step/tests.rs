//! Every way a single step can end names its result: the decoder over every syndrome, words outside the ten
//! instructions and addresses outside those a program can use on the live chip, and states the chip cannot run, which
//! it refuses before it writes anything.

use std::borrow::Cow;

use aarch64_cpu::registers::ESR_EL1::EC::Value as Class;
use aarch64_cpu::registers::{ESR_EL1, MDSCR_EL1};
use wcontainers_abi::PAGE_SIZE;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    AccessDirection, Arm64, ConditionFlags, DataAccess, Exception, ExclusiveMonitor, FaultStatus,
    InstructionFetch, PagePermission, User, ZERO_PROCESSOR,
};
use wcontainers_volatile_bytes::VolatileBytes;

use crate::guest_layout::{HANDLER_HALF, linear};
use crate::machine::{Register, goes_on};
use crate::syndrome::{to_exception, to_syndrome};
use crate::{
    ARENA, ARENA_START, BOOT_MAP, BREAKPOINT_AT_EL0, EntryPath, HANDLER, HANDLER_CODE,
    HANDLER_STACK, KEPT_ENTRIES, KvmSingleStepMachine, MOST_CHANGES_PAIRED, MappedRange,
    MemoryLoading, NO_BREAKPOINT, Reach, Refusal, Resolved, UNMAPPED_TABLES, WINDOW_BYTES,
    count_resident_pages, count_tables, find_latest, join_across_windows, release_excess_room,
    resolve_memory, to_page_entry, to_table_entry, to_unmapped_entry, unmapped_table,
    untrapping_sme,
};

/// Class-specific bits that each name something in some class: none, a level 0 write fault, the most a BRK comment
/// holds, and all of them.
const SPECIFIC_BITS: [u64; 4] = [u64::MIN, 0x44, u16::MAX as u64, (1 << 25) - 1];

#[test]
fn every_syndrome_decodes_to_an_exception_that_gives_it_back() {
    let classes = u64::MIN..=ESR_EL1::EC.mask;
    for class in classes {
        for specific in SPECIFIC_BITS {
            for length in [ESR_EL1::IL::CLEAR.value, ESR_EL1::IL::SET.value] {
                let syndrome = ESR_EL1::EC.val(class).value | length | specific;
                match to_exception(syndrome, u64::MAX) {
                    None => assert_eq!(class, Class::SoftwareStepLowerEL as u64),
                    Some(exception) => assert_eq!(to_syndrome(exception), syndrome),
                }
            }
        }
    }
}

/// [SVC #0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SVC--Supervisor-call-).
const SUPERVISOR_CALL: u32 = 0xD400_0001;
/// [HVC #0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/HVC--Hypervisor-call-), undefined at EL0.
const HYPERVISOR_CALL: u32 = 0xD400_0002;
/// [WFI](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/WFI--Wait-for-interrupt-), which SCTLR_EL1.nTWI clear traps.
const WAIT_FOR_INTERRUPT: u32 = 0xD503_207F;
/// [MSR DAIFSet, #2](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MSR--immediate---Move-immediate-value-to-special-register-), which SCTLR_EL1.UMA clear traps.
const MASK_INTERRUPTS: u32 = 0xD503_42DF;
/// [LDR X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--immediate---Load-register--immediate--).
const LOAD: u32 = 0xF940_0020;
/// [DC CIVAC, X1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/DC--Data-cache-operation--an-alias-of-SYS-), whose fault sets CM.
const CLEAN_AND_INVALIDATE: u32 = 0xD50B_7E21;
/// [LDADD X0, X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDADD--LDADDA--LDADDAL--LDADDL--Atomic-add-on-word-or-doubleword-in-memory-), which faults where it leaves its 16 aligned bytes.
const ATOMIC_ADD: u32 = 0xF820_0020;
/// [BRK #0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BRK--Breakpoint-instruction-).
const BREAKPOINT: u32 = 0xD420_0000;

const CODE: u64 = PAGE_SIZE;
const DATA: u64 = 2 * PAGE_SIZE;

/// The state about to run the word at [`CODE`] with X1 at the address, a writable page at [`DATA`] and the flags.
fn to_state(
    word: u32,
    address: u64,
    flags: ConditionFlags,
) -> ExecutionState<'static, Arm64<User>> {
    let mut processor = ZERO_PROCESSOR;
    processor.program_counter = CODE;
    processor.general_purpose_registers[1] = address;
    processor.condition_flags = flags;
    ExecutionState {
        processor,
        memory_mutations: vec![
            MemoryDelta::PermissionAssignment {
                addresses: CODE..CODE + PAGE_SIZE,
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
            MemoryDelta::ValueAssignment {
                start: CODE,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
            MemoryDelta::PermissionAssignment {
                addresses: DATA..DATA + PAGE_SIZE,
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadWrite,
                    instruction_fetch: InstructionFetch::Forbidden,
                },
            },
        ],
    }
}

/// Words a state may hold that no modeled instruction is, each ending in an exception the decoder names whole or
/// keeps undecoded with its class; the chip runs every one and goes on to the next.
#[test]
#[ignore = "needs KVM"]
fn words_outside_the_ten_instructions_end_in_a_named_result() {
    within_deadline(|| {
        let mut chip = match KvmSingleStepMachine::new() {
            Ok(chip) => chip,
            Err(error) => panic!("this host makes no single step machine: {error:?}"),
        };
        let none = ConditionFlags::empty();
        let every_bit = ConditionFlags::from_bits_retain(u32::MAX);
        let class = |exception| match exception {
            Some(Exception::Undecoded { syndrome, .. }) => {
                Some(ESR_EL1::EC.read_as_enum::<Class>(syndrome))
            }
            _ => None,
        };
        let cases = [
            (to_state(SUPERVISOR_CALL, DATA, none), None),
            (to_state(HYPERVISOR_CALL, DATA, none), None),
            (to_state(MASK_INTERRUPTS, DATA, none), None),
            (
                to_state(CLEAN_AND_INVALIDATE, DATA + PAGE_SIZE, none),
                Some(Some(Class::DataAbortLowerEL)),
            ),
            (to_state(ATOMIC_ADD, DATA + 12, none), None),
            // Bits beyond NZCV would put EL0 in another state; the chip keeps only NZCV.
            (to_state(BREAKPOINT, DATA, every_bit), None),
        ];
        for (before, expected) in cases {
            let word = before
                .memory_mutations
                .iter()
                .find_map(|delta| match delta {
                    MemoryDelta::ValueAssignment { bytes, .. } => Some(bytes.clone()),
                    MemoryDelta::PermissionAssignment { .. } => None,
                });
            let after = to_after(&mut chip, before);
            println!(
                "{word:x?}: {:x?}, flags {:?}",
                after.processor.exception, after.processor.condition_flags
            );
            assert!(after.processor.exception.is_some());
            assert_eq!(class(after.processor.exception), expected, "{word:x?}");
        }
        let after = to_after(&mut chip, to_state(BREAKPOINT, DATA, every_bit));
        assert_eq!(after.processor.condition_flags, ConditionFlags::all());
        assert_eq!(
            after.processor.exception,
            Some(Exception::Breakpoint { comment: 0 })
        );
    });
}

/// Gives the state after the chip ran the state before, which it must run.
fn to_after(
    chip: &mut KvmSingleStepMachine,
    before: ExecutionState<'static, Arm64<User>>,
) -> ExecutionState<'static, Arm64<User>> {
    match chip.execute_single_instruction(before) {
        Ok(after) => after,
        Err(refusal) => panic!("the chip refused a state it runs: {refusal:?}"),
    }
}

/// [STR X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const STORE: u32 = 0xF900_0020;

/// What X0 holds in the states that store, a value with no zero byte.
const STORED: u64 = 0x0123_4567_89AB_CDEF;

/// The loading modes a machine can be made with.
const LOADINGS: [MemoryLoading; 3] = [
    MemoryLoading::Full,
    MemoryLoading::Incremental,
    MemoryLoading::Checked,
];

fn to_machine(loading: MemoryLoading) -> KvmSingleStepMachine {
    match KvmSingleStepMachine::with_loading(loading) {
        Ok(chip) => chip,
        Err(error) => panic!("this host makes no single step machine: {error:?}"),
    }
}

/// The state about to store X0 at the address, with the extra deltas after its own.
fn to_store(
    address: u64,
    extra: Vec<MemoryDelta<'static, Arm64<User>>>,
) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(STORE, address, ConditionFlags::empty());
    state.processor.general_purpose_registers[0] = STORED;
    state.memory_mutations.extend(extra);
    state
}

fn to_permission(
    addresses: std::ops::Range<u64>,
    permission: PagePermission,
) -> MemoryDelta<'static, Arm64<User>> {
    MemoryDelta::PermissionAssignment {
        addresses,
        permission,
    }
}

const READ_WRITE: PagePermission = PagePermission::Mapped {
    data_access: DataAccess::ReadWrite,
    instruction_fetch: InstructionFetch::Forbidden,
};

/// What a run ends in: the exception, the program counter, and where each run of bytes the instruction changed starts
/// with the bytes it holds.
type Outcome = (Option<Exception>, u64, Vec<(u64, Vec<u8>)>);

/// Gives what the instruction does, without the state's own changes.
fn run_on(
    chip: &mut KvmSingleStepMachine,
    before: &ExecutionState<'static, Arm64<User>>,
) -> Outcome {
    let own = before.memory_mutations.len();
    let after = to_after(chip, before.clone());
    let changes = after.memory_mutations[own..]
        .iter()
        .map(|mutation| match mutation {
            MemoryDelta::ValueAssignment { start, bytes } => (*start, bytes.to_vec()),
            MemoryDelta::PermissionAssignment { .. } => panic!("the chip changed a permission"),
        })
        .collect();
    (
        after.processor.exception,
        after.processor.program_counter,
        changes,
    )
}

/// A load from the handler's half, or from above the addresses a program can use, faults at level 0, as the
/// architecture's model has it; a tagged address reaches its untagged page, as Linux sets TBI0.
#[test]
#[ignore = "needs KVM"]
fn addresses_a_program_cannot_use_fault_at_level_0() {
    within_deadline(|| {
        let tagged = |tag: u64| tag << 56 | DATA;
        let addresses = [
            HANDLER_HALF,
            linear(HANDLER),
            Arm64::<User>::ADDRESSABLE.end + DATA,
            tagged(1) + Arm64::<User>::ADDRESSABLE.end,
        ];
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            for address in addresses {
                let (exception, program_counter, changes) =
                    run_on(&mut chip, &to_state(LOAD, address, ConditionFlags::empty()));
                let fault = Exception::DataAbort {
                    status: FaultStatus::TranslationFaultLevel0,
                    access: AccessDirection::Read,
                    address,
                };
                assert_eq!(exception, Some(fault), "{loading:?} {address:#x}");
                assert_eq!((program_counter, changes.len()), (CODE, 0));
            }
            for tag in [1, 0x80, 0xFF] {
                let (exception, program_counter, _) = run_on(
                    &mut chip,
                    &to_state(LOAD, tagged(tag), ConditionFlags::empty()),
                );
                assert_eq!(exception, None, "{loading:?} {:#x}", tagged(tag));
                assert_eq!(program_counter, CODE + 4);
            }
        }
    });
}

/// Returns the states the error tests run after each error, which must run as on a fresh machine.
fn to_afterwards() -> [ExecutionState<'static, Arm64<User>>; 3] {
    [
        to_store(DATA + 8, Vec::new()),
        to_state(LOAD, DATA, ConditionFlags::empty()),
        to_store(DATA + PAGE_SIZE, Vec::new()),
    ]
}

/// Runs a state on a machine changed by `break_machine` after one state, and returns the state's error.
///
/// It checks that the processor and the hook are untouched and that the states after it run as on a fresh machine.
fn to_error(
    loading: MemoryLoading,
    break_machine: impl Fn(&mut KvmSingleStepMachine),
    state: &ExecutionState<'static, Arm64<User>>,
) -> Refusal {
    let afterwards = to_afterwards();
    let mut fresh = to_machine(loading);
    let expected: Vec<_> = afterwards
        .iter()
        .map(|after| run_on(&mut fresh, after))
        .collect();
    let mut chip = to_machine(loading);
    run_on(&mut chip, &afterwards[0]);
    break_machine(&mut chip);
    let mut processor = state.processor.clone();
    let mut mutations: Vec<MemoryDelta<'static, Arm64<User>>> = Vec::new();
    let Err(refusal) =
        chip.execute_single_instruction_in_place(&mut processor, state.memory(), &mut mutations)
    else {
        panic!("{loading:?}: the chip ran a state it cannot");
    };
    assert!(
        processor == state.processor,
        "{loading:?} {refusal:?}: the processor was written"
    );
    assert!(
        mutations.is_empty(),
        "{loading:?} {refusal:?}: the hook received {} mutations",
        mutations.len()
    );
    let observed: Vec<_> = afterwards
        .iter()
        .map(|after| run_on(&mut chip, after))
        .collect();
    assert_eq!(observed, expected, "{loading:?} after {refusal:?}");
    refusal
}

/// A state the chip cannot run stops it before anything is written, saying which rule it breaks, and the states after
/// it run as on a fresh machine in every loading mode.
#[test]
#[ignore = "needs KVM"]
fn a_state_the_chip_cannot_run_is_refused_before_anything_is_written() {
    within_deadline(|| {
        let within_a_page = to_store(
            DATA,
            vec![to_permission(DATA + 5..DATA + PAGE_SIZE, READ_WRITE)],
        );
        let large = [
            to_store(DATA, vec![to_permission(0..1 << 40, READ_WRITE)]),
            to_store(
                DATA,
                vec![to_permission(0..Arm64::<User>::ADDRESSABLE.end, READ_WRITE)],
            ),
        ];
        let mut monitor_held = to_store(DATA, Vec::new());
        monitor_held.processor.exclusive_monitor = ExclusiveMonitor::Exclusive { address: DATA };
        for loading in LOADINGS {
            let refusal = to_error(loading, |_| {}, &within_a_page);
            assert!(
                matches!(refusal, Refusal::PermissionWithinAPage(_)),
                "{loading:?}: {refusal:?}"
            );
            let refusal = to_error(loading, |_| {}, &monitor_held);
            assert!(
                matches!(refusal, Refusal::ExclusiveMonitorHeld(_)),
                "{loading:?}: {refusal:?}"
            );
            for state in &large {
                let refusal = to_error(loading, |_| {}, state);
                assert!(
                    matches!(refusal, Refusal::MorePagesThanTheGuestHas { .. }),
                    "{loading:?}: {refusal:?}"
                );
            }
        }
    });
}

/// PSTATE with EL2h, which KVM refuses for a CPU without nested virtualization.
const EL2_PSTATE: u64 = 0b1001;

/// Handler code that stores to guest-physical 0, where no device is: `movz x1, #0xffff, lsl #48; str xzr, [x1]; b .`.
///
/// [MOVZ](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MOVZ--Move-wide-with-zero-), [STR](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const DEVICE_STORE: [u32; 3] = [0xD2FF_FFE1, 0xF900_003F, 0x1400_0000];

/// Checks that a failed KVM call and an unexpected end of the slot leave the processor and the hook untouched.
///
/// The states after each run as on a fresh machine, in every loading mode.
#[test]
#[ignore = "needs KVM"]
fn a_failed_run_is_an_error_and_the_next_state_runs_on_a_new_machine() {
    within_deadline(|| {
        let state = to_store(DATA + 16, Vec::new());
        // A page past the arena, which the guest never touches, holds the handler's code that stores to no device.
        let device_store = ARENA.end;
        for loading in LOADINGS {
            let refused_register = |chip: &mut KvmSingleStepMachine| chip.entry_pstate = EL2_PSTATE;
            let refusal = to_error(loading, refused_register, &state);
            assert!(
                matches!(refusal, Refusal::KvmFailed(_)),
                "{loading:?}: {refusal:?}"
            );
            let undefined_entry = |chip: &mut KvmSingleStepMachine| chip.entry = linear(ARENA.end);
            let refusal = to_error(loading, undefined_entry, &state);
            assert!(
                matches!(refusal, Refusal::UnexpectedException { .. }),
                "{loading:?}: {refusal:?}"
            );
            let exit_for_a_device = |chip: &mut KvmSingleStepMachine| {
                let code: Vec<u8> = DEVICE_STORE
                    .iter()
                    .flat_map(|word| word.to_le_bytes())
                    .collect();
                chip.write_bytes(device_store + PAGE_SIZE, &code);
                chip.entry = linear(device_store + PAGE_SIZE);
            };
            let refusal = to_error(loading, exit_for_a_device, &state);
            assert!(
                matches!(refusal, Refusal::KvmFailed(_)),
                "{loading:?}: {refusal:?}"
            );
            println!("{loading:?}: {refusal:?}");
        }
    });
}

/// An empty permission assigns nothing wherever it lies, and an unmapped range of any size costs nothing: each state
/// runs as the same state without it.
#[test]
#[ignore = "needs KVM"]
fn empty_and_unmapped_ranges_change_nothing() {
    within_deadline(|| {
        let top = Arm64::<User>::ADDRESSABLE.end;
        let extras = [
            vec![to_permission(5..5, READ_WRITE)],
            vec![to_permission(top + 5..top + 5, READ_WRITE)],
            vec![to_permission(
                DATA + PAGE_SIZE..DATA + PAGE_SIZE,
                READ_WRITE,
            )],
            vec![to_permission(
                DATA + PAGE_SIZE..top,
                PagePermission::Unmapped,
            )],
            vec![to_permission(
                DATA + PAGE_SIZE..u64::MAX,
                PagePermission::Unmapped,
            )],
        ];
        for loading in LOADINGS {
            let mut fresh = to_machine(loading);
            let mut chip = to_machine(loading);
            let plain = to_store(DATA + 8, Vec::new());
            let expected = run_on(&mut fresh, &plain);
            assert_eq!(expected.2.len(), 1);
            for (index, extra) in extras.iter().enumerate() {
                let state = to_store(DATA + 8, extra.clone());
                assert_eq!(
                    run_on(&mut chip, &state),
                    expected,
                    "{loading:?} extra {index}"
                );
            }
            // Unmapped over every address before the state's own permissions.
            let mut state = to_store(DATA + 8, Vec::new());
            state
                .memory_mutations
                .insert(0, to_permission(0..u64::MAX, PagePermission::Unmapped));
            assert_eq!(run_on(&mut chip, &state), expected, "{loading:?}");
        }
    });
}

/// A large writable range runs, and a store across the end of one compared window is one change.
#[test]
#[ignore = "needs KVM"]
fn a_large_writable_range_reports_each_change_once() {
    within_deadline(|| {
        let large = |address| {
            to_store(
                address,
                vec![to_permission(DATA..DATA + (32 << 20), READ_WRITE)],
            )
        };
        let addresses = [
            DATA + WINDOW_BYTES - 4,
            DATA + 3 * WINDOW_BYTES - 1,
            DATA + (32 << 20) - 8,
        ];
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            for address in addresses {
                let (exception, _, changes) = run_on(&mut chip, &large(address));
                let stored = (address, STORED.to_le_bytes().to_vec());
                assert_eq!(
                    (exception, changes),
                    (None, vec![stored]),
                    "{loading:?} {address:#x}"
                );
            }
            // The host held one window of each side at a time, never the whole range.
            let held = [chip.bytes_before.capacity(), chip.bytes_after.capacity()];
            assert_eq!(held, [WINDOW_BYTES as usize; 2], "{loading:?}");
        }
    });
}

/// Pages one table of the 4 KiB granule maps at the level below
/// ([the translation granule](https://developer.arm.com/documentation/101811/latest/Translation-granule)).
const ENTRIES_PER_TABLE: u64 = 512;

/// The guest's memory, one first-level block of the boot map: 1 GiB.
const FIRST_LEVEL_BLOCK: u64 = PAGE_SIZE * ENTRIES_PER_TABLE * ENTRIES_PER_TABLE;

/// The end of the addresses Linux gives a program with 4 KiB pages: 48 bits
/// ([memory layout](https://docs.kernel.org/arch/arm64/memory.html)).
const PROGRAM_ADDRESS_END: u64 = 1 << 48;

/// Where the large states' writable pages start: in the second gibibyte, so that their tables are their own.
const LARGE_START: u64 = FIRST_LEVEL_BLOCK;

/// Pages a full load takes a state from: the arena's 384 MiB.
const ARENA_ROOM: u64 = (384 << 20) / PAGE_SIZE;

/// Pages the incremental loads keep a state's frames and lower tables in: 64 MiB less the resident slot and its
/// top-level table.
const RESIDENT_ROOM: u64 = (64 << 20) / PAGE_SIZE - SLOT_AND_TOP_TABLE;

/// The slot of a state and its top-level table.
const SLOT_AND_TOP_TABLE: u64 = 2;

/// What a large state maps besides its writable pages: the frames of CODE and DATA; the tables of the second level
/// (one) and of the third (the first and second gibibyte); and at the last level, the table of CODE and DATA.
const OWN_FRAMES: u64 = 2;
const UPPER_TABLES: u64 = 3;
const OWN_LEAF_TABLE: u64 = 1;

/// The state that stores at DATA, with `writable` writable pages from [`LARGE_START`].
fn to_large_store(writable: u64) -> ExecutionState<'static, Arm64<User>> {
    to_store(
        DATA,
        vec![to_permission(
            LARGE_START..LARGE_START + writable * PAGE_SIZE,
            READ_WRITE,
        )],
    )
}

/// The frames and lower tables of [`to_large_store`]'s state.
fn to_mapped_pages(writable: u64) -> u64 {
    OWN_FRAMES + writable + UPPER_TABLES + OWN_LEAF_TABLE + writable.div_ceil(ENTRIES_PER_TABLE)
}

/// The most writable pages a large state may have whose pages counted by `count` stay within `room`; and that count
/// for them, which is `room` itself when the state fills it.
fn to_filling(count: impl Fn(u64) -> u64, room: u64) -> (u64, u64) {
    let writable = (0..room)
        .rev()
        .find(|writable| count(*writable) <= room)
        .expect("a state that fits");
    (writable, count(writable))
}

/// What a large state that stores at DATA ends in.
fn to_stored() -> (Option<Exception>, Vec<(u64, Vec<u8>)>) {
    (None, vec![(DATA, STORED.to_le_bytes().to_vec())])
}

/// A state whose frames, tables and slot fill the arena runs, loaded whole in every mode; with one page more it is
/// refused, saying how many pages it needs and how many the arena holds.
#[test]
#[ignore = "needs KVM"]
fn a_state_that_fills_the_arena_runs_and_one_page_more_is_refused() {
    within_deadline(|| {
        let whole = |writable| SLOT_AND_TOP_TABLE + to_mapped_pages(writable);
        let (filling, pages) = to_filling(whole, ARENA_ROOM);
        assert_eq!(pages, ARENA_ROOM, "the state fills the arena");
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            let (exception, _, changes) = run_on(&mut chip, &to_large_store(filling));
            assert_eq!((exception, changes), to_stored(), "{loading:?}");
            let refusal = to_error(loading, |_| {}, &to_large_store(filling + 1));
            assert!(
                matches!(
                    refusal,
                    Refusal::MorePagesThanTheGuestHas { pages, room }
                        if pages == ARENA_ROOM + 1 && room == ARENA_ROOM
                ),
                "{loading:?}: {refusal:?}"
            );
        }
    });
}

/// The state of [`to_large_store`] without CODE's word, so that its instruction is the zero word, an undefined one, and
/// every page an incremental load gives it is one it maps.
fn to_large_undefined(writable: u64) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_large_store(writable);
    state
        .memory_mutations
        .retain(|delta| matches!(delta, MemoryDelta::PermissionAssignment { .. }));
    state
}

/// A state whose frames and tables fill the incremental loads' resident pages runs, and so does one with a page more,
/// which is loaded whole, each in turn on one machine, as the smallest such state runs on a fresh one; and so does a
/// state with a quarter more pages than they hold.
#[test]
#[ignore = "needs KVM"]
fn a_state_past_the_resident_pages_runs_loaded_whole() {
    within_deadline(|| {
        let (filling, pages) = to_filling(to_mapped_pages, RESIDENT_ROOM);
        assert_eq!(pages, RESIDENT_ROOM, "the state fills the resident pages");
        let beyond = RESIDENT_ROOM + RESIDENT_ROOM / 4;
        for loading in [MemoryLoading::Incremental, MemoryLoading::Checked] {
            let expected = run_on(&mut to_machine(loading), &to_large_undefined(0));
            let mut chip = to_machine(loading);
            for writable in [filling, filling + 1, filling] {
                assert_eq!(
                    run_on(&mut chip, &to_large_undefined(writable)),
                    expected,
                    "{loading:?} {writable}"
                );
            }
            let (exception, _, changes) = run_on(&mut chip, &to_large_store(beyond));
            assert_eq!((exception, changes), to_stored(), "{loading:?} {beyond}");
        }
    });
}

/// A store to the last page a program can use is reached as one to any other page, in every loading mode.
#[test]
#[ignore = "needs KVM"]
fn the_last_page_a_program_can_use_is_reached() {
    within_deadline(|| {
        let last = PROGRAM_ADDRESS_END - PAGE_SIZE;
        let state = to_store(
            last,
            vec![to_permission(last..PROGRAM_ADDRESS_END, READ_WRITE)],
        );
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            assert_eq!(
                run_on(&mut chip, &state),
                (None, CODE + 4, vec![(last, STORED.to_le_bytes().to_vec())]),
                "{loading:?}"
            );
        }
    });
}

/// The guest's memory is one first-level block of the boot map.
#[test]
#[ignore = "needs KVM"]
fn the_guest_memory_is_one_first_level_block() {
    within_deadline(|| {
        assert_eq!(
            to_machine(MemoryLoading::Full).memory.len(),
            FIRST_LEVEL_BLOCK
        );
    });
}

/// Pages of the small address space the resolving is compared in.
const MODEL_PAGES: u64 = 16;

/// The permissions the resolving is compared with, the default among them.
const MODEL_PERMISSIONS: [PagePermission; 4] = [
    PagePermission::Unmapped,
    READ_WRITE,
    PagePermission::Mapped {
        data_access: DataAccess::ReadOnly,
        instruction_fetch: InstructionFetch::Allowed,
    },
    PagePermission::Mapped {
        data_access: DataAccess::Forbidden,
        instruction_fetch: InstructionFetch::Forbidden,
    },
];

/// Returns the next number of a fixed sequence.
fn to_next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed >> u32::BITS
}

/// Returns overlapping, empty and reversed permissions over whole pages and values of any length, one wrapping past the
/// last address, in an order the seed chooses.
fn to_changes(seed: u64) -> Vec<MemoryDelta<'static, Arm64<User>>> {
    let mut seed = seed;
    let mut changes = Vec::new();
    for _ in 0..to_next(&mut seed) % 64 {
        let start = to_next(&mut seed) % (MODEL_PAGES + 1) * PAGE_SIZE;
        let end = to_next(&mut seed) % (MODEL_PAGES + 1) * PAGE_SIZE;
        let permission = MODEL_PERMISSIONS[(to_next(&mut seed) % 4) as usize];
        changes.push(to_permission(start..end, permission));
        let start = to_next(&mut seed) % (MODEL_PAGES * PAGE_SIZE);
        let length = to_next(&mut seed) % (2 * PAGE_SIZE) + 1;
        let bytes = (0..length).map(|_| to_next(&mut seed) as u8).collect();
        changes.push(MemoryDelta::ValueAssignment {
            start,
            bytes: Cow::Owned(bytes),
        });
    }
    changes.push(MemoryDelta::ValueAssignment {
        start: u64::MAX - 2,
        bytes: Cow::Owned(vec![0xAB; 9]),
    });
    changes
}

/// What the resolved memory gives each page and byte agrees with applying every change in order, page by page and byte
/// by byte; and the resolving of a million ranges in descending order takes time in their number.
#[test]
fn resolving_agrees_with_applying_each_change_in_order() {
    let mut resolved = crate::Resolved::default();
    for seed in 0..500 {
        let changes = to_changes(seed);
        let mut permissions = [PagePermission::Unmapped; MODEL_PAGES as usize];
        let mut bytes = vec![0; (MODEL_PAGES * PAGE_SIZE) as usize];
        for change in &changes {
            match change {
                MemoryDelta::PermissionAssignment {
                    addresses,
                    permission,
                } => {
                    for page in addresses.clone().step_by(PAGE_SIZE as usize) {
                        permissions[(page / PAGE_SIZE) as usize] = *permission;
                    }
                }
                MemoryDelta::ValueAssignment {
                    start,
                    bytes: value,
                } => {
                    for (offset, byte) in value.iter().enumerate() {
                        let address = start.wrapping_add(offset as u64);
                        if let Some(held) = bytes.get_mut(address as usize) {
                            *held = *byte;
                        }
                    }
                }
            }
        }
        if let Err(refusal) = crate::resolve_memory(&changes, &mut resolved) {
            panic!("seed {seed}: {refusal:?}");
        }
        let mut resolved_permissions = [PagePermission::Unmapped; MODEL_PAGES as usize];
        for range in &resolved.mapped {
            for page in range.addresses.clone().step_by(PAGE_SIZE as usize) {
                resolved_permissions[(page / PAGE_SIZE) as usize] = PagePermission::Mapped {
                    data_access: range.data_access,
                    instruction_fetch: range.instruction_fetch,
                };
            }
        }
        assert_eq!(resolved_permissions, permissions, "seed {seed}");
        let mut page_bytes = vec![0; PAGE_SIZE as usize];
        for (page, expected) in bytes.chunks(PAGE_SIZE as usize).enumerate() {
            crate::compose_bytes(
                page as u64 * PAGE_SIZE,
                &resolved.values,
                &changes,
                &mut page_bytes,
            );
            assert_eq!(page_bytes, expected, "seed {seed} page {page}");
        }
    }
    let descending: Vec<_> = (0..1_000_000)
        .rev()
        .map(|page| to_permission(page * PAGE_SIZE..(page + 1) * PAGE_SIZE, READ_WRITE))
        .collect();
    if let Err(refusal) = crate::resolve_memory(&descending, &mut resolved) {
        panic!("{refusal:?}");
    }
    assert_eq!(resolved.mapped.len(), 1_000_000);
}

/// ID_AA64PFR1_EL1's SME field, bits 27 to 24, at FEAT_SME (1) and FEAT_SME2 (2), and CPACR_EL1's SMEN, bits 25 to 24,
/// at 0b11, which traps nothing of EL0's
/// ([Arm ARM, ID_AA64PFR1_EL1 and CPACR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers)).
const FEATURE_SME: u64 = 1 << 24;
const FEATURE_SME2: u64 = 2 << 24;
const SMEN_TRAPS_NOTHING: u64 = 0b11 << 24;
/// CPACR_EL1's FPEN at 0b11 (bits 21 and 20), which the state sets before.
const FPEN_TRAPS_NOTHING: u64 = 0b11 << 20;

/// SME's traps are turned off where the SME field says the chip has it, whatever its value, and nowhere else: a chip
/// with every other feature field set keeps CPACR as it was.
#[test]
fn sme_traps_are_off_only_where_the_chip_has_sme() {
    for features1 in [FEATURE_SME, FEATURE_SME2] {
        assert_eq!(
            untrapping_sme(FPEN_TRAPS_NOTHING, features1),
            FPEN_TRAPS_NOTHING | SMEN_TRAPS_NOTHING,
            "{features1:#x}"
        );
    }
    let every_other_field = !(0xf << 24);
    assert_eq!(
        untrapping_sme(FPEN_TRAPS_NOTHING, every_other_field),
        FPEN_TRAPS_NOTHING
    );
    assert_eq!(
        untrapping_sme(FPEN_TRAPS_NOTHING, u64::MIN),
        FPEN_TRAPS_NOTHING
    );
    // A CPACR that already traps nothing of SME's keeps it so.
    assert_eq!(
        untrapping_sme(SMEN_TRAPS_NOTHING, FEATURE_SME),
        SMEN_TRAPS_NOTHING
    );
}

/// Sixteen bytes a state gives across a page boundary are where it puts them, by every loading, the first state on a
/// machine and the next: the load from the boundary reads the second eight.
#[test]
#[ignore = "needs KVM"]
fn bytes_across_a_page_boundary_are_where_the_state_puts_them() {
    within_deadline(|| {
        let boundary = DATA + PAGE_SIZE;
        let start = boundary - size_of::<u64>() as u64;
        let other = !STORED;
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            for (first, second) in [(STORED, other), (other, STORED)] {
                let mut state = to_state(LOAD, boundary, ConditionFlags::empty());
                state
                    .memory_mutations
                    .push(to_permission(boundary..boundary + PAGE_SIZE, READ_WRITE));
                let bytes = [first.to_le_bytes(), second.to_le_bytes()].concat();
                state.memory_mutations.push(MemoryDelta::ValueAssignment {
                    start,
                    bytes: Cow::Owned(bytes),
                });
                let after = to_after(&mut chip, state);
                assert_eq!(
                    (
                        after.processor.exception,
                        after.processor.general_purpose_registers[0]
                    ),
                    (None, second),
                    "{loading:?}"
                );
            }
        }
    });
}

/// The bits of a VMSAv8-64 stage 1 descriptor with 4 KiB pages
/// ([Arm ARM D8.3](https://developer.arm.com/documentation/ddi0487/latest)): valid, table or page, AP[1] (EL0 may
/// reach it), AP[2] (read only), SH as inner shareable, AF, nG, PXN and UXN; AttrIndx stays 0, normal memory.
const VALID_PAGE: u64 = 0b11;
const EL0_REACHES: u64 = 1 << 6;
const READ_ONLY: u64 = 1 << 7;
const INNER_SHAREABLE: u64 = 0b11 << 8;
const ACCESSED: u64 = 1 << 10;
const NOT_GLOBAL: u64 = 1 << 11;
const PRIVILEGED_NEVER_RUNS: u64 = 1 << 53;
const EL0_NEVER_RUNS: u64 = 1 << 54;
/// A frame's address, and what every page entry holds beside it and its permission.
const FRAME: u64 = 0x4123_4000;
const EVERY_PAGE: u64 =
    VALID_PAGE | INNER_SHAREABLE | ACCESSED | NOT_GLOBAL | PRIVILEGED_NEVER_RUNS;

/// A page entry holds its frame, the guest's permission in AP and UXN, and normal memory that EL1 never runs, tagged
/// with the slot's ASID; a table entry holds its table and the two low bits; an unmapped place leads, through one
/// empty table a level, to a last-level entry of 0.
#[test]
fn entries_hold_the_descriptor_bits_the_architecture_gives_them() {
    let pages = [
        (
            DataAccess::ReadWrite,
            InstructionFetch::Allowed,
            EL0_REACHES,
        ),
        (
            DataAccess::ReadOnly,
            InstructionFetch::Allowed,
            EL0_REACHES | READ_ONLY,
        ),
        (
            DataAccess::ReadOnly,
            InstructionFetch::Forbidden,
            EL0_REACHES | READ_ONLY | EL0_NEVER_RUNS,
        ),
        (DataAccess::Forbidden, InstructionFetch::Allowed, 0),
        (
            DataAccess::Forbidden,
            InstructionFetch::Forbidden,
            EL0_NEVER_RUNS,
        ),
    ];
    for (data_access, instruction_fetch, permission) in pages {
        assert_eq!(
            to_page_entry(FRAME, data_access, instruction_fetch),
            FRAME | EVERY_PAGE | permission,
            "{data_access:?} {instruction_fetch:?}"
        );
    }
    assert_eq!(to_table_entry(FRAME), FRAME | VALID_PAGE);
    assert_eq!(
        [unmapped_table(1), unmapped_table(2), unmapped_table(3)],
        [
            UNMAPPED_TABLES,
            UNMAPPED_TABLES + PAGE_SIZE,
            UNMAPPED_TABLES + 2 * PAGE_SIZE
        ]
    );
    assert_eq!(
        [
            to_unmapped_entry(0),
            to_unmapped_entry(1),
            to_unmapped_entry(2),
            to_unmapped_entry(3)
        ],
        [
            UNMAPPED_TABLES | VALID_PAGE,
            (UNMAPPED_TABLES + PAGE_SIZE) | VALID_PAGE,
            (UNMAPPED_TABLES + 2 * PAGE_SIZE) | VALID_PAGE,
            0
        ]
    );
}

/// Returns pages from the page numbered `first`, `count` of them, mapped readable and writable.
fn to_range(first: u64, count: u64) -> MappedRange {
    MappedRange {
        addresses: first * PAGE_SIZE..(first + count) * PAGE_SIZE,
        data_access: DataAccess::ReadWrite,
        instruction_fetch: InstructionFetch::Allowed,
    }
}

/// Pages in one last-level table: one table of level 3 covers 2 MiB.
const TABLE_PAGES: u64 = 512;
/// The bytes of the value assignments the counting test makes.
const TWO_BYTES: [u8; 2] = [0xab, 0xcd];

/// A range's pages lie under one table of each level while they stay inside 2 MiB, a range across the end of a table
/// takes the next table too, and a range that starts in the table the previous one ended in takes no new one.
#[test]
fn ranges_take_one_table_a_level_for_each_place_they_reach() {
    let cases = [
        (vec![to_range(1, 2)], [1, 1, 1]),
        (vec![to_range(1, 1), to_range(3, 1)], [1, 1, 1]),
        (vec![to_range(1, 1), to_range(TABLE_PAGES, 1)], [1, 1, 2]),
        (vec![to_range(TABLE_PAGES - 1, 2)], [1, 1, 2]),
        (
            vec![to_range(1, 1), to_range(TABLE_PAGES * TABLE_PAGES, 1)],
            [1, 2, 2],
        ),
        (vec![to_range(0, 3 * TABLE_PAGES)], [1, 1, 3]),
    ];
    for (mapped, wanted) in cases {
        assert_eq!(
            [
                count_tables(&mapped, 1),
                count_tables(&mapped, 2),
                count_tables(&mapped, 3)
            ],
            wanted,
            "{mapped:?}"
        );
    }
}

/// The resident pages a state needs are its frames and the tables under the top one, plus each page a value assignment
/// reaches; an empty one reaches none. A value past the addresses a program can use, or more pages than the resident
/// pages hold, gives none.
#[test]
fn a_state_needs_its_frames_tables_and_the_pages_its_values_reach() {
    let end = Arm64::<User>::ADDRESSABLE.end;
    let mapped = [to_range(1, 2)];
    let value = |start: u64, bytes: &'static [u8]| MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Borrowed(bytes),
    };
    let cases: [(Vec<MemoryDelta<'static, Arm64<User>>>, Option<u64>); 6] = [
        (vec![], Some(2 + 3)),
        (vec![value(PAGE_SIZE - 1, &TWO_BYTES)], Some(2 + 3 + 2)),
        (vec![value(PAGE_SIZE + 1, &[])], Some(2 + 3)),
        (vec![value(end - 1, &TWO_BYTES[..1])], Some(2 + 3 + 1)),
        (vec![value(end, &TWO_BYTES[..1])], None),
        (vec![value(u64::MAX, &TWO_BYTES)], None),
    ];
    for (case, (memory, wanted)) in cases.into_iter().enumerate() {
        assert_eq!(
            count_resident_pages(&memory, &mapped),
            wanted,
            "case {case}"
        );
    }
    // The most frames with their tables that fit, and one frame more.
    let needed = |frames: u64| frames + frames.div_ceil(TABLE_PAGES) + 2;
    let fitting = (1..)
        .find(|&frames| needed(frames + 1) > RESIDENT_ROOM)
        .expect("a count that does not fit");
    assert_eq!(
        count_resident_pages(&[], &[to_range(0, fitting)]),
        Some(needed(fitting))
    );
    assert_eq!(count_resident_pages(&[], &[to_range(0, fitting + 1)]), None);
}

/// A page the reuse test maps in some states and not in others, far from the state's own.
const ELSEWHERE: u64 = 64 * PAGE_SIZE;

/// Returns `count` one-byte value assignments in the page at [`DATA`], past the stored word.
fn to_values(count: usize) -> Vec<MemoryDelta<'static, Arm64<User>>> {
    (0..count)
        .map(|index| MemoryDelta::ValueAssignment {
            start: DATA + 64 + index as u64,
            bytes: Cow::Owned(vec![index as u8]),
        })
        .collect()
}

/// An incremental load keeps the frames earlier states gave while the changes it pairs, the guest's and the state's,
/// are at most 64 together, and starts the resident pages anew once they are more: a page one state mapped keeps its
/// frame through the next state that leaves it unmapped only in the first case. Each state runs as on a new machine.
///
/// Each state is loaded twice, first with one change more, the page of zeros around its instruction.
#[test]
#[ignore = "needs KVM"]
fn an_incremental_load_reuses_the_resident_pages_only_while_it_pairs_the_changes() {
    within_deadline(|| {
        let elsewhere = || to_permission(ELSEWHERE..ELSEWHERE + PAGE_SIZE, READ_WRITE);
        let with_elsewhere = |values: usize| {
            let mut extra = vec![elsewhere()];
            extra.extend(to_values(values));
            extra
        };
        // Each state, and whether the frame of the page elsewhere is still held after it: 44 changes, then 33 (its
        // first
        // load's 34 paired with the 44: anew), then 4 (38, then 9), then 31 (36, then 63).
        let states = [
            (with_elsewhere(40), true),
            (to_values(30), false),
            (with_elsewhere(0), true),
            (to_values(28), true),
        ];
        let mut chip = to_machine(MemoryLoading::Incremental);
        for (index, (extra, held)) in states.into_iter().enumerate() {
            let state = to_store(DATA + 8, extra);
            let expected = run_on(&mut to_machine(MemoryLoading::Full), &state);
            assert_eq!(run_on(&mut chip, &state), expected, "state {index}");
            assert_eq!(
                chip.resident.frames.contains_key(&ELSEWHERE),
                held,
                "state {index}"
            );
        }
    });
}

/// The check of a checked load says the guest holds the state's memory after a run that changed none of it, and says
/// it does not once a byte of a frame or a permission of a last-level entry is another.
#[test]
#[ignore = "needs KVM"]
fn the_check_of_a_checked_load_finds_a_byte_or_an_entry_the_state_does_not_give() {
    within_deadline(|| {
        let mut state = to_state(BREAKPOINT, DATA, ConditionFlags::empty());
        state.memory_mutations.push(MemoryDelta::ValueAssignment {
            start: DATA + 64,
            bytes: Cow::Borrowed(&TWO_BYTES),
        });
        let mut chip = to_machine(MemoryLoading::Checked);
        run_on(&mut chip, &state);
        let mut resolved = Resolved::default();
        resolve_memory(&state.memory_mutations, &mut resolved).expect("a state the chip runs");
        let memory = &state.memory_mutations;
        assert!(chip.check_guest_holds(memory, &resolved));
        let frame = chip.resident.frames[&DATA];
        chip.write_bytes(frame + 64, &[!TWO_BYTES[0]]);
        assert!(!chip.check_guest_holds(memory, &resolved), "another byte");
        chip.write_bytes(frame + 64, &TWO_BYTES[..1]);
        assert!(
            chip.check_guest_holds(memory, &resolved),
            "the byte put back"
        );
        let leaf = chip.resident.mapped[&DATA];
        let entry = chip.read_entry(leaf);
        chip.write_entry(leaf, entry | READ_ONLY);
        assert!(
            !chip.check_guest_holds(memory, &resolved),
            "another permission"
        );
    });
}

/// A chip without SVE refuses, before anything is written, a state whose first fault register or any predicate is not
/// zero, which it could not hold; the states after it, all of theirs zero, run as on a fresh machine. The chips here
/// have SVE, so the machine is told it has none.
#[test]
#[ignore = "needs KVM"]
fn a_chip_without_sve_refuses_a_state_with_a_predicate_or_a_first_fault_register() {
    within_deadline(|| {
        let mut first_fault = to_store(DATA, Vec::new());
        first_fault.processor.first_fault_register = 1;
        let mut predicate = to_store(DATA, Vec::new());
        predicate.processor.predicate_registers[3] = 1;
        for state in [first_fault, predicate] {
            let refusal = to_error(
                MemoryLoading::Full,
                |chip| chip.scalable_vectors = false,
                &state,
            );
            assert!(
                matches!(refusal, Refusal::PredicatesWithoutScalableVectors),
                "{refusal:?}"
            );
        }
    });
}

/// After a state loaded whole the incremental load no longer knows what the resident pages hold, so the next state
/// starts them anew: a page an earlier state mapped there loses its frame.
#[test]
#[ignore = "needs KVM"]
fn a_state_after_one_loaded_whole_starts_the_resident_pages_anew() {
    within_deadline(|| {
        let beyond = RESIDENT_ROOM + RESIDENT_ROOM / 4;
        let mut chip = to_machine(MemoryLoading::Incremental);
        run_on(
            &mut chip,
            &to_store(
                DATA + 8,
                vec![to_permission(ELSEWHERE..ELSEWHERE + PAGE_SIZE, READ_WRITE)],
            ),
        );
        assert!(chip.resident.frames.contains_key(&ELSEWHERE));
        let (exception, _, changes) = run_on(&mut chip, &to_large_store(beyond));
        assert_eq!((exception, changes), to_stored());
        run_on(&mut chip, &to_store(DATA + 8, Vec::new()));
        assert!(!chip.resident.frames.contains_key(&ELSEWHERE));
    });
}

/// The set-up's own pages come in this order from the handler on: the handler's code, its stack, then one table that
/// leads nowhere for each level below the top (three with four levels); the arena starts after them.
#[test]
fn the_arena_starts_after_the_handler_its_stack_and_three_unmapped_tables() {
    assert_eq!(
        [UNMAPPED_TABLES, ARENA_START],
        [HANDLER + 2 * PAGE_SIZE, HANDLER + 5 * PAGE_SIZE]
    );
}

/// Returns each run of pages EL0 may write after the machine's last state, and whether it kept the run's first frame.
fn to_writable_runs(chip: &KvmSingleStepMachine) -> Vec<(std::ops::Range<u64>, bool)> {
    chip.writable_runs
        .iter()
        .map(|run| (run.addresses.clone(), run.frame.is_some()))
        .collect()
}

/// The pages EL0 may write are runs of neighboring pages, two writable ranges side by side making one, with the run's
/// first frame while its pages lie on consecutive frames: always in a full load or a load into fresh resident pages,
/// and not once an incremental load gave the second page its frame before the first.
#[test]
#[ignore = "needs KVM"]
fn writable_pages_are_runs_with_their_first_frame_while_their_frames_follow_on() {
    within_deadline(|| {
        let fetchable = PagePermission::Mapped {
            data_access: DataAccess::ReadWrite,
            instruction_fetch: InstructionFetch::Allowed,
        };
        let first = to_permission(ELSEWHERE..ELSEWHERE + PAGE_SIZE, READ_WRITE);
        let second = to_permission(ELSEWHERE + PAGE_SIZE..ELSEWHERE + 2 * PAGE_SIZE, fetchable);
        let both = to_store(DATA + 8, vec![first, second.clone()]);
        let data = DATA..DATA + PAGE_SIZE;
        let joined = ELSEWHERE..ELSEWHERE + 2 * PAGE_SIZE;
        for loading in [MemoryLoading::Full, MemoryLoading::Incremental] {
            let mut chip = to_machine(loading);
            run_on(&mut chip, &both);
            assert_eq!(
                to_writable_runs(&chip),
                [(data.clone(), true), (joined.clone(), true)],
                "{loading:?}"
            );
        }
        let mut chip = to_machine(MemoryLoading::Incremental);
        run_on(&mut chip, &to_store(DATA + 8, vec![second]));
        run_on(&mut chip, &both);
        assert_eq!(to_writable_runs(&chip), [(data, true), (joined, false)]);
    });
}

/// Each run of addresses is held by the latest change that reaches it, pieces of one change join only where they meet,
/// and a change an earlier one hides cuts nothing.
#[test]
fn the_latest_change_holds_each_run_and_its_pieces_join_only_where_they_meet() {
    let cases = [
        (
            vec![(0..2, 5), (4..6, 5), (5..8, 1)],
            vec![(0..2, 5), (4..6, 5), (6..8, 1)],
        ),
        (vec![(0..10, 1), (2..4, 0)], vec![(0..10, 1)]),
        (
            vec![(0..10, 0), (2..4, 1)],
            vec![(0..2, 0), (2..4, 1), (4..10, 0)],
        ),
    ];
    let (mut bounds, mut open, mut latest) =
        (Vec::new(), std::collections::BinaryHeap::new(), Vec::new());
    for (given, wanted) in cases {
        let mut reaches: Vec<Reach> = given
            .iter()
            .map(|(addresses, change)| Reach {
                addresses: addresses.clone(),
                change: *change,
            })
            .collect();
        find_latest(&mut reaches, &mut bounds, &mut open, &mut latest);
        let runs: Vec<_> = latest
            .iter()
            .map(|reach| (reach.addresses.clone(), reach.change))
            .collect();
        assert_eq!(runs, wanted, "{given:?}");
    }
}

/// The runs of bytes a hook receives, in order.
#[derive(Default)]
struct Received(Vec<(u64, Vec<u8>)>);

impl wcontainers_processor_architecture::MemorySink<Arm64<User>> for Received {
    fn on_memory_mutated(&mut self, mutation: MemoryDelta<'_, Arm64<User>>) {
        match mutation {
            MemoryDelta::ValueAssignment { start, bytes } => self.0.push((start, bytes.to_vec())),
            MemoryDelta::PermissionAssignment { .. } => panic!("a window changed a permission"),
        }
    }
}

/// The end of the first of two windows the joining test passes changes through, and of the second.
const FIRST_WINDOW_END: u64 = 16;
const SECOND_WINDOW_END: u64 = 32;

/// A change that runs to the end of its window waits for the next window: it joins a change that starts where it ends,
/// and is passed on alone before one that starts later; a change that ends before its window's end is passed on at once.
#[test]
fn a_change_at_a_window_s_end_joins_only_the_change_that_starts_where_it_ends() {
    let value = |start: u64, bytes: &[u8]| MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Owned(bytes.to_vec()),
    };
    let cases = [
        (16, vec![(14, vec![1, 2, 3, 4])]),
        (20, vec![(14, vec![1, 2]), (20, vec![3, 4])]),
    ];
    for (second_start, wanted) in cases {
        let mut pending = None;
        let mut received = Received::default();
        join_across_windows(
            &mut pending,
            value(14, &[1, 2]),
            FIRST_WINDOW_END,
            &mut received,
        );
        assert_eq!(received.0, [], "held at the first window's end");
        join_across_windows(
            &mut pending,
            value(second_start, &[3, 4]),
            SECOND_WINDOW_END,
            &mut received,
        );
        assert_eq!((received.0, pending), (wanted, None), "{second_start}");
    }
}

/// Once a state is done, each of the resolving's buffers keeps room for at most its kept entries, however many the
/// state needed.
#[test]
fn the_resolving_keeps_room_for_its_kept_entries_only() {
    let mut resolved = Resolved::default();
    let many = 4 * KEPT_ENTRIES;
    resolved.mapped.reserve(many);
    resolved.values.reserve(many);
    resolved.reaches.reserve(many);
    resolved.latest.reserve(many);
    resolved.bounds.reserve(many);
    resolved.open.reserve(many);
    release_excess_room(&mut resolved);
    let rooms = [
        resolved.mapped.capacity(),
        resolved.values.capacity(),
        resolved.reaches.capacity(),
        resolved.latest.capacity(),
        resolved.bounds.capacity(),
        resolved.open.capacity(),
    ];
    assert_eq!(rooms, [KEPT_ENTRIES; 6]);
}

/// An incremental entry leaves the CPU where the last run parked it and writes only TPIDR_EL1, so a program counter
/// changed there sends the run to it, whether the next state's slot is the last one's or another; a plain entry writes
/// all three anew and runs the state. Without the change, and after it, each state runs as on a fresh machine.
#[test]
#[ignore = "needs KVM"]
fn an_incremental_entry_runs_on_from_where_the_cpu_parked_and_a_plain_one_writes_it_anew() {
    within_deadline(|| {
        let small = to_store(DATA + 8, Vec::new());
        // Loaded whole into the arena's slot, where an incremental load puts a small state into the resident slot.
        let whole = to_large_store(RESIDENT_ROOM + RESIDENT_ROOM / 4);
        let cases = [
            (MemoryLoading::Full, &small, &small),
            (MemoryLoading::Incremental, &small, &small),
            (MemoryLoading::Checked, &small, &small),
            (MemoryLoading::Incremental, &small, &whole),
            (MemoryLoading::Incremental, &whole, &small),
        ];
        for entry_path in [EntryPath::Plain, EntryPath::Incremental] {
            for (index, (loading, first, second)) in cases.into_iter().enumerate() {
                let expected =
                    [first, second, second].map(|state| run_on(&mut to_machine(loading), state));
                let mut chip = to_machine(loading);
                chip.entry_path = entry_path;
                let case = format!("{entry_path:?} {loading:?} case {index}");
                assert_eq!(run_on(&mut chip, first), expected[0], "{case}");
                assert_eq!(run_on(&mut chip, second), expected[1], "{case}");
                // Address 0, which no state here maps, so that EL1 running from it takes an instruction abort.
                if let Err(error) = chip.machine.set(Register::Pc, u64::MIN) {
                    panic!("{error:?}");
                }
                let answer = chip.execute_single_instruction(second.clone());
                match entry_path {
                    EntryPath::Plain => {
                        let after = answer.unwrap_or_else(|refusal| panic!("{case}: {refusal:?}"));
                        assert_eq!(after.processor.program_counter, CODE + 4, "{case}");
                    }
                    EntryPath::Incremental => {
                        let Err(Refusal::UnexpectedException {
                            syndrome,
                            return_address,
                            ..
                        }) = answer
                        else {
                            panic!("{case}: the entry wrote the program counter or not the slot");
                        };
                        assert_eq!(
                            (ESR_EL1::EC.read_as_enum::<Class>(syndrome), return_address),
                            (Some(Class::InstrAbortCurrentEL), u64::MIN),
                            "{case}"
                        );
                    }
                }
                assert_eq!(run_on(&mut chip, second), expected[2], "{case} after");
            }
        }
    });
}

/// A checked load panics when the guest lacks a page a value of the state reaches, here one no permission maps.
#[test]
#[ignore = "needs KVM"]
#[should_panic(expected = "checked loading: the guest holds memory other than the state's")]
fn a_checked_load_panics_where_the_guest_lacks_the_page_of_a_value() {
    within_deadline(|| {
        let state = to_store(
            DATA + 8,
            vec![MemoryDelta::ValueAssignment {
                start: ELSEWHERE + 8,
                bytes: Cow::Borrowed(&TWO_BYTES),
            }],
        );
        let mut chip = to_machine(MemoryLoading::Checked);
        run_on(&mut chip, &state);
        chip.resident.frames.remove(&ELSEWHERE);
        run_on(&mut chip, &state);
    });
}

/// Returns the bytes of guest memory at the addresses.
fn to_guest_bytes(chip: &KvmSingleStepMachine, addresses: std::ops::Range<u64>) -> Vec<u8> {
    let mut bytes = vec![0; (addresses.end - addresses.start) as usize];
    chip.read_bytes(addresses.start, &mut bytes);
    bytes
}

/// A run writes nothing of the set-up's own pages but the handler's stack: the boot map, the handler and the tables
/// that lead nowhere hold what the set-up wrote.
#[test]
#[ignore = "needs KVM"]
fn a_run_leaves_the_set_up_s_pages_but_the_handler_s_stack_as_they_were() {
    within_deadline(|| {
        let below = BOOT_MAP..HANDLER_STACK;
        let above = HANDLER_STACK + PAGE_SIZE..ARENA_START;
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            let before = [
                to_guest_bytes(&chip, below.clone()),
                to_guest_bytes(&chip, above.clone()),
            ];
            run_on(&mut chip, &to_store(DATA + 8, Vec::new()));
            let after = [
                to_guest_bytes(&chip, below.clone()),
                to_guest_bytes(&chip, above.clone()),
            ];
            assert!(after == before, "{loading:?}");
        }
    });
}

/// [RDVL X0, #1](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/RDVL--Read-multiple-of-vector-register-size-to-scalar-register-):
/// the vector length in bytes.
const READ_VECTOR_LENGTH: u32 = 0x04BF_5020;

/// Bytes of the shortest vector length, 128 bits, which the machine sets.
const SHORTEST_VECTOR_BYTES: u64 = 16;

/// On a host with SVE, EL0 runs SVE at the shortest vector length; without it the word is undefined.
#[test]
#[ignore = "needs KVM"]
fn sve_runs_at_el0_at_the_shortest_vector_length_where_the_host_has_it() {
    within_deadline(|| {
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            let after = to_after(
                &mut chip,
                to_state(READ_VECTOR_LENGTH, DATA, ConditionFlags::empty()),
            );
            let processor = after.processor;
            let wanted = if std::arch::is_aarch64_feature_detected!("sve") {
                (None, SHORTEST_VECTOR_BYTES, CODE + 4)
            } else {
                (Some(Exception::UndefinedInstruction), u64::MIN, CODE)
            };
            assert_eq!(
                (
                    processor.exception,
                    processor.general_purpose_registers[0],
                    processor.program_counter
                ),
                wanted,
                "{loading:?}"
            );
        }
    });
}

/// Where the next page lies apart from the large states' own: a gibibyte after them.
const FAR_START: u64 = 2 * FIRST_LEVEL_BLOCK;

/// A state that fits the resident pages alone, but not beside the frames an earlier state left there, starts them anew
/// and runs as on a fresh machine.
#[test]
#[ignore = "needs KVM"]
fn a_state_that_fits_the_resident_pages_only_when_they_are_empty_starts_them_anew() {
    within_deadline(|| {
        let writable = RESIDENT_ROOM * 3 / 5;
        let first = to_large_undefined(writable);
        let mut second = to_large_undefined(0);
        second.memory_mutations.push(to_permission(
            FAR_START..FAR_START + writable * PAGE_SIZE,
            READ_WRITE,
        ));
        for loading in [MemoryLoading::Incremental, MemoryLoading::Checked] {
            let expected = run_on(&mut to_machine(loading), &second);
            let mut chip = to_machine(loading);
            run_on(&mut chip, &first);
            assert!(
                chip.resident.frames.contains_key(&LARGE_START),
                "{loading:?}"
            );
            assert_eq!(run_on(&mut chip, &second), expected, "{loading:?}");
            let held = [
                chip.resident.frames.contains_key(&LARGE_START),
                chip.resident.frames.contains_key(&FAR_START),
            ];
            assert_eq!(held, [false, true], "{loading:?}");
        }
    });
}

/// The largest error number a Linux call returns, `MAX_ERRNO`
/// ([include/linux/err.h](https://github.com/torvalds/linux/blob/v7.0/include/linux/err.h)).
const LAST_ERROR_NUMBER: i32 = 4095;

/// A run goes on after `KVM_RUN` fails with EINTR, which a signal gives, and after no other error, which is the run's
/// ([KVM_RUN](https://docs.kernel.org/virt/kvm/api.html#kvm-run)); it ends when the call succeeds.
#[test]
fn only_a_signal_s_error_lets_a_run_go_on() {
    use wcontainers_kvm::Errno;
    assert_eq!(goes_on(Ok(())), Ok(false));
    assert_eq!(goes_on(Err(Errno::INTR)), Ok(true));
    for raw in (1..=LAST_ERROR_NUMBER).filter(|&raw| raw != Errno::INTR.raw_os_error()) {
        let number = Errno::from_raw_os_error(raw);
        assert_eq!(goes_on(Err(number)), Err(number), "error number {raw}");
    }
}

/// [PFALSE P3.B](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/PFALSE--Set-all-predicate-elements-to-false-).
const CLEAR_PREDICATE_3: u32 = 0x2518_E403;
/// The predicate the instruction clears.
const CLEARED: usize = 3;
/// Every byte element of the shortest vector, and every other one.
const EVERY_ELEMENT: u16 = u16::MAX;
const EVERY_OTHER_ELEMENT: u16 = 0x5555;

/// On a host with SVE the predicates go into the guest and come back: the one the instruction clears is clear after, and
/// each other holds what the state gave it; without SVE the state is refused.
#[test]
#[ignore = "needs KVM"]
fn predicates_go_in_and_come_back_where_the_host_has_sve() {
    within_deadline(|| {
        let mut state = to_state(CLEAR_PREDICATE_3, DATA, ConditionFlags::empty());
        let mut predicates = [EVERY_OTHER_ELEMENT; _];
        predicates[CLEARED] = EVERY_ELEMENT;
        state.processor.predicate_registers = predicates;
        let mut wanted = predicates;
        wanted[CLEARED] = u16::MIN;
        for loading in LOADINGS {
            let answer = to_machine(loading).execute_single_instruction(state.clone());
            if std::arch::is_aarch64_feature_detected!("sve") {
                let after = answer.unwrap_or_else(|refusal| panic!("{loading:?}: {refusal:?}"));
                let processor = after.processor;
                assert_eq!(
                    (
                        processor.exception,
                        processor.program_counter,
                        processor.predicate_registers
                    ),
                    (None, CODE + 4, wanted),
                    "{loading:?}"
                );
            } else {
                assert!(
                    matches!(answer, Err(Refusal::PredicatesWithoutScalableVectors)),
                    "{loading:?}"
                );
            }
        }
    });
}

/// A block descriptor's valid bit, and AttrIndx at 1, MAIR's device memory, in bits 4 to 2
/// ([Arm ARM D8.3](https://developer.arm.com/documentation/ddi0487/latest)).
const VALID_BLOCK: u64 = 0b01;
const DEVICE_INDEX: u64 = 1 << 2;
/// The boot map's top-level table, and its one table of blocks a page after it.
const BOOT_ROOT: u64 = 0x4000_0000;
/// The top-level entry of the handler's half's first address, whose bits 47 to 39 are zero, and the bytes of an entry.
const HANDLER_HALF_ENTRY: u64 = 0;
const DESCRIPTOR_BYTES: u64 = 8;
/// One gibibyte of memory after the devices' gibibyte.
const BOOT_MEMORY: u64 = 1 << 30;

/// The boot map holds one table entry, for the handler's half, and one block entry for each gibibyte: the devices', as
/// device memory neither level runs, then memory's, as normal memory EL0 never runs; each global, accessed and inner
/// shareable, and reached by EL1 alone.
#[test]
fn the_boot_map_holds_the_device_and_memory_blocks_the_architecture_gives_them() {
    let mut written = Vec::new();
    crate::boot::write_boot_map(BOOT_ROOT, BOOT_MEMORY, |at, entry| {
        written.push((at, entry))
    });
    let blocks = BOOT_ROOT + PAGE_SIZE;
    let handler = VALID_BLOCK | ACCESSED | INNER_SHAREABLE | EL0_NEVER_RUNS;
    assert_eq!(
        written,
        [
            (
                BOOT_ROOT + HANDLER_HALF_ENTRY * DESCRIPTOR_BYTES,
                blocks | VALID_PAGE
            ),
            (blocks, handler | PRIVILEGED_NEVER_RUNS | DEVICE_INDEX),
            (blocks + DESCRIPTOR_BYTES, BOOT_MEMORY | handler),
        ]
    );
}

/// The handler ends with the doorbell, `mov x0`, `hvc #0`, then the branch back to the entry: three instructions of four
/// bytes from the doorbell to the handler's end.
const DOORBELL_TO_END: u64 = 3 * 4;

/// A run that reaches the doorbell without the handler ending the slot is refused, and the next state runs as on a fresh
/// machine: a slot starts as one that has not run.
#[test]
#[ignore = "needs KVM"]
fn a_doorbell_before_the_slot_ends_is_refused() {
    within_deadline(|| {
        let state = to_store(DATA + 8, Vec::new());
        let expected = run_on(&mut to_machine(MemoryLoading::Full), &state);
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            chip.entry_path = EntryPath::Incremental;
            run_on(&mut chip, &state);
            let doorbell = linear(HANDLER) + HANDLER_CODE.len() as u64 - DOORBELL_TO_END;
            if let Err(error) = chip.machine.set(Register::Pc, doorbell) {
                panic!("{error:?}");
            }
            let answer = chip.execute_single_instruction(state.clone());
            assert!(
                matches!(answer, Err(Refusal::SlotNotRun)),
                "{loading:?}: {:?}",
                answer.map(|after| after.processor.program_counter)
            );
            assert_eq!(run_on(&mut chip, &state), expected, "{loading:?} after");
        }
    });
}

/// The doorbell's function number in [SMC Calling Convention](https://developer.arm.com/documentation/den0028/latest)
/// terms: a yielding 32-bit call (bits 31 and 30 clear) of the OEM service owner (3, bits 29 to 24), function 0.
const OEM_SERVICE_CALL_0: u32 = 0x0300_0000;

/// The doorbell is the first OEM service call, which no hypervisor defines.
#[test]
fn the_doorbell_is_the_first_oem_service_call() {
    assert_eq!(crate::guest_layout::DOORBELL_FUNCTION, OEM_SERVICE_CALL_0);
}

/// A fault address the decoding test gives every syndrome.
const FAULT_ADDRESS: u64 = 0x1234_5678_9abc;

/// Each syndrome a modeled exception has, written out from the Arm ARM's ESR_EL1 layout (EC in bits 31 to 26, IL bit
/// 25 set, then the class's own bits:
/// [ESR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ESR-EL1--Exception-Syndrome-Register--EL1-)),
/// decodes to its exception, which encodes back to it.
#[test]
fn each_modeled_syndrome_is_the_exception_the_architecture_names() {
    use wcontainers_processor_architecture_arm64::{SmeTrapCode, SystemAccess, WaitInstruction};
    let data_abort = |status, access| Exception::DataAbort {
        status,
        access,
        address: FAULT_ADDRESS,
    };
    let cases = [
        (0x0200_0000, Exception::UndefinedInstruction),
        (
            0x8A00_0000,
            Exception::ProgramCounterAlignmentFault {
                address: FAULT_ADDRESS,
            },
        ),
        (0x9A00_0000, Exception::StackPointerAlignmentFault),
        (
            0x8200_0007,
            Exception::InstructionAbort {
                status: FaultStatus::TranslationFaultLevel3,
                address: FAULT_ADDRESS,
            },
        ),
        (
            0x8200_000F,
            Exception::InstructionAbort {
                status: FaultStatus::PermissionFaultLevel3,
                address: FAULT_ADDRESS,
            },
        ),
        (
            0x9200_0004,
            data_abort(FaultStatus::TranslationFaultLevel0, AccessDirection::Read),
        ),
        (
            0x9200_0047,
            data_abort(FaultStatus::TranslationFaultLevel3, AccessDirection::Write),
        ),
        (
            0x9200_004F,
            data_abort(FaultStatus::PermissionFaultLevel3, AccessDirection::Write),
        ),
        (
            0x9200_0021,
            data_abort(FaultStatus::AlignmentFault, AccessDirection::Read),
        ),
        (0xF200_1234, Exception::Breakpoint { comment: 0x1234 }),
        (0x7600_0000, Exception::SmeTrap(SmeTrapCode::Disabled)),
        (
            0x7600_0002,
            Exception::SmeTrap(SmeTrapCode::NotInStreamingMode),
        ),
        (0x5600_00AB, Exception::SupervisorCall { immediate: 0xAB }),
        (
            0x07E0_0000,
            Exception::WaitTrapped(WaitInstruction::WaitForInterrupt),
        ),
        (
            0x07E0_0001,
            Exception::WaitTrapped(WaitInstruction::WaitForEvent),
        ),
        // Op0 3, Op2 1, Op1 3, CRn 14, Rt 5, CRm 2, a read.
        (
            0x6232_F8A5,
            Exception::SystemAccessTrapped(SystemAccess {
                op0: 3,
                op1: 3,
                crn: 14,
                crm: 2,
                op2: 1,
                rt: 5,
                direction: AccessDirection::Read,
            }),
        ),
    ];
    for (syndrome, exception) in cases {
        assert_eq!(
            (
                to_exception(syndrome, FAULT_ADDRESS),
                to_syndrome(exception)
            ),
            (Some(exception), syndrome),
            "{syndrome:#x}"
        );
    }
}

/// Every state starts the arena at its start again, and reaches nothing an earlier state mapped.
///
/// So a state that fills the arena runs a second time on the same machine; then a store where its writable pages lay
/// faults at the last level, which the unmapped tables lead to, and only the new state's own page is writable, in every
/// loading mode.
#[test]
#[ignore = "needs KVM"]
fn each_state_starts_the_arena_anew_and_reaches_nothing_an_earlier_one_mapped() {
    within_deadline(|| {
        let whole = |writable| SLOT_AND_TOP_TABLE + to_mapped_pages(writable);
        let (filling, _) = to_filling(whole, ARENA_ROOM);
        let fault = Exception::DataAbort {
            status: FaultStatus::TranslationFaultLevel3,
            access: AccessDirection::Write,
            address: LARGE_START,
        };
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            for round in 0..2 {
                let (exception, _, changes) = run_on(&mut chip, &to_large_store(filling));
                assert_eq!(
                    (exception, changes),
                    to_stored(),
                    "{loading:?} round {round}"
                );
            }
            assert_eq!(
                run_on(&mut chip, &to_store(LARGE_START, Vec::new())),
                (Some(fault), CODE, Vec::new()),
                "{loading:?}"
            );
            assert_eq!(
                to_writable_runs(&chip),
                [(DATA..DATA + PAGE_SIZE, true)],
                "{loading:?}"
            );
        }
    });
}

/// [LDR X0, \[SP\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--immediate---Load-register--immediate--), a load from SP.
const LOAD_FROM_STACK: u32 = 0xF940_03E0;
/// [MRS X0, DCZID_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/DCZID-EL0--Data-Cache-Zero-ID-Register).
const READ_ZERO_BLOCK_ID: u32 = 0xD53B_00E0;
/// [DC ZVA, X1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/DC--Data-cache-operation--an-alias-of-SYS-).
const ZERO_BLOCK: u32 = 0xD50B_7421;
/// [MRS X0, CTR_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CTR-EL0--Cache-Type-Register).
const READ_CACHE_TYPE: u32 = 0xD53B_0020;
/// [MRS X0, SCXTNUM_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCXTNUM-EL0--EL0-Read-Write-Software-Context-Number), op0 3, op1 3, CRn 13, CRm 0, op2 7.
const READ_CONTEXT_NUMBER: u32 = 0xD53B_D0E0;

/// The prohibit bit of DCZID_EL0, bit 4, set when `dc zva` is not allowed.
const ZERO_PROHIBITED: u64 = 1 << 4;
/// The block size field of DCZID_EL0, bits 3 to 0, the log2 of the zeroed block's size in words.
const BLOCK_SIZE_FIELD: u64 = 0b1111;
/// Bytes of the word the block size field of DCZID_EL0 counts in.
const ZERO_BLOCK_WORD_BYTES: u64 = 4;
/// Runs the word at CODE with the stack pointer and DATA's bytes, and gives what the instruction does and X0 after.
fn run_with(
    chip: &mut KvmSingleStepMachine,
    word: u32,
    stack_pointer: u64,
    data: Option<u8>,
) -> (Outcome, u64) {
    let mut state = to_state(word, DATA, ConditionFlags::empty());
    state.processor.stack_pointer = stack_pointer;
    if let Some(byte) = data {
        state.memory_mutations.push(MemoryDelta::ValueAssignment {
            start: DATA,
            bytes: Cow::Owned(vec![byte; PAGE_SIZE as usize]),
        });
    }
    let own = state.memory_mutations.len();
    let after = to_after(chip, state);
    let changes = after.memory_mutations[own..]
        .iter()
        .map(|mutation| match mutation {
            MemoryDelta::ValueAssignment { start, bytes } => (*start, bytes.to_vec()),
            MemoryDelta::PermissionAssignment { .. } => panic!("the chip changed a permission"),
        })
        .collect();
    let processor = after.processor;
    (
        (processor.exception, processor.program_counter, changes),
        processor.general_purpose_registers[0],
    )
}

/// A program at EL0 has the SCTLR_EL1 controls Linux gives it.
///
/// As [INIT_SCTLR_EL1_MMU_ON](https://github.com/torvalds/linux/blob/v7.0/arch/arm64/include/asm/sysreg.h) has them: a
/// load through a stack pointer off 16 bytes takes an SP alignment fault and one on 16 bytes runs (SA0); `dc zva` is
/// allowed, so DCZID_EL0.DZP reads 0 and the instruction zeroes its block (DZE); CTR_EL0 reads (UCT); and SCXTNUM_EL0
/// traps where the chip has it, and is undefined where it does not (TSCXT).
#[test]
#[ignore = "needs KVM"]
fn el0_has_the_controls_linux_gives_a_program() {
    within_deadline(|| {
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            let case = format!("{loading:?}");
            let misaligned = DATA + wcontainers_abi::STACK_ALIGNMENT / 2;
            assert_eq!(
                run_with(&mut chip, LOAD_FROM_STACK, misaligned, None).0,
                (
                    Some(Exception::StackPointerAlignmentFault),
                    CODE,
                    Vec::new()
                ),
                "{case}"
            );
            assert_eq!(
                run_with(&mut chip, LOAD_FROM_STACK, DATA, None),
                ((None, CODE + 4, Vec::new()), u64::MIN),
                "{case}"
            );
            let ((exception, program_counter, _), zero_block_id) =
                run_with(&mut chip, READ_ZERO_BLOCK_ID, DATA, None);
            assert_eq!((exception, program_counter), (None, CODE + 4), "{case}");
            assert_eq!(zero_block_id & ZERO_PROHIBITED, u64::MIN, "{case}");
            let block = ZERO_BLOCK_WORD_BYTES << (zero_block_id & BLOCK_SIZE_FIELD);
            assert_eq!(
                run_with(&mut chip, ZERO_BLOCK, DATA, Some(u8::MAX)).0,
                (None, CODE + 4, vec![(DATA, vec![0; block as usize])]),
                "{case}"
            );
            let ((exception, program_counter, _), _) =
                run_with(&mut chip, READ_CACHE_TYPE, DATA, None);
            assert_eq!((exception, program_counter), (None, CODE + 4), "{case}");
            // A chip with SCXTNUM_EL0 traps the access, and one without has no such register; Linux sends SIGILL for
            // both.
            let trapped = Exception::SystemAccessTrapped(
                wcontainers_processor_architecture_arm64::SystemAccess {
                    op0: 3,
                    op1: 3,
                    crn: 13,
                    crm: 0,
                    op2: 7,
                    rt: 0,
                    direction: AccessDirection::Read,
                },
            );
            let (exception, program_counter, changes) =
                run_with(&mut chip, READ_CONTEXT_NUMBER, DATA, None).0;
            println!("{case}: SCXTNUM_EL0 gives {exception:?}");
            assert!(
                exception == Some(trapped) || exception == Some(Exception::UndefinedInstruction),
                "{case}: {exception:?}"
            );
            assert_eq!((program_counter, changes), (CODE, Vec::new()), "{case}");
        }
    });
}

/// SCTLR_EL1 as Linux sets it on a little-endian kernel, every bit.
///
/// [INIT_SCTLR_EL1_MMU_ON](https://github.com/torvalds/linux/blob/v7.0/arch/arm64/include/asm/sysreg.h) has it on a
/// little-endian kernel (ENDIAN_SET_EL1 is 0), each bit at its place in the Arm manual's
/// [SCTLR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCTLR-EL1--System-Control-Register--EL1-):
/// M 0, C 2, SA 3, SA0 4, SED 8, EOS 11, I 12, DZE 14, UCT 15, nTWE 18, TSCXT 20, IESB 21, EIS 22, SPAN 23, UCI 26,
/// nTLSMD 28, LSMAOE 29, ITFSB 37 and EPAN 57; every other bit clear.
const LINUX_SCTLR_EL1: u64 = 0x0200_0020_34F4_D91D;

/// TCR_EL1 without its physical address size and E0PD1, every bit.
///
/// Each field is at its place in the Arm manual's [TCR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCR-EL1--Translation-Control-Register--EL1-):
/// T0SZ and T1SZ 16 (bits 5:0 and 21:16, 48-bit halves), IRGN0, ORGN0, IRGN1 and ORGN1 0b01 (write-back,
/// read-allocate, write-allocate; bits 9:8, 11:10, 25:24, 27:26), SH0 and SH1 0b11 (inner shareable; bits 13:12,
/// 29:28), TG0 0b00 and TG1 0b10 (4 KiB; bits 15:14, 31:30), AS 1 (16-bit ASIDs, bit 36) and TBI0 1 (bit 37), as
/// Linux sets those two; EPD0, A1 (the ASID is TTBR0's), EPD1, TBI1, HA, HD and every other bit clear.
const TCR_EL1_BUT_SIZE: u64 = 0x0000_0030_B510_3510;
/// Where the physical address size of TCR_EL1 starts.
///
/// IPS is bits 34:32; it takes PARange, bits 3:0 of ID_AA64MMFR0_EL1, as Linux's `tcr_compute_pa_size` does.
const PHYSICAL_SIZE_SHIFT: u32 = 32;
/// E0PD1 of TCR_EL1, bit 56.
const KERNEL_HALF_FAULTS_AT_EL0: u64 = 1 << 56;
/// MAIR_EL1 with normal write-back memory at index 0 and Device-nGnRE at index 1.
///
/// Attr0 0xFF is write-back non-transient read- and write-allocate, inner and outer; Attr1 0x04 is Device-nGnRE ([MAIR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MAIR-EL1--Memory-Attribute-Indirection-Register--EL1-)).
const BOOT_MAIR_EL1: u64 = 0x04FF;
/// FPEN of CPACR_EL1 at 0b11, so no floating-point or SIMD instruction traps.
///
/// FPEN is bits 21:20 ([CPACR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CPACR-EL1--Architectural-Feature-Access-Control-Register)).
const FLOATING_POINT_UNTRAPPED: u64 = 0b11 << 20;
/// ZEN of CPACR_EL1, bits 17:16, at 0b11, so no SVE instruction traps.
const SVE_UNTRAPPED: u64 = 0b11 << 16;
/// SMEN of CPACR_EL1, bits 25:24, at 0b11, so no SME instruction traps.
const SME_UNTRAPPED: u64 = 0b11 << 24;
/// PSTATE at the handler's entry: EL1 on its own stack with every interrupt masked.
///
/// M is 0b0101 (EL1h, bits 3:0), and F, I, A and D (bits 6 to 9) are set ([SPSR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SPSR-EL1--Saved-Program-Status-Register--EL1-)).
const HANDLER_PSTATE: u64 = 0x3C5;

/// Each boot register is whole the value its reference gives, for a chip of each physical address size.
///
/// Only PARange of ID_AA64MMFR0_EL1 is read, and the root goes to TTBR1_EL1 as it is.
#[test]
fn each_boot_register_holds_the_value_its_reference_gives_bit_by_bit() {
    for (physical_range, root) in [
        (0b0000, 0x1234_5000),
        (0b0101, 0x4000_0000),
        (0b0110, 0x8000_0000_0000),
    ] {
        let other_fields = u64::MAX << 4;
        let registers = crate::boot::to_boot_registers(root, other_fields | physical_range);
        assert_eq!(
            (
                registers.sctlr,
                registers.tcr,
                registers.mair,
                registers.cpacr,
                registers.ttbr1,
                registers.pstate
            ),
            (
                LINUX_SCTLR_EL1,
                TCR_EL1_BUT_SIZE | (physical_range << PHYSICAL_SIZE_SHIFT),
                BOOT_MAIR_EL1,
                FLOATING_POINT_UNTRAPPED,
                root,
                HANDLER_PSTATE
            ),
            "PARange {physical_range:#b}"
        );
    }
}

/// A 4-bit ID register field moved to bit 0; any value but 0 says the feature is there.
const FIELD: u64 = 0b1111;

/// Before any run, the virtual CPU holds whole each system register the set-up writes.
///
/// They are the boot registers with the chip's own IPS, E0PD1 where ID_AA64MMFR2_EL1.E0PD (bits 63:60) says the chip has it, and ZEN and SMEN where
/// ID_AA64PFR0_EL1.SVE (bits 35:32) and ID_AA64PFR1_EL1.SME (bits 27:24) say so; the handler's vectors and stack at
/// their linear addresses; software step and breakpoints at EL0 on (MDSCR_EL1.SS, bit 0, and MDE, bit 15); breakpoint 0
/// off; and the shortest vector length where the chip has SVE (ZCR_EL1 0).
#[test]
#[ignore = "needs KVM"]
fn the_cpu_holds_each_system_register_its_set_up_writes() {
    within_deadline(|| {
        for loading in LOADINGS {
            let chip = to_machine(loading);
            let read = |register| match chip.machine.get(register) {
                Ok(value) => value,
                Err(error) => panic!("{loading:?}: {error:?}"),
            };
            let physical_range = read(Register::MemoryModelFeatures) & FIELD;
            let has_e0pd = (read(Register::MemoryModelFeatures2) >> 60) & FIELD != 0;
            let has_sve = (read(Register::ProcessorFeatures) >> 32) & FIELD != 0;
            let has_sme = (read(Register::ProcessorFeatures1) >> 24) & FIELD != 0;
            let when = |has: bool, bits: u64| if has { bits } else { u64::MIN };
            let expected = [
                (Register::Sctlr, LINUX_SCTLR_EL1),
                (
                    Register::Tcr,
                    TCR_EL1_BUT_SIZE
                        | (physical_range << PHYSICAL_SIZE_SHIFT)
                        | when(has_e0pd, KERNEL_HALF_FAULTS_AT_EL0),
                ),
                (Register::Mair, BOOT_MAIR_EL1),
                (
                    Register::Cpacr,
                    FLOATING_POINT_UNTRAPPED
                        | when(has_sve, SVE_UNTRAPPED)
                        | when(has_sme, SME_UNTRAPPED),
                ),
                // The boot map at the first byte of guest memory, 1 GiB.
                (Register::Ttbr1, 0x4000_0000),
                // The handler after the boot map's two pages, and its stack's top two pages after it, in the half from
                // 0xFFFF_0000_0000_0000.
                (Register::Vectors, 0xFFFF_0000_4000_2000),
                (Register::StackEl1, 0xFFFF_0000_4000_4000),
                (Register::DebugControl, 0x8001),
            ];
            println!(
                "{loading:?}: PARange {physical_range:#b}, E0PD {has_e0pd}, SVE {has_sve}, SME {has_sme}"
            );
            for (register, value) in expected {
                assert_eq!(read(register), value, "{loading:?} {register:?}");
            }
            if has_sve {
                assert_eq!(read(Register::SveControl), u64::MIN, "{loading:?}");
            }
        }
    });
}

/// [WFE](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/WFE--Wait-for-event-).
const WAIT_FOR_EVENT: u32 = 0xD503_205F;
/// [CFP RCTX, X0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CFP--Control-flow-prediction-restriction-by-context--an-alias-of-SYS-), SYS #3, C7, C3, #4.
const RESTRICT_FLOW_PREDICTION: u32 = 0xD50B_7380;
/// [DVP RCTX, X0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/DVP--Data-value-prediction-restriction-by-context--an-alias-of-SYS-), SYS #3, C7, C3, #5.
const RESTRICT_VALUE_PREDICTION: u32 = 0xD50B_73A0;
/// [PACIA X0, X1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/PACIA--PACIA1716--PACIASP--PACIAZ--PACIZA--Pointer-Authentication-Code-for-instruction-address--using-key-A-).
const SIGN_POINTER: u32 = 0xDAC1_0020;
/// PACIB X0, X1, the same with key B.
const SIGN_POINTER_KEY_B: u32 = 0xDAC1_0420;
/// [PACDA X0, X1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/PACDA--PACDZA--Pointer-Authentication-Code-for-data-address--using-key-A-).
const SIGN_DATA_POINTER: u32 = 0xDAC1_0820;
/// PACDB X0, X1, the same with key B.
const SIGN_DATA_POINTER_KEY_B: u32 = 0xDAC1_0C20;
/// [LDAR X0, \[X1\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDAR--Load-acquire-register-).
const LOAD_ACQUIRE: u32 = 0xC8DF_FC20;
/// An offset whose 8 bytes cross the 16-byte boundary after it.
const ACROSS_16_BYTES: u64 = 12;
/// MRS X0, S3_3_C15_C0_0: a register of the implementation-defined space, op0 3, op1 3, CRn 15, CRm 0, op2 0.
const READ_IMPLEMENTATION_DEFINED: u32 = 0xD53B_F000;

/// Seconds within which every case of the EL0 controls ends on every loading.
///
/// A CPU left waiting by an untrapped `wfi`, or one whose handler cannot run, fails the test then instead of hanging.
const CONTROLS_DEADLINE_SECONDS: u64 = 30;

/// Each instruction a bit of Linux's SCTLR_EL1 governs at EL0 runs or traps as that bit says.
///
/// This holds in every loading, within [`CONTROLS_DEADLINE_SECONDS`]: `wfi` traps (nTWI clear) and `wfe` runs (an
/// exception return sets the event register, so it does not wait with nTWE set or clear); `msr daifset` traps (UMA
/// clear), its syndrome as the Arm manual gives an MSR (immediate): op0 0, CRn 4, CRm the immediate, Rt 31; CFP and
/// DVP RCTX trap (EnRCTX clear); `dc civac` runs on a mapped page (UCI set); a load one byte off its size runs and
/// reads its bytes little-endian (A and E0E clear); PACIA, PACIB, PACDA and PACDB give their pointer back unchanged
/// (EnIA, EnIB, EnDA and EnDB clear); a load-acquire of 8 bytes that crosses a 16-byte boundary takes an alignment
/// fault (nAA clear; the Arm manual's `AArch64.UnalignedAccessFaults`); and a read of the implementation-defined
/// space is undefined, as Linux gives it with TIDCP clear and as FEAT_TIDCP1 gives it with TIDCP set. SA0, DZE, UCT
/// and TSCXT have their own test.
#[test]
#[ignore = "needs KVM"]
fn el0_runs_or_traps_each_instruction_linux_s_sctlr_el1_governs() {
    within_deadline(|| {
        let trapped = |crn, crm, op2| {
            Some(Exception::SystemAccessTrapped(
                wcontainers_processor_architecture_arm64::SystemAccess {
                    op0: 1,
                    op1: 3,
                    crn,
                    crm,
                    op2,
                    rt: 0,
                    direction: AccessDirection::Write,
                },
            ))
        };
        let none = ConditionFlags::empty();
        let mut unaligned = to_state(LOAD, DATA + 1, none);
        unaligned
            .memory_mutations
            .push(MemoryDelta::ValueAssignment {
                start: DATA,
                bytes: Cow::Owned((1..=16).collect()),
            });
        let signed = |word| {
            let mut state = to_state(word, DATA, none);
            state.processor.general_purpose_registers[0] = DATA;
            state
        };
        let mask_trapped = Some(Exception::SystemAccessTrapped(
            wcontainers_processor_architecture_arm64::SystemAccess {
                op0: 0,
                op1: 3,
                crn: 4,
                crm: 2,
                op2: 6,
                rt: 31,
                direction: AccessDirection::Write,
            },
        ));
        let ran = |x0| (None, CODE + 4, x0);
        let cases = [
            (
                "wfi",
                to_state(WAIT_FOR_INTERRUPT, DATA, none),
                (
                    Some(Exception::WaitTrapped(
                        wcontainers_processor_architecture_arm64::WaitInstruction::WaitForInterrupt,
                    )),
                    CODE,
                    u64::MIN,
                ),
            ),
            ("wfe", to_state(WAIT_FOR_EVENT, DATA, none), ran(u64::MIN)),
            (
                "msr daifset",
                to_state(MASK_INTERRUPTS, DATA, none),
                (mask_trapped, CODE, u64::MIN),
            ),
            (
                "cfp",
                to_state(RESTRICT_FLOW_PREDICTION, DATA, none),
                (trapped(7, 3, 4), CODE, u64::MIN),
            ),
            (
                "dvp",
                to_state(RESTRICT_VALUE_PREDICTION, DATA, none),
                (trapped(7, 3, 5), CODE, u64::MIN),
            ),
            (
                "dc civac",
                to_state(CLEAN_AND_INVALIDATE, DATA, none),
                ran(u64::MIN),
            ),
            ("unaligned load", unaligned, ran(0x0908_0706_0504_0302)),
            ("pacia", signed(SIGN_POINTER), ran(DATA)),
            ("pacib", signed(SIGN_POINTER_KEY_B), ran(DATA)),
            ("pacda", signed(SIGN_DATA_POINTER), ran(DATA)),
            ("pacdb", signed(SIGN_DATA_POINTER_KEY_B), ran(DATA)),
            (
                "unaligned ldar",
                to_state(LOAD_ACQUIRE, DATA + ACROSS_16_BYTES, none),
                (
                    Some(Exception::DataAbort {
                        status: FaultStatus::AlignmentFault,
                        access: AccessDirection::Read,
                        address: DATA + ACROSS_16_BYTES,
                    }),
                    CODE,
                    u64::MIN,
                ),
            ),
            (
                "implementation-defined read",
                to_state(READ_IMPLEMENTATION_DEFINED, DATA, none),
                (Some(Exception::UndefinedInstruction), CODE, u64::MIN),
            ),
        ];
        let (sender, receiver) = std::sync::mpsc::channel();
        let runs = cases.clone();
        std::thread::spawn(move || {
            for loading in LOADINGS {
                let mut chip = to_machine(loading);
                for (name, state, _) in &runs {
                    let after = to_after(&mut chip, state.clone());
                    let own = state.memory_mutations.len();
                    let processor = after.processor;
                    let outcome = (
                        processor.exception,
                        processor.program_counter,
                        processor.general_purpose_registers[0],
                    );
                    let changed = after.memory_mutations.len() - own;
                    if sender.send((loading, *name, outcome, changed)).is_err() {
                        return;
                    }
                }
            }
        });
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(CONTROLS_DEADLINE_SECONDS);
        for loading in LOADINGS {
            for (name, _, expected) in &cases {
                let left = deadline.saturating_duration_since(std::time::Instant::now());
                let observed = match receiver.recv_timeout(left) {
                    Ok(observed) => observed,
                    Err(error) => panic!(
                        "{loading:?} {name}: no outcome within {CONTROLS_DEADLINE_SECONDS} s ({error})"
                    ),
                };
                assert_eq!(
                    observed,
                    (loading, *name, *expected, 0),
                    "{loading:?} {name}"
                );
            }
        }
    });
}

/// KVM's number of a system register holds each of the encoding's fields in KVM's place.
///
/// It is `0x6030 0000 0013` then op0 in two bits, op1 in three, CRn in four, CRm in four and op2 in three
/// ([KVM_SET_ONE_REG](https://docs.kernel.org/virt/kvm/api.html#kvm-set-one-reg), arm64 system registers): CTR_EL0
/// (3, 3, 0, 0, 1), every field full, and each field another value.
#[test]
fn a_system_register_s_number_holds_each_field_in_kvm_s_place() {
    use crate::machine::{system, to_system_id};
    let cases = [
        (system(3, 3, 0, 0, 1), 0x6030_0000_0013_D801),
        (system(3, 7, 15, 15, 7), 0x6030_0000_0013_FFFF),
        (system(2, 5, 9, 6, 3), 0x6030_0000_0013_ACB3),
    ];
    for (register, number) in cases {
        assert_eq!(to_system_id(register), number);
    }
}

/// A page past the arena that no state and no error test touches.
const UNTOUCHED: u64 = ARENA.end + 2 * PAGE_SIZE;

/// A machine is made anew only after a state that failed, and the new one loads and enters as the failed one did.
///
/// A new machine runs its first states itself, so what its memory held stays; the machine after a failure is a new one,
/// whose memory holds zeros there.
#[test]
#[ignore = "needs KVM"]
fn a_machine_is_made_anew_only_after_a_failure_and_loads_and_enters_as_before() {
    within_deadline(|| {
        let state = to_store(DATA + 8, Vec::new());
        let stored = (
            None,
            CODE + 4,
            vec![(DATA + 8, STORED.to_le_bytes().to_vec())],
        );
        for loading in LOADINGS {
            for entry_path in [EntryPath::Plain, EntryPath::Incremental] {
                let case = format!("{loading:?} {entry_path:?}");
                let mut chip = to_machine(loading);
                chip.entry_path = entry_path;
                chip.write_bytes(UNTOUCHED, &TWO_BYTES);
                for _ in 0..2 {
                    assert_eq!(run_on(&mut chip, &state), stored, "{case}");
                }
                assert_eq!(
                    to_guest_bytes(&chip, UNTOUCHED..UNTOUCHED + 2),
                    TWO_BYTES,
                    "{case}"
                );
                // Undefined code at both entries, the plain one's and where an incremental entry goes on from.
                chip.entry = linear(ARENA.end);
                if let Err(error) = chip.machine.set(Register::Pc, linear(ARENA.end)) {
                    panic!("{case}: {error:?}");
                }
                let Err(Refusal::UnexpectedException { .. }) =
                    chip.execute_single_instruction(state.clone())
                else {
                    panic!("{case}: a run from an undefined entry was not refused");
                };
                assert_eq!(run_on(&mut chip, &state), stored, "{case}");
                assert_eq!(
                    to_guest_bytes(&chip, UNTOUCHED..UNTOUCHED + 2),
                    [0, 0],
                    "{case}"
                );
                assert_eq!(
                    (chip.loading, chip.entry_path),
                    (loading, entry_path),
                    "{case}"
                );
            }
        }
    });
}

/// X0 after an 8-byte load at the second of [`to_values`]'s bytes, which hold their index: bytes 1 to 8.
const SECOND_TO_NINTH: u64 = 0x0807_0605_0403_0201;

/// A state after one with more changes than are paired reads none of that one's values.
///
/// The earlier state leaves what the guest holds unknown, so the next one starts the resident pages anew: a load where
/// the earlier state put values reads them only while its own state has them.
#[test]
#[ignore = "needs KVM"]
fn a_state_after_one_with_more_changes_than_are_paired_reads_none_of_its_values() {
    within_deadline(|| {
        let address = DATA + 64 + 1;
        let mut with_values = to_state(LOAD, address, ConditionFlags::empty());
        with_values
            .memory_mutations
            .extend(to_values(MOST_CHANGES_PAIRED + 1));
        let without = to_state(LOAD, address, ConditionFlags::empty());
        for loading in LOADINGS {
            let mut chip = to_machine(loading);
            for (state, wanted) in [(&with_values, SECOND_TO_NINTH), (&without, u64::MIN)] {
                let after = to_after(&mut chip, state.clone());
                assert_eq!(
                    (
                        after.processor.exception,
                        after.processor.general_purpose_registers[0]
                    ),
                    (None, wanted),
                    "{loading:?}"
                );
            }
        }
    });
}

/// After a load panics the next state starts the resident pages anew.
///
/// The load is a checked one whose guest lacks the page of a value. Then a load from DATA, which the earlier state
/// mapped and this one does not, faults at the last level.
#[test]
#[ignore = "needs KVM"]
fn a_state_after_a_load_that_panicked_starts_the_resident_pages_anew() {
    within_deadline(|| {
        let state = to_store(
            DATA + 8,
            vec![MemoryDelta::ValueAssignment {
                start: ELSEWHERE + 8,
                bytes: Cow::Borrowed(&TWO_BYTES),
            }],
        );
        let mut chip = to_machine(MemoryLoading::Checked);
        run_on(&mut chip, &state);
        chip.resident.frames.remove(&ELSEWHERE);
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_on(&mut chip, &state);
        }));
        assert!(panicked.is_err(), "the checked load did not panic");
        let mut unmapped = to_state(LOAD, DATA, ConditionFlags::empty());
        unmapped.memory_mutations.retain(|delta| {
        !matches!(delta, MemoryDelta::PermissionAssignment { addresses, .. } if addresses.start == DATA)
    });
        let fault = Exception::DataAbort {
            status: FaultStatus::TranslationFaultLevel3,
            access: AccessDirection::Read,
            address: DATA,
        };
        assert_eq!(
            run_on(&mut chip, &unmapped),
            (Some(fault), CODE, Vec::new())
        );
    });
}

/// Once a state is done, each of the resolving's buffers keeps room for at most the kept entries.
///
/// This holds even after a state that grew one past twice that.
#[test]
#[ignore = "needs KVM"]
fn a_machine_keeps_room_for_its_kept_entries_only_after_a_state_that_needed_more() {
    within_deadline(|| {
        let rooms = |chip: &KvmSingleStepMachine| {
            let resolved = &chip.resolved;
            [
                resolved.mapped.capacity(),
                resolved.values.capacity(),
                resolved.reaches.capacity(),
                resolved.latest.capacity(),
                resolved.bounds.capacity(),
                resolved.open.capacity(),
            ]
        };
        let mut chip = to_machine(MemoryLoading::Full);
        run_on(&mut chip, &to_store(DATA + 8, to_values(2 * KEPT_ENTRIES)));
        let grown = rooms(&chip);
        assert!(
            grown.iter().any(|room| *room >= 2 * KEPT_ENTRIES),
            "{grown:?}"
        );
        run_on(&mut chip, &to_store(DATA + 8, Vec::new()));
        let kept = rooms(&chip);
        assert!(kept.iter().all(|room| *room <= KEPT_ENTRIES), "{kept:?}");
    });
}

/// [CPP RCTX, X0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CPP--Cache-prefetch-prediction-restriction-by-context--an-alias-of-SYS-), SYS #3, C7, C3, #7.
const RESTRICT_PREFETCH_PREDICTION: u32 = 0xD50B_73E0;
/// [MOV X0, #5](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MOV--wide-immediate---Move-wide-immediate-value--an-alias-of-MOVZ-).
const MOVE_FIVE: u32 = 0xD280_00A0;
/// [BL](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BL--Branch-with-link-) to itself.
const BRANCH_TO_ITSELF_WITH_LINK: u32 = 0x9400_0000;
/// [BR X2](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BR--Branch-to-register-).
const BRANCH_TO_X2: u32 = 0xD61F_0040;
/// [NOP](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/NOP--No-operation-).
const NO_OPERATION: u32 = 0xD503_201F;
/// [B](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch-) 8 bytes on.
const BRANCH_TWO_ON: u32 = 0x1400_0002;
/// [LDR X0, .+4](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--literal---Load-register--literal--): the eight bytes after it.
const LOAD_NEXT_WORDS: u32 = 0x5800_0020;

/// The state about to run the words from `start` on, in pages EL0 may read and fetch from.
///
/// X1 holds [`DATA`], a page EL0 may write.
fn to_program(
    start: u64,
    words: &[u32],
    pages: std::ops::Range<u64>,
) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(BREAKPOINT, DATA, ConditionFlags::empty());
    state.processor.program_counter = start;
    state.memory_mutations[0] = to_permission(
        pages,
        PagePermission::Mapped {
            data_access: DataAccess::ReadOnly,
            instruction_fetch: InstructionFetch::Allowed,
        },
    );
    state.memory_mutations[1] = MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Owned(words.iter().flat_map(|word| word.to_le_bytes()).collect()),
    };
    state
}

/// The entry paths a machine can take.
const ENTRY_PATHS: [EntryPath; 2] = [EntryPath::Plain, EntryPath::Incremental];

/// Each program's first instruction runs alone: a step never lets the one after it run.
///
/// So X0 and X30 stay 0 unless the first instruction sets them. CPP RCTX at EL0 either traps, as the Arm manual has it
/// with SCTLR_EL1.EnRCTX clear, with the syndrome of a system instruction (op0 1, op1 3, CRn 7, CRm 3, op2 7, Rt 0, a
/// write), or runs and leads to the next word, on its own page or the next, as a Neoverse V2 runs it, where a software
/// step over it also lets the next instruction run. NOP leads to the next word, also where the state before led, so no
/// breakpoint stays from one state to the next; B, BL and BR lead to their target, the instruction itself, an address
/// past those a program can use, one in the handler's half or one off a word alike; LDR X0 reads the eight bytes after
/// it as the state gives them; SVC takes its exception after itself and BRK at itself.
#[test]
#[ignore = "needs KVM"]
fn a_step_moves_exactly_one_instruction_whatever_the_instruction() {
    within_deadline(|| {
        let last_word = CODE + PAGE_SIZE - 4;
        let code = CODE..CODE + PAGE_SIZE;
        let two_pages = CODE..CODE + 2 * PAGE_SIZE;
        let next_words = u64::from(MOVE_FIVE) | u64::from(BREAKPOINT) << 32;
        let cases = [
            (
                "cpp",
                CODE,
                vec![RESTRICT_PREFETCH_PREDICTION, MOVE_FIVE, BREAKPOINT],
                code.clone(),
                CODE + 4,
                None,
                0,
            ),
            (
                "cpp then bl",
                CODE,
                vec![
                    RESTRICT_PREFETCH_PREDICTION,
                    BRANCH_TO_ITSELF_WITH_LINK,
                    BREAKPOINT,
                ],
                code.clone(),
                CODE + 4,
                None,
                0,
            ),
            (
                "cpp twice",
                CODE,
                vec![
                    RESTRICT_PREFETCH_PREDICTION,
                    RESTRICT_PREFETCH_PREDICTION,
                    MOVE_FIVE,
                ],
                code.clone(),
                CODE + 4,
                None,
                0,
            ),
            (
                "cpp at a page's end",
                last_word,
                vec![RESTRICT_PREFETCH_PREDICTION, MOVE_FIVE, BREAKPOINT],
                two_pages.clone(),
                CODE + PAGE_SIZE,
                None,
                0,
            ),
            (
                "nop",
                CODE,
                vec![NO_OPERATION, MOVE_FIVE, BREAKPOINT],
                code.clone(),
                CODE + 4,
                None,
                0,
            ),
            (
                "nop where the last one led",
                CODE + 4,
                vec![NO_OPERATION, MOVE_FIVE, BREAKPOINT],
                code.clone(),
                CODE + 8,
                None,
                0,
            ),
            (
                "b",
                CODE,
                vec![BRANCH_TWO_ON, BREAKPOINT, MOVE_FIVE, BREAKPOINT],
                code.clone(),
                CODE + 8,
                None,
                0,
            ),
            (
                "ldr literal",
                CODE,
                vec![LOAD_NEXT_WORDS, MOVE_FIVE, BREAKPOINT],
                code.clone(),
                CODE + 4,
                None,
                next_words,
            ),
            (
                "svc",
                CODE,
                vec![SUPERVISOR_CALL, MOVE_FIVE, BREAKPOINT],
                code.clone(),
                CODE + 4,
                Some(Exception::SupervisorCall { immediate: 0 }),
                0,
            ),
            (
                "brk",
                CODE,
                vec![BREAKPOINT, MOVE_FIVE, BREAKPOINT],
                code,
                CODE,
                Some(Exception::Breakpoint { comment: 0 }),
                0,
            ),
        ];
        // Branches whose target is the instruction itself, past the addresses a program can use, in the handler's half,
        // and
        // off a word: each leads there, whatever the CPU does when it fetches from it.
        let handler_half = 0xFFFF_0000_0000_0000;
        let past_addressable = Arm64::<User>::ADDRESSABLE.end;
        let jumps = [
            ("bl itself", BRANCH_TO_ITSELF_WITH_LINK, 0, CODE),
            (
                "br past the addressable ones",
                BRANCH_TO_X2,
                past_addressable,
                past_addressable,
            ),
            (
                "br to the handler's half",
                BRANCH_TO_X2,
                handler_half,
                handler_half,
            ),
            ("br off a word", BRANCH_TO_X2, CODE + 2, CODE + 2),
        ];
        let prefetch_trapped = Exception::SystemAccessTrapped(
            wcontainers_processor_architecture_arm64::SystemAccess {
                op0: 1,
                op1: 3,
                crn: 7,
                crm: 3,
                op2: 7,
                rt: 0,
                direction: AccessDirection::Write,
            },
        );
        for loading in LOADINGS {
            for entry_path in ENTRY_PATHS {
                let mut chip = to_machine(loading);
                chip.entry_path = entry_path;
                for (name, start, words, pages, next, exception, x0) in &cases {
                    let after =
                        to_after(&mut chip, to_program(*start, words, pages.clone())).processor;
                    let observed = (
                        after.exception,
                        after.program_counter,
                        after.general_purpose_registers[0],
                        after.general_purpose_registers[30],
                    );
                    let trapped = *words.first().unwrap_or(&0) == RESTRICT_PREFETCH_PREDICTION
                        && observed.0 == Some(prefetch_trapped);
                    let expected = if trapped {
                        (Some(prefetch_trapped), *start, 0, 0)
                    } else {
                        (*exception, *next, *x0, 0)
                    };
                    println!("{loading:?} {entry_path:?} {name}: {observed:x?}");
                    assert_eq!(observed, expected, "{loading:?} {entry_path:?} {name}");
                }
                for (name, word, target, next) in &jumps {
                    let mut state = to_program(
                        CODE,
                        &[*word, MOVE_FIVE, BREAKPOINT],
                        CODE..CODE + PAGE_SIZE,
                    );
                    state.processor.general_purpose_registers[2] = *target;
                    let after = to_after(&mut chip, state).processor;
                    let observed = (
                        after.exception,
                        after.program_counter,
                        after.general_purpose_registers[0],
                    );
                    println!("{loading:?} {entry_path:?} {name}: {observed:x?}");
                    assert_eq!(
                        observed,
                        (None, *next, 0),
                        "{loading:?} {entry_path:?} {name}"
                    );
                }
            }
        }
    });
}

/// [STR WZR, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const STORE_ZERO_WORD: u32 = 0xB900_005F;
/// [STP XZR, XZR, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STP--Store-pair-of-registers-).
const STORE_ZERO_PAIR: u32 = 0xA900_7C5F;
/// [LDADD W3, W4, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDADD--LDADDA--LDADDAL--LDADDL--Atomic-add-on-word-or-doubleword-in-memory-).
const ATOMIC_ADD_WORD: u32 = 0xB823_0044;
/// [LDR Q0, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/LDR--immediate--SIMD-FP---Load-SIMD-FP-register--immediate-offset--).
const LOAD_VECTOR: u32 = 0x3DC0_0040;
/// [LDR P0, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/LDR--predicate---Load-predicate-register-).
const LOAD_PREDICATE: u32 = 0x8580_0040;

/// The four words after the instruction in the states that read or write their own page.
const OWN_PAGE_WORDS: [u32; 4] = [0x1111_1111, 0, 0x2222_2222, 0];

/// An instruction on a page EL0 may write and fetch from reads the state's bytes there and reports what it changed.
///
/// Each value is the one the Arm manual gives. X2 holds the address after the instruction, where the words are
/// 0x1111_1111, 0, 0x2222_2222 and 0, and X3 holds 1. STR WZR changes the first word to 0; STP XZR, XZR the first and
/// third, each its own run; LDADD W3, W4 loads 0x1111_1111 into W4 and stores 0x1111_1112, a change of its lowest byte
/// only; LDR Q0 loads the sixteen bytes, and LDR P0, at the shortest vector length where the chip has SVE, the first
/// two. Each leads to the next word.
#[test]
#[ignore = "needs KVM"]
fn an_instruction_that_reads_or_writes_its_own_page_reports_what_the_state_gives_there() {
    within_deadline(|| {
        let after_instruction = CODE + 4;
        let third_word = CODE + 12;
        let first_word = u64::from(OWN_PAGE_WORDS[0]);
        let first_four = u128::from(OWN_PAGE_WORDS[0]) | u128::from(OWN_PAGE_WORDS[2]) << 64;
        let first_two = OWN_PAGE_WORDS[0] as u16;
        let cases = [
            (
                "str wzr",
                STORE_ZERO_WORD,
                vec![(after_instruction, vec![0; 4])],
                0,
                0,
                0,
            ),
            (
                "stp xzr, xzr",
                STORE_ZERO_PAIR,
                vec![(after_instruction, vec![0; 4]), (third_word, vec![0; 4])],
                0,
                0,
                0,
            ),
            (
                "ldadd",
                ATOMIC_ADD_WORD,
                vec![(after_instruction, vec![0x12])],
                first_word,
                0,
                0,
            ),
            ("ldr q0", LOAD_VECTOR, Vec::new(), 0, first_four, 0),
            ("ldr p0", LOAD_PREDICATE, Vec::new(), 0, 0, first_two),
        ];
        for loading in LOADINGS {
            for entry_path in ENTRY_PATHS {
                let mut chip = to_machine(loading);
                chip.entry_path = entry_path;
                for (name, word, changed, x4, v0, p0) in &cases {
                    if *word == LOAD_PREDICATE && !chip.scalable_vectors {
                        continue;
                    }
                    let words: Vec<u32> = [*word].into_iter().chain(OWN_PAGE_WORDS).collect();
                    let mut state = to_program(CODE, &words, CODE..CODE + PAGE_SIZE);
                    state.memory_mutations[0] = to_permission(
                        CODE..CODE + PAGE_SIZE,
                        PagePermission::Mapped {
                            data_access: DataAccess::ReadWrite,
                            instruction_fetch: InstructionFetch::Allowed,
                        },
                    );
                    state.processor.general_purpose_registers[2] = after_instruction;
                    state.processor.general_purpose_registers[3] = 1;
                    let own = state.memory_mutations.len();
                    let after = to_after(&mut chip, state);
                    let mut changes: Vec<(u64, Vec<u8>)> = after.memory_mutations[own..]
                        .iter()
                        .map(|mutation| match mutation {
                            MemoryDelta::ValueAssignment { start, bytes } => {
                                (*start, bytes.to_vec())
                            }
                            MemoryDelta::PermissionAssignment { .. } => {
                                panic!("the chip changed a permission")
                            }
                        })
                        .collect();
                    // Runs that do not meet may be reported in any order.
                    changes.sort();
                    let after = after.processor;
                    let observed = (
                        after.exception,
                        after.program_counter,
                        changes,
                        after.general_purpose_registers[4],
                        after.vector_registers[0],
                        after.predicate_registers[0],
                    );
                    println!("{loading:?} {entry_path:?} {name}: {observed:x?}");
                    assert_eq!(
                        observed,
                        (None, after_instruction, changed.clone(), *x4, *v0, *p0),
                        "{loading:?} {entry_path:?} {name}"
                    );
                }
            }
        }
    });
}

/// The value X5 holds in the states that leave their own page as it is: the first of [`OWN_PAGE_WORDS`].
const SAME_WORD: u64 = 0x1111_1111;
/// What X10 holds: the first two of [`OWN_PAGE_WORDS`] but for the lowest byte of the second, 0x33.
const ONE_BYTE_DIFFERENT: u64 = 0x33_1111_1111;
/// What X8 and X9 hold: the pair compare-and-swap stores where it succeeds.
const PAIR_STORED: [u64; 2] = [0x5555_5555, 0x6666_6666];
/// The status store-exclusive gives where it stores nothing.
const EXCLUSIVE_FAILED: u64 = 1;

/// [STR W5, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const STORE_SAME_WORD: u32 = 0xB900_0045;
/// [STRB W5, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STRB--immediate---Store-register-byte--immediate--).
const STORE_SAME_BYTE: u32 = 0x3900_0045;
/// [STP W5, W7, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STP--Store-pair-of-registers-).
const STORE_SAME_PAIR: u32 = 0x2900_1C45;
/// [STR Q0, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/STR--immediate--SIMD-FP---Store-SIMD-FP-register--immediate-offset--).
const STORE_SAME_VECTOR: u32 = 0x3D80_0040;
/// [STLR W5, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STLR--Store-release-register-).
const STORE_RELEASE_SAME_WORD: u32 = 0x889F_FC45;
/// [STR X10, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--).
const STORE_ONE_BYTE_DIFFERENT: u32 = 0xF900_004A;
/// [CAS W6, W5, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CAS--CASA--CASAL--CASL--Compare-and-swap-word-or-doubleword-in-memory-).
const COMPARE_AND_SWAP: u32 = 0x88A6_7C45;
/// [CASP W6, W7, W8, W9, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CASP--CASPA--CASPAL--CASPL--Compare-and-swap-pair-of-words-or-doublewords-in-memory-).
const COMPARE_AND_SWAP_PAIR: u32 = 0x0826_7C48;
/// [SWP W5, W7, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SWP--SWPA--SWPAL--SWPL--Swap-word-or-doubleword-in-memory-).
const SWAP_SAME: u32 = 0xB825_8047;
/// [LDSET W5, W7, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDSET--LDSETA--LDSETAL--LDSETL--Atomic-bit-set-on-word-or-doubleword-in-memory-).
const ATOMIC_SET_SAME: u32 = 0xB825_3047;
/// [LDUMAX W5, W7, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDUMAX--LDUMAXA--LDUMAXAL--LDUMAXL--Atomic-unsigned-maximum-on-word-or-doubleword-in-memory-).
const ATOMIC_UNSIGNED_MAXIMUM_SAME: u32 = 0xB825_6047;
/// [LDSMAX W5, W7, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDSMAX--LDSMAXA--LDSMAXAL--LDSMAXL--Atomic-signed-maximum-on-word-or-doubleword-in-memory-).
const ATOMIC_SIGNED_MAXIMUM_SAME: u32 = 0xB825_4047;
/// [STXR W11, W5, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STXR--Store-exclusive-register-).
const STORE_EXCLUSIVE: u32 = 0x880B_7C45;
/// [STLXR W11, W5, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STLXR--Store-release-exclusive-register-).
const STORE_RELEASE_EXCLUSIVE: u32 = 0x880B_FC45;
/// [STXP W11, W5, W7, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STXP--Store-exclusive-pair-of-registers-).
const STORE_EXCLUSIVE_PAIR: u32 = 0x882B_1C45;
/// [STR Z0, \[X2\]](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/STR--vector---Store-vector-register-).
const STORE_SAME_SCALABLE_VECTOR: u32 = 0xE580_4040;
/// [ST1W](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/ST1W--scalar-plus-immediate---Contiguous-store-words-from-vector--immediate-index--) of Z0's words under P0 to \[X2\].
const STORE_SAME_WORDS_UNDER_PREDICATE: u32 = 0xE540_E040;
/// P0 with each word's element on at the shortest vector length: the lowest of each four bits, one a byte.
const EVERY_WORD: u16 = 0x1111;

/// Writes of the bytes the own page already holds report no change, though each changes a page of zeros.
///
/// Each value is the one the Arm manual gives. X2 holds the address after the instruction, where the words are
/// 0x1111_1111, 0, 0x2222_2222 and 0; X5 holds 0x1111_1111, X6 and X7 0, X8 and X9 0x5555_5555 and 0x6666_6666, X10
/// 0x33_1111_1111, and V0 the sixteen bytes. STR, STRB, STP, STLR and STR Q0 store the bytes already there. CAS
/// compares 0 with 0x1111_1111, stores nothing and loads 0x1111_1111 into W6; CASP compares 0, 0 with 0x1111_1111, 0,
/// stores nothing and loads the pair into W6 and W7. SWP stores 0x1111_1111 over itself, and LDSET, LDUMAX and LDSMAX
/// leave 0x1111_1111 as it is; each loads it into W7. STXR, STLXR and STXP with the monitor open store nothing and give
/// W11 1. Where the chip has SVE, at the shortest vector length, STR Z0 and ST1W with P0 on for each word store the
/// sixteen bytes V0 holds. STR X10 changes only the byte after the first word, to 0x33. Each leads to the next word.
#[test]
#[ignore = "needs KVM"]
fn an_instruction_that_leaves_its_own_page_as_the_state_holds_it_reports_no_change_there() {
    within_deadline(|| {
        let after_instruction = CODE + 4;
        let second_word = CODE + 8;
        let own_bytes = u128::from(OWN_PAGE_WORDS[0]) | u128::from(OWN_PAGE_WORDS[2]) << 64;
        let none = Vec::new;
        let cases = [
            ("str same", STORE_SAME_WORD, none(), [0, 0, 0]),
            ("strb same", STORE_SAME_BYTE, none(), [0, 0, 0]),
            ("stp same", STORE_SAME_PAIR, none(), [0, 0, 0]),
            ("str q0 same", STORE_SAME_VECTOR, none(), [0, 0, 0]),
            ("stlr same", STORE_RELEASE_SAME_WORD, none(), [0, 0, 0]),
            ("cas fails", COMPARE_AND_SWAP, none(), [SAME_WORD, 0, 0]),
            (
                "casp fails",
                COMPARE_AND_SWAP_PAIR,
                none(),
                [SAME_WORD, 0, 0],
            ),
            ("swp same", SWAP_SAME, none(), [0, SAME_WORD, 0]),
            ("ldset same", ATOMIC_SET_SAME, none(), [0, SAME_WORD, 0]),
            (
                "ldumax same",
                ATOMIC_UNSIGNED_MAXIMUM_SAME,
                none(),
                [0, SAME_WORD, 0],
            ),
            (
                "ldsmax same",
                ATOMIC_SIGNED_MAXIMUM_SAME,
                none(),
                [0, SAME_WORD, 0],
            ),
            (
                "stxr fails",
                STORE_EXCLUSIVE,
                none(),
                [0, 0, EXCLUSIVE_FAILED],
            ),
            (
                "stlxr fails",
                STORE_RELEASE_EXCLUSIVE,
                none(),
                [0, 0, EXCLUSIVE_FAILED],
            ),
            (
                "stxp fails",
                STORE_EXCLUSIVE_PAIR,
                none(),
                [0, 0, EXCLUSIVE_FAILED],
            ),
            ("str z0 same", STORE_SAME_SCALABLE_VECTOR, none(), [0, 0, 0]),
            (
                "st1w same",
                STORE_SAME_WORDS_UNDER_PREDICATE,
                none(),
                [0, 0, 0],
            ),
            (
                "str one byte different",
                STORE_ONE_BYTE_DIFFERENT,
                vec![(second_word, vec![0x33])],
                [0, 0, 0],
            ),
        ];
        for loading in LOADINGS {
            for entry_path in ENTRY_PATHS {
                let mut chip = to_machine(loading);
                chip.entry_path = entry_path;
                for (name, word, changed, loaded) in &cases {
                    let scalable = [STORE_SAME_SCALABLE_VECTOR, STORE_SAME_WORDS_UNDER_PREDICATE];
                    if scalable.contains(word) && !chip.scalable_vectors {
                        continue;
                    }
                    let words: Vec<u32> = [*word].into_iter().chain(OWN_PAGE_WORDS).collect();
                    let mut state = to_program(CODE, &words, CODE..CODE + PAGE_SIZE);
                    state.memory_mutations[0] = to_permission(
                        CODE..CODE + PAGE_SIZE,
                        PagePermission::Mapped {
                            data_access: DataAccess::ReadWrite,
                            instruction_fetch: InstructionFetch::Allowed,
                        },
                    );
                    let registers = &mut state.processor.general_purpose_registers;
                    registers[2] = after_instruction;
                    registers[5] = SAME_WORD;
                    registers[8] = PAIR_STORED[0];
                    registers[9] = PAIR_STORED[1];
                    registers[10] = ONE_BYTE_DIFFERENT;
                    state.processor.vector_registers[0] = own_bytes;
                    if chip.scalable_vectors {
                        state.processor.predicate_registers[0] = EVERY_WORD;
                    }
                    let own = state.memory_mutations.len();
                    let after = to_after(&mut chip, state);
                    let mut changes: Vec<(u64, Vec<u8>)> = after.memory_mutations[own..]
                        .iter()
                        .map(|mutation| match mutation {
                            MemoryDelta::ValueAssignment { start, bytes } => {
                                (*start, bytes.to_vec())
                            }
                            MemoryDelta::PermissionAssignment { .. } => {
                                panic!("the chip changed a permission")
                            }
                        })
                        .collect();
                    changes.sort();
                    let registers = after.processor.general_purpose_registers;
                    let observed = (
                        after.processor.exception,
                        after.processor.program_counter,
                        changes,
                        [registers[6], registers[7], registers[11]],
                    );
                    println!("{loading:?} {entry_path:?} {name}: {observed:x?}");
                    assert_eq!(
                        observed,
                        (None, after_instruction, changed.clone(), *loaded),
                        "{loading:?} {entry_path:?} {name}"
                    );
                }
            }
        }
    });
}

/// DBGBCR0_EL1 for a breakpoint at EL0 alone on an A64 instruction.
///
/// [DBGBCR0_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/DBGBCR-n--EL1--Debug-Breakpoint-Control-Registers)
/// holds E (bit 0) 1, PMC (bits 2:1) 0b10, BAS (bits 8:5) 0b1111, and every other field 0, BT an unlinked address
/// match among them.
const EL0_INSTRUCTION_BREAKPOINT: u64 = 0b1_1110_0101;
/// BAS of DBGBCR0_EL1, bits 8:5, which reads as all ones where no exception level has AArch32.
const BYTE_ADDRESS_SELECT: u64 = 0b1111 << 5;
/// The value of an exception level's field of ID_AA64PFR0_EL1 where the level runs AArch32 as well as AArch64.
///
/// [ID_AA64PFR0_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ID-AA64PFR0-EL1--AArch64-Processor-Feature-Register-0)
/// holds a 4-bit field for each of EL0 to EL3, in bits 3:0 to 15:12.
const AARCH32_TOO: u64 = 0b0010;
/// Bits of each exception level's field in ID_AA64PFR0_EL1.
const LEVEL_FIELD_BITS: u32 = 4;
/// EL0 to EL3.
const EXCEPTION_LEVELS: u32 = 4;

/// The breakpoint put on is the one the Arm manual gives for EL0 alone on an A64 instruction.
///
/// The one taken off has every field 0.
#[test]
fn the_breakpoint_controls_hold_the_fields_the_arm_manual_gives() {
    assert_eq!(
        (BREAKPOINT_AT_EL0, NO_BREAKPOINT),
        (EL0_INSTRUCTION_BREAKPOINT, u64::MIN)
    );
}

/// Breakpoint 0 is on at EL0 alone where the instruction leads, and off where it leads nowhere.
///
/// After a state whose instruction leads to the next word, it is on at that word; after one whose instruction leads
/// nowhere, its control register holds E and PMC 0, so it matches nothing. NOP leads to the next word; SVC takes its exception after itself. The register reads back as written but for BAS,
/// which reads as all ones where no exception level has AArch32, as on a Neoverse V2.
#[test]
#[ignore = "needs KVM"]
fn breakpoint_0_is_on_at_el0_where_the_instruction_leads_and_off_where_it_leads_nowhere() {
    within_deadline(|| {
        let read = |chip: &KvmSingleStepMachine, register| match chip.machine.get(register) {
            Ok(value) => value,
            Err(error) => panic!("{register:?}: {error:?}"),
        };
        let code = CODE..CODE + PAGE_SIZE;
        for loading in LOADINGS {
            for entry_path in ENTRY_PATHS {
                let mut chip = to_machine(loading);
                chip.entry_path = entry_path;
                let features = read(&chip, Register::ProcessorFeatures);
                let has_aarch32 = (0..EXCEPTION_LEVELS)
                    .any(|level| (features >> (level * LEVEL_FIELD_BITS)) & FIELD == AARCH32_TOO);
                let off = if has_aarch32 {
                    u64::MIN
                } else {
                    BYTE_ADDRESS_SELECT
                };
                to_after(
                    &mut chip,
                    to_program(CODE, &[NO_OPERATION, BREAKPOINT], code.clone()),
                );
                let observed = (
                    read(&chip, Register::BreakpointControl),
                    read(&chip, Register::BreakpointAddress),
                );
                println!("{loading:?} {entry_path:?} nop: {observed:#x?}");
                assert_eq!(
                    observed,
                    (EL0_INSTRUCTION_BREAKPOINT, CODE + 4),
                    "{loading:?} {entry_path:?}"
                );
                to_after(
                    &mut chip,
                    to_program(CODE, &[SUPERVISOR_CALL, BREAKPOINT], code.clone()),
                );
                assert_eq!(
                    read(&chip, Register::BreakpointControl),
                    off,
                    "{loading:?} {entry_path:?} svc, AArch32 {has_aarch32}"
                );
            }
        }
    });
}

/// A run that ends past where the instruction leads is refused, and nothing is written.
///
/// That is a run as given that ends other than where the run that found the next address leads.
///
/// MDSCR_EL1 with SS set and MDE clear keeps software step on and turns breakpoints off, so breakpoint 0 at the next
/// word stops nothing. A chip that lets the next instruction run under a step over CPP RCTX, as a Neoverse V2 does,
/// then runs MOV X0, #5 too and ends at the word after it with no exception, while the run that can fetch nothing after
/// CPP RCTX leads to the next word. Where the chip traps CPP RCTX at EL0, both runs end at it alike and the state runs.
#[test]
#[ignore = "needs KVM"]
fn a_run_that_goes_on_past_where_the_instruction_leads_is_refused() {
    within_deadline(|| {
        let state = to_program(
            CODE,
            &[RESTRICT_PREFETCH_PREDICTION, MOVE_FIVE, BREAKPOINT],
            CODE..CODE + PAGE_SIZE,
        );
        let breakpoints_off = |chip: &mut KvmSingleStepMachine| {
            if let Err(error) = chip
                .machine
                .set(Register::DebugControl, MDSCR_EL1::SS::SET.value)
            {
                panic!("MDSCR_EL1: {error:?}");
            }
        };
        for loading in LOADINGS {
            let (exception, ..) = run_on(&mut to_machine(loading), &state);
            if matches!(exception, Some(Exception::SystemAccessTrapped(_))) {
                println!("{loading:?}: the chip traps CPP RCTX at EL0");
                continue;
            }
            let refusal = to_error(loading, breakpoints_off, &state);
            println!("{loading:?}: {refusal:x?}");
            assert!(
                matches!(
                    refusal,
                    Refusal::NotOneInstruction {
                        next: Some(next),
                        program_counter,
                        exception: None,
                    } if next == CODE + 4 && program_counter == CODE + 8
                ),
                "{loading:?}: {refusal:x?}"
            );
        }
    });
}

/// A processor that ended at the address with the exception, X0 holding 7.
fn to_ended(
    exception: Option<Exception>,
    program_counter: u64,
) -> wcontainers_processor_architecture_arm64::Processor<()> {
    let mut processor = ZERO_PROCESSOR;
    processor.exception = exception;
    processor.program_counter = program_counter;
    processor.general_purpose_registers[0] = 7;
    processor
}

/// The syndrome of a breakpoint at EL0 taken to EL1: EC 0x30, IL set, and the debug status 0x22 of a breakpoint.
const HARDWARE_BREAKPOINT: u64 = 0xC200_0022;

/// The run that can fetch nothing after its instruction says the instruction leads where the CPU went on to.
///
/// That holds whether the step stopped the CPU or a fetch after the instruction did; it leads nowhere where the
/// instruction took an exception at itself, or one taken after it, as SVC is.
#[test]
fn the_next_address_is_where_the_cpu_went_on_to_unless_the_instruction_took_its_own_exception() {
    let start = CODE + 8;
    let undefined = Some(Exception::UndefinedInstruction);
    let cases = [
        (to_ended(None, CODE + 64), Some(CODE + 64)),
        (to_ended(undefined, start + 4), Some(start + 4)),
        (
            to_ended(
                Some(Exception::InstructionAbort {
                    status: FaultStatus::PermissionFaultLevel3,
                    address: CODE + PAGE_SIZE,
                }),
                CODE + PAGE_SIZE,
            ),
            Some(CODE + PAGE_SIZE),
        ),
        (to_ended(undefined, start), None),
        (
            to_ended(Some(Exception::Breakpoint { comment: 0 }), start),
            None,
        ),
        (
            to_ended(Some(Exception::SupervisorCall { immediate: 0 }), start + 4),
            None,
        ),
    ];
    for (found, next) in cases {
        assert_eq!(
            crate::to_next(start, (found.exception, found.program_counter)),
            next,
            "{found:x?}"
        );
    }
}

/// The run as given counts as one instruction only where it ends as the run that found its next address says.
///
/// That is at the next address, with no exception or one the CPU took there before running anything, or with the
/// exception the instruction took in the run that found it; any other end is refused.
#[test]
fn a_run_is_one_instruction_only_where_it_ends_as_the_run_that_found_its_next_address_says() {
    let start = CODE + 8;
    let next = CODE + 12;
    let undefined = Some(Exception::UndefinedInstruction);
    let at_breakpoint = Some(Exception::Undecoded {
        syndrome: HARDWARE_BREAKPOINT,
        fault_address: 0,
    });
    let call = Some(Exception::SupervisorCall { immediate: 0 });
    let stepped = to_ended(None, next);
    let branched_to_itself = to_ended(None, start);
    let one = |found: &wcontainers_processor_architecture_arm64::Processor<()>,
               after: wcontainers_processor_architecture_arm64::Processor<()>| {
        crate::to_one_instruction(start, (found.exception, found.program_counter), after)
            .map(|after| {
                (
                    after.exception,
                    after.program_counter,
                    after.general_purpose_registers[0],
                )
            })
            .map_err(|refusal| format!("{refusal:?}"))
    };
    let refused = |next: Option<u64>, program_counter: u64, exception: Option<Exception>| {
        Err(format!(
            "{:?}",
            Refusal::NotOneInstruction {
                next,
                program_counter,
                exception
            }
        ))
    };
    let cases = [
        (
            stepped.clone(),
            Some(next),
            to_ended(None, next),
            Ok((None, next, 7)),
        ),
        (
            stepped.clone(),
            Some(next),
            to_ended(at_breakpoint, next),
            Ok((None, next, 7)),
        ),
        (
            stepped.clone(),
            Some(next),
            to_ended(undefined, next),
            Ok((None, next, 7)),
        ),
        (
            stepped.clone(),
            Some(next),
            to_ended(None, next + 4),
            refused(Some(next), next + 4, None),
        ),
        (
            stepped.clone(),
            Some(next),
            to_ended(undefined, start),
            refused(Some(next), start, undefined),
        ),
        (
            stepped.clone(),
            Some(next),
            to_ended(call, next),
            refused(Some(next), next, call),
        ),
        (
            branched_to_itself.clone(),
            Some(start),
            to_ended(None, start),
            Ok((None, start, 7)),
        ),
        (
            branched_to_itself.clone(),
            Some(start),
            to_ended(undefined, start),
            refused(Some(start), start, undefined),
        ),
        (
            to_ended(undefined, start),
            None,
            to_ended(undefined, start),
            Ok((undefined, start, 7)),
        ),
        (
            to_ended(call, start + 4),
            None,
            to_ended(call, start + 4),
            Ok((call, start + 4, 7)),
        ),
        (
            to_ended(undefined, start),
            None,
            to_ended(None, start + 4),
            refused(None, start + 4, None),
        ),
        (
            to_ended(undefined, start),
            None,
            to_ended(at_breakpoint, start),
            refused(None, start, at_breakpoint),
        ),
        (
            to_ended(call, start + 4),
            None,
            to_ended(call, start + 8),
            refused(None, start + 8, call),
        ),
    ];
    for (found, next, after, expected) in cases {
        let case = format!("{next:x?} {:x?}", (after.exception, after.program_counter));
        let found_at = (found.exception, found.program_counter);
        assert_eq!(crate::to_next(start, found_at), next, "{case}");
        assert_eq!(one(&found, after), expected, "{case}");
    }
}

/// Only the instruction can be fetched while the next address is found, and each page keeps its data access.
///
/// It holds the state's changes, then makes every page the state lets EL0 fetch from one it may not, but the
/// instruction's own, which holds zeros but for the instruction's four bytes. Where EL0 may not fetch the instruction,
/// no page holds zeros.
#[test]
fn the_run_that_finds_the_next_address_can_fetch_nothing_after_the_instruction() {
    let executable = |data_access| PagePermission::Mapped {
        data_access,
        instruction_fetch: InstructionFetch::Allowed,
    };
    let not_executable = |data_access| PagePermission::Mapped {
        data_access,
        instruction_fetch: InstructionFetch::Forbidden,
    };
    let word = 0xA1B2_C3D4_u32;
    let page_of = |offset: u64| {
        let mut page = vec![0; PAGE_SIZE as usize];
        let bytes = [
            0x11,
            0x22,
            0x33,
            0x44,
            word as u8,
            (word >> 8) as u8,
            (word >> 16) as u8,
            (word >> 24) as u8,
        ];
        for (place, byte) in (offset as usize..).zip(bytes.iter().skip(4)) {
            if let Some(held) = page.get_mut(place) {
                *held = *byte;
            }
        }
        page
    };
    let state = |start: u64| -> Vec<MemoryDelta<'static, Arm64<User>>> {
        vec![
            to_permission(
                CODE - PAGE_SIZE..CODE + 2 * PAGE_SIZE,
                executable(DataAccess::ReadOnly),
            ),
            to_permission(
                DATA + PAGE_SIZE..DATA + 2 * PAGE_SIZE,
                executable(DataAccess::ReadWrite),
            ),
            to_permission(
                4 * PAGE_SIZE..5 * PAGE_SIZE,
                not_executable(DataAccess::ReadWrite),
            ),
            MemoryDelta::ValueAssignment {
                start: start - 4,
                bytes: Cow::Owned(
                    [0x11_u8, 0x22, 0x33, 0x44]
                        .into_iter()
                        .chain(word.to_le_bytes())
                        .collect(),
                ),
            },
        ]
    };
    let cases = [
        (CODE + 8, page_of(8)),
        (CODE + PAGE_SIZE - 4, page_of(PAGE_SIZE - 4)),
        (CODE + PAGE_SIZE - 2, page_of(PAGE_SIZE - 2)),
    ];
    for (start, page) in cases {
        let memory = state(start);
        let mut resolved = Resolved::default();
        if let Err(refusal) = resolve_memory(&memory, &mut resolved) {
            panic!("{refusal:?}");
        }
        let bounded = crate::to_fetch_bounded(start, &memory, &resolved);
        let own = start & !(PAGE_SIZE - 1);
        let mut expected = memory.clone();
        for part in [CODE - PAGE_SIZE..own, own + PAGE_SIZE..CODE + 2 * PAGE_SIZE] {
            if !part.is_empty() {
                expected.push(to_permission(part, not_executable(DataAccess::ReadOnly)));
            }
        }
        expected.push(to_permission(
            DATA + PAGE_SIZE..DATA + 2 * PAGE_SIZE,
            not_executable(DataAccess::ReadWrite),
        ));
        expected.push(MemoryDelta::ValueAssignment {
            start: own,
            bytes: Cow::Owned(page),
        });
        assert!(bounded == expected, "{start:#x}");
    }
    let outside_start = 4 * PAGE_SIZE + 8;
    let outside = state(outside_start);
    let mut resolved = Resolved::default();
    if let Err(refusal) = resolve_memory(&outside, &mut resolved) {
        panic!("{refusal:?}");
    }
    let mut expected = outside.clone();
    expected.push(to_permission(
        CODE - PAGE_SIZE..CODE + 2 * PAGE_SIZE,
        not_executable(DataAccess::ReadOnly),
    ));
    expected.push(to_permission(
        DATA + PAGE_SIZE..DATA + 2 * PAGE_SIZE,
        not_executable(DataAccess::ReadWrite),
    ));
    assert!(crate::to_fetch_bounded(outside_start, &outside, &resolved) == expected);
}

/// Seconds within which each test that runs the machine ends.
///
/// A CPU that never rings the doorbell, as one whose handler cannot run, fails its test then instead of hanging the
/// suite.
const KVM_TEST_DEADLINE_SECONDS: u64 = 60;

/// Runs the test on a thread of its own, and fails where it has not ended within [`KVM_TEST_DEADLINE_SECONDS`].
///
/// A panic of the test is its own.
fn within_deadline(test: impl FnOnce() + Send + 'static) {
    let (sender, receiver) = std::sync::mpsc::channel();
    let started = std::time::Instant::now();
    let runner = std::thread::spawn(move || {
        test();
        sender.send(()).ok();
    });
    if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
        receiver.recv_timeout(std::time::Duration::from_secs(KVM_TEST_DEADLINE_SECONDS))
    {
        panic!("no end within {KVM_TEST_DEADLINE_SECONDS} s");
    }
    println!("ended in {} ms", started.elapsed().as_millis());
    if let Err(panic) = runner.join() {
        std::panic::resume_unwind(panic);
    }
}
