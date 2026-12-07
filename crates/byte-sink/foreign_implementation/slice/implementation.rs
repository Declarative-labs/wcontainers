use core::convert::Infallible;
use core::mem;

use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytes;

use crate::{BoundedSinkError, ByteSink};

verus! {

/// Writes to the start of the slice, which then starts after the bytes written.
impl ByteSink for &mut [u8] {
    type Error = BoundedSinkError<Infallible>;

    fn write<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> Result<
        usize,
        BoundedSinkError<Infallible>,
    > {
        if self.len() == usize::MIN {
            return Err(BoundedSinkError::Closed);
        }
        let mut whole: &mut [u8] = &mut [];
        mem::swap(self, &mut whole);
        let count = if bytes.len() <= whole.len() as u64 {
            bytes.len() as usize
        } else {
            whole.len()
        };
        let (written, rest) = whole.split_at_mut(count);
        bytes.read(written);
        *self = rest;
        Ok(count)
    }
}

}

#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use super::*;

    #[test]
    fn a_slice_is_written_from_its_start_and_then_starts_after_the_bytes_written() {
        let bytes = b"written";
        let mut room = [u8::MIN; b"bytes to write".len()];
        let mut slice: &mut [u8] = &mut room;
        let mut written = *bytes;
        assert_eq!(slice.write(&RefCell::new(&mut written[..])), Ok(bytes.len()));
        assert_eq!(slice.len(), b"bytes to write".len() - bytes.len());
        assert_eq!(room[..bytes.len()], *bytes);
        assert!(room[bytes.len()..].iter().all(|&byte| byte == u8::MIN));
    }

    #[test]
    fn a_slice_shorter_than_the_bytes_takes_as_many_as_it_holds() {
        let bytes = b"bytes to write";
        let mut room = [u8::MIN; size_of::<u64>()];
        let mut slice: &mut [u8] = &mut room;
        let mut written = *bytes;
        assert_eq!(slice.write(&RefCell::new(&mut written[..])), Ok(size_of::<u64>()));
        assert!(slice.is_empty());
        assert_eq!(room, bytes[..size_of::<u64>()]);
    }

    #[test]
    fn a_full_slice_is_closed() {
        let mut slice: &mut [u8] = &mut [];
        let mut written = *b"written";
        assert_eq!(slice.write(&RefCell::new(&mut written[..])), Err(BoundedSinkError::Closed));
    }
}
