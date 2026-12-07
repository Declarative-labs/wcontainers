//! A processor that keeps the machine's software logical cores, numbered once each, and lends each to one work at a time.
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
use vstd::atomic_ghost::*;
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::cell::CellId;
use vstd::prelude::*;
use vstd::tokens::InstanceId;
// VERUS: these names are used only by spec code, which plain builds leave out, so their import is left out of plain builds.
use wcontainers_capability_table::CapabilityTable;
#[cfg(verus_keep_ghost)]
use wcontainers_logical_core::*;
#[cfg(verus_keep_ghost)]
use wcontainers_machine_owned::MachineIdentifier;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_processor::Processor;

use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::numbers::*;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_address_space_software_memory_management_unit::view::CachedView;
use wcontainers_machine::Machine;

verus! {

/// What a slot's flag says: free with the core's permission inside, or lent with none.
pub struct LentPredicate;

impl<V: CachedView + 'static> AtomicInvariantPredicate<
    (CellId, u64, InstanceId),
    bool,
    Option<PointsTo<SoftwareLogicalCore<V>>>,
> for LentPredicate {
    open spec fn atomic_inv(
        slot: (CellId, u64, InstanceId),
        lent: bool,
        held: Option<PointsTo<SoftwareLogicalCore<V>>>,
    ) -> bool {
        &&& lent == (held is None)
        &&& held matches Some(permission) ==> {
            &&& permission.id() == slot.0
            &&& permission.value().index() == slot.1 as nat
            &&& permission.value().machine() == MachineIdentifier(slot.2)
        }
    }
}

/// One core of the machine, in a cell, with the flag that says whether a work holds it.
#[verifier::reject_recursive_types(V)]
pub struct Slot<V: CachedView + 'static> {
    lent: AtomicBool<
        (CellId, u64, InstanceId),
        Option<PointsTo<SoftwareLogicalCore<V>>>,
        LentPredicate,
    >,
    cell: PCell<SoftwareLogicalCore<V>>,
    kind: u64,
}

/// The machine's processor: it keeps one value of each core and lends it to one work at a time.
#[verifier::reject_recursive_types(V)]
pub struct SoftwareProcessor<V: CachedView + 'static> {
    slots: Vec<Slot<V>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    machine: Ghost<InstanceId>,
}

/// Why a run did not start: no core has the number, or a work already holds it.
pub enum NotHeld {
    NoSuchCore,
    Busy,
}

impl<V: CachedView + 'static> SoftwareProcessor<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& forall|number: int|
            0 <= number < self.slots@.len() ==> {
                &&& (#[trigger] self.slots@[number]).lent.well_formed()
                &&& self.slots@[number].lent.constant() == (
                    self.slots@[number].cell.id(),
                    number as u64,
                    self.machine@,
                )
            }
    }

    /// The machine whose registry numbered the cores.
    pub closed spec fn machine_of(self) -> InstanceId {
        self.machine@
    }

    /// The number of cores the processor keeps.
    pub closed spec fn core_count(self) -> nat {
        self.slots@.len()
    }
}

