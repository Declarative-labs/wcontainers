#![no_std]

use vstd::prelude::*;
use wcontainers_invariant_namespace::InvariantNamespace;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::writer_policy::*;
use wcontainers_memory_write_logs::*;

verus! {

/// Bytes that something else may be changing while they are held.
pub trait VolatileBytes {
    /// The memory writer that reads or writes the bytes.
    type MemoryWriter: MemoryWriter;

    /// The coherence behavior that bytes of this type exhibit at runtime.
    spec fn coherence() -> Coherence;

    /// Which memory the bytes are a view of.
    spec fn spec_view_target(&self) -> MemoryViewTarget;

    /// Shows that the attachment the bytes are reached through owns its allocation and has the coherence that the type of the bytes says.
    proof fn lemma_attachment_has_coherence_of_bytes(tracked &self)
        ensures
            self.spec_view_target().attachment.identifier.coherence == Self::coherence(),
            self.spec_view_target().attachment.owns_its_allocation(),
    ;

    /// Returns a reference to the fraction of the attachment that these bytes are reached through.
    proof fn borrow_attachment(tracked &self) -> (tracked attachment:
        &<Self::MemoryWriter as MemoryWriter>::AllocationAttachmentFractionToken)
        ensures
            attachment.attachment() == self.spec_view_target().attachment,
            attachment.attachment().owns_its_allocation(),
    ;

    fn len(&self) -> (length: u64)
        ensures
            length == self.spec_view_target().length,
        no_unwind
    ;

    fn is_empty(&self) -> (empty: bool)
        ensures
            empty == (self.spec_view_target().length == 0),
        no_unwind
    {
        self.len() == u64::MIN
    }

    /// Returns the bytes at the offset, by value.
    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut Self::MemoryWriter,
        offset: u64,
    ) -> (bytes: [u8; LENGTH])
        requires
            offset + LENGTH <= self.spec_view_target().length,
            may_access(old(memory_writer).writer_state(), self.spec_view_target().attachment),
        ensures
            reads_are_logged(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                self.spec_view_target(),
                offset,
                bytes@,
            ),
        no_unwind
    ;

    /// Copies bytes from the offset into the whole buffer.
    fn read_at(&self, memory_writer: &mut Self::MemoryWriter, offset: u64, into: &mut [u8])
        requires
            offset + old(into)@.len() <= self.spec_view_target().length,
            may_access(old(memory_writer).writer_state(), self.spec_view_target().attachment),
        ensures
            final(into)@.len() == old(into)@.len(),
            reads_are_logged(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                self.spec_view_target(),
                offset,
                final(into)@,
            ),
        no_unwind
    ;

    /// Copies bytes from the start into the whole buffer.
    fn read(&self, memory_writer: &mut Self::MemoryWriter, into: &mut [u8])
        requires
            old(into)@.len() <= self.spec_view_target().length,
            may_access(old(memory_writer).writer_state(), self.spec_view_target().attachment),
        ensures
            final(into)@.len() == old(into)@.len(),
            reads_are_logged(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                self.spec_view_target(),
                0,
                final(into)@,
            ),
        no_unwind
    {
        self.read_at(memory_writer, u64::MIN, into)
    }
}

