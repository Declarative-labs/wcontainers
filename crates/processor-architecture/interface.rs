#![no_std]

pub mod calling_convention;

extern crate alloc;

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::ops::Range;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use vstd::prelude::*;
use wcontainers_byte_array_ref::ByteArrayRef;
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_infallible_partial_eq::InfalliblePartialEq;
use wcontainers_memory_shard::{Access, MemoryPermissions};
use wcontainers_sink::Sink;

verus! {

/// One processor architecture, as a program running on it sees it.
pub trait ProcessorArchitecture: Sized + Clone + crate::calling_convention::CallingConvention<
    Self::ProcessorState,
> {
    /// All stateful components of the processor.
    type ProcessorState: ProcessorState;

    /// What a behavior expects the processor to hold after an instruction.
    type ProcessorStateExpectation: Clone + Eq;

    /// What a program may do with a page of memory.
    type PagePermission: Copy + Eq + Serialize + DeserializeOwned + InfalliblePartialEq;

    /// An instruction at its most granular division.
    ///
    /// On A64 this is an [instruction variant](https://developer.arm.com/documentation/ddi0487/mc/-Part-C-The-AArch64-Instruction-Set/-Chapter-C1-The-A64-Instruction-Set/-C1-1-About-the-A64-instruction-set#:~:text=each%20syntax%20is%20an%20instruction%20variant), on x86 an [instruction form](https://intelxed.github.io/ref-manual/group__IFORM.html).
    type Instruction: Copy + Eq + Serialize + DeserializeOwned;

    /// An instruction with a specific pinned behavior that should be expected of it.
    // VERUS: no trait that refers back to itself, so code that simulates states `PreciseInstructionSimulator` itself.
    type PreciseInstruction: Copy + Eq;

    // VERUS: no `impl Trait` in a trait, so each returned iterator is a named type.
    type Instructions: InfallibleIterator<Item = Self::Instruction>;

    type KnownBehaviors: InfallibleIterator<Item = Self::PreciseInstruction>;

    /// The addresses a program can use.
    const ADDRESSABLE: Range<u64>;

    const DEFAULT_PERMISSION: Self::PagePermission;

    /// Returns the set of instructions of the architecture.
    fn list_instructions() -> (instructions: Self::Instructions)
        ensures
            instructions.remaining().no_duplicates(),
            forall|instruction: Self::Instruction| #[trigger]
                instructions.remaining().contains(instruction),
        no_unwind
    ;

    spec fn known_behaviors(instruction: Self::Instruction) -> Seq<Self::PreciseInstruction>;

    /// Returns the set of behaviors a chip is known to show for the instruction.
    fn list_known_behaviors(instruction: Self::Instruction) -> (known_behaviors:
        Self::KnownBehaviors)
        ensures
            known_behaviors.remaining() == Self::known_behaviors(instruction),
            known_behaviors.remaining().no_duplicates(),
        no_unwind
    ;

    /// The address of the instruction that the processor runs next.
    spec fn next_instruction_address(processor: Self::ProcessorState) -> u64;

    /// Establishes that the input and return location registers are independent: a ready processor has any given values for them at any address.
    proof fn lemma_input_registers_are_independent(
        values: Seq<u64>,
        return_location: u64,
        address: u64,
    )
        requires
            values.len() == Self::INPUT_REGISTER_COUNT,
            Self::ADDRESSABLE.start <= address < Self::ADDRESSABLE.end,
        ensures
            exists|processor: Self::ProcessorState|
                {
                    &&& #[trigger] Self::next_instruction_address(processor) == address
                    &&& Self::is_ready_for_entry(processor)
                    &&& Self::return_location_register_value(processor) == return_location
                    &&& forall|index: nat|
                        index < values.len() ==> #[trigger] Self::input_register_value(
                            processor,
                            index,
                        ) == Some(values[index as int])
                },
    ;

    /// What the bytes start with: an instruction and its length, no instruction, or too few bytes to tell.
    spec fn decode_instruction(bytes: Seq<u8>) -> Decoded<Self::Instruction>;

    /// Establishes that an instruction, or the lack of one, is decoded from the first bytes alone, whatever bytes come after them.
    proof fn lemma_decode_instruction_reads_a_prefix(bytes: Seq<u8>, later: Seq<u8>)
        ensures
            Self::decode_instruction(bytes) matches Decoded::Instruction { length, .. } ==> {
                &&& 0 < length <= bytes.len()
                &&& Self::decode_instruction(bytes + later) == Self::decode_instruction(bytes)
                &&& Self::decode_instruction(bytes.take(length as int)) == Self::decode_instruction(
                    bytes,
                )
            },
            Self::decode_instruction(bytes) is NotAnInstruction ==> Self::decode_instruction(
                bytes + later,
            ) is NotAnInstruction,
    ;

    /// A mapping function from the generic MemoryPermissions concept (what our kernel uses) to the architecture specific PagePermission.
    spec fn page_permission(permissions: MemoryPermissions) -> Self::PagePermission;

    /// Establishes that two memory permissions with the same page permission agree on whether the memory is executable.
    proof fn lemma_page_permission_keeps_execute(
        first: MemoryPermissions,
        second: MemoryPermissions,
    )
        requires
            Self::page_permission(first) == Self::page_permission(second),
        ensures
            first.execute == second.execute,
    ;

    /// Establishes that `eq` of a page permission tells whether two page permissions are the same one.
    proof fn lemma_page_permission_eq_is_equality(
        first: Self::PagePermission,
        second: Self::PagePermission,
    )
        ensures
            first.eq_spec(&second) == (first == second),
    ;

    spec fn is_expected(
        processor: Self::ProcessorState,
        expectation: Self::ProcessorStateExpectation,
    ) -> bool;

    fn meets_expectations(
        observed: &Self::ProcessorState,
        expectation: &Self::ProcessorStateExpectation,
    ) -> (met: bool)
        ensures
            met == Self::is_expected(*observed, *expectation),
        no_unwind
    ;
}

