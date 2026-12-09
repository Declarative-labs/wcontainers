//! MRS through the step relation and MSR (register), on every mix of a chip's choices, against the register index
//! written out here, sharing no code with the decode it tests: https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers

use alloc::vec::Vec;
use core::convert::Infallible;

use wcontainers_processor_architecture::MemoryDelta;

use super::{SystemRegisterChoices, to_undecided_registers};
use crate::encoding::FixedBits;
use crate::exception::{AccessDirection, SystemAccess};
use crate::step::{ChipChoices, step_word};
use crate::{
    Arm64, Exception, Instruction, LoadStoreChoices, Nzcv, Processor, User, ZERO_PROCESSOR,
};

/// A feature without which a register is absent, so that an MRS or MSR of it is undefined: the register index's
/// "This register is present only when FEAT_... is implemented".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Feature {
    /// [FEAT_SSBS](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SSBS--Speculative-Store-Bypass-Safe): SSBS.
    Ssbs,
    /// [FEAT_DIT](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/DIT--Data-Independent-Timing): DIT.
    Dit,
    /// [FEAT_MTE](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCO--Tag-Check-Override): TCO.
    Mte,
    /// [FEAT_RNG](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/RNDR--Random-Number): RNDR and RNDRRS.
    Rng,
    /// [FEAT_AMUv1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/AMCR-EL0--Activity-Monitors-Control-Register): the activity monitors' registers.
    Amu,
    /// [FEAT_CSV2_2](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCXTNUM-EL0--EL0-Read-Write-Software-Context-Number): SCXTNUM_EL0.
    Csv2,
    /// [FEAT_IDST](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-4-architecture-extension#:~:text=FEAT_IDST):
    /// the trap of a read of the ID registers' space, undefined without it.
    Idst,
}

/// Each feature as a table row names it.
const SSBS: Option<Feature> = Some(Feature::Ssbs);
const DIT: Option<Feature> = Some(Feature::Dit);
const MTE: Option<Feature> = Some(Feature::Mte);
const RNG: Option<Feature> = Some(Feature::Rng);
const AMU: Option<Feature> = Some(Feature::Amu);
const CSV2: Option<Feature> = Some(Feature::Csv2);
const IDST: Option<Feature> = Some(Feature::Idst);

/// Whether a chip with these choices has the feature: the field whose documentation names it.
fn has(choices: SystemRegisterChoices, feature: Feature) -> bool {
    match feature {
        Feature::Ssbs => choices.speculative_store_bypass_safe,
        Feature::Dit => choices.data_independent_timing,
        Feature::Mte => choices.memory_tagging,
        Feature::Rng => choices.random_number_registers,
        Feature::Amu => choices.activity_monitors,
        Feature::Csv2 => choices.software_context_number,
        Feature::Idst => choices.identification_trap,
    }
}

/// What an MRS of a listed register reads at EL0 as Linux configures EL1, where the chip has the register.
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
    /// A random number, not decided; a write is undefined.
    RandomNumber,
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

