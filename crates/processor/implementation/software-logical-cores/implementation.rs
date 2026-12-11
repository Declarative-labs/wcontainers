//! A processor that keeps the machine's software logical cores, numbered once each, until it hands every one of them out once.
#![no_std]
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
// VERUS: in plain builds verus! writes some shorthand field patterns out in full, so plain builds allow the long form.
#![allow(non_shorthand_field_patterns)]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;
// VERUS: these names are used only by spec code, which plain builds leave out, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_processor::Processor;

use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::numbers::*;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_address_space_software_memory_management_unit::view::CachedView;
use wcontainers_machine::Machine;
use wcontainers_volatile_bytes_counted::{BareBytes, HostCoreMemory};

verus! {

/// The machine's processor: every core of the machine, in the order of their numbers, until they are handed out.
#[verifier::reject_recursive_types(V)]
pub struct SoftwareProcessor<V: CachedView + 'static> {
    cores: Vec<SoftwareLogicalCore<V>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    machine: Ghost<MachineIdentifier>,
}

/// Whether each core is of the machine, has the number of its place and has made no allocation.
pub open spec fn cores_are_numbered_in_order<V: CachedView + 'static>(
    cores: Seq<SoftwareLogicalCore<V>>,
    machine: MachineIdentifier,
) -> bool {
    forall|position: int|
        0 <= position < cores.len() ==> {
            &&& (#[trigger] cores[position]).machine() == machine
            &&& cores[position].index() == position as nat
            &&& cores[position].allocation_log_sequence().len() == 0
        }
}

/// Cores numbered in order have exactly the indices below their count.
pub proof fn lemma_numbered_cores_have_indices_below_count<V: CachedView + 'static>(
    cores: Seq<SoftwareLogicalCore<V>>,
    machine: MachineIdentifier,
)
    requires
        cores_are_numbered_in_order(cores, machine),
    ensures
        cores.map_values(|core: SoftwareLogicalCore<V>| core.index()).to_set() == Set::<nat>::range(
            0,
            cores.len(),
        ),
{
    broadcast use {vstd::set_lib::range_set_properties, Seq::to_set_ensures};

    let indices = cores.map_values(|core: SoftwareLogicalCore<V>| core.index());
    assert forall|index: nat| index < cores.len() implies indices.to_set().contains(index) by {
        assert(indices[index as int] == index);
    }
    assert forall|index: nat| indices.to_set().contains(index) implies index < cores.len() by {
        let at = choose|at: int| 0 <= at < indices.len() && indices[at] == index;
        assert(cores[at].index() == at as nat);
    }
    assert(indices.to_set() =~= Set::<nat>::range(0, cores.len()));
}

impl<V: CachedView + 'static> SoftwareProcessor<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        cores_are_numbered_in_order(self.cores@, self.machine@)
    }

    /// The number of cores the processor keeps.
    pub closed spec fn core_count(self) -> nat {
        self.cores@.len()
    }

    /// The kind of each core the processor keeps, in the order of their numbers.
    pub closed spec fn kinds(self) -> Seq<u64> {
        Seq::new(self.cores@.len(), |position: int| self.cores@[position].kind_value())
    }
}

impl<V: CachedView + Send + Sync + 'static> SoftwareProcessor<V> {
    /// Makes the machine's processor with one core of each kind given, from the registry of its core numbers, each with its own
    /// host memory, in order, and each pointed at a task's table.
    pub fn new(
        Tracked(registry): Tracked<Registry>,
        kinds: &[u64],
        hosts: Vec<<V::Bare as BareBytes>::CoreMemory>,
        memory: &SoftwareMemoryCapabilityTable<V>,
    ) -> (made: Self)
        requires
            registry_is_well_formed(registry),
            registry.numbers.value()->Owned_0 == numbers_below(kinds@.len() as nat),
            hosts@.len() == kinds@.len(),
            forall|position: int|
                0 <= position < hosts@.len() ==> (
                #[trigger] hosts@[position]).allocation_log_sequence().len() == 0,
        ensures
            made.machine() == MachineIdentifier(registry.numbers.loc()),
            made.core_count() == kinds@.len(),
            made.kinds() == kinds@,
    {
        let ghost machine = MachineIdentifier(registry.numbers.loc());
        let cores = SoftwareLogicalCore::new_machine(Tracked(registry), kinds, hosts, memory);
        let made = SoftwareProcessor { cores, machine: Ghost(machine) };
        proof {
            assert(made.kinds() =~= kinds@);
        }
        made
    }
}

