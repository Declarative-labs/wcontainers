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

    /// Returns the bytes from the offset by value; none if any lies past the end.
    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: Option<[u8; LENGTH]>)
        ensures
            bytes is Some <==> offset + LENGTH <= self.spec_view_target().length,
            bytes matches Some(read) ==> ever_holds(self.spec_view_target(), offset, read@, LENGTH),
    ;

    /// Copies bytes from the offset into the buffer, as many as the shorter of the two holds, and returns how many; none from past the end.
    #[allow(clippy::needless_range_loop, reason = "the loop invariants are stated over the index")]
    fn read_at(&self, offset: u64, into: &mut [u8]) -> (count: usize)
        ensures
            reads(self.spec_view_target().length, offset, old(into)@, final(into)@, count),
            ever_holds(self.spec_view_target(), offset, final(into)@, count),
    {
        for index in usize::MIN..into.len()
            invariant
                into@.len() == old(into)@.len(),
                index as nat <= copied(self.spec_view_target().length, offset, into@.len()),
                forall|later: int|
                    index as int <= later < into@.len() ==> into@[later] == old(into)@[later],
                ever_holds(self.spec_view_target(), offset, into@, index),
        {
            match self.read_array_at(offset + index as u64) {
                Some([byte]) => into[index] = byte,
                None => return index,
            }
        }
        into.len()
    }

    /// Copies bytes from the start into the buffer, as many as the shorter of the two holds, and returns the number of bytes read.
    fn read(&self, into: &mut [u8]) -> (count: usize)
        ensures
            reads(self.spec_view_target().length, 0, old(into)@, final(into)@, count),
            ever_holds(self.spec_view_target(), 0, final(into)@, count),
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

    /// Stores the bytes by value at the offset, all of them or, if any would lie past the end, none.
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> (written:
        bool)
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            written <==> offset + LENGTH <= old(self).spec_view_target().length,
            written ==> ever_holds(old(self).spec_view_target(), offset, bytes@, LENGTH),
            written ==> final(self).write_log_sequence() == old(self).write_log_sequence()
                + writes_to(old(self).spec_view_target(), offset, bytes@, LENGTH as nat),
            !written ==> final(self).write_log_sequence() == old(self).write_log_sequence(),
    ;

    /// Copies bytes from the buffer to the offset, as many as the shorter of the two holds, and returns how many; none to past the end.
    #[allow(clippy::needless_range_loop, reason = "the loop invariants are stated over the index")]
    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> (count: usize)
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            count == copied(old(self).spec_view_target().length, offset, bytes@.len()),
            ever_holds(old(self).spec_view_target(), offset, bytes@, count),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
                count as nat,
            ),
    {
        for index in usize::MIN..bytes.len()
            invariant
                self.spec_view_target() == old(self).spec_view_target(),
                index as nat <= copied(old(self).spec_view_target().length, offset, bytes@.len()),
                ever_holds(old(self).spec_view_target(), offset, bytes@, index),
                self.write_log_sequence() == old(self).write_log_sequence() + writes_to(
                    old(self).spec_view_target(),
                    offset,
                    bytes@,
                    index as nat,
                ),
        {
            if !self.write_array_at(offset + index as u64, [bytes[index]]) {
                return index;
            }
            assert(self.write_log_sequence() =~= old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
                (index + 1) as nat,
            ));
        }
        bytes.len()
    }

    /// Copies bytes from the buffer to the start, as many as the shorter of the two holds, and returns the number of bytes written.
    fn write(&mut self, bytes: &[u8]) -> (count: usize)
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            count == copied(old(self).spec_view_target().length, 0, bytes@.len()),
            ever_holds(old(self).spec_view_target(), 0, bytes@, count),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                0,
                bytes@,
                count as nat,
            ),
    {
        self.write_at(u64::MIN, bytes)
    }

    /// Copies `length` bytes from the offset of the other view to the offset of this one, or as many as both hold, and returns how many.
    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> (count: usize)
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            count == copied(
                source.spec_view_target().length,
                source_offset,
                copied(old(self).spec_view_target().length, offset, length as nat),
            ),
            exists|bytes: Seq<u8>|
                {
                    &&& #[trigger] ever_holds(
                        source.spec_view_target(),
                        source_offset,
                        bytes,
                        count,
                    )
                    &&& ever_holds(old(self).spec_view_target(), offset, bytes, count)
                    &&& final(self).write_log_sequence() == old(self).write_log_sequence()
                        + writes_to(old(self).spec_view_target(), offset, bytes, count as nat)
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

    /// The value each byte an extension reveals held at some moment, if the store promises one.
    spec fn revealed_byte_expectation() -> Option<u8>;

    /// Moves the end of the bytes to the length, keeping their start, and moves nothing when it fails.
    fn set_length(&mut self, length: u64) -> (set: Result<(), Self::Error>)
        ensures
            set is Ok ==> views_bytes_of(*final(self), *old(self), 0, length as int),
            set is Err ==> *final(self) == *old(self),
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
                    1,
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

/// Whether each of the first `count` values was, at some moment, in its own byte of the target from the offset on.
pub open spec fn ever_holds(
    target: MemoryViewTarget,
    offset: u64,
    bytes: Seq<u8>,
    count: usize,
) -> bool {
    forall|index: int|
        0 <= index < count ==> crate::memory_allocation::allocation_ever_holds(
            target.ownership@,
            target.start as int + offset + index,
            bytes[index],
        )
}

/// The log entries of the first `count` values, each written to its own byte of the target from the offset on.
pub open spec fn writes_to(
    target: MemoryViewTarget,
    offset: u64,
    bytes: Seq<u8>,
    count: nat,
) -> Seq<crate::memory_allocation::MemoryWrite> {
    Seq::new(
        count,
        |index: int|
            crate::memory_allocation::MemoryWrite {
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
        earlier.len() <= index < later.len() ==> target.start + from <= (
        #[trigger] later[index]).position < target.start + to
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

/// What a read at the offset does: it moves exactly `copied` bytes and leaves the rest of the buffer as it was.
pub open spec fn reads(
    length: u64,
    offset: u64,
    before: Seq<u8>,
    after: Seq<u8>,
    count: usize,
) -> bool {
    &&& count == copied(length, offset, before.len())
    &&& after.len() == before.len()
    &&& forall|index: int| count <= index < before.len() ==> after[index] == before[index]
}

/// How many bytes a copy at the offset moves: the shorter of the buffer and what lies from the offset to the end.
pub open spec fn copied(length: u64, offset: u64, buffer: nat) -> nat {
    if offset >= length {
        0
    } else if buffer <= length - offset {
        buffer
    } else {
        (length - offset) as nat
    }
}

} // verus!
#[allow(
    reviewable::trait_not_verified,
    reason = "the contract is not written yet"
)]
pub trait StandaloneVolatileBytes: VolatileBytesMut {
    type Config;

    fn new(config: Self::Config) -> Self;
}