impl<V: CachedView + Send + Sync + 'static> SoftwareProcessor<V> {
    /// Makes the machine's processor with one core of each kind given, from the registry of its core numbers, each core pointed at a
    /// task's table.
    pub fn new(
        Tracked(registry): Tracked<Registry>,
        kinds: &[u64],
        memory: &SoftwareMemoryCapabilityTable<V>,
    ) -> (made: Self)
        requires
            registry_is_well_formed(registry),
            registry.numbers.value()->Owned_0 == Set::<nat>::range(0, kinds@.len() as nat),
        ensures
            made.machine_of() == registry.numbers.loc(),
            made.machine() == MachineIdentifier(registry.numbers.loc()),
            made.cores() == Seq::new(kinds@.len(), |number: int| (number as u64, kinds@[number])),
            made.core_count() == kinds@.len(),
    {
        let cores = kinds.len() as u64;
        let tracked mut registry = registry;
        let ghost machine = registry.numbers.loc();
        let mut slots: Vec<Slot<V>> = Vec::new();
        let mut number = u64::MIN;
        while number < cores
            invariant
                cores == kinds@.len(),
                number <= cores,
                registry_is_well_formed(registry),
                registry.numbers.loc() == machine,
                registry.numbers.value()->Owned_0 == Set::<nat>::range(number as nat, cores as nat),
                slots@.len() == number,
                forall|made: int|
                    0 <= made < number ==> {
                        &&& (#[trigger] slots@[made]).lent.well_formed()
                        &&& slots@[made].lent.constant() == (
                            slots@[made].cell.id(),
                            made as u64,
                            machine,
                        )
                        &&& slots@[made].kind == kinds@[made]
                    },
            decreases cores - number,
        {
            proof {
                broadcast use vstd::set_lib::range_set_properties;

                assert(Set::<nat>::range(number as nat, cores as nat).contains(number as nat));
            }
            let tracked token = take_number(&mut registry, number as nat);
            let kind = kinds[number as usize];
            let core = SoftwareLogicalCore::new(number, kind, memory, Tracked(token));
            let (cell, Tracked(permission)) = PCell::new(core);
            let lent = AtomicBool::new(
                Ghost((cell.id(), number, machine)),
                false,
                Tracked(Some(permission)),
            );
            proof {
                broadcast use vstd::set_lib::range_set_properties;

                assert(Set::<nat>::range(number as nat, cores as nat).remove(number as nat)
                    =~= Set::<nat>::range((number + 1) as nat, cores as nat));
            }
            slots.push(Slot { lent, cell, kind });
            number = number + 1;
        }
        let made = SoftwareProcessor { slots, machine: Ghost(machine) };
        proof {
            assert(made.cores() =~= Seq::new(
                kinds@.len(),
                |number: int| (number as u64, kinds@[number]),
            ));
        }
        made
    }

    /// Lends the core to the work as `run_on_core` does, refusing a number at or above the core count as no such core.
    pub fn lend_core<Input, Output>(
        &self,
        core_index: u64,
        input: Input,
        work: impl FnOnce(&mut SoftwareLogicalCore<V>, Input) -> Output,
    ) -> (ran: Result<Output, (NotHeld, Input)>)
        requires
            forall|core: &mut SoftwareLogicalCore<V>|
                core.index() == core_index && core.machine() == self.machine()
                    ==> #[trigger] work.requires((core, input)),
            forall|core: &mut SoftwareLogicalCore<V>, output: Output| #[trigger]
                work.ensures((core, input), output) ==> final(core).index() == core.index()
                    && final(core).machine() == core.machine(),
        ensures
            match ran {
                Ok(output) => exists|core: &mut SoftwareLogicalCore<V>|
                    core.index() == core_index && core.machine() == self.machine()
                        && #[trigger] work.ensures((core, input), output),
                Err((refused, returned)) => returned == input && (refused is NoSuchCore
                    <==> core_index >= self.core_count()),
            },
    {
        proof {
            use_type_invariant(self);
        }
        if core_index >= self.slots.len() as u64 {
            return Err((NotHeld::NoSuchCore, input));
        }
        let slot = &self.slots[core_index as usize];
        proof {
            assert(slot == self.slots@[core_index as int]);
        }
        // The one atomic step on this path: a second work asked to run on a lent core is refused, never made to wait.
        let tracked mut held: Option<PointsTo<SoftwareLogicalCore<V>>> = None;
        let taken =
            atomic_with_ghost!(&slot.lent => compare_exchange(false, true);
            returning result;
            ghost free => {
                if result is Ok {
                    vstd::modes::tracked_swap(&mut held, &mut free);
                }
            }
        );
        if taken.is_err() {
            return Err((NotHeld::Busy, input));
        }
        let tracked mut permission = held.tracked_unwrap();
        let output = work(slot.cell.borrow_mut(Tracked(&mut permission)), input);
        let ran: Result<Output, (NotHeld, Input)> = Ok(output);
        proof {
            assert(ran->Ok_0 == output);
        }
        // The core is given back for the next work.
        atomic_with_ghost!(&slot.lent => store(false);
            ghost free => {
                free = Some(permission);
            }
        );
        ran
    }
}

