//! One guest instruction as a relation an executor can refine, the instruction fetch, the documented instructions whose
//! simulation is proven, the loads and stores with a chip's choices, and a step proven to be one guest instruction,
//! which the Simulator ends every instruction with.

use core::convert::Infallible;

use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use wcontainers_processor_architecture::{Assignment, Memory, apply_all, memory_of, receives};
use wcontainers_processor_architecture::{MemoryDelta, MemorySink, ProcessorArchitecture};

use crate::advanced_simd::AdvancedSimdOperation;
#[cfg(verus_keep_ghost)]
use crate::branch::{branch_effect, is_outside_lower};
use crate::branch::{is_outside_lower_addresses, simulate_branch};
#[cfg(verus_keep_ghost)]
use crate::cryptography::cryptography_effect;
use crate::cryptography::simulate_stated_cryptography;
#[cfg(verus_keep_ghost)]
use crate::documented::decoded_documented;
use crate::documented::{DocumentedOperation, to_documented_operation};
#[cfg(verus_keep_ghost)]
use crate::encoding::fixed_bits;
use crate::encoding::{FixedBits, IMM16, RN, RT};
use crate::floating_point::FloatingPointOperation;
#[cfg(verus_keep_ghost)]
use crate::floating_point::arithmetic::arithmetic_effect;
use crate::floating_point::arithmetic::simulate_stated_arithmetic;
#[cfg(verus_keep_ghost)]
use crate::floating_point::fixed::fixed_effect;
use crate::floating_point::fixed::simulate_stated_fixed;
#[cfg(verus_keep_ghost)]
use crate::floating_point::moves::move_effect;
use crate::floating_point::moves::simulate_stated_move;
use crate::floating_point::unrounded::simulate_stated_unrounded;
#[cfg(verus_keep_ghost)]
use crate::floating_point::unrounded::unrounded_effect;
use crate::integer::simulate_integer;
#[cfg(verus_keep_ghost)]
use crate::integer::{effect_applied, integer_effect};
use crate::listing::to_listed_encoding;
#[cfg(verus_keep_ghost)]
use crate::listing::{listed_operands, listed_preceding, listed_reserved};
use crate::load_store::{LoadStoreChoices, simulate_load_store, to_load_store_operation};
#[cfg(verus_keep_ghost)]
use crate::load_store::{
    RegisterView, decoded_load_store, is_accessed_byte, is_one_access,
    lemma_load_store_changes_only_accessed_bytes, lemma_load_store_fault_keeps_registers,
    lemma_receives_none, load_store_accessed, load_store_outcome, only_registers_changed,
    register_view,
};
use crate::memory::{read_byte, read_permission};
use crate::operand::RegisterThirtyOne;
#[cfg(verus_keep_ghost)]
use crate::pointer_authentication::pointer_authentication_effect;
use crate::pointer_authentication::simulate_pointer_authentication;
use crate::registers::write_register;
#[cfg(verus_keep_ghost)]
use crate::simd::copy::copy_effect;
use crate::simd::copy::simulate_stated_copy;
#[cfg(verus_keep_ghost)]
use crate::simd::floating_point::lanewise_effect;
use crate::simd::floating_point::simulate_stated_lanewise;
#[cfg(verus_keep_ghost)]
use crate::simd::polynomial::polynomial_effect;
use crate::simd::polynomial::simulate_stated_polynomial;
#[cfg(verus_keep_ghost)]
use crate::simd::rearrange::rearranged_effect;
use crate::simd::rearrange::simulate_stated_rearranged;
#[cfg(verus_keep_ghost)]
use crate::simd::shift::{saturating_shift_effect, shift_effect};
use crate::simd::shift::{simulate_stated_saturating_shift, simulate_stated_shift};
#[cfg(verus_keep_ghost)]
use crate::simd::vector_effect;
use crate::simd::widening::simulate_stated_widening;
#[cfg(verus_keep_ghost)]
use crate::simd::widening::widening_effect;
use crate::simd::{VectorOperation, simulate_stated_vector};
#[cfg(verus_keep_ghost)]
use crate::structure::{
    decoded_structure, lemma_decoded_structure_is_well_formed, structure_accessed,
    structure_outcome,
};
use crate::structure::{simulate_structure, to_structure_operation};
use crate::system_register::{
    SystemRegisterChoices, SystemWrite, to_process_state_write, to_system_register_read,
    to_system_register_write,
};
#[cfg(verus_keep_ghost)]
use crate::system_register::{process_state_write, system_register_read, system_register_write};
use crate::{
    AccessDirection, Exception, ExclusiveMonitor, FaultStatus, INSTRUCTION_SIZE, Instruction,
    InstructionFetch, Nzcv, PagePermission, Processor, WaitInstruction,
};

