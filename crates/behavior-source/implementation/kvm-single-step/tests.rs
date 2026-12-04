//! Every way a single step can end names its result: the decoder over every syndrome, words outside the ten
//! instructions and addresses outside those a program can use on the live chip, and states the chip cannot run, which
//! it refuses before it writes anything.

use std::borrow::Cow;

use aarch64_cpu::registers::ESR_EL1;
use aarch64_cpu::registers::ESR_EL1::EC::Value as Class;
use wcontainers_abi::PAGE_SIZE;
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    AccessDirection, Arm64, ConditionFlags, DataAccess, Exception, ExclusiveMonitor, FaultStatus,
    INSTRUCTION_SIZE, InstructionFetch, Nzcv, PagePermission, User, ZERO_PROCESSOR,
};

use crate::guest_layout::{HANDLER_HALF, linear};
use crate::syndrome::{to_exception, to_syndrome};
use crate::{
    ARENA, EntryPath, HANDLER, KvmSingleStepMachine, MemoryLoading, Refusal, WINDOW_BYTES,
    is_one_step, to_processor, to_registers,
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
pub(crate) const BREAKPOINT: u32 = 0xD420_0000;

pub(crate) const CODE: u64 = PAGE_SIZE;
pub(crate) const DATA: u64 = 2 * PAGE_SIZE;

/// The state about to run the word at [`CODE`] with X1 at the address, a writable page at [`DATA`] and the flags.
pub(crate) fn to_state(
    word: u32,
    address: u64,
    flags: ConditionFlags,
) -> ExecutionState<'static, Arm64<User>> {
    let mut processor = ZERO_PROCESSOR;
    processor.program_counter = CODE;
    processor.general_purpose_registers[1] = address;
    processor.condition_flags = Nzcv::from(flags);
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
        (to_state(WAIT_FOR_INTERRUPT, DATA, none), None),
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
            after.processor.exception,
            ConditionFlags::from(after.processor.condition_flags)
        );
        assert!(after.processor.exception.is_some());
        assert_eq!(class(after.processor.exception), expected, "{word:x?}");
    }
    let after = to_after(&mut chip, to_state(BREAKPOINT, DATA, every_bit));
    assert_eq!(
        ConditionFlags::from(after.processor.condition_flags),
        ConditionFlags::all()
    );
    assert_eq!(
        after.processor.exception,
        Some(Exception::Breakpoint { comment: 0 })
    );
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

pub(crate) fn to_machine(loading: MemoryLoading) -> KvmSingleStepMachine {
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
    // A permission that starts inside a page, and one that ends inside one; each is refused with its addresses.
    let within_a_page = [DATA + 5..DATA + PAGE_SIZE, DATA..DATA + PAGE_SIZE + 5].map(|addresses| {
        (
            addresses.clone(),
            to_store(DATA, vec![to_permission(addresses, READ_WRITE)]),
        )
    });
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
        for (addresses, state) in &within_a_page {
            let refusal = to_error(loading, |_| {}, state);
            assert!(
                matches!(&refusal, Refusal::PermissionWithinAPage(refused) if refused == addresses),
                "{loading:?}: {refusal:?}"
            );
        }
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
}

/// An empty permission assigns nothing wherever it lies, and an unmapped range of any size costs nothing: each state
/// runs as the same state without it.
#[test]
#[ignore = "needs KVM"]
fn empty_and_unmapped_ranges_change_nothing() {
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
}

/// A large writable range runs, and a store across the end of one compared window is one change.
#[test]
#[ignore = "needs KVM"]
fn a_large_writable_range_reports_each_change_once() {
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
    }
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

/// [CPP RCTX, X1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CPP--Cache-prefetch-prediction-restriction-by-context--an-alias-of-SYS-),
/// after which a Neoverse V2 takes no software step.
const PREFETCH_PREDICTION_RESTRICTION: u32 = 0xD50B_73E1;
/// [ADD X0, X0, #1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--immediate---Add-immediate-value-).
const ADD_ONE: u32 = 0x9100_0400;
/// [NOP](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/NOP--No-operation-).
pub(crate) const NO_OPERATION: u32 = 0xD503_201F;
/// [MRS X0, MDCCSR_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MDCCSR-EL0--Monitor-DCC-Status-Register),
/// which reads zero at EL0 unless MDSCR_EL1.MDE is set.
const READ_DEBUG_STATUS: u32 = 0xD533_0100;

