#![no_std]

pub mod calling_convention;

extern crate alloc;

mod foreign_implementation {
    #[path = "vector/implementation.rs"]
    mod vector;
}

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::ops::Range;
use core::ptr;

use rangemap::RangeMap;
use thiserror::Error;
use vstd::prelude::*;
use wcontainers_memory_shard::{Access, MemoryPermissions};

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
    type PagePermission: Copy + Eq;

    /// An instruction at its most granular division.
    ///
    /// On A64 this is an [instruction variant](https://developer.arm.com/documentation/ddi0487/mc/-Part-C-The-AArch64-Instruction-Set/-Chapter-C1-The-A64-Instruction-Set/-C1-1-About-the-A64-instruction-set#:~:text=each%20syntax%20is%20an%20instruction%20variant), on x86 an [instruction form](https://intelxed.github.io/ref-manual/group__IFORM.html).
    type Instruction: Copy + Eq;

    /// An instruction with a specific pinned behavior that should be expected of it.
    // VERUS: no trait that refers back to itself, so code that simulates states `PreciseInstructionSimulator` itself.
    type PreciseInstruction: Copy + Eq;

    // VERUS: no `impl Trait` in a trait, so each returned iterator is a named type.
    type Instructions: Iterator<Item = Self::Instruction>;

    type KnownBehaviors: Iterator<Item = Self::PreciseInstruction>;

    /// The addresses a program can use.
    const ADDRESSABLE: Range<u64>;

    const DEFAULT_PERMISSION: Self::PagePermission;

    /// Returns the set of instructions of the architecture.
    fn list_instructions() -> Self::Instructions
        no_unwind
    ;

    /// Returns the set of behaviors a chip is known to show for the instruction.
    fn list_known_behaviors(instruction: Self::Instruction) -> Self::KnownBehaviors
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
pub trait ProcessorState: Clone + Eq {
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
#[derive(Clone)]
pub struct ExecutionState<'memory, Architecture: ProcessorArchitecture> {
    pub processor: Architecture::ProcessorState,
    /// The changes that have been applied to the memory (as if it started from a fully zeroed out state), in chronological order.
    pub memory_mutations: Vec<MemoryDelta<'memory, Architecture>>,
}

// VERUS: a spec cannot build a `Vec`, so the state has this form for proofs, with the changes as a sequence.
impl<Architecture: ProcessorArchitecture> View for ExecutionState<'static, Architecture> {
    type V = RelativeMachineState<Architecture>;

    open spec fn view(&self) -> RelativeMachineState<Architecture> {
        RelativeMachineState { processor: self.processor, memory_mutations: self.memory_mutations@ }
    }
}

#[derive(Clone, PartialEq, Eq)]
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
}

/// The code that computes what one precise instruction does, as its behavior says.
pub trait PreciseInstructionSimulator<Architecture: ProcessorArchitecture>: InstructionBehavior<
    Architecture,