verus! {

/// The word an instruction fetch reads at the address, its four bytes in little-endian order.
pub open spec fn word_at(memory: Memory<PagePermission>, address: u64) -> u32 {
    (memory(address).0 as u32) | ((memory(address.wrapping_add(1)).0 as u32) << u8::BITS)
        | ((memory(address.wrapping_add(2)).0 as u32) << (2 * u8::BITS))
        | ((memory(address.wrapping_add(3)).0 as u32) << (3 * u8::BITS))
}

/// The Instruction Abort a fetch of the byte at the address raises where its permission forbids fetching it.
pub open spec fn fetch_fault(permission: PagePermission, address: u64) -> Option<Exception> {
    match permission {
        PagePermission::Mapped { instruction_fetch: InstructionFetch::Allowed, .. } => None,
        PagePermission::Mapped { instruction_fetch: InstructionFetch::Forbidden, .. } =>
            Some(Exception::InstructionAbort { status: FaultStatus::PermissionFaultLevel3, address }),
        PagePermission::Unmapped => Some(Exception::InstructionAbort { status: FaultStatus::TranslationFaultLevel3, address }),
    }
}

/// The fault of the first of the word's bytes from the offset on whose permission forbids fetching it. On a chip the
/// four share a page; a memory whose permissions change inside a word has each byte checked.
pub open spec fn word_fetch_fault(memory: Memory<PagePermission>, address: u64, offset: u64) -> Option<Exception>
    decreases INSTRUCTION_SIZE - offset,
{
    if offset >= INSTRUCTION_SIZE {
        None
    } else {
        let at = address.wrapping_add(offset);
        match fetch_fault(memory(at).1, at) {
            Some(exception) => Some(exception),
            None => word_fetch_fault(memory, address, (offset + 1) as u64),
        }
    }
}

/// The word at the address, or the exception its fetch raises: where the address is misaligned, outside the lower
/// addresses, or where a byte of the word is on a page that forbids fetching it. Arm's prioritization of synchronous
/// exceptions puts the PC alignment fault above every Instruction Abort: `AArch64.CheckPCAlignment` runs before the
/// fetch translates its address.
pub open spec fn fetched(memory: Memory<PagePermission>, address: u64) -> Result<u32, Exception> {
    if !address.is_multiple_of(INSTRUCTION_SIZE) {
        Err(Exception::ProgramCounterAlignmentFault { address })
    } else if is_outside_lower(address) {
        Err(Exception::InstructionAbort { status: FaultStatus::TranslationFaultLevel0, address })
    } else {
        match word_fetch_fault(memory, address, 0) {
            Some(exception) => Err(exception),
            None => Ok(word_at(memory, address)),
        }
    }
}

/// Gives the fault a fetch of a byte with the permission raises, as `fetch_fault` states.
pub fn to_fetch_fault(permission: PagePermission, address: u64) -> (fault: Option<Exception>)
    ensures
        fault == fetch_fault(permission, address),
{
    let status = match permission {
        PagePermission::Mapped { instruction_fetch: InstructionFetch::Allowed, .. } => return None,
        PagePermission::Mapped { instruction_fetch: InstructionFetch::Forbidden, .. } => FaultStatus::PermissionFaultLevel3,
        PagePermission::Unmapped => FaultStatus::TranslationFaultLevel3,
    };
    Some(Exception::InstructionAbort { status, address })
}

/// Reads the instruction's word, or faults where its address is misaligned or a page of its bytes forbids fetching it.
pub fn fetch<Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    memory: &[MemoryDelta<'_, Architecture>],
    address: u64,
) -> (word: Result<u32, Exception>)
    ensures
        word == fetched(memory_of(memory@), address),
{
    if !address.is_multiple_of(INSTRUCTION_SIZE) {
        return Err(Exception::ProgramCounterAlignmentFault { address });
    }
    if is_outside_lower_addresses(address) {
        let status = FaultStatus::TranslationFaultLevel0;
        return Err(Exception::InstructionAbort { status, address });
    }
    let mut offset: u64 = 0;
    while offset < INSTRUCTION_SIZE
        invariant
            offset <= INSTRUCTION_SIZE,
            address.is_multiple_of(INSTRUCTION_SIZE),
            !is_outside_lower(address),
            word_fetch_fault(memory_of(memory@), address, 0) == word_fetch_fault(memory_of(memory@), address, offset),
        decreases INSTRUCTION_SIZE - offset,
    {
        let at = address.wrapping_add(offset);
        if let Some(exception) = to_fetch_fault(read_permission(memory, at), at) {
            return Err(exception);
        }
        offset += 1;
    }
    // VERUS: no specification of `u32::from_le_bytes`, so the bytes are shifted into place.
    Ok((read_byte(memory, address) as u32)
        | ((read_byte(memory, address.wrapping_add(1)) as u32) << u8::BITS)
        | ((read_byte(memory, address.wrapping_add(2)) as u32) << (2 * u8::BITS))
        | ((read_byte(memory, address.wrapping_add(3)) as u32) << (3 * u8::BITS)))
}

/// What a documented instruction that completes does: the register it writes, as (number, value, what 31 names), the
/// flags it sets, where the next instruction is when it branches, whether it opens the exclusive monitor, the SIMD and
/// floating-point register it writes whole, as (number, value), FPSR after it where it writes FPSR, and what an MSR
/// (register) writes of FPCR, TPIDR_EL0 or the PSTATE controls.
pub struct StatedEffect {
    pub write: Option<(u32, u64, RegisterThirtyOne)>,
    pub flags: Option<Nzcv>,
    pub target: Option<u64>,
    pub opens_exclusive_monitor: bool,
    pub vector: Option<(u32, u128)>,
    pub status: Option<u64>,
    pub system: Option<SystemWrite>,
}

/// A load or store's step is not stated here: `stated_effect` is none for it, as no family of `decoded_documented`
/// gives its fixed bits an operation; its step is the load and store relation's.
pub proof fn lemma_load_store_states_no_effect<L>(instruction: Instruction<Infallible>, processor: Processor<L>, word: u32)
    requires
        decoded_load_store(fixed_bits(instruction)) is Some,
    ensures
        stated_effect(instruction, processor, word) is None,
{
    if !(instruction is MrsCtrEl0 || instruction is LevelSpecific) {
        crate::documented::lemma_load_store_is_undocumented(instruction);
    }
}

/// A decided load or store's step changes memory only inside the bytes its access reaches in the model
/// ([`load_store_step_accessed`]): its changes are none, or one value assignment from the access's location, of all its
/// bytes where it completes; so after them every address keeps its permission, and every address outside those bytes
/// holds what it held before, whatever its outcome.
pub proof fn lemma_load_store_step_changes_only_accessed_bytes<L>(
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    instruction: Instruction<Infallible>,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    word: u32,
    address: u64,
)
    ensures
        ({
            let effect = load_store_effect(decided, instruction, before, memory, word);
            match load_store_step_accessed(instruction, before, word) {
                Some((location, total)) => is_one_access(effect.2, location, total, effect.0 is Ok),
                None => effect.2.len() == 0,
            }
        }),
        apply_all(memory, load_store_effect(decided, instruction, before, memory, word).2)(address).1 == memory(address).1,
        (match load_store_step_accessed(instruction, before, word) {
            Some((location, total)) => !is_accessed_byte(location, total, address),
            None => true,
        }) ==> apply_all(memory, load_store_effect(decided, instruction, before, memory, word).2)(address) == memory(address),
{
    if is_structure(instruction) {
        crate::structure::lemma_structure_changes_only_accessed_bytes(
            before,
            memory,
            word,
            decoded_structure(fixed_bits(instruction))->Some_0,
            decided_choices(decided, fixed_bits(instruction), 0)->Some_0,
            address,
        );
    } else {
        lemma_load_store_changes_only_accessed_bytes(
            before,
            memory,
            word,
            listed_operands(instruction),
            decoded_load_store(fixed_bits(instruction))->Some_0,
            decided_choices(decided, fixed_bits(instruction), 0)->Some_0,
            address,
        );
    }
}

/// What the documented instruction does with this word, where its family's simulation is proven: integer, branch,
/// pointer authentication, the hints, barriers, SVC and what is undefined at EL0, the cryptography instructions
/// ([`cryptography_value`]), the Advanced SIMD instructions of `simd` ([`vector_effect`]), the scalar floating-point
/// moves, those that round nothing and the multiplies ([`floating_point_effect`]), the Advanced SIMD floating-point
/// instructions whose lanes take a scalar one's formula ([`lanewise_effect`]), which set FPSR, the saturating shifts by
/// an immediate ([`saturating_shift_effect`]), which set FPSR.QC, and the Advanced SIMD copies, modified immediates,
/// bytewise instructions, shifts by an immediate and PMULL ([`advanced_simd_effect`]); none for the others.
pub open spec fn stated_effect<L>(instruction: Instruction<Infallible>, processor: Processor<L>, word: u32)
    -> Option<Result<StatedEffect, Exception>>
{
    if instruction is MrsCtrEl0 || instruction is LevelSpecific {
        None
    } else {
        operation_effect(
            decoded_documented(fixed_bits(instruction)),
            instruction is Clrex,
            listed_operands(instruction),
            processor,
            word,
        )
    }
}

/// What the listed instruction does with this word on a chip that decides the system registers with `system`, where its
/// step is stated: its documented effect, an MRS's read of the register its word names into Rt (31 reads into
/// nothing), with the chip's choices ([`system_register_read`]), an MSR (register)'s write of Rt to it
/// ([`system_register_write`]), or an MSR (immediate)'s write of a PSTATE control ([`process_state_write`]); none for
/// an MRS or MSR where the chip decides no system register, and where its choices state no step.
pub open spec fn chip_effect<L>(
    system: Option<SystemRegisterChoices>,
    instruction: Instruction<Infallible>,
    processor: Processor<L>,
    word: u32,
) -> Option<Result<StatedEffect, Exception>> {
    match stated_effect(instruction, processor, word) {
        Some(effect) => Some(effect),
        None => if instruction is Mrs && system is Some {
            match system_register_read(system->Some_0, processor, word) {
                Some(Ok(value)) => Some(
                    Ok(
                        StatedEffect {
                            write: Some((RT.value(word) as u32, value, RegisterThirtyOne::ZeroRegister)),
                            flags: None,
                            target: None,
                            opens_exclusive_monitor: false,
                            vector: None,
                            status: None,
                            system: None,
                        },
                    ),
                ),
                Some(Err(exception)) => Some(Err(exception)),
                None => None,
            }
        } else if (instruction is MsrRegister || instruction is MsrImmediate) && system is Some {
            match if instruction is MsrRegister {
                system_register_write(system->Some_0, processor, word)
            } else {
                process_state_write(system->Some_0, processor, word)
            } {
                Some(Ok((flags, status, written))) => Some(
                    Ok(
                        StatedEffect {
                            write: None,
                            flags,
                            target: None,
                            opens_exclusive_monitor: false,
                            vector: None,
                            status,
                            system: written,
                        },
                    ),
                ),
                Some(Err(exception)) => Some(Err(exception)),
                None => None,
            }
        } else {
            None
        },
    }
}

/// What the documented operation does with this word and the instruction's listed operands, where its family's
/// simulation is proven; `clrex` where the instruction is CLREX.
pub open spec fn operation_effect<L>(
    operation: Option<DocumentedOperation>,
    clrex: bool,
    operands: Seq<crate::operand::Operand>,
    processor: Processor<L>,
    word: u32,
) -> Option<Result<StatedEffect, Exception>> {
    match operation {
        Some(DocumentedOperation::Integer(operation)) => Some(
            match integer_effect(processor, word, operands, operation) {
                Ok((write, flags)) => Ok(StatedEffect { write, flags, target: None, opens_exclusive_monitor: false, vector: None, status: None, system: None }),
                Err(exception) => Err(exception),
            },
        ),
        Some(DocumentedOperation::Branch(operation)) => Some(
            match branch_effect(processor, word, operands, operation) {
                Ok((write, target)) => Ok(StatedEffect { write, flags: None, target, opens_exclusive_monitor: false, vector: None, status: None, system: None }),
                Err(exception) => Err(exception),
            },
        ),
        Some(DocumentedOperation::PointerAuthentication(operation)) => Some(
            match pointer_authentication_effect(processor, word, operation) {
                Ok(write) => Ok(StatedEffect { write, flags: None, target: None, opens_exclusive_monitor: false, vector: None, status: None, system: None }),
                Err(exception) => Err(exception),
            },
        ),
        // CLREX only opens the exclusive monitor.
        Some(DocumentedOperation::NoOperation) => Some(Ok(StatedEffect {
            write: None,
            flags: None,
            target: None,
            opens_exclusive_monitor: clrex,
            vector: None,
            status: None,
            system: None,
        })),
        Some(DocumentedOperation::Cryptography(operation)) => Some(Ok(StatedEffect {
            write: None,
            flags: None,
            target: None,
            opens_exclusive_monitor: false,
            vector: Some(cryptography_effect(processor, word, operation)),
            status: None,
            system: None,
        })),
        Some(DocumentedOperation::Vector(operation)) => Some(
            match vector_effect(processor, word, operands, operation) {
                Some(vector) => Ok(StatedEffect { write: None, flags: None, target: None, opens_exclusive_monitor: false, vector, status: None, system: None }),
                None => Err(Exception::UndefinedInstruction),
            },
        ),
        Some(DocumentedOperation::FloatingPoint(operation)) => floating_point_effect(processor, word, operands, operation),
        Some(DocumentedOperation::AdvancedSimd(operation)) => match lanewise_effect(processor, word, operation) {
            Some(None) => Some(Err(Exception::UndefinedInstruction)),
            Some(Some(None)) => None,
            Some(Some(Some((vector, status)))) => Some(
                Ok(StatedEffect { write: None, flags: None, target: None, opens_exclusive_monitor: false, vector: Some(vector), status: Some(status), system: None }),
            ),
            None => match saturating_shift_effect(processor, word, operation) {
                Some(None) => Some(Err(Exception::UndefinedInstruction)),
                Some(Some((number, value, status))) => Some(
                    Ok(StatedEffect { write: None, flags: None, target: None, opens_exclusive_monitor: false, vector: Some((number, value)), status: Some(status), system: None }),
                ),
                None => match advanced_simd_effect(processor, word, operation) {
                    None => None,
                    Some(Some((write, vector))) => Some(
                        Ok(StatedEffect { write, flags: None, target: None, opens_exclusive_monitor: false, vector, status: None, system: None }),
                    ),
                    Some(None) => Some(Err(Exception::UndefinedInstruction)),
                },
            },
        },
        Some(DocumentedOperation::Undefined) => Some(Err(Exception::UndefinedInstruction)),
        Some(DocumentedOperation::SupervisorCall) => Some(Err(Exception::SupervisorCall { immediate: IMM16.value(word) as u16 })),
        _ => None,
    }
}

/// What a scalar floating-point instruction does with the word and its listed operands, where its step is stated: a move
/// ([`move_effect`]), one that rounds nothing ([`unrounded_effect`]), which may set the flags and FPSR, one that rounds
/// into a SIMD and floating-point register ([`arithmetic_effect`]), which sets FPSR, or a conversion into a
/// general-purpose register ([`fixed_effect`]), which sets FPSR.
pub open spec fn floating_point_effect<L>(
    processor: Processor<L>,
    word: u32,
    operands: Seq<crate::operand::Operand>,
    operation: FloatingPointOperation,
) -> Option<Result<StatedEffect, Exception>> {
    match move_effect(processor, word, operands, operation) {
        Some(Some((write, vector))) => Some(
            Ok(StatedEffect { write, flags: None, target: None, opens_exclusive_monitor: false, vector, status: None, system: None }),
        ),
        Some(None) => Some(Err(Exception::UndefinedInstruction)),
        None => match unrounded_effect(processor, word, operation) {
            Some(None) => Some(Err(Exception::UndefinedInstruction)),
            Some(Some(Some((flags, vector, status)))) => Some(
                Ok(StatedEffect { write: None, flags, target: None, opens_exclusive_monitor: false, vector, status: Some(status), system: None }),
            ),
            Some(Some(None)) => None,
            None => match arithmetic_effect(processor, word, operation) {
                Some(Some(None)) => None,
                None => match fixed_effect(processor, word, operation) {
                    None | Some(Some(None)) => None,
                    Some(None) => Some(Err(Exception::UndefinedInstruction)),
                    Some(Some(Some(((number, value), status)))) => Some(
                        Ok(
                            StatedEffect {
                                write: Some((number, value, RegisterThirtyOne::ZeroRegister)),
                                flags: None,
                                target: None,
                                opens_exclusive_monitor: false,
                                vector: None,
                                status: Some(status),
                                system: None,
                            },
                        ),
                    ),
                },
                Some(None) => Some(Err(Exception::UndefinedInstruction)),
                Some(Some(Some((vector, status)))) => Some(
                    Ok(
                        StatedEffect {
                            write: None,
                            flags: None,
                            target: None,
                            opens_exclusive_monitor: false,
                            vector: Some(vector),
                            status: Some(status),
                            system: None,
                        },
                    ),
                ),
            },
        },
    }
}

/// What an Advanced SIMD instruction of `simd::copy`, `simd::rearrange`, `simd::shift`, `simd::polynomial` or `simd::widening` does with the word: the general-purpose
/// register and the SIMD and floating-point register it writes, each where it writes one; none inside (UNDEFINED) where
/// its decode ends so; none for any other Advanced SIMD operation.
pub open spec fn advanced_simd_effect<L>(processor: Processor<L>, word: u32, operation: AdvancedSimdOperation) -> Option<
    Option<(Option<(u32, u64, RegisterThirtyOne)>, Option<(u32, u128)>)>,
> {
    match copy_effect(processor, word, operation) {
        Some(effect) => Some(effect),
        None => match rearranged_effect(processor, word, operation) {
            Some(Some(vector)) => Some(Some((None, Some(vector)))),
            Some(None) => Some(None),
            None => match shift_effect(processor, word, operation) {
                Some(Some(vector)) => Some(Some((None, Some(vector)))),
                Some(None) => Some(None),
                None => match polynomial_effect(processor, word, operation) {
                    Some(Some(vector)) => Some(Some((None, Some(vector)))),
                    Some(None) => Some(None),
                    None => match widening_effect(processor, word, operation) {
                        Some(Some(vector)) => Some(Some((None, Some(vector)))),
                        Some(None) => Some(None),
                        None => None,
                    },
                },
            },
        },
    }
}

/// Whether the outcome and the processor after it are those the stated effect gives: none, changing nothing, where
/// none is stated; the exception, changing nothing; or the effect applied, with where the next instruction is when it
/// branches.
pub open spec fn is_stated_outcome<L>(
    effect: Option<Result<StatedEffect, Exception>>,
    before: Processor<L>,
    after: Processor<L>,
    outcome: Option<Result<Option<u64>, Exception>>,
) -> bool {
    match effect {
        None => outcome is None && after == before,
        Some(Err(exception)) => outcome == Some(Err::<Option<u64>, Exception>(exception)) && after == before,
        Some(Ok(effect)) => outcome == Some(Ok::<Option<u64>, Exception>(effect.target))
            && stated_applied(monitor_set(before, effect), effect, after),
    }
}

/// The processor before the instruction's register and flag writes: its exclusive monitor opened where the effect
/// opens it.
pub open spec fn monitor_set<L>(processor: Processor<L>, effect: StatedEffect) -> Processor<L> {
    if effect.opens_exclusive_monitor {
        Processor { exclusive_monitor: ExclusiveMonitor::Open, ..processor }
    } else {
        processor
    }
}

/// Whether `after` is `before` with the effect's register writes, flags, SIMD and floating-point register write, FPSR,
/// and FPCR, TPIDR_EL0 or PSTATE controls.
pub open spec fn stated_applied<L>(before: Processor<L>, effect: StatedEffect, after: Processor<L>) -> bool {
    &&& after.vector_registers@ == match effect.vector {
        Some((number, value)) => before.vector_registers@.update(number as int, value),
        None => before.vector_registers@,
    }
    &&& effect_applied(
        Processor {
            vector_registers: after.vector_registers,
            floating_point_status: match effect.status {
                Some(status) => status,
                None => before.floating_point_status,
            },
            floating_point_control: match effect.system {
                Some(SystemWrite::Control(control)) => control,
                _ => before.floating_point_control,
            },
            software_thread_id: match effect.system {
                Some(SystemWrite::ThreadId(thread_id)) => thread_id,
                _ => before.software_thread_id,
            },
            process_state_controls: match effect.system {
                Some(SystemWrite::ProcessStateControls(controls)) => controls,
                _ => before.process_state_controls,
            },
            ..before
        },
        after,
        effect.write,
        effect.flags,
    )
}

/// Applies the documented instruction encoded in the word where its family's simulation is proven, and gives where the
/// next instruction is when it branches; changes nothing when it returns an exception or none.
pub fn simulate_stated<LevelSpecific>(
    instruction: Instruction<Infallible>,
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (outcome: Option<Result<Option<u64>, Exception>>)
    ensures
        is_stated_outcome(stated_effect(instruction, *old(processor), word), *old(processor), *final(processor), outcome),
{
    // The encoding's terms are passed on whole: their definitions are left closed, so a wrong argument fails here.
    hide(fixed_bits);
    hide(decoded_documented);
    hide(listed_operands);
    let encoding = to_listed_encoding(instruction)?;
    simulate_operation(instruction, to_documented_operation(instruction), encoding.operands, processor, word)
}

/// Applies the listed instruction encoded in the word on a chip that decides the system registers with `system`, where
/// [`chip_effect`] states its step; changes nothing when it returns an exception or none.
fn simulate_chip<LevelSpecific>(
    system: Option<SystemRegisterChoices>,
    instruction: Instruction<Infallible>,
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (outcome: Option<Result<Option<u64>, Exception>>)
    ensures
        is_stated_outcome(chip_effect(system, instruction, *old(processor), word), *old(processor), *final(processor), outcome),
{
    if let Some(outcome) = simulate_stated(instruction, processor, word) {
        return Some(outcome);
    }
    let choices = system?;
    if matches!(instruction, Instruction::MsrRegister | Instruction::MsrImmediate) {
        let written = if matches!(instruction, Instruction::MsrRegister) {
            to_system_register_write(choices, processor, word)
        } else {
            to_process_state_write(choices, processor, word)
        };
        return match written {
            None => None,
            Some(Err(exception)) => Some(Err(exception)),
            Some(Ok((flags, status, written))) => {
                if let Some(flags) = flags {
                    processor.condition_flags = flags;
                }
                if let Some(status) = status {
                    processor.floating_point_status = status;
                }
                match written {
                    Some(SystemWrite::Control(control)) => processor.floating_point_control = control,
                    Some(SystemWrite::ThreadId(thread_id)) => processor.software_thread_id = thread_id,
                    Some(SystemWrite::ProcessStateControls(controls)) => processor.process_state_controls = controls,
                    None => {},
                }
                Some(Ok(None))
            },
        };
    }
    if !matches!(instruction, Instruction::Mrs) {
        return None;
    }
    match to_system_register_read(choices, processor, word) {
        None => None,
        Some(Err(exception)) => Some(Err(exception)),
        Some(Ok(value)) => {
            write_register(processor, RT.read(word), value, RegisterThirtyOne::ZeroRegister);
            Some(Ok(None))
        },
    }
}

/// The documented operation applied: each family is one call whose postcondition states that family's part of
/// [`operation_effect`], so a wrong outcome fails there, and the operations are matched apart from the encodings, so a
/// wrong arm fails here.
#[verifier::spinoff_prover]
fn simulate_operation<LevelSpecific>(
    instruction: Instruction<Infallible>,
    operation: Option<DocumentedOperation>,
    operands: &[crate::operand::Operand],
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (outcome: Option<Result<Option<u64>, Exception>>)
    ensures
        is_stated_outcome(
            operation_effect(operation, instruction is Clrex, operands@, *old(processor), word),
            *old(processor),
            *final(processor),
            outcome,
        ),
{
    match operation {
        Some(DocumentedOperation::Integer(operation)) => Some(simulate_integer_outcome(processor, word, operands, operation)),
        Some(DocumentedOperation::Branch(operation)) => Some(simulate_branch(processor, word, operands, operation)),
        Some(DocumentedOperation::PointerAuthentication(operation)) => Some(
            simulate_pointer_authentication_outcome(processor, word, operation),
        ),
        Some(DocumentedOperation::NoOperation) => Some(simulate_no_operation(instruction, processor, word)),
        Some(DocumentedOperation::Undefined) => Some(simulate_undefined(word)),
        Some(DocumentedOperation::SupervisorCall) => Some(simulate_supervisor_call(word)),
        Some(DocumentedOperation::Cryptography(operation)) => Some(simulate_cryptography_outcome(processor, word, operation)),
        Some(DocumentedOperation::Vector(operation)) => Some(simulate_vector_outcome(processor, word, operands, operation)),
        Some(DocumentedOperation::FloatingPoint(operation)) => simulate_floating_point_outcome(processor, word, operands, operation),
        Some(DocumentedOperation::AdvancedSimd(operation)) => match simulate_stated_lanewise(processor, word, operation) {
            Some(true) => Some(Ok(None)),
            Some(false) => Some(Err(Exception::UndefinedInstruction)),
            None => match simulate_stated_saturating_shift(processor, word, operation) {
                Some(true) => Some(Ok(None)),
                Some(false) => Some(Err(Exception::UndefinedInstruction)),
                None => simulate_advanced_simd_outcome(processor, word, operation),
            },
        },
        _ => None,
    }
}

/// An integer instruction: its writes and flags applied, and no branch.
fn simulate_integer_outcome<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operands: &[crate::operand::Operand],
    operation: crate::integer::IntegerOperation,
) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        match integer_effect(*old(processor), word, operands@, operation) {
            Err(exception) => outcome == Err::<Option<u64>, Exception>(exception) && *final(processor) == *old(processor),
            Ok((write, flags)) => outcome == Ok::<Option<u64>, Exception>(None)
                && effect_applied(*old(processor), *final(processor), write, flags),
        },
{
    match simulate_integer(processor, word, operands, operation) {
        Ok(()) => Ok(None),
        Err(exception) => Err(exception),
    }
}

/// A pointer authentication instruction: its write applied, and no branch.
fn simulate_pointer_authentication_outcome<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: crate::pointer_authentication::PointerAuthenticationOperation,
) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        match pointer_authentication_effect(*old(processor), word, operation) {
            Err(exception) => outcome == Err::<Option<u64>, Exception>(exception) && *final(processor) == *old(processor),
            Ok(write) => outcome == Ok::<Option<u64>, Exception>(None)
                && effect_applied(*old(processor), *final(processor), write, None),
        },
{
    match simulate_pointer_authentication(processor, word, operation) {
        Ok(()) => Ok(None),
        Err(exception) => Err(exception),
    }
}

/// SVC: the exception with the word's 16-bit immediate.
fn simulate_supervisor_call(word: u32) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        outcome == Err::<Option<u64>, Exception>(Exception::SupervisorCall { immediate: IMM16.value(word) as u16 }),
{
    Err(Exception::SupervisorCall { immediate: IMM16.read(word) as u16 })
}

/// A cryptography instruction: Vd written whole, and no branch.
fn simulate_cryptography_outcome<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: crate::cryptography::CryptographyOperation,
) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        ({
            let (number, value) = cryptography_effect(*old(processor), word, operation);
            &&& outcome == Ok::<Option<u64>, Exception>(None)
            &&& final(processor).vector_registers@ == old(processor).vector_registers@.update(number as int, value)
            &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
        }),
{
    simulate_stated_cryptography(processor, word, operation);
    Ok(None)
}

/// An Advanced SIMD instruction of `simd`: Vd written whole where it names one, and no branch.
fn simulate_vector_outcome<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operands: &[crate::operand::Operand],
    operation: VectorOperation,
) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        match vector_effect(*old(processor), word, operands@, operation) {
            None => outcome == Err::<Option<u64>, Exception>(Exception::UndefinedInstruction) && *final(processor) == *old(processor),
            Some(vector) => {
                &&& outcome == Ok::<Option<u64>, Exception>(None)
                &&& final(processor).vector_registers@ == match vector {
                    Some((number, value)) => old(processor).vector_registers@.update(number as int, value),
                    None => old(processor).vector_registers@,
                }
                &&& *final(processor) == (Processor { vector_registers: final(processor).vector_registers, ..*old(processor) })
            },
        },
{
    if simulate_stated_vector(processor, word, operands, operation) {
        Ok(None)
    } else {
        Err(Exception::UndefinedInstruction)
    }
}

