#![no_std]

pub mod memory_allocation;

mod foreign_implementation {
    #[path = "ref_cell/implementation.rs"]
    mod ref_cell;
}

use vstd::prelude::*;
use vstd::resource::frac::FracGhost;

verus! {

/// Bytes that something else may be changing while they are held.
pub trait VolatileBytes {
    /// Which memory the bytes are a view of.
    spec fn spec_view_target(&self) -> MemoryViewTarget;

    fn len(&self) -> (length: u64)
        ensures
            length == self.spec_view_target().length,
    ;

    fn is_empty(&self) -> (empty: bool)
        ensures
            empty == (self.spec_view_target().length == 0),
    {
        self.len() == u64::MIN
    }

    /// Returns the bytes from the offset by value.
    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: [u8; LENGTH])
        requires
            offset + LENGTH <= self.spec_view_target().length,
        ensures
            ever_holds(self.spec_view_target(), offset, bytes@),
    ;

    /// Copies bytes from the offset into the whole buffer.
    #[allow(clippy::needless_range_loop, reason = "the loop invariants are stated over the index")]
    fn read_at(&self, offset: u64, into: &mut [u8])
        requires
            offset + old(into)@.len() <= self.spec_view_target().length,
        ensures
            final(into)@.len() == old(into)@.len(),
            ever_holds(self.spec_view_target(), offset, final(into)@),
    {
        for index in usize::MIN..into.len()
            invariant
                into@.len() == old(into)@.len(),
                offset + into@.len() <= self.spec_view_target().length,
                ever_holds(self.spec_view_target(), offset, into@.take(index as int)),
        {
            let [byte] = self.read_array_at(offset + index as u64);
            proof {
                let target = self.spec_view_target();
                assert(crate::memory_allocation::allocation_ever_holds(
                    target.ownership@,
                    target.start as int + offset as int + index as int,
                    byte,
                ));
                assert forall|position: int|
                    0 <= position < index implies crate::memory_allocation::allocation_ever_holds(
                    target.ownership@,
                    target.start as int + offset as int + position,
                    #[trigger] into@[position],
                ) by {
                    assert(into@.take(index as int)[position] == into@[position]);
                }
            }
            into[index] = byte;
        }
        proof {
            assert(into@.take(into@.len() as int) =~= into@);
        }
    }

    /// Copies bytes from the start into the whole buffer.
    fn read(&self, into: &mut [u8])
        requires
            old(into)@.len() <= self.spec_view_target().length,
        ensures
            final(into)@.len() == old(into)@.len(),
            ever_holds(self.spec_view_target(), 0, final(into)@),
    {
        self.read_at(u64::MIN, into)
    }
}

pub trait VolatileBytesMut: VolatileBytes + Sized {
    /// The writes made through these bytes, in chronological order.
    spec fn write_log_sequence(&self) -> Seq<crate::memory_allocation::MemoryWrite>;

    proof fn borrow_write_log(tracked &self) -> (tracked log:
        &crate::memory_allocation::MemoryWriteLog)
        ensures
            crate::memory_allocation::write_log_as_sequence(*log) == self.write_log_sequence(),
    ;

    /// Stores the bytes by value at the offset.
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH])
        requires
            offset + LENGTH <= old(self).spec_view_target().length,
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            ever_holds(old(self).spec_view_target(), offset, bytes@),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
    ;

    /// Copies the whole buffer to the offset.
    #[allow(clippy::needless_range_loop, reason = "the loop invariants are stated over the index")]
    fn write_at(&mut self, offset: u64, bytes: &[u8])
        requires
            offset + bytes@.len() <= old(self).spec_view_target().length,
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            ever_holds(old(self).spec_view_target(), offset, bytes@),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
    {
        for index in usize::MIN..bytes.len()
            invariant
                self.spec_view_target() == old(self).spec_view_target(),
                offset + bytes@.len() <= self.spec_view_target().length,
                ever_holds(old(self).spec_view_target(), offset, bytes@.take(index as int)),
                self.write_log_sequence() == old(self).write_log_sequence() + writes_to(
                    old(self).spec_view_target(),
                    offset,
                    bytes@.take(index as int),
                ),
        {
            self.write_array_at(offset + index as u64, [bytes[index]]);
        }
        proof {
            assert(bytes@.take(bytes@.len() as int) =~= bytes@);
        }
    }

    /// Copies the whole buffer to the start.
    fn write(&mut self, bytes: &[u8])
        requires
            bytes@.len() <= old(self).spec_view_target().length,
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            ever_holds(old(self).spec_view_target(), 0, bytes@),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                0,
                bytes@,
            ),
    {
        self.write_at(u64::MIN, bytes)
    }

    /// Copies `length` bytes from the offset of the other view to the offset of this one.
    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize)
        requires
            offset + length <= old(self).spec_view_target().length,
            source_offset + length <= source.spec_view_target().length,
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            exists|bytes: Seq<u8>|
                {
                    &&& bytes.len() == length
                    &&& #[trigger] ever_holds(source.spec_view_target(), source_offset, bytes)
                    &&& ever_holds(old(self).spec_view_target(), offset, bytes)
                    &&& final(self).write_log_sequence() == old(self).write_log_sequence()
                        + writes_to(old(self).spec_view_target(), offset, bytes)
                },
    ;
}

/// Volatile bytes whose memory several views may hold at once.
pub trait SharedVolatileBytesMut: VolatileBytesMut {
    /// Lends the view's ownership token itself, so the library's own lemmas apply to it.
    proof fn borrow_ownership(tracked &self) -> (tracked ownership: &FracGhost<
        crate::memory_allocation::MemoryAllocationIdentifier,
    >)
        ensures
            *ownership == self.spec_view_target().ownership,
            ownership@.location == ownership.id(),
    ;

