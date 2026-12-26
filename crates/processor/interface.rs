#![no_std]

use vstd::prelude::*;
use wcontainers_core_preempter::CorePreempter as _;
use wcontainers_infallible_iterator::InfallibleIterator;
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

    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type Cores: InfallibleIterator<Item = Self::Core>;

    type IntoCoresError;

    spec fn core_indices(&self) -> Set<CoreIndex>;

    fn into_cores(self) -> (cores: Result<Self::Cores, Self::IntoCoresError>)
        ensures
            cores matches Ok(handed) ==> forall|position: int|
                0 <= position < handed.remaining().len() ==> (
                #[trigger] handed.remaining()[position]).allocation_log_sequence().len() == 0,
            cores matches Ok(handed) ==> handed.remaining().map_values(
                |core: Self::Core| core.index(),
            ).to_set() == self.core_indices(),
            cores matches Ok(cores) ==> forall|position: int|
                0 <= position < cores.remaining().len() ==> (
                #[trigger] cores.remaining()[position]).machine() == self.machine(),
            cores matches Ok(cores) ==> forall|position: int|
                0 <= position < cores.remaining().len() ==> (
                #[trigger] cores.remaining()[position]).preempter().bound_core_index()
                    == cores.remaining()[position].index(),
        no_unwind
    ;
}

} // verus!
