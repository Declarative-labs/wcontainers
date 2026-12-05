//! One guest instruction as a relation an executor can refine, the instruction fetch, the documented instructions whose
//! simulation is proven, and a step proven to be one guest instruction, which the Simulator ends every instruction with.

use core::convert::Infallible;

use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use wcontainers_processor_architecture::{Memory, memory_of};
use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture};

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
use crate::encoding::{FixedBits, IMM16, RN};
use crate::integer::simulate_integer;
#[cfg(verus_keep_ghost)]
use crate::integer::{effect_applied, integer_effect};
use crate::listing::to_listed_encoding;
#[cfg(verus_keep_ghost)]
use crate::listing::{listed_operands, listed_preceding, listed_reserved};
use crate::memory::{read_byte, read_permission};
use crate::operand::RegisterThirtyOne;
#[cfg(verus_keep_ghost)]
use crate::pointer_authentication::pointer_authentication_effect;
use crate::pointer_authentication::simulate_pointer_authentication;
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
/// flags it sets, where the next instruction is when it branches, whether it opens the exclusive monitor, and the
/// SIMD and floating-point register it writes whole, as (number, value).
pub struct StatedEffect {
    pub write: Option<(u32, u64, RegisterThirtyOne)>,
    pub flags: Option<Nzcv>,
    pub target: Option<u64>,
    pub opens_exclusive_monitor: bool,
    pub vector: Option<(u32, u128)>,
}

/// What the documented instruction does with this word, where its family's simulation is proven: integer, branch,
/// pointer authentication, the hints, barriers, SVC and what is undefined at EL0, and the cryptography instructions
/// ([`cryptography_value`]); none for the others.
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
                Ok((write, flags)) => Ok(StatedEffect { write, flags, target: None, opens_exclusive_monitor: false, vector: None }),
                Err(exception) => Err(exception),
            },
        ),
        Some(DocumentedOperation::Branch(operation)) => Some(
            match branch_effect(processor, word, operands, operation) {
                Ok((write, target)) => Ok(StatedEffect { write, flags: None, target, opens_exclusive_monitor: false, vector: None }),
                Err(exception) => Err(exception),
            },
        ),
        Some(DocumentedOperation::PointerAuthentication(operation)) => Some(
            match pointer_authentication_effect(processor, word, operation) {
                Ok(write) => Ok(StatedEffect { write, flags: None, target: None, opens_exclusive_monitor: false, vector: None }),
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
        })),
        Some(DocumentedOperation::Cryptography(operation)) => Some(Ok(StatedEffect {
            write: None,
            flags: None,
            target: None,
            opens_exclusive_monitor: false,
            vector: Some(cryptography_effect(processor, word, operation)),
        })),
        Some(DocumentedOperation::Undefined) => Some(Err(Exception::UndefinedInstruction)),
        Some(DocumentedOperation::SupervisorCall) => Some(Err(Exception::SupervisorCall { immediate: IMM16.value(word) as u16 })),
        _ => None,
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

