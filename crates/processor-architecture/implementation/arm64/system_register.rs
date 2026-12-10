//! MRS and MSR (register) at EL0, as Linux configures EL1: which system registers they reach, which EL1 traps and
//! which are undefined, from the [system register index](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers)
//! and its EL0 access rules.

use vstd::prelude::*;

use crate::Processor;
use crate::condition_flags::Nzcv;
use crate::encoding::{Field, RT};
use crate::exception::{AccessDirection, Exception, SystemAccess};
use crate::operand::RegisterThirtyOne;
use crate::registers::read_register;
#[cfg(verus_keep_ghost)]
use crate::registers::register_read;

verus! {

/// The encoding of the register an MRS or MSR names: o0, op1, CRn, CRm and op2, op0 being two more than o0.
pub const SYSTEM_REGISTER: Field = Field { lowest_bit: 5, width: 15 };

} // verus!

verus! {

/// The part of the state a system register is, where the processor state holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeldRegister {
    /// [NZCV](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags).
    ConditionFlags,
    /// [FPCR](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register).
    FloatingPointControl,
    /// [FPSR](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPSR--Floating-point-Status-Register).
    FloatingPointStatus,
    /// [TPIDR_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TPIDR-EL0--EL0-Read-Write-Software-Thread-ID-Register).
    SoftwareThreadId,
    /// PSTATE's [SSBS](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SSBS--Speculative-Store-Bypass-Safe).
    SpeculativeStoreBypassSafe,
    /// PSTATE's [DIT](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/DIT--Data-Independent-Timing).
    DataIndependentTiming,
    /// PSTATE's [TCO](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCO--Tag-Check-Override).
    TagCheckOverride,
}

} // verus!

impl HeldRegister {
    /// The bit of `Processor::process_state_controls` a PSTATE control is, none for another register.
    pub const fn to_process_state_bit(self) -> Option<u64> {
        match self {
            Self::SpeculativeStoreBypassSafe => Some(1 << 12),
            Self::DataIndependentTiming => Some(1 << 24),
            Self::TagCheckOverride => Some(1 << 25),
            Self::ConditionFlags
            | Self::FloatingPointControl
            | Self::FloatingPointStatus
            | Self::SoftwareThreadId => None,
        }
    }
}

/// The PSTATE controls `Processor::process_state_controls` holds.
pub const PROCESS_STATE_CONTROLS: [HeldRegister; 3] = [
    HeldRegister::SpeculativeStoreBypassSafe,
    HeldRegister::DataIndependentTiming,
    HeldRegister::TagCheckOverride,
];

verus! {

/// A value a register holds that the processor state does not, fixed by the chip or by the executor's guest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FixedValue {
    /// [CTR_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CTR-EL0--Cache-Type-Register).
    CacheType,
    /// [DCZID_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/DCZID-EL0--Data-Cache-Zero-ID-Register).
    ZeroBlockSize,
    /// [TPIDRRO_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TPIDRRO-EL0--EL0-Read-Only-Software-Thread-ID-Register), which EL1 writes.
    ReadOnlyThreadId,
}

/// What an MRS or MSR of a register does at EL0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SystemRegisterAccess {
    Held(HeldRegister),
    /// Reads a fixed value; a write is undefined.
    Fixed(FixedValue),
    /// Reads zero, and a write changes nothing the state holds: the debug communication channel with no debugger.
    ReadsZero,
    /// Reads zero; a write is undefined.
    ReadOnlyZero,
    /// Reads a random number where the chip has the random number registers, and sets NZCV to say whether it gave one;
    /// a write is undefined.
    RandomNumber,
    /// EL1 traps it.
    Trapped,
    /// EL1 traps a read; a write is undefined.
    ReadTrapped,
    /// A register of [FEAT_SME](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv9-2-architecture-extension#:~:text=FEAT_SME),
    /// SVCR or TPIDR2_EL0: undefined on a chip without it; on a chip with it no step is stated, as whether EL1 traps
    /// the access (CPACR_EL1.SMEN, SCTLR_EL1.EnTP2) is what Linux changes at a program's first use of SME, and the
    /// register is state the processor does not hold.
    MatrixState,
    Undefined,
}

/// The register an MRS or MSR names, from its 15-bit field: (op0, op1, CRn, CRm, op2), op0 being two more than o0<14>,
/// op1 its bits <13:11>, CRn <10:7>, CRm <6:3> and op2 <2:0>.
pub open spec fn register_named(field: u32) -> (u32, u32, u32, u32, u32) {
    ((2 + ((field >> 14u32) & 1)) as u32, (field >> 11u32) & 7, (field >> 7u32) & 0xF, (field >> 3u32) & 0xF, field & 7)
}

/// Gives the register the field names, as `register_named` states.
pub fn to_register_named(field: u32) -> (named: (u32, u32, u32, u32, u32))
    ensures
        named == register_named(field),
{
    proof {
        assert((field >> 14u32) & 1 <= 1) by (bit_vector);
    }
    (2 + ((field >> 14u32) & 1), (field >> 11u32) & 7, (field >> 7u32) & 0xF, (field >> 3u32) & 0xF, field & 7)
}