/// The byte that the memory changes give the address, if one of them assigns it.
pub open spec fn byte_at(
    memory: Seq<MemoryDelta<'static, impl ProcessorArchitecture>>,
    address: u64,
) -> Option<u8>
    decreases memory.len(),
{
    if memory.len() == 0 {
        None
    } else {
        match memory.last() {
            MemoryDelta::ValueAssignment { start, bytes } => if start <= address < start
                + bytes@.len() {
                Some(bytes@[address - start])
            } else {
                byte_at(memory.drop_last(), address)
            },
            MemoryDelta::PermissionAssignment { .. } => byte_at(memory.drop_last(), address),
        }
    }
}

/// The permission that the memory changes give the address, which is the default one if none of them assigns it.
pub open spec fn permission_at<Architecture: ProcessorArchitecture>(
    memory: Seq<MemoryDelta<'static, Architecture>>,
    address: u64,
) -> Architecture::PagePermission
    decreases memory.len(),
{
    if memory.len() == 0 {
        Architecture::DEFAULT_PERMISSION
    } else {
        match memory.last() {
            MemoryDelta::PermissionAssignment { addresses, permission } => if addresses.start
                <= address < addresses.end {
                permission
            } else {
                permission_at(memory.drop_last(), address)
            },
            MemoryDelta::ValueAssignment { .. } => permission_at(memory.drop_last(), address),
        }
    }
}

/// Why the processor cannot run the byte at the address, if it cannot.
pub open spec fn no_instruction_byte<Architecture: ProcessorArchitecture>(
    memory: Seq<MemoryDelta<'static, Architecture>>,
    address: u64,
) -> Option<NoInstruction> {
    if !(Architecture::ADDRESSABLE.start <= address < Architecture::ADDRESSABLE.end) {
        Some(NoInstruction::OutOfRange)
    } else if byte_at(memory, address) is None {
        Some(NoInstruction::NotKnown)
    } else if !exists|data: wcontainers_memory_shard::DataPermission|
        permission_at(memory, address) == Architecture::page_permission(
            MemoryPermissions { data, execute: true },
        ) {
        Some(NoInstruction::NotExecutable)
    } else {
        None
    }
}

