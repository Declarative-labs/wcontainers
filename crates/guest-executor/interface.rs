#![no_std]

use vstd::prelude::*;
use wcontainers_interrupter::InterruptFlag;
use wcontainers_logical_core::TranslationLookasideBuffer;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::{Access, MemoryShard};
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::{
    InstructionBehavior, MemoryDelta, ProcessorArchitecture, ProcessorState, RelativeMachineState,
};
use wcontainers_volatile_bytes::memory_allocation::MemoryWrite;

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

    spec fn supported_instructions(&self) -> Seq<Architecture::PreciseInstruction>;

    // VERUS: stepping a standard iterator cannot say `no_unwind`, so the supported instructions are a slice and not an iterator.
    fn list_supported_instructions(&self) -> (supported: &[Architecture::PreciseInstruction])
        ensures
            supported@ == self.supported_instructions(),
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
        memory_writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
        // we have to pass memory in as a parameter since the executed instructions might touch memory directly (as opposed to through a syscall),
        // so the values need to be immediately available.
        memory_capabilities: &MemoryCapabilities,
        precise_instruction_set: &PreciseSet,
        processor_state: &mut Architecture::ProcessorState,
    ) -> (stopped: Stop<Flag::InterruptReceipt>) where
        Architecture::PreciseInstruction: InstructionBehavior<Architecture>,

        requires
            old(core).memory_capabilities() == *memory_capabilities,
            wcontainers_logical_core::has_joined_every_address_space(
                old(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            forall|instruction: Architecture::Instruction|
                self.supported_instructions().contains(
                    #[trigger] precise_instruction_set.pinned_behavior(instruction),
                ),
        ensures
            old(memory_writer).writer_logs@.identifiers().submap_of(
                final(memory_writer).writer_logs@.identifiers(),
            ),
            final(core).index() == old(core).index(),
            final(core).machine() == old(core).machine(),
            final(core).allocation_log_sequence() == old(core).allocation_log_sequence(),
            final(core).memory_capabilities() == *memory_capabilities,
            wcontainers_logical_core::copies_only_through(
                old(core).translation_lookaside_buffer(),
                final(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            stopped matches Stop::Interrupt(interrupt_receipt)
                ==> self.interrupt_flag().was_interrupted(interrupt_receipt),
            exists|
                processors: Seq<Architecture::ProcessorState>,
                write_logs: Seq<Seq<MemoryWrite>>,
                instruction_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
                data_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
            |
                {
                    &&& #[trigger] steps(
                        *precise_instruction_set,
                        final(core).translation_lookaside_buffer(),
                        *memory_capabilities,
                        processors,
                        instruction_memory,
                        data_memory,
                        write_logs,
                    )
                    &&& processors[0] == *old(processor_state)
                    &&& processors.last() == *final(processor_state)
                    &&& write_logs[0] == old(memory_writer).writer_logs@.write_log_sequence()
                    &&& write_logs.last() == final(memory_writer).writer_logs@.write_log_sequence()
                    &&& is_expected_stop::<Architecture, _>(processors, stopped)
                },
        no_unwind
    ;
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
    write_logs: Seq<Seq<MemoryWrite>>,
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    &&& write_logs.len() == processors.len()
    &&& forall|index: int|
        0 <= index < processors.len() - 1 ==> {
            let (processor, log, next_log) = (
                processors[index],
                write_logs[index],
                write_logs[index + 1],
            );
            let before = RelativeMachineState { processor, memory_mutations: data_memory[index] };
            let after = wcontainers_precise_instruction_set::state_after(
                precise_instruction_set,
                before,
                instruction_memory[index],
            );
            let stored = after.memory_mutations.skip(data_memory[index].len() as int).map_values(
                |change: MemoryDelta<'static, Architecture>|
                    match change {
                        MemoryDelta::ValueAssignment { start, bytes } => Seq::new(
                            bytes@.len(),
                            |offset: int| ((start + offset) as u64, bytes@[offset]),
                        ),
                        MemoryDelta::PermissionAssignment { .. } => Seq::empty(),
                    },
            ).flatten();
            let written = next_log.skip(log.len() as int);
            &&& reads(
                copies,
                memory_capabilities,
                #[trigger] instruction_memory[index],
                Access::Execute,
                log,
            )
            &&& reads(copies, memory_capabilities, data_memory[index], Access::Read, log)
            &&& forall|earlier_instruction_memory: Seq<_>, earlier_data_memory: Seq<_>|
                reads(copies, memory_capabilities, earlier_instruction_memory, Access::Execute, log)
                    && reads(copies, memory_capabilities, earlier_data_memory, Access::Read, log)
                    ==> wcontainers_precise_instruction_set::state_after(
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
            &&& log.is_prefix_of(next_log)
            &&& written.len() == stored.len()
            &&& forall|byte: int|
                0 <= byte < stored.len() ==> wcontainers_logical_core::copy_wrote_value(
                    copies,
                    memory_capabilities,
                    stored[byte].0,
                    stored[byte].1,
                    #[trigger] written[byte],
                )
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
    write_log: Seq<MemoryWrite>,
) -> bool {
    forall|index: int|
        0 <= index < changes.len() ==> match #[trigger] changes[index] {
            MemoryDelta::ValueAssignment { start, bytes } => forall|offset: int|
                0 <= offset < bytes@.len() ==> #[trigger] wcontainers_logical_core::copy_read_value(
                    copies,
                    memory_capabilities,
                    (start + offset) as u64,
                    bytes@[offset],
                    access,
                    write_log,
                ),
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
