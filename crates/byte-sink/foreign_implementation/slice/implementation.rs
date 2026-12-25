use core::convert::Infallible;

use vstd::prelude::*;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_volatile_bytes::VolatileBytes;

use wcontainers_sink::BoundedSinkError;
use wcontainers_slice::Slice;

use crate::ByteSink;

verus! {

/// Writes to the start of the range, which then starts after the bytes written.
impl ByteSink for Slice<&mut [u8]> {
    fn write(&mut self, bytes: &[u8]) -> Result<usize, BoundedSinkError<Infallible>> {
        if self.1.start >= self.1.end || self.1.end > self.0.len() as u64 {
            return Err(BoundedSinkError::Closed);
        }
        let free = self.1.end - self.1.start;
        let count = if bytes.len() as u64 <= free {
            bytes.len()
        } else {
            free as usize
        };
        let start = self.1.start as usize;
        let ghost before = self.0@;
        let (_, rest) = self.0.split_at_mut(start);
        let (taken, _) = bytes.split_at(count);
        copy_into(rest, taken);
        self.1.start = self.1.start + count as u64;
        proof {
            assert(self.0@.take(self.1.start as int) =~= before.take(start as int) + bytes@.take(
                count as int,
            ));
        }
        Ok(count)
    }

    fn write_volatile<Bytes: VolatileBytes>(
        &mut self,
        bytes: &Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
    ) -> Result<usize, BoundedSinkError<Infallible>> {
        if self.1.start >= self.1.end || self.1.end > self.0.len() as u64 {
            return Err(BoundedSinkError::Closed);
        }
        let free = self.1.end - self.1.start;
        let count = if bytes.len() <= free {
            bytes.len() as usize
        } else {
            free as usize
        };
        let start = self.1.start as usize;
        let (_, rest) = self.0.split_at_mut(start);
        let (room, _) = rest.split_at_mut(count);
        bytes.read(memory_writer, room);
        self.1.start = self.1.start + count as u64;
        Ok(count)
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
    use wcontainers_volatile_bytes::VolatileBytes;
    use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

    use super::*;

    #[test]
    fn a_slice_is_written_from_the_start_of_its_range_which_then_starts_after_the_bytes_written_from_volatile_bytes()
     {
        let bytes = b"written";
        let mut room = [u8::MIN; b"bytes to write".len()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        let mut written = *bytes;
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.write_volatile(
                &ExclusiveSlice::new(&mut written[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer
            ),
            Ok(bytes.len())
        );
        assert_eq!(slice.1, bytes.len() as u64..end);
        assert_eq!(room[..bytes.len()], *bytes);
        assert!(room[bytes.len()..].iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_range_shorter_than_the_bytes_takes_as_many_as_it_holds_from_volatile_bytes() {
        let bytes = b"bytes to write";
        let mut room = [u8::MIN; b"bytes to write".len()];
        let start = size_of::<u16>() as u64;
        let end = start + size_of::<u64>() as u64;
        let mut slice = Slice(&mut room[..], start..end);
        let mut written = *bytes;
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.write_volatile(
                &ExclusiveSlice::new(&mut written[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer
            ),
            Ok(size_of::<u64>())
        );
        assert_eq!(slice.1, end..end);
        assert_eq!(
            room[start as usize..end as usize],
            bytes[..size_of::<u64>()]
        );
        assert!(room[..start as usize].iter().all(|&byte| byte == u8::MIN));
        assert!(room[end as usize..].iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_range_with_no_bytes_left_is_closed_from_volatile_bytes() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], end..end);
        let mut written = *b"written";
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.write_volatile(
                &ExclusiveSlice::new(&mut written[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer
            ),
            Err(BoundedSinkError::Closed)
        );
    }

    #[test]
    fn a_range_that_ends_after_the_slice_is_closed_from_volatile_bytes() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64 + size_of::<u8>() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        let mut written = *b"written";
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            slice.write_volatile(
                &ExclusiveSlice::new(&mut written[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer
            ),
            Err(BoundedSinkError::Closed)
        );
        assert!(room.iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_slice_is_written_from_the_start_of_its_range_which_then_starts_after_the_bytes_written() {
        let bytes = b"written";
        let mut room = [u8::MIN; b"bytes to write".len()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        let written = *bytes;
        assert_eq!(slice.write(&written[..]), Ok(bytes.len()));
        assert_eq!(slice.1, bytes.len() as u64..end);
        assert_eq!(room[..bytes.len()], *bytes);
        assert!(room[bytes.len()..].iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_range_shorter_than_the_bytes_takes_as_many_as_it_holds() {
        let bytes = b"bytes to write";
        let mut room = [u8::MIN; b"bytes to write".len()];
        let start = size_of::<u16>() as u64;
        let end = start + size_of::<u64>() as u64;
        let mut slice = Slice(&mut room[..], start..end);
        let written = *bytes;
        assert_eq!(slice.write(&written[..]), Ok(size_of::<u64>()));
        assert_eq!(slice.1, end..end);
        assert_eq!(
            room[start as usize..end as usize],
            bytes[..size_of::<u64>()]
        );
        assert!(room[..start as usize].iter().all(|&byte| byte == u8::MIN));
        assert!(room[end as usize..].iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_range_with_no_bytes_left_is_closed() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], end..end);
        let written = *b"written";
        assert_eq!(slice.write(&written[..]), Err(BoundedSinkError::Closed));
    }

    #[test]
    fn a_range_that_ends_after_the_slice_is_closed() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64 + size_of::<u8>() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        let written = *b"written";
        assert_eq!(slice.write(&written[..]), Err(BoundedSinkError::Closed));
        assert!(room.iter().all(|&byte| byte == u8::MIN));
    }
}
