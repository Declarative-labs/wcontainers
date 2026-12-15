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

    fn write(&mut self, bytes: &[u8]) -> Result<usize, TryReserveError> {
        let held = self.len();
        let free = usize::MAX - held;
        let length = if bytes.len() <= free {
            bytes.len()
        } else {
            free
        };
        // VERUS: `?` on a `Result` may unwind in vstd's description, so the failure is matched and returned.
        match try_resize_byte_vector(self, held + length, u8::MIN) {
            Ok(()) => {
                let (_, room) = self.as_mut_slice().split_at_mut(held);
                let (taken, _) = bytes.split_at(length);
                copy_into(room, taken);
                proof {
                    assert(self@ =~= old(self)@ + bytes@.take(length as int));
                }
                Ok(length)
            },
            Err(error) => Err(error),
        }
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
    use core::cell::RefCell;

    use super::*;

    #[test]
    fn a_vector_grows_by_the_bytes_after_what_it_held_from_volatile_bytes() {
        let bytes = b"appended bytes";
        let mut vector = bytes.to_vec();
        let mut appended = *bytes;
        assert_eq!(
            vector.write_volatile(&RefCell::new(&mut appended[..])),
            Ok(bytes.len())
        );
        assert_eq!(vector, [bytes.as_slice(), bytes].concat());
    }

    #[test]
    fn a_vector_grows_by_the_bytes_after_what_it_held() {
        let bytes = b"appended bytes";
        let mut vector = bytes.to_vec();
        let appended = *bytes;
        assert_eq!(vector.write(&appended[..]), Ok(bytes.len()));
        assert_eq!(vector, [bytes.as_slice(), bytes].concat());
    }
}
