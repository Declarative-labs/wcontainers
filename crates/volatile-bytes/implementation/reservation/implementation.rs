//! Extendable bytes at the start of a reservation, zero-filling every byte an extension reveals.
#![no_std]

use vstd::prelude::*;
use vstd::slice::slice_subrange;
use wcontainers_volatile_bytes::{
    ExtendableVolatileBytesMut, SharedVolatileBytesMut, StandaloneVolatileBytes, VolatileBytes,
    VolatileBytesMut,
};

verus! {

/// How many zero bytes one write of an extension stores at most: one page of the smallest size a host maps.
// https://docs.kernel.org/mm/page_tables.html
const ZEROS_PER_WRITE: usize = 4096;

/// The first `length` bytes of a reservation, or all of it when that is shorter.
pub struct ReservedBytes<Reservation> {
    /// All the bytes the view may ever grow over, from its start.
    reservation: Reservation,
    length: u64,
}

/// A length past the end of the reservation.
pub struct PastReservation;

impl<Reservation: SharedVolatileBytesMut> VolatileBytes for ReservedBytes<Reservation> {
    closed spec fn spec_view_target(&self) -> wcontainers_volatile_bytes::MemoryViewTarget {
        let reserved = self.reservation.spec_view_target();
        wcontainers_volatile_bytes::MemoryViewTarget {
            length: if self.length <= reserved.length {
                self.length
            } else {
                reserved.length
            },
            ..reserved
        }
    }

    fn len(&self) -> u64 {
        let reserved = self.reservation.len();
        if self.length <= reserved {
            self.length
        } else {
            reserved
        }
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let length = self.len();
        if offset <= length && LENGTH as u64 <= length - offset {
            self.reservation.read_array_at(offset)
        } else {
            None
        }
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let length = self.len();
        let count = if offset >= length {
            usize::MIN
        } else if into.len() as u64 <= length - offset {
            into.len()
        } else {
            (length - offset) as usize
        };
        let (part, _) = into.split_at_mut(count);
        self.reservation.read_at(offset, part)
    }
}

impl<Reservation: SharedVolatileBytesMut> VolatileBytesMut for ReservedBytes<Reservation> {
    closed spec fn write_log_sequence(&self) -> Seq<
        wcontainers_volatile_bytes::memory_allocation::MemoryWrite,
    > {
        self.reservation.write_log_sequence()
    }

    proof fn borrow_write_log(tracked &self) -> (tracked log:
        &wcontainers_volatile_bytes::memory_allocation::MemoryWriteLog) {
        self.reservation.borrow_write_log()
    }

    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let length = self.len();
        if offset <= length && LENGTH as u64 <= length - offset {
            let written = self.reservation.write_array_at(offset, bytes);
            proof {
                assert(wcontainers_volatile_bytes::writes_to(
                    old(self).spec_view_target(),
                    offset,
                    bytes@,
                    LENGTH as nat,
                ) =~= wcontainers_volatile_bytes::writes_to(
                    old(self).reservation.spec_view_target(),
                    offset,
                    bytes@,
                    LENGTH as nat,
                ));
            }
            written
        } else {
            false
        }
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let length = self.len();
        let count = if offset >= length {
            usize::MIN
        } else if bytes.len() as u64 <= length - offset {
            bytes.len()
        } else {
            (length - offset) as usize
        };
        let part = slice_subrange(bytes, usize::MIN, count);
        let written = self.reservation.write_at(offset, part);
        proof {
            assert forall|index: int| 0 <= index < written implies part@[index]
                == bytes@[index] by {}
            assert(wcontainers_volatile_bytes::writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
                written as nat,
            ) =~= wcontainers_volatile_bytes::writes_to(
                old(self).reservation.spec_view_target(),
                offset,
                part@,
                written as nat,
            ));
        }
        written
    }

    /// Cuts the length to what both views hold, so that the reservations, which may be longer, copy no more.
    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let room = copied_count(self.len(), offset, length);
        let count = copied_count(source.len(), source_offset, room);
        let moved = self.reservation.copy_from(offset, &source.reservation, source_offset, count);
        proof {
            let bytes = choose|bytes: Seq<u8>| #[trigger]
                wcontainers_volatile_bytes::ever_holds(
                    source.reservation.spec_view_target(),
                    source_offset,
                    bytes,
                    moved,
                ) && wcontainers_volatile_bytes::ever_holds(
                    old(self).reservation.spec_view_target(),
                    offset,
                    bytes,
                    moved,
                ) && self.reservation.write_log_sequence() == old(
                    self,
                ).reservation.write_log_sequence() + wcontainers_volatile_bytes::writes_to(
                    old(self).reservation.spec_view_target(),
                    offset,
                    bytes,
                    moved as nat,
                );
            assert(wcontainers_volatile_bytes::ever_holds(
                source.spec_view_target(),
                source_offset,
                bytes,
                moved,
            ));
            assert(wcontainers_volatile_bytes::writes_to(
                old(self).spec_view_target(),
                offset,
                bytes,
                moved as nat,
            ) =~= wcontainers_volatile_bytes::writes_to(
                old(self).reservation.spec_view_target(),
                offset,
                bytes,
                moved as nat,
            ));
        }
        moved
    }
}

