#![no_std]

use vstd::prelude::*;
use wcontainers_interrupter::InterruptFlag;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::Access;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// The thing responsible for executing guest instructions.
pub trait GuestExecutor<
    MemoryView: VolatileBytes,
    Interrupter: wcontainers_interrupter::Interrupter,
> {
    type ProcessorState;

    type ProcessorException;

    type RunError;

    // VERUS: no `impl Trait` in a trait, so the returned execution is a named type.
    type Execution<'execution>: Execution<
        Self::ProcessorState,
        Self::ProcessorException,
        Self::RunError,
        MemoryView,
        Interrupter::InterruptFlag,
    > where Self: 'execution, Interrupter: 'execution;

    fn prepare_execution<'execution>(
        &'execution mut self,
        processor_state: Self::ProcessorState,
    ) -> (prepared: (Self::Execution<'execution>, Interrupter))
        ensures
            prepared.0.processor_state() == processor_state,
            prepared.1.is_paired_with(prepared.0.interrupt_flag()),
            prepared.1.may_request_interrupt(),
    ;
}

/// One run of guest instructions.
pub trait Execution<
    ProcessorState,
    ProcessorException,
    Error,
    MemoryView: VolatileBytes,
    Flag: InterruptFlag,
>: Sized {
    spec fn processor_state(self) -> ProcessorState;

    spec fn interrupt_flag(self) -> Flag;

    /// Loads the task's memory capabilities into the core, runs guest instructions until one stops the run, and returns why with the processor state.
    fn run<
        MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
        Core: wcontainers_logical_core::LogicalCore<MemoryView, MemoryCapabilities>,
    >(self, core: &mut Core, memory_capabilities: &MemoryCapabilities) -> (stopped: Result<
        (Stop<ProcessorException, Flag::InterruptReceipt>, ProcessorState),
        Error,
    >)
        requires
            wcontainers_logical_core::has_joined_every_address_space(
                old(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
        ensures
            final(core).index() == old(core).index(),
            final(core).memory_capabilities() == *memory_capabilities,
            wcontainers_logical_core::copies_only_through(
                old(core).translation_lookaside_buffer(),
                final(core).translation_lookaside_buffer(),
                *memory_capabilities,
            ),
            stopped matches Ok((Stop::MemoryFault { address, access }, _))
                ==> !wcontainers_logical_core::copies_allow_access(
                final(core).translation_lookaside_buffer(),
                *memory_capabilities,
                address,
                1,
                access,
            ),
            stopped matches Ok((Stop::Interrupt(interrupt_receipt), _))
                ==> self.interrupt_flag().was_interrupted(interrupt_receipt),
    ;
}

/// Why a run stopped.
pub enum Stop<ProcessorException, InterruptReceipt> {
    /// A guest instruction made a system call.
    SystemCall,
    /// A guest instruction accessed an address in a way that no copy the core holds allows.
    MemoryFault { address: u64, access: Access },
    /// A guest instruction raised an exception other than a system call or a memory fault.
    ProcessorException(ProcessorException),
    /// The execution's interrupter stopped it.
    Interrupt(InterruptReceipt),
}

} // verus!
