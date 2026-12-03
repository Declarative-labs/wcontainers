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
    MEMORY_BASE, MEMORY_BYTES, MemoryLoading, RESIDENT, UNMAPPED_TABLES, WINDOW_BYTES,
    to_feature_registers,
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
    assert_eq!(
        chip.memory.read_at(HANDLER - MEMORY_BASE, &mut code),
        code.len()
    );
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
