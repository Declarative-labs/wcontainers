//! The logical cores of a Linux machine: one software logical core per online CPU, each handed out once and running its work on
//! the calling thread held on that CPU alone.
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
// VERUS: in plain builds verus! writes some shorthand field patterns out in full, so plain builds allow the long form.
#![allow(non_shorthand_field_patterns)]
use std::sync::Arc;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpace as _;
use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
use wcontainers_address_space_software_memory_management_unit::memory::{
    AllocateError, SoftwareMemory,
};
use wcontainers_address_space_software_memory_management_unit::numbers::*;
use wcontainers_address_space_software_memory_management_unit::table::{
    SoftwareAddressSpaceCapability, SoftwareMemoryCapabilityTable,
};
use wcontainers_address_space_software_memory_management_unit::view::CachedView;
use wcontainers_address_space_software_memory_management_unit::window::{ReadWindow, Window};
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_memory::allocation_log::{MemoryAllocationChange, MemoryAllocationLog};
use wcontainers_memory_shard::Access;
use wcontainers_processor::Processor;
use wcontainers_processor_software_logical_cores::{IntoCoresError, SoftwareProcessor};
use wcontainers_volatile_bytes_counted::{BareBytes, HostCoreMemory};

verus! {

/// The machine's processor: a software logical core for each online CPU, until they are handed out.
#[verifier::reject_recursive_types(V)]
pub struct LinuxProcessor<V: CachedView + 'static, Affinity> {
    cores: SoftwareProcessor<V>,
    /// The CPU of each core, by the core's number.
    cpus: Vec<u64>,
    affinity: Arc<Affinity>,
}

/// One logical core of a Linux machine: a software logical core and the CPU its work runs on.
#[verifier::reject_recursive_types(V)]
pub struct LinuxLogicalCore<V: CachedView + 'static, Affinity> {
    core: SoftwareLogicalCore<V>,
    cpu: u64,
    affinity: Arc<Affinity>,
}

/// Why a work did not run on its core; in each case the work was not called.
#[derive(Debug)]
pub enum RunOnCpuError<ThreadCpusError, CpuSetOfOneError, SetThreadCpusError> {
    /// Linux refused to read the thread's CPUs.
    ThreadCpusUnread(ThreadCpusError),
    /// No set Linux takes holds the core's CPU.
    CpuOutOfRange(CpuSetOfOneError),
    /// Linux refused to hold the thread on the core's CPU.
    NotHeld(SetThreadCpusError),
}

