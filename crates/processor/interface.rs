#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::MemoryCapabilityTable;

verus! {

/// The processor of a machine.
pub trait Processor<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>: MachineOwned + Sync {
    type Core: LogicalCore<Memory, MemoryCapabilities> + Send;

    type ListCoresError;

    type RunOnCoreError: Send;

    /// The number and kind of each logical core of the machine.
    spec fn cores(&self) -> Seq<
        (u64, <Self::Core as LogicalCore<Memory, MemoryCapabilities>>::Kind),
    >;

    /// Lists the number and kind of each logical core of the machine, no number twice and the same at every call.
    fn list_cores(&self) -> (listed: Result<
        Vec<(u64, <Self::Core as LogicalCore<Memory, MemoryCapabilities>>::Kind)>,
        Self::ListCoresError,
    >)
        ensures
            listed matches Ok(cores) ==> cores@ == self.cores(),
            forall|first: int, second: int|
                0 <= first < second < self.cores().len() ==> self.cores()[first].0
                    != self.cores()[second].0,
    ;

    /// Moves the calling thread onto the core for as long as the work runs on the input, and returns what the work returned or else the input.
    fn run_on_core<Input, Output>(
        &self,
        core_index: u64,
        input: Input,
        work: impl FnOnce(&mut Self::Core, Input) -> Output,
    ) -> (ran: Result<Output, (Self::RunOnCoreError, Input)>)
        requires
            exists|position: int|
                0 <= position < self.cores().len() && (#[trigger] self.cores()[position]).0
                    == core_index,
            forall|core: &mut Self::Core|
                core.index() == core_index && core.machine() == self.machine()
                    ==> #[trigger] work.requires((core, input)),
            forall|core: &mut Self::Core, output: Output| #[trigger]
                work.ensures((core, input), output) ==> final(core).index() == core.index()
                    && final(core).machine() == core.machine(),
        ensures
            match ran {
                Ok(output) => exists|core: &mut Self::Core|
                    core.index() == core_index && core.machine() == self.machine()
                        && #[trigger] work.ensures((core, input), output),
                Err((_, returned)) => returned == input,
            },
    ;
}

} // verus!