/// The number and kind of each core kept in the slots.
spec fn listed_cores<V: CachedView + 'static>(slots: Seq<Slot<V>>) -> Seq<(u64, u64)> {
    Seq::new(slots.len(), |number: int| (number as u64, slots[number].kind))
}

impl<V: CachedView + Send + Sync + 'static> MachineOwned for SoftwareProcessor<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.machine@)
    }
}

impl<V: CachedView + Send + Sync + 'static> Processor<
    SoftwareMemory<V>,
    SoftwareMemoryCapabilityTable<V>,
> for SoftwareProcessor<V> {
    type Core = SoftwareLogicalCore<V>;

    type ListCoresError = ();

    type RunOnCoreError = NotHeld;

    closed spec fn cores(&self) -> Seq<(u64, u64)> {
        listed_cores(self.slots@)
    }

    fn list_cores(&self) -> (listed: Result<Vec<(u64, u64)>, ()>) {
        let cores = self.slots.len();
        let mut listed: Vec<(u64, u64)> = Vec::new();
        let mut number = usize::MIN;
        while number < cores
            invariant
                cores == self.slots@.len(),
                number <= cores,
                listed@ =~= listed_cores(self.slots@).take(number as int),
            decreases cores - number,
        {
            listed.push((number as u64, self.slots[number].kind));
            number = number + 1;
            proof {
                assert(listed@ =~= listed_cores(self.slots@).take(number as int));
            }
        }
        proof {
            assert(listed_cores(self.slots@).take(cores as int) =~= listed_cores(self.slots@));
        }
        Ok(listed)
    }

    fn run_on_core<Input, Output>(
        &self,
        core_index: u64,
        input: Input,
        work: impl FnOnce(&mut SoftwareLogicalCore<V>, Input) -> Output,
    ) -> (ran: Result<Output, (NotHeld, Input)>) {
        proof {
            // VERUS: in an impl generic over V, the closure clauses name the core's type through the trait; this spec call lets the prover see it is SoftwareLogicalCore.
            let ghost listed = self.cores();
        }
        self.lend_core(core_index, input, work)
    }
}

impl<V: CachedView + Send + Sync + 'static> SoftwareProcessor<V> {
    /// Each listed core's number is its place in the listing, below the core count.
    pub proof fn lemma_cores_are_numbered(&self)
        ensures
            self.cores().len() == self.core_count(),
            forall|position: int|
                0 <= position < self.cores().len() ==> (#[trigger] self.cores()[position]).0
                    == position as u64,
    {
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

    /// Makes the machine, with one core of each kind given, from its memory and the registry of its core numbers, which the memory
    /// was made with.
    pub fn new(memory: SoftwareMemory<V>, registry: Tracked<Registry>, kinds: &[u64]) -> (made:
        Option<Self>)
        requires
            registry_is_well_formed(registry@),
            registry@.numbers.value()->Owned_0 == Set::<nat>::range(0, kinds@.len() as nat),
            MachineIdentifier(registry@.numbers.loc()) == memory.machine(),
        ensures
            made matches Some(made) ==> made.machine() == memory.machine(),
    {
        let Ok(table) = SoftwareMemoryCapabilityTable::<V>::new(&memory) else {
            return None;
        };
        let processor = SoftwareProcessor::new(registry, kinds, &table);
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

    fn processor(&self) -> (processor: &SoftwareProcessor<V>) {
        proof {
            use_type_invariant(self);
        }
        &self.processor
    }

    fn memory(&self) -> (memory: &SoftwareMemory<V>) {
        proof {
            use_type_invariant(self);
        }
        &self.memory
    }
}

} // verus!
