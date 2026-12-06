use vstd::prelude::*;
use wcontainers_logical_core::LogicalCore;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// The cores of the machine's processors.
pub trait Processor<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>: Sync {
    type Core: LogicalCore<MemoryView, MemoryCapabilities> + Send;

    type ListCoresError;

    type RunOnCoreError: Send;

    /// The unique identifier for the "machine" that exclusively contains this processor.
    ///
    /// We cannot verify exclusivity, so that property is a trusted assumption that implementations must uphold.
    spec fn machine(&self) -> vstd::tokens::InstanceId;

    /// The number and kind of each logical core of the machine.
    spec fn cores(&self) -> Seq<
        (u64, <Self::Core as LogicalCore<MemoryView, MemoryCapabilities>>::Kind),
    >;

    /// Lists the number and kind of each logical core of the machine, no number twice and the same at every call.
    fn list_cores(&self) -> (listed: Result<
        Vec<(u64, <Self::Core as LogicalCore<MemoryView, MemoryCapabilities>>::Kind)>,
        Self::ListCoresError,
    >)
        ensures
            listed matches Ok(cores) ==> cores@ == self.cores(),
            forall|first: int, second: int|
                0 <= first < second < self.cores().len() ==> self.cores()[first].0
                    != self.cores()[second].0,
    ;

    /// Moves the calling thread onto the core for as long as the work runs, and returns what the work returned.
    fn run_on_core<Output>(
        &self,
        core_index: u64,
        work: impl FnOnce(&mut Self::Core) -> Output,
    ) -> (ran: Result<Output, Self::RunOnCoreError>)
        requires
            forall|core: &mut Self::Core|
                core.index() == core_index && core.machine() == self.machine()
                    ==> #[trigger] work.requires((core,)),
            forall|core: &mut Self::Core, output: Output| #[trigger]
                work.ensures((core,), output) ==> final(core).index() == core.index()
                    && final(core).machine() == core.machine(),
        ensures
            ran is Ok ==> exists|core: &mut Self::Core|
                core.index() == core_index && core.machine() == self.machine()
                    && #[trigger] work.ensures((core,), ran->Ok_0),
    ;
}

} // verus!