/// The bytes from the address on that the processor can run, at most the limit of them.
pub open spec fn executable_bytes(
    memory: Seq<MemoryDelta<'static, impl ProcessorArchitecture>>,
    address: u64,
    limit: nat,
) -> Seq<u8>
    decreases limit,
{
    if limit == 0 || address == u64::MAX || no_instruction_byte(memory, address) is Some {
        Seq::empty()
    } else {
        seq![byte_at(memory, address).unwrap()] + executable_bytes(
            memory,
            (address + 1) as u64,
            (limit - 1) as nat,
        )
    }
}

/// The instruction that the processor runs next in the machine state and its instruction bytes, or why it has none.
pub open spec fn next_instruction<Architecture: ProcessorArchitecture>(
    state: RelativeMachineState<Architecture>,
) -> Result<(Architecture::Instruction, Seq<u8>), NoInstruction> {
    let address = Architecture::next_instruction_address(state.processor);
    let bytes = executable_bytes(
        state.memory_mutations,
        address,
        (Architecture::ADDRESSABLE.end - address) as nat,
    );
    match no_instruction_byte(state.memory_mutations, address) {
        Some(reason) => Err(reason),
        None => match Architecture::decode_instruction(bytes) {
            Decoded::Instruction { instruction, length } => Ok(
                (instruction, bytes.take(length as int)),
            ),
            Decoded::NotAnInstruction => Err(NoInstruction::NotAnInstruction),
            // The instruction goes on into the first byte that the processor cannot run.
            Decoded::Incomplete => match no_instruction_byte(
                state.memory_mutations,
                (address + bytes.len()) as u64,
            ) {
                Some(reason) => Err(reason),
                None => Err(NoInstruction::OutOfRange),
            },
        },
    }
}

/// Whether the bytes are the instruction bytes of the instruction, with no byte left over.
pub open spec fn are_instruction_bytes_of<Architecture: ProcessorArchitecture>(
    bytes: Seq<u8>,
    instruction: Architecture::Instruction,
) -> bool {
    Architecture::decode_instruction(bytes) == Decoded::Instruction {
        instruction,
        length: bytes.len(),
    }
}

/// What a run of bytes starts with.
pub ghost enum Decoded<Instruction> {
    /// The bytes start with the instruction, which is this many bytes long.
    Instruction { instruction: Instruction, length: nat },
    /// No instruction starts with the bytes, whatever bytes come after them.
    NotAnInstruction,
    /// The bytes are too few to tell.
    Incomplete,
}

/// Why the processor has no instruction to run next.
#[derive(Debug, Error)]
#[verifier::external_derive]
pub ghost enum NoInstruction {
    #[error("the state does not say what the memory at the program counter is")]
    NotKnown,
    #[error("the program counter is outside the addresses a program can use")]
    OutOfRange,
    #[error("the memory at the program counter is not executable")]
    NotExecutable,
    #[error("the bytes at the program counter are no instruction of the architecture")]
    NotAnInstruction,
}

/// All stateful components of one processor.
pub trait ProcessorState: Clone + Eq + Serialize + DeserializeOwned + InfallibleClone {
    /// The processor state as the bytes it has in memory.
    spec fn to_bytes(self) -> Seq<u8>;

    /// Establishes that every possible processor state instance of this type is the same size.
    broadcast proof fn lemma_to_bytes_has_one_length(self, other: Self)
        ensures
            #[trigger] self.to_bytes().len() == #[trigger] other.to_bytes().len(),
    ;

    /// Establishes that two processor states with the same bytes are the same state.
    proof fn lemma_to_bytes_is_injective(self, other: Self)
        requires
            self.to_bytes() == other.to_bytes(),
        ensures
            self == other,
    ;

    /// Why the processor's last instruction raised an exception, if it raised one.
    spec fn exception_cause(&self) -> Option<ExceptionCause>;

    fn read_exception_cause(&self) -> (cause: Option<ExceptionCause>)
        ensures
            cause == self.exception_cause(),
        no_unwind
    ;

    /// The processor as if it found no instruction to run next for the reason.
    spec fn as_if_no_instruction(self, reason: NoInstruction) -> Self;

