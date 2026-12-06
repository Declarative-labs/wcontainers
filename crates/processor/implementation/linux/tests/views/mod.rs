//! Views of bytes of their own, for the tests of the Linux processor.
#![allow(dead_code, reason = "each test target uses some of these")]

use std::sync::atomic::{AtomicU8, Ordering};

use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

/// A view of a range of bytes that live as long as the test binary.
#[derive(Clone, Copy)]
pub struct LeakedBytes {
    bytes: &'static [AtomicU8],
}

/// Makes a view of `length` bytes of their own, all zero.
pub fn leaked(length: u64) -> LeakedBytes {
    let length = usize::try_from(length).expect("a test view fits the host's addresses");
    LeakedBytes {
        bytes: Vec::from_iter((usize::MIN..length).map(|_| AtomicU8::new(u8::MIN))).leak(),
    }
}

impl LeakedBytes {
    /// Returns the bytes from `offset` for `length` bytes, if they lie inside.
    fn range(&self, offset: u64, length: usize) -> Option<&'static [AtomicU8]> {
        let start = usize::try_from(offset).ok()?;
        self.bytes.get(start..start.checked_add(length)?)
    }
}

impl VolatileBytes for LeakedBytes {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let range = self.range(offset, LENGTH)?;
        Some(std::array::from_fn(|index| {
            range[index].load(Ordering::SeqCst)
        }))
    }
}

impl VolatileBytesMut for LeakedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Some(range) = self.range(offset, LENGTH) else {
            return false;
        };
        for (byte, written) in range.iter().zip(bytes) {
            byte.store(written, Ordering::SeqCst);
        }
        true
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let mut count = usize::MIN;
        while count < length {
            match source.read_array_at::<1>(source_offset + count as u64) {
                Some(byte) if self.write_array_at(offset + count as u64, byte) => count += 1,
                _ => break,
            }
        }
        count
    }
}

impl SharedVolatileBytes for LeakedBytes {
    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        let start = usize::try_from(offset).expect("an offset inside the view");
        let end = start + usize::try_from(length).expect("a length inside the view");
        LeakedBytes {
            bytes: &self.bytes[start..end],
        }
    }
}