/// A scalar floating-point instruction whose step is stated: its register, flags and FPSR written, and no branch; none,
/// changing nothing, for every other floating-point operation.
fn simulate_floating_point_outcome<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operands: &[crate::operand::Operand],
    operation: FloatingPointOperation,
) -> (outcome: Option<Result<Option<u64>, Exception>>)
    ensures
        is_stated_outcome(floating_point_effect(*old(processor), word, operands@, operation), *old(processor), *final(processor), outcome),
{
    match simulate_stated_move(processor, word, operands, operation) {
        Some(true) => Some(Ok(None)),
        Some(false) => Some(Err(Exception::UndefinedInstruction)),
        None => match simulate_stated_unrounded(processor, word, operation) {
            Some(true) => Some(Ok(None)),
            Some(false) => Some(Err(Exception::UndefinedInstruction)),
            None => match simulate_stated_arithmetic(processor, word, operation) {
                None => match simulate_stated_fixed(processor, word, operation) {
                    None => None,
                    Some(None) => Some(Err(Exception::UndefinedInstruction)),
                    Some(Some(((number, value), status))) => {
                        write_register(processor, number, value, RegisterThirtyOne::ZeroRegister);
                        processor.floating_point_status = status;
                        Some(Ok(None))
                    },
                },
                Some(true) => Some(Ok(None)),
                Some(false) => Some(Err(Exception::UndefinedInstruction)),
            },
        },
    }
}

