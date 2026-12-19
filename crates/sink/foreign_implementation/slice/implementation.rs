use core::convert::Infallible;

use vstd::prelude::*;

use wcontainers_slice::Slice;

use crate::{BoundedSinkError, Sink};

verus! {

/// Writes each item to the start of the range, which then starts after it.
impl<Item> Sink<Item> for Slice<&mut [Item]> {
    type Error = BoundedSinkError<Infallible>;

    open spec fn received(&self) -> Seq<Item> {
        self.0@.take(self.1.start as int)
    }

    open spec fn capacity(&self) -> Option<nat> {
        Some(self.1.end as nat)
    }

    fn receive(&mut self, item: Item) -> Result<(), BoundedSinkError<Infallible>> {
        if self.1.start >= self.1.end || self.1.end > self.0.len() as u64 {
            return Err(BoundedSinkError::Closed);
        }
        let start = self.1.start as usize;
        let ghost before = self.0@;
        self.0[start] = item;
        self.1.start = self.1.start + 1;
        proof {
            assert(self.0@.take(self.1.start as int) =~= before.take(start as int).push(item));
        }
        Ok(())
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slice_is_written_at_the_start_of_its_range_which_then_starts_after_the_item() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let start = size_of::<u16>() as u64;
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], start..end);
        assert_eq!(slice.receive(u8::MAX), Ok(()));
        assert_eq!(slice.1, start + 1..end);
        assert_eq!(room[start as usize], u8::MAX);
        assert!(room[..start as usize].iter().all(|&byte| byte == u8::MIN));
        assert!(room[start as usize + 1..].iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_range_with_no_items_left_is_closed() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], end..end);
        assert_eq!(slice.receive(u8::MAX), Err(BoundedSinkError::Closed));
    }

    #[test]
    fn a_range_that_ends_after_the_slice_is_closed() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64 + size_of::<u8>() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        assert_eq!(slice.receive(u8::MAX), Err(BoundedSinkError::Closed));
        assert!(room.iter().all(|&byte| byte == u8::MIN));
    }
}