/// Each register EL0 reaches or EL1 traps there, by name and (op0, op1, CRn, CRm, op2), with the feature the register
/// index says it is present only with, among those a chip's choices name.
const REFERENCE: [(&str, (u32, u32, u32, u32, u32), E, Option<Feature>); 50] = [
    ("NZCV", (3, 3, 4, 2, 0), E::Nzcv, None),
    ("DAIF", (3, 3, 4, 2, 1), E::Trapped, None),
    ("DIT", (3, 3, 4, 2, 5), E::Dit, DIT),
    ("SSBS", (3, 3, 4, 2, 6), E::Ssbs, SSBS),
    ("TCO", (3, 3, 4, 2, 7), E::Tco, MTE),
    ("FPCR", (3, 3, 4, 4, 0), E::Fpcr, None),
    ("FPSR", (3, 3, 4, 4, 1), E::Fpsr, None),
    ("TPIDR_EL0", (3, 3, 13, 0, 2), E::Tpidr, None),
    ("TPIDRRO_EL0", (3, 3, 13, 0, 3), E::ReadOnlyThreadId, None),
    ("SCXTNUM_EL0", (3, 3, 13, 0, 7), E::Trapped, CSV2),
    ("CTR_EL0", (3, 3, 0, 0, 1), E::CacheType, None),
    ("DCZID_EL0", (3, 3, 0, 0, 7), E::ZeroBlockSize, None),
    ("RNDR", (3, 3, 2, 4, 0), E::RandomNumber, RNG),
    ("RNDRRS", (3, 3, 2, 4, 1), E::RandomNumber, RNG),
    ("MDCCSR_EL0", (2, 3, 0, 1, 0), E::ReadOnlyZero, None),
    ("DBGDTR_EL0", (2, 3, 0, 4, 0), E::Zero, None),
    ("DBGDTRRX_EL0", (2, 3, 0, 5, 0), E::Zero, None),
    ("CNTFRQ_EL0", (3, 3, 14, 0, 0), E::ReadTrapped, None),
    ("CNTPCT_EL0", (3, 3, 14, 0, 1), E::ReadTrapped, None),
    ("CNTVCT_EL0", (3, 3, 14, 0, 2), E::ReadTrapped, None),
    ("CNTP_TVAL_EL0", (3, 3, 14, 2, 0), E::Trapped, None),
    ("CNTP_CTL_EL0", (3, 3, 14, 2, 1), E::Trapped, None),
    ("CNTP_CVAL_EL0", (3, 3, 14, 2, 2), E::Trapped, None),
    ("CNTV_TVAL_EL0", (3, 3, 14, 3, 0), E::Trapped, None),
    ("CNTV_CTL_EL0", (3, 3, 14, 3, 1), E::Trapped, None),
    ("CNTV_CVAL_EL0", (3, 3, 14, 3, 2), E::Trapped, None),
    ("AMCR_EL0", (3, 3, 13, 2, 0), E::ReadTrapped, AMU),
    ("AMCFGR_EL0", (3, 3, 13, 2, 1), E::ReadTrapped, AMU),
    ("AMCGCR_EL0", (3, 3, 13, 2, 2), E::ReadTrapped, AMU),
    ("AMCNTENCLR0_EL0", (3, 3, 13, 2, 4), E::ReadTrapped, AMU),
    ("AMCNTENSET0_EL0", (3, 3, 13, 2, 5), E::ReadTrapped, AMU),
    ("AMCNTENCLR1_EL0", (3, 3, 13, 3, 0), E::ReadTrapped, AMU),
    ("AMCNTENSET1_EL0", (3, 3, 13, 3, 1), E::ReadTrapped, AMU),
    ("AMEVCNTR00_EL0", (3, 3, 13, 4, 0), E::ReadTrapped, AMU),
    ("AMEVCNTR01_EL0", (3, 3, 13, 4, 1), E::ReadTrapped, AMU),
    ("AMEVCNTR02_EL0", (3, 3, 13, 4, 2), E::ReadTrapped, AMU),
    ("AMEVCNTR03_EL0", (3, 3, 13, 4, 3), E::ReadTrapped, AMU),
    ("AMEVTYPER00_EL0", (3, 3, 13, 6, 0), E::ReadTrapped, AMU),
    ("AMEVTYPER01_EL0", (3, 3, 13, 6, 1), E::ReadTrapped, AMU),
    ("AMEVTYPER02_EL0", (3, 3, 13, 6, 2), E::ReadTrapped, AMU),
    ("AMEVTYPER03_EL0", (3, 3, 13, 6, 3), E::ReadTrapped, AMU),
    ("AMEVCNTR10_EL0", (3, 3, 13, 12, 0), E::ReadTrapped, AMU),
    ("AMEVCNTR11_EL0", (3, 3, 13, 12, 1), E::ReadTrapped, AMU),
    ("AMEVCNTR12_EL0", (3, 3, 13, 12, 2), E::ReadTrapped, AMU),
    ("AMEVTYPER10_EL0", (3, 3, 13, 14, 0), E::ReadTrapped, AMU),
    ("AMEVTYPER11_EL0", (3, 3, 13, 14, 1), E::ReadTrapped, AMU),
    ("AMEVTYPER12_EL0", (3, 3, 13, 14, 2), E::ReadTrapped, AMU),
    ("MIDR_EL1", (3, 0, 0, 0, 0), E::ReadTrapped, IDST),
    ("SCTLR_EL1", (3, 0, 1, 0, 0), E::Undefined, None),
    ("SVCR", (3, 3, 4, 2, 2), E::Undefined, None),
];

