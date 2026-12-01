#![no_std]

use vstd::prelude::*;
use wcontainers_interrupter::InterruptFlag;
use wcontainers_memory_capability_table::GuestMemoryAccess;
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

    /// Runs guest instructions in the memory until one stops the run, and returns why with the processor state it stopped in.
    fn run<Memory: GuestMemoryAccess<MemoryView>>(self, memory: &mut Memory) -> (stopped: Result<
        (Stop<ProcessorException, Flag::InterruptReceipt>, ProcessorState),
        Error,
    >)
        ensures
            final(memory).shards() == old(memory).shards(),
            stopped matches Ok((Stop::MemoryFault { address, access }, _))
                ==> !memory_allows_access(*old(memory), address, access),
            stopped matches Ok((Stop::Interrupt(interrupt_receipt), _))
                ==> self.interrupt_flag().was_interrupted(interrupt_receipt),
    ;
}

/// Why a run stopped.
pub enum Stop<ProcessorException, InterruptReceipt> {
    /// A guest instruction made a system call.
    SystemCall,
    /// A guest instruction accessed an address in a way that no shard of the memory allows.
    MemoryFault { address: u64, access: Access },
    /// A guest instruction raised an exception other than a system call or a memory fault.
    ProcessorException(ProcessorException),
    /// The execution's interrupter stopped it.
    Interrupt(InterruptReceipt),
}

/// Whether a shard of a table contains an address and its permissions allow an access.
pub open spec fn memory_allows_access<
    MemoryView: VolatileBytes,
    Memory: GuestMemoryAccess<MemoryView>,
>(memory: Memory, address: u64, access: Access) -> bool {
    wcontainers_memory_capability_table::shards_allow_access(memory.shards(), address, 1, access)
}

} // verus!
