#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpace;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// A task's memory capabilities: the capabilities of the address spaces it holds, under the virtual addresses they start at.
pub trait MemoryCapabilityTable<MemoryView: VolatileBytes>: CapabilityTable<
    u64,
    <Self::AddressSpace as AddressSpace<MemoryView>>::AddressSpaceCapability,
    <Self::AddressSpace as AddressSpace<MemoryView>>::AddressSpaceCapability,
    PlacementError,
    PlacementError,
    PlacementError,
    PlacementError,
> {
    type AddressSpace: AddressSpace<MemoryView>;

    broadcast proof fn lemma_always_true(&self)
        ensures
            address_spaces_are_disjoint::<MemoryView, Self::AddressSpace>(#[trigger] self.state()),
    ;

    /// Looks up the capability that reaches an address, with the address it starts at.
    fn lookup(&self, address: u64) -> (found: Option<
        (u64, &<Self::AddressSpace as AddressSpace<MemoryView>>::AddressSpaceCapability),
    >)
        ensures
            match found {
                Some((start, capability)) => {
                    &&& self.state().contains_key(start)
                    &&& *capability == self.state().index(start)
                    &&& spans_address::<MemoryView, Self::AddressSpace>(start, *capability, address)
                },
                None => forall|start: u64| #[trigger]
                    self.state().contains_key(start) ==> !spans_address::<
                        MemoryView,
                        Self::AddressSpace,
                    >(start, self.state().index(start), address),
            },
    ;
}

/// Whether an address lies in the address space that a capability reaches, placed at `start`.
pub open spec fn spans_address<MemoryView: VolatileBytes, Space: AddressSpace<MemoryView>>(
    start: u64,
    capability: Space::AddressSpaceCapability,
    address: u64,
) -> bool {
    start <= address < start + Space::length_of(capability)
}

pub open spec fn address_spaces_are_disjoint<
    MemoryView: VolatileBytes,
    Space: AddressSpace<MemoryView>,
>(capabilities: Map<u64, Space::AddressSpaceCapability>) -> bool {
    forall|first: u64, second: u64|
        #![trigger capabilities.contains_key(first), capabilities.contains_key(second)]
        capabilities.contains_key(first) && capabilities.contains_key(second) && first != second
            ==> first + Space::length_of(capabilities.index(first)) <= second || second
            + Space::length_of(capabilities.index(second)) <= first
}

// TODO: give each variant its own clause, which needs a clause per failure on the generic capability table.
#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum PlacementError {
    #[error("the address space would overlap one the task already holds")]
    Overlap,
    #[error("no memory is left")]
    OutOfMemory,
}

} // verus!