/// A run ends before the next word in every loading mode and entry path, also where the chip skips the step after the
/// instruction: the breakpoint on that word stops it, or fetching it faults where its page cannot be executed.
#[test]
#[ignore = "needs KVM"]
fn a_run_ends_before_the_next_word_where_the_chip_skips_the_step() {
    let at_page_end = CODE + PAGE_SIZE - INSTRUCTION_SIZE;
    for (loading, entry_path) in LOADINGS.into_iter().flat_map(|loading| {
        [EntryPath::Plain, EntryPath::Incremental].map(|entry| (loading, entry))
    }) {
        let mut chip = to_machine(loading);
        chip.entry_path = entry_path;
        for word in [NO_OPERATION, PREFETCH_PREDICTION_RESTRICTION] {
            let alone = to_state(word, DATA, ConditionFlags::empty());
            let mut followed = to_state(word, DATA, ConditionFlags::empty());
            followed
                .memory_mutations
                .push(MemoryDelta::ValueAssignment {
                    start: CODE + INSTRUCTION_SIZE,
                    bytes: Cow::Owned([ADD_ONE.to_le_bytes(), BREAKPOINT.to_le_bytes()].concat()),
                });
            let mut before_data = to_state(word, DATA, ConditionFlags::empty());
            before_data.processor.program_counter = at_page_end;
            before_data.memory_mutations[1] = MemoryDelta::ValueAssignment {
                start: at_page_end,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            };
            for before in [alone, followed, before_data] {
                let address = before.processor.program_counter;
                let after = to_after(&mut chip, before);
                assert_eq!(
                    (
                        after.processor.exception,
                        after.processor.program_counter,
                        after.processor.general_purpose_registers[0]
                    ),
                    (None, address + INSTRUCTION_SIZE, 0),
                    "{loading:?} {entry_path:?} {word:#x} at {address:#x}"
                );
            }
            // The breakpoint's debug state is gone again for the next state.
            let mut status = to_state(READ_DEBUG_STATUS, DATA, ConditionFlags::empty());
            status.processor.general_purpose_registers[0] = u64::MAX;
            let after = to_after(&mut chip, status);
            assert_eq!(
                (
                    after.processor.exception,
                    after.processor.general_purpose_registers[0]
                ),
                (None, 0),
                "{loading:?} {entry_path:?} after {word:#x}"
            );
        }
    }
}

/// [B](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch-) 8 bytes on.
const BRANCH_ON: u32 = 0x1400_0002;
/// [B.AL](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B-cond--Branch-conditionally-) 8 bytes on.
const BRANCH_ALWAYS_ON: u32 = 0x5400_004E;
/// [CBZ X0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBZ--Compare-and-branch-on-zero-) 8 bytes on.
const BRANCH_IF_ZERO_ON: u32 = 0xB400_0040;
/// [TBZ X0, #0](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/TBZ--Test-bit-and-branch-if-zero-) 8 bytes on.
const BRANCH_IF_BIT_CLEAR_ON: u32 = 0x3600_0040;
/// [BR X1](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BR--Branch-to-register-).
const BRANCH_TO_X1: u32 = 0xD61F_0020;

