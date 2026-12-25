use alloc::collections::VecDeque;
use core::convert::Infallible;

use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytesMut;

use crate::{BoundedSourceError, ByteSource};

verus! {

/// Takes the bytes read from the front of the queue.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl ByteSource for VecDeque<u8> {
    type Error = BoundedSourceError<Infallible>;

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        Some(self@.map_values(|byte: u8| set![byte]))
    }

    open spec fn is_applicable(&self, error: BoundedSourceError<Infallible>) -> bool {
        error is Empty && self@.len() == 0
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, BoundedSourceError<Infallible>> {
        if self.is_empty() {
            return Err(BoundedSourceError::Empty);
        }
        let count = self.len().min(into.len());
        for (to, from) in into.iter_mut().zip(self.drain(..count)) {
            *to = from;
        }
        Ok(count)
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
        into_offset: u64,
    ) -> Result<u64, BoundedSourceError<Infallible>> {
        if self.is_empty() {
            return Err(BoundedSourceError::Empty);
        }
        let length = into.len() - into_offset;
        let (front, back) = self.as_slices();
        let from_front = if front.len() as u64 <= length {
            front.len()
        } else {
            length as usize
        };
        into.write_at(memory_writer, into_offset, &front[..from_front]);
        let room = length - from_front as u64;
        let from_back = if back.len() as u64 <= room {
            back.len()
        } else {
            room as usize
        };
        into.write_at(memory_writer, into_offset + from_front as u64, &back[..from_back]);
        let count = from_front + from_back;
        self.drain(..count);
        Ok(count as u64)
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use alloc::vec::Vec;
    use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
    use wcontainers_volatile_bytes::VolatileBytes;
    use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

    use super::*;

    #[test]
    fn the_bytes_read_leave_the_front_of_the_queue_into_volatile_bytes() {
        let bytes = b"queued bytes";
        let mut queue = VecDeque::from(*bytes);
        let mut buffer = [u8::MIN; size_of::<u64>()];
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            queue.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Ok(size_of::<u64>() as u64)
        );
        assert_eq!(buffer, bytes[..buffer.len()]);
        assert_eq!(queue, &bytes[buffer.len()..]);
    }

    #[test]
    fn a_queue_that_wraps_around_is_read_whole_in_order_into_volatile_bytes() {
        let bytes = b"queued bytes";
        let moved = bytes.len() / size_of::<u16>();
        let mut queue = VecDeque::with_capacity(bytes.len());
        queue.extend(bytes);
        queue.drain(..moved);
        queue.extend(&bytes[..moved]);
        let held: Vec<u8> = queue.iter().copied().collect();
        let mut buffer = [u8::MIN; b"queued bytes".len()];
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            queue.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Ok(bytes.len() as u64)
        );
        assert_eq!(buffer, held.as_slice());
        assert!(queue.is_empty());
    }

    #[test]
    fn an_empty_queue_is_empty_until_its_holder_pushes_into_volatile_bytes() {
        let mut queue = VecDeque::new();
        let mut buffer = [u8::MIN; size_of::<u64>()];
        let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
        assert_eq!(
            queue.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Err(BoundedSourceError::Empty)
        );
        queue.push_back(u8::MAX);
        assert_eq!(
            queue.read_volatile(
                &mut ExclusiveSlice::new(&mut buffer[..], Ghost::assume_new(), &mut memory_writer),
                &mut memory_writer,
                u64::MIN,
            ),
            Ok(size_of::<u8>() as u64)
        );
    }

    #[test]
    fn the_bytes_read_leave_the_front_of_the_queue() {
        let bytes = b"queued bytes";
        let mut queue = VecDeque::from(*bytes);
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(queue.read(&mut buffer[..]), Ok(size_of::<u64>()));
        assert_eq!(buffer, bytes[..buffer.len()]);
        assert_eq!(queue, &bytes[buffer.len()..]);
    }

    #[test]
    fn a_queue_that_wraps_around_is_read_whole_in_order() {
        let bytes = b"queued bytes";
        let moved = bytes.len() / size_of::<u16>();
        let mut queue = VecDeque::with_capacity(bytes.len());
        queue.extend(bytes);
        queue.drain(..moved);
        queue.extend(&bytes[..moved]);
        let held: Vec<u8> = queue.iter().copied().collect();
        let mut buffer = [u8::MIN; b"queued bytes".len()];
        assert_eq!(queue.read(&mut buffer[..]), Ok(bytes.len()));
        assert_eq!(buffer, held.as_slice());
        assert!(queue.is_empty());
    }

    #[test]
    fn an_empty_queue_is_empty_until_its_holder_pushes() {
        let mut queue = VecDeque::new();
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(queue.read(&mut buffer[..]), Err(BoundedSourceError::Empty));
        queue.push_back(u8::MAX);
        assert_eq!(queue.read(&mut buffer[..]), Ok(size_of::<u8>()));
    }
}
