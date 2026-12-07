#![no_std]

use vstd::prelude::*;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory::Memory;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_processor::Processor;

verus! {

/// A physical machine that is assumed to hold exclusive ownership over its components.
pub trait Machine<MemoryCapabilities: MemoryCapabilityTable<Self::Memory>>: MachineOwned {
    type Memory: Memory;

    type Processor: Processor<Self::Memory, MemoryCapabilities>;

    fn processor(&self) -> (processor: &Self::Processor)
        ensures
            processor.machine() == self.machine(),
    ;

    fn memory(&self) -> (memory: &Self::Memory)
        ensures
            memory.machine() == self.machine(),
    ;
}

} // verus!
