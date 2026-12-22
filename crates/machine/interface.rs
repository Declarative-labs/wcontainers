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

    /// The memory of this machine.
    spec fn memory(&self) -> Self::Memory;

    /// The processor of this machine.
    spec fn processor(&self) -> Self::Processor;

    /// Consumes the machine instance to return all of its parts as individually owned instances.
    fn into_parts(self) -> (parts: (Self::Memory, Self::Processor))
        ensures
            parts.0.machine() == self.machine(),
            parts.0 == self.memory(),
            parts.0.cores_with_accounts().is_empty(),
            parts.1.machine() == self.machine(),
            parts.1 == self.processor(),
        no_unwind
    ;
}

} // verus!
