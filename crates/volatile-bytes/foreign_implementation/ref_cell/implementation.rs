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

    fn len(&self) -> u64 {
        self.borrow().len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let held = self.borrow();
        usize::try_from(offset).ok().and_then(|offset| held.get(offset..)?.first_chunk().copied())
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let held = self.borrow();
        let Some(from) = usize::try_from(offset).ok().and_then(|offset| held.get(offset..)) else {
            return usize::MIN;
        };
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
        count
    }
}

/// A slice held exclusively, which a source or a sink reaches in place.
#[allow(reviewable::implementation_not_verified, reason = "TODO: prove it against the trait's contract, then remove this line")]
#[verifier::external]
impl VolatileBytesMut for RefCell<&mut [u8]> {
    spec fn write_log_sequence(&self) -> Seq<crate::memory_allocation::MemoryWrite> {
        arbitrary()
    }

    proof fn borrow_write_log(tracked &self) -> (tracked log:
        &crate::memory_allocation::MemoryWriteLog) {
        proof_from_false()
    }

    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let held = self.get_mut();
        let Some(to) = usize::try_from(offset).ok().and_then(
            |offset| held.get_mut(offset..)?.first_chunk_mut(),
        ) else {
            return false;
        };
        *to = bytes;
        true
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let mut held = self.borrow_mut();
        let Some(to) = usize::try_from(offset).ok().and_then(|offset| held.get_mut(offset..)) else {
            return usize::MIN;
        };
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
        count
    }

    /// Copies between the two slices in one slice copy; the two are never one cell, which `&mut self` holds alone.
    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let held = self.get_mut();
        let from = source.borrow();
        let Some(to) = usize::try_from(offset).ok().and_then(|offset| held.get_mut(offset..)) else {
            return usize::MIN;
        };
        let Some(from) = usize::try_from(source_offset).ok().and_then(
            |offset| from.get(offset..),
        ) else {
            return usize::MIN;
        };
        let count = length.min(to.len()).min(from.len());
        to[..count].copy_from_slice(&from[..count]);
        count
    }
}

} // verus!
