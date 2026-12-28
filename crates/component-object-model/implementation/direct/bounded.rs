//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The C side's bytes as the serving glue hands them to an implementation, and the calling glue's lent memory under its
//! lock: a view that cuts every request to the bytes that lie inside before the view under it is asked.
//!
//! The owner's `VolatileBytes` states its bounds as a requirement of the caller, which a verified caller keeps; the
//! code that holds these views (an implementation behind the serving glue, a program in front of the calling glue) is
//! plain safe code that nothing checks, and the pointer view under them checks nothing in a release build. So the glue
//! never hands that code a pointer view: it hands this one, whose own requests always keep the pointer view's
//! requirement, whatever offset and length it is asked for.

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// Bytes seen through another view so that no request reaches past their end. A request inside moves exactly the bytes
/// asked; one that reaches past the end, which the owner's requirement rules out, moves only the bytes that lie inside:
/// a buffer read leaves the rest of the buffer as it was, an array read gives zero for each byte outside, and a write or
/// a copy keeps none of the bytes outside.
pub struct BoundedBytes<Bytes>(Bytes);

impl<Bytes: VolatileBytes> BoundedBytes<Bytes> {
    /// Sees `bytes` through the bound of their own length.
    pub fn new(bytes: Bytes) -> BoundedBytes<Bytes> {
        BoundedBytes(bytes)
    }
}

/// How many of `wanted` bytes from `offset` lie inside `length` bytes: none from an offset at or past the end.
pub fn inside(length: u64, offset: u64, wanted: usize) -> usize {
    usize::try_from(length.saturating_sub(offset))
        .unwrap_or(usize::MAX)
        .min(wanted)
}

/// The memory writer is the one of the view under it, which every request is passed on with.
impl<Bytes: VolatileBytes> VolatileBytes for BoundedBytes<Bytes> {
    type MemoryWriter = Bytes::MemoryWriter;

    fn len(&self) -> u64 {
        self.0.len()
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut Bytes::MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    /// Asks the view under it for the bytes inside only, and nothing when none lie inside.
    fn read_at(&self, memory_writer: &mut Bytes::MemoryWriter, offset: u64, into: &mut [u8]) {
        let count = inside(self.0.len(), offset, into.len());
        if count > usize::MIN {
            self.0.read_at(memory_writer, offset, &mut into[..count]);
        }
    }
}

impl<Bytes: VolatileBytesMut> VolatileBytesMut for BoundedBytes<Bytes> {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut Bytes::MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    /// Gives the view under it the bytes that land inside only, and nothing when none do.
    fn write_at(&mut self, memory_writer: &mut Bytes::MemoryWriter, offset: u64, bytes: &[u8]) {
        let count = inside(self.0.len(), offset, bytes.len());
        if count > usize::MIN {
            self.0.write_at(memory_writer, offset, &bytes[..count]);
        }
    }

    /// Copies as many bytes as the ask and both views hold from their offsets, and nothing when that is none.
    fn copy_from(
        &mut self,
        memory_writer: &mut Bytes::MemoryWriter,
        offset: u64,
        source: &BoundedBytes<Bytes>,
        source_offset: u64,
        length: usize,
    ) {
        let count = inside(
            self.0.len(),
            offset,
            inside(source.0.len(), source_offset, length),
        );
        if count > usize::MIN {
            self.0
                .copy_from(memory_writer, offset, &source.0, source_offset, count);
        }
    }
}

#[cfg(test)]
#[path = "bounded_tests.rs"]
mod tests;