/// An Advanced SIMD copy, modified immediate or bytewise instruction: its register written, and no branch; none,
/// changing nothing, for every other Advanced SIMD operation.
fn simulate_advanced_simd_outcome<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: AdvancedSimdOperation,
) -> (outcome: Option<Result<Option<u64>, Exception>>)
    ensures
        match advanced_simd_effect(*old(processor), word, operation) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(None) => outcome == Some(Err::<Option<u64>, Exception>(Exception::UndefinedInstruction))
                && *final(processor) == *old(processor),
            Some(Some((write, vector))) => {
                let effect = StatedEffect { write, flags: None, target: None, opens_exclusive_monitor: false, vector, status: None, system: None };
                outcome == Some(Ok::<Option<u64>, Exception>(None)) && stated_applied(*old(processor), effect, *final(processor))
            },
        },
{
    match simulate_stated_copy(processor, word, operation) {
        Some(true) => Some(Ok(None)),
        Some(false) => Some(Err(Exception::UndefinedInstruction)),
        None => match simulate_stated_rearranged(processor, word, operation) {
            Some(true) => Some(Ok(None)),
            Some(false) => Some(Err(Exception::UndefinedInstruction)),
            None => match simulate_stated_shift(processor, word, operation) {
                None => match simulate_stated_polynomial(processor, word, operation) {
                    None => match simulate_stated_widening(processor, word, operation) {
                        None => None,
                        Some(true) => Some(Ok(None)),
                        Some(false) => Some(Err(Exception::UndefinedInstruction)),
                    },
                    Some(true) => Some(Ok(None)),
                    Some(false) => Some(Err(Exception::UndefinedInstruction)),
                },
                Some(true) => Some(Ok(None)),
                Some(false) => Some(Err(Exception::UndefinedInstruction)),
            },
        },
    }
}

