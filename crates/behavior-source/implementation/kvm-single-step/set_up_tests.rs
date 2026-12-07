//! What the set-up writes: the parts of guest memory apart, the registers that follow the chip's ID registers, and on
//! the live chip the handler, its vectors, stack and entry, and the breakpoint registers, against the bit numbers Arm
//! documents for each register, written out here.

use wcontainers_abi::PAGE_SIZE;
use wcontainers_volatile_bytes::VolatileBytes;

use crate::boot::{BOOT_MAP_BYTES, BootRegisters, to_boot_registers};
use crate::machine::Register;
use crate::tests::to_machine;
use crate::{
    ARENA, ARENA_PAGES, BOOT_MAP, FeatureRegisters, HANDLER, HANDLER_CODE, HANDLER_STACK,
    MEMORY_BASE, MEMORY_BYTES, MemoryLoading, RESIDENT, RESIDENT_ROOM, RESIDENT_SLOT, RESIDENT_TOP,
    Resident, SLOT_PAGES, UNMAPPED_TABLES, WINDOW_BYTES, to_feature_registers,
};

/// [ID_AA64MMFR2_EL1.E0PD](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ID-AA64MMFR2-EL1--AArch64-Memory-Model-Feature-Register-2), bits 63:60.
const E0PD_SHIFT: u32 = 60;
/// [ID_AA64PFR0_EL1.SVE](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ID-AA64PFR0-EL1--AArch64-Processor-Feature-Register-0), bits 35:32.
const SVE_SHIFT: u32 = 32;
/// [ID_AA64PFR1_EL1.SME](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ID-AA64PFR1-EL1--AArch64-Processor-Feature-Register-1), bits 27:24.
const SME_SHIFT: u32 = 24;
/// A feature field of an ID register: four bits.
const FIELD: u64 = 0xF;

/// [TCR_EL1.E0PD1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCR-EL1--Translation-Control-Register--EL1-), bit 56.
const E0PD1: u64 = 1 << 56;
/// [SCTLR_EL1.UCT](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCTLR-EL1--System-Control-Register--EL1-), bit 15.
const UCT: u64 = 1 << 15;
/// [CPACR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CPACR-EL1--Architectural-Feature-Access-Control-Register)
/// ZEN, bits 17:16, and SMEN, bits 25:24, at 0b11: nothing trapped.
const ZEN: u64 = 0b11 << 16;
const SMEN: u64 = 0b11 << 24;

/// [MDSCR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MDSCR-EL1--Monitor-Debug-System-Control-Register):
/// SS, bit 0, and MDE, bit 15.
const SS: u64 = 1;
const MDE: u64 = 1 << 15;
/// [DBGBCR0_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/DBGBCR-n--EL1--Debug-Breakpoint-Control-Registers)
/// of an address breakpoint on an A64 instruction at EL0: E (bit 0) 1, PMC (bits 2:1) 0b10, BAS (bits 8:5) 0b1111.
const BREAKPOINT_CONTROL: u64 = 1 | 0b10 << 1 | 0b1111 << 5;

/// Each field value an ID register may hold for a feature: none, the first version, and the most.
const FIELD_VALUES: [u64; 3] = [0, 1, FIELD];

/// The registers follow the chip's features alone, whatever else the boot registers and the ID registers hold: E0PD1 set
/// where E0PD is not zero, UCT always set, ZEN and SMEN set where SVE and SME are not zero.
#[test]
fn the_feature_registers_follow_the_id_registers() {
    for base in [0, u64::MAX] {
        let boot = BootRegisters {
            mair: 0,
            tcr: base,
            sctlr: base,
            cpacr: base,
            ttbr1: 0,
            pstate: 0,
        };
        for e0pd in FIELD_VALUES {
            for sve in FIELD_VALUES {
                for sme in FIELD_VALUES {
                    let others = |shift: u32| !(FIELD << shift);
                    let features = to_feature_registers(
                        &boot,
                        others(E0PD_SHIFT) | e0pd << E0PD_SHIFT,
                        others(SVE_SHIFT) | sve << SVE_SHIFT,
                        others(SME_SHIFT) | sme << SME_SHIFT,
                    );
                    let when = |field: u64, bits: u64| if field == 0 { 0 } else { bits };
                    assert_eq!(
                        features,
                        FeatureRegisters {
                            tcr: base | when(e0pd, E0PD1),
                            sctlr: base | UCT,
                            cpacr: base | when(sve, ZEN) | when(sme, SMEN),
                            scalable_vectors: sve != 0,
                        },
                        "base {base:#x} E0PD {e0pd} SVE {sve} SME {sme}"
                    );
                }
            }
        }
    }
}

