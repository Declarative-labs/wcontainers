use vstd::prelude::*;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::MemoryShard;

verus! {

pub trait TaskMemory<Task> {
    type Memory: MemoryShard;

    type MemoryCapabilities: MemoryCapabilityTable<Self::Memory>;

    spec fn memory_capabilities_of(task: Task) -> Self::MemoryCapabilities;

    fn memory_capabilities(task: &Task) -> (memory_capabilities: &Self::MemoryCapabilities)
        ensures
            *memory_capabilities == Self::memory_capabilities_of(*task),
    ;

    fn memory_capabilities_mut(task: &mut Task) -> (memory_capabilities:
        &mut Self::MemoryCapabilities)
        ensures
            *memory_capabilities == Self::memory_capabilities_of(*old(task)),
            Self::memory_capabilities_of(*final(task)) == *final(memory_capabilities),
    ;
}

pub open spec fn holds_no_memory<Shard: MemoryShard, Capabilities: MemoryCapabilityTable<Shard>>(
    capabilities: Capabilities,
) -> bool {
    capabilities.state() == Map::<u64, Shard>::empty()
}

} // verus!
