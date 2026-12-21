#![no_std]
use vstd::prelude::*;

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

verus! {

/// A slice held exclusively, which a source or a sink reaches in place.
pub struct ExclusiveSlice<'bytes>(&'bytes mut [u8]);

impl<'bytes> ExclusiveSlice<'bytes> {
    /// Makes the volatile bytes of a slice that the caller has alone for as long as these bytes live.
    pub fn new(bytes: &'bytes mut [u8]) -> (slice: ExclusiveSlice<'bytes>)
        no_unwind
    {
        ExclusiveSlice(bytes)
    }
}

/// A slice held exclusively, which a source or a sink reaches in place.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl VolatileBytes for ExclusiveSlice<'_> {
    type MemoryWriter = MemoryWriter;

    // A slice of this program's own memory is ordinary cached memory, so its bytes are coherent.
    spec fn coherence() -> wcontainers_memory_write_logs::Coherence {
        wcontainers_memory_write_logs::Coherence::Coherent
    }

    spec fn spec_view_target(&self) -> wcontainers_memory_write_logs::MemoryViewTarget {
        arbitrary()
    }

    proof fn lemma_attachment_has_coherence_of_bytes(tracked &self) {
    }

    fn len(&self) -> u64 {
        self.0.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        let mut bytes = [u8::MIN; LENGTH];
        bytes.copy_from_slice(&self.0[start..][..LENGTH]);
        bytes
    }

    fn read_at(
        &self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        into: &mut [u8],
    ) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        into.copy_from_slice(&self.0[start..][..into.len()]);
    }
}

/// A slice held exclusively, which a source or a sink reaches in place.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl VolatileBytesMut for ExclusiveSlice<'_> {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        self.0[start..][..LENGTH].copy_from_slice(&bytes);
    }

    fn write_at(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: &[u8],
    ) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        self.0[start..][..bytes.len()].copy_from_slice(bytes);
    }

    /// Copies between the two slices in one slice copy; the two are never one cell, which `&mut self` holds alone.
    fn copy_from(
        &mut self,
        _memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        let source_start = usize::try_from(source_offset).unwrap_or(usize::MAX);
        self.0[start..][..length].copy_from_slice(
            &source.0[source_start..][..length],
        );
    }
}

} // verus!
