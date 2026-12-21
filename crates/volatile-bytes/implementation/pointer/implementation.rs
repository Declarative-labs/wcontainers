//! Bytes at a pointer for a length, which another party may change at any moment, reached only by the C library's
//! `memmove`.

#[cfg(kani)]
mod proofs;

use core::ffi::c_void;
use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};

use vstd::prelude::Ghost;
use wcontainers_memory_write_logs::writer_policy::WriterPolicy;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut};

// TODO: the copies call the C library's memmove because Rust has no copy that tolerates a source another party changes. Check on https://github.com/rust-lang/rust/issues/158947 (volatile atomics), https://github.com/rust-lang/rfcs/pull/3301 (a per-byte atomic copy) and https://github.com/rust-lang/rfcs/pull/2728 (volatile atomics); replace the call with Rust's own copy when one is stable.

/// The C library's `memmove`, which `copy` reads back by a volatile load so that the compiler cannot know which
/// function it calls and so cannot replace the call with its own copy.
static MEMMOVE: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> *mut c_void = libc::memmove;

/// A pointer and a length, made only by `PointerAndLength::new`, whose promise every copy relies on.
pub struct PointerAndLength {
    pointer: *mut u8,
    length: usize,
}

impl PointerAndLength {
    /// # Safety
    /// For as long as this value and every view made from it live: the `length` bytes from
    /// `pointer` are valid for reads and writes from any thread, reaching them never traps, and no one forms a reference
    /// or a slice over any of them.
    #[expect(unsafe_code, reason = "the promise each pointer and length makes, on which every copy relies")]
    pub unsafe fn new(pointer: *mut u8, length: usize) -> PointerAndLength {
        PointerAndLength { pointer, length }
    }
}

/// Bytes at a pointer for a length, which another party, such as a guest, a C caller or another process, may read and
/// write at any moment.
///
/// While the other party writes, each byte a read copies is some value that byte held during the call; the bytes of one
/// call need not come from one moment, and a byte may be read more than once. A write stores only the bytes of the view,
/// each its new value, possibly more than once. Nothing here orders this program's other memory, atomics or locks. It
/// does not keep the memory alive.
pub struct PointerBytes {
    /// An `AtomicPtr` only so that the type is `Send` and `Sync` without an `unsafe impl`, which the promise of
    /// `PointerAndLength::new` covers: the pointer never changes.
    pointer: AtomicPtr<u8>,
    length: usize,
}

impl PointerBytes {
    /// Returns the address of the offset, whose `count` bytes the caller keeps inside the view, checked in a debug build only.
    fn at(&self, offset: u64, count: usize) -> *mut u8 {
        debug_assert!(fits(self.length, offset, count), "{count} bytes at {offset} lie past the end of the view");
        self.pointer.load(Relaxed).wrapping_add(offset as usize)
    }
}

impl PointerBytes {
    pub fn new(config: PointerAndLength) -> PointerBytes {
        PointerBytes { pointer: AtomicPtr::new(config.pointer), length: config.length }
    }
}

/// Reads exactly the bytes the caller asks for, which the caller's requirement keeps inside the view.
impl VolatileBytes for PointerBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(
        &self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        into: &mut [u8],
    ) {
        let from = self.at(offset, into.len());
        #[expect(unsafe_code, reason = "the copy out of the bytes")]
        // SAFETY: the requirement of `read_at`, which its caller keeps and a debug build checks in `at`, puts the
        // `into.len()` bytes from `from` inside the view, and no check is made in a release build; the promise of
        // `PointerAndLength::new` keeps the view readable with no reference over it, so `into`, a reference, is not over
        // them.
        unsafe {
            copy(into.as_mut_ptr(), from, into.len());
        }
    }
}

/// Writes exactly the bytes the caller gives, which the caller's requirement keeps inside the view.
impl VolatileBytesMut for PointerBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: &[u8],
    ) {
        let to = self.at(offset, bytes.len());
        #[expect(unsafe_code, reason = "the copy into the bytes")]
        // SAFETY: the requirement of `write_at`, which its caller keeps and a debug build checks in `at`, puts the
        // `bytes.len()` bytes from `to` inside the view, and no check is made in a release build; the promise of
        // `PointerAndLength::new` keeps the view writable with no reference over it, so `bytes`, a reference, is not
        // over them.
        unsafe {
            copy(to, bytes.as_ptr(), bytes.len());
        }
    }

    fn copy_from(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &PointerBytes,
        source_offset: u64,
        length: usize,
    ) {
        let (to, from) = (self.at(offset, length), source.at(source_offset, length));
        #[expect(unsafe_code, reason = "the copy from one view of the bytes to another")]
        // SAFETY: the requirements of `copy_from`, which its caller keeps and a debug build checks in `at`, put the
        // `length` bytes from `from` inside the source and the `length` bytes from `to` inside this view, and no check
        // is made in a release build; the promise of `PointerAndLength::new` keeps both readable and writable with no
        // reference over them. The two may overlap, which `copy` allows.
        unsafe {
            copy(to, from, length);
        }
    }
}