/// The choices a chip's features and fields can take, one bit of the index each: the 256 chips hold every mix of them.
const CHIPS: u32 = 1 << 8;

/// The chip of the index: each feature, and whether MRS and MSR reach PSTATE.TCO, set by one bit of the index; each
/// value a register reads or a write keeps different from every other field's, and from chip to chip. Every field is
/// named, so a field added to the choices is not built until it is set here too.
fn chip(index: u32) -> SystemRegisterChoices {
    let bit = |place: u32| (index >> place) & 1 == 1;
    SystemRegisterChoices {
        cache_type: 0x0C00_0000 | u64::from(index),
        zero_block_size: 0x0D00_0000 | u64::from(index),
        read_only_thread_id: 0x0E00_0000 | u64::from(index),
        floating_point_control_bits: 0x0F0F_0F0F_0F0F_0F0F_u64.rotate_left(index),
        floating_point_status_bits: 0x3333_3333_3333_3333_u64.rotate_left(index),
        random_number_registers: bit(0),
        tag_check_override: bit(1),
        speculative_store_bypass_safe: bit(2),
        data_independent_timing: bit(3),
        memory_tagging: bit(4),
        activity_monitors: bit(5),
        software_context_number: bit(6),
        identification_trap: bit(7),
    }
}

/// The register a 15-bit field names: op0 two more than its bit 14, op1 bits 13:11, CRn 10:7, CRm 6:3, op2 2:0.
fn named(field: u32) -> (u32, u32, u32, u32, u32) {
    (
        2 + (field >> 14),
        (field >> 11) & 7,
        (field >> 7) & 0xF,
        (field >> 3) & 0xF,
        field & 7,
    )
}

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

/// MRS's fixed bits, 1101 0101 0011<31:20>, and MSR (register)'s, 1101 0101 0001<31:20>.
const MRS: FixedBits = FixedBits {
    mask: 0xFFF0_0000,
    value: 0xD530_0000,
};
const MSR_REGISTER: FixedBits = FixedBits {
    mask: 0xFFF0_0000,
    value: 0xD510_0000,
};

