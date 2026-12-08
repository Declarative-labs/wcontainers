//! MRS through the step relation, against the register index written out here, sharing no code with the decode it
//! tests: https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers

use alloc::vec::Vec;
use core::convert::Infallible;

use wcontainers_processor_architecture::MemoryDelta;

use super::{
    NEOVERSE_V2_SYSTEM_REGISTERS, OTHER_SYSTEM_REGISTERS, PRESENTED_SYSTEM_REGISTERS,
    SystemRegisterChoices, simulate_system_register_move,
};
use crate::exception::{AccessDirection, SystemAccess};
use crate::{Arm64, Exception, Instruction, Nzcv, Processor, User, ZERO_PROCESSOR};

/// What an MRS of a listed register reads at EL0 as Linux configures EL1.
#[derive(Clone, Copy, Debug)]
enum E {
    Nzcv,
    Fpcr,
    Fpsr,
    Tpidr,
    Ssbs,
    Dit,
    Tco,
    CacheType,
    ZeroBlockSize,
    ReadOnlyThreadId,
    /// Reads zero, and a write changes nothing: the debug communication channel with no debugger.
    Zero,
    /// Reads zero; a write is undefined.
    ReadOnlyZero,
    /// EL1 traps it.
    Trapped,
    /// EL1 traps a read; a write is undefined.
    ReadTrapped,
    Undefined,
}

/// Each register EL0 reaches or EL1 traps there, by name and (op0, op1, CRn, CRm, op2).
const REFERENCE: [(&str, (u32, u32, u32, u32, u32), E); 48] = [
    ("NZCV", (3, 3, 4, 2, 0), E::Nzcv),
    ("DAIF", (3, 3, 4, 2, 1), E::Trapped),
    ("DIT", (3, 3, 4, 2, 5), E::Dit),
    ("SSBS", (3, 3, 4, 2, 6), E::Ssbs),
    ("TCO", (3, 3, 4, 2, 7), E::Tco),
    ("FPCR", (3, 3, 4, 4, 0), E::Fpcr),
    ("FPSR", (3, 3, 4, 4, 1), E::Fpsr),
    ("TPIDR_EL0", (3, 3, 13, 0, 2), E::Tpidr),
    ("TPIDRRO_EL0", (3, 3, 13, 0, 3), E::ReadOnlyThreadId),
    ("SCXTNUM_EL0", (3, 3, 13, 0, 7), E::Trapped),
    ("CTR_EL0", (3, 3, 0, 0, 1), E::CacheType),
    ("DCZID_EL0", (3, 3, 0, 0, 7), E::ZeroBlockSize),
    ("MDCCSR_EL0", (2, 3, 0, 1, 0), E::ReadOnlyZero),
    ("DBGDTR_EL0", (2, 3, 0, 4, 0), E::Zero),
    ("DBGDTRRX_EL0", (2, 3, 0, 5, 0), E::Zero),
    ("CNTFRQ_EL0", (3, 3, 14, 0, 0), E::ReadTrapped),
    ("CNTPCT_EL0", (3, 3, 14, 0, 1), E::ReadTrapped),
    ("CNTVCT_EL0", (3, 3, 14, 0, 2), E::ReadTrapped),
    ("CNTP_TVAL_EL0", (3, 3, 14, 2, 0), E::Trapped),
    ("CNTP_CTL_EL0", (3, 3, 14, 2, 1), E::Trapped),
    ("CNTP_CVAL_EL0", (3, 3, 14, 2, 2), E::Trapped),
    ("CNTV_TVAL_EL0", (3, 3, 14, 3, 0), E::Trapped),
    ("CNTV_CTL_EL0", (3, 3, 14, 3, 1), E::Trapped),
    ("CNTV_CVAL_EL0", (3, 3, 14, 3, 2), E::Trapped),
    ("AMCR_EL0", (3, 3, 13, 2, 0), E::ReadTrapped),
    ("AMCFGR_EL0", (3, 3, 13, 2, 1), E::ReadTrapped),
    ("AMCGCR_EL0", (3, 3, 13, 2, 2), E::ReadTrapped),
    ("AMCNTENCLR0_EL0", (3, 3, 13, 2, 4), E::ReadTrapped),
    ("AMCNTENSET0_EL0", (3, 3, 13, 2, 5), E::ReadTrapped),
    ("AMCNTENCLR1_EL0", (3, 3, 13, 3, 0), E::ReadTrapped),
    ("AMCNTENSET1_EL0", (3, 3, 13, 3, 1), E::ReadTrapped),
    ("AMEVCNTR00_EL0", (3, 3, 13, 4, 0), E::ReadTrapped),
    ("AMEVCNTR01_EL0", (3, 3, 13, 4, 1), E::ReadTrapped),
    ("AMEVCNTR02_EL0", (3, 3, 13, 4, 2), E::ReadTrapped),
    ("AMEVCNTR03_EL0", (3, 3, 13, 4, 3), E::ReadTrapped),
    ("AMEVTYPER00_EL0", (3, 3, 13, 6, 0), E::ReadTrapped),
    ("AMEVTYPER01_EL0", (3, 3, 13, 6, 1), E::ReadTrapped),
    ("AMEVTYPER02_EL0", (3, 3, 13, 6, 2), E::ReadTrapped),
    ("AMEVTYPER03_EL0", (3, 3, 13, 6, 3), E::ReadTrapped),
    ("AMEVCNTR10_EL0", (3, 3, 13, 12, 0), E::ReadTrapped),
    ("AMEVCNTR11_EL0", (3, 3, 13, 12, 1), E::ReadTrapped),
    ("AMEVCNTR12_EL0", (3, 3, 13, 12, 2), E::ReadTrapped),
    ("AMEVTYPER10_EL0", (3, 3, 13, 14, 0), E::ReadTrapped),
    ("AMEVTYPER11_EL0", (3, 3, 13, 14, 1), E::ReadTrapped),
    ("AMEVTYPER12_EL0", (3, 3, 13, 14, 2), E::ReadTrapped),
    ("MIDR_EL1", (3, 0, 0, 0, 0), E::ReadTrapped),
    ("SCTLR_EL1", (3, 0, 1, 0, 0), E::Undefined),
    ("SVCR", (3, 3, 4, 2, 2), E::Undefined),
];