/// What an access does to each register EL0 can reach, or that EL1 traps there, as Linux configures EL1, from the
/// [system register index](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers) and its EL0
/// access rules; none for a register not listed here.
pub open spec fn listed_access(named: (u32, u32, u32, u32, u32)) -> Option<SystemRegisterAccess> {
    if named == (3, 3, 4, 2, 0) {
        // NZCV
        Some(SystemRegisterAccess::Held(HeldRegister::ConditionFlags))
    } else if named == (3, 3, 4, 2, 1) {
        // DAIF: SCTLR_EL1.UMA is clear.
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 4, 2, 5) {
        // DIT
        Some(SystemRegisterAccess::Held(HeldRegister::DataIndependentTiming))
    } else if named == (3, 3, 4, 2, 6) {
        // SSBS
        Some(SystemRegisterAccess::Held(HeldRegister::SpeculativeStoreBypassSafe))
    } else if named == (3, 3, 4, 2, 7) {
        // TCO
        Some(SystemRegisterAccess::Held(HeldRegister::TagCheckOverride))
    } else if named == (3, 3, 4, 4, 0) {
        // FPCR
        Some(SystemRegisterAccess::Held(HeldRegister::FloatingPointControl))
    } else if named == (3, 3, 4, 4, 1) {
        // FPSR
        Some(SystemRegisterAccess::Held(HeldRegister::FloatingPointStatus))
    } else if named == (3, 3, 13, 0, 2) {
        // TPIDR_EL0
        Some(SystemRegisterAccess::Held(HeldRegister::SoftwareThreadId))
    } else if named == (3, 3, 13, 0, 3) {
        // TPIDRRO_EL0
        Some(SystemRegisterAccess::Fixed(FixedValue::ReadOnlyThreadId))
    } else if named == (3, 3, 13, 0, 7) {
        // SCXTNUM_EL0: SCTLR_EL1.TSCXT is set.
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 0, 0, 1) {
        // CTR_EL0: SCTLR_EL1.UCT and DZE are set.
        Some(SystemRegisterAccess::Fixed(FixedValue::CacheType))
    } else if named == (3, 3, 0, 0, 7) {
        // DCZID_EL0
        Some(SystemRegisterAccess::Fixed(FixedValue::ZeroBlockSize))
    } else if named == (2, 3, 0, 1, 0) {
        // MDCCSR_EL0: MDSCR_EL1.TDCC is clear.
        Some(SystemRegisterAccess::ReadOnlyZero)
    } else if named == (2, 3, 0, 4, 0) {
        // DBGDTR_EL0
        Some(SystemRegisterAccess::ReadsZero)
    } else if named == (2, 3, 0, 5, 0) {
        // DBGDTRRX_EL0
        Some(SystemRegisterAccess::ReadsZero)
    } else if named == (3, 3, 14, 0, 0) {
        // CNTFRQ_EL0: CNTKCTL_EL1 gives EL0 no timer.
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 14, 0, 1) {
        // CNTPCT_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 14, 0, 2) {
        // CNTVCT_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 14, 2, 0) {
        // CNTP_TVAL_EL0
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 14, 2, 1) {
        // CNTP_CTL_EL0
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 14, 2, 2) {
        // CNTP_CVAL_EL0
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 14, 3, 0) {
        // CNTV_TVAL_EL0
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 14, 3, 1) {
        // CNTV_CTL_EL0
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 14, 3, 2) {
        // CNTV_CVAL_EL0
        Some(SystemRegisterAccess::Trapped)
    } else if named == (3, 3, 13, 2, 0) {
        // AMCR_EL0: AMUSERENR_EL0.EN is clear: the activity monitors trap a read and leave a write undefined.
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 2, 1) {
        // AMCFGR_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 2, 2) {
        // AMCGCR_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 2, 4) {
        // AMCNTENCLR0_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 2, 5) {
        // AMCNTENSET0_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 3, 0) {
        // AMCNTENCLR1_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 3, 1) {
        // AMCNTENSET1_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 4, 0) {
        // AMEVCNTR00_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 4, 1) {
        // AMEVCNTR01_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 4, 2) {
        // AMEVCNTR02_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 4, 3) {
        // AMEVCNTR03_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 6, 0) {
        // AMEVTYPER00_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 6, 1) {
        // AMEVTYPER01_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 6, 2) {
        // AMEVTYPER02_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 6, 3) {
        // AMEVTYPER03_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 12, 0) {
        // AMEVCNTR10_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 12, 1) {
        // AMEVCNTR11_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 12, 2) {
        // AMEVCNTR12_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 14, 0) {
        // AMEVTYPER10_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 14, 1) {
        // AMEVTYPER11_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 3, 13, 14, 2) {
        // AMEVTYPER12_EL0
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 0, 0, 0, 0) {
        // MIDR_EL1: One of the ID registers, which FEAT_IDST traps as it does every other EL0 cannot read.
        Some(SystemRegisterAccess::ReadTrapped)
    } else if named == (3, 0, 1, 0, 0) {
        // SCTLR_EL1: An EL1 register: undefined, as every encoding the table leaves out is.
        Some(SystemRegisterAccess::Undefined)
    } else if named == (3, 3, 4, 2, 2) {
        // SVCR
        Some(SystemRegisterAccess::MatrixState)
    } else if named == (3, 3, 13, 0, 5) {
        // TPIDR2_EL0
        Some(SystemRegisterAccess::MatrixState)
    } else {
        None
    }
}

/// Gives what an access does to a listed register, as `listed_access` states.
fn to_listed_access(named: (u32, u32, u32, u32, u32)) -> (access: Option<SystemRegisterAccess>)
    ensures
        access == listed_access(named),
{
    let (op0, op1, crn, crm, op2) = named;
    if op0 == 3 && op1 == 3 && crn == 4 && crm == 2 && op2 == 0 {
        Some(SystemRegisterAccess::Held(HeldRegister::ConditionFlags))
    } else if (op0 == 3 && op1 == 3 && crn == 4 && crm == 2 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 0 && op2 == 7)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 2 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 2 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 2 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 3 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 3 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 3 && op2 == 2) {
        Some(SystemRegisterAccess::Trapped)
    } else if op0 == 3 && op1 == 3 && crn == 4 && crm == 2 && op2 == 5 {
        Some(SystemRegisterAccess::Held(HeldRegister::DataIndependentTiming))
    } else if op0 == 3 && op1 == 3 && crn == 4 && crm == 2 && op2 == 6 {
        Some(SystemRegisterAccess::Held(HeldRegister::SpeculativeStoreBypassSafe))
    } else if op0 == 3 && op1 == 3 && crn == 4 && crm == 2 && op2 == 7 {
        Some(SystemRegisterAccess::Held(HeldRegister::TagCheckOverride))
    } else if op0 == 3 && op1 == 3 && crn == 4 && crm == 4 && op2 == 0 {
        Some(SystemRegisterAccess::Held(HeldRegister::FloatingPointControl))
    } else if op0 == 3 && op1 == 3 && crn == 4 && crm == 4 && op2 == 1 {
        Some(SystemRegisterAccess::Held(HeldRegister::FloatingPointStatus))
    } else if op0 == 3 && op1 == 3 && crn == 13 && crm == 0 && op2 == 2 {
        Some(SystemRegisterAccess::Held(HeldRegister::SoftwareThreadId))
    } else if op0 == 3 && op1 == 3 && crn == 13 && crm == 0 && op2 == 3 {
        Some(SystemRegisterAccess::Fixed(FixedValue::ReadOnlyThreadId))
    } else if op0 == 3 && op1 == 3 && crn == 0 && crm == 0 && op2 == 1 {
        Some(SystemRegisterAccess::Fixed(FixedValue::CacheType))
    } else if op0 == 3 && op1 == 3 && crn == 0 && crm == 0 && op2 == 7 {
        Some(SystemRegisterAccess::Fixed(FixedValue::ZeroBlockSize))
    } else if op0 == 2 && op1 == 3 && crn == 0 && crm == 1 && op2 == 0 {
        Some(SystemRegisterAccess::ReadOnlyZero)
    } else if (op0 == 2 && op1 == 3 && crn == 0 && crm == 4 && op2 == 0)
        || (op0 == 2 && op1 == 3 && crn == 0 && crm == 5 && op2 == 0) {
        Some(SystemRegisterAccess::ReadsZero)
    } else if (op0 == 3 && op1 == 3 && crn == 14 && crm == 0 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 0 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 14 && crm == 0 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 2 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 2 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 2 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 2 && op2 == 4)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 2 && op2 == 5)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 3 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 3 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 4 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 4 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 4 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 4 && op2 == 3)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 6 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 6 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 6 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 6 && op2 == 3)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 12 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 12 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 12 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 14 && op2 == 0)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 14 && op2 == 1)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 14 && op2 == 2)
        || (op0 == 3 && op1 == 0 && crn == 0 && crm == 0 && op2 == 0) {
        Some(SystemRegisterAccess::ReadTrapped)
    } else if op0 == 3 && op1 == 0 && crn == 1 && crm == 0 && op2 == 0 {
        Some(SystemRegisterAccess::Undefined)
    } else if (op0 == 3 && op1 == 3 && crn == 4 && crm == 2 && op2 == 2)
        || (op0 == 3 && op1 == 3 && crn == 13 && crm == 0 && op2 == 5) {
        Some(SystemRegisterAccess::MatrixState)
    } else {
        None
    }
}

