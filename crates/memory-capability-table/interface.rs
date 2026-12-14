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
            address_spaces_are_disjoint(#[trigger] self.state()),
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
                    ==> placement_failure_is_applicable(self.state(), start, capability, failure),
            forall|start: u64| #[trigger]
                self.state().contains_key(start) ==> self.state().index(start).machine()
                    == self.machine(),
            forall|
                start: u64,
                capability: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
            | #[trigger]
                self.create_requirements(start, capability) == (capability.machine()
                    == self.machine()),
            forall|other: &Self| #[trigger]
                self.duplicate_from_requirements(other) == (other.machine() == self.machine()),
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
                    &&& spans_address(start, *capability, address)
                },
                None => forall|start: u64| #[trigger]
                    self.state().contains_key(start) ==> !spans_address(
                        start,
                        self.state().index(start),
                        address,
                    ),
            },
        no_unwind
    ;
}

/// Whether an address lies in the address space that a capability reaches, placed at `start`.
pub open spec fn spans_address<Capability: wcontainers_address_space::AddressSpaceCapability>(
    start: u64,
    capability: Capability,
    address: u64,
) -> bool {
    start <= address < start + capability.length()
}

pub open spec fn address_spaces_are_disjoint<
    Capability: wcontainers_address_space::AddressSpaceCapability,
>(capabilities: Map<u64, Capability>) -> bool {
    forall|first: u64, second: u64|
        #![trigger capabilities.contains_key(first), capabilities.contains_key(second)]
        capabilities.contains_key(first) && capabilities.contains_key(second) && first != second
            ==> first + capabilities.index(first).length() <= second || second + capabilities.index(
            second,
        ).length() <= first
}

/// Whether a placement failure reports the state that placing a capability at `start` meets.
pub open spec fn placement_failure_is_applicable<
    Capability: wcontainers_address_space::AddressSpaceCapability,
>(
    capabilities: Map<u64, Capability>,
    start: u64,
    capability: Capability,
    failure: PlacementError,
) -> bool {
    let overlaps = !address_spaces_are_disjoint(capabilities.insert(start, capability));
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

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_memory_capability_table_default {
    MemoryCapabilityTable::lemma_always_true,
}

} // verus!
