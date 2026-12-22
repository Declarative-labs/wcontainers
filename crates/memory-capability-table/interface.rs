#![no_std]

use thiserror::Error;
use vstd::prelude::*;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_address_space::{AddressSpace, OutOfMemory};
use wcontainers_capability_table::CapabilityTable;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_core_account::{
    AddressSpaceAccount as _, AllocationAccountingLoc, CoreAccount as _,
};
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_memory_write_logs::{
    allocation_ownership::AddressSpaceLoc, memory_allocation::MemoryAllocationLoc,
};

verus! {

/// A task's memory capabilities: the capabilities of the address spaces it holds, under the virtual addresses they start at.
#[allow(
    reviewable::explicit_shared_error::PlacementError,
    reason = "create, duplicate_within and duplicate_from are each a placement of an address space capability at an address, which fails in the same two ways whichever of them asks"
)]
pub trait MemoryCapabilityTable<Memory: wcontainers_memory::Memory>: MachineOwned + CapabilityTable<
    u64,
    <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
    Self::AddressSpace,
    PlacementError,
    PlacementError,
    PlacementError,
> {
    type AddressSpace: AddressSpace<Memory>;

    /// Makes an empty table for address spaces of the machine and the accounting.
    #[allow(
        reviewable::proof_only_argument,
        reason = "the identity of a machine and of an accounting exist only in proofs"
    )]
    fn new(
        machine: Ghost<MachineIdentifier>,
        allocation_accounting: Ghost<AllocationAccountingLoc>,
    ) -> (made: Result<Self, OutOfMemory>) where Self: Sized
        ensures
            made matches Ok(table) ==> {
                &&& table.state() == Map::<
                    u64,
                    <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
                >::empty()
                &&& table.machine() == machine@
                &&& table.allocation_accounting() == allocation_accounting@
            },
        no_unwind
    ;

    /// The accounting of allocations in which each of the task's address spaces has its account.
    spec fn allocation_accounting(&self) -> AllocationAccountingLoc;

    proof fn lemma_ensures_on_change(&self, after: &Self)
        requires
            self.ensures_on_change(after),
        ensures
            after.machine() == self.machine(),
            after.allocation_accounting() == self.allocation_accounting(),
    ;

    broadcast proof fn lemma_always_true(&self)
        ensures
            address_spaces_are_disjoint(#[trigger] self.state()),
            forall|
                start: u64,
                capability: <Self::AddressSpace as AddressSpace<Memory>>::AddressSpaceCapability,
                failure: PlacementError,
            |
                #![trigger self.duplicate_within_failure_is_applicable(start, capability, failure)]
                #![trigger self.duplicate_from_failure_is_applicable(start, capability, failure)]
                self.duplicate_within_failure_is_applicable(start, capability, failure)
                    || self.duplicate_from_failure_is_applicable(start, capability, failure)
                    ==> placement_failure_is_applicable(self.state(), start, capability, failure),
            forall|start: u64, address_space: Self::AddressSpace, failure: PlacementError|
             #[trigger]
                self.create_failure_is_applicable(start, address_space, failure)
                    ==> placement_failure_is_applicable(
                    self.state(),
                    start,
                    address_space.capability(),
                    failure,
                ),
            forall|start: u64| #[trigger]
                self.state().contains_key(start) ==> self.state().index(start).machine()
                    == self.machine(),
            self.configs().dom() == self.state().dom(),
            forall|start: u64| #[trigger]
                self.state().contains_key(start) ==> {
                    &&& self.configs().index(start).config.capability() == self.state().index(start)
                    &&& self.configs().index(start).config.account().accounting()
                        == self.allocation_accounting()
                },
            forall|start: u64, address_space: Self::AddressSpace| #[trigger]
                self.create_requirements(start, address_space) == {
                    &&& address_space.machine() == self.machine()
                    &&& address_space.account().accounting() == self.allocation_accounting()
                    &&& address_space.is_accounted_for()
                    &&& self.state().contains_key(start) && self.configs().index(start).fraction
                        + self.unowned_fraction(self.configs().index(start).identity) < 1real
                        ==> wcontainers_address_space::serial_allocations::<Memory, _>(
                        address_space,
                    ).subset_of(
                        wcontainers_address_space::serial_allocations::<Memory, _>(
                            self.configs().index(start).config,
                        ),
                    )
                },
            forall|after: Self::AddressSpace, before: Self::AddressSpace| #[trigger]
                Self::shared_change_requirements(after, before)
                    == wcontainers_address_space::serial_allocations::<Memory, _>(after).subset_of(
                    wcontainers_address_space::serial_allocations::<Memory, _>(before),
                ),
            forall|other: &Self| #[trigger]
                self.duplicate_from_requirements(other) == (other.machine() == self.machine()
                    && other.allocation_accounting() == self.allocation_accounting()),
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

/// The `Serial` allocations that the task reaches through the address spaces the table has, each with the address space.
pub open spec fn reachable_serial_allocations<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(memory_capabilities: MemoryCapabilities) -> Set<(AddressSpaceLoc, MemoryAllocationLoc)> {
    memory_capabilities.configs().values().map(
        |
            own: wcontainers_capability_table::CapabilityConfigFraction<
                MemoryCapabilities::AddressSpace,
            >,
        |
            wcontainers_address_space::serial_allocations::<Memory, _>(own.config),
    ).flatten()
}

/// Whether an address lies in the address space that a capability reaches, placed at `start`.
pub open spec fn spans_address(
    start: u64,
    capability: impl wcontainers_address_space::AddressSpaceCapability,
    address: u64,
) -> bool {
    start <= address < start + capability.length()
}

pub open spec fn address_spaces_are_disjoint(
    capabilities: Map<u64, impl wcontainers_address_space::AddressSpaceCapability>,
) -> bool {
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
