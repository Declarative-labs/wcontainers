//! A machine's memory, which allocates the views of its memory and gives the numbers its address spaces and tasks' tables are made
//! with, so that each one made from it is of its machine.
use crate::counted::{Counted, CountingAllocator};
use crate::numbers::*;
use crate::view::CachedView;
use vstd::prelude::*;
use vstd::rwlock::{RwLock, RwLockPredicate};
use vstd::tokens::InstanceId;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_memory::Memory as _;
use wcontainers_volatile_bytes::VolatileBytes;
use wcontainers_volatile_bytes_counted::BareBytes;

verus! {

/// What the lock around the numbers of a machine's address spaces keeps: they are this machine's.
pub ghost struct NumbersOf {
    pub machine: InstanceId,
}

impl RwLockPredicate<SpaceNumbers> for NumbersOf {
    open spec fn inv(self, numbers: SpaceNumbers) -> bool {
        numbers.machine() == self.machine
    }
}

/// A machine's memory: the allocator of its views and the numbers of its address spaces, behind a lock since works on several cores
/// may make address spaces at once.
pub struct SoftwareMemory<V: CachedView> {
    numbers: RwLock<SpaceNumbers, NumbersOf>,
    allocator: V::Allocator,
}

impl<V: CachedView> SoftwareMemory<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        self.allocator.machine() == MachineIdentifier(self.numbers.pred().machine)
    }

    /// The numbers of the machine's address spaces.
    pub fn numbers(&self) -> (numbers: &RwLock<SpaceNumbers, NumbersOf>)
        ensures
            MachineIdentifier(numbers.pred().machine) == self.machine(),
    {
        &self.numbers
    }

    /// The allocator below, for this crate's platform code.
    pub(crate) fn allocator(&self) -> &V::Allocator {
        &self.allocator
    }
}

impl<B: BareBytes + Send + Sync> SoftwareMemory<Counted<B>> {
    /// Makes a machine's memory over bare memory, with the registry of its `cores` core numbers, which its processor is made from.
    ///
    /// It is private to this crate, so no code outside it puts its own memory under a machine.
    pub(crate) fn new(memory: B::Memory, cores: u64) -> (made: (Self, Tracked<Registry>))
        ensures
            registry_is_well_formed(made.1@),
            made.1@.numbers.value()->Owned_0 == numbers_below(cores as nat),
            MachineIdentifier(made.1@.numbers.loc()) == made.0.machine(),
    {
        let (registry, numbers) = SpaceNumbers::new_machine(cores);
        let ghost machine = numbers.machine();
        let allocator = CountingAllocator::new(memory, Ghost(MachineIdentifier(machine)));
        let made = SoftwareMemory {
            numbers: RwLock::new(numbers, Ghost(NumbersOf { machine })),
            allocator,
        };
        (made, registry)
    }
}

impl<V: CachedView> MachineOwned for SoftwareMemory<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.numbers.pred().machine)
    }
}

impl<V: CachedView> wcontainers_memory::Memory for SoftwareMemory<V> {
    type View = V;

    type AllocateError = <V::Allocator as wcontainers_memory::Memory>::AllocateError;

    fn allocate(&self, length: u64) -> (allocated: Result<V, Self::AllocateError>) {
        proof {
            use_type_invariant(self);
        }
        self.allocator.allocate(length)
    }

    fn deallocate(&self, view: V) {
        proof {
            use_type_invariant(self);
        }
        self.allocator.deallocate(view)
    }
}

} // verus!