/// The listed register, its expectation and whether the chip has it; none for a register the table leaves out.
fn listed(named: (u32, u32, u32, u32, u32), choices: SystemRegisterChoices) -> Option<(E, bool)> {
    REFERENCE
        .iter()
        .find(|(_, listed, _, _)| *listed == named)
        .map(|(_, _, expectation, feature)| {
            (
                *expectation,
                feature.is_none_or(|feature| has(choices, feature)),
            )
        })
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
    let Some((expectation, present)) = listed(named, choices) else {
        // FEAT_IDST: EL1 traps a read of the ID registers' space, op0 3, op1 0, 1 or 3, CRn 0, CRm 0 to 7.
        if named.0 == 3 && [0, 1, 3].contains(&named.1) && named.2 == 0 && named.3 < 8 {
            return if has(choices, Feature::Idst) {
                trapped
            } else {
                undefined
            };
        }
        return undefined;
    };
    if !present {
        return undefined;
    }
    let flags = start.condition_flags;
    let controls = start.process_state_controls;
    match expectation {
        E::Nzcv => Some(Ok((u64::from(flags.negative) << 31)
            | (u64::from(flags.zero) << 30)
            | (u64::from(flags.carry) << 29)
            | (u64::from(flags.overflow) << 28))),
        E::Fpcr => Some(Ok(start.floating_point_control)),
        E::Fpsr => Some(Ok(start.floating_point_status)),
        E::Tpidr => Some(Ok(start.software_thread_id)),
        E::Ssbs => Some(Ok(controls & (1 << 12))),
        E::Dit => Some(Ok(controls & (1 << 24))),
        // Where MRS does not reach PSTATE.TCO, it reads zero.
        E::Tco => Some(Ok(if choices.tag_check_override {
            controls & (1 << 25)
        } else {
            0
        })),
        E::CacheType => Some(Ok(choices.cache_type)),
        E::ZeroBlockSize => Some(Ok(choices.zero_block_size)),
        E::ReadOnlyThreadId => Some(Ok(choices.read_only_thread_id)),
        E::RandomNumber => None,
        E::Zero | E::ReadOnlyZero => Some(Ok(0)),
        E::Trapped | E::ReadTrapped => trapped,
        E::Undefined => undefined,
    }
}

/// A processor whose NZCV, FPCR, FPSR, TPIDR_EL0, PSTATE controls and general-purpose registers each hold a value of
/// its own.
fn telling_processor() -> Processor<()> {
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
    start
}

/// Steps the MRS word on the chip, giving whether the relation states a step and the processor after it.
/// MSR (register) through the step relation on a chip that decides the system registers with the choices.
fn step_msr(
    choices: &SystemRegisterChoices,
    start: &Processor<()>,
    word: u32,
) -> (bool, Processor<()>) {
    step_one(
        &ChipChoices {
            lacking: &[],
            decided: &[],
            system: Some(*choices),
        },
        start,
        word,
        Instruction::MsrRegister,
    )
}

/// MSR (register) through the step relation on a chip that decides no system register.
fn step_msr_undecided(start: &Processor<()>, word: u32) -> (bool, Processor<()>) {
    step_one(
        &ChipChoices {
            lacking: &[],
            decided: &[],
            system: None,
        },
        start,
        word,
        Instruction::MsrRegister,
    )
}

