//! The logical cores of a Linux machine: one software logical core per online CPU, lent to work that runs on that CPU alone.
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
use vstd::prelude::*;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::numbers::SpaceNumbers;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_processor::Processor;
use wcontainers_processor_software_logical_cores::SoftwareProcessor;
use wcontainers_volatile_bytes::SharedVolatileBytes;

verus! {

/// The machine's processor: a software logical core for each online CPU, each lent while the calling thread runs on its CPU alone.
#[verifier::reject_recursive_types(V)]
pub struct LinuxProcessor<V: SharedVolatileBytes + Copy + 'static, Affinity> {
    cores: SoftwareProcessor<V>,
    /// The CPU of each core, by the core's number.
    cpus: Vec<u64>,
    affinity: Affinity,
}

/// Why a work did not run on its core, or ran but the thread's CPUs did not come back.
pub enum RunOnCpuError<ThreadCpusError, CpuSetOfOneError, SetThreadCpusError> {
    NoSuchCore,
    /// A work already holds the core.
    Busy,
    /// Linux refused to read the thread's CPUs; the work did not run.
    ThreadCpusUnread(ThreadCpusError),
    /// No set Linux takes holds the core's CPU; the work did not run.
    CpuOutOfRange(CpuSetOfOneError),
    /// Linux refused to hold the thread on the core's CPU; the work did not run.
    NotHeld(SetThreadCpusError),
    /// The work ran, but Linux refused to give the thread its earlier CPUs back; its output is dropped.
    NotRestored(SetThreadCpusError),
}

/// Why a work did not run on its core, with the errors of the affinity calls given.
type RunOnCpuErrorOf<Affinity> = RunOnCpuError<
    <Affinity as LinuxCpuAffinity>::ThreadCpusError,
    <Affinity as LinuxCpuAffinity>::CpuSetOfOneError,
    <Affinity as LinuxCpuAffinity>::SetThreadCpusError,
>;

impl<V: SharedVolatileBytes + Copy + 'static, Affinity> LinuxProcessor<V, Affinity> {
    #[verifier::type_invariant]
    spec fn has_a_cpu_for_each_core(self) -> bool {
        self.cpus@.len() == self.cores.core_count()
    }
}

impl<
    V: SharedVolatileBytes + Copy + Send + Sync + 'static,
    Affinity: LinuxCpuAffinity,
> LinuxProcessor<V, Affinity> {
    /// Makes the processor with a core for each CPU listed, in order, of the CPU's kind, and the numbers of its address spaces.
    pub fn new(
        affinity: Affinity,
        cpus: &[(u64, u64)],
        memory: &SoftwareMemoryCapabilityTable<V>,
    ) -> (made: (Self, SpaceNumbers))
        ensures
            made.0.machine() == MachineIdentifier(made.1.machine()),
            made.0.cores() == Seq::new(cpus@.len(), |number: int| (number as u64, cpus@[number].1)),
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
        let (cores, space_numbers) = SoftwareProcessor::new(kinds.as_slice(), memory);
        proof {
            assert(cores.cores() =~= Seq::new(
                cpus@.len(),
                |number: int| (number as u64, cpus@[number].1),
            ));
        }
        (LinuxProcessor { cores, cpus: numbers, affinity }, space_numbers)
    }
}

impl<
    V: SharedVolatileBytes + Copy + Send + Sync + 'static,
    Affinity: LinuxCpuAffinity,
> MachineOwned for LinuxProcessor<V, Affinity> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.cores.machine()
    }
}

impl<V: SharedVolatileBytes + Copy + Send + Sync + 'static, Affinity: LinuxCpuAffinity> Processor<
    V,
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

    fn run_on_core<Output>(
        &self,
        core_index: u64,
        work: impl FnOnce(&mut SoftwareLogicalCore<V>) -> Output,
    ) -> (ran: Result<Output, RunOnCpuErrorOf<Affinity>>) {
        proof {
            // VERUS: in an impl generic over V, the closure clauses name the core's type through each trait; these spec calls let the prover see both name SoftwareLogicalCore.
            let ghost listed = self.cores();
            let ghost lent = self.cores.cores();
            use_type_invariant(self);
        }
        if core_index >= self.cpus.len() as u64 {
            return Err(RunOnCpuError::NoSuchCore);
        }
        let before = match self.affinity.thread_cpus() {
            Ok(cpus) => cpus,
            Err(refused) => {
                return Err(RunOnCpuError::ThreadCpusUnread(refused));
            },
        };
        let only = match self.affinity.cpu_set_of_one(self.cpus[core_index as usize]) {
            Ok(cpus) => cpus,
            Err(refused) => {
                return Err(RunOnCpuError::CpuOutOfRange(refused));
            },
        };
        if let Err(refused) = self.affinity.set_thread_cpus(&only) {
            return Err(RunOnCpuError::NotHeld(refused));
        }
        let ran = self.cores.lend_core(core_index, work);
        let restored = self.affinity.set_thread_cpus(&before);
        match ran {
            Ok(output) => match restored {
                Ok(()) => {
                    let done: Result<Output, RunOnCpuErrorOf<Affinity>> = Ok(output);
                    proof {
                        assert(done->Ok_0 == output);
                        assert(ran->Ok_0 == output);
                    }
                    done
                },
                Err(refused) => Err(RunOnCpuError::NotRestored(refused)),
            },
            Err(refused) => {
                proof {
                    assert(refused is Busy);
                }
                Err(RunOnCpuError::Busy)
            },
        }
    }
}

} // verus!