impl<V: CachedView + Send + Sync + 'static> MachineOwned for SoftwareProcessor<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.machine@
    }
}

/// What a refused hand-out would report; this processor holds every core until it hands them all out, so it never refuses.
#[derive(Debug)]
pub struct IntoCoresError;

impl<V: CachedView + Send + Sync + 'static> Processor<
    SoftwareMemory<V>,
    SoftwareMemoryCapabilityTable<V>,
> for SoftwareProcessor<V> {
    type Core = SoftwareLogicalCore<V>;

    type IntoCoresError = IntoCoresError;

    // The cores are numbered from zero in the order they are kept.
    open spec fn core_indices(&self) -> Set<nat> {
        Set::<nat>::range(0, self.core_count())
    }

    fn into_cores(self) -> (cores: Result<Vec<SoftwareLogicalCore<V>>, IntoCoresError>) {
        proof {
            use_type_invariant(&self);
            lemma_numbered_cores_have_indices_below_count(self.cores@, self.machine@);
        }
        Ok(self.cores)
    }
}

impl<V: CachedView + Send + Sync + 'static> SoftwareProcessor<V> {
    /// Hands out every core once, as `into_cores` does, each with the number of its place.
    pub fn into_numbered_cores(self) -> (cores: Vec<SoftwareLogicalCore<V>>)
        ensures
            cores@.len() == self.core_count(),
            cores_are_numbered_in_order(cores@, self.machine()),
            forall|position: int|
                0 <= position < cores@.len() ==> (#[trigger] cores@[position]).kind_value()
                    == self.kinds()[position],
    {
        proof {
            use_type_invariant(&self);
        }
        self.cores
    }
}

/// The machine: its processor and its memory, made from one registry, so both are of one machine.
#[verifier::reject_recursive_types(V)]
pub struct SoftwareMachine<V: CachedView + Send + Sync + 'static> {
    processor: SoftwareProcessor<V>,
    memory: SoftwareMemory<V>,
}

impl<V: CachedView + Send + Sync + 'static> SoftwareMachine<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        self.processor.machine() == self.memory.machine()
    }

    /// Makes the machine, with one core of each kind given and each with its own host memory, from its memory and the registry of
    /// its core numbers, which the memory was made with.
    pub fn new(
        memory: SoftwareMemory<V>,
        registry: Tracked<Registry>,
        kinds: &[u64],
        hosts: Vec<<V::Bare as BareBytes>::CoreMemory>,
    ) -> (made: Option<Self>)
        requires
            registry_is_well_formed(registry@),
            registry@.numbers.value()->Owned_0 == numbers_below(kinds@.len() as nat),
            MachineIdentifier(registry@.numbers.loc()) == memory.machine(),
            hosts@.len() == kinds@.len(),
            forall|position: int|
                0 <= position < hosts@.len() ==> (
                #[trigger] hosts@[position]).allocation_log_sequence().len() == 0,
        ensures
            made matches Some(made) ==> made.machine() == memory.machine(),
    {
        use wcontainers_capability_table::CapabilityTable;
        let Ok(table) = SoftwareMemoryCapabilityTable::<V>::new(&memory) else {
            return None;
        };
        let processor = SoftwareProcessor::new(registry, kinds, hosts, &table);
        Some(SoftwareMachine { processor, memory })
    }
}

impl<V: CachedView + Send + Sync + 'static> MachineOwned for SoftwareMachine<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.memory.machine()
    }
}

impl<V: CachedView + Send + Sync + 'static> Machine<
    SoftwareMemoryCapabilityTable<V>,
> for SoftwareMachine<V> {
    type Memory = SoftwareMemory<V>;

    type Processor = SoftwareProcessor<V>;

    closed spec fn processor(&self) -> SoftwareProcessor<V> {
        self.processor
    }

    fn into_parts(self) -> (parts: (SoftwareMemory<V>, SoftwareProcessor<V>)) {
        proof {
            use_type_invariant(&self);
        }
        let SoftwareMachine { processor, memory } = self;
        (memory, processor)
    }
}

} // verus!