/// The MRS word that reads the register into Rt: 1101 0101 0011<31:20>, o0<19> (op0 - 2), op1<18:16>, CRn<15:12>,
/// CRm<11:8>, op2<7:5>, Rt<4:0>.
fn mrs(named: (u32, u32, u32, u32, u32), rt: u32) -> u32 {
    0xD530_0000
        | ((named.0 - 2) << 19)
        | (named.1 << 16)
        | (named.2 << 12)
        | (named.3 << 8)
        | (named.4 << 5)
        | rt
}

/// What the read gives: the value written to Rt, the exception, or none where it is not decided (a random number).
fn expected(
    named: (u32, u32, u32, u32, u32),
    rt: u32,
    choices: SystemRegisterChoices,
    start: &Processor<()>,
) -> Option<Result<u64, Exception>> {
    let undefined = Some(Err(Exception::UndefinedInstruction));
    let trapped = Some(Err(Exception::SystemAccessTrapped(SystemAccess {
        op0: named.0 as u8,
        op1: named.1 as u8,
        crn: named.2 as u8,
        crm: named.3 as u8,
        op2: named.4 as u8,
        rt: rt as u8,
        direction: AccessDirection::Read,
    })));
    let control = |has: bool, bit: u32| {
        if has {
            Some(Ok(start.process_state_controls & (1 << bit)))
        } else {
            undefined
        }
    };
    let Some((_, _, expectation)) = REFERENCE.iter().find(|(_, listed, _)| *listed == named) else {
        // RNDR and RNDRRS: FEAT_RNG's random numbers, undefined without it.
        if named == (3, 3, 2, 4, 0) || named == (3, 3, 2, 4, 1) {
            return if choices.random_number_registers {
                None
            } else {
                undefined
            };
        }
        // FEAT_IDST: EL1 traps a read of the ID registers' space, op0 3, op1 0, 1 or 3, CRn 0, CRm 0 to 7.
        if named.0 == 3 && [0, 1, 3].contains(&named.1) && named.2 == 0 && named.3 < 8 {
            return trapped;
        }
        return undefined;
    };
    let flags = start.condition_flags;
    match expectation {
        E::Nzcv => Some(Ok((u64::from(flags.negative) << 31)
            | (u64::from(flags.zero) << 30)
            | (u64::from(flags.carry) << 29)
            | (u64::from(flags.overflow) << 28))),
        E::Fpcr => Some(Ok(start.floating_point_control)),
        E::Fpsr => Some(Ok(start.floating_point_status)),
        E::Tpidr => Some(Ok(start.software_thread_id)),
        E::Ssbs => control(choices.speculative_store_bypass_safe, 12),
        E::Dit => control(choices.data_independent_timing, 24),
        // Where the chip has FEAT_MTE but MRS does not reach PSTATE.TCO, it reads zero.
        E::Tco if choices.memory_tagging && !choices.tag_check_override => Some(Ok(0)),
        E::Tco => control(choices.memory_tagging, 25),
        E::CacheType => Some(Ok(choices.cache_type)),
        E::ZeroBlockSize => Some(Ok(choices.zero_block_size)),
        E::ReadOnlyThreadId => Some(Ok(choices.read_only_thread_id)),
        E::Zero | E::ReadOnlyZero => Some(Ok(0)),
        E::Trapped | E::ReadTrapped => trapped,
        E::Undefined => undefined,
    }
}

