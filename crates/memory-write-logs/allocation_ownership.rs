use vstd::prelude::*;
use vstd::resource::Loc;

use crate::memory_allocation::*;
use crate::Coherence;

verus! {

pub ghost struct AddressSpaceLoc(pub Loc);

pub ghost struct AttachmentLoc(pub Loc);

/// The proof-only token of one address space, made once together with all of its membership.
pub trait AddressSpaceToken: Sized {
    /// The identity that the attachments to the address space and the memberships of its memory writers name.
    spec fn identity(&self) -> AddressSpaceLoc;

    /// The turns that a memory writer needs to access every allocation in the address space.
    spec fn relevant_turns(&self) -> Set<AccessTurnLoc>;

    /// Shows that another address space has a different identity.
    proof fn lemma_identity_is_unique(tracked &mut self, tracked other: &Self)
        ensures
            *final(self) == *old(self),
            final(self).identity() != other.identity(),
    ;
}

/// The way the memory writers of an address space reach an allocation, all with the same coherence.
pub ghost struct AllocationAttachment {
    /// The allocation that is attached.
    pub allocation: MemoryAllocationIdentifier,
    /// The identity of the address space that the allocation is attached to.
    pub address_space: AddressSpaceLoc,
    /// The coherence behavior that this attachment exhibits at runtime.
    pub coherence: Coherence,
    /// The attachment's own identity, which no other attachment ever has.
    pub identity: AttachmentLoc,
}

/// What a fraction of one allocation's ownership says.
pub ghost struct AllocationOwnershipFraction {
    pub allocation: MemoryAllocation,
    pub ownership_fraction: real,
    /// All attachments that have ever existed that hold this ownership instance.
    pub attachments: ISet<AllocationAttachment>,
    /// The attachments made with this fraction that were destroyed.
    pub destroyed: ISet<AllocationAttachment>,
}

impl AllocationOwnershipFraction {
    /// Whether this is all of the allocation's ownership and no attachment was ever made with it.
    pub open spec fn is_whole_and_never_attached(self) -> bool {
        self.ownership_fraction == 1real && self.attachments == ISet::<
            AllocationAttachment,
        >::empty()
    }

    /// Whether every attachment made with this fraction is coherent.
    pub open spec fn is_fully_coherent(self) -> bool {
        forall|attachment: AllocationAttachment| #[trigger]
            self.attachments.contains(attachment) ==> attachment.coherence is Coherent
    }
}

/// The values each byte can have for a writer with exclusive access after every event: every value after a non-coherent write.
pub open spec fn values_after(
    logs: WriterEventLogs,
    writer: MemoryWriterIdentifier,
    ownership: AllocationOwnershipFraction,
) -> IMap<nat, ISet<u8>> {
    if has_non_coherent_write(logs, ownership.allocation.policy_epoch) {
        IMap::new(|position: nat| true, |position: nat| ISet::<u8>::full())
    } else {
        IMap::new(
            |position: nat| true,
            |position: nat|
                ISet::new(
                    |value: u8|
                        is_possible_value(
                            logs,
                            followed(logs.index(writer), writer),
                            ownership.allocation,
                            position,
                            value,
                        ),
                ),
        )
    }
}

/// Whether the two fractions of an allocation's ownership are the whole one divided: both positive and of its allocation, the first with both sets.
pub open spec fn is_ownership_divided_into(
    whole: AllocationOwnershipFraction,
    first: AllocationOwnershipFraction,
    second: AllocationOwnershipFraction,
) -> bool {
    &&& first.allocation == whole.allocation
    &&& second.allocation == whole.allocation
    &&& first.ownership_fraction > 0real
    &&& second.ownership_fraction > 0real
    &&& first.ownership_fraction + second.ownership_fraction == whole.ownership_fraction
    &&& first.attachments == whole.attachments
    &&& second.attachments == ISet::<AllocationAttachment>::empty()
    &&& first.destroyed == whole.destroyed
    &&& second.destroyed == ISet::<AllocationAttachment>::empty()
}

/// Whether the sum is the two fractions of one allocation's ownership added: their fractions, and both sets of both.
pub open spec fn is_ownership_sum_of(
    sum: AllocationOwnershipFraction,
    first: AllocationOwnershipFraction,
    second: AllocationOwnershipFraction,
) -> bool {
    &&& sum.allocation == first.allocation
    &&& second.allocation == first.allocation
    &&& sum.ownership_fraction == first.ownership_fraction + second.ownership_fraction
    &&& sum.attachments == first.attachments.union(second.attachments)
    &&& sum.destroyed == first.destroyed.union(second.destroyed)
}

/// A fraction of one allocation's ownership, that can be further divided or combined with others.
pub trait AllocationOwnershipFractionToken: Sized {
    /// What this fraction of the ownership says.
    spec fn ownership(&self) -> AllocationOwnershipFraction;

    /// Splits off the given fraction of the ownership, which agrees with the rest and is of no attachment.
    proof fn split_to(tracked &mut self, fraction: real) -> (tracked other: Self)
        requires
            0real < fraction < old(self).ownership().ownership_fraction,
        ensures
            is_ownership_divided_into(
                old(self).ownership(),
                final(self).ownership(),
                other.ownership(),
            ),
            other.ownership().ownership_fraction == fraction,
    ;

    /// Adds another fraction of the same allocation's ownership to this one, with the attachments made with it.
    proof fn combine(tracked &mut self, tracked other: Self)
        requires
            other.ownership().allocation.identifier == old(self).ownership().allocation.identifier,
        ensures
            is_ownership_sum_of(final(self).ownership(), old(self).ownership(), other.ownership()),
    ;

    /// Shows that two fractions of one allocation's ownership agree on its writer policy.
    proof fn lemma_fractions_agree(tracked &mut self, tracked other: &Self)
        requires
            old(self).ownership().allocation.identifier == other.ownership().allocation.identifier,
        ensures
            *final(self) == *old(self),
            old(self).ownership().allocation == other.ownership().allocation,
    ;

    /// Shows that two fractions of ownership that add to more than 1 are of two allocations.
    proof fn lemma_fractions_of_two_allocations(tracked &mut self, tracked other: &Self)
        requires
            old(self).ownership().ownership_fraction + other.ownership().ownership_fraction > 1real,
        ensures
            final(self).ownership() == old(self).ownership(),
            old(self).ownership().allocation.identifier.location
                != other.ownership().allocation.identifier.location,
    ;
}

pub ghost struct AllocationAttachmentFraction {
    pub identifier: AllocationAttachment,
    pub attachment_fraction: real,
    /// The fraction of the allocation's ownership that goes exclusively with this fraction of the attachment.
    pub ownership: AllocationOwnershipFraction,
}

impl AllocationAttachmentFraction {
    /// Whether the ownership inside is of the allocation that is attached.
    pub open spec fn owns_its_allocation(self) -> bool {
        self.ownership.allocation.identifier == self.identifier.allocation
    }
}

/// Whether the two fractions of an attachment are the whole one divided: each positive, with the ownership inside divided between them.
pub open spec fn is_divided_into(
    whole: AllocationAttachmentFraction,
    first: AllocationAttachmentFraction,
    second: AllocationAttachmentFraction,
) -> bool {
    &&& first.identifier == whole.identifier
    &&& second.identifier == whole.identifier
    &&& first.attachment_fraction > 0real
    &&& second.attachment_fraction > 0real
    &&& first.attachment_fraction + second.attachment_fraction == whole.attachment_fraction
    &&& is_ownership_divided_into(whole.ownership, first.ownership, second.ownership)
}

/// Whether the sum is the two fractions of one attachment added, with the ownership inside them added.
pub open spec fn is_sum_of(
    sum: AllocationAttachmentFraction,
    first: AllocationAttachmentFraction,
    second: AllocationAttachmentFraction,
) -> bool {
    &&& sum.identifier == first.identifier
    &&& sum.attachment_fraction == first.attachment_fraction + second.attachment_fraction
    &&& is_ownership_sum_of(sum.ownership, first.ownership, second.ownership)
}

/// A fraction of one attachment of an allocation to an address space, that can be further divided or combined with others.
pub trait AllocationAttachmentFractionToken: Sized {
    type AllocationOwnershipFractionToken: AllocationOwnershipFractionToken;

    /// What this fraction of the attachment says.
    spec fn attachment(&self) -> AllocationAttachmentFraction;

    /// Splits off the given fraction of the attachment with the given fraction of the allocation's ownership, which is of no attachment.
    proof fn split_to(
        tracked &mut self,
        fraction: real,
        ownership_fraction: real,
    ) -> (tracked other: Self)
        requires
            0real < fraction < old(self).attachment().attachment_fraction,
            0real < ownership_fraction < old(self).attachment().ownership.ownership_fraction,
        ensures
            is_divided_into(old(self).attachment(), final(self).attachment(), other.attachment()),
            other.attachment().attachment_fraction == fraction,
            other.attachment().ownership.ownership_fraction == ownership_fraction,
    ;

    /// Adds another fraction of the same attachment to this one, with its fraction of the allocation's ownership.
    proof fn combine(tracked &mut self, tracked other: Self)
        requires
            other.attachment().identifier == old(self).attachment().identifier,
            other.attachment().ownership.allocation.identifier == old(
                self,
            ).attachment().ownership.allocation.identifier,
        ensures
            is_sum_of(final(self).attachment(), old(self).attachment(), other.attachment()),
    ;

    proof fn borrow_ownership_mut(tracked &mut self) -> (tracked ownership:
        &mut Self::AllocationOwnershipFractionToken)
        ensures
            ownership.ownership() == old(self).attachment().ownership,
            final(self).attachment() == (AllocationAttachmentFraction {
                ownership: final(ownership).ownership(),
                ..old(self).attachment()
            }),
    ;

    proof fn borrow_ownership(tracked &self) -> (tracked ownership:
        &Self::AllocationOwnershipFractionToken)
        ensures
            ownership.ownership() == self.attachment().ownership,
    ;

    /// Shows that this is a positive fraction of the attachment, at most all of it, with a positive fraction of the allocation's ownership.
    proof fn lemma_always_true(tracked &self)
        ensures
            0real < self.attachment().attachment_fraction <= 1real,
            0real < self.attachment().ownership.ownership_fraction,
    ;
}

} // verus!
