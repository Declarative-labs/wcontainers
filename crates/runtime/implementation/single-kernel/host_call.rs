//! A host call that takes a slice, made once on all of some volatile bytes, which decide how the call reaches them.

use alloc::vec;
use wcontainers_byte_sink::ByteSink;
use wcontainers_byte_source::ByteSource;

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// A host call that takes the bytes to send, and whether the bytes have reached it.
struct Sending<Call> {
    call: Call,
    made: bool,
}

impl<Call, Error> ByteSink for Sending<Call>
where
    Call: FnMut(&[u8]) -> Result<usize, Error>,
{
    type Error = Error;

    /// Makes the call on a copy, since bytes another party may change are never lent as a slice.
    fn write<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> Result<usize, Error> {
        let mut copied = vec![u8::MIN; count_of(bytes.len())];
        let count = bytes.read(&mut copied);
        self.made = true;
        (self.call)(&copied[..count])
    }
}

/// A host call that fills the bytes it receives into, and whether the bytes have reached it.
struct Receiving<Call> {
    call: Call,
    made: bool,
}

impl<Call, Error> ByteSource for Receiving<Call>
where
    Call: FnMut(&mut [u8]) -> Result<usize, Error>,
{
    type Error = Error;

    /// Makes the call into a buffer and writes what it gave, since bytes another party may change are never lent as a
    /// slice.
    fn read<Bytes: VolatileBytesMut>(&mut self, into: &mut Bytes) -> Result<usize, Error> {
        let mut buffer = vec![u8::MIN; count_of(into.len())];
        self.made = true;
        let count = (self.call)(&mut buffer)?;
        Ok(into.write(&buffer[..count.min(buffer.len())]))
    }
}

/// Returns a length of bytes as a count of host bytes.
fn count_of(length: u64) -> usize {
    usize::try_from(length).expect("a buffer's length fits in memory")
}

/// Makes the call on all of the payload, or on none where it never reaches the call, and returns the bytes taken.
pub(crate) fn send_from<Error>(
    payload: &impl VolatileBytes,
    call: impl FnMut(&[u8]) -> Result<usize, Error>,
) -> Result<usize, Error> {
    let mut sending = Sending { call, made: false };
    let count = sending.write(payload)?;
    match sending.made {
        true => Ok(count),
        false => (sending.call)(&[]),
    }
}

/// Makes the call into all of the bytes, or into none where they never reach it, and returns the bytes given.
pub(crate) fn receive_into<Error>(
    into: &mut impl VolatileBytesMut,
    call: impl FnMut(&mut [u8]) -> Result<usize, Error>,
) -> Result<usize, Error> {
    let mut receiving = Receiving { call, made: false };
    let count = receiving.read(into)?;
    match receiving.made {
        true => Ok(count),
        false => (receiving.call)(&mut []),
    }
}