/// A hint or barrier: CLREX opens the exclusive monitor, every other one changes nothing a single instruction's state
/// shows.
fn simulate_no_operation<LevelSpecific>(
    instruction: Instruction<Infallible>,
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        outcome == Ok::<Option<u64>, Exception>(None),
        *final(processor) == if instruction is Clrex {
            Processor { exclusive_monitor: ExclusiveMonitor::Open, ..*old(processor) }
        } else {
            *old(processor)
        },
{
    if crate::planted::is(257) {
        return Err(Exception::UndefinedInstruction);
    }
    if crate::planted::is(260) {
        return Err(Exception::WaitTrapped(WaitInstruction::WaitForEvent));
    }
    const X16: usize = 16;
    if matches!(instruction, Instruction::Clrex) {
        processor.exclusive_monitor = ExclusiveMonitor::Open;
    }
    if crate::planted::is(32) && matches!(instruction, Instruction::Chkfeat) {
        processor.general_purpose_registers[X16] &= !1;
    }
    if crate::planted::is(59) && matches!(instruction, Instruction::Rprfm) {
        let base = crate::registers::read_register(processor, RN.read(word), RegisterThirtyOne::StackPointer);
        if is_outside_lower_addresses(base) {
            return Err(Exception::DataAbort {
                status: FaultStatus::TranslationFaultLevel0,
                access: AccessDirection::Read,
                address: base,
            });
        }
    }
    Ok(None)
}

/// An instruction undefined at EL0 whatever its operands.
fn simulate_undefined(word: u32) -> (outcome: Result<Option<u64>, Exception>)
    ensures
        outcome == Err::<Option<u64>, Exception>(Exception::UndefinedInstruction),
{
    if crate::planted::is(254) {
        return Err(Exception::SupervisorCall { immediate: IMM16.read(word) as u16 });
    }
    if crate::planted::is(255) || crate::planted::is(258) {
        return Ok(None);
    }
    if crate::planted::is(432) {
        return Err(Exception::Breakpoint { comment: IMM16.read(word) as u16 });
    }
    Err(Exception::UndefinedInstruction)
}

/// Whether the word is an encoding of the listed instruction by Arm's decode: it holds the instruction's fixed bits,
/// and those of no listed instruction that takes precedence over it (one whose encoding lies inside its own).
pub open spec fn decodes_as(word: u32, instruction: Instruction<Infallible>) -> bool {
    &&& !(instruction is MrsCtrEl0)
    &&& word & fixed_bits(instruction).mask == fixed_bits(instruction).value
    &&& !matches_any(listed_preceding(instruction), word)
}

/// Whether the word matches one of the patterns.
pub open spec fn matches_any(patterns: Seq<FixedBits>, word: u32) -> bool {
    exists|index: int| 0 <= index < patterns.len() && word & #[trigger] patterns[index].mask == patterns[index].value
}

/// The processor once the instruction raised the exception: SVC returns to the next instruction, every other exception
/// to its own.
pub open spec fn raised<L>(processor: Processor<L>, exception: Exception) -> Processor<L> {
    Processor {
        program_counter: if exception is SupervisorCall {
            processor.program_counter.wrapping_add(INSTRUCTION_SIZE)
        } else {
            processor.program_counter
        },
        exception: Some(exception),
        ..processor
    }
}

/// The processor once its instruction completed: at the branch target, or at the next instruction, with no exception.
pub open spec fn finished<L>(processor: Processor<L>, target: Option<u64>) -> Processor<L> {
    Processor {
        program_counter: match target {
            Some(target) => target,
            None => processor.program_counter.wrapping_add(INSTRUCTION_SIZE),
        },
        exception: None,
        ..processor
    }
}

/// The processor once the instruction completed, before its register and flag writes: at the branch target, or at the
/// next instruction, with no exception and its exclusive monitor as the effect leaves it.
pub open spec fn completed<L>(processor: Processor<L>, effect: StatedEffect) -> Processor<L> {
    finished(monitor_set(processor, effect), effect.target)
}

/// The [hint space](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/HINT--Hint-instruction-),
/// whose encodings a chip without their feature executes as HINT, changing nothing.
pub const HINT_SPACE: FixedBits = FixedBits { mask: 0xFFFF_F01F, value: 0xD503_201F };

/// Whether a chip lacks the word of the encoding with these fixed bits: its features leave out every encoding of
/// `lacking`, named by its fixed bits, and it has every other. An entry names a whole listed encoding, or a form inside
/// one that an optional feature adds (FEAT_PMULL's PMULL of doublewords), which the word holds.
pub open spec fn lacks(lacking: Seq<FixedBits>, fixed: FixedBits, word: u32) -> bool {
    exists|index: int| 0 <= index < lacking.len() && #[trigger] is_lacked_in(lacking[index], fixed, word)
}

/// Whether the lacked entry is the encoding with these fixed bits, or a form inside it (its fixed bits include the
/// encoding's) that the word holds.
pub open spec fn is_lacked_in(lacked: FixedBits, fixed: FixedBits, word: u32) -> bool {
    lacked == fixed || (lacked.mask & fixed.mask == fixed.mask && lacked.value & fixed.mask == fixed.value && word
        & lacked.mask == lacked.value)
}

/// Whether a chip that lacks the instruction, whose encoding has these fixed bits, executes it as a hint that changes
/// nothing: an encoding inside the hint space, or RPRFM, a PRFM of an operation PRFM leaves unallocated.
pub open spec fn is_hint_without_feature(instruction: Instruction<Infallible>, fixed: FixedBits) -> bool {
    instruction is Rprfm || (fixed.mask & HINT_SPACE.mask == HINT_SPACE.mask && fixed.value & HINT_SPACE.mask == HINT_SPACE.value)
}

/// The choices of the first entry from the index on whose fixed bits are these: the choices a chip makes in the cases
/// the manual leaves open of the load or store with these fixed bits; none where no entry names them.
pub open spec fn decided_choices(decided: Seq<(FixedBits, LoadStoreChoices)>, fixed: FixedBits, index: int) -> Option<
    LoadStoreChoices,
>
    decreases decided.len() - index,
{
    if index < 0 || index >= decided.len() {
        None
    } else if decided[index].0 == fixed {
        Some(decided[index].1)
    } else {
        decided_choices(decided, fixed, index + 1)
    }
}

/// Whether the instruction is a load or store, of registers or of structures, whose open cases the chip decides with the
/// choices of `decided`.
pub open spec fn is_decided_load_store(decided: Seq<(FixedBits, LoadStoreChoices)>, instruction: Instruction<Infallible>) -> bool {
    &&& (decoded_load_store(fixed_bits(instruction)) is Some || decoded_structure(fixed_bits(instruction)) is Some)
    &&& decided_choices(decided, fixed_bits(instruction), 0) is Some
}

/// Whether the instruction is a structure load or store ([`decoded_structure`]), no load or store of registers.
pub open spec fn is_structure(instruction: Instruction<Infallible>) -> bool {
    decoded_load_store(fixed_bits(instruction)) is None && decoded_structure(fixed_bits(instruction)) is Some
}

/// What the load or store does with the word from the processor and memory, with the chip's choices of `decided`: its
/// outcome, the registers after it, and its changes to memory, as its Arm pseudocode gives them from its listed operands,
/// or for a structure load or store from its word ([`structure_outcome`]).
pub open spec fn load_store_effect<L>(
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    instruction: Instruction<Infallible>,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    word: u32,
) -> (Result<(), Exception>, RegisterView, Seq<Assignment<PagePermission>>)
    recommends
        is_decided_load_store(decided, instruction),
{
    if is_structure(instruction) {
        structure_outcome(
            before,
            memory,
            word,
            decoded_structure(fixed_bits(instruction))->Some_0,
            decided_choices(decided, fixed_bits(instruction), 0)->Some_0,
        )
    } else {
        load_store_outcome(
            before,
            memory,
            word,
            listed_operands(instruction),
            decoded_load_store(fixed_bits(instruction))->Some_0,
            decided_choices(decided, fixed_bits(instruction), 0)->Some_0,
        )
    }
}

/// Where the load or store's access goes in the model and how many bytes it moves ([`load_store_accessed`], or
/// [`structure_accessed`] for a structure load or store); none where an operand is UNDEFINED.
pub open spec fn load_store_step_accessed<L>(instruction: Instruction<Infallible>, before: Processor<L>, word: u32) -> Option<
    (u64, nat),
> {
    if is_structure(instruction) {
        Some(structure_accessed(before, word, decoded_structure(fixed_bits(instruction))->Some_0.form))
    } else {
        load_store_accessed(before, word, listed_operands(instruction), decoded_load_store(fixed_bits(instruction))->Some_0)
    }
}

/// Whether the processor and memory go from `before` to `after` by the load or store's effect: the memory with its
/// changes, which a store across a fault makes before its exception too; the exception raised, changing no register; or
/// the registers of its effect, and the next instruction.
pub open spec fn is_loaded_or_stored<L>(
    effect: (Result<(), Exception>, RegisterView, Seq<Assignment<PagePermission>>),
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
) -> bool {
    &&& after_memory == apply_all(memory, effect.2)
    &&& match effect.0 {
        Err(exception) => after == raised(before, exception),
        Ok(()) => register_view(after) == effect.1 && only_registers_changed(finished(before, None), after),
    }
}

/// Whether the processor and memory go from `before` to `after` by the listed instruction applied to the word, on a chip
/// that lacks the encodings of `lacking` and decides the open cases of the loads and stores of `decided`: where the chip
/// lacks it, a hint that changes nothing or undefined; else undefined where the word holds an operand value the list
/// marks unallocated; else its stated effect, or a decided load or store's effect; false where none is stated. Only a
/// load or store changes memory.
#[verifier::opaque]
pub open spec fn is_applied<L>(
    lacking: Seq<FixedBits>,
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    system: Option<SystemRegisterChoices>,
    instruction: Instruction<Infallible>,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    word: u32,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
) -> bool {
    if lacks(lacking, fixed_bits(instruction), word) {
        &&& after_memory == memory
        &&& if is_hint_without_feature(instruction, fixed_bits(instruction)) {
            after == finished(before, None)
        } else {
            after == raised(before, Exception::UndefinedInstruction)
        }
    } else if matches_any(listed_reserved(instruction), word) {
        after_memory == memory && after == raised(before, Exception::UndefinedInstruction)
    } else {
        match chip_effect(system, instruction, before, word) {
            Some(Err(exception)) => after_memory == memory && after == raised(before, exception),
            Some(Ok(effect)) => after_memory == memory && stated_applied(completed(before, effect), effect, after),
            None => is_decided_load_store(decided, instruction) && is_loaded_or_stored(
                load_store_effect(decided, instruction, before, memory, word),
                before,
                memory,
                after,
                after_memory,
            ),
        }
    }
}

/// ONE GUEST INSTRUCTION: the processor and memory go from `before` to `after` by fetching the word at the program
/// counter and applying a listed instruction it decodes as, on a chip that lacks the encodings of `lacking` and decides
/// the open cases of the loads and stores of `decided`, or by raising the exception the fetch raises, changing no memory.
/// Only stated instructions take a step.
pub open spec fn is_guest_step<L>(
    lacking: Seq<FixedBits>,
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    system: Option<SystemRegisterChoices>,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
) -> bool {
    match fetched(memory, before.program_counter) {
        Err(exception) => after == raised(before, exception) && after_memory == memory,
        Ok(word) => is_decoded_step(lacking, decided, system, word, before, memory, after, after_memory),
    }
}

/// Whether the processor and memory go from `before` to `after` by a listed instruction the word decodes as, on a chip
/// that lacks the encodings of `lacking` and decides the open cases of the loads and stores of `decided`.
pub open spec fn is_decoded_step<L>(
    lacking: Seq<FixedBits>,
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    system: Option<SystemRegisterChoices>,
    word: u32,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
) -> bool {
    exists|instruction: Instruction<Infallible>| #[trigger] decodes_as(word, instruction)
        && is_applied(lacking, decided, system, instruction, before, memory, word, after, after_memory)
}

/// Whether the relation states the listed instruction's step on the word, on a chip that lacks the encodings of
/// `lacking` and decides the open cases of the loads and stores of `decided`: where the chip lacks it, where the word
/// holds an operand value the list marks unallocated, where the instruction's effect is stated, or where it is a load or
/// store the chip decides.
pub open spec fn is_stated<L>(
    lacking: Seq<FixedBits>,
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    system: Option<SystemRegisterChoices>,
    instruction: Instruction<Infallible>,
    before: Processor<L>,
    word: u32,
) -> bool {
    &&& !(instruction is MrsCtrEl0)
    &&& !(instruction is LevelSpecific)
    &&& (lacks(lacking, fixed_bits(instruction), word) || matches_any(listed_reserved(instruction), word)
        || chip_effect(system, instruction, before, word) is Some || is_decided_load_store(decided, instruction))
}

/// The first instruction of the table from the index on that the word decodes as.
pub open spec fn first_decoded(table: Seq<Instruction<Infallible>>, word: u32, index: int) -> Option<Instruction<Infallible>>
    decreases table.len() - index,
{
    if index < 0 || index >= table.len() {
        None
    } else if decodes_as(word, table[index]) && !(table[index] is LevelSpecific) {
        Some(table[index])
    } else {
        first_decoded(table, word, index + 1)
    }
}

/// Whether the relation states the step of the first instruction of the table the word decodes as, on a chip that lacks
/// the encodings of `lacking` and decides the open cases of the loads and stores of `decided`.
pub open spec fn is_stated_in<L>(
    lacking: Seq<FixedBits>,
    decided: Seq<(FixedBits, LoadStoreChoices)>,
    system: Option<SystemRegisterChoices>,
    table: Seq<Instruction<Infallible>>,
    word: u32,
    before: Processor<L>,
) -> bool {
    match first_decoded(table, word, 0) {
        Some(instruction) => is_stated(lacking, decided, system, instruction, before, word),
        None => false,
    }
}

/// Whether the word holds an operand value one of the patterns marks unallocated.
pub fn matches_any_pattern(patterns: &[FixedBits], word: u32) -> (matching: bool)
    ensures
        matching == matches_any(patterns@, word),
{
    let mut index: usize = 0;
    while index < patterns.len()
        invariant
            index <= patterns@.len(),
            forall|earlier: int| 0 <= earlier < index ==> word & #[trigger] patterns@[earlier].mask != patterns@[earlier].value,
        decreases patterns@.len() - index,
    {
        if word & patterns[index].mask == patterns[index].value {
            return true;
        }
        index += 1;
    }
    false
}

/// Whether the chip lacks the word of the encoding with these fixed bits, as `lacks` states.
pub fn lacks_encoding(lacking: &[FixedBits], fixed: FixedBits, word: u32) -> (lacked: bool)
    ensures
        lacked == lacks(lacking@, fixed, word),
{
    let mut index: usize = 0;
    while index < lacking.len()
        invariant
            index <= lacking@.len(),
            forall|earlier: int| 0 <= earlier < index ==> !#[trigger] is_lacked_in(lacking@[earlier], fixed, word),
        decreases lacking@.len() - index,
    {
        let lacked = lacking[index];
        if (lacked.mask == fixed.mask && lacked.value == fixed.value) || (lacked.mask & fixed.mask == fixed.mask
            && lacked.value & fixed.mask == fixed.value && word & lacked.mask == lacked.value) {
            proof {
                assert(is_lacked_in(lacking@[index as int], fixed, word));
            }
            return true;
        }
        index += 1;
    }
    false
}

/// Whether a chip that lacks the instruction executes it as a hint that changes nothing, as `is_hint_without_feature`
/// states.
pub fn runs_as_hint_without_feature(instruction: Instruction<Infallible>, fixed: FixedBits) -> (hint: bool)
    ensures
        hint == is_hint_without_feature(instruction, fixed),
{
    matches!(instruction, Instruction::Rprfm)
        || (fixed.mask & HINT_SPACE.mask == HINT_SPACE.mask && fixed.value & HINT_SPACE.mask == HINT_SPACE.value)
}

/// Raises the exception, as `raised` states. Every instruction the Simulator applies that raises one ends here.
pub fn raise<LevelSpecific>(processor: &mut Processor<LevelSpecific>, exception: Exception)
    ensures
        *final(processor) == raised(*old(processor), exception),
{
    if exception.is_taken_after_instruction() && !(crate::planted::is(30) && matches!(exception, Exception::SupervisorCall { .. })) {
        processor.program_counter = processor.program_counter.wrapping_add(INSTRUCTION_SIZE);
    }
    processor.exception = Some(exception);
}

/// Completes the instruction, as `finished` states. Every instruction the Simulator applies that completes ends here.
pub fn complete<LevelSpecific>(processor: &mut Processor<LevelSpecific>, target: Option<u64>)
    ensures
        *final(processor) == finished(*old(processor), target),
{
    processor.program_counter = match target {
        Some(target) => target,
        None => processor.program_counter.wrapping_add(INSTRUCTION_SIZE),
    };
    processor.exception = None;
}

/// Gives the choices of the first entry whose fixed bits are these, as `decided_choices` states.
pub fn to_decided_choices(decided: &[(FixedBits, LoadStoreChoices)], fixed: FixedBits) -> (choices: Option<LoadStoreChoices>)
    ensures
        choices == decided_choices(decided@, fixed, 0),
{
    let mut index: usize = 0;
    while index < decided.len()
        invariant
            index <= decided@.len(),
            decided_choices(decided@, fixed, 0) == decided_choices(decided@, fixed, index as int),
        decreases decided@.len() - index,
    {
        let (entry, choices) = decided[index];
        if entry.mask == fixed.mask && entry.value == fixed.value {
            return Some(choices);
        }
        index += 1;
    }
    None
}

/// What a chip decides that the list and Arm's pseudocode leave open: the listed encodings it lacks, named by their fixed
/// bits; the choices it makes in the open cases of the loads and stores, by their fixed bits; and its system registers,
/// where it decides them.
pub struct ChipChoices<'a> {
    pub lacking: &'a [FixedBits],
    pub decided: &'a [(FixedBits, LoadStoreChoices)],
    pub system: Option<SystemRegisterChoices>,
}

