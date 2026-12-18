#![no_std]

pub mod memory_allocation;
pub mod memory_writer;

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

    /// Who writes to memory through these bytes.
    spec fn writer(&self) -> crate::memory_allocation::MemoryWriterIdentifier;

    /// The writes that the owner of these bytes has made to the allocation that backs this instance, in chronological order.
    spec fn write_log_sequence(&self) -> Seq<crate::memory_allocation::MemoryWrite>;

    /// The log of each writer whose bytes were taken into these, as it closed.
    spec fn closed_writer_logs(&self) -> Map<
        crate::memory_allocation::MemoryWriterIdentifier,
        crate::memory_allocation::WriterLogContents,
    >;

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

    /// Returns the bytes from the offset by value.
    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: [u8; LENGTH])
        requires
            offset + LENGTH <= self.spec_view_target().length,
        ensures
            holds_since_last_write(
                self.spec_view_target(),
                offset,
                bytes@,
                self.write_log_sequence(),
            ),
            holds_possible_values(
                self.spec_view_target(),
                offset,
                bytes@,
                self.writer(),
                self.write_log_sequence(),
                self.closed_writer_logs(),
            ),
        no_unwind
    ;

    /// Copies bytes from the offset into the whole buffer.
    fn read_at(&self, offset: u64, into: &mut [u8])
        requires
            offset + old(into)@.len() <= self.spec_view_target().length,
        ensures
            final(into)@.len() == old(into)@.len(),
            ever_holds(self.spec_view_target(), offset, final(into)@),
        no_unwind
    {
        // VERUS: a `for` loop calls vstd's iterator, which may unwind, so the index is counted in a `while` loop.
        let mut index = usize::MIN;
        while index < into.len()
            invariant
                index <= into@.len(),
                into@.len() == old(into)@.len(),
                offset + into@.len() <= self.spec_view_target().length,
                ever_holds(self.spec_view_target(), offset, into@.take(index as int)),
            decreases into@.len() - index,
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
            index += 1;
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
        no_unwind
    {
        self.read_at(u64::MIN, into)
    }
}

pub trait VolatileBytesMut: VolatileBytes + Sized {
    /// The write log that these bytes will have when they are dropped.
    #[verifier::prophetic]
    spec fn final_write_log_sequence(&self) -> Seq<crate::memory_allocation::MemoryWrite>;

    /// Shows that bytes that were dropped have their final write log.
    proof fn lemma_dropped_write_log_sequence(self)
        ensures
            #[trigger] has_resolved(self) ==> self.final_write_log_sequence()
                == self.write_log_sequence(),
    ;

    proof fn borrow_writer_log(tracked &self) -> (tracked log: &crate::memory_allocation::WriterLog)
        ensures
            log.is_log_of(self.spec_view_target().ownership@),
            log.writer() == self.writer(),
            log.writes() == self.write_log_sequence(),
    ;

