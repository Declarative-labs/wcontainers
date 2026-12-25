//! The tests every implementation of wcontainers-byte-sink runs, written against its traits alone.

use vstd::prelude::Ghost;
use wcontainers_byte_sink::ByteSink;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_volatile_bytes::VolatileBytes;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

/// The bytes written, as many as the size of a `u16`: fewer than each tested sink has room for.
const BYTES: [u8; size_of::<u16>()] = [u8::MAX; size_of::<u16>()];

/// Checks that a write takes no more bytes than it is given.
pub fn writes_at_most_the_bytes_given<T: ByteSink>(mut subject: T) {
    if let Ok(count) = subject.write(&BYTES) {
        assert!(
            count <= BYTES.len(),
            "a write took {count} of {} bytes",
            BYTES.len()
        );
    }
}

/// Checks that a write of no bytes takes none.
pub fn writes_nothing_from_no_bytes<T: ByteSink>(mut subject: T) {
    if let Ok(count) = subject.write(&[]) {
        assert_eq!(count, usize::MIN);
    }
}

pub fn writes_at_most_the_volatile_bytes_given<T: ByteSink>(mut subject: T) {
    let mut bytes = BYTES;
    let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
    if let Ok(count) = subject.write_volatile(
        &ExclusiveSlice::new(&mut bytes[..], Ghost::assume_new(), &mut memory_writer),
        &mut memory_writer,
    ) {
        assert!(
            count <= BYTES.len(),
            "a write took {count} of {} bytes",
            BYTES.len()
        );
    }
}

pub fn writes_nothing_from_no_volatile_bytes<T: ByteSink>(mut subject: T) {
    let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
    if let Ok(count) = subject.write_volatile(
        &ExclusiveSlice::new(&mut [][..], Ghost::assume_new(), &mut memory_writer),
        &mut memory_writer,
    ) {
        assert_eq!(count, usize::MIN);
    }
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn writes_at_most_the_bytes_given() {
            $crate::writes_at_most_the_bytes_given($value);
        }

        #[test]
        fn writes_nothing_from_no_bytes() {
            $crate::writes_nothing_from_no_bytes($value);
        }

        #[test]
        fn writes_at_most_the_volatile_bytes_given() {
            $crate::writes_at_most_the_volatile_bytes_given($value);
        }

        #[test]
        fn writes_nothing_from_no_volatile_bytes() {
            $crate::writes_nothing_from_no_volatile_bytes($value);
        }
    };
}