/// The registers that give a new random number each read: [RNDR](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/RNDR--Random-Number) (3, 3, 2, 4, 0) and [RNDRRS](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/RNDRRS--Reseeded-Random-Number) (3, 3, 2, 4, 1).
pub open spec fn is_random_number_register(named: (u32, u32, u32, u32, u32)) -> bool {
    named == (3, 3, 2, 4, 0) || named == (3, 3, 2, 4, 1)
}

/// The ID registers' space, op0 3, op1 0, 1 or 3, CRn 0, CRm 0 to 7: [FEAT_IDST](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-4-architecture-extension#:~:text=FEAT_IDST) traps a
/// read at EL0 where it reaches no register EL0 may read, and a write there is undefined; with CRm 8 to 15 an access
/// is undefined, as a Neoverse V2 shows on each of them.
pub open spec fn is_identification_register(named: (u32, u32, u32, u32, u32)) -> bool {
    named.0 == 3 && (named.1 == 0 || named.1 == 1 || named.1 == 3) && named.2 == 0 && named.3 < 8
}

/// What an access to the register of the 15-bit field does: a listed register's access, a random number, a read trapped
/// in the ID registers' space, and undefined anywhere else.
pub open spec fn system_register_access(field: u32) -> SystemRegisterAccess {
    let named = register_named(field);
    match listed_access(named) {
        Some(access) => access,
        None => if is_random_number_register(named) {
            SystemRegisterAccess::RandomNumber
        } else if is_identification_register(named) {
            SystemRegisterAccess::ReadTrapped
        } else {
            SystemRegisterAccess::Undefined
        },
    }
}

/// What an access to the register of the 15-bit field does, as `system_register_access` states.
pub fn to_system_register_access(field: u32) -> (access: SystemRegisterAccess)
    ensures
        access == system_register_access(field),
{
    let named = to_register_named(field);
    if let Some(access) = to_listed_access(named) {
        return access;
    }
    let (op0, op1, crn, crm, op2) = named;
    if op0 == 3 && op1 == 3 && crn == 2 && crm == 4 && (op2 == 0 || op2 == 1) {
        return SystemRegisterAccess::RandomNumber;
    }
    // The planted bugs take op1 2 into the ID registers' space, or CRm 8 to 15.
    if op0 == 3 && (op1 == 0 || op1 == 1 || op1 == 3 || (crate::planted::is(429) && op1 == 2)) && crn == 0 && (crm < 8
        || crate::planted::is(507)) {
        SystemRegisterAccess::ReadTrapped
    } else {
        SystemRegisterAccess::Undefined
    }
}

} // verus!

vstd::prelude::verus! {

/// What a chip or its executor fixes about the system registers EL0 reaches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(
    feature = "bake",
    derive(databake::Bake),
    databake(path = wcontainers_processor_architecture_arm64::system_register)
)]
pub struct SystemRegisterChoices {
    pub cache_type: u64,
    pub zero_block_size: u64,
    pub read_only_thread_id: u64,
    /// The bits of FPCR and FPSR the chip holds; a write leaves the others zero.
    pub floating_point_control_bits: u64,
    pub floating_point_status_bits: u64,
    /// Whether the chip has the random number registers, [FEAT_RNG](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-5-architecture-extension#:~:text=FEAT_RNG); without them an access is undefined.
    pub random_number_registers: bool,
    /// Whether MRS and MSR reach PSTATE.TCO; where not, as on a chip whose hypervisor gives its guest no FEAT_MTE, they
    /// read zero and write nothing while PSTATE.TCO keeps its value.
    pub tag_check_override: bool,
    /// Whether the chip has FEAT_SSBS, without which an MRS or MSR of PSTATE's SSBS is undefined.
    pub speculative_store_bypass_safe: bool,
    /// Whether the chip has FEAT_DIT, without which an MRS or MSR of PSTATE's DIT is undefined.
    pub data_independent_timing: bool,
    /// Whether the chip has FEAT_MTE, without which an MRS or MSR of PSTATE's TCO is undefined.
    pub memory_tagging: bool,
    /// Whether the chip has the activity monitors, [FEAT_AMUv1](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-4-architecture-extension#:~:text=FEAT_AMUv1), without which an access to one of their registers is undefined.
    pub activity_monitors: bool,
    /// Whether the chip has SCXTNUM_EL0, [FEAT_CSV2_2](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCXTNUM-EL0--EL0-Read-Write-Software-Context-Number), without which an access to it is undefined.
    pub software_context_number: bool,
    /// Whether EL1 traps a read of the ID registers' space at EL0, [FEAT_IDST](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv8-4-architecture-extension#:~:text=FEAT_IDST), without which it is undefined.
    pub identification_trap: bool,
    /// Whether the chip has [FEAT_SME](https://developer.arm.com/documentation/109697/2025_09/Feature-descriptions/The-Armv9-2-architecture-extension#:~:text=FEAT_SME),
    /// without which an MRS or MSR of SVCR or TPIDR2_EL0 and an MSR (immediate) of SVCR (SMSTART, SMSTOP) is undefined;
    /// with it the step of each is not stated.
    pub scalable_matrix: bool,
}

