use core::cell::RefCell;

use vstd::prelude::*;

use crate::{VolatileBytes, VolatileBytesMut};

verus! {

/// A slice held exclusively, which a source or a sink reaches in place.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl VolatileBytes for RefCell<&mut [u8]> {
    spec fn spec_view_target(&self) -> crate::MemoryViewTarget {
        arbitrary()
    }

    spec fn writer(&self) -> crate::memory_allocation::MemoryWriterIdentifier {
        arbitrary()
    }

    spec fn write_log_sequence(&self) -> Seq<crate::memory_allocation::MemoryWrite> {
        arbitrary()
    }

    spec fn closed_writer_logs(&self) -> Map<
        crate::memory_allocation::MemoryWriterIdentifier,
        crate::memory_allocation::WriterLogContents,
    > {
        arbitrary()
    }

    fn len(&self) -> u64 {
        self.borrow().len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> [u8; LENGTH] {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        let mut bytes = [u8::MIN;LENGTH];
        bytes.copy_from_slice(&self.borrow()[start..][..LENGTH]);
        bytes
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        into.copy_from_slice(&self.borrow()[start..][..into.len()]);
    }
}

/// A slice held exclusively, which a source or a sink reaches in place.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl VolatileBytesMut for RefCell<&mut [u8]> {
    spec fn final_write_log_sequence(&self) -> Seq<crate::memory_allocation::MemoryWrite> {
        arbitrary()
    }

    proof fn lemma_dropped_write_log_sequence(self) {
        proof_from_false()
    }

    proof fn borrow_writer_log(tracked &self) -> (tracked log:
        &crate::memory_allocation::WriterLog) {
        proof_from_false()
    }

    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        self.get_mut()[start..][..LENGTH].copy_from_slice(&bytes);
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        self.get_mut()[start..][..bytes.len()].copy_from_slice(bytes);
    }

    /// Copies between the two slices in one slice copy; the two are never one cell, which `&mut self` holds alone.
    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) {
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        let source_start = usize::try_from(source_offset).unwrap_or(usize::MAX);
        self.get_mut()[start..][..length].copy_from_slice(
            &source.borrow()[source_start..][..length],
        );
    }
}

} // verus!