/// Applies the listed instruction to the word on the chip `chip`, which lacks the encodings of its `lacking` and decides the
/// open cases of the loads and stores of its `decided` and its system registers: where the chip lacks it, a hint that changes nothing or undefined; else
/// undefined where the word holds an operand value the list marks unallocated, else its stated effect or a decided load
/// or store's, whose memory changes the hook receives; false, changing nothing, where the relation states no step. The
/// step reference and the Simulator both take a listed instruction's step here, so the two have one meaning.
pub fn apply_listed<LevelSpecific, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    chip: &ChipChoices<'_>,
    instruction: Instruction<Infallible>,
    processor: &mut Processor<LevelSpecific>,
    memory: &[MemoryDelta<'_, Architecture>],
    word: u32,
    mutation_hook: &mut impl MemorySink<Architecture>,
) -> (stepped: bool)
    ensures
        stepped == is_stated(chip.lacking@, chip.decided@, chip.system, instruction, *old(processor), word),
        stepped ==> exists|changes: Seq<Assignment<PagePermission>>|
            #[trigger] receives(*old(mutation_hook), *final(mutation_hook), changes) && is_applied(
                chip.lacking@,
                chip.decided@,
                chip.system,
                instruction,
                *old(processor),
                memory_of(memory@),
                word,
                *final(processor),
                apply_all(memory_of(memory@), changes),
            ),
        !stepped ==> *final(processor) == *old(processor) && *final(mutation_hook) == *old(mutation_hook),
{
    reveal(is_applied);
    let ghost before = *processor;
    let ghost hook = *mutation_hook;
    let ghost unchanged = Seq::<Assignment<PagePermission>>::empty();
    proof {
        lemma_receives_none(*mutation_hook);
        assert(apply_all(memory_of(memory@), unchanged) == memory_of(memory@));
    }
    let Some(encoding) = to_listed_encoding(instruction) else {
        return false;
    };
    if lacks_encoding(chip.lacking, encoding.fixed_bits, word) {
        if (runs_as_hint_without_feature(instruction, encoding.fixed_bits) && !crate::planted::is(508))
            || crate::planted::is(512)
        {
            complete(processor, None);
        } else {
            raise(processor, Exception::UndefinedInstruction);
        }
        proof {
            assert(receives(hook, *mutation_hook, unchanged));
        }
        return true;
    }
    if matches_any_pattern(encoding.reserved, word) {
        raise(processor, Exception::UndefinedInstruction);
        proof {
            // The relation takes a lacked encoding before an unallocated value.
            assert(!lacks(chip.lacking@, encoding.fixed_bits, word));
            assert(receives(hook, *mutation_hook, unchanged));
        }
        return true;
    }
    match simulate_chip(chip.system, instruction, processor, word) {
        None => {},
        Some(Err(exception)) => {
            raise(processor, exception);
            proof {
                assert(receives(hook, *mutation_hook, unchanged));
            }
            return true;
        },
        Some(Ok(target)) => {
            complete(processor, target);
            proof {
                assert(receives(hook, *mutation_hook, unchanged));
            }
            return true;
        },
    }
    let Some(operation) = to_load_store_operation(instruction) else {
        let stepped = apply_structure(chip, instruction, encoding.fixed_bits, processor, memory, word, mutation_hook);
        proof {
            if stepped {
                let changes = choose|changes: Seq<Assignment<PagePermission>>|
                    #[trigger] receives(hook, *mutation_hook, changes) && is_loaded_or_stored(
                        load_store_effect(chip.decided@, instruction, before, memory_of(memory@), word),
                        before,
                        memory_of(memory@),
                        *processor,
                        apply_all(memory_of(memory@), changes),
                    );
                assert(is_applied(
                    chip.lacking@,
                    chip.decided@,
                    chip.system,
                    instruction,
                    before,
                    memory_of(memory@),
                    word,
                    *processor,
                    apply_all(memory_of(memory@), changes),
                ));
            }
        }
        return stepped;
    };
    let Some(choices) = to_decided_choices(chip.decided, encoding.fixed_bits) else {
        return false;
    };
    proof {
        lemma_load_store_fault_keeps_registers(before, memory_of(memory@), word, encoding.operands@, operation, choices);
    }
    let ghost effect = load_store_effect(chip.decided@, instruction, before, memory_of(memory@), word);
    match simulate_load_store(processor, memory, word, encoding.operands, operation, choices, mutation_hook) {
        Err(exception) => {
            proof {
                assert(processor.general_purpose_registers =~= before.general_purpose_registers);
                assert(processor.vector_registers =~= before.vector_registers);
            }
            raise(processor, exception);
        },
        Ok(()) => complete(processor, None),
    }
    proof {
        assert(receives(hook, *mutation_hook, effect.2));
    }
    true
}