/// Whether the chip has the register, false only for a PSTATE control whose feature it lacks.
pub open spec fn has_held_register(register: HeldRegister, choices: SystemRegisterChoices) -> bool {
    match register {
        HeldRegister::SpeculativeStoreBypassSafe => choices.speculative_store_bypass_safe,
        HeldRegister::DataIndependentTiming => choices.data_independent_timing,
        HeldRegister::TagCheckOverride => choices.memory_tagging,
        _ => true,
    }
}

/// Returns whether the chip has the register, as `has_held_register` states.
fn has_process_state_control(register: HeldRegister, choices: SystemRegisterChoices) -> (has: bool)
    ensures
        has == has_held_register(register, choices),
{
    match register {
        HeldRegister::SpeculativeStoreBypassSafe => choices.speculative_store_bypass_safe,
        HeldRegister::DataIndependentTiming => choices.data_independent_timing,
        HeldRegister::TagCheckOverride => choices.memory_tagging,
        HeldRegister::ConditionFlags
        | HeldRegister::FloatingPointControl
        | HeldRegister::FloatingPointStatus
        | HeldRegister::SoftwareThreadId => true,
    }
}

/// The activity monitors' registers EL0 reaches, op0 3, op1 3, CRn 13, CRm 2 to 15:
/// [AMCR_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/AMCR-EL0--Activity-Monitors-Control-Register) to AMEVTYPER1<n>_EL0.
pub open spec fn is_activity_monitor_register(named: (u32, u32, u32, u32, u32)) -> bool {
    named.0 == 3 && named.1 == 3 && named.2 == 13 && named.3 >= 2
}

/// Whether a chip with these choices has the register of the 15-bit field: false where it lacks the feature the
/// register index says the register is present only with, FEAT_SSBS, FEAT_DIT and FEAT_MTE for a PSTATE control,
/// FEAT_RNG for RNDR and RNDRRS, FEAT_CSV2_2 for SCXTNUM_EL0, FEAT_AMUv1 for the activity monitors' registers,
/// FEAT_IDST for a read EL1 traps in the ID registers' space and FEAT_SME for SVCR and TPIDR2_EL0. An access to a
/// register the chip lacks is undefined.
pub open spec fn has_register(field: u32, choices: SystemRegisterChoices) -> bool {
    let named = register_named(field);
    match system_register_access(field) {
        SystemRegisterAccess::Held(register) => has_held_register(register, choices),
        SystemRegisterAccess::RandomNumber => choices.random_number_registers,
        SystemRegisterAccess::MatrixState => choices.scalable_matrix,
        SystemRegisterAccess::Trapped => choices.software_context_number || named != (3u32, 3u32, 13u32, 0u32, 7u32),
        SystemRegisterAccess::ReadTrapped => if is_activity_monitor_register(named) {
            choices.activity_monitors
        } else if is_identification_register(named) {
            choices.identification_trap
        } else {
            true
        },
        _ => true,
    }
}

/// Returns whether the chip has the register of the field, whose access and name are given, as `has_register` states.
fn to_has_register(
    _field: u32,
    access: SystemRegisterAccess,
    named: (u32, u32, u32, u32, u32),
    choices: SystemRegisterChoices,
) -> (has: bool)
    requires
        access == system_register_access(_field),
        named == register_named(_field),
    ensures
        has == has_register(_field, choices),
{
    let (op0, op1, crn, crm, op2) = named;
    match access {
        SystemRegisterAccess::Held(register) => has_process_state_control(register, choices),
        SystemRegisterAccess::RandomNumber => choices.random_number_registers,
        SystemRegisterAccess::MatrixState => choices.scalable_matrix,
        SystemRegisterAccess::Trapped => choices.software_context_number || !(op0 == 3 && op1 == 3 && crn == 13 && crm == 0
            && op2 == 7),
        SystemRegisterAccess::ReadTrapped => if op0 == 3 && op1 == 3 && crn == 13 && crm >= 2 {
            choices.activity_monitors
        } else if op0 == 3 && (op1 == 0 || op1 == 1 || op1 == 3) && crn == 0 && crm < 8 {
            choices.identification_trap
        } else {
            true
        },
        _ => true,
    }
}

/// [NZCV](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags) as MRS
/// reads it: N<31>, Z<30>, C<29>, V<28>, every other bit zero.
pub open spec fn nzcv_value(flags: Nzcv) -> u64 {
    (if flags.negative { 1u64 << 31u64 } else { 0u64 }) | (if flags.zero { 1u64 << 30u64 } else { 0u64 }) | (if flags.carry {
        1u64 << 29u64
    } else {
        0u64
    }) | (if flags.overflow { 1u64 << 28u64 } else { 0u64 })
}

/// What MRS reads of a register the processor state holds: NZCV at its places, FPCR, FPSR and TPIDR_EL0 whole, and a
/// PSTATE control at its own bit, SSBS<12>, DIT<24> and TCO<25>, every other bit zero; TCO zero where the chip does not
/// reach it.
pub open spec fn held_value<L>(register: HeldRegister, choices: SystemRegisterChoices, processor: Processor<L>) -> u64 {
    match register {
        HeldRegister::ConditionFlags => nzcv_value(processor.condition_flags),
        HeldRegister::FloatingPointControl => processor.floating_point_control,
        HeldRegister::FloatingPointStatus => processor.floating_point_status,
        HeldRegister::SoftwareThreadId => processor.software_thread_id,
        HeldRegister::SpeculativeStoreBypassSafe => processor.process_state_controls & (1u64 << 12u64),
        HeldRegister::DataIndependentTiming => processor.process_state_controls & (1u64 << 24u64),
        HeldRegister::TagCheckOverride => if choices.tag_check_override {
            processor.process_state_controls & (1u64 << 25u64)
        } else {
            0
        },
    }
}