/// Why a work did not run on its core, with the errors of the affinity calls given.
pub type RunOnCpuErrorOf<Affinity> = RunOnCpuError<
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
    /// Makes the processor with a core for each CPU listed, in order, of the CPU's kind and with its own host memory, from the
    /// registry of its core numbers.
    pub fn new(
        affinity: Affinity,
        cpus: &[(u64, u64)],
        registry: Tracked<Registry>,
        hosts: Vec<<V::Bare as BareBytes>::CoreMemory>,
        memory: &SoftwareMemoryCapabilityTable<V>,
    ) -> (made: Self)
        requires
            registry_is_well_formed(registry@),
            registry@.numbers.value()->Owned_0 == numbers_below(cpus@.len() as nat),
            hosts@.len() == cpus@.len(),
            forall|position: int|
                0 <= position < hosts@.len() ==> (
                #[trigger] hosts@[position]).allocation_log_sequence().len() == 0,
        ensures
            made.machine() == MachineIdentifier(registry@.numbers.loc()),
            made.kinds() == Seq::new(cpus@.len(), |number: int| cpus@[number].1),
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
            position += 1;
        }
        let cores = SoftwareProcessor::new(registry, kinds.as_slice(), hosts, memory);
        proof {
            assert(kinds@ =~= Seq::new(cpus@.len(), |number: int| cpus@[number].1));
        }
        LinuxProcessor { cores, cpus: numbers, affinity: Arc::new(affinity) }
    }

    /// The kind of each core, in the order of their numbers.
    pub closed spec fn kinds(self) -> Seq<u64> {
        self.cores.kinds()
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

impl<V: CachedView + Send + Sync + 'static, Affinity: LinuxCpuAffinity + Send + 'static> Processor<
    SoftwareMemory<V>,
    SoftwareMemoryCapabilityTable<V>,
> for LinuxProcessor<V, Affinity> {
    type Core = LinuxLogicalCore<V, Affinity>;

    type IntoCoresError = IntoCoresError;

    closed spec fn core_indices(&self) -> Set<nat> {
        self.cores.core_indices()
    }

    fn into_cores(self) -> (handed: Result<Vec<LinuxLogicalCore<V, Affinity>>, IntoCoresError>) {
        proof {
            use_type_invariant(&self);
        }
        let LinuxProcessor { cores, cpus, affinity } = self;
        let ghost machine = cores.machine();
        let ghost indices = cores.core_indices();
        let numbered = cores.into_numbered_cores();
        proof {
            broadcast use vstd::set_lib::range_set_properties;

        }
        let mut handed: Vec<LinuxLogicalCore<V, Affinity>> = Vec::new();
        let mut position = usize::MIN;
        let mut rest = numbered;
        rest.reverse();
        let ghost reversed = rest@;
        proof {
            assert forall|at: int| 0 <= at < rest@.len() implies {
                &&& (#[trigger] rest@[at]).machine() == machine
                &&& rest@[at].allocation_log_sequence().len() == 0
                &&& rest@[at].index() == (cpus@.len() - 1 - at) as nat
            } by {
                assert(rest@[at] == numbered@[numbered@.len() - 1 - at]);
            }
        }
        proof {
            assert(indices =~= Set::<nat>::range(0, cpus@.len() as nat));
        }
        while position < cpus.len()
            invariant
                indices == Set::<nat>::range(0, cpus@.len() as nat),
                cpus@.len() == numbered@.len(),
                position <= cpus@.len(),
                position + rest@.len() == cpus@.len(),
                handed@.len() == position,
                forall|at: int|
                    0 <= at < rest@.len() ==> {
                        &&& (#[trigger] rest@[at]).machine() == machine
                        &&& rest@[at].allocation_log_sequence().len() == 0
                        &&& rest@[at].index() == (cpus@.len() - 1 - at) as nat
                    },
                forall|earlier: int|
                    0 <= earlier < position ==> {
                        &&& (#[trigger] handed@[earlier]).machine() == machine
                        &&& handed@[earlier].allocation_log_sequence().len() == 0
                        &&& handed@[earlier].index() == earlier as nat
                    },
            decreases cpus@.len() - position,
        {
            let core = rest.pop().unwrap();
            handed.push(LinuxLogicalCore { core, cpu: cpus[position], affinity: affinity.clone() });
            position += 1;
        }
        proof {
            broadcast use {vstd::set_lib::range_set_properties, Seq::to_set_ensures};

            let mapped = handed@.map_values(|core: LinuxLogicalCore<V, Affinity>| core.index());
            assert forall|index: nat| indices.contains(index) implies mapped.to_set().contains(
                index,
            ) by {
                assert(mapped[index as int] == index);
            }
            assert forall|index: nat| mapped.to_set().contains(index) implies indices.contains(
                index,
            ) by {
                let at = choose|at: int| 0 <= at < mapped.len() && mapped[at] == index;
                assert(handed@[at].index() == at as nat);
            }
            assert(mapped.to_set() =~= indices);
        }
        Ok(handed)
    }
}

impl<V: CachedView + 'static, Affinity> MachineOwned for LinuxLogicalCore<V, Affinity> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.core.machine()
    }
}

impl<V: CachedView + 'static, Affinity: LinuxCpuAffinity> LinuxLogicalCore<V, Affinity> {
    /// The CPU this core's work runs on.
    pub fn cpu(&self) -> u64 {
        self.cpu
    }
}

impl<V: CachedView + 'static, Affinity: LinuxCpuAffinity + 'static> LogicalCore<
    SoftwareMemory<V>,
    SoftwareMemoryCapabilityTable<V>,
> for LinuxLogicalCore<V, Affinity> {
    closed spec fn index(&self) -> wcontainers_address_space::CoreIndex {
        self.core.index()
    }

    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self) {
        self.core.lemma_index_is_unique(&other.core);
    }

    closed spec fn memory_capabilities(&self) -> SoftwareMemoryCapabilityTable<V> {
        self.core.memory_capabilities()
    }

    closed spec fn translation_lookaside_buffer(&self) -> TranslationLookasideBuffer<
        SoftwareMemory<V>,
        SoftwareMemoryCapabilityTable<V>,
    > {
        self.core.translation_lookaside_buffer()
    }

    proof fn lemma_presumed_translation_lookaside_buffer_covers_this_core(
        tracked &self,
        tracked address_space: &SoftwareAddressSpace<V>,
    ) {
        self.core.lemma_presumed_translation_lookaside_buffer_covers_this_core(address_space);
    }

    fn core_index(&self) -> (core_index: u64) {
        self.core.core_index()
    }

    type Kind = u64;

    fn kind(&self) -> u64 {
        self.core.kind()
    }

    type RunError = RunOnCpuErrorOf<Affinity>;

    /// Reads the thread's CPUs (sched_getaffinity), holds the thread on this core's CPU alone (sched_setaffinity) while the work
    /// runs, then gives the thread its earlier CPUs back (sched_setaffinity). A refusal before the work runs returns the input and
    /// leaves the core as it was. Once the work has run its output is returned: when Linux refuses the earlier CPUs back, the thread
    /// stays held on this core's CPU, since the work cannot be undone and the input it took cannot be handed back.
    fn run<Input, Output>(
        &mut self,
        input: Input,
        work: impl FnOnce(&mut Self, Input) -> Output,
    ) -> (ran: Result<Output, (RunOnCpuErrorOf<Affinity>, Input)>) {
        let before = match self.affinity.thread_cpus() {
            Ok(cpus) => cpus,
            Err(refused) => {
                return Err((RunOnCpuError::ThreadCpusUnread(refused), input));
            },
        };
        let only = match self.affinity.cpu_set_of_one(self.cpu) {
            Ok(cpus) => cpus,
            Err(refused) => {
                return Err((RunOnCpuError::CpuOutOfRange(refused), input));
            },
        };
        if let Err(refused) = self.affinity.set_thread_cpus(&only) {
            return Err((RunOnCpuError::NotHeld(refused), input));
        }
        let output = work(self, input);
        let given_back = self.affinity.set_thread_cpus(&before);
        let ran: Result<Output, (RunOnCpuErrorOf<Affinity>, Input)> = Ok(output);
        proof {
            // VERUS: the existential in the clause is found only through a term of the returned value's output.
            let returned = ran->Ok_0;
            assert(exists|core: &mut Self|
                *core == *old(self) && *final(core) == *final(self) && #[trigger] work.ensures(
                    (core, input),
                    returned,
                ));
        }
        ran
    }

    closed spec fn allocation_log_sequence(&self) -> Seq<MemoryAllocationChange> {
        self.core.allocation_log_sequence()
    }

    proof fn borrow_allocation_log(tracked &self) -> (tracked log: &MemoryAllocationLog) {
        self.core.borrow_allocation_log()
    }

    fn allocate(&mut self, length: u64) -> (allocated: Result<V, AllocateError>) {
        self.core.allocate(length)
    }

    fn deallocate(&mut self, view: V) {
        self.core.deallocate(view)
    }

    fn set_memory_capabilities<'capabilities>(
        &mut self,
        memory_capabilities: &'capabilities SoftwareMemoryCapabilityTable<V>,
        address_spaces: &mut [&mut SoftwareAddressSpace<V>],
    ) -> (missing: Option<&'capabilities SoftwareAddressSpaceCapability>) {
        self.core.set_memory_capabilities(memory_capabilities, address_spaces)
    }

    type ReadOnlyBytes<'memory> = ReadWindow<'memory, V::Bare>;

    type WritableBytes<'memory> = Window<'memory, V::Bare>;

    fn borrow_for_read(&mut self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        ReadWindow<'_, V::Bare>,
        BorrowForReadError,
    >) {
        self.core.borrow_for_read(address, length, access)
    }

    fn borrow_for_write(&mut self, address: u64, length: u64) -> (borrowed: Result<
        Window<'_, V::Bare>,
        BorrowForWriteError,
    >) {
        self.core.borrow_for_write(address, length)
    }

    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [AddressSpaceRanges<'_, SoftwareAddressSpace<V>>],
    ) {
        self.core.invalidate_translation_lookaside_buffer(address_spaces)
    }
}

} // verus!