/// The boot map, the handler, its stack, the unmapped tables, the arena and the resident pages each lie inside guest
/// memory and apart; the arena holds 384 MiB, 98304 pages, and a writable run is compared 16 pages at a time.
#[test]
fn the_parts_of_guest_memory_lie_apart_inside_it() {
    let parts = [
        ("boot map", BOOT_MAP..BOOT_MAP + BOOT_MAP_BYTES),
        ("handler", HANDLER..HANDLER + PAGE_SIZE),
        ("stack", HANDLER_STACK..HANDLER_STACK + PAGE_SIZE),
        (
            "unmapped tables",
            UNMAPPED_TABLES..UNMAPPED_TABLES + 3 * PAGE_SIZE,
        ),
        ("arena", ARENA),
        ("resident", RESIDENT),
    ];
    let memory = MEMORY_BASE..MEMORY_BASE + MEMORY_BYTES;
    for (name, part) in &parts {
        assert!(
            memory.start <= part.start && part.end <= memory.end && part.start < part.end,
            "{name}"
        );
        for (other, other_part) in &parts {
            let apart =
                name == other || part.end <= other_part.start || other_part.end <= part.start;
            assert!(apart, "{name} and {other}");
        }
    }
    assert_eq!((ARENA.end - ARENA.start, ARENA_PAGES), (384 << 20, 98304));
    assert_eq!(WINDOW_BYTES, 16 * 4096);
}

/// Each part starts where the one before it ends, as the layout documents it, written out here: guest memory from 1 GiB
/// for 1 GiB; from its start the boot map's two tables, the handler's page, its stack's page and the three unmapped
/// tables; the arena's 384 MiB from the next page; the resident pages in the last 64 MiB, their slot, then their
/// top-level table, then 16382 pages for frames and lower tables, the first of them the next free one before any load.
#[test]
fn each_part_starts_where_the_one_before_it_ends() {
    assert_eq!((MEMORY_BASE, MEMORY_BYTES), (0x4000_0000, 0x4000_0000));
    assert_eq!((BOOT_MAP, BOOT_MAP_BYTES), (0x4000_0000, 0x2000));
    assert_eq!(
        (HANDLER, HANDLER_STACK, UNMAPPED_TABLES),
        (0x4000_2000, 0x4000_3000, 0x4000_4000)
    );
    assert_eq!((ARENA, SLOT_PAGES), (0x4000_7000..0x5800_7000, 2));
    assert_eq!(RESIDENT, 0x7C00_0000..0x8000_0000);
    assert_eq!(
        (RESIDENT_SLOT, RESIDENT_TOP, RESIDENT_ROOM),
        (0x7C00_0000, 0x7C00_1000, 16382)
    );
    assert_eq!(Resident::empty().next_free_page, 0x7C00_2000);
}

/// Bits of a level 1 block descriptor of the boot map, from Arm's VMSAv8-64 format: valid (bit 0) with bit 1 clear,
/// AttrIndx (bits 4:2), inner shareable (SH, bits 9:8, 0b11), accessed (AF, bit 10), PXN (bit 53) and UXN (bit 54).
const BLOCK: u64 = 1;
const DEVICE_INDEX: u64 = 1 << 2;
const SHAREABLE_ACCESSED: u64 = 0b11 << 8 | 1 << 10;
const BLOCK_PXN: u64 = 1 << 53;
const BLOCK_UXN: u64 = 1 << 54;

/// Reads the 512 entries of the table at the guest-physical address.
fn read_table(chip: &crate::KvmSingleStepMachine, table: u64) -> Vec<u64> {
    let mut bytes = vec![0; PAGE_SIZE as usize];
    chip.memory.read_at(table - MEMORY_BASE, &mut bytes);
    bytes
        .chunks(8)
        .map(|entry| u64::from_le_bytes(entry.try_into().unwrap_or_default()))
        .collect()
}