/// A PSTATE control's bit of the processor state, at its place.
fn to_control_bit(controls: u64, bit: u64) -> (value: u64)
    ensures
        value == controls & bit,
{
    // The planted bug reads every other control instead.
    if crate::planted::is(4702) {
        controls & !bit
    } else {
        controls & bit
    }
}

/// Gives what MRS reads of a register the processor state holds, as `held_value` states.
fn to_held_value<L>(register: HeldRegister, choices: SystemRegisterChoices, processor: &Processor<L>) -> (value: u64)
    ensures
        value == held_value(register, choices, *processor),
{
    match register {
        HeldRegister::ConditionFlags => {
            let flags = processor.condition_flags;
            let value = (if flags.negative { 1u64 << 31u64 } else { 0u64 }) | (if flags.zero { 1u64 << 30u64 } else { 0u64 })
                | (if flags.carry { 1u64 << 29u64 } else { 0u64 }) | (if flags.overflow { 1u64 << 28u64 } else { 0u64 });
            // The planted bug reads NZCV at bits 3:0.
            if crate::planted::is(428) {
                value >> 28u64
            } else {
                value
            }
        },
        HeldRegister::FloatingPointControl => processor.floating_point_control,
        HeldRegister::FloatingPointStatus => processor.floating_point_status,
        HeldRegister::SoftwareThreadId => processor.software_thread_id,
        HeldRegister::SpeculativeStoreBypassSafe => to_control_bit(processor.process_state_controls, 1u64 << 12u64),
        HeldRegister::DataIndependentTiming => to_control_bit(processor.process_state_controls, 1u64 << 24u64),
        HeldRegister::TagCheckOverride => if choices.tag_check_override {
            to_control_bit(processor.process_state_controls, 1u64 << 25u64)
        } else {
            0
        },
    }
}

/// The value the chip or its executor fixes for a register.
pub open spec fn fixed_value(value: FixedValue, choices: SystemRegisterChoices) -> u64 {
    match value {
        FixedValue::CacheType => choices.cache_type,
        FixedValue::ZeroBlockSize => choices.zero_block_size,
        FixedValue::ReadOnlyThreadId => choices.read_only_thread_id,
    }
}

/// What an [MRS](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MRS--Move-system-register-to-general-purpose-register-)
/// of the word does at EL0 on a chip with these choices: the value it writes to Rt, or its exception: undefined for a
/// register the chip lacks (`has_register`) and for a register EL0 cannot reach, trapped to EL1 with its op0, op1, CRn,
/// CRm, op2 and Rt where EL1 traps it. None for a random number register the chip has, whose value and NZCV are not
/// decided, and for a register of FEAT_SME the chip has.
pub open spec fn system_register_read<L>(choices: SystemRegisterChoices, processor: Processor<L>, word: u32) -> Option<
    Result<u64, Exception>,
> {
    let field = SYSTEM_REGISTER.value(word) as u32;
    let named = register_named(field);
    if !has_register(field, choices) {
        Some(Err(Exception::UndefinedInstruction))
    } else {
        match system_register_access(field) {
            SystemRegisterAccess::Held(register) => Some(Ok(held_value(register, choices, processor))),
            SystemRegisterAccess::Fixed(value) => Some(Ok(fixed_value(value, choices))),
            SystemRegisterAccess::ReadsZero | SystemRegisterAccess::ReadOnlyZero => Some(Ok(0)),
            SystemRegisterAccess::RandomNumber | SystemRegisterAccess::MatrixState => None,
            SystemRegisterAccess::Trapped | SystemRegisterAccess::ReadTrapped => Some(
                Err(
                    Exception::SystemAccessTrapped(
                        SystemAccess {
                            op0: named.0 as u8,
                            op1: named.1 as u8,
                            crn: named.2 as u8,
                            crm: named.3 as u8,
                            op2: named.4 as u8,
                            rt: RT.value(word) as u8,
                            direction: AccessDirection::Read,
                        },
                    ),
                ),
            ),
            SystemRegisterAccess::Undefined => Some(Err(Exception::UndefinedInstruction)),
        }
    }
}

/// Gives what an MRS of the word does at EL0 on a chip with these choices, as `system_register_read` states.
pub fn to_system_register_read<L>(choices: SystemRegisterChoices, processor: &Processor<L>, word: u32) -> (read: Option<
    Result<u64, Exception>,
>)
    ensures
        read == system_register_read(choices, *processor, word),
{
    let field = SYSTEM_REGISTER.read(word);
    let number = RT.read(word);
    let named = to_register_named(field);
    let access = to_system_register_access(field);
    if !to_has_register(field, access, named, choices) {
        return Some(Err(Exception::UndefinedInstruction));
    }
    match access {
        SystemRegisterAccess::Held(register) => Some(Ok(to_held_value(register, choices, processor))),
        SystemRegisterAccess::Fixed(value) => Some(
            Ok(
                match value {
                    FixedValue::CacheType => choices.cache_type,
                    FixedValue::ZeroBlockSize => choices.zero_block_size,
                    FixedValue::ReadOnlyThreadId => choices.read_only_thread_id,
                },
            ),
        ),
        SystemRegisterAccess::ReadsZero | SystemRegisterAccess::ReadOnlyZero => Some(Ok(0)),
        // The planted bug makes a random number register undefined on a chip that has it.
        SystemRegisterAccess::RandomNumber => if !crate::planted::is(509) {
            None
        } else {
            Some(Err(Exception::UndefinedInstruction))
        },
        SystemRegisterAccess::MatrixState => None,
        SystemRegisterAccess::Trapped | SystemRegisterAccess::ReadTrapped => Some(
            Err(
                Exception::SystemAccessTrapped(
                    SystemAccess {
                        op0: named.0 as u8,
                        op1: named.1 as u8,
                        crn: named.2 as u8,
                        crm: named.3 as u8,
                        op2: named.4 as u8,
                        rt: number as u8,
                        direction: AccessDirection::Read,
                    },
                ),
            ),
        ),
        SystemRegisterAccess::Undefined => Some(Err(Exception::UndefinedInstruction)),
    }
}

/// What an MSR (register) writes of the system state outside NZCV and FPSR: FPCR, TPIDR_EL0 or the PSTATE controls,
/// each whole as it is after the write.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SystemWrite {
    Control(u64),
    ThreadId(u64),
    ProcessStateControls(u64),
}

