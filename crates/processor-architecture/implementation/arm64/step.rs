//! One guest instruction as a relation an executor can refine, the instruction fetch and the documented instructions
//! whose simulation is proven, and a reference interpreter proven to count the steps it takes.

use core::convert::Infallible;

use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use wcontainers_processor_architecture::{Memory, memory_of};
use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture};

#[cfg(verus_keep_ghost)]
use crate::branch::{branch_effect, is_outside_lower};
use crate::branch::{is_outside_lower_addresses, simulate_branch};
#[cfg(verus_keep_ghost)]
use crate::documented::decoded_documented;
use crate::documented::{DocumentedOperation, to_documented_operation};
#[cfg(verus_keep_ghost)]
use crate::encoding::fixed_bits;
use crate::encoding::{FixedBits, IMM16, RN};
use crate::integer::simulate_integer;
#[cfg(verus_keep_ghost)]
use crate::integer::{effect_applied, integer_effect};
use crate::listing::{ListedEncoding, to_listed_encoding};
#[cfg(verus_keep_ghost)]
use crate::listing::{listed_operands, listed_reserved};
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
/// flags it sets, where the next instruction is when it branches, and whether it opens the exclusive monitor.
pub struct StatedEffect {
    pub write: Option<(u32, u64, RegisterThirtyOne)>,
    pub flags: Option<Nzcv>,
    pub target: Option<u64>,
    pub opens_exclusive_monitor: bool,
}