/// Every MRS word, into X0, X7 and XZR, on each chip's choices, from a processor whose NZCV, FPCR, FPSR, TPIDR_EL0 and
/// PSTATE controls each hold a value of its own: the relation states the step the reference gives, completing with the
/// value written to Rt (none to XZR) and the next instruction, or raising the exception; none for a random number on a
/// chip that has them.
#[test]
fn every_system_register_read_steps_as_the_register_index_says() {
    let mut start = ZERO_PROCESSOR;
    for (index, register) in start.general_purpose_registers.iter_mut().enumerate() {
        *register = 0x0123_4567_89AB_CDEF_u64.rotate_left(7 * index as u32);
    }
    start.program_counter = 0x0040_0000;
    start.condition_flags = Nzcv {
        negative: true,
        zero: false,
        carry: true,
        overflow: false,
    };
    start.floating_point_control = 0x0000_0000_0340_0000;
    start.floating_point_status = 0x0000_0000_0800_0011;
    start.software_thread_id = 0x7766_5544_3322_1100;
    start.process_state_controls = u64::MAX;
    let memory: &[MemoryDelta<'static, Arm64<User>>] = &[];
    // Encodings by what the reference gives on the first chip: listed, random number, trapped ID register, undefined.
    let (mut listed, mut random, mut identification, mut undefined) = (0, 0, 0, 0);
    let mut not_stated = 0;
    for field in 0..1_u32 << 15 {
        let named = (
            2 + (field >> 14),
            (field >> 11) & 7,
            (field >> 7) & 0xF,
            (field >> 3) & 0xF,
            field & 7,
        );
        if REFERENCE.iter().any(|(_, listed, _)| *listed == named) {
            listed += 1;
        } else if named == (3, 3, 2, 4, 0) || named == (3, 3, 2, 4, 1) {
            random += 1;
        } else if matches!(
            expected(named, 0, OTHER_SYSTEM_REGISTERS, &start),
            Some(Err(Exception::SystemAccessTrapped(_)))
        ) {
            identification += 1;
        } else {
            undefined += 1;
        }
        for choices in [
            NEOVERSE_V2_SYSTEM_REGISTERS,
            OTHER_SYSTEM_REGISTERS,
            PRESENTED_SYSTEM_REGISTERS,
        ] {
            for rt in [0, 7, 31] {
                let word = mrs(named, rt);
                let mut processor = start.clone();
                let stepped = crate::step::step_word(
                    &crate::step::ChipChoices {
                        lacking: &[],
                        decided: &[],
                        system: Some(choices),
                    },
                    &mut processor,
                    memory,
                    word,
                    &[Instruction::<Infallible>::Mrs],
                    &mut Vec::new(),
                );
                let mut after = start.clone();
                match expected(named, rt, choices, &start) {
                    None => {
                        not_stated += 1;
                        assert!(!stepped, "{word:#010x}");
                    }
                    Some(Ok(value)) => {
                        if rt < 31 {
                            after.general_purpose_registers[rt as usize] = value;
                        }
                        after.program_counter += 4;
                        assert!(stepped, "{word:#010x}");
                    }
                    Some(Err(exception)) => {
                        after.exception = Some(exception);
                        assert!(stepped, "{word:#010x}");
                    }
                }
                assert_eq!(processor, after, "{word:#010x} {choices:?}");
            }
        }
    }
    assert_eq!(
        (listed, random, identification, undefined),
        (48, 2, 189, 32768 - 48 - 2 - 189)
    );
    // RNDR and RNDRRS, into three registers, on the one chip of the three that has them.
    assert_eq!(not_stated, 2 * 3);
}

/// Every MSR (register) word, from X3 and from XZR, on each chip's choices: the step the register index gives, from a
/// processor whose PSTATE controls differ from the value written at SSBS<12>, DIT<24> and TCO<25>: NZCV takes the
/// value's bits 31 to 28; FPCR and FPSR the bits the chip holds; TPIDR_EL0 the whole value; a PSTATE control its own
/// bit, where the chip has it (undefined where not), TCO only where MSR reaches it; a write of the debug channel nothing;
/// EL1 traps a trapped register; every other write is undefined.
#[test]
fn every_system_register_write_does_what_the_register_index_says() {
    let mut start = ZERO_PROCESSOR;
    start.general_purpose_registers[3] = 0x8765_4321_A200_1000;
    start.condition_flags = Nzcv {
        negative: false,
        zero: true,
        carry: false,
        overflow: true,
    };
    start.floating_point_control = 0x1;
    start.floating_point_status = 0x2;
    start.software_thread_id = 0x3;
    start.process_state_controls = 0x0000_0000_0100_0000;
    let mut written = 0;
    for field in 0..1_u32 << 15 {
        let named = (
            2 + (field >> 14),
            (field >> 11) & 7,
            (field >> 7) & 0xF,
            (field >> 3) & 0xF,
            field & 7,
        );
        for choices in [
            NEOVERSE_V2_SYSTEM_REGISTERS,
            OTHER_SYSTEM_REGISTERS,
            PRESENTED_SYSTEM_REGISTERS,
        ] {
            for rt in [3, 31] {
                let value = if rt == 31 {
                    0
                } else {
                    start.general_purpose_registers[rt as usize]
                };
                // MSR (register): 1101 0101 0001<31:20> and the register's fields as MRS has them.
                let word = mrs(named, rt) & !(1 << 21);
                let mut after = start.clone();
                let undefined = Err(Exception::UndefinedInstruction);
                let control = |after: &mut Processor<()>, has: bool, bit: u32| {
                    if has {
                        after.process_state_controls =
                            (after.process_state_controls & !(1 << bit)) | (value & (1 << bit));
                        Ok(())
                    } else {
                        undefined
                    }
                };
                let listed = REFERENCE
                    .iter()
                    .find(|(_, listed, _)| *listed == named)
                    .map(|(_, _, expectation)| *expectation);
                let outcome = match listed {
                    Some(E::Nzcv) => {
                        after.condition_flags = Nzcv {
                            negative: value & (1 << 31) != 0,
                            zero: value & (1 << 30) != 0,
                            carry: value & (1 << 29) != 0,
                            overflow: value & (1 << 28) != 0,
                        };
                        Ok(())
                    }
                    Some(E::Fpcr) => {
                        after.floating_point_control = value & choices.floating_point_control_bits;
                        Ok(())
                    }
                    Some(E::Fpsr) => {
                        after.floating_point_status = value & choices.floating_point_status_bits;
                        Ok(())
                    }
                    Some(E::Tpidr) => {
                        after.software_thread_id = value;
                        Ok(())
                    }
                    Some(E::Ssbs) => control(&mut after, choices.speculative_store_bypass_safe, 12),
                    Some(E::Dit) => control(&mut after, choices.data_independent_timing, 24),
                    Some(E::Tco) if choices.memory_tagging && !choices.tag_check_override => Ok(()),
                    Some(E::Tco) => control(&mut after, choices.memory_tagging, 25),
                    Some(E::Zero) => Ok(()),
                    Some(E::Trapped) => Err(Exception::SystemAccessTrapped(SystemAccess {
                        op0: named.0 as u8,
                        op1: named.1 as u8,
                        crn: named.2 as u8,
                        crm: named.3 as u8,
                        op2: named.4 as u8,
                        rt: rt as u8,
                        direction: AccessDirection::Write,
                    })),
                    _ => undefined,
                };
                written += usize::from(outcome.is_ok() && after != start);
                let mut processor = start.clone();
                let result = simulate_system_register_move(
                    &mut processor,
                    word,
                    AccessDirection::Write,
                    choices,
                );
                assert_eq!(
                    (result, processor),
                    (outcome, after),
                    "{word:#010x} {choices:?}"
                );
            }
        }
    }
    // The writes that change the processor: NZCV, FPCR, FPSR and TPIDR_EL0, from X3 and from XZR, on each of the
    // three chips (24); SSBS from X3 and DIT from X3 and from XZR on the Neoverse V2, the one that has them (3); TCO
    // from X3 on the other chip, the one whose MSR reaches it (1).
    assert_eq!(written, 4 * 2 * 3 + 3 + 1);
}
