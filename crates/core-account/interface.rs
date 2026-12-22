#![no_std]

use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::Loc;
use wcontainers_machine_owned::CoreIndex;
use wcontainers_memory_write_logs::memory_allocation::MemoryAllocationIdentifier;

verus! {

/// The proof-only record of how much of each allocation one address space holds.
pub trait AddressSpaceAccount: Sized + Send {
    /// The accounting that the account belongs to.
    spec fn accounting(&self) -> AllocationAccountingLoc;

    /// The index of the logical core that owns the address space.
    spec fn owning_core_index(&self) -> CoreIndex;

    /// The fraction of the allocation that the address space holds.
    spec fn fraction(&self, allocation: MemoryAllocationIdentifier) -> real;
}

/// The proof-only record of how much of each allocation one logical core has placed in all address spaces together.
pub trait CoreAccount: Sized + Send {
    /// The account that an address space in the same accounting has.
    type AddressSpaceAccount: AddressSpaceAccount;

    /// The accounting that the account belongs to.
    spec fn accounting(&self) -> AllocationAccountingLoc;

    /// The index of the account's logical core.
    spec fn core_index(&self) -> CoreIndex;

    /// How much of the allocation the logical core has placed in all address spaces together, negative when it took out more than it placed.
    spec fn fraction_placed(&self, allocation: MemoryAllocationIdentifier) -> real;

    /// Makes the account of a new address space.
    proof fn new_address_space_account(
        tracked &self,
        tracked credit: OpenInvariantCredit,
    ) -> (tracked account: Self::AddressSpaceAccount)
        ensures
            account.accounting() == self.accounting(),
            account.owning_core_index() == self.core_index(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                account.fraction(allocation) == 0real,
        opens_invariants [allocation_accounting_namespace()]
    ;

    /// Records what the logical core placed in the address space, negative where it took a fraction out, and makes this logical core its owner.
    proof fn record_placed_fractions(
        tracked &mut self,
        tracked address_space: &mut Self::AddressSpaceAccount,
        tracked credit: OpenInvariantCredit,
        placed: spec_fn(MemoryAllocationIdentifier) -> real,
    )
        requires
            old(address_space).accounting() == old(self).accounting(),
            old(address_space).owning_core_index() == old(self).core_index() || forall|
                allocation: MemoryAllocationIdentifier,
            | #[trigger]
                placed(allocation) == 0real,
        ensures
            final(address_space).accounting() == old(address_space).accounting(),
            final(address_space).owning_core_index() == old(self).core_index(),
            final(self).accounting() == old(self).accounting(),
            final(self).core_index() == old(self).core_index(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(address_space).fraction(allocation) == old(address_space).fraction(allocation)
                    + placed(allocation),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).fraction_placed(allocation) == old(self).fraction_placed(allocation)
                    + placed(allocation),
        opens_invariants [allocation_accounting_namespace()]
    ;
}

/// Identifies the accounting of one memory's allocations, which the accounts of its logical cores and address spaces belong to.
pub ghost struct AllocationAccountingLoc(pub Loc);

/// The namespace of a machine's accounting of allocations, which is not the one of the write logs.
pub open spec fn allocation_accounting_namespace() -> int {
    2
}

/// Whether the account is the logical core's in the accounting, with nothing placed yet.
pub open spec fn is_new_core_account(
    account: impl CoreAccount,
    accounting: AllocationAccountingLoc,
    core_index: CoreIndex,
) -> bool {
    &&& account.accounting() == accounting
    &&& account.core_index() == core_index
    &&& forall|allocation: MemoryAllocationIdentifier| #[trigger]
        account.fraction_placed(allocation) == 0real
}

} // verus!
