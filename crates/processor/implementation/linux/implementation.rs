//! The logical cores of a Linux machine: one software logical core per online CPU, lent to work that runs on that CPU alone.
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
use vstd::prelude::*;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::numbers::*;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_address_space_software_memory_management_unit::view::CachedView;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_processor::Processor;
use wcontainers_processor_software_logical_cores::{NotHeld, SoftwareProcessor};

verus! {

/// The machine's processor: a software logical core for each online CPU, each lent while the calling thread runs on its CPU alone.
#[verifier::reject_recursive_types(V)]
pub struct LinuxProcessor<V: CachedView + 'static, Affinity> {
    cores: SoftwareProcessor<V>,
    /// The CPU of each core, by the core's number.
    cpus: Vec<u64>,
    affinity: Affinity,
}

/// Why a work did not run on its core.
pub enum RunOnCpuError<ThreadCpusError, CpuSetOfOneError, SetThreadCpusError> {
    /// A work already holds the core.
    Busy,
    /// Linux refused to read the thread's CPUs.
    ThreadCpusUnread(ThreadCpusError),
    /// No set Linux takes holds the core's CPU.
    CpuOutOfRange(CpuSetOfOneError),
    /// Linux refused to hold the thread on the core's CPU.
    NotHeld(SetThreadCpusError),
    /// A work already held the core, and Linux then refused to give the thread its earlier CPUs back.
    BusyAndNotRestored(SetThreadCpusError),
}

/// Why a work did not run on its core, with the errors of the affinity calls given.
type RunOnCpuErrorOf<Affinity> = RunOnCpuError<
    <Affinity as LinuxCpuAffinity>::ThreadCpusError,
    <Affinity as LinuxCpuAffinity>::CpuSetOfOneError,
    <Affinity as LinuxCpuAffinity>::SetThreadCpusError,
>;

impl<V: CachedView + 'static, Affinity> LinuxProcessor<V, Affinity> {
    #[verifier::type_invariant]
    spec fn has_a_cpu_for_each_core(self) -> bool {
        self.cpus@.len() == self.cores.core_count()
    }
}

impl<V: CachedView + Send + Sync + 'static, Affinity: LinuxCpuAffinity> LinuxProcessor<
    V,
    Affinity,
> {
    /// Makes the processor with a core for each CPU listed, in order, of the CPU's kind, from the registry of its core numbers.
    pub fn new(
        affinity: Affinity,
        cpus: &[(u64, u64)],
        registry: Tracked<Registry>,
        memory: &SoftwareMemoryCapabilityTable<V>,
    ) -> (made: Self)
        requires
            registry_is_well_formed(registry@),
            registry@.numbers.value()->Owned_0 == Set::<nat>::range(0, cpus@.len() as nat),
        ensures
            made.machine() == MachineIdentifier(registry@.numbers.loc()),
            made.cores() == Seq::new(cpus@.len(), |number: int| (number as u64, cpus@[number].1)),
    {
        let mut numbers: Vec<u64> = Vec::new();
        let mut kinds: Vec<u64> = Vec::new();
        let mut position = usize::MIN;
        while position < cpus.len()
            invariant
                position <= cpus@.len(),
                numbers@.len() == position,
                kinds@.len() == position,
                forall|earlier: int|
                    0 <= earlier < position ==> #[trigger] kinds@[earlier] == cpus@[earlier].1,
            decreases cpus@.len() - position,
        {
            numbers.push(cpus[position].0);
            kinds.push(cpus[position].1);
            position = position + 1;
        }
        let cores = SoftwareProcessor::new(registry, kinds.as_slice(), memory);
        proof {
            assert(cores.cores() =~= Seq::new(
                cpus@.len(),
                |number: int| (number as u64, cpus@[number].1),
            ));
        }
        LinuxProcessor { cores, cpus: numbers, affinity }
    }
}

impl<
    V: CachedView + Send + Sync + 'static,
    Affinity: LinuxCpuAffinity,
> MachineOwned for LinuxProcessor<V, Affinity> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.cores.machine()
    }
}

impl<V: CachedView + Send + Sync + 'static, Affinity: LinuxCpuAffinity> Processor<
    SoftwareMemory<V>,
    SoftwareMemoryCapabilityTable<V>,
> for LinuxProcessor<V, Affinity> {
    type Core = SoftwareLogicalCore<V>;

    type ListCoresError = ();

    type RunOnCoreError = RunOnCpuErrorOf<Affinity>;

    closed spec fn cores(&self) -> Seq<(u64, u64)> {
        self.cores.cores()
    }

    fn list_cores(&self) -> (listed: Result<Vec<(u64, u64)>, ()>) {
        self.cores.list_cores()
    }

    fn run_on_core<Input, Output>(
        &self,
        core_index: u64,
        input: Input,
        work: impl FnOnce(&mut SoftwareLogicalCore<V>, Input) -> Output,
    ) -> (ran: Result<Output, (RunOnCpuErrorOf<Affinity>, Input)>) {
        proof {
            // VERUS: in an impl generic over V, the closure clauses name the core's type through each trait; these spec calls let the prover see both name SoftwareLogicalCore.
            let ghost listed = self.cores();
            let ghost lent = self.cores.cores();
            use_type_invariant(self);
            self.cores.lemma_cores_are_numbered();
        }
        let before = match self.affinity.thread_cpus() {
            Ok(cpus) => cpus,
            Err(refused) => {
                return Err((RunOnCpuError::ThreadCpusUnread(refused), input));
            },
        };
        let only = match self.affinity.cpu_set_of_one(self.cpus[core_index as usize]) {
            Ok(cpus) => cpus,
            Err(refused) => {
                return Err((RunOnCpuError::CpuOutOfRange(refused), input));
            },
        };
        if let Err(refused) = self.affinity.set_thread_cpus(&only) {
            return Err((RunOnCpuError::NotHeld(refused), input));
        }
        let ran = self.cores.lend_core(core_index, input, work);
        // Once the work has run, the output goes back even when Linux refuses the earlier CPUs: the work cannot be undone, and
        // the input it took cannot be handed back.
        let restored = self.affinity.set_thread_cpus(&before);
        match ran {
            Ok(output) => {
                let done: Result<Output, (RunOnCpuErrorOf<Affinity>, Input)> = Ok(output);
                proof {
                    assert(done->Ok_0 == output);
                }
                done
            },
            Err((refused, returned)) => {
                proof {
                    assert(refused is Busy);
                }
                match restored {
                    Ok(()) => Err((RunOnCpuError::Busy, returned)),
                    Err(not_restored) => Err(
                        (RunOnCpuError::BusyAndNotRestored(not_restored), returned),
                    ),
                }
            },
        }
    }
}

} // verus!
