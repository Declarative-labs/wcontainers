#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;
use wcontainers_core_preempter::CorePreempter as _;
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine_owned::{CoreIndex, MachineOwned};
use wcontainers_memory_capability_table::MemoryCapabilityTable;

verus! {

/// The processor of a machine.
pub trait Processor<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>: MachineOwned {
    type Core: LogicalCore<Memory, MemoryCapabilities> + Send;

    type IntoCoresError;

    spec fn core_indices(&self) -> Set<CoreIndex>;

    fn into_cores(self) -> (cores: Result<Vec<Self::Core>, Self::IntoCoresError>)
        ensures
            cores matches Ok(handed) ==> forall|position: int|
                0 <= position < handed@.len() ==> (
                #[trigger] handed@[position]).allocation_log_sequence().len() == 0,
            cores matches Ok(handed) ==> handed@.map_values(
                |core: Self::Core| core.index(),
            ).to_set() == self.core_indices(),
            cores matches Ok(cores) ==> forall|position: int|
                0 <= position < cores@.len() ==> (#[trigger] cores@[position]).machine()
                    == self.machine(),
            cores matches Ok(cores) ==> forall|position: int|
                0 <= position < cores@.len() ==> (
                #[trigger] cores@[position]).preempter().bound_core_index()
                    == cores@[position].index(),
        no_unwind
    ;
}

} // verus!
