#![no_std]

use vstd::prelude::*;
use wcontainers_interrupter::InterruptFlag;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::Access;
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::ProcessorArchitecture;

verus! {

/// The thing responsible for executing guest instructions.
pub trait GuestExecutor<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    Interrupter: wcontainers_interrupter::Interrupter,
> {
    type ProcessorException;

    type RunError;

    // VERUS: no `impl Trait` in a trait, so the returned execution is a named type.
    type Execution<'execution>: Execution<
        Architecture,
        Self::ProcessorException,
        Self::RunError,
        Memory,
        Interrupter::InterruptFlag,
    > where Self: 'execution, Interrupter: 'execution;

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
    ProcessorException,
    Error,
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
        // we have to pass memory in as a parameter since the executed instructions might touch memory directly (as opposed to through a syscall),
        // so the values need to be immediately available.
        memory_capabilities: &MemoryCapabilities,
        precise_instruction_set: &PreciseSet,
        processor_state: &mut Architecture::ProcessorState,
    ) -> (stopped: Result<Stop<ProcessorException, Flag::InterruptReceipt>, Error>)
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
            final(core).index() == old(core).index(),
            final(core).machine() == old(core).machine(),
            final(core).allocation_log_sequence() == old(core).allocation_log_sequence(),
            final(core).memory_capabilities() == *memory_capabilities,
            wcontainers_logical_core::copies_only_through(
                old(core).translation_lookaside_buffer(),
                final(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            stopped matches Ok(Stop::Interrupt(interrupt_receipt))
                ==> self.interrupt_flag().was_interrupted(interrupt_receipt),
        no_unwind
    ;
}

/// Why a run stopped.
pub enum Stop<ProcessorException, InterruptReceipt> {
    /// A guest instruction made a system call.
    SystemCall,
    /// A guest instruction's access was refused, a sign that it may be a bad one.
    MemoryFault { address: u64, access: Access },
    /// A guest instruction raised an exception other than a system call or a memory fault.
    ProcessorException(ProcessorException),
    /// The execution's interrupter stopped it.
    Interrupt(InterruptReceipt),
}

} // verus!