/// Slices the pointer and length; the promise of `PointerAndLength::new` covers each part.
impl SharedVolatileBytesMut for PointerBytes {
    /// Cuts the part to what lies inside, which `slice` never asks past; an offset past the end gives no bytes.
    fn slice(&mut self, offset: u64, length: u64) -> PointerBytes {
        let wanted = usize::try_from(length).unwrap_or(usize::MAX);
        let (pointer, length) = self.inside(offset, wanted).unwrap_or((self.pointer.load(Relaxed), usize::MIN));
        PointerBytes { pointer: AtomicPtr::new(pointer), length }
    }

    fn combine(&mut self, _other: PointerBytes) {}

    /// Cuts at the offset, which `split_off` never asks past; an offset past the end cuts nothing off.
    fn split_off(&mut self, offset: u64) -> PointerBytes {
        let (pointer, length) = self.inside(offset, usize::MAX).unwrap_or((self.pointer.load(Relaxed), usize::MIN));
        self.length = self.length.saturating_sub(length);
        PointerBytes { pointer: AtomicPtr::new(pointer), length }
    }

    /// Grows over the rest, which the caller keeps right after these bytes, checked in a debug build only.
    fn rejoin(&mut self, rest: PointerBytes) {
        debug_assert!(
            self.pointer.load(Relaxed).wrapping_add(self.length) == rest.pointer.load(Relaxed),
            "the rest does not start where these bytes end"
        );
        self.length = self.length.saturating_add(rest.length);
    }

    // An attachment and its fraction of the ownership are proof data alone, so this does nothing at run time.
    fn destroy_attachment_into(&mut self, _other: PointerBytes) {}

    // The writer policy is proof data alone, so this does nothing at run time.
    #[allow(reviewable::proof_only_argument, reason = "a writer policy exists only in proofs")]
    fn replace_policy(
        self,
        _memory_writer: &MemoryWriter,
        _policy: Ghost<WriterPolicy>,
    ) -> PointerBytes {
        self
    }
}

impl PointerBytes {
    /// Returns the address of the offset and how many of the `wanted` bytes from it lie inside, if the offset is not past the end.
    fn inside(&self, offset: u64, wanted: usize) -> Option<(*mut u8, usize)> {
        let pointer = self.pointer.load(Relaxed);
        let (address, count) = range(pointer.addr(), self.length, offset, wanted)?;
        Some((pointer.with_addr(address), count))
    }
}

/// Whether the `count` bytes from the offset lie inside `length` bytes, with no step that wraps.
fn fits(length: usize, offset: u64, count: usize) -> bool {
    usize::try_from(offset).ok().and_then(|at| at.checked_add(count)).is_some_and(|end| end <= length)
}

/// Returns the address of the byte at `offset` in the `length` bytes from `address`, and the count of bytes from it a
/// buffer of `buffer` bytes takes: the shorter of the buffer and the bytes from the offset to the end. None from an
/// offset past the end, which takes no bytes. Every step is checked, so nothing wraps.
fn range(address: usize, length: usize, offset: u64, buffer: usize) -> Option<(usize, usize)> {
    let at = usize::try_from(offset).ok()?;
    let left = length.checked_sub(at)?;
    Some((address.checked_add(at)?, buffer.min(left)))
}

/// Copies `length` bytes from `from` to `to` with the C library's `memmove`, as if all were read before any is
/// written, called through a pointer the compiler cannot see into; makes no call for no bytes, so that C's rules for the
/// pointers of an empty copy never arise.
///
/// # Safety
/// `from` is readable and `to` writable for `length` bytes; the two ranges may overlap.
#[expect(unsafe_code, reason = "the one foreign call, to the C library's memmove, that every copy uses")]
unsafe fn copy(to: *mut u8, from: *const u8, length: usize) {
    if length == 0 {
        return;
    }
    // SAFETY: `MEMMOVE` is a static that lives for the whole program and holds a valid function pointer, so the
    // volatile load reads a valid value; the call's ranges are the caller's promise. What `memmove` does with a source
    // another party changes meanwhile is the C library's, and the stated assumption of README.md.
    unsafe {
        let memmove = (&raw const MEMMOVE).read_volatile();
        memmove(to.cast(), from.cast(), length);
    }
}
