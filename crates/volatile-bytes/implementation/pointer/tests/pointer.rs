//! The base alone, over memory this test binary owns: its conformance.

use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

/// The bytes each call of `owned` hands out, and the number of calls the tests make at most.
const CHUNK: usize = 1 << 16;
const CHUNKS: usize = 26;

/// Memory no code here forms a reference over; each call of `owned` takes the next chunk of it.
static mut MEMORY: [u8; CHUNK * CHUNKS] = [0; CHUNK * CHUNKS];
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Returns the bytes of a chunk of `MEMORY` no other call returned, zero, the length long.
fn owned(length: usize) -> PointerBytes {
    let chunk = NEXT.fetch_add(1, Relaxed);
    assert!(chunk < CHUNKS && length <= CHUNK, "the tests take more memory than MEMORY holds");
    let pointer = (&raw mut MEMORY).cast::<u8>().wrapping_add(chunk * CHUNK);
    #[expect(unsafe_code, reason = "the promise of the test's own memory")]
    // SAFETY: the chunk lies inside `MEMORY`, a static that lives for the whole program, so it is valid for reads and
    // writes and never traps; no other call takes it, and no code here forms a reference over `MEMORY`.
    let config = unsafe { PointerAndLength::new(pointer, length) };
    PointerBytes::new(config)
}

wcontainers_volatile_bytes_conformance::tests!(crate::owned(u16::MAX as usize); VolatileBytesMut: yes; SharedVolatileBytesMut: yes);

/// Checks that a debug build stops a caller that asks past the end, before any byte is copied.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "past the end of the view")]
fn a_debug_build_stops_a_read_past_the_end() {
    use wcontainers_volatile_bytes::VolatileBytes;
    let mut memory_writer = <wcontainers_memory_write_logs_atomic_invariant::MemoryWriter as wcontainers_memory_write_logs::memory_writer::MemoryWriter>::new();
    owned(size_of::<u64>()).read_at(&mut memory_writer, 1, &mut [u8::MIN; size_of::<u64>()]);
}