/// The rest of [`apply_listed`] for an instruction no load or store of registers, nor of stated effect, nor lacked nor
/// unallocated: a structure load or store the chip decides, its memory changes given to the hook; false, changing
/// nothing, for any other.
fn apply_structure<LevelSpecific, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    chip: &ChipChoices<'_>,
    _instruction: Instruction<Infallible>,
    fixed: FixedBits,
    processor: &mut Processor<LevelSpecific>,
    memory: &[MemoryDelta<'_, Architecture>],
    word: u32,
    mutation_hook: &mut impl MemorySink<Architecture>,
) -> (stepped: bool)
    requires
        fixed == fixed_bits(_instruction),
        decoded_load_store(fixed) is None,
    ensures
        stepped == is_decided_load_store(chip.decided@, _instruction),
        stepped ==> exists|changes: Seq<Assignment<PagePermission>>|
            #[trigger] receives(*old(mutation_hook), *final(mutation_hook), changes) && is_loaded_or_stored(
                load_store_effect(chip.decided@, _instruction, *old(processor), memory_of(memory@), word),
                *old(processor),
                memory_of(memory@),
                *final(processor),
                apply_all(memory_of(memory@), changes),
            ),
        !stepped ==> *final(processor) == *old(processor) && *final(mutation_hook) == *old(mutation_hook),
{
    let Some(operation) = to_structure_operation(fixed) else {
        return false;
    };
    let Some(choices) = to_decided_choices(chip.decided, fixed) else {
        return false;
    };
    proof {
        lemma_decoded_structure_is_well_formed(fixed);
    }
    let ghost before = *processor;
    let ghost hook = *mutation_hook;
    let ghost effect = load_store_effect(chip.decided@, _instruction, before, memory_of(memory@), word);
    match simulate_structure(processor, memory, word, operation, choices, mutation_hook) {
        Err(exception) => {
            proof {
                assert(processor.general_purpose_registers =~= before.general_purpose_registers);
                assert(processor.vector_registers =~= before.vector_registers);
            }
            raise(processor, exception);
        },
        Ok(()) => complete(processor, None),
    }
    proof {
        assert(receives(hook, *mutation_hook, effect.2));
    }
    true
}