/// Returns how many bytes a copy of `length` at the offset moves in bytes of the length held: none past the end.
fn copied_count(held: u64, offset: u64, length: usize) -> (count: usize)
    ensures
        count == wcontainers_volatile_bytes::copied(held, offset, length as nat),
{
    if offset >= held {
        usize::MIN
    } else if length as u64 <= held - offset {
        length
    } else {
        (held - offset) as usize
    }
}

/// A narrowed view reserves only its own bytes, so it can truncate and grow back but never past them.
impl<Reservation: SharedVolatileBytesMut> SharedVolatileBytesMut for ReservedBytes<Reservation> {
    proof fn borrow_ownership(tracked &self) -> (tracked ownership:
        &vstd::resource::frac::FracGhost<
        wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
    >) {
        self.reservation.borrow_ownership()
    }

    proof fn lemma_shares_are_bounded(tracked &mut self, tracked other: &Self) {
        self.reservation.lemma_shares_are_bounded(&other.reservation);
    }

    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        ReservedBytes { reservation: self.reservation.narrow(offset, length), length }
    }

    fn combine(&mut self, other: Self) {
        self.reservation.combine(other.reservation);
    }
}

impl<Reservation: SharedVolatileBytesMut> ExtendableVolatileBytesMut for ReservedBytes<
    Reservation,
> {
    type Error = PastReservation;

    open spec fn revealed_byte_expectation() -> Option<u8> {
        Some(0)
    }

    fn set_length(&mut self, length: u64) -> Result<(), PastReservation> {
        if length > self.reservation.len() {
            return Err(PastReservation);
        }
        let zeros = [u8::MIN;ZEROS_PER_WRITE];
        let mut position = self.len();
        while position < length
            invariant
                self.reservation.spec_view_target() == old(self).reservation.spec_view_target(),
                self.length == old(self).length,
                length <= self.reservation.spec_view_target().length,
                old(self).spec_view_target().length <= position,
                zeros@ == Seq::new(ZEROS_PER_WRITE as nat, |index: int| 0u8),
                wcontainers_volatile_bytes::writes_only_between(
                    old(self).reservation.write_log_sequence(),
                    self.reservation.write_log_sequence(),
                    old(self).reservation.spec_view_target(),
                    old(self).spec_view_target().length,
                    position,
                ),
                position > length ==> self.reservation.write_log_sequence() == old(
                    self,
                ).reservation.write_log_sequence(),
                forall|offset: u64|
                    old(self).spec_view_target().length <= offset < position
                        ==> #[trigger] wcontainers_volatile_bytes::ever_holds(
                        self.reservation.spec_view_target(),
                        offset,
                        Seq::empty().push(0u8),
                        1,
                    ),
            decreases length - position,
        {
            let count = if length - position < ZEROS_PER_WRITE as u64 {
                (length - position) as usize
            } else {
                ZEROS_PER_WRITE
            };
            let part = slice_subrange(zeros.as_slice(), usize::MIN, count);
            let written = self.reservation.write_at(position, part);
            proof {
                let reserved = self.reservation.spec_view_target();
                assert forall|offset: u64|
                    old(self).spec_view_target().length <= offset < position
                        + count as u64 implies #[trigger] wcontainers_volatile_bytes::ever_holds(
                    reserved,
                    offset,
                    Seq::empty().push(0u8),
                    1,
                ) by {
                    if offset >= position {
                        assert(part@[offset - position] == 0u8);
                    }
                }
            }
            position = position + written as u64;
        }
        self.length = length;
        proof {
            let reserved = self.reservation.spec_view_target();
            assert forall|offset: u64|
                old(self).spec_view_target().length <= offset
                    < length implies #[trigger] wcontainers_volatile_bytes::ever_holds(
                self.spec_view_target(),
                offset,
                Seq::empty().push(0u8),
                1,
            ) by {
                assert(wcontainers_volatile_bytes::ever_holds(
                    reserved,
                    offset,
                    Seq::empty().push(0u8),
                    1,
                ));
            }
        }
        Ok(())
    }
}

} // verus!
/// Starts with no bytes at the start of the reservation.
impl<Reservation: SharedVolatileBytesMut> StandaloneVolatileBytes for ReservedBytes<Reservation> {
    type Config = Reservation;

    fn new(reservation: Reservation) -> Self {
        ReservedBytes {
            reservation,
            length: u64::MIN,
        }
    }
}