/// A run is one instruction: a branch of each of Arm's kinds lands where it branches to, while on a machine that does
/// not know the chip skips the step after CPP RCTX, the ADD after it runs too, or the fetch of the word after it faults
/// at its page's end, and either run is refused with where the second instruction left it.
#[test]
#[ignore = "needs KVM"]
fn a_run_past_its_one_instruction_is_refused_and_a_branch_is_not() {
    let at_page_end = CODE + PAGE_SIZE - INSTRUCTION_SIZE;
    for (loading, entry_path) in LOADINGS.into_iter().flat_map(|loading| {
        [EntryPath::Plain, EntryPath::Incremental].map(|entry| (loading, entry))
    }) {
        let mut chip = to_machine(loading);
        chip.entry_path = entry_path;
        let landing = CODE + 2 * INSTRUCTION_SIZE;
        for word in [
            BRANCH_ON,
            BRANCH_ALWAYS_ON,
            BRANCH_IF_ZERO_ON,
            BRANCH_IF_BIT_CLEAR_ON,
            BRANCH_TO_X1,
        ] {
            let after = to_after(&mut chip, to_state(word, landing, ConditionFlags::empty()));
            assert_eq!(
                (after.processor.exception, after.processor.program_counter),
                (None, landing),
                "{loading:?} {entry_path:?} {word:#x}"
            );
        }
        // The machine is made new before the first run past one instruction: the new one knows no word either.
        chip.step_skipping_words = &[];
        chip.renew_machine = true;
        let mut followed = to_state(
            PREFETCH_PREDICTION_RESTRICTION,
            DATA,
            ConditionFlags::empty(),
        );
        followed
            .memory_mutations
            .push(MemoryDelta::ValueAssignment {
                start: CODE + INSTRUCTION_SIZE,
                bytes: Cow::Owned([ADD_ONE.to_le_bytes(), BREAKPOINT.to_le_bytes()].concat()),
            });
        let mut before_data = to_state(
            PREFETCH_PREDICTION_RESTRICTION,
            DATA,
            ConditionFlags::empty(),
        );
        before_data.processor.program_counter = at_page_end;
        before_data.memory_mutations[1] = MemoryDelta::ValueAssignment {
            start: at_page_end,
            bytes: Cow::Owned(PREFETCH_PREDICTION_RESTRICTION.to_le_bytes().to_vec()),
        };
        for (before, second) in [
            (followed, CODE + 2 * INSTRUCTION_SIZE),
            (before_data, at_page_end + INSTRUCTION_SIZE),
        ] {
            match chip.execute_single_instruction(before) {
                Err(Refusal::MoreThanOneInstruction {
                    program_counter, ..
                }) if program_counter == second => {}
                Err(other) => panic!("{loading:?} {entry_path:?}: {other:?}"),
                Ok(after) => panic!(
                    "{loading:?} {entry_path:?}: recorded {:?} at {:#x}",
                    after.processor.exception, after.processor.program_counter
                ),
            }
        }
        // The machine made new loads, enters and steps as the one it replaced, and a run past one instruction leaves
        // the machine as it is.
        assert_eq!(
            (
                chip.loading,
                chip.entry_path,
                chip.step_skipping_words.is_empty(),
                chip.renew_machine
            ),
            (loading, entry_path, true, false)
        );
    }
}

/// A compare and branch of [FEAT_CMPBR](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding/Branches--Exception-Generating-and-System-instructions)
/// (bits 30:25 111010), 8 bytes on.
const COMPARE_AND_BRANCH_ON: u32 = 0x7400_0040;

/// Arm's five branch encodings, each by a word of it: only these may leave the program counter elsewhere than at the
/// next word.
const BRANCH_WORDS: [u32; 6] = [
    BRANCH_ON,
    BRANCH_ALWAYS_ON,
    BRANCH_IF_ZERO_ON,
    BRANCH_IF_BIT_CLEAR_ON,
    COMPARE_AND_BRANCH_ON,
    BRANCH_TO_X1,
];

/// A run is one step where the word is a branch, wherever it lands, and otherwise only where it completes at the next
/// word, raises SVC there, or raises its exception at its own address. Each branch word with one of the bits that make
/// it a branch flipped is no branch: landing 8 bytes on, it needs a second instruction.
#[test]
fn only_a_branch_may_end_past_its_next_word() {
    let at = |program_counter: u64, exception: Option<Exception>| {
        let mut after = ZERO_PROCESSOR;
        after.program_counter = program_counter;
        after.exception = exception;
        after
    };
    let (next, past) = (CODE + INSTRUCTION_SIZE, CODE + 2 * INSTRUCTION_SIZE);
    let fault = Some(Exception::Breakpoint { comment: 0 });
    for word in BRANCH_WORDS {
        assert!(is_one_step(word, CODE, &at(past, None)), "{word:#x}");
        assert!(is_one_step(word, CODE, &at(past, fault)), "{word:#x}");
    }
    // The bits each word's encoding decides, from Arm's index: 30:26 (B), 31:25 (B.cond), 30:26 (CBZ), 30:26 (TBZ),
    // 30:25 (FEAT_CMPBR) and 31:25 (BR).
    let decided = [
        0x7C00_0000_u32,
        0xFE00_0000,
        0x7C00_0000,
        0x7C00_0000,
        0x7E00_0000,
        0xFE00_0000,
    ];
    let is_branch = |word: u32| {
        BRANCH_WORDS
            .iter()
            .zip(decided)
            .any(|(branch, mask)| word & mask == branch & mask)
    };
    let mut flipped = 0;
    for (word, mask) in BRANCH_WORDS.into_iter().zip(decided) {
        for bit in (0..u32::BITS).filter(|bit| mask >> bit & 1 == 1) {
            let other = word ^ (1 << bit);
            if !is_branch(other) {
                flipped += 1;
                assert!(!is_one_step(other, CODE, &at(past, None)), "{other:#x}");
            }
        }
    }
    assert!(flipped > 20, "{flipped}");
    for word in [ADD_ONE, LOAD, SUPERVISOR_CALL, BREAKPOINT] {
        let exception = match word {
            SUPERVISOR_CALL => Some(Exception::SupervisorCall { immediate: 0 }),
            BREAKPOINT => fault,
            _ => None,
        };
        let own = if word == SUPERVISOR_CALL || exception.is_none() {
            next
        } else {
            CODE
        };
        assert!(is_one_step(word, CODE, &at(own, exception)), "{word:#x}");
        assert!(!is_one_step(word, CODE, &at(past, exception)), "{word:#x}");
        assert!(
            !is_one_step(word, CODE, &at(own + INSTRUCTION_SIZE, exception)),
            "{word:#x}"
        );
    }
}