    /// Stores the bytes by value at the offset.
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH])
        requires
            offset + LENGTH <= old(self).spec_view_target().length,
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            final(self).final_write_log_sequence() == old(self).final_write_log_sequence(),
            final(self).writer() == old(self).writer(),
            final(self).closed_writer_logs() == old(self).closed_writer_logs(),
            ever_holds(old(self).spec_view_target(), offset, bytes@),
            holds_since_last_write(
                old(self).spec_view_target(),
                offset,
                bytes@,
                final(self).write_log_sequence(),
            ),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
        no_unwind
    ;

    /// Copies the whole buffer to the offset.
    fn write_at(&mut self, offset: u64, bytes: &[u8])
        requires
            offset + bytes@.len() <= old(self).spec_view_target().length,
        ensures
            final(self).spec_view_target() == old(self).spec_view_target(),
            final(self).final_write_log_sequence() == old(self).final_write_log_sequence(),
            final(self).writer() == old(self).writer(),
            final(self).closed_writer_logs() == old(self).closed_writer_logs(),
            ever_holds(old(self).spec_view_target(), offset, bytes@),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
            ),
        no_unwind
    {
        // VERUS: a `for` loop calls vstd's iterator, which may unwind, so the index is counted in a `while` loop.
        let mut index = usize::MIN;
        while index < bytes.len()
            invariant
                index <= bytes@.len(),
                self.spec_view_target() == old(self).spec_view_target(),
                self.final_write_log_sequence() == old(self).final_write_log_sequence(),
                self.writer() == old(self).writer(),
                self.closed_writer_logs() == old(self).closed_writer_logs(),
                offset + bytes@.len() <= self.spec_view_target().length,
                ever_holds(old(self).spec_view_target(), offset, bytes@.take(index as int)),
                self.write_log_sequence() == old(self).write_log_sequence() + writes_to(
                    old(self).spec_view_target(),
                    offset,
                    bytes@.take(index as int),
                ),
            decreases bytes@.len() - index,
        {
            self.write_array_at(offset + index as u64, [bytes[index]]);
            index += 1;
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
            final(self).final_write_log_sequence() == old(self).final_write_log_sequence(),
            final(self).writer() == old(self).writer(),
            final(self).closed_writer_logs() == old(self).closed_writer_logs(),
            ever_holds(old(self).spec_view_target(), 0, bytes@),
            final(self).write_log_sequence() == old(self).write_log_sequence() + writes_to(
                old(self).spec_view_target(),
                0,
                bytes@,
            ),
        no_unwind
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
            final(self).final_write_log_sequence() == old(self).final_write_log_sequence(),
            final(self).writer() == old(self).writer(),
            final(self).closed_writer_logs() == old(self).closed_writer_logs(),
            exists|bytes: Seq<u8>|
                {
                    &&& bytes.len() == length
                    &&& #[trigger] ever_holds(source.spec_view_target(), source_offset, bytes)
                    &&& ever_holds(old(self).spec_view_target(), offset, bytes)
                    &&& final(self).write_log_sequence() == old(self).write_log_sequence()
                        + writes_to(old(self).spec_view_target(), offset, bytes)
                },
        no_unwind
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
    fn slice(&mut self, offset: u64, length: u64) -> (sliced: Self)
        requires
            offset + length <= old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, old(self).spec_view_target().length as int),
            views_bytes_of(sliced, *old(self), offset as int, length as int),
            final(self).writer() == old(self).writer(),
            final(self).write_log_sequence() == old(self).write_log_sequence(),
            final(self).closed_writer_logs() == old(self).closed_writer_logs(),
            sliced.writer() != final(self).writer(),
            !final(self).closed_writer_logs().contains_key(sliced.writer()),
            sliced.write_log_sequence() == Seq::<crate::memory_allocation::MemoryWrite>::empty(),
            sliced.closed_writer_logs() == Map::<
                crate::memory_allocation::MemoryWriterIdentifier,
                crate::memory_allocation::WriterLogContents,
            >::empty(),
            final(self).spec_view_target().ownership.frac()
                + sliced.spec_view_target().ownership.frac() == old(
                self,
            ).spec_view_target().ownership.frac(),
        no_unwind
    ;

    /// Takes in another view of the same allocation, with its share.
    fn combine(&mut self, other: Self)
        requires
            other.spec_view_target().ownership@ == old(self).spec_view_target().ownership@,
            old(self).spec_view_target().start <= other.spec_view_target().start,
            other.spec_view_target().start + other.spec_view_target().length <= old(
                self,
            ).spec_view_target().start + old(self).spec_view_target().length,
        ensures
            views_bytes_of(*final(self), *old(self), 0, old(self).spec_view_target().length as int),
            final(self).spec_view_target().ownership.frac() == old(
                self,
            ).spec_view_target().ownership.frac() + other.spec_view_target().ownership.frac(),
            closes_writer_of(*final(self), *old(self), other),
        no_unwind
    ;

    /// Cuts the view at `offset`, keeping the bytes before it and returning a view of the rest with part of this view's share.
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
            final(self).writer() == old(self).writer(),
            final(self).write_log_sequence() == old(self).write_log_sequence(),
            final(self).closed_writer_logs() == old(self).closed_writer_logs(),
            rest.writer() != final(self).writer(),
            !final(self).closed_writer_logs().contains_key(rest.writer()),
            rest.write_log_sequence() == Seq::<crate::memory_allocation::MemoryWrite>::empty(),
            rest.closed_writer_logs() == Map::<
                crate::memory_allocation::MemoryWriterIdentifier,
                crate::memory_allocation::WriterLogContents,
            >::empty(),
            final(self).spec_view_target().ownership.frac()
                + rest.spec_view_target().ownership.frac() == old(
                self,
            ).spec_view_target().ownership.frac(),
        no_unwind
    ;

    /// Rejoins a view of the bytes that start where this view ends: this view grows over those bytes and gains that view's share.
    fn rejoin(&mut self, rest: Self)
        requires
            rest.spec_view_target().ownership@ == old(self).spec_view_target().ownership@,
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
            final(self).spec_view_target().ownership.frac() == old(
                self,
            ).spec_view_target().ownership.frac() + rest.spec_view_target().ownership.frac(),
            closes_writer_of(*final(self), *old(self), rest),
        no_unwind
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

/// Whether each value from the offset on was possible for its byte at one moment, as the memory write logs of the allocation were then.
pub open spec fn holds_possible_values(
    target: MemoryViewTarget,
    offset: u64,
    bytes: Seq<u8>,
    writer: crate::memory_allocation::MemoryWriterIdentifier,
    write_log: Seq<crate::memory_allocation::MemoryWrite>,
    closed_writer_logs: Map<
        crate::memory_allocation::MemoryWriterIdentifier,
        crate::memory_allocation::WriterLogContents,
    >,
) -> bool {
    forall|index: int|
        0 <= index < bytes.len() ==> crate::memory_allocation::allocation_holds_possible_value(
            target.ownership@,
            target.start as int + offset + index,
            #[trigger] bytes[index],
            writer,
            write_log,
            closed_writer_logs,
        )
}

/// Whether each value was read in its own byte of the target from the offset on when the reader's writes to that byte were exactly the log's.
pub open spec fn holds_since_last_write(
    target: MemoryViewTarget,
    offset: u64,
    bytes: Seq<u8>,
    write_log: Seq<crate::memory_allocation::MemoryWrite>,
) -> bool {
    forall|index: int|
        0 <= index < bytes.len() ==> crate::memory_allocation::allocation_holds_since_last_write(
            target.ownership@,
            target.start as int + offset + index,
            #[trigger] bytes[index],
            write_log,
        )
}

/// Whether bytes that took in other bytes write on as before, and have the other's closed writer logs and the log its writer closed with at that instant.
pub open spec fn closes_writer_of(
    bytes: impl VolatileBytes,
    before: impl VolatileBytes,
    other: impl VolatileBytes,
) -> bool {
    let closed = bytes.closed_writer_logs().index(other.writer());

    &&& bytes.writer() == before.writer()
    &&& bytes.write_log_sequence() == before.write_log_sequence()
    &&& other.writer() != before.writer()
    &&& bytes.closed_writer_logs().contains_key(other.writer())
    &&& bytes.closed_writer_logs().remove(other.writer())
        == before.closed_writer_logs().union_prefer_right(other.closed_writer_logs())
    &&& closed.writes == other.write_log_sequence()
    &&& closed.counts_at_close.contains_key(other.writer())
    &&& closed.counts_at_close.index(other.writer()) == other.write_log_sequence().len()
    &&& closed.counts_at_close.contains_key(before.writer())
    &&& closed.counts_at_close.index(before.writer()) == before.write_log_sequence().len()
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

/// Whether bytes are a view of `length` bytes of other bytes, starting `offset` bytes in.
pub open spec fn views_bytes_of(
    bytes: impl VolatileBytes,
    other: impl VolatileBytes,
    offset: int,
    length: int,
) -> bool {
    &&& bytes.spec_view_target().length == length
    &&& bytes.spec_view_target().ownership@ == other.spec_view_target().ownership@
    &&& bytes.spec_view_target().start == other.spec_view_target().start + offset
}

/// The share of the allocation that the bytes have, none when they are of another allocation.
pub open spec fn allocation_share(
    bytes: impl VolatileBytes,
    allocation: crate::memory_allocation::MemoryAllocationIdentifier,
) -> real {
    let ownership = bytes.spec_view_target().ownership;
    if ownership@ == allocation {
        ownership.frac()
    } else {
        0real
    }
}

} // verus!
