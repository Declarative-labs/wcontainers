#![no_std]

use vstd::prelude::*;
use wcontainers_core_preempter::CorePreempter;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_interrupter::{InterruptFlag, Interrupter};
use wcontainers_logical_core::TranslationLookasideBuffer;
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{Access, MemoryShard};
use wcontainers_memory_write_logs::memory_writer::{MemoryWriter as _, MemoryWriterState};
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::{
    InstructionBehavior, MemoryDelta, ProcessorArchitecture, ProcessorState, RelativeMachineState,
};

verus! {

/// The thing responsible for executing guest instructions.
pub trait GuestExecutor<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    Interrupter: wcontainers_interrupter::Interrupter,
> {
    // VERUS: no `impl Trait` in a trait, so the returned execution is a named type.
    type Execution<'execution>: Execution<Architecture, Memory, Interrupter::InterruptFlag> where
        Self: 'execution,
        Interrupter: 'execution,
    ;

    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type SupportedInstructions<'executor>: InfallibleIterator<
        Item = Architecture::PreciseInstruction,
    > where Self: 'executor;

    spec fn supported_instructions(&self) -> Seq<Architecture::PreciseInstruction>;

    fn list_supported_instructions(&self) -> (supported: Self::SupportedInstructions<'_>)
        ensures
            supported.remaining() == self.supported_instructions(),
        no_unwind
    ;

    fn prepare_execution<'execution>(&'execution mut self) -> (prepared: (
        Self::Execution<'execution>,
        Interrupter,
    ))
        ensures
            prepared.1.is_paired_with(prepared.0.interrupt_flag()),
            prepared.1.may_request_interrupt(),
            prepared.0.supported_instructions() == old(self).supported_instructions(),
            final(self).supported_instructions() == old(self).supported_instructions(),
        no_unwind
    ;
}

/// One run of guest instructions.
pub trait Execution<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    Flag: InterruptFlag,
>: Sized {
    spec fn interrupt_flag(self) -> Flag;

    spec fn supported_instructions(self) -> Seq<Architecture::PreciseInstruction>;

    /// Runs guest instructions on the processor state through the task's memory capabilities until one stops, and returns why.
    fn run<
        MemoryCapabilities: MemoryCapabilityTable<Memory>,
        Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
        PreciseSet: PreciseInstructionSet<Architecture>,
    >(
        self,
        core: &mut Core,
        memory_writer: &mut MemoryWriterOf<Memory>,
        // we have to pass memory in as a parameter since the executed instructions might touch memory directly (as opposed to through a syscall),
        // so the values need to be immediately available.
        memory_capabilities: &MemoryCapabilities,
        precise_instruction_set: &PreciseSet,
        processor_state: &mut Architecture::ProcessorState,
    ) -> (stopped: Stop<Flag::InterruptReceipt>) where
        Architecture::PreciseInstruction: InstructionBehavior<Architecture>,
        <Core::Preempter as CorePreempter>::Interrupter: Interrupter<InterruptFlag = Flag>,

        requires
            exists|
                before: Core::Preempter,
                interrupter: <Core::Preempter as CorePreempter>::Interrupter,
                quantum: <Core::Preempter as CorePreempter>::Quantum,
            |
                old(core).preempter() == #[trigger] before.after_arm(interrupter, quantum)
                    && interrupter.is_paired_with(self.interrupt_flag()),
            old(core).preempter().bound_core_index() == old(core).index(),
            old(core).memory_capabilities() == *memory_capabilities,
            wcontainers_logical_core::has_joined_every_address_space(
                old(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            forall|instruction: Architecture::Instruction|
                self.supported_instructions().contains(
                    #[trigger] precise_instruction_set.pinned_behavior(instruction),
                ),
            wcontainers_logical_core::may_access_memory_capabilities(
                old(memory_writer).writer_state(),
                *memory_capabilities,
            ),
        ensures
            final(core).index() == old(core).index(),
            final(core).machine() == old(core).machine(),
            final(core).allocation_log_sequence() == old(core).allocation_log_sequence(),
            final(core).preempter() == old(core).preempter(),
            final(core).memory_capabilities() == *memory_capabilities,
            wcontainers_logical_core::copies_only_through(
                old(core).translation_lookaside_buffer(),
                final(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            stopped matches Stop::Interrupt(interrupt_receipt)
                ==> self.interrupt_flag().was_interrupted(interrupt_receipt),
            executes(
                *precise_instruction_set,
                final(core).translation_lookaside_buffer(),
                *memory_capabilities,
                *final(processor_state),
                *old(processor_state),
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                stopped,
            ),
        no_unwind
    ;
}

/// Whether running instructions on the core's copies took the processor and the memory writer from the first states to the last and ended in the stop.
pub open spec fn executes<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    InterruptReceipt,
>(
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    processor_after: Architecture::ProcessorState,
    processor_before: Architecture::ProcessorState,
    writer_after: MemoryWriterState,
    writer_before: MemoryWriterState,
    stopped: Stop<InterruptReceipt>,
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    exists|
        processors: Seq<Architecture::ProcessorState>,
        writer_states: Seq<MemoryWriterState>,
        instruction_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
        data_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
    |
        {
            &&& #[trigger] steps(
                precise_instruction_set,
                copies,
                memory_capabilities,
                processors,
                instruction_memory,
                data_memory,
                writer_states,
            )
            &&& processors[0] == processor_before
            &&& processors.last() == processor_after
            &&& writer_states[0] == writer_before
            &&& writer_states.last() == writer_after
            &&& is_expected_stop::<Architecture, _>(processors, stopped)
        }
}

/// Whether each processor after the first is the one before it after one instruction, fetched and run on what the core's copies had.
pub open spec fn steps<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    processors: Seq<Architecture::ProcessorState>,
    instruction_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
    data_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
    writer_states: Seq<MemoryWriterState>,
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    &&& writer_states.len() == processors.len()
    &&& forall|index: int|
        0 <= index < processors.len() - 1 ==> {
            let processor = processors[index];
            let before = RelativeMachineState { processor, memory_mutations: data_memory[index] };
            let after = wcontainers_precise_instruction_set::state_after(
                precise_instruction_set,
                before,
                instruction_memory[index],
            );
            let stored = assigned_bytes(
                after.memory_mutations.skip(data_memory[index].len() as int),
            );
            &&& exists|fetched: MemoryWriterState, loaded: MemoryWriterState|
                {
                    &&& reads(
                        copies,
                        memory_capabilities,
                        #[trigger] instruction_memory[index],
                        Access::Execute,
                        fetched,
                        writer_states[index],
                    )
                    &&& #[trigger] reads(
                        copies,
                        memory_capabilities,
                        data_memory[index],
                        Access::Read,
                        loaded,
                        fetched,
                    )
                    &&& accesses_bytes(
                        copies,
                        memory_capabilities,
                        stored,
                        Access::Write,
                        writer_states[index + 1],
                        loaded,
                    )
                }
            &&& forall|earlier_instruction_memory: Seq<_>, earlier_data_memory: Seq<_>|
                (exists|fetched: MemoryWriterState, loaded: MemoryWriterState|
                    reads(
                        copies,
                        memory_capabilities,
                        earlier_instruction_memory,
                        Access::Execute,
                        fetched,
                        writer_states[index],
                    ) && #[trigger] reads(
                        copies,
                        memory_capabilities,
                        earlier_data_memory,
                        Access::Read,
                        loaded,
                        fetched,
                    )) ==> wcontainers_precise_instruction_set::state_after(
                    precise_instruction_set,
                    RelativeMachineState {
                        processor,
                        memory_mutations: earlier_data_memory + data_memory[index],
                    },
                    earlier_instruction_memory + instruction_memory[index],
                ) == RelativeMachineState {
                    processor: processors[index + 1],
                    memory_mutations: earlier_data_memory + after.memory_mutations,
                }
        }
}

/// Whether each byte the changes assign was read through a copy the core holds that allows the access, and each permission is a copy's.
pub open spec fn reads<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    changes: Seq<MemoryDelta<'static, Architecture>>,
    access: Access,
    after: MemoryWriterState,
    before: MemoryWriterState,
) -> bool {
    &&& accesses_bytes(copies, memory_capabilities, assigned_bytes(changes), access, after, before)
    &&& forall|index: int|
        0 <= index < changes.len() ==> match #[trigger] changes[index] {
            MemoryDelta::ValueAssignment { .. } => true,
            MemoryDelta::PermissionAssignment { addresses, permission } => exists|
                any_access: Access,
                start_in_task: u64,
                start: u64,
                shard: MemoryShard<Memory::View>,
            | #[trigger]
                wcontainers_logical_core::copy_allows_access(
                    copies,
                    memory_capabilities,
                    start_in_task,
                    start,
                    shard,
                    addresses.start,
                    (addresses.end - addresses.start) as u64,
                    any_access,
                ) && Architecture::page_permission(shard.permissions) == permission,
        }
}

