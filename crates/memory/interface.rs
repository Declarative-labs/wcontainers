#![no_std]

pub mod allocation_log;

use vstd::prelude::*;
use wcontainers_core_account::{AllocationAccountingLoc, CoreAccount};
use wcontainers_invariant_namespace::InvariantNamespace;
use wcontainers_machine_owned::{CoreIndex, MachineOwned};
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceToken, AllocationAttachment, AllocationOwnershipFraction,
    AllocationOwnershipFractionToken,
};
use wcontainers_memory_write_logs::memory_writer::{MemoryWriter, MemoryWriterState};
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes};

verus! {

pub trait Memory: MachineOwned + Sync {
    /// The view of this machine's memory that each allocation is seen through.
    type View: SharedVolatileBytesMut;

    /// An allocation of this machine's memory that is attached to no address space yet.
    type UnattachedAllocation: UnattachedAllocation<View = Self::View>;

    type AllocateError;

    /// A logical core's account in the proof-only accounting of this memory's allocations.
    type CoreAccount: CoreAccount;

    /// The value every byte of a new allocation starts with, or none when the memory promises no starting value.
    spec fn allocated_byte_expectation() -> Option<u8>;

    /// The accounting of this memory's allocations, which the accounts of its logical cores and address spaces belong to.
    spec fn allocation_accounting(&self) -> AllocationAccountingLoc;

    /// The logical cores that have an account in the accounting of this memory's allocations.
    spec fn cores_with_accounts(&self) -> Set<CoreIndex>;

    /// Makes the logical core's account in the accounting.
    proof fn new_core_account(
        tracked &mut self,
        core_index: CoreIndex,
        tracked credit: vstd::invariant::OpenInvariantCredit,
    ) -> (tracked account: Self::CoreAccount)
        requires
            !old(self).cores_with_accounts().contains(core_index),
        ensures
            final(self).machine() == old(self).machine(),
            final(self).allocation_accounting() == old(self).allocation_accounting(),
            final(self).cores_with_accounts() == old(self).cores_with_accounts().insert(core_index),
            wcontainers_core_account::is_new_core_account(
                account,
                old(self).allocation_accounting(),
                core_index,
            ),
        opens_invariants [InvariantNamespace::AllocationAccounting as int]
    ;
}

/// An allocation that is attached to no address space, so that nothing reads or writes it.
pub trait UnattachedAllocation: Sized {
    /// The view that the allocation is seen through once it is attached.
    type View: VolatileBytes;

    /// The ownership of the allocation, which is all of it.
    spec fn ownership(&self) -> AllocationOwnershipFraction;

    /// Borrows the token of the allocation's ownership.
    proof fn borrow_ownership(tracked &self) -> (tracked ownership:
        &<<Self::View as VolatileBytes>::MemoryWriter as MemoryWriter>::AllocationOwnershipFractionToken)
        ensures
            ownership.ownership() == self.ownership(),
    ;

    /// Attaches the allocation to the address space for the first time and returns a view of all of it.
    #[allow(
        reviewable::proof_only_argument,
        reason = "the token of an address space exists only in proofs"
    )]
    fn attach(
        self,
        memory_writer: &mut <Self::View as VolatileBytes>::MemoryWriter,
        address_space: Tracked<
            &<<Self::View as VolatileBytes>::MemoryWriter as MemoryWriter>::AddressSpaceToken,
        >,
    ) -> (view: Self::View)
        requires
            self.ownership().is_whole_and_never_attached(),
            self.ownership().destroyed == ISet::<AllocationAttachment>::empty(),
            old(memory_writer).writer_state().belongs_to(address_space@.identity()),
            self.ownership().allocation.policy.access_ordering is Serial ==> old(
                memory_writer,
            ).writer_state().has_all_membership(address_space@.identity()),
        ensures
            ({
                let target = view.spec_view_target();
                let attachment = target.attachment;
                let allocation = self.ownership().allocation;

                &&& target.start == 0
                &&& target.length == allocation.identifier.length
                &&& attachment.attachment_fraction == 1real
                &&& attachment.identifier.address_space == address_space@.identity()
                &&& attachment.ownership == (AllocationOwnershipFraction {
                    attachments: ISet::<AllocationAttachment>::empty().insert(
                        attachment.identifier,
                    ),
                    ..self.ownership()
                })
                &&& exists|checkpointed: MemoryWriterState| #[trigger]
                    wcontainers_memory_write_logs::memory_writer::is_after_checkpoint(
                        checkpointed,
                        old(memory_writer).writer_state(),
                        attachment,
                    ) && final(memory_writer).writer_state() == checkpointed.with_turns(
                        address_space@.identity(),
                        checkpointed.membership(address_space@.identity()).turns.insert(
                            allocation.identifier.location,
                        ),
                    )
            }),
        no_unwind
    ;

    /// Destroys the attachment of a view of all of an allocation, and returns the allocation attached to no address space again.
    fn destroy_attachment(view: Self::View) -> (unattached: Self)
        requires
            view.spec_view_target().attachment.ownership.ownership_fraction == 1real,
            view.spec_view_target().attachment.attachment_fraction == 1real,
            view.spec_view_target().start == 0,
            view.spec_view_target().length
                == view.spec_view_target().attachment.ownership.allocation.identifier.length,
        ensures
            unattached.ownership() == (AllocationOwnershipFraction {
                destroyed: view.spec_view_target().attachment.ownership.destroyed.insert(
                    view.spec_view_target().attachment.identifier,
                ),
                ..view.spec_view_target().attachment.ownership
            }),
        no_unwind
    ;
}

/// The memory writer that a memory's views are read and written under.
pub type MemoryWriterOf<Memory> =
    <<Memory as crate::Memory>::View as wcontainers_volatile_bytes::VolatileBytes>::MemoryWriter;

} // verus!