    /// Establishes that a processor that finds no instruction to run raises an exception.
    proof fn lemma_no_instruction_raises_an_exception(self, reason: NoInstruction)
        ensures
            self.as_if_no_instruction(reason).exception_cause() is Some,
    ;
}

/// Why an instruction raised an exception.
pub enum ExceptionCause {
    SystemCall,
    MemoryFault { address: u64, access: Access },
    /// An exception other than a system call or a memory fault.
    Other,
}

/// The processor state and the memory that an instruction runs on.
pub ghost struct RelativeMachineState<Architecture: ProcessorArchitecture> {
    pub processor: Architecture::ProcessorState,
    /// The changes applied to the memory since a starting point, in chronological order; a byte in none of them is unchanged.
    pub memory_mutations: Seq<MemoryDelta<'static, Architecture>>,
}

/// All state that some instruction might mutate during execution.
#[derive(Clone, Serialize, Deserialize)]
#[verifier::external_derive]
#[serde(bound(
    serialize = "MemoryMutations: Serialize",
    deserialize = "MemoryMutations: Deserialize<'de>",
))]
pub struct ExecutionState<Architecture: ProcessorArchitecture, MemoryMutations> {
    pub processor: Architecture::ProcessorState,
    /// The changes that have been applied to the memory (as if it started from a fully zeroed out state), in chronological order.
    pub memory_mutations: MemoryMutations,
}

// VERUS: a spec cannot build a `Vec`, so the state has this form for proofs, with the changes as a sequence.
impl<
    Architecture: ProcessorArchitecture,
    MemoryMutations: View<V = Seq<MemoryDelta<'static, Architecture>>>,
