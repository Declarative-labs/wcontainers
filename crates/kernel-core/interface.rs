#![no_std]

use vstd::prelude::*;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// All of a kernel except its userspace ABI.
pub trait KernelCore<MemoryView: VolatileBytes> {
    type MemoryCapabilities: MemoryCapabilityTable<MemoryView>;

    type CreateTaskError;

    fn create_task<ProcessorState>(&mut self) -> (created: Result<
        Task<Self::MemoryCapabilities, ProcessorState>,
        Self::CreateTaskError,
    >)
        ensures
            created matches Ok(task) ==> holds_no_memory(task.memory_capabilities),
    ;
}

/// An individual thread of execution, with its own set of capabilities.
pub struct Task<MemoryCapabilities, ProcessorState> {
    pub memory_capabilities: MemoryCapabilities,
    /// The registers of the processor as they were saved when a task last stopped running.
    pub saved_processor_state: Option<ProcessorState>,
}

pub open spec fn holds_no_memory<
    MemoryView: VolatileBytes,
    Capabilities: MemoryCapabilityTable<MemoryView>,
>(capabilities: Capabilities) -> bool {
    capabilities.state() == Map::<
        u64,
        <Capabilities::AddressSpace as wcontainers_address_space::AddressSpace<
            MemoryView,
        >>::AddressSpaceCapability,
    >::empty()
}

} // verus!