/// What an MSR (register) changes: NZCV, FPSR and the rest of the system state, each none where it keeps its value.
pub type Written = (Option<Nzcv>, Option<u64>, Option<SystemWrite>);

/// The PSTATE controls with the control at `bit` set to the value's bit at that place, the others kept.
pub open spec fn control_written(controls: u64, bit: u64, value: u64) -> u64 {
    if value & bit != 0 {
        controls | bit
    } else {
        controls & !bit
    }
}

/// What MSR (register) writes of the value to a register the processor state holds: NZCV the value's bits 31 to 28,
/// FPCR and FPSR the bits the chip holds (a write leaves the others zero), TPIDR_EL0 the whole value, a PSTATE control
/// its own bit, SSBS<12>, DIT<24> and TCO<25>; TCO nothing where the chip does not reach it.
pub open spec fn held_write<L>(register: HeldRegister, choices: SystemRegisterChoices, processor: Processor<L>, value: u64) -> Written {
    let controls = processor.process_state_controls;
    match register {
        HeldRegister::ConditionFlags => (
            Some(
                Nzcv {
                    negative: value & (1u64 << 31u64) != 0,
                    zero: value & (1u64 << 30u64) != 0,
                    carry: value & (1u64 << 29u64) != 0,
                    overflow: value & (1u64 << 28u64) != 0,
                },
            ),
            None,
            None,
        ),
        HeldRegister::FloatingPointControl => (None, None, Some(SystemWrite::Control(value & choices.floating_point_control_bits))),
        HeldRegister::FloatingPointStatus => (None, Some(value & choices.floating_point_status_bits), None),
        HeldRegister::SoftwareThreadId => (None, None, Some(SystemWrite::ThreadId(value))),
        HeldRegister::SpeculativeStoreBypassSafe => (
            None,
            None,
            Some(SystemWrite::ProcessStateControls(control_written(controls, 1u64 << 12u64, value))),
        ),
        HeldRegister::DataIndependentTiming => (
            None,
            None,
            Some(SystemWrite::ProcessStateControls(control_written(controls, 1u64 << 24u64, value))),
        ),
        HeldRegister::TagCheckOverride => if choices.tag_check_override {
            (None, None, Some(SystemWrite::ProcessStateControls(control_written(controls, 1u64 << 25u64, value))))
        } else {
            (None, None, None)
        },
    }
}

/// What an [MSR (register)](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MSR--register---Move-general-purpose-register-to-system-register-)
/// of the word does at EL0 on a chip with these choices, writing `X[t]` (zero for 31): what it changes, or its
/// exception: undefined for a register the chip lacks (`has_register`) and for one EL0 cannot write, trapped to EL1 with
/// its op0, op1, CRn, CRm, op2 and Rt where EL1 traps it; a write of the debug channel changes nothing. None for a
/// register of FEAT_SME the chip has.
pub open spec fn system_register_write<L>(choices: SystemRegisterChoices, processor: Processor<L>, word: u32) -> Option<
    Result<Written, Exception>,
> {
    let field = SYSTEM_REGISTER.value(word) as u32;
    let named = register_named(field);
    let value = register_read(
        processor.general_purpose_registers@,
        processor.stack_pointer,
        RT.value(word),
        RegisterThirtyOne::ZeroRegister,
    );
    if !has_register(field, choices) {
        Some(Err(Exception::UndefinedInstruction))
    } else {
        match system_register_access(field) {
            SystemRegisterAccess::Held(register) => Some(Ok(held_write(register, choices, processor, value))),
            SystemRegisterAccess::ReadsZero => Some(Ok((None, None, None))),
            SystemRegisterAccess::MatrixState => None,
            SystemRegisterAccess::Trapped => Some(
                Err(
                    Exception::SystemAccessTrapped(
                        SystemAccess {
                            op0: named.0 as u8,
                            op1: named.1 as u8,
                            crn: named.2 as u8,
                            crm: named.3 as u8,
                            op2: named.4 as u8,
                            rt: RT.value(word) as u8,
                            direction: AccessDirection::Write,
                        },
                    ),
                ),
            ),
            _ => Some(Err(Exception::UndefinedInstruction)),
        }
    }
}

/// The PSTATE controls after a write of the value to the control at `bit`, as `control_written` states.
fn to_control_written(controls: u64, bit: u64, value: u64) -> (written: u64)
    ensures
        written == control_written(controls, bit, value),
{
    if value & bit != 0 {
        controls | bit
    } else {
        controls & !bit
    }
}

/// Gives what MSR (register) writes of the value to a register the processor state holds, as `held_write` states.
fn to_held_write<L>(register: HeldRegister, choices: SystemRegisterChoices, processor: &Processor<L>, value: u64) -> (written: Written)
    ensures
        written == held_write(register, choices, *processor, value),
{
    let controls = processor.process_state_controls;
    match register {
        HeldRegister::ConditionFlags => (
            Some(
                Nzcv {
                    negative: value & (1u64 << 31u64) != 0,
                    zero: value & (1u64 << 30u64) != 0,
                    carry: value & (1u64 << 29u64) != 0,
                    overflow: value & (1u64 << 28u64) != 0,
                },
            ),
            None,
            None,
        ),
        HeldRegister::FloatingPointControl => (None, None, Some(SystemWrite::Control(value & choices.floating_point_control_bits))),
        // The planted bug keeps every bit written to FPSR.
        HeldRegister::FloatingPointStatus => if crate::planted::is(430) {
            (None, Some(value), None)
        } else {
            (None, Some(value & choices.floating_point_status_bits), None)
        },
        // The planted bug keeps only the low word of TPIDR_EL0.
        HeldRegister::SoftwareThreadId => if crate::planted::is(431) {
            (None, None, Some(SystemWrite::ThreadId(value & 0xFFFF_FFFF)))
        } else {
            (None, None, Some(SystemWrite::ThreadId(value)))
        },
        HeldRegister::SpeculativeStoreBypassSafe => (
            None,
            None,
            Some(SystemWrite::ProcessStateControls(to_control_written(controls, 1u64 << 12u64, value))),
        ),
        // The planted bug writes nothing to DIT.
        HeldRegister::DataIndependentTiming => if crate::planted::is(4703) {
            (None, None, None)
        } else {
            (None, None, Some(SystemWrite::ProcessStateControls(to_control_written(controls, 1u64 << 24u64, value))))
        },
        HeldRegister::TagCheckOverride => if choices.tag_check_override {
            (None, None, Some(SystemWrite::ProcessStateControls(to_control_written(controls, 1u64 << 25u64, value))))
        } else {
            (None, None, None)
        },
    }
}

