//! A processor that keeps the machine's software logical cores, numbered once each, and lends each to one work at a time.
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
use vstd::atomic_ghost::*;
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::cell::CellId;
use vstd::prelude::*;
use vstd::tokens::InstanceId;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_processor::Processor;
use wcontainers_volatile_bytes::SharedVolatileBytes;

use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::numbers::*;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;

verus! {

/// What a slot's flag says: free with the core's permission inside, or lent with none.
pub struct LentPredicate;

impl<V: SharedVolatileBytes + Copy + 'static> AtomicInvariantPredicate<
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
pub struct Slot<V: SharedVolatileBytes + Copy + 'static> {
    lent: AtomicBool<
        (CellId, u64, InstanceId),
        Option<PointsTo<SoftwareLogicalCore<V>>>,
        LentPredicate,
    >,
    cell: PCell<SoftwareLogicalCore<V>>,
}

/// The machine's processor: it keeps one value of each core and lends it to one work at a time.
#[verifier::reject_recursive_types(V)]
pub struct SoftwareProcessor<V: SharedVolatileBytes + Copy + 'static> {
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

impl<V: SharedVolatileBytes + Copy + 'static> SoftwareProcessor<V> {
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

    /// Makes the processor of a machine of `cores` cores, each pointed at a task's table, and the numbers of its address spaces.
    pub fn new(cores: u64, memory: &SoftwareMemoryCapabilityTable<V>) -> (made: (
        Self,
        SpaceNumbers,
    ))
        ensures
            made.0.machine_of() == made.1.machine(),
            made.0.core_count() == cores,
            made.1.core_count() == cores,
    {
        let (registry, numbers) = SpaceNumbers::new_machine(cores);
        let tracked mut registry = registry.get();
        let ghost machine = registry.loc();
        let mut slots: Vec<Slot<V>> = Vec::new();
        let mut number = u64::MIN;
        while number < cores
            invariant
                number <= cores,
                registry.loc() == machine,
                registry.value() is Owned,
                registry.value()->Owned_0 == Set::<nat>::range(number as nat, cores as nat),
                registry.value()->Owned_1 is Some,
                slots@.len() == number,
                forall|made: int|
                    0 <= made < number ==> {
                        &&& (#[trigger] slots@[made]).lent.well_formed()
                        &&& slots@[made].lent.constant() == (
                            slots@[made].cell.id(),
                            made as u64,
                            machine,
                        )
                    },
            decreases cores - number,
        {
            proof {
                broadcast use vstd::set_lib::range_set_properties;

                assert(Set::<nat>::range(number as nat, cores as nat).contains(number as nat));
            }
            let tracked token = take_number(&mut registry, number as nat);
            let core = SoftwareLogicalCore::new(number, memory, Tracked(token));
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
            slots.push(Slot { lent, cell });
            number = number + 1;
        }
        let made = SoftwareProcessor { slots, machine: Ghost(machine) };
        (made, numbers)
    }
}

/// The kind the listing gives each core: every software core is of one kind.
pub const SOFTWARE_CORE_KIND: u64 = u64::MIN;

/// The number and kind of each core of a machine of `cores` cores.
pub open spec fn software_cores(cores: nat) -> Seq<(u64, u64)> {
    Seq::new(cores, |number: int| (number as u64, SOFTWARE_CORE_KIND))
}

impl<V: SharedVolatileBytes + Copy + Send + Sync + 'static> MachineOwned for SoftwareProcessor<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.machine@)
    }
}

impl<V: SharedVolatileBytes + Copy + Send + Sync + 'static> Processor<
    V,
    SoftwareMemoryCapabilityTable<V>,
> for SoftwareProcessor<V> {
    type Core = SoftwareLogicalCore<V>;

    type ListCoresError = ();

    type RunOnCoreError = NotHeld;

    closed spec fn cores(&self) -> Seq<(u64, u64)> {
        software_cores(self.slots@.len())
    }

    fn list_cores(&self) -> (listed: Result<Vec<(u64, u64)>, ()>) {
        let cores = self.slots.len();
        let mut listed: Vec<(u64, u64)> = Vec::new();
        let mut number = usize::MIN;
        while number < cores
            invariant
                cores == self.slots@.len(),
                number <= cores,
                listed@ =~= software_cores(cores as nat).take(number as int),
            decreases cores - number,
        {
            listed.push((number as u64, SOFTWARE_CORE_KIND));
            number = number + 1;
            proof {
                assert(listed@ =~= software_cores(cores as nat).take(number as int));
            }
        }
        proof {
            assert(software_cores(cores as nat).take(cores as int) =~= software_cores(
                cores as nat,
            ));
        }
        Ok(listed)
    }

    fn run_on_core<Output>(
        &self,
        core_index: u64,
        work: impl FnOnce(&mut SoftwareLogicalCore<V>) -> Output,
    ) -> (ran: Result<Output, NotHeld>) {
        proof {
            // VERUS: in an impl generic over V, the closure clauses name the core's type through the trait; this spec call lets the prover see it is SoftwareLogicalCore.
            let ghost listed = self.cores();
            use_type_invariant(self);
        }
        if core_index >= self.slots.len() as u64 {
            return Err(NotHeld::NoSuchCore);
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
            return Err(NotHeld::Busy);
        }
        let tracked mut permission = held.tracked_unwrap();
        let output = work(slot.cell.borrow_mut(Tracked(&mut permission)));
        let ran: Result<Output, NotHeld> = Ok(output);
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

} // verus!