/// The instruction through the step relation on the chip.
fn step_one(
    chip: &ChipChoices<'_>,
    start: &Processor<()>,
    word: u32,
    instruction: Instruction<Infallible>,
) -> (bool, Processor<()>) {
    let memory: &[MemoryDelta<'static, Arm64<User>>] = &[];
    let mut processor = start.clone();
    let stepped = step_word(
        chip,
        &mut processor,
        memory,
        word,
        &[instruction],
        &mut Vec::new(),
    );
    (stepped, processor)
}

fn step_mrs(chip: &ChipChoices<'_>, start: &Processor<()>, word: u32) -> (bool, Processor<()>) {
    let memory: &[MemoryDelta<'static, Arm64<User>>] = &[];
    let mut processor = start.clone();
    let stepped = step_word(
        chip,
        &mut processor,
        memory,
        word,
        &[Instruction::<Infallible>::Mrs],
        &mut Vec::new(),
    );
    (stepped, processor)
}

/// Every MRS word, into X0, X7 and XZR, on each of the 256 chips that mix every choice: the relation states the step
/// the reference gives, completing with the value written to Rt (none to XZR) and the next instruction, or raising the
/// exception, undefined where the chip lacks the feature the register index names for the register; none for a random
/// number on a chip that has them, whose register and NZCV are left undecided. A register the model states and the
/// table leaves out, a feature gating the wrong register, and a choice read for another all fail here.
#[test]
fn every_system_register_read_steps_as_the_register_index_says_on_every_mix_of_choices() {
    let start = telling_processor();
    // Encodings by what the reference gives on the chip with every feature: listed, trapped ID register, undefined.
    let (mut listed_registers, mut identification, mut undefined) = (0, 0, 0);
    let (mut not_stated, mut absent) = (0, 0);
    for field in 0..1_u32 << 15 {
        let named = named(field);
        if listed(named, chip(CHIPS - 1)).is_some() {
            listed_registers += 1;
        } else if matches!(
            expected(named, 0, chip(CHIPS - 1), &start),
            Some(Err(Exception::SystemAccessTrapped(_)))
        ) {
            identification += 1;
        } else {
            undefined += 1;
        }
        for index in 0..CHIPS {
            let choices = chip(index);
            absent += usize::from(listed(named, choices).is_some_and(|(_, present)| !present));
            for rt in [0, 7, 31] {
                let word = mrs(named, rt);
                let (stepped, processor) = step_mrs(
                    &ChipChoices {
                        lacking: &[],
                        decided: &[],
                        system: Some(choices),
                    },
                    &start,
                    word,
                );
                let mut after = start.clone();
                let read = expected(named, rt, choices, &start);
                match read {
                    None => {
                        not_stated += 1;
                        assert!(!stepped, "{word:#010x} {choices:?}");
                    }
                    Some(Ok(value)) => {
                        if rt < 31 {
                            after.general_purpose_registers[rt as usize] = value;
                        }
                        after.program_counter += 4;
                        assert!(stepped, "{word:#010x} {choices:?}");
                    }
                    Some(Err(exception)) => {
                        after.exception = Some(exception);
                        assert!(stepped, "{word:#010x} {choices:?}");
                    }
                }
                assert_eq!(processor, after, "{word:#010x} {choices:?}");
                // Only an MRS the relation leaves undecided leaves its register and NZCV undecided.
                assert_eq!(
                    to_undecided_registers(word, AccessDirection::Read, choices),
                    read.is_none().then_some((rt, true)),
                    "{word:#010x} {choices:?}"
                );
            }
        }
    }
    assert_eq!(
        (listed_registers, identification, undefined),
        (50, 189, 32768 - 50 - 189)
    );
    // RNDR and RNDRRS, into three registers, on the 128 chips with FEAT_RNG.
    assert_eq!(not_stated, 2 * 3 * 128);
    // SSBS, DIT, TCO, RNDR, RNDRRS, SCXTNUM_EL0, the 21 activity monitors' registers and MIDR_EL1, each absent on the
    // 128 chips without its feature.
    assert_eq!(absent, (5 + 1 + 21 + 1) * 128);
}

/// The other choices a chip makes change no MRS: without system register choices the relation states no MRS; a chip
/// that lacks MRS's encoding has every MRS undefined; and one that lacks another encoding and decides a load or store
/// on MRS's own fixed bits steps every MRS as with neither.
#[test]
fn every_mrs_steps_as_the_chip_s_other_choices_say() {
    let start = telling_processor();
    let undecided_load_store = LoadStoreChoices {
        misaligned_stack_pointer: None,
        across_fault: None,
        load_into_base: None,
        store_of_base: None,
        load_pair_into_one_register: None,
        failed_store_exclusive: None,
        store_exclusive_overlap: None,
        misaligned_exclusive: None,
        misaligned_ordered_or_atomic: None,
        fault_address_tag: None,
        reservation_granule_bytes: None,
    };
    let mut raised = start.clone();
    raised.exception = Some(Exception::UndefinedInstruction);
    for field in 0..1_u32 << 15 {
        let word = mrs(named(field), 7);
        let choices = chip(field % CHIPS);
        assert_eq!(
            step_mrs(
                &ChipChoices {
                    lacking: &[],
                    decided: &[],
                    system: None,
                },
                &start,
                word,
            ),
            (false, start.clone()),
            "{word:#010x}"
        );
        assert_eq!(
            step_mrs(
                &ChipChoices {
                    lacking: &[MRS],
                    decided: &[],
                    system: Some(choices),
                },
                &start,
                word,
            ),
            (true, raised.clone()),
            "{word:#010x}"
        );
        assert_eq!(
            step_mrs(
                &ChipChoices {
                    lacking: &[MSR_REGISTER],
                    decided: &[(MRS, undecided_load_store)],
                    system: Some(choices),
                },
                &start,
                word,
            ),
            step_mrs(
                &ChipChoices {
                    lacking: &[],
                    decided: &[],
                    system: Some(choices),
                },
                &start,
                word,
            ),
            "{word:#010x}"
        );
    }
}

/// Every MSR (register) word, from X3 and from XZR, on each of the 256 chips that mix every choice, through the step
/// relation: the step the register index gives, completing with the next instruction or raising the exception, from a processor whose SP is not zero and whose PSTATE controls differ from the value written at SSBS<12>, DIT<24> and
/// TCO<25>: undefined where the chip lacks the register's feature; else NZCV takes the value's bits 31 to 28; FPCR and
/// FPSR the bits the chip holds; TPIDR_EL0 the whole value; a PSTATE control its own bit, TCO only where MSR reaches
/// it; a write of the debug channel nothing; EL1 traps a trapped register; every other write is undefined.
#[test]
fn every_system_register_write_does_what_the_register_index_says_on_every_mix_of_choices() {
    let mut start = ZERO_PROCESSOR;
    start.general_purpose_registers[3] = 0x8765_4321_A200_1000;
    // SP holds a value of its own, so a write from XZR that reads SP writes something other than zero.
    start.stack_pointer = 0xF0E1_D2C3_B4A5_9687;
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
        let named = named(field);
        for index in 0..CHIPS {
            let choices = chip(index);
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
                let control = |after: &mut Processor<()>, bit: u32| {
                    after.process_state_controls =
                        (after.process_state_controls & !(1 << bit)) | (value & (1 << bit));
                    Ok(())
                };
                let outcome = match listed(named, choices) {
                    Some((_, false)) => undefined,
                    Some((E::Nzcv, true)) => {
                        after.condition_flags = Nzcv {
                            negative: value & (1 << 31) != 0,
                            zero: value & (1 << 30) != 0,
                            carry: value & (1 << 29) != 0,
                            overflow: value & (1 << 28) != 0,
                        };
                        Ok(())
                    }
                    Some((E::Fpcr, true)) => {
                        after.floating_point_control = value & choices.floating_point_control_bits;
                        Ok(())
                    }
                    Some((E::Fpsr, true)) => {
                        after.floating_point_status = value & choices.floating_point_status_bits;
                        Ok(())
                    }
                    Some((E::Tpidr, true)) => {
                        after.software_thread_id = value;
                        Ok(())
                    }
                    Some((E::Ssbs, true)) => control(&mut after, 12),
                    Some((E::Dit, true)) => control(&mut after, 24),
                    Some((E::Tco, true)) if !choices.tag_check_override => Ok(()),
                    Some((E::Tco, true)) => control(&mut after, 25),
                    Some((E::Zero, true)) => Ok(()),
                    Some((E::Trapped, true)) => Err(Exception::SystemAccessTrapped(SystemAccess {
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
                let expected = match outcome {
                    Ok(()) => {
                        after.program_counter = start.program_counter.wrapping_add(4);
                        after
                    }
                    Err(exception) => {
                        let mut raised = start.clone();
                        raised.exception = Some(exception);
                        raised
                    }
                };
                assert_eq!(
                    step_msr(&choices, &start, word),
                    (true, expected),
                    "{word:#010x} {choices:?}"
                );
                // A chip that decides no system register states no step of MSR.
                assert_eq!(step_msr_undecided(&start, word), (false, start.clone()));
                // A write leaves nothing undecided.
                assert_eq!(
                    to_undecided_registers(word, AccessDirection::Write, choices),
                    None
                );
            }
        }
    }
    // The writes that change the processor: NZCV, FPCR, FPSR and TPIDR_EL0, from X3 and from XZR, on each of the 256
    // chips; SSBS from X3 (which sets it) on the 128 chips with FEAT_SSBS; DIT from X3 and from XZR (which clear it) on
    // the 128 with FEAT_DIT; TCO from X3 on the 64 with FEAT_MTE whose MSR reaches it.
    assert_eq!(written, 4 * 2 * 256 + 128 + 2 * 128 + 64);
}

/// MSR (immediate) of SSBS, DIT and TCO, op1 3 with op2 1, 2 and 4, on a chip with their features: the control takes
/// CRm<0> and every other control keeps its value, from a start with each control set and from one with each clear:
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MSR--immediate---Move-immediate-value-to-special-register-
#[test]
fn msr_immediate_sets_each_control_to_crm_bit_zero() {
    use crate::system_instruction::{SystemFeatures, SystemInstructionBehavior};
    let features = SystemFeatures::SPECULATIVE_STORE_BYPASS_SAFE
        .union(SystemFeatures::DATA_INDEPENDENT_TIMING)
        .union(SystemFeatures::MEMORY_TAGGING);
    // (op2, the control's bit of the processor state): SSBS<12>, DIT<24>, TCO<25>.
    let controls: [(u32, u64); 3] = [(1, 1 << 12), (2, 1 << 24), (4, 1 << 25)];
    let every = (1 << 12) | (1 << 24) | (1 << 25);
    let memory: &[MemoryDelta<'static, Arm64<User>>] = &[];
    for (op2, bit) in controls {
        for (start_controls, crm) in [
            (0, 1),
            (every, 0),
            (0, 0),
            (every, 1),
            (0, 0b1111),
            (every, 0b1110),
        ] {
            // MSR (immediate): 1101 0101 0000 0 op1<18:16> 0100 CRm<11:8> op2<7:5> 11111.
            let word = 0xD500_401F | (3 << 16) | (crm << 8) | (op2 << 5);
            let mut processor = ZERO_PROCESSOR;
            processor.process_state_controls = start_controls;
            let outcome = SystemInstructionBehavior::PstateWrite(features).simulate(
                &mut processor,
                memory,
                word,
                &mut Vec::new(),
            );
            let expected = if crm & 1 == 1 {
                start_controls | bit
            } else {
                start_controls & !bit
            };
            assert_eq!(outcome, Ok(()), "{word:#010x}");
            assert_eq!(processor.process_state_controls, expected, "{word:#010x}");
        }
    }
}

/// MSR (register) of NZCV from X5 holding each one bit of the 64 alone, from all four flags set: N takes bit 31, Z bit
/// 30, C bit 29 and V bit 28, and no other bit sets a flag:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags
#[test]
fn msr_of_nzcv_takes_bits_31_to_28_and_no_other() {
    let mut start = ZERO_PROCESSOR;
    start.condition_flags = Nzcv {
        negative: true,
        zero: true,
        carry: true,
        overflow: true,
    };
    // MSR NZCV, X5: op0 3, op1 3, CRn 4, CRm 2, op2 0.
    let word = mrs((3, 3, 4, 2, 0), 5) & !(1 << 21);
    for bit in 0..u64::BITS {
        let mut processor = start.clone();
        processor.general_purpose_registers[5] = 1 << bit;
        let (stepped, after) = step_msr(&chip(0), &processor, word);
        let mut expected = processor.clone();
        expected.condition_flags = Nzcv {
            negative: bit == 31,
            zero: bit == 30,
            carry: bit == 29,
            overflow: bit == 28,
        };
        expected.program_counter = 4;
        assert_eq!((stepped, after), (true, expected), "bit {bit}");
    }
}