pub trait VolatileBytesMut: VolatileBytes + Sized {
    /// Stores the bytes at the offset, by value.
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut Self::MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    )
        requires
            offset + LENGTH <= old(self).spec_view_target().length,
            may_write(
                old(memory_writer).writer_state(),
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            writes_are_logged(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
        no_unwind
    ;

    /// Copies the whole buffer to the offset.
    fn write_at(&mut self, memory_writer: &mut Self::MemoryWriter, offset: u64, bytes: &[u8])
        requires
            offset + bytes@.len() <= old(self).spec_view_target().length,
            may_write(
                old(memory_writer).writer_state(),
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            writes_are_logged(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
        no_unwind
    ;

    /// Copies the whole buffer to the start.
    fn write(&mut self, memory_writer: &mut Self::MemoryWriter, bytes: &[u8])
        requires
            bytes@.len() <= old(self).spec_view_target().length,
            may_write(old(memory_writer).writer_state(), old(self).spec_view_target(), 0, bytes@),
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            writes_are_logged(
                final(memory_writer).writer_state(),
                old(memory_writer).writer_state(),
                old(self).spec_view_target(),
                0,
                bytes@,
            ),
        no_unwind
    {
        self.write_at(memory_writer, u64::MIN, bytes)
    }

    /// Copies `length` bytes from the offset of the other view to the offset of this one, loading them all first.
    fn copy_from(
        &mut self,
        memory_writer: &mut Self::MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    )
        requires
            offset + length <= old(self).spec_view_target().length,
            source_offset + length <= source.spec_view_target().length,
            may_write_any(
                old(memory_writer).writer_state(),
                old(self).spec_view_target(),
                offset,
                length as int,
            ),
            may_access(old(memory_writer).writer_state(), source.spec_view_target().attachment),
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            exists|bytes: Seq<u8>, read: Self::MemoryWriter|
                {
                    &&& bytes.len() == length
                    &&& #[trigger] reads_are_logged(
                        read.writer_state(),
                        old(memory_writer).writer_state(),
                        source.spec_view_target(),
                        source_offset,
                        bytes,
                    )
                    &&& writes_are_logged(
                        final(memory_writer).writer_state(),
                        read.writer_state(),
                        old(self).spec_view_target(),
                        offset,
                        bytes,
                    )
                },
        no_unwind
    ;
}

/// Volatile bytes whose memory several views may hold at once.
pub trait SharedVolatileBytesMut: VolatileBytesMut {
    /// Returns another view of `length` of the bytes from `offset`.
    fn slice(&mut self, offset: u64, length: u64) -> (sliced: Self)
        requires
            offset + length <= old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, old(self).spec_view_target().length as int),
            views_bytes_of(sliced, *old(self), offset as int, length as int),
            is_divided_into(
                old(self).spec_view_target().attachment,
                final(self).spec_view_target().attachment,
                sliced.spec_view_target().attachment,
            ),
        no_unwind
    ;

    /// Adds another view of the same attachment to this one.
    fn combine(&mut self, other: Self)
        requires
            other.spec_view_target().attachment.identifier == old(
                self,
            ).spec_view_target().attachment.identifier,
            old(self).spec_view_target().start <= other.spec_view_target().start,
            other.spec_view_target().start + other.spec_view_target().length <= old(
                self,
            ).spec_view_target().start + old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, old(self).spec_view_target().length as int),
            is_sum_of(
                final(self).spec_view_target().attachment,
                old(self).spec_view_target().attachment,
                other.spec_view_target().attachment,
            ),
        no_unwind
    ;

    /// Cuts the view at `offset`, keeping the bytes before it and returning a view of the rest.
    fn split_off(&mut self, offset: u64) -> (rest: Self)
        requires
            offset <= old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, offset as int),
            views_bytes_of(
                rest,
                *old(self),
                offset as int,
                old(self).spec_view_target().length - offset,
            ),
            is_divided_into(
                old(self).spec_view_target().attachment,
                final(self).spec_view_target().attachment,
                rest.spec_view_target().attachment,
            ),
        no_unwind
    ;

    /// Rejoins a view of the bytes that start where this view ends.
    fn rejoin(&mut self, rest: Self)
        requires
            rest.spec_view_target().attachment.identifier == old(
                self,
            ).spec_view_target().attachment.identifier,
            rest.spec_view_target().start == old(self).spec_view_target().start + old(
                self,
            ).spec_view_target().length,
            old(self).spec_view_target().length + rest.spec_view_target().length <= u64::MAX,
        ensures
            views_bytes_of(
                *final(self),
                *old(self),
                0,
                old(self).spec_view_target().length + rest.spec_view_target().length,
            ),
            is_sum_of(
                final(self).spec_view_target().attachment,
                old(self).spec_view_target().attachment,
                rest.spec_view_target().attachment,
            ),
        no_unwind
    ;

    /// Makes the other bytes a new attachment of the same allocation to the given address space.
    proof fn attach_subsequent(
        tracked &mut self,
        tracked copy: &mut Self,
        tracked credit: vstd::invariant::OpenInvariantCredit,
        tracked address_space: &<Self::MemoryWriter as MemoryWriter>::AddressSpaceToken,
        ownership_fraction: real,
    )
        requires
            old(copy).spec_view_target().attachment.identifier == old(
                self,
            ).spec_view_target().attachment.identifier,
            0real < ownership_fraction < old(
                copy,
            ).spec_view_target().attachment.ownership.ownership_fraction,
            old(
                self,
            ).spec_view_target().attachment.ownership.allocation.policy.access_ordering matches AccessOrdering::Serial {
                turn,
            } ==> address_space.relevant_turns().contains(turn@),
        ensures
            final(self).spec_view_target() == (MemoryViewTarget {
                attachment: AllocationAttachmentFraction {
                    attachment_fraction: old(self).spec_view_target().attachment.attachment_fraction
                        + old(copy).spec_view_target().attachment.attachment_fraction,
                    ownership: AllocationOwnershipFraction {
                        ownership_fraction: old(
                            self,
                        ).spec_view_target().attachment.ownership.ownership_fraction + old(
                            copy,
                        ).spec_view_target().attachment.ownership.ownership_fraction
                            - ownership_fraction,
                        attachments: old(
                            self,
                        ).spec_view_target().attachment.ownership.attachments.union(
                            old(copy).spec_view_target().attachment.ownership.attachments,
                        ),
                        destroyed: old(
                            self,
                        ).spec_view_target().attachment.ownership.destroyed.union(
                            old(copy).spec_view_target().attachment.ownership.destroyed,
                        ),
                        ..old(self).spec_view_target().attachment.ownership
                    },
                    ..old(self).spec_view_target().attachment
                },
                ..old(self).spec_view_target()
            }),
            final(copy).spec_view_target().start == old(copy).spec_view_target().start,
            final(copy).spec_view_target().length == old(copy).spec_view_target().length,
            final(copy).spec_view_target().attachment.attachment_fraction == 1real,
            final(copy).spec_view_target().attachment.identifier.allocation == old(
                self,
            ).spec_view_target().attachment.identifier.allocation,
            final(copy).spec_view_target().attachment.identifier.address_space
                == address_space.identity(),
            final(copy).spec_view_target().attachment.identifier.coherence == Self::coherence(),
            final(copy).spec_view_target().attachment.ownership == (AllocationOwnershipFraction {
                ownership_fraction: ownership_fraction,
                attachments: ISet::<AllocationAttachment>::empty().insert(
                    final(copy).spec_view_target().attachment.identifier,
                ),
                destroyed: ISet::<AllocationAttachment>::empty(),
                ..old(self).spec_view_target().attachment.ownership
            }),
        opens_invariants [InvariantNamespace::MemoryWriteLogs as int]
    ;

    /// Destroys the other bytes' attachment and puts the ownership that was inside into these bytes.
    fn destroy_attachment_into(&mut self, other: Self)
        requires
            other.spec_view_target().attachment.attachment_fraction == 1real,
            other.spec_view_target().attachment.ownership.allocation.identifier == old(
                self,
            ).spec_view_target().attachment.ownership.allocation.identifier,
            other.spec_view_target().attachment.identifier != old(
                self,
            ).spec_view_target().attachment.identifier,
        ensures
            final(self).spec_view_target() == (MemoryViewTarget {
                attachment: AllocationAttachmentFraction {
                    ownership: AllocationOwnershipFraction {
                        ownership_fraction: old(
                            self,
                        ).spec_view_target().attachment.ownership.ownership_fraction
                            + other.spec_view_target().attachment.ownership.ownership_fraction,
                        attachments: old(
                            self,
                        ).spec_view_target().attachment.ownership.attachments.union(
                            other.spec_view_target().attachment.ownership.attachments,
                        ),
                        destroyed: old(
                            self,
                        ).spec_view_target().attachment.ownership.destroyed.union(
                            other.spec_view_target().attachment.ownership.destroyed,
                        ).insert(other.spec_view_target().attachment.identifier),
                        ..old(self).spec_view_target().attachment.ownership
                    },
                    ..old(self).spec_view_target().attachment
                },
                ..old(self).spec_view_target()
            }),
        no_unwind
    ;

    /// Replaces the allocation's writer policy, which requires exclusive access to the allocation.
    #[allow(reviewable::proof_only_argument, reason = "a writer policy exists only in proofs")]
    fn replace_policy(
        self,
        memory_writer: &Self::MemoryWriter,
        policy: Ghost<WriterPolicy>,
    ) -> (replaced: Self)
        requires
            self.spec_view_target().attachment.attachment_fraction == 1real,
            may_replace_policy(memory_writer.writer_state(), self.spec_view_target().attachment),
            policy@.access_ordering matches AccessOrdering::Serial { turn }
                ==> memory_writer.writer_state().membership(
                self.spec_view_target().attachment.identifier.address_space,
            ).relevant_turns.contains(turn@),
        ensures
            replaced.spec_view_target().start == self.spec_view_target().start,
            replaced.spec_view_target().length == self.spec_view_target().length,
            exists|logs: WriterEventLogs| #[trigger]
                is_policy_replaced(
                    replaced.spec_view_target().attachment,
                    self.spec_view_target().attachment,
                    memory_writer.writer_state(),
                    policy@,
                    logs,
                ),
        no_unwind
    ;
}

/// Whether bytes are a view of `length` bytes of other bytes, starting `offset` bytes in, through the same attachment.
pub open spec fn views_bytes_of(
    bytes: impl VolatileBytes,
    other: impl VolatileBytes,
    offset: int,
    length: int,
) -> bool {
    &&& bytes.spec_view_target().length == length
    &&& bytes.spec_view_target().attachment.identifier
        == other.spec_view_target().attachment.identifier
    &&& bytes.spec_view_target().attachment.ownership.allocation
        == other.spec_view_target().attachment.ownership.allocation
    &&& bytes.spec_view_target().start == other.spec_view_target().start + offset
}

/// The fraction of the allocation's ownership that goes with the bytes' fraction of their attachment, none when they are of another allocation.
pub open spec fn allocation_share(
    bytes: impl VolatileBytes,
    allocation: MemoryAllocationIdentifier,
) -> real {
    let attachment = bytes.spec_view_target().attachment;
    if attachment.ownership.allocation.identifier == allocation {
        attachment.ownership.ownership_fraction
    } else {
        0real
    }
}

} // verus!
