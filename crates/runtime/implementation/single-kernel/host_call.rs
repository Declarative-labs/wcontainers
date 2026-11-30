//! A host call that takes a slice, made once on a copy of all of some volatile bytes.
//!
//! Bytes another party may change are never lent as a slice.

use alloc::vec;

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// Makes the call on a copy of all of the payload and returns what the call returns, the bytes taken.
pub(crate) fn send_from<Error>(
    payload: &impl VolatileBytes,
    mut call: impl FnMut(&[u8]) -> Result<usize, Error>,
) -> Result<usize, Error> {
    let mut copied = vec![u8::MIN; count_of(payload.len())];
    let count = payload.read(&mut copied);
    call(&copied[..count])
}

/// Makes the call into a buffer as long as the bytes, writes what it gave to them, and returns the call's count.
///
/// Only as much as the bytes hold is written, though the call's count may be more.
pub(crate) fn receive_into<Error>(
    into: &mut impl VolatileBytesMut,
    mut call: impl FnMut(&mut [u8]) -> Result<usize, Error>,
) -> Result<usize, Error> {
    let mut buffer = vec![u8::MIN; count_of(into.len())];
    let count = call(&mut buffer)?;
    into.write(&buffer[..count.min(buffer.len())]);
    Ok(count)
}

/// Returns a length of bytes as a count of host bytes.
fn count_of(length: u64) -> usize {
    usize::try_from(length).expect("a buffer's length fits in memory")
}

#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use super::{receive_into, send_from};

    /// Checks that a send makes the call once on all of the payload and returns the call's count.
    #[test]
    fn a_send_makes_the_call_on_all_of_the_payload() {
        let mut payload = [1, 2, 3, 4, 5];
        let mut seen = Vec::new();
        let taken = send_from(&RefCell::new(&mut payload[..]), |bytes| {
            seen.push(bytes.to_vec());
            Ok::<_, ()>(3)
        });
        assert_eq!(taken, Ok(3));
        assert_eq!(seen, [vec![1, 2, 3, 4, 5]]);
        let mut empty: [u8; 0] = [];
        let mut calls = 0;
        let taken = send_from(&RefCell::new(&mut empty[..]), |bytes| {
            calls += 1;
            assert!(bytes.is_empty());
            Ok::<_, ()>(0)
        });
        assert_eq!((taken, calls), (Ok(0), 1));
        assert_eq!(
            send_from(&RefCell::new(&mut payload[..]), |_| Err::<usize, _>(7)),
            Err(7)
        );
    }

    /// Checks that a receive gives the call a buffer as long as the bytes, writes only what it gave, and returns its count.
    ///
    /// The count is returned as it is also when it is more than the bytes hold.
    #[test]
    fn a_receive_writes_what_the_call_gave() {
        let mut into = [9u8; 5];
        let given = receive_into(&mut RefCell::new(&mut into[..]), |buffer| {
            assert_eq!(buffer, [0; 5]);
            buffer[..2].copy_from_slice(&[7, 8]);
            buffer[2] = 6;
            Ok::<_, ()>(2)
        });
        assert_eq!(given, Ok(2));
        assert_eq!(into, [7, 8, 9, 9, 9]);
        let given = receive_into(&mut RefCell::new(&mut into[..]), |buffer| {
            buffer.copy_from_slice(&[1, 2, 3, 4, 5]);
            Ok::<_, ()>(12)
        });
        assert_eq!(given, Ok(12));
        assert_eq!(into, [1, 2, 3, 4, 5]);
        let mut untouched = [4u8; 3];
        assert_eq!(
            receive_into(&mut RefCell::new(&mut untouched[..]), |buffer| {
                buffer[0] = 1;
                Err::<usize, _>(5)
            }),
            Err(5)
        );
        assert_eq!(untouched, [4, 4, 4]);
    }
}