/// The set-up's tables fill their pages exactly, written out here from Arm's descriptor format. The boot map's top-level
/// table at 0x4000_0000 has one entry, the first, a table at 0x4000_1000; that table maps two 1 GiB blocks, devices
/// below guest memory and guest memory itself, and nothing from 2 GiB on. The unmapped tables of levels 1, 2 and 3 at
/// 0x4000_4000, 0x4000_5000 and 0x4000_6000 lead each entry to the next and end at an invalid entry, whatever their
/// pages held before. The pages either side, the handler's stack and the arena's first, hold nothing before a run.
#[test]
#[ignore = "needs KVM"]
fn the_set_up_fills_the_boot_map_and_the_unmapped_tables_and_nothing_past_them() {
    let mut chip = to_machine(MemoryLoading::Full);
    chip.write_bytes(0x4000_4000, &[0xA5; 3 * PAGE_SIZE as usize]);
    if let Err(error) = chip.set_up() {
        panic!("{error:?}");
    }
    let only = |entries: &[(usize, u64)]| {
        let mut table = vec![0; 512];
        for &(index, entry) in entries {
            table[index] = entry;
        }
        table
    };
    assert_eq!(read_table(&chip, 0x4000_0000), only(&[(0, 0x4000_1003)]));
    assert_eq!(
        read_table(&chip, 0x4000_1000),
        only(&[
            (
                0,
                BLOCK | DEVICE_INDEX | SHAREABLE_ACCESSED | BLOCK_PXN | BLOCK_UXN
            ),
            (1, 0x4000_0000 | BLOCK | SHAREABLE_ACCESSED | BLOCK_UXN),
        ])
    );
    assert_eq!(read_table(&chip, 0x4000_4000), vec![0x4000_5003; 512]);
    assert_eq!(read_table(&chip, 0x4000_5000), vec![0x4000_6003; 512]);
    for empty in [0x4000_3000, 0x4000_6000, 0x4000_7000] {
        assert_eq!(read_table(&chip, empty), vec![0; 512], "{empty:#x}");
    }
}

/// Bytes that run past the end of guest memory are refused before any is touched, as `read_at` and `write_at` require
/// of their caller: the last byte reads and writes, one past it does not.
#[test]
#[ignore = "needs KVM"]
fn bytes_past_the_end_of_guest_memory_are_refused() {
    let mut chip = to_machine(MemoryLoading::Full);
    let last = MEMORY_BASE + MEMORY_BYTES - 1;
    chip.write_bytes(last, &[0x5A]);
    let mut byte = [0; 1];
    chip.read_bytes(last, &mut byte);
    assert_eq!(byte, [0x5A]);
    // The refusal is the machine's own, naming the bytes, and not the base type's check of its caller in a debug build.
    let refusal = |past: std::thread::Result<()>| match past {
        Err(message) => message
            .downcast::<String>()
            .map(|text| *text)
            .unwrap_or_default(),
        Ok(()) => String::new(),
    };
    let expected = format!("{last:#x} and 0x2 bytes on lie past guest memory");
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        chip.read_bytes(last, &mut [0; 2])
    }));
    assert_eq!(refusal(read), expected, "a read one byte past the end");
    let write = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        chip.write_bytes(last, &[1, 2])
    }));
    assert_eq!(refusal(write), expected, "a write one byte past the end");
    chip.read_bytes(last, &mut byte);
    assert_eq!(byte, [0x5A], "the refused write wrote nothing");
}

/// The handler's code lies at its page with the vectors there, its stack's top is the end of the stack page, it is
/// entered after the 16 vectors of 128 bytes at EL1h with D, A, I and F masked (PSTATE 0x3C5), each address through the
/// linear map at the start of the handler's half (0xFFFF_0000_0000_0000); the step is on, and the feature registers
/// and SVE's shortest vector length are as the chip's ID registers give them.
#[test]
#[ignore = "needs KVM"]
fn the_set_up_writes_the_handler_and_the_registers_its_entry_needs() {
    let chip = to_machine(MemoryLoading::Full);
    let get = |register| match chip.machine.get(register) {
        Ok(value) => value,
        Err(error) => panic!("{register:?}: {error:?}"),
    };
    let linear = |address: u64| 0xFFFF_0000_0000_0000 + address;
    let mut code = vec![0; HANDLER_CODE.len()];
    chip.memory.read_at(HANDLER - MEMORY_BASE, &mut code);
    assert!(code == HANDLER_CODE, "the handler's code");
    assert_eq!(
        (chip.entry, chip.entry_pstate),
        (linear(HANDLER + 16 * 128), 0x3C5)
    );
    assert_eq!(get(Register::Vectors), linear(HANDLER));
    assert_eq!(get(Register::StackEl1), linear(HANDLER_STACK + PAGE_SIZE));
    assert_eq!(get(Register::DebugControl), SS);
    assert_eq!(get(Register::Ttbr1), BOOT_MAP);
    let boot = to_boot_registers(BOOT_MAP, get(Register::MemoryModelFeatures));
    assert_eq!(get(Register::Mair), boot.mair);
    let features = (
        get(Register::MemoryModelFeatures2),
        get(Register::ProcessorFeatures),
        get(Register::ProcessorFeatures1),
    );
    let expected = to_feature_registers(&boot, features.0, features.1, features.2);
    assert_eq!(
        (
            get(Register::Tcr),
            get(Register::Sctlr),
            get(Register::Cpacr)
        ),
        (expected.tcr, expected.sctlr, expected.cpacr)
    );
    let has_sve = features.1 >> SVE_SHIFT & FIELD != 0;
    assert_eq!(chip.scalable_vectors, has_sve);
    if has_sve {
        // ZCR_EL1.LEN, bits 3:0, 0: the shortest vector length.
        assert_eq!(get(Register::SveControl) & FIELD, 0);
    }
}

