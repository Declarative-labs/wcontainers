use alloc::collections::TryReserveError;
use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_standard_library_assumptions::try_resize_byte_vector;
use wcontainers_volatile_bytes::VolatileBytes;

use crate::ByteSink;

verus! {

/// Appends all the bytes to the vector.
impl ByteSink for Vec<u8> {
    /// The vector could not grow by the bytes.
    type Error = TryReserveError;

    open spec fn has_written(&self) -> Seq<u8> {
        self@
    }

    open spec fn capacity(&self) -> Option<nat> {
        Some(usize::MAX as nat)
    }

    fn write<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> Result<usize, TryReserveError> {
        let held = self.len();
        let free = usize::MAX - held;
        let length = if bytes.len() <= free as u64 {
            bytes.len() as usize
        } else {
            free
        };
        // VERUS: `?` on a `Result` may unwind in vstd's description, so the failure is matched and returned.
        match try_resize_byte_vector(self, held + length, u8::MIN) {
            Ok(()) => {
                let (_, room) = self.as_mut_slice().split_at_mut(held);
                bytes.read(room);
                Ok(length)
            },
            Err(error) => Err(error),
        }
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use super::*;

    #[test]
    fn a_vector_grows_by_the_bytes_after_what_it_held() {
        let bytes = b"appended bytes";
        let mut vector = bytes.to_vec();
        let mut appended = *bytes;
        assert_eq!(
            vector.write(&RefCell::new(&mut appended[..])),
            Ok(bytes.len())
        );
        assert_eq!(vector, [bytes.as_slice(), bytes].concat());
    }
}