/// What the documented instruction does with this word, where its family's simulation is proven: integer, branch,
/// pointer authentication, and the hints, barriers, SVC and what is undefined at EL0; none for the other families.
pub open spec fn stated_effect<L>(instruction: Instruction<Infallible>, processor: Processor<L>, word: u32)
    -> Option<Result<StatedEffect, Exception>>
{
    if instruction is MrsCtrEl0 || instruction is LevelSpecific {
        None
    } else {
        match decoded_documented(fixed_bits(instruction)) {
            Some(DocumentedOperation::Integer(operation)) => Some(
                match integer_effect(processor, word, listed_operands(instruction), operation) {
                    Ok((write, flags)) => Ok(StatedEffect { write, flags, target: None, opens_exclusive_monitor: false }),
                    Err(exception) => Err(exception),
                },
            ),
            Some(DocumentedOperation::Branch(operation)) => Some(
                match branch_effect(processor, word, listed_operands(instruction), operation) {
                    Ok((write, target)) => Ok(StatedEffect { write, flags: None, target, opens_exclusive_monitor: false }),
                    Err(exception) => Err(exception),
                },
            ),
            Some(DocumentedOperation::PointerAuthentication(operation)) => Some(
                match pointer_authentication_effect(processor, word, operation) {
                    Ok(write) => Ok(StatedEffect { write, flags: None, target: None, opens_exclusive_monitor: false }),
                    Err(exception) => Err(exception),
                },
            ),
            // CLREX only opens the exclusive monitor.
            Some(DocumentedOperation::NoOperation) => Some(Ok(StatedEffect {
                write: None,
                flags: None,
                target: None,
                opens_exclusive_monitor: instruction is Clrex,
            })),
            Some(DocumentedOperation::Undefined) => Some(Err(Exception::UndefinedInstruction)),
            Some(DocumentedOperation::SupervisorCall) => Some(Err(Exception::SupervisorCall { immediate: IMM16.value(word) as u16 })),
            _ => None,
        }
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

/// Applies the documented instruction encoded in the word where its family's simulation is proven, and gives where the
/// next instruction is when it branches; changes nothing when it returns an exception or none.
pub fn simulate_stated<LevelSpecific>(
    instruction: Instruction<Infallible>,
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (outcome: Option<Result<Option<u64>, Exception>>)
    ensures
        match stated_effect(instruction, *old(processor), word) {
            None => outcome is None && *final(processor) == *old(processor),
            Some(Err(exception)) => outcome == Some(Err::<Option<u64>, Exception>(exception)) && *final(processor) == *old(processor),
            Some(Ok(effect)) => outcome == Some(Ok::<Option<u64>, Exception>(effect.target))
                && effect_applied(monitor_set(*old(processor), effect), *final(processor), effect.write, effect.flags),
        },
{
    let encoding = to_listed_encoding(instruction)?;
    match to_documented_operation(instruction) {
        Some(DocumentedOperation::Integer(operation)) => Some(
            match simulate_integer(processor, word, encoding.operands, operation) {
                Ok(()) => Ok(None),
                Err(exception) => Err(exception),
            },
        ),
        Some(DocumentedOperation::Branch(operation)) => Some(simulate_branch(processor, word, encoding.operands, operation)),
        Some(DocumentedOperation::PointerAuthentication(operation)) => Some(
            match simulate_pointer_authentication(processor, word, operation) {
                Ok(()) => Ok(None),
                Err(exception) => Err(exception),
            },
        ),
        Some(DocumentedOperation::NoOperation) => Some(simulate_no_operation(instruction, processor, word)),
        Some(DocumentedOperation::Undefined) => Some(simulate_undefined(word)),
        Some(DocumentedOperation::SupervisorCall) => Some(Err(Exception::SupervisorCall { immediate: IMM16.read(word) as u16 })),
        _ => None,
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

/// Whether the word is an encoding of the listed instruction: it holds the instruction's fixed bits.
pub open spec fn decodes_as(word: u32, instruction: Instruction<Infallible>) -> bool {
    &&& !(instruction is MrsCtrEl0)
    &&& word & fixed_bits(instruction).mask == fixed_bits(instruction).value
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

/// Whether the processor goes from `before` to `after` by the listed instruction applied to the word: undefined where
/// the word holds an operand value the list marks unallocated, else its stated effect; false where none is stated.
#[verifier::opaque]
pub open spec fn is_applied<L>(instruction: Instruction<Infallible>, before: Processor<L>, word: u32, after: Processor<L>) -> bool {
    if matches_any(listed_reserved(instruction), word) {
        after == raised(before, Exception::UndefinedInstruction)
    } else {
        match stated_effect(instruction, before, word) {
            None => false,
            Some(Err(exception)) => after == raised(before, exception),
            Some(Ok(effect)) => effect_applied(completed(before, effect), after, effect.write, effect.flags),
        }
    }
}

/// ONE GUEST INSTRUCTION: the processor and memory go from `before` to `after` by fetching the word at the program
/// counter and applying a listed instruction it decodes as, or by raising the exception the fetch raises. Only stated
/// instructions take a step, and none of them writes memory.
pub open spec fn is_guest_step<L>(
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
) -> bool {
    &&& after_memory == memory
    &&& match fetched(memory, before.program_counter) {
        Err(exception) => after == raised(before, exception),
        Ok(word) => is_decoded_step(word, before, after),
    }
}

/// Whether the processor goes from `before` to `after` by a listed instruction the word decodes as.
pub open spec fn is_decoded_step<L>(word: u32, before: Processor<L>, after: Processor<L>) -> bool {
    exists|instruction: Instruction<Infallible>| #[trigger] decodes_as(word, instruction) && is_applied(instruction, before, word, after)
}

/// Whether the states are a run on the memory: each but the last completed its instruction, and each is one guest
/// instruction from the one before.
pub open spec fn is_run<L>(states: Seq<Processor<L>>, memory: Memory<PagePermission>) -> bool {
    forall|index: int| #![trigger states[index]] 0 <= index < states.len() - 1
        ==> states[index].exception is None && is_guest_step(states[index], memory, states[index + 1], memory)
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

/// Applies the listed instruction the word decodes as: undefined where the word holds an operand value the list marks
/// unallocated, else its stated effect; false, changing nothing, where none is stated.
fn apply_decoded<LevelSpecific>(
    instruction: Instruction<Infallible>,
    encoding: ListedEncoding,
    processor: &mut Processor<LevelSpecific>,
    word: u32,
) -> (stepped: bool)
    requires
        !(instruction is MrsCtrEl0),
        !(instruction is LevelSpecific),
        encoding.reserved@ == listed_reserved(instruction),
        encoding.operands@ == listed_operands(instruction),
    ensures
        stepped ==> is_applied(instruction, *old(processor), word, *final(processor)),
        !stepped ==> *final(processor) == *old(processor),
{
    reveal(is_applied);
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

/// Takes one guest instruction with the first instruction of the table the word decodes as; false, changing nothing,
/// where the word decodes as none of them or as one whose step is not stated.
pub fn step_reference<L, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    processor: &mut Processor<L>,
    memory: &[MemoryDelta<'_, Architecture>],
    table: &[Instruction<Infallible>],
) -> (stepped: bool)
    ensures
        stepped ==> is_guest_step(*old(processor), memory_of(memory@), *final(processor), memory_of(memory@)),
        !stepped ==> *final(processor) == *old(processor),
{
    match fetch(memory, processor.program_counter) {
        Err(exception) => {
            raise(processor, exception);
            true
        },
        Ok(word) => step_word(processor, word, table),
    }
}

/// Applies the first instruction of the table the fetched word decodes as; false, changing nothing, where it decodes as
/// none of them or as one whose step is not stated. An executor that fetches through its own memory takes the rest of
/// a guest step here.
pub fn step_word<L>(processor: &mut Processor<L>, word: u32, table: &[Instruction<Infallible>]) -> (stepped: bool)
    ensures
        stepped ==> is_decoded_step(word, *old(processor), *final(processor)),
        !stepped ==> *final(processor) == *old(processor),
{
    let mut index: usize = 0;
    while index < table.len()
        invariant
            index <= table@.len(),
            *processor == *old(processor),
        decreases table@.len() - index,
    {
        let instruction = table[index];
        let Some(encoding) = to_listed_encoding(instruction) else {
            index += 1;
            continue;
        };
        if word & encoding.fixed_bits.mask != encoding.fixed_bits.value {
            index += 1;
            continue;
        }
        let ghost before = *processor;
        let stepped = apply_decoded(instruction, encoding, processor, word);
        proof {
            if stepped {
                assert(decodes_as(word, instruction) && is_applied(instruction, before, word, *processor));
            }
        }
        return stepped;
    }
    false
}

/// How a reference run ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReferenceStop {
    /// It took as many steps as it was allowed.
    StepLimit,
    /// Its last step raised an exception, which the processor holds.
    Raised,
    /// The word at the program counter decodes as no instruction of the table whose step is stated: no step was taken.
    Unstated,
}

/// THE REFERENCE INTERPRETER: takes guest instructions until the step limit, an exception, or a word whose step is not
/// stated, and gives how many it took: exactly the steps of a run from the processor before to the processor after.
pub fn run_reference<L, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    processor: &mut Processor<L>,
    memory: &[MemoryDelta<'_, Architecture>],
    table: &[Instruction<Infallible>],
    step_limit: u64,
) -> (ended: (u64, ReferenceStop))
    requires
        old(processor).exception is None,
    ensures
        ended.0 <= step_limit,
        exists|states: Seq<Processor<L>>| #[trigger] is_run(states, memory_of(memory@)) && states.len() == ended.0 + 1
            && states[0] == *old(processor) && states.last() == *final(processor),
        ended.1 is StepLimit ==> ended.0 == step_limit,
        (ended.1 is Raised) == (final(processor).exception is Some),
{
    let ghost mut states = seq![*processor];
    let mut count: u64 = 0;
    while count < step_limit
        invariant
            count <= step_limit,
            states.len() == count + 1,
            states[0] == *old(processor),
            states.last() == *processor,
            is_run(states, memory_of(memory@)),
            processor.exception is None,
        decreases step_limit - count,
    {
        if !step_reference(processor, memory, table) {
            return (count, ReferenceStop::Unstated);
        }
        proof {
            let longer = states.push(*processor);
            assert(is_run(longer, memory_of(memory@)));
            states = longer;
        }
        count += 1;
        if processor.exception.is_some() {
            return (count, ReferenceStop::Raised);
        }
    }
    (count, ReferenceStop::StepLimit)
}

/// What a step promises: memory as it was, and from a fetched word, a listed instruction whose fixed bits the word
/// holds, applied as stated or undefined for an operand value the list marks unallocated.
pub proof fn lemma_guest_step_is_a_listed_instruction<L>(
    before: Processor<L>,
    memory: Memory<PagePermission>,
    after: Processor<L>,
    after_memory: Memory<PagePermission>,
)
    requires
        is_guest_step(before, memory, after, after_memory),
    ensures
        after_memory == memory,
        fetched(memory, before.program_counter) matches Ok(word) ==> exists|instruction: Instruction<Infallible>|
            !(instruction is MrsCtrEl0) && word & fixed_bits(instruction).mask == fixed_bits(instruction).value && (
                #[trigger] stated_effect(instruction, before, word) is Some || matches_any(listed_reserved(instruction), word)),
{
    reveal(is_applied);
}

/// A reference run allowed one step took one guest instruction, or none and changed nothing.
pub fn step_reference_counted<L, Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
    processor: &mut Processor<L>,
    memory: &[MemoryDelta<'_, Architecture>],
    table: &[Instruction<Infallible>],
) -> (count: u64)
    requires
        old(processor).exception is None,
    ensures
        count <= 1,
        count == 1 ==> is_guest_step(*old(processor), memory_of(memory@), *final(processor), memory_of(memory@)),
        count == 0 ==> *final(processor) == *old(processor),
{
    let (count, _) = run_reference(processor, memory, table, 1);
    count
}

} // verus!
