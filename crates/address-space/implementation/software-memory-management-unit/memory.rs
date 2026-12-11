//! A machine's memory, which gives the numbers its address spaces and tasks' tables are made with, so that each one made from it
//! is of its machine; each core of the machine allocates the views of its memory on its own log.
use crate::numbers::*;
use crate::view::CachedView;
use core::marker::PhantomData;
use vstd::prelude::*;
use vstd::rwlock::{RwLock, RwLockPredicate};
use vstd::tokens::InstanceId;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};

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

/// A machine's memory: the numbers of its address spaces, behind a lock since works on several cores may make address spaces at
/// once.
pub struct SoftwareMemory<V: CachedView> {
    numbers: RwLock<SpaceNumbers, NumbersOf>,
    views: PhantomData<V>,
}

impl<V: CachedView> SoftwareMemory<V> {
    /// The numbers of the machine's address spaces.
    pub fn numbers(&self) -> (numbers: &RwLock<SpaceNumbers, NumbersOf>)
        ensures
            MachineIdentifier(numbers.pred().machine) == self.machine(),
    {
        &self.numbers
    }

    /// Makes a machine's memory with the registry of its `cores` core numbers, which its cores are made from.
    pub fn new(cores: u64) -> (made: (Self, Tracked<Registry>))
        ensures
            registry_is_well_formed(made.1@),
            made.1@.numbers.value()->Owned_0 == numbers_below(cores as nat),
            MachineIdentifier(made.1@.numbers.loc()) == made.0.machine(),
    {
        let (registry, numbers) = SpaceNumbers::new_machine(cores);
        let ghost machine = numbers.machine();
        let made = SoftwareMemory {
            numbers: RwLock::new(numbers, Ghost(NumbersOf { machine })),
            views: PhantomData,
        };
        (made, registry)
    }
}

impl<V: CachedView> MachineOwned for SoftwareMemory<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.numbers.pred().machine)
    }
}

/// Why a core made no allocation: its host had no memory to give.
#[derive(Debug)]
pub enum AllocateError {
    OutOfMemory,
}

impl<V: CachedView> wcontainers_memory::Memory for SoftwareMemory<V> {
    type View = V;

    type AllocateError = AllocateError;

    // Every host core memory a core allocates from hands out zeroed bytes.
    open spec fn allocated_byte_expectation() -> Option<u8> {
        Some(0u8)
    }
}

} // verus!
