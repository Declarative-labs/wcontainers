#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpace;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_machine_owned::MachineOwned;

verus! {

/// A task's memory capabilities: the capabilities of the address spaces it holds, under the virtual addresses they start at.
pub trait MemoryCapabilityTable<Memory: wcontainers_memory::Memory>: MachineOwned + CapabilityTable<
    u64,
    <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
    <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
    PlacementError,
    PlacementError,
    PlacementError,
    PlacementError,
    Config = Memory,
> {
    type AddressSpace: AddressSpace<Memory>;

    proof fn lemma_ensures_on_change(&self, after: &Self)
        requires
            self.ensures_on_change(after),
        ensures
            after.machine() == self.machine(),
    ;

    proof fn lemma_ensures_on_new(&self, memory: &Memory)
        requires
            self.ensures_on_new(memory),
        ensures
            self.machine() == memory.machine(),
    ;

    broadcast proof fn lemma_always_true(&self)
        ensures
            address_spaces_are_disjoint::<Memory, Self::AddressSpace>(#[trigger] self.state()),
            forall|
                start: u64,
                capability: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
                failure: PlacementError,
            |
                #![trigger self.create_failure_is_applicable(start, capability, failure)]
                #![trigger self.duplicate_within_failure_is_applicable(start, capability, failure)]
                #![trigger self.duplicate_from_failure_is_applicable(start, capability, failure)]
                self.create_failure_is_applicable(start, capability, failure)
                    || self.duplicate_within_failure_is_applicable(start, capability, failure)
                    || self.duplicate_from_failure_is_applicable(start, capability, failure)
                    ==> placement_failure_is_applicable::<Memory, Self::AddressSpace>(
                    self.state(),
                    start,
                    capability,
                    failure,
                ),
            forall|capability: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability|
             #[trigger]
                self.create_requirements(capability),
            forall|other: &Self| #[trigger] self.duplicate_from_requirements(other),
    ;

    proof fn lemma_ensures_on_duplicate(
        capability: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
        kept: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
        copy: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
    )
        requires
            Self::ensures_on_duplicate(capability, kept, copy),
        ensures
            kept == capability,
            copy == capability,
    ;

    /// Shows that a new table fails only when no memory is left.
    proof fn lemma_new_failure_is_applicable(failure: PlacementError)
        requires
            Self::new_failure_is_applicable(failure),
        ensures
            failure is OutOfMemory,
    ;

    /// Looks up the capability that reaches an address, with the address it starts at.
    fn lookup(&self, address: u64) -> (found: Option<
        (u64, &<Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability),
    >)
        ensures
            match found {
                Some((start, capability)) => {
                    &&& self.state().contains_key(start)
                    &&& *capability == self.state().index(start)
                    &&& spans_address::<Memory, Self::AddressSpace>(start, *capability, address)
                },
                None => forall|start: u64| #[trigger]
                    self.state().contains_key(start) ==> !spans_address::<
                        Memory,
                        Self::AddressSpace,
                    >(start, self.state().index(start), address),
            },
    ;
}

/// Whether an address lies in the address space that a capability reaches, placed at `start`.
pub open spec fn spans_address<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    start: u64,
    capability: Space::AddressSpaceCapability,
    address: u64,
) -> bool {
    start <= address < start + Space::length_of(capability)
}

pub open spec fn address_spaces_are_disjoint<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(capabilities: Map<u64, Space::AddressSpaceCapability>) -> bool {
    forall|first: u64, second: u64|
        #![trigger capabilities.contains_key(first), capabilities.contains_key(second)]
        capabilities.contains_key(first) && capabilities.contains_key(second) && first != second
            ==> first + Space::length_of(capabilities.index(first)) <= second || second
            + Space::length_of(capabilities.index(second)) <= first
}

/// Whether a placement failure reports the state that placing a capability at `start` meets.
pub open spec fn placement_failure_is_applicable<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(
    capabilities: Map<u64, Space::AddressSpaceCapability>,
    start: u64,
    capability: Space::AddressSpaceCapability,
    failure: PlacementError,
) -> bool {
    let overlaps = !address_spaces_are_disjoint::<Memory, Space>(
        capabilities.insert(start, capability),
    );
    match failure {
        PlacementError::Overlap => overlaps,
        PlacementError::OutOfMemory => !overlaps,
    }
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum PlacementError {
    #[error("the address space would overlap one the task already holds")]
    Overlap,
    #[error("no memory is left")]
    OutOfMemory,
}

} // verus!