/// Gives what an MSR (register) of the word does at EL0 on a chip with these choices, as `system_register_write`
/// states.
pub fn to_system_register_write<L>(choices: SystemRegisterChoices, processor: &Processor<L>, word: u32) -> (written: Option<
    Result<Written, Exception>,
>)
    ensures
        written == system_register_write(choices, *processor, word),
{
    let field = SYSTEM_REGISTER.read(word);
    let number = RT.read(word);
    let named = to_register_named(field);
    let access = to_system_register_access(field);
    if !to_has_register(field, access, named, choices) {
        return Some(Err(Exception::UndefinedInstruction));
    }
    let value = read_register(processor, number, RegisterThirtyOne::ZeroRegister);
    match access {
        SystemRegisterAccess::Held(register) => Some(Ok(to_held_write(register, choices, processor, value))),
        SystemRegisterAccess::ReadsZero => Some(Ok((None, None, None))),
        SystemRegisterAccess::MatrixState => None,
        // The planted bug lets a write of RNDR or RNDRRS change nothing instead of being undefined.
        SystemRegisterAccess::RandomNumber if crate::planted::is(510) => Some(Ok((None, None, None))),
        SystemRegisterAccess::Trapped => Some(
            Err(
                Exception::SystemAccessTrapped(
                    SystemAccess {
                        op0: named.0 as u8,
                        op1: named.1 as u8,
                        crn: named.2 as u8,
                        crm: named.3 as u8,
                        op2: named.4 as u8,
                        rt: number as u8,
                        direction: AccessDirection::Write,
                    },
                ),
            ),
        ),
        _ => Some(Err(Exception::UndefinedInstruction)),
    }
}

/// op1<18:16> of MSR (immediate).
pub const PROCESS_STATE_OP1: Field = Field { lowest_bit: 16, width: 3 };

/// CRm<11:8> of MSR (immediate): its bit 0 is the value a PSTATE control takes.
pub const PROCESS_STATE_CRM: Field = Field { lowest_bit: 8, width: 4 };

/// op2<7:5> of MSR (immediate).
pub const PROCESS_STATE_OP2: Field = Field { lowest_bit: 5, width: 3 };

/// The PSTATE control an MSR (immediate) word names: op1 3 with op2 1 SSBS, 2 DIT and 4 TCO; none for another.
pub open spec fn named_process_state_control(word: u32) -> Option<HeldRegister> {
    let (op1, op2) = (PROCESS_STATE_OP1.value(word), PROCESS_STATE_OP2.value(word));
    if op1 == 3 && op2 == 1 {
        Some(HeldRegister::SpeculativeStoreBypassSafe)
    } else if op1 == 3 && op2 == 2 {
        Some(HeldRegister::DataIndependentTiming)
    } else if op1 == 3 && op2 == 4 {
        Some(HeldRegister::TagCheckOverride)
    } else {
        None
    }
}

/// The bit of `Processor::process_state_controls` a PSTATE control is: SSBS<12>, DIT<24> and TCO<25>; zero for another
/// register.
pub open spec fn process_state_bit(register: HeldRegister) -> u64 {
    match register {
        HeldRegister::SpeculativeStoreBypassSafe => 1u64 << 12u64,
        HeldRegister::DataIndependentTiming => 1u64 << 24u64,
        HeldRegister::TagCheckOverride => 1u64 << 25u64,
        _ => 0,
    }
}

/// What an [MSR (immediate)](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MSR--immediate---Move-immediate-value-to-special-register-)
/// of the word does at EL0 on a chip with these choices, where its word holds none of CFINV's, XAFLAG's and AXFLAG's
/// fixed bits (those words decode as them): a PSTATE control takes CRm<0> as MSR (register) writes the control's bit
/// (`held_write`), undefined where the chip lacks the control's feature; DAIFSet and DAIFClr (op1 3, op2 6 and 7) are
/// trapped to EL1 with op0 0, op1 3, CRn 4, CRm, op2 and Rt, as SCTLR_EL1.UMA clear makes them; SVCR (op1 3, op2 3:
/// SMSTART and SMSTOP) is undefined without FEAT_SME, and with it no step is stated, as for MSR (register) of SVCR;
/// every other encoding, the PSTATE fields of EL1 among them, is undefined.
pub open spec fn process_state_write<L>(choices: SystemRegisterChoices, processor: Processor<L>, word: u32) -> Option<
    Result<Written, Exception>,
> {
    let (op1, op2, crm) = (PROCESS_STATE_OP1.value(word), PROCESS_STATE_OP2.value(word), PROCESS_STATE_CRM.value(word));
    match named_process_state_control(word) {
        Some(register) => if !has_held_register(register, choices) {
            Some(Err(Exception::UndefinedInstruction))
        } else {
            Some(
                Ok(
                    held_write(
                        register,
                        choices,
                        processor,
                        if crm % 2 == 1 {
                            process_state_bit(register)
                        } else {
                            0
                        },
                    ),
                ),
            )
        },
        None => if op1 == 3 && op2 == 3 && choices.scalable_matrix {
            None
        } else if op1 == 3 && (op2 == 6 || op2 == 7) {
            Some(
                Err(
                    Exception::SystemAccessTrapped(
                        SystemAccess {
                            op0: 0,
                            op1: 3,
                            crn: 4,
                            crm: crm as u8,
                            op2: op2 as u8,
                            rt: RT.value(word) as u8,
                            direction: AccessDirection::Write,
                        },
                    ),
                ),
            )
        } else {
            Some(Err(Exception::UndefinedInstruction))
        },
    }
}