> {
    type Error;

    /// Simulates applying this instruction to the given processor + memory.
    ///
    /// The processor expected afterwards is returned, memory changes are given to the memory sink.
    fn simulate<Sink: MemorySink<Architecture>>(
        &self,
        processor: &Architecture::ProcessorState,
        memory: MemorySnapshot<'_, '_, Architecture>,
        instruction_bytes: &[u8],
        memory_sink: &mut Sink,
    ) -> (simulated: Result<
        Architecture::ProcessorStateExpectation,
        ExecuteToSinkError<Self::Error, Sink::Error>,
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
}

// VERUS: no contract on what a closure has received, so the memory sink is a trait.
pub trait MemorySink<Architecture: ProcessorArchitecture> {
    type Error;

    /// Every memory change this sink has received, in order.
    spec fn received(&self) -> Seq<MemoryDelta<'static, Architecture>>;

    /// Processes one memory change.
    fn receive(&mut self, mutation: MemoryDelta<'_, Architecture>) -> (received: Result<
        (),
        Self::Error,
    >)
        ensures
            match received {
                Ok(()) => {
                    &&& final(self).received().len() == old(self).received().len() + 1
                    &&& final(self).received().drop_last() == old(self).received()
                    &&& is_same_assignment(final(self).received().last(), mutation)
                },
                Err(_) => final(self).received() == old(self).received(),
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

impl<Architecture: ProcessorArchitecture> MemorySnapshot<'_, '_, Architecture> {
    /// Gives the memory sink each mutation that turns this snapshot into the new one, bytes before permissions.
    pub fn diff<Sink: MemorySink<Architecture>>(
        &self,
        new: &Self,
        memory_sink: &mut Sink,
    ) -> Result<(), Sink::Error> {
        let (old, new) = (self.mutations, new.mutations);
        /// Returns whether the two mutations assign the same thing to the same addresses, the same slice of bytes first.
        fn is_same_mutation<Architecture: ProcessorArchitecture>(
            first: &MemoryDelta<'_, Architecture>,
            second: &MemoryDelta<'_, Architecture>,
        ) -> bool {
            match (first, second) {
                (
                    MemoryDelta::PermissionAssignment {
                        addresses: first_addresses,
                        permission: first_permission,
                    },
                    MemoryDelta::PermissionAssignment {
                        addresses: second_addresses,
                        permission: second_permission,
                    },
                ) => first_addresses == second_addresses && first_permission == second_permission,
                (
                    MemoryDelta::ValueAssignment {
                        start: first_start,
                        bytes: first_bytes,
                    },
                    MemoryDelta::ValueAssignment {
                        start: second_start,
                        bytes: second_bytes,
                    },
                ) => {
                    first_start == second_start
                        && (ptr::eq(&**first_bytes, &**second_bytes) || first_bytes == second_bytes)
                }
                _ => false,
            }
        }

        /// Records the addresses an unpaired mutation reaches: the bytes it writes, or that it assigns a permission.
        // VERUS: no closure that captures a mutable reference, so what is recorded is passed in.
        fn add_unpaired(
            mutation: &MemoryDelta<'_, impl ProcessorArchitecture>,
            written: &mut Vec<Range<u128>>,
            has_unpaired_permission: &mut bool,
        ) {
            match mutation {
                MemoryDelta::ValueAssignment { start, bytes } => {
                    let end = u128::from(*start) + bytes.len() as u128;
                    // A write that runs past the last address goes on from zero, in a second range.
                    let ranges_around_wrap = [
                        u128::from(*start)..end.min(ADDRESSES_END),
                        0..end.saturating_sub(ADDRESSES_END),
                    ];
                    written.extend(
                        ranges_around_wrap
                            .into_iter()
                            .filter(|addresses| !addresses.is_empty()),
                    );
                }
                MemoryDelta::PermissionAssignment { addresses, .. } => {
                    *has_unpaired_permission |= !addresses.is_empty();
                }
            }
        }

        /// Writes into `rendered` what the mutations leave at its addresses from `start` on, which is zero where none wrote.
        fn resolve_bytes(
            mutations: &[MemoryDelta<'_, impl ProcessorArchitecture>],
            start: u64,
            length: usize,
            rendered: &mut Vec<u8>,
        ) {
            rendered.clear();
            rendered.resize(length, u8::MIN);
            for mutation in mutations {
                if let MemoryDelta::ValueAssignment {
                    start: mutation_start,
                    bytes,
                } = mutation
                {
                    // Addresses wrap after the last one, so the offsets are taken modulo 2^64.
                    let rendered_start_in_bytes = start.wrapping_sub(*mutation_start);
                    let bytes_start_in_rendered = mutation_start.wrapping_sub(start);
                    if rendered_start_in_bytes < bytes.len() as u64 {
                        let copied = (bytes.len() - rendered_start_in_bytes as usize).min(length);
                        rendered[..copied]
                            .copy_from_slice(&bytes[rendered_start_in_bytes as usize..][..copied]);
                    } else if bytes_start_in_rendered < length as u64 {
                        let copied = bytes.len().min(length - bytes_start_in_rendered as usize);
                        rendered[bytes_start_in_rendered as usize..][..copied]
                            .copy_from_slice(&bytes[..copied]);
                    }
                }
            }
        }

        /// Returns the permission of every range of addresses once the mutations are applied, keyed by address range.
        fn resolve_permissions<Architecture: ProcessorArchitecture>(
            mutations: &[MemoryDelta<'_, Architecture>],
        ) -> RangeMap<u64, Architecture::PagePermission> {
            let mut rendered = RangeMap::new();
            for mutation in mutations {
                if let MemoryDelta::PermissionAssignment {
                    addresses,
                    permission,
                } = mutation
                    && !addresses.is_empty()
                {
                    rendered.insert(addresses.clone(), *permission);
                }
            }
            rendered
        }

        // Mutations both lists make in the same order leave the same memory wherever no other mutation reaches, so only
        // what the unpaired mutations reach can differ.
        const ADDRESSES_END: u128 = 1 << u64::BITS;
        let (mut written, mut has_unpaired_permission) = (Vec::new(), false);
        let mut rest = new;
        for mutation in old {
            match rest
                .iter()
                .position(|other| is_same_mutation(mutation, other))
            {
                Some(index) => {
                    for skipped in &rest[..index] {
                        add_unpaired(skipped, &mut written, &mut has_unpaired_permission);
                    }
                    rest = &rest[index + 1..];
                }
                None => add_unpaired(mutation, &mut written, &mut has_unpaired_permission),
            }
        }
        for unpaired in rest {
            add_unpaired(unpaired, &mut written, &mut has_unpaired_permission);
        }
        written.sort_unstable_by_key(|addresses| addresses.start);
        // Overlapping and touching ranges become one, so that each address is compared once.
        written.dedup_by(|addresses, merged| {
            let touching = addresses.start <= merged.end;
            if touching {
                merged.end = merged.end.max(addresses.end);
            }
            touching
        });
        let (mut old_bytes, mut new_bytes) = (Vec::new(), Vec::new());
        for addresses in written {
            let start = addresses.start as u64;
            let length = (addresses.end - addresses.start) as usize;
            resolve_bytes(old, start, length, &mut old_bytes);
            resolve_bytes(new, start, length, &mut new_bytes);
            let is_same_at = |offset: &usize| old_bytes[*offset] == new_bytes[*offset];
            // Each run of bytes the two lists leave different is one mutation.
            let mut run_end = usize::MIN;
            while let Some(run_start) = (run_end..length).find(|offset| !is_same_at(offset)) {
                run_end = (run_start..length).find(is_same_at).unwrap_or(length);
                memory_sink.receive(MemoryDelta::ValueAssignment {
                    start: start + run_start as u64,
                    bytes: Cow::Borrowed(&new_bytes[run_start..run_end]),
                })?;
            }
        }
        if !has_unpaired_permission {
            return Ok(());
        }
        let old_permissions = resolve_permissions(old);
        let new_permissions = resolve_permissions(new);
        let mut bounds: Vec<u64> = old_permissions
            .iter()
            .chain(new_permissions.iter())
            .flat_map(|(addresses, _)| [addresses.start, addresses.end])
            .collect();
        bounds.sort_unstable();
        bounds.dedup();
        let read_permission = |permissions: &RangeMap<u64, Architecture::PagePermission>,
                               address| {
            *permissions
                .get(&address)
                .unwrap_or(&Architecture::DEFAULT_PERMISSION)
        };
        // Between two neighboring bounds each list leaves one permission.
        let mut bounds = bounds.into_iter();
        let Some(mut start) = bounds.next() else {
            return Ok(());
        };
        for end in bounds {
            let addresses = start..end;
            start = end;
            let permission = read_permission(&new_permissions, addresses.start);
            if read_permission(&old_permissions, addresses.start) != permission {
                memory_sink.receive(MemoryDelta::PermissionAssignment {
                    addresses,
                    permission,
                })?;
            }
        }
        Ok(())
    }
}

/// Two snapshots are equal when they hold the same memory, regardless of the order of mutations.
impl<Architecture: ProcessorArchitecture> PartialEq for MemorySnapshot<'_, '_, Architecture> {
    fn eq(&self, other: &Self) -> bool {
        // VERUS: no closure that captures a mutable reference, so the mutations are collected and counted.
        let mut mutations: Vec<MemoryDelta<'_, Architecture>> = Vec::new();
        // The sink fails only on a change it is given, so a failure means the two memories differ.
        self.diff(other, &mut mutations).is_ok() && mutations.is_empty()
    }
}

impl<Architecture: ProcessorArchitecture> Eq for MemorySnapshot<'_, '_, Architecture> {}

/// Two states are equal when they hold the same processor and the same memory.
impl<Architecture: ProcessorArchitecture> PartialEq for ExecutionState<'_, Architecture> {
    fn eq(&self, other: &Self) -> bool {
        self.processor == other.processor && self.memory() == other.memory()
    }
}

impl<Architecture: ProcessorArchitecture> Eq for ExecutionState<'_, Architecture> {}

impl<'memory, Architecture: ProcessorArchitecture> ExecutionState<'memory, Architecture> {
    /// Returns the memory of this state.
    pub fn memory(&self) -> MemorySnapshot<'_, 'memory, Architecture> {
        MemorySnapshot {
            mutations: &self.memory_mutations,
        }
    }

    /// Returns whether this observed state has the memory and every processor value the expectation holds.
    pub fn meets_expectations(
        &self,
        expectation: &ExecutionStateExpectation<'_, Architecture>,
    ) -> bool {
        self.memory() == expectation.memory()
            && Architecture::meets_expectations(&self.processor, &expectation.processor)
    }
}

/// Two expectations are equal when they hold the same processor expectation and the same memory.
impl<Architecture: ProcessorArchitecture> PartialEq
    for ExecutionStateExpectation<'_, Architecture>
{
    fn eq(&self, other: &Self) -> bool {
        self.processor == other.processor && self.memory() == other.memory()
    }
}

impl<Architecture: ProcessorArchitecture> Eq for ExecutionStateExpectation<'_, Architecture> {}

impl<'memory, Architecture: ProcessorArchitecture>
    ExecutionStateExpectation<'memory, Architecture>
{
    /// Returns the memory this expectation holds.
    pub fn memory(&self) -> MemorySnapshot<'_, 'memory, Architecture> {
        MemorySnapshot {
            mutations: &self.memory_mutations,
        }
    }
}