/// Takes one guest instruction with the first instruction of the table the word decodes as, on a chip that lacks the
/// encodings of `lacking` and decides the open cases of the loads and stores of `decided`, giving the hook the memory
/// changes; false, changing nothing, where the word decodes as none of them or as one whose step is not stated.
pub fn step_reference<L, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    chip: &ChipChoices<'_>,
    processor: &mut Processor<L>,
    memory: &[MemoryDelta<'_, Architecture>],
    table: &[Instruction<Infallible>],
    mutation_hook: &mut impl MemorySink<Architecture>,
) -> (stepped: bool)
    ensures
        stepped == match fetched(memory_of(memory@), old(processor).program_counter) {
            Err(_) => true,
            Ok(word) => is_stated_in(chip.lacking@, chip.decided@, chip.system, table@, word, *old(processor)),
        },
        stepped ==> exists|changes: Seq<Assignment<PagePermission>>|
            #[trigger] receives(*old(mutation_hook), *final(mutation_hook), changes) && is_guest_step(
                chip.lacking@,
                chip.decided@,
                chip.system,
                *old(processor),
                memory_of(memory@),
                *final(processor),
                apply_all(memory_of(memory@), changes),
            ),
        !stepped ==> *final(processor) == *old(processor) && *final(mutation_hook) == *old(mutation_hook),
{
    match fetch(memory, processor.program_counter) {
        Err(exception) => {
            let ghost hook = *mutation_hook;
            raise(processor, exception);
            proof {
                lemma_receives_none(*mutation_hook);
                assert(apply_all(memory_of(memory@), Seq::<Assignment<PagePermission>>::empty()) == memory_of(memory@));
                assert(receives(hook, *mutation_hook, Seq::<Assignment<PagePermission>>::empty()));
            }
            true
        },
        Ok(word) => step_word(chip, processor, memory, word, table, mutation_hook),
    }
}

/// Applies the first instruction of the table the fetched word decodes as, on a chip that lacks the encodings of
/// `lacking` and decides the open cases of the loads and stores of `decided`, giving the hook the memory changes; false,
/// changing nothing, where it decodes as none of them or as one whose step is not stated. An executor that fetches
/// through its own memory takes the rest of a guest step here.
pub fn step_word<L, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    chip: &ChipChoices<'_>,
    processor: &mut Processor<L>,
    memory: &[MemoryDelta<'_, Architecture>],
    word: u32,
    table: &[Instruction<Infallible>],
    mutation_hook: &mut impl MemorySink<Architecture>,
) -> (stepped: bool)
    ensures
        stepped == is_stated_in(chip.lacking@, chip.decided@, chip.system, table@, word, *old(processor)),
        stepped ==> exists|changes: Seq<Assignment<PagePermission>>|
            #[trigger] receives(*old(mutation_hook), *final(mutation_hook), changes) && is_decoded_step(
                chip.lacking@,
                chip.decided@,
                chip.system,
                word,
                *old(processor),
                memory_of(memory@),
                *final(processor),
                apply_all(memory_of(memory@), changes),
            ),
        !stepped ==> *final(processor) == *old(processor) && *final(mutation_hook) == *old(mutation_hook),
{
    let mut index: usize = 0;
    while index < table.len()
        invariant
            index <= table@.len(),
            *processor == *old(processor),
            *mutation_hook == *old(mutation_hook),
            first_decoded(table@, word, 0) == first_decoded(table@, word, index as int),
        decreases table@.len() - index,
    {
        let instruction = table[index];
        let Some(encoding) = to_listed_encoding(instruction) else {
            index += 1;
            continue;
        };
        if word & encoding.fixed_bits.mask != encoding.fixed_bits.value || matches_any_pattern(encoding.preceding, word) {
            index += 1;
            continue;
        }
        let ghost before = *processor;
        let ghost hook = *mutation_hook;
        let stepped = apply_listed(chip, instruction, processor, memory, word, mutation_hook);
        proof {
            if stepped {
                let changes = choose|changes: Seq<Assignment<PagePermission>>|
                    #[trigger] receives(hook, *mutation_hook, changes) && is_applied(
                        chip.lacking@,
                        chip.decided@,
                        chip.system,
                        instruction,
                        before,
                        memory_of(memory@),
                        word,
                        *processor,
                        apply_all(memory_of(memory@), changes),
                    );
                assert(decodes_as(word, instruction));
                assert(is_decoded_step(chip.lacking@, chip.decided@, chip.system, word, before, memory_of(memory@), *processor, apply_all(memory_of(memory@), changes)));
            }
        }
        return stepped;
    }
    false
}

} // verus!

#[cfg(test)]
#[path = "step_tests.rs"]
mod tests;