/// LDR X0 reads the eight bytes at X1 in little-endian order, so a value across the end of one page and the start of
/// the next loads whole in every loading, and a second state with other bytes there loads those.
#[test]
#[ignore = "needs KVM"]
fn a_value_across_two_pages_loads_whole_in_every_loading() {
    let address = DATA + PAGE_SIZE - 4;
    let state = |bytes: [u8; 8]| {
        let mut state = to_state(LOAD, address, ConditionFlags::empty());
        state.memory_mutations.extend([
            to_permission(DATA + PAGE_SIZE..DATA + 2 * PAGE_SIZE, READ_WRITE),
            MemoryDelta::ValueAssignment {
                start: address,
                bytes: Cow::Owned(bytes.to_vec()),
            },
        ]);
        state
    };
    for loading in LOADINGS {
        let mut chip = to_machine(loading);
        for (bytes, loaded) in [
            ([1, 2, 3, 4, 5, 6, 7, 8], 0x0807_0605_0403_0201),
            (
                [0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18],
                0x1817_1615_1413_1211,
            ),
        ] {
            let after = to_after(&mut chip, state(bytes));
            assert_eq!(after.processor.exception, None, "{loading:?}");
            assert_eq!(
                after.processor.general_purpose_registers[0], loaded,
                "{loading:?} {bytes:?}"
            );
        }
    }
}

/// [ESR_EL1.EC](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ESR-EL1--Exception-Syndrome-Register--EL1-),
/// bits 31:26, of a breakpoint and of an instruction abort from a lower level, with IL (bit 25) set.
const BREAKPOINT_SYNDROME: u64 = 0x30 << 26 | 1 << 25;
const INSTRUCTION_ABORT_SYNDROME: u64 = 0x20 << 26 | 1 << 25;

/// Where the chip skipped the step after the instruction, the run ends at the next word, by the breakpoint there or by
/// a fault fetching it, and that is no exception of the instruction's; the same exception anywhere else, or without the
/// breakpoint on, is the instruction's own and is kept.
#[test]
fn only_the_breakpoint_or_fetch_fault_at_the_next_word_is_no_exception() {
    let next = CODE + INSTRUCTION_SIZE;
    for syndrome in [BREAKPOINT_SYNDROME, INSTRUCTION_ABORT_SYNDROME] {
        for (program_counter, breakpoint, skipped) in [
            (next, true, true),
            (CODE, true, false),
            (next + INSTRUCTION_SIZE, true, false),
            (next, false, false),
        ] {
            let mut registers = to_registers(&ZERO_PROCESSOR);
            registers.syndrome = syndrome;
            registers.fault_address = next;
            registers.program_counter = program_counter;
            let exception = to_processor(&registers, CODE, breakpoint).exception;
            let expected = if skipped {
                None
            } else {
                to_exception(syndrome, next)
            };
            assert!(skipped || expected.is_some(), "{syndrome:#x}");
            assert_eq!(
                exception, expected,
                "{syndrome:#x} at {program_counter:#x}, breakpoint {breakpoint}"
            );
        }
    }
}
