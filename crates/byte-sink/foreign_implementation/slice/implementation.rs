use core::convert::Infallible;

use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytes;

use wcontainers_slice::Slice;

use crate::{BoundedSinkError, ByteSink};

verus! {

/// Writes to the start of the range, which then starts after the bytes written.
impl ByteSink for Slice<&mut [u8]> {
    type Error = BoundedSinkError<Infallible>;

    open spec fn has_written(&self) -> Seq<u8> {
        self.0@.take(self.1.start as int)
    }

    open spec fn capacity(&self) -> Option<nat> {
        Some(self.1.end as nat)
    }

    fn write<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> Result<
        usize,
        BoundedSinkError<Infallible>,
    > {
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
        bytes.read(room);
        self.1.start = self.1.start + count as u64;
        Ok(count)
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use super::*;

    #[test]
    fn a_slice_is_written_from_the_start_of_its_range_which_then_starts_after_the_bytes_written() {
        let bytes = b"written";
        let mut room = [u8::MIN; b"bytes to write".len()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        let mut written = *bytes;
        assert_eq!(
            slice.write(&RefCell::new(&mut written[..])),
            Ok(bytes.len())
        );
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
        let mut written = *bytes;
        assert_eq!(
            slice.write(&RefCell::new(&mut written[..])),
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
    fn a_range_with_no_bytes_left_is_closed() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64;
        let mut slice = Slice(&mut room[..], end..end);
        let mut written = *b"written";
        assert_eq!(
            slice.write(&RefCell::new(&mut written[..])),
            Err(BoundedSinkError::Closed)
        );
    }

    #[test]
    fn a_range_that_ends_after_the_slice_is_closed() {
        let mut room = [u8::MIN; size_of::<u64>()];
        let end = room.len() as u64 + size_of::<u8>() as u64;
        let mut slice = Slice(&mut room[..], u64::MIN..end);
        let mut written = *b"written";
        assert_eq!(
            slice.write(&RefCell::new(&mut written[..])),
            Err(BoundedSinkError::Closed)
        );
        assert!(room.iter().all(|&byte| byte == u8::MIN));
    }
}
