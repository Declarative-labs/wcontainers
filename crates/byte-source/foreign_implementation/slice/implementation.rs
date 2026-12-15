use core::convert::Infallible;

use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytesMut;

use crate::{BoundedSourceError, ByteSource};

verus! {

/// Reads from the start of the slice, which then starts after the bytes read.
impl ByteSource for &[u8] {
    type Error = BoundedSourceError<Infallible>;

    type ExpectedByte = u8;

    open spec fn will_produce(&self) -> Option<Seq<u8>> {
        Some(self@)
    }

    fn read<Bytes: VolatileBytesMut>(&mut self, into: &mut Bytes) -> Result<
        usize,
        BoundedSourceError<Infallible>,
    > {
        if self.len() == usize::MIN {
            return Err(BoundedSourceError::Closed);
        }
        let count = if (self.len() as u64) <= into.len() {
            self.len()
        } else {
            into.len() as usize
        };
        let ghost whole = self@;
        let (read, rest) = self.split_at(count);
        into.write(read);
        *self = rest;
        proof {
            assert(whole =~= read@ + rest@);
            assert(rest@ =~= whole.skip(count as int));
        }
        Ok(count)
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use super::*;

    #[test]
    fn a_slice_is_read_from_its_start_and_then_starts_after_the_bytes_read() {
        let bytes = b"a slice to read";
        let mut slice: &[u8] = bytes;
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(
            slice.read(&mut RefCell::new(&mut buffer[..])),
            Ok(size_of::<u64>())
        );
        assert_eq!(buffer, bytes[..buffer.len()]);
        assert_eq!(slice, &bytes[buffer.len()..]);
    }

    #[test]
    fn a_slice_shorter_than_the_buffer_is_read_whole() {
        let bytes = b"short";
        let mut slice: &[u8] = bytes;
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(
            slice.read(&mut RefCell::new(&mut buffer[..])),
            Ok(bytes.len())
        );
        assert_eq!(buffer[..bytes.len()], *bytes);
        assert!(buffer[bytes.len()..].iter().all(|&byte| byte == u8::MIN));
        assert!(slice.is_empty());
    }

    #[test]
    fn an_empty_slice_is_closed() {
        let mut slice: &[u8] = &[];
        let mut buffer = [u8::MIN; size_of::<u64>()];
        assert_eq!(
            slice.read(&mut RefCell::new(&mut buffer[..])),
            Err(BoundedSourceError::Closed)
        );
    }
}
