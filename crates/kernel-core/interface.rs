#![no_std]

use vstd::prelude::*;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_address_space::AddressSpace as _;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_capability_table::CapabilityTable as _;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::MemoryCapabilityTable;

verus! {

/// All of a kernel except its userspace ABI.
pub trait KernelCore<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>: KernelMemory<
    Machine,
> + TaskLifecycle<Machine> {
    type CreateTaskError;

    fn create_task<ProcessorState>(&mut self) -> (created: Result<
        Task<Self::MemoryCapabilities, ProcessorState>,
        Self::CreateTaskError,
    >)
        ensures
            created matches Ok(task) ==> holds_no_memory(task.memory_capabilities),
    ;
}

/// The hooks over a task's life.
pub trait TaskLifecycle<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>:
    KernelMemory<Machine> {
    #[allow(unused_variables, reason = "the empty body of a hook reads none of what it is given")]
    fn on_task_stopped<
        Core: wcontainers_logical_core::LogicalCore<Machine::Memory, Self::MemoryCapabilities>,
        ProcessorState,
        ProcessorException,
        InterruptReceipt,
    >(
        &mut self,
        core: &mut Core,
        task: &mut Task<Self::MemoryCapabilities, ProcessorState>,
        stop: wcontainers_guest_executor::Stop<ProcessorException, InterruptReceipt>,
    )
        requires
            old(self).machine() == old(core).machine(),
            old(task).memory_capabilities.machine() == old(core).machine(),
        ensures
            final(core).index() == old(core).index(),
            final(core).machine() == old(core).machine(),
            final(self).machine() == old(core).machine(),
            final(task).memory_capabilities.machine() == old(core).machine(),
            wcontainers_memory::allocation_log::accounts_for_allocations(
                old(core).allocation_log_sequence(),
                final(core).allocation_log_sequence(),
                |allocation|
                    address_spaces_allocation_share::<Machine::Memory, _, _>(
                        final(self).address_spaces(),
                        allocation,
                    ) - address_spaces_allocation_share::<Machine::Memory, _, _>(
                        old(self).address_spaces(),
                        allocation,
                    ),
            ),
    {
    }
}

/// The address spaces of a kernel's tasks, each under its capability.
pub trait KernelMemory<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>:
    MachineOwned {
    type MemoryCapabilities: MemoryCapabilityTable<Machine::Memory>;

    /// A map that records the capability handle to the actual full object for address spaces.
    spec fn address_spaces(&self) -> Map<
        wcontainers_logical_core::AddressSpaceCapability<Machine::Memory, Self::MemoryCapabilities>,
        <Self::MemoryCapabilities as MemoryCapabilityTable<Machine::Memory>>::AddressSpace,
    >;
}

/// An individual thread of execution, with its own set of capabilities.
pub struct Task<MemoryCapabilities, ProcessorState> {
    pub memory_capabilities: MemoryCapabilities,
    /// The registers of the processor as they were saved when a task last stopped running.
    pub saved_processor_state: Option<ProcessorState>,
}

/// The share of the allocation that the address spaces have together.
pub open spec fn address_spaces_allocation_share<
    Memory: wcontainers_memory::Memory,
    Capability,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(
    address_spaces: Map<Capability, Space>,
    allocation: wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
) -> real {
    wcontainers_address_space::memory_shards_allocation_share(
        address_spaces_memory_shards::<Memory, Capability, Space>(address_spaces),
        allocation,
    )
}

/// The memory shards of the address spaces, placed and dropped.
pub open spec fn address_spaces_memory_shards<
    Memory: wcontainers_memory::Memory,
    Capability,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(address_spaces: Map<Capability, Space>) -> vstd::multiset::Multiset<
    (u64, wcontainers_memory_shard::MemoryShard<Memory::View>),
>
    decreases address_spaces.dom().len(),
{
    if address_spaces.dom().len() > 0 {
        let capability = address_spaces.dom().choose();
        let address_space = address_spaces.index(capability);
        vstd::multiset::Multiset::from_set(address_space.state().kv_pairs()).add(
            address_space.dropped_memory_shards(),
        ).add(address_spaces_memory_shards(address_spaces.remove(capability)))
    } else {
        vstd::multiset::Multiset::empty()
    }
}

pub open spec fn holds_no_memory<
    Memory: wcontainers_memory::Memory,
    Capabilities: MemoryCapabilityTable<Memory>,
>(capabilities: Capabilities) -> bool {
    capabilities.state() == Map::<
        u64,
        <Capabilities::AddressSpace as wcontainers_address_space::AddressSpace<
            Memory,
        >>::AddressSpaceCapability,
    >::empty()
}

} // verus!