/// Whether `after` is `before` with the effect's register writes, flags and SIMD and floating-point register write.
pub open spec fn stated_applied<L>(before: Processor<L>, effect: StatedEffect, after: Processor<L>) -> bool {
    &&& after.vector_registers@ == match effect.vector {
        Some((number, value)) => before.vector_registers@.update(number as int, value),
        None => before.vector_registers@,
    }
    &&& effect_applied(Processor { vector_registers: after.vector_registers, ..before }, after, effect.write, effect.flags)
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

/// The documented operation applied: each family is one call whose postcondition states that family's part of
/// [`operation_effect`], so a wrong outcome fails there, and the operations are matched apart from the encodings, so a
/// wrong arm fails here.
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

/// Whether a chip lacks the encoding with these fixed bits: its features leave out every encoding of `lacking`, named by
/// its fixed bits, and it has every other listed encoding.
pub open spec fn lacks(lacking: Seq<FixedBits>, fixed: FixedBits) -> bool {
    exists|index: int| 0 <= index < lacking.len() && #[trigger] lacking[index] == fixed
}

/// Whether a chip that lacks the instruction, whose encoding has these fixed bits, executes it as a hint that changes
/// nothing: an encoding inside the hint space, or RPRFM, a PRFM of an operation PRFM leaves unallocated.
pub open spec fn is_hint_without_feature(instruction: Instruction<Infallible>, fixed: FixedBits) -> bool {
    instruction is Rprfm || (fixed.mask & HINT_SPACE.mask == HINT_SPACE.mask && fixed.value & HINT_SPACE.mask == HINT_SPACE.value)
}

/// Whether the processor goes from `before` to `after` by the listed instruction applied to the word, on a chip that
/// lacks the encodings of `lacking`: where the chip lacks it, a hint that changes nothing or undefined; else undefined
/// where the word holds an operand value the list marks unallocated, else its stated effect; false where none is stated.
#[verifier::opaque]
pub open spec fn is_applied<L>(
    lacking: Seq<FixedBits>,
    instruction: Instruction<Infallible>,
    before: Processor<L>,
    word: u32,
    after: Processor<L>,
) -> bool {
    if lacks(lacking, fixed_bits(instruction)) {
        if is_hint_without_feature(instruction, fixed_bits(instruction)) {
            after == finished(before, None)
        } else {
            after == raised(before, Exception::UndefinedInstruction)
        }
    } else if matches_any(listed_reserved(instruction), word) {
        after == raised(before, Exception::UndefinedInstruction)
    } else {
        match stated_effect(instruction, before, word) {
            None => false,
            Some(Err(exception)) => after == raised(before, exception),
            Some(Ok(effect)) => stated_applied(completed(before, effect), effect, after),
        }
    }
}

/// ONE GUEST INSTRUCTION: the processor and memory go from `before` to `after` by fetching the word at the program
/// counter and applying a listed instruction it decodes as, on a chip that lacks the encodings of `lacking`, or by
/// raising the exception the fetch raises. Only stated instructions take a step, and none of them writes memory.
pub open spec fn is_guest_step<L>(
    lacking: Seq<FixedBits>,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
) -> bool {
    &&& after_memory == memory
    &&& match fetched(memory, before.program_counter) {
        Err(exception) => after == raised(before, exception),
        Ok(word) => is_decoded_step(lacking, word, before, after),
    }
}

/// Whether the processor goes from `before` to `after` by a listed instruction the word decodes as, on a chip that
/// lacks the encodings of `lacking`.
pub open spec fn is_decoded_step<L>(lacking: Seq<FixedBits>, word: u32, before: Processor<L>, after: Processor<L>) -> bool {
    exists|instruction: Instruction<Infallible>| #[trigger] decodes_as(word, instruction) && is_applied(lacking, instruction, before, word, after)
}

/// Whether the relation states the listed instruction's step on the word, on a chip that lacks the encodings of
/// `lacking`: where the chip lacks it, where the word holds an operand value the list marks unallocated, or where the
/// instruction's effect is stated.
pub open spec fn is_stated<L>(lacking: Seq<FixedBits>, instruction: Instruction<Infallible>, before: Processor<L>, word: u32) -> bool {
    &&& !(instruction is MrsCtrEl0)
    &&& !(instruction is LevelSpecific)
    &&& (lacks(lacking, fixed_bits(instruction)) || matches_any(listed_reserved(instruction), word)
        || stated_effect(instruction, before, word) is Some)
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
/// the encodings of `lacking`.
pub open spec fn is_stated_in<L>(lacking: Seq<FixedBits>, table: Seq<Instruction<Infallible>>, word: u32, before: Processor<L>) -> bool {
    match first_decoded(table, word, 0) {
        Some(instruction) => is_stated(lacking, instruction, before, word),
        None => false,
    }
}

/// A guest step writes no memory: none of the stated instructions does.
pub proof fn lemma_guest_step_keeps_memory<L>(
    lacking: Seq<FixedBits>,
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
)
    requires
        is_guest_step(lacking, before, memory, after, after_memory),
    ensures
        after_memory == memory,
{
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

/// Whether the chip lacks the encoding with these fixed bits, as `lacks` states.
pub fn lacks_encoding(lacking: &[FixedBits], fixed: FixedBits) -> (lacked: bool)
    ensures
        lacked == lacks(lacking@, fixed),
{
    let mut index: usize = 0;
    while index < lacking.len()
        invariant
            index <= lacking@.len(),
            forall|earlier: int| 0 <= earlier < index ==> #[trigger] lacking@[earlier] != fixed,
        decreases lacking@.len() - index,
    {
        if lacking[index].mask == fixed.mask && lacking[index].value == fixed.value {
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

/// Applies the listed instruction to the word on a chip that lacks the encodings of `lacking`: where the chip lacks it,
/// a hint that changes nothing or undefined; else undefined where the word holds an operand value the list marks
/// unallocated, else its stated effect; false, changing nothing, where the relation states no step. The step reference
/// and the Simulator both take a listed instruction's step here, so the two have one meaning.
pub fn apply_listed<LevelSpecific>(
    lacking: &[FixedBits],
    instruction: Instruction<Infallible>,
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (stepped: bool)
    ensures
        stepped == is_stated(lacking@, instruction, *old(processor), word),
        stepped ==> is_applied(lacking@, instruction, *old(processor), word, *final(processor)),
        !stepped ==> *final(processor) == *old(processor),
{
    reveal(is_applied);
    let Some(encoding) = to_listed_encoding(instruction) else {
        return false;
    };
    if lacks_encoding(lacking, encoding.fixed_bits) {
        if (runs_as_hint_without_feature(instruction, encoding.fixed_bits) && !crate::planted::is(508))
            || crate::planted::is(512)
        {
            complete(processor, None);
        } else {
            raise(processor, Exception::UndefinedInstruction);
        }
        return true;
    }
    if matches_any_pattern(encoding.reserved, word) {
        raise(processor, Exception::UndefinedInstruction);
        return true;
    }
    match simulate_stated(instruction, processor, word) {
        None => false,
        Some(Err(exception)) => {
            raise(processor, exception);
            true
        },
        Some(Ok(target)) => {
            complete(processor, target);
            true
        },
    }
}

/// Takes one guest instruction with the first instruction of the table the word decodes as, on a chip that lacks the
/// encodings of `lacking`; false, changing nothing, where the word decodes as none of them or as one whose step is not
/// stated.
pub fn step_reference<L, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    lacking: &[FixedBits],
    processor: &mut Processor<L>,
    memory: &[MemoryDelta<'_, Architecture>],
    table: &[Instruction<Infallible>],
) -> (stepped: bool)
    ensures
        stepped == match fetched(memory_of(memory@), old(processor).program_counter) {
            Err(_) => true,
            Ok(word) => is_stated_in(lacking@, table@, word, *old(processor)),
        },
        stepped ==> is_guest_step(lacking@, *old(processor), memory_of(memory@), *final(processor), memory_of(memory@)),
        !stepped ==> *final(processor) == *old(processor),
{
    match fetch(memory, processor.program_counter) {
        Err(exception) => {
            raise(processor, exception);
            true
        },
        Ok(word) => step_word(lacking, processor, word, table),
    }
}

/// Applies the first instruction of the table the fetched word decodes as, on a chip that lacks the encodings of
/// `lacking`; false, changing nothing, where it decodes as none of them or as one whose step is not stated. An executor
/// that fetches through its own memory takes the rest of a guest step here.
pub fn step_word<L>(
    lacking: &[FixedBits],
    processor: &mut Processor<L>,
    word: u32,
    table: &[Instruction<Infallible>],
) -> (stepped: bool)
    ensures
        stepped == is_stated_in(lacking@, table@, word, *old(processor)),
        stepped ==> is_decoded_step(lacking@, word, *old(processor), *final(processor)),
        !stepped ==> *final(processor) == *old(processor),
{
    let mut index: usize = 0;
    while index < table.len()
        invariant
            index <= table@.len(),
            *processor == *old(processor),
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
        let stepped = apply_listed(lacking, instruction, processor, word);
        proof {
            if stepped {
                assert(decodes_as(word, instruction) && is_applied(lacking@, instruction, before, word, *processor));
            }
        }
        return stepped;
    }
    false
}

} // verus!