/// Whether the memory writer accessed each byte at its address, in order, through a copy the core holds that allows the access.
pub open spec fn accesses_bytes<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    bytes: Seq<(u64, u8)>,
    access: Access,
    after: MemoryWriterState,
    before: MemoryWriterState,
) -> bool {
    exists|states: Seq<MemoryWriterState>|
        {
            &&& #[trigger] states.len() == bytes.len() + 1
            &&& states[0] == before
            &&& states.last() == after
            &&& forall|index: int|
                0 <= index < bytes.len() ==> if access is Write {
                    wcontainers_logical_core::copy_wrote_value(
                        copies,
                        memory_capabilities,
                        bytes[index].0,
                        bytes[index].1,
                        #[trigger] states[index + 1],
                        states[index],
                    )
                } else {
                    wcontainers_logical_core::copy_read_value(
                        copies,
                        memory_capabilities,
                        bytes[index].0,
                        bytes[index].1,
                        access,
                        #[trigger] states[index + 1],
                        states[index],
                    )
                }
        }
}

/// The address and value of each byte the changes assign, in order.
pub open spec fn assigned_bytes<Architecture: ProcessorArchitecture>(
    changes: Seq<MemoryDelta<'static, Architecture>>,
) -> Seq<(u64, u8)> {
    changes.map_values(
        |change: MemoryDelta<'static, Architecture>|
            match change {
                MemoryDelta::ValueAssignment { start, bytes } => Seq::new(
                    bytes@.len(),
                    |offset: int| ((start + offset) as u64, bytes@[offset]),
                ),
                MemoryDelta::PermissionAssignment { .. } => Seq::empty(),
            },
    ).flatten()
}

/// Whether the stop is the one the processors call for: an exception that the last one holds, or an interrupt with none.
pub open spec fn is_expected_stop<Architecture: ProcessorArchitecture, InterruptReceipt>(
    processors: Seq<Architecture::ProcessorState>,
    stopped: Stop<InterruptReceipt>,
) -> bool {
    let last = processors.len() - 1;
    let raised = processors[last].exception_cause() is Some;
    &&& last > 0
    &&& forall|index: int|
        0 < index < last ==> (#[trigger] processors[index]).exception_cause() is None
    &&& match stopped {
        Stop::Exception => raised,
        Stop::Interrupt(_) => !raised,
    }
}

/// Why a run stopped.
pub enum Stop<InterruptReceipt> {
    /// A guest instruction raised an exception, which the processor state holds.
    Exception,
    /// The execution's interrupter stopped it.
    Interrupt(InterruptReceipt),
}

} // verus!
