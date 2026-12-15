use alloc::collections::{TryReserveError, VecDeque};

use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytes;

use crate::ByteSink;

verus! {

/// Appends all the bytes to the back of the queue.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl ByteSink for VecDeque<u8> {
    /// The queue could not grow by the bytes.
    type Error = TryReserveError;

    open spec fn has_written(&self) -> Seq<u8> {
        self@
    }

    open spec fn capacity(&self) -> Option<nat> {
        Some(usize::MAX as nat)
    }

    fn write(&mut self, bytes: &[u8]) -> Result<usize, TryReserveError> {
        let free = usize::MAX - self.len();
        let length = bytes.len().min(free);
        self.try_reserve(length)?;
        self.extend(&bytes[..length]);
        Ok(length)
    }

    fn write_volatile<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> Result<
        usize,
        TryReserveError,
    > {
        let held = self.len();
        let free = usize::MAX - held;
        let length = if bytes.len() <= free as u64 {
            bytes.len() as usize
        } else {
            free
        };
        self.try_reserve(length)?;
        self.resize(held + length, u8::MIN);
        let (front, back) = self.as_mut_slices();
        let (count, rest) = if held < front.len() {
            let from_front = &mut front[held..];
            bytes.read(from_front);
            (from_front.len(), back)
        } else {
            (usize::MIN, &mut back[held - front.len()..])
        };
        bytes.read_at(count as u64, rest);
        Ok(length)
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use alloc::vec::Vec;
    use core::cell::RefCell;

    use super::*;

    #[test]
    fn a_queue_grows_at_its_back_by_the_bytes_where_they_wrap_around_its_buffer_from_volatile_bytes()
     {
        let bytes = b"bytes pushed to the back";
        let moved = bytes.len() / size_of::<u16>();
        let mut queue = VecDeque::with_capacity(bytes.len());
        let capacity = queue.capacity();
        queue.resize(capacity, u8::MIN);
        queue.drain(..moved);
        let held: Vec<u8> = queue.iter().copied().collect();
        let mut pushed = *bytes;
        assert_eq!(
            queue.write_volatile(&RefCell::new(&mut pushed[..moved])),
            Ok(moved)
        );
        assert_eq!(
            queue.capacity(),
            capacity,
            "the write fit in the room the drain left at the front"
        );
        assert!(
            !queue.as_slices().1.is_empty(),
            "the queue wraps around its buffer"
        );
        assert_eq!(queue, [held.as_slice(), &bytes[..moved]].concat());
    }

    #[test]
    fn a_queue_grows_at_its_back_by_the_bytes_where_they_wrap_around_its_buffer() {
        let bytes = b"bytes pushed to the back";
        let moved = bytes.len() / size_of::<u16>();
        let mut queue = VecDeque::with_capacity(bytes.len());
        let capacity = queue.capacity();
        queue.resize(capacity, u8::MIN);
        queue.drain(..moved);
        let held: Vec<u8> = queue.iter().copied().collect();
        assert_eq!(queue.write(&bytes[..moved]), Ok(moved));
        assert_eq!(
            queue.capacity(),
            capacity,
            "the write fit in the room the drain left at the front"
        );
        assert!(
            !queue.as_slices().1.is_empty(),
            "the queue wraps around its buffer"
        );
        assert_eq!(queue, [held.as_slice(), &bytes[..moved]].concat());
    }
}