> View for ExecutionState<Architecture, MemoryMutations> {
    type V = RelativeMachineState<Architecture>;

    open spec fn view(&self) -> RelativeMachineState<Architecture> {
        RelativeMachineState { processor: self.processor, memory_mutations: self.memory_mutations@ }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[verifier::external_derive]
pub enum MemoryDelta<'memory, Architecture: ProcessorArchitecture> {
    PermissionAssignment { addresses: Range<u64>, permission: Architecture::PagePermission },
    ValueAssignment { start: u64, bytes: Cow<'memory, [u8]> },
}

pub trait InstructionBehavior<Architecture: ProcessorArchitecture>: Sized {
    spec fn instruction(self) -> Architecture::Instruction;

    spec fn behavior(
        self,
        before: RelativeMachineState<Architecture>,
        instruction_bytes: Seq<u8>,
    ) -> (after: RelativeMachineState<Architecture>);

    /// What the behavior expects the processor to hold after the instruction.
    spec fn processor_state_expectation(
        self,
        before: RelativeMachineState<Architecture>,
        instruction_bytes: Seq<u8>,
    ) -> Architecture::ProcessorStateExpectation;

    /// Establishes that every behavior the architecture lists for an instruction is a behavior of that instruction.
    proof fn lemma_known_behaviors_are_of_the_instruction(
        instruction: Architecture::Instruction,
        index: int,
    ) where Architecture: ProcessorArchitecture<PreciseInstruction = Self>
        requires
            0 <= index < Architecture::known_behaviors(instruction).len(),
        ensures
            (#[trigger] Architecture::known_behaviors(instruction)[index]).instruction()
                == instruction,
    ;
}

/// The code that computes what one precise instruction does, as its behavior says.
pub trait PreciseInstructionSimulator<Architecture: ProcessorArchitecture>: InstructionBehavior<
    Architecture,
> {
    type Error;

    /// Simulates applying this instruction to the given processor + memory.
    ///
    /// The processor expected afterwards is returned, memory changes are given to the memory sink.
    fn simulate<SinkError>(
        &self,
        processor: &Architecture::ProcessorState,
        memory: MemorySnapshot<'_, '_, Architecture>,
        instruction_bytes: &[u8],
        memory_sink: &mut impl for <'delta>Sink<
            MemoryDelta<'delta, Architecture>,
            Error = SinkError,
        >,
    ) -> (simulated: Result<
        Architecture::ProcessorStateExpectation,
        ExecuteToSinkError<Self::Error, SinkError>,
    >)
        requires
            are_instruction_bytes_of::<Architecture>(instruction_bytes@, self.instruction()),
        ensures
            old(memory_sink).received().is_prefix_of(final(memory_sink).received()),
            simulated matches Ok(expectation) ==> {
                let after = self.behavior(
                    RelativeMachineState {
                        processor: *processor,
                        memory_mutations: memory.mutations@,
                    },
                    instruction_bytes@,
                );
                &&& expectation == self.processor_state_expectation(
                    RelativeMachineState {
                        processor: *processor,
                        memory_mutations: memory.mutations@,
                    },
                    instruction_bytes@,
                )
                &&& Architecture::is_expected(after.processor, expectation)
                &&& exists|other: Architecture::ProcessorState|
                    !#[trigger] Architecture::is_expected(other, expectation)
                &&& are_same_assignments(
                    after.memory_mutations,
                    memory.mutations@ + final(memory_sink).received().skip(
                        old(memory_sink).received().len() as int,
                    ),
                )
            },
        no_unwind
    ;

    /// The machine code bytes of a single instruction.
    ///
    /// This defines which instruction to perform and its inline parameters.
    type InstructionBytes: ByteArrayRef;

    /// Returns the instruction that the processor runs next and its instruction bytes, or nothing where it has none.
    fn read_next_instruction(
        processor: &Architecture::ProcessorState,
        memory: MemorySnapshot<'_, '_, Architecture>,
    ) -> (next: Option<(Architecture::Instruction, Self::InstructionBytes)>)
        ensures
            match next_instruction(
                RelativeMachineState { processor: *processor, memory_mutations: memory.mutations@ },
            ) {
                Ok((instruction, instruction_bytes)) => next matches Some((read, read_bytes))
                    && read == instruction && read_bytes@ == instruction_bytes,
                Err(_) => next is None,
            },
        no_unwind
    ;
}

/// An error from running one instruction with a memory sink: the instruction's own error, or the sink's.
#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum ExecuteToSinkError<InstructionError, SinkError> {
    #[error(transparent)]
    Instruction(InstructionError),
    #[error(transparent)]
    MemorySink(SinkError),
}

/// Whether the two changes assign the same thing to the same addresses.
pub open spec fn is_same_assignment<Architecture: ProcessorArchitecture>(
    first: MemoryDelta<'_, Architecture>,
    second: MemoryDelta<'_, Architecture>,
) -> bool {
    match (first, second) {
        (
            MemoryDelta::PermissionAssignment { addresses, permission },
            MemoryDelta::PermissionAssignment {
                addresses: second_addresses,
                permission: second_permission,
            },
        ) => addresses == second_addresses && permission == second_permission,
        (
            MemoryDelta::ValueAssignment { start, bytes },
            MemoryDelta::ValueAssignment { start: second_start, bytes: second_bytes },
        ) => start == second_start && bytes@ == second_bytes@,
        _ => false,
    }
}

/// Whether the two lists hold the same assignments in the same order.
pub open spec fn are_same_assignments<Architecture: ProcessorArchitecture>(
    first: Seq<MemoryDelta<'_, Architecture>>,
    second: Seq<MemoryDelta<'_, Architecture>>,
) -> bool {
    &&& first.len() == second.len()
    &&& forall|index: int|
        0 <= index < first.len() ==> is_same_assignment(#[trigger] first[index], second[index])
}

/// What a behavior expects an instruction to leave behind.
#[derive(Clone)]
pub struct ExecutionStateExpectation<'memory, Architecture: ProcessorArchitecture> {
    pub processor: Architecture::ProcessorStateExpectation,
    /// The changes expected to have been applied to the memory (as if it started from a fully zeroed out state), in chronological order.
    pub memory_mutations: Vec<MemoryDelta<'memory, Architecture>>,
}

/// Memory as the mutations applied to it from a fully zeroed out state, in chronological order.
pub struct MemorySnapshot<'snapshot, 'memory, Architecture: ProcessorArchitecture> {
    pub mutations: &'snapshot [MemoryDelta<'memory, Architecture>],
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_processor_architecture_default {
    ProcessorState::lemma_to_bytes_has_one_length,
    crate::calling_convention::group_calling_convention,
}

} // verus!