/// A breakpoint on the next word sets DBGBVR0_EL1 to its address, DBGBCR0_EL1 to an address match on an A64 instruction
/// at EL0, and MDSCR_EL1.MDE beside SS; taking it away leaves SS alone and the breakpoint off.
#[test]
#[ignore = "needs KVM"]
fn the_breakpoint_on_the_next_word_holds_arm_encoding_and_goes_away() {
    let mut chip = to_machine(MemoryLoading::Full);
    let get = |chip: &crate::KvmSingleStepMachine, register| match chip.machine.get(register) {
        Ok(value) => value,
        Err(error) => panic!("{register:?}: {error:?}"),
    };
    let address = 0x0000_1234_5678_9ABC;
    for _ in 0..2 {
        if let Err(refusal) = chip.place_breakpoint(Some(address)) {
            panic!("{refusal:?}");
        }
        assert_eq!(
            (
                get(&chip, Register::BreakpointValue),
                get(&chip, Register::BreakpointControl),
                get(&chip, Register::DebugControl),
                chip.next_word_breakpoint,
            ),
            (address, BREAKPOINT_CONTROL, SS | MDE, Some(address))
        );
        if let Err(refusal) = chip.place_breakpoint(None) {
            panic!("{refusal:?}");
        }
        assert_eq!(
            (
                get(&chip, Register::BreakpointControl),
                get(&chip, Register::DebugControl),
                chip.next_word_breakpoint,
            ),
            (0, SS, None)
        );
    }
}

/// What a child process of this test reports: the loading and entry a new machine takes, or the message it stops with.
const REPORT_SWITCH: &str = "SINGLE_STEP_EXPECTED_REPORT";

/// The switches choose the loading and the entry as their documentation says: `full` (the default), `incremental` or
/// `checked`, and `plain` (the default) or `incremental`; any other value stops the program, naming the switch. Each
/// case runs this test again in a child process with only its switches set.
#[test]
#[ignore = "needs KVM"]
fn the_switches_choose_the_loading_and_the_entry() {
    if let Ok(expected) = std::env::var(REPORT_SWITCH) {
        let made = std::panic::catch_unwind(crate::KvmSingleStepMachine::new);
        let report = match made {
            Ok(Ok(chip)) => format!("{:?} {:?}", chip.loading, chip.entry_path),
            Ok(Err(error)) => format!("no machine: {error:?}"),
            Err(panic) => panic.downcast_ref::<String>().cloned().unwrap_or_default(),
        };
        assert_eq!(report, expected);
        return;
    }
    let cases: [(&[(&str, &str)], &str); 9] = [
        (&[], "Full Plain"),
        (&[("SINGLE_STEP_LOADING", "full")], "Full Plain"),
        (
            &[("SINGLE_STEP_LOADING", "incremental")],
            "Incremental Plain",
        ),
        (&[("SINGLE_STEP_LOADING", "checked")], "Checked Plain"),
        (&[("SINGLE_STEP_ENTRY", "plain")], "Full Plain"),
        (&[("SINGLE_STEP_ENTRY", "incremental")], "Full Incremental"),
        (
            &[
                ("SINGLE_STEP_LOADING", "checked"),
                ("SINGLE_STEP_ENTRY", "incremental"),
            ],
            "Checked Incremental",
        ),
        (
            &[("SINGLE_STEP_LOADING", "other")],
            "SINGLE_STEP_LOADING must be full, incremental or checked, not other",
        ),
        (
            &[("SINGLE_STEP_ENTRY", "other")],
            "SINGLE_STEP_ENTRY must be plain or incremental, not other",
        ),
    ];
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => panic!("this test's program: {error}"),
    };
    for (switches, expected) in cases {
        let mut child = std::process::Command::new(&program);
        child
            .args([
                "--exact",
                "set_up_tests::the_switches_choose_the_loading_and_the_entry",
                "--include-ignored",
                "--test-threads",
                "1",
            ])
            .env_remove("SINGLE_STEP_LOADING")
            .env_remove("SINGLE_STEP_ENTRY")
            .env(REPORT_SWITCH, expected)
            .envs(switches.iter().copied());
        let output = match child.output() {
            Ok(output) => output,
            Err(error) => panic!("{switches:?}: {error}"),
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        // The child ran this one test, and it passed.
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed"),
            "{switches:?}: {stdout}"
        );
    }
}
