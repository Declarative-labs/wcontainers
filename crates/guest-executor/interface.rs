#![no_std]

use vstd::prelude::*;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::MemoryShard;

verus! {

/// The thing responsible for executing guest instructions.
pub trait GuestExecutor<Shard: MemoryShard, MemoryCapabilities: MemoryCapabilityTable<Shard>> {
    type ProcessorState;

    type ProcessorException;

    type RunError;

    // VERUS: no `impl Trait` in a trait, so the returned execution and interrupter are named types.
    type Execution<'execution>: Execution<
        Self::ProcessorState,
        Self::ProcessorException,
        Self::RunError,
        Shard,
        MemoryCapabilities,
    > where Self: 'execution, MemoryCapabilities: 'execution;

    type Interrupter: Interrupter;

    fn prepare_execution<'execution>(
        &'execution mut self,
        processor_state: Self::ProcessorState,
        memory: &'execution MemoryCapabilities,
    ) -> (prepared: (Self::Execution<'execution>, Self::Interrupter))
        ensures
            prepared.0.processor_state() == processor_state,
            prepared.0.memory() == *memory,
    ;
}

/// One run of guest instructions, which reads the memory capabilities it was prepared with until it has run.
pub trait Execution<
    ProcessorState,
    ProcessorException,
    Error,
    Shard: MemoryShard,
    Memory: MemoryCapabilityTable<Shard>,
>: Sized {
    spec fn processor_state(self) -> ProcessorState;

    spec fn memory(self) -> Memory;

    /// Runs guest instructions until one stops the run, and returns why with the processor state it stopped in.
    fn run(self) -> (stopped: Result<(Stop<ProcessorException>, ProcessorState), Error>)
        ensures
            stopped matches Ok((Stop::MemoryFault { address, access }, _))
                ==> !memory_allows_access(self.memory(), address, access),
    ;
}

/// What stops the one execution it was prepared with.
pub trait Interrupter: Send + Sync {
    /// Stops the execution this was prepared with; does nothing once it has run.
    fn interrupt(&self);
}

/// Why a run stopped.
pub enum Stop<ProcessorException> {
    /// A guest instruction made a system call.
    SystemCall,
    /// A guest instruction accessed an address in a way that no shard of the memory allows.
    MemoryFault { address: u64, access: Access },
    /// A guest instruction raised an exception other than a system call or a memory fault.
    ProcessorException(ProcessorException),
    /// The execution's interrupter stopped it.
    Interrupt,
}

pub enum Access {
    Read,
    Write,
    Execute,
}

/// Whether a shard of a table contains an address and its permissions allow an access.
pub open spec fn memory_allows_access<Shard: MemoryShard, Memory: MemoryCapabilityTable<Shard>>(
    memory: Memory,
    address: u64,
    access: Access,
) -> bool {
    let shards = memory.state();
    exists|start: u64|
        {
            let shard = shards.index(start);
            let permissions = shard.spec_permissions();

            &&& #[trigger] shards.contains_key(start)
            &&& wcontainers_memory_capability_table::contains_address(start, shard, address)
            &&& access is Read ==> permissions.read
            &&& access is Write ==> permissions.write
            &&& access is Execute ==> permissions.execute
        }
}

} // verus!
