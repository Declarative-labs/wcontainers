use core::convert::Infallible;

use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytesMut;

use crate::{BoundedSourceError, ByteSource};

verus! {

/// Reads from the start of the slice, which then starts after the bytes read.
impl ByteSource for &[u8] {
    type Error = BoundedSourceError<Infallible>;

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        Some(self@.map_values(|byte: u8| set![byte]))
    }

    open spec fn is_applicable(&self, error: BoundedSourceError<Infallible>) -> bool {
        error is Closed && self@.len() == 0
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, BoundedSourceError<Infallible>> {
        if self.len() == usize::MIN {
            return Err(BoundedSourceError::Closed);
        }
        let count = if self.len() <= into.len() {
            self.len()
        } else {
            into.len()
        };
        let ghost whole = self@;
        let (read, rest) = self.split_at(count);
        copy_into(into, read);
        *self = rest;
        proof {
            assert(whole =~= read@ + rest@);
            assert(rest@ =~= whole.skip(count as int));
            assert(rest@.map_values(|byte: u8| set![byte]) =~= whole.map_values(
                |byte: u8| set![byte],
            ).skip(count as int));
        }
        Ok(count)
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
        into_offset: u64,
    ) -> Result<u64, BoundedSourceError<Infallible>> {
        if self.len() == usize::MIN {
            return Err(BoundedSourceError::Closed);
        }
        let room = into.len() - into_offset;
        let count = if (self.len() as u64) <= room {
            self.len()
        } else {
            room as usize
        };
        let ghost whole = self@;
        let (read, rest) = self.split_at(count);
        into.write_at(memory_writer, into_offset, read);
        *self = rest;
        proof {
            assert(whole =~= read@ + rest@);
            assert(rest@ =~= whole.skip(count as int));
            assert(rest@.map_values(|byte: u8| set![byte]) =~= whole.map_values(
                |byte: u8| set![byte],
            ).skip(count as int));
        }
        Ok(count as u64)
    }
}

/// Copies the bytes to the start of the buffer and leaves the rest of it as it was.
fn copy_into(into: &mut [u8], bytes: &[u8])
    requires
        bytes@.len() <= old(into)@.len(),
    ensures
        final(into)@.len() == old(into)@.len(),
        final(into)@.take(bytes@.len() as int) == bytes@,
        final(into)@.skip(bytes@.len() as int) == old(into)@.skip(bytes@.len() as int),
    no_unwind
{
    let ghost original = into@;
    let mut index = usize::MIN;
    while index < bytes.len()
        invariant
            index <= bytes@.len() <= into@.len(),
            into@.len() == original.len(),
            original == old(into)@,
            forall|position: int|
                0 <= position < index ==> #[trigger] into@[position] == bytes@[position],
            forall|position: int|
                index <= position < into@.len() ==> #[trigger] into@[position]
                    == original[position],
        decreases bytes@.len() - index,
    {
        into[index] = bytes[index];
        index += 1;
    }
    proof {
        assert(into@.take(bytes@.len() as int) =~= bytes@);
        assert(into@.skip(bytes@.len() as int) =~= original.skip(bytes@.len() as int));
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
    use wcontainers_volatile_bytes::VolatileBytes;
    use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

    use super::*;

    #[test]
    fn a_slice_is_read_from_its_start_and_then_starts_after_the_bytes_read_into_volatile_bytes() {
        let bytes = b"a slice to read";
        let mut slice: &[u8] = bytes;
        let mut buffer = [u8::MIN; size_of::<u64>()];
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Ok(size_of::<u64>() as u64)
        );
        assert_eq!(buffer, bytes[..buffer.len()]);
        assert_eq!(slice, &bytes[buffer.len()..]);
    }

    #[test]
    fn a_slice_shorter_than_the_buffer_is_read_whole_into_volatile_bytes() {
        let bytes = b"short";
        let mut slice: &[u8] = bytes;
        let mut buffer = [u8::MIN; size_of::<u64>()];
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Ok(bytes.len() as u64)
        );
        assert_eq!(buffer[..bytes.len()], *bytes);
        assert!(buffer[bytes.len()..].iter().all(|&byte| byte == u8::MIN));
        assert!(slice.is_empty());
    }

    #[test]
    fn an_empty_slice_is_closed_into_volatile_bytes() {
        let mut slice: &[u8] = &[];
        let mut buffer = [u8::MIN; size_of::<u64>()];
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Err(BoundedSourceError::Closed)
        );
    }

    #[test]
    fn a_slice_is_read_from_its_start_and_then_starts_after_the_bytes_read() {
        let bytes = b"a slice to read";
        let mut slice: &[u8] = bytes;
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(slice.read(&mut buffer[..]), Ok(size_of::<u64>()));
        assert_eq!(buffer, bytes[..buffer.len()]);
        assert_eq!(slice, &bytes[buffer.len()..]);
    }

    #[test]
    fn a_slice_shorter_than_the_buffer_is_read_whole() {
        let bytes = b"short";
        let mut slice: &[u8] = bytes;
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(slice.read(&mut buffer[..]), Ok(bytes.len()));
        assert_eq!(buffer[..bytes.len()], *bytes);
        assert!(buffer[bytes.len()..].iter().all(|&byte| byte == u8::MIN));
        assert!(slice.is_empty());
    }

    #[test]
    fn an_empty_slice_is_closed() {
        let mut slice: &[u8] = &[];
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(slice.read(&mut buffer[..]), Err(BoundedSourceError::Closed));
    }
}