/// Gives what an MSR (immediate) of the word does at EL0 on a chip with these choices, as `process_state_write` states.
pub fn to_process_state_write<L>(choices: SystemRegisterChoices, processor: &Processor<L>, word: u32) -> (written: Option<
    Result<Written, Exception>,
>)
    ensures
        written == process_state_write(choices, *processor, word),
{
    proof {
        PROCESS_STATE_OP1.lemma_value_below(word, 3);
        PROCESS_STATE_OP2.lemma_value_below(word, 3);
        PROCESS_STATE_CRM.lemma_value_below(word, 4);
        RT.lemma_value_below(word, 5);
        vstd::arithmetic::power2::lemma2_to64();
    }
    let (op1, op2, crm) = (PROCESS_STATE_OP1.read(word), PROCESS_STATE_OP2.read(word), PROCESS_STATE_CRM.read(word));
    // The planted bug takes no PSTATE control: each is undefined.
    let register = if crate::planted::is(728) {
        None
    } else if op1 == 3 && op2 == 1 {
        Some(HeldRegister::SpeculativeStoreBypassSafe)
    } else if op1 == 3 && op2 == 2 {
        Some(HeldRegister::DataIndependentTiming)
    } else if op1 == 3 && op2 == 4 {
        Some(HeldRegister::TagCheckOverride)
    } else {
        None
    };
    match register {
        Some(register) => {
            if !has_process_state_control(register, choices) {
                return Some(Err(Exception::UndefinedInstruction));
            }
            let bit: u64 = match register {
                HeldRegister::SpeculativeStoreBypassSafe => 1u64 << 12u64,
                HeldRegister::DataIndependentTiming => 1u64 << 24u64,
                _ => 1u64 << 25u64,
            };
            // The planted bug writes the control the opposite of CRm<0>.
            let set = (crm % 2 == 1) != crate::planted::is(4701);
            let written = to_held_write(register, choices, processor, if set { bit } else { 0 });
            // The planted bug clears SSBS with a write of DIT.
            match written {
                (flags, status, Some(SystemWrite::ProcessStateControls(controls))) if crate::planted::is(4704) && matches!(
                    register,
                    HeldRegister::DataIndependentTiming,
                ) => Some(Ok((flags, status, Some(SystemWrite::ProcessStateControls(controls & !(1u64 << 12u64)))))),
                _ => Some(Ok(written)),
            }
        },
        None => if op1 == 3 && op2 == 3 && choices.scalable_matrix {
            None
        // The planted bug makes DAIFSet and DAIFClr undefined, not trapped.
        } else if op1 == 3 && (op2 == 6 || op2 == 7) && !crate::planted::is(724) {
            Some(
                Err(
                    Exception::SystemAccessTrapped(
                        SystemAccess {
                            op0: 0,
                            op1: 3,
                            crn: 4,
                            crm: crm as u8,
                            op2: op2 as u8,
                            rt: RT.read(word) as u8,
                            direction: AccessDirection::Write,
                        },
                    ),
                ),
            )
        } else {
            Some(Err(Exception::UndefinedInstruction))
        },
    }
}

} // verus!

/// What a Neoverse V2 under KVM shows, MEASURED by the measured set's `system_registers` survey on a Graviton4: its
/// cache type and zero block size, the TPIDRRO_EL0 its guest holds, and FPCR's AHP, DN, FZ, RMode and FZ16 and FPSR's
/// N, Z, C, V, QC and cumulative flags; and the random number registers, MEASURED by the whole-set run; and TCO, which
/// KVM's guest cannot reach, MEASURED by the system family's check pass (PSTATE.TCO set before stays set after an MSR
/// that clears it and reads as zero); and the activity monitors' registers, SCXTNUM_EL0 and the ID registers' space,
/// which EL1 traps there; and no FEAT_SME, which the Neoverse V2 does not implement.
pub const NEOVERSE_V2_SYSTEM_REGISTERS: SystemRegisterChoices = SystemRegisterChoices {
    cache_type: 0xB444_C004,
    zero_block_size: 0x4,
    read_only_thread_id: 0x1DE7_EC7E_DBAD_C0DE,
    floating_point_control_bits: 0x07C8_0000,
    floating_point_status_bits: 0xF800_009F,
    random_number_registers: true,
    tag_check_override: false,
    speculative_store_bypass_safe: true,
    data_independent_timing: true,
    memory_tagging: true,
    activity_monitors: true,
    software_context_number: true,
    identification_trap: true,
    scalable_matrix: false,
};

/// Another chip's choices, every value different, so that each is told apart.
pub const OTHER_SYSTEM_REGISTERS: SystemRegisterChoices = SystemRegisterChoices {
    cache_type: 0,
    zero_block_size: 0,
    read_only_thread_id: 0,
    floating_point_control_bits: u64::MAX,
    floating_point_status_bits: u64::MAX,
    random_number_registers: false,
    tag_check_override: true,
    speculative_store_bypass_safe: false,
    data_independent_timing: false,
    memory_tagging: true,
    activity_monitors: false,
    software_context_number: false,
    identification_trap: false,
    scalable_matrix: true,
};

/// What a chip without FEAT_SSBS, FEAT_DIT, FEAT_MTE, FEAT_RNG, FEAT_FP16, FEAT_SME and AArch32 shows, as the translator presents it.
///
/// Its [CTR_EL0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CTR-EL0--Cache-Type-Register)
/// is unicorn's, its zero block 64 bytes, its TPIDRRO_EL0 zero as Linux leaves it for a 64-bit program; FPCR holds AHP,
/// DN, FZ and RMode, and FPSR QC and the cumulative flags; EL1 traps its activity monitors' registers, SCXTNUM_EL0 and
/// its ID registers' space as on the Neoverse V2.
pub const PRESENTED_SYSTEM_REGISTERS: SystemRegisterChoices = SystemRegisterChoices {
    cache_type: 0x8444_C004,
    zero_block_size: 0x4,
    read_only_thread_id: 0,
    floating_point_control_bits: 0x07C0_0000,
    floating_point_status_bits: 0x0800_009F,
    random_number_registers: false,
    tag_check_override: false,
    speculative_store_bypass_safe: false,
    data_independent_timing: false,
    memory_tagging: false,
    activity_monitors: true,
    software_context_number: true,
    identification_trap: true,
    scalable_matrix: false,
};

/// The register a completed MRS or MSR leaves undecided, and whether it leaves NZCV undecided: a read of a random number
/// register gives either a random value and NZCV clear, or zero and Z set where no random number came in time.
pub fn to_undecided_registers(
    word: u32,
    direction: AccessDirection,
    choices: SystemRegisterChoices,
) -> Option<(u32, bool)> {
    let random = direction == AccessDirection::Read
        && choices.random_number_registers
        && to_system_register_access(SYSTEM_REGISTER.read(word))
            == SystemRegisterAccess::RandomNumber;
    (random && !crate::planted::is(511)).then(|| (RT.read(word), true))
}

#[cfg(test)]
#[path = "system_register_tests.rs"]
mod tests;