    /// Shows that two views of one allocation hold at most all of it between them.
    proof fn lemma_shares_are_bounded(tracked &mut self, tracked other: &Self)
        requires
            old(self).spec_view_target().ownership@ == other.spec_view_target().ownership@,
        ensures
            *final(self) == *old(self),
            old(self).spec_view_target().ownership.frac()
                + other.spec_view_target().ownership.frac() <= 1real,
    ;

    /// Returns another view of `length` of the bytes from `offset`, which takes part of this view's share.
    fn narrow(&mut self, offset: u64, length: u64) -> (narrowed: Self)
        requires
            offset + length <= old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, old(self).spec_view_target().length as int),
            views_bytes_of(narrowed, *old(self), offset as int, length as int),
            final(self).write_log_sequence() == old(self).write_log_sequence(),
            narrowed.write_log_sequence() == Seq::<crate::memory_allocation::MemoryWrite>::empty(),
            final(self).spec_view_target().ownership.frac()
                + narrowed.spec_view_target().ownership.frac() == old(
                self,
            ).spec_view_target().ownership.frac(),
    ;

    /// Takes in another view of the same allocation, with its share.
    fn combine(&mut self, other: Self)
        requires
            other.spec_view_target().ownership@ == old(self).spec_view_target().ownership@,
        ensures
            views_bytes_of(*final(self), *old(self), 0, old(self).spec_view_target().length as int),
            final(self).spec_view_target().ownership.frac() == old(
                self,
            ).spec_view_target().ownership.frac() + other.spec_view_target().ownership.frac(),
            final(self).write_log_sequence() == old(self).write_log_sequence()
                + other.write_log_sequence(),
    ;
}

pub trait ExtendableVolatileBytesMut: VolatileBytesMut {
    type Error;

    /// Whether the bytes are in the state that this error reports, for moving their end to the length.
    spec fn set_length_error_is_applicable(&self, length: u64, error: Self::Error) -> bool;

    /// The value each byte an extension reveals held at some moment, if the store promises one.
    spec fn revealed_byte_expectation() -> Option<u8>;

    /// Moves the end of the bytes to the length, keeping their start, and moves nothing when it fails.
    fn set_length(&mut self, length: u64) -> (set: Result<(), Self::Error>)
        ensures
            set is Ok ==> views_bytes_of(*final(self), *old(self), 0, length as int),
            set is Err ==> *final(self) == *old(self),
            set matches Err(error) ==> old(self).set_length_error_is_applicable(length, error),
            final(self).spec_view_target().ownership == old(self).spec_view_target().ownership,
            writes_only_between(
                old(self).write_log_sequence(),
                final(self).write_log_sequence(),
                old(self).spec_view_target(),
                old(self).spec_view_target().length,
                final(self).spec_view_target().length,
            ),
            forall|offset: u64, byte: u8|
                old(self).spec_view_target().length <= offset
                    < final(self).spec_view_target().length && Self::revealed_byte_expectation()
                    == Some(byte) ==> #[trigger] ever_holds(
                    final(self).spec_view_target(),
                    offset,
                    Seq::empty().push(byte),
                ),
    ;
}

/// The memory target that a memory view points to.
pub ghost struct MemoryViewTarget {
    /// The view's fraction of the ownership of its allocation.
    pub ownership: FracGhost<crate::memory_allocation::MemoryAllocationIdentifier>,
    /// How many bytes into that allocation the view starts.
    pub start: nat,
    /// How many bytes there are, which never changes.
    pub length: u64,
}

/// Whether each value was, at some moment, in its own byte of the target from the offset on.
pub open spec fn ever_holds(target: MemoryViewTarget, offset: u64, bytes: Seq<u8>) -> bool {
    forall|index: int|
        0 <= index < bytes.len() ==> crate::memory_allocation::allocation_ever_holds(
            target.ownership@,
            target.start as int + offset + index,
            #[trigger] bytes[index],
        )
}

/// The log entries of the values, each written to its own byte of the target from the offset on.
pub open spec fn writes_to(target: MemoryViewTarget, offset: u64, bytes: Seq<u8>) -> Seq<
    crate::memory_allocation::MemoryWrite,
> {
    Seq::new(
        bytes.len(),
        |index: int|
            crate::memory_allocation::MemoryWrite {
                allocation: target.ownership@,
                position: (target.start + offset + index) as nat,
                value: bytes[index],
            },
    )
}

/// Whether the later log is the earlier one and then only writes to the target's bytes from `from` up to `to`.
pub open spec fn writes_only_between(
    earlier: Seq<crate::memory_allocation::MemoryWrite>,
    later: Seq<crate::memory_allocation::MemoryWrite>,
    target: MemoryViewTarget,
    from: u64,
    to: u64,
) -> bool {
    &&& earlier.is_prefix_of(later)
    &&& forall|index: int|
        earlier.len() <= index < later.len() ==> {
            &&& (#[trigger] later[index]).allocation == target.ownership@
            &&& target.start + from <= later[index].position < target.start + to
        }
}

/// Whether bytes are a view of `length` bytes of other bytes, starting `offset` bytes in.
pub open spec fn views_bytes_of<Bytes: VolatileBytes, Other: VolatileBytes>(
    bytes: Bytes,
    other: Other,
    offset: int,
    length: int,
) -> bool {
    &&& bytes.spec_view_target().length == length
    &&& bytes.spec_view_target().ownership@ == other.spec_view_target().ownership@
    &&& bytes.spec_view_target().start == other.spec_view_target().start + offset
}

} // verus!
