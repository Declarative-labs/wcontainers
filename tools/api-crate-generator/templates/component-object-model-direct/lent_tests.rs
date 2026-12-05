//! The system's lent memory keeps its length through a revoke, and a clone a caller still holds then reaches a copy of
//! the bytes as they were, never the system's memory; the owner's conformance tests and his rules at the edges, before
//! and after a revoke; a shadow's pool and its copies.

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::{ForeignLent, Shadow};
use crate::key::GlueKey;

const LENGTH: usize = 256;
const FILL: u8 = 0x5a;

/// A block of ours given up for the test's life, standing for memory the system lends: its address.
fn block() -> usize {
    Box::into_raw(vec![FILL; LENGTH].into_boxed_slice()).cast::<u8>().expose_provenance()
}

/// Lent memory over the block at `address`.
fn lent_at(address: usize) -> ForeignLent {
    #[expect(unsafe_code, reason = "the test's own block, standing for memory the system lends")]
    // SAFETY: `block` gave up the block, which is never freed, so it is readable and writable for life.
    unsafe {
        ForeignLent::new(address, LENGTH, Vec::new())
    }
}

/// A caller's clone of lent memory after the glue's revoke: a copy of its own of the bytes as they were.
fn revoked() -> ForeignLent {
    let glue = lent_at(block());
    let caller = glue.clone();
    glue.revoke(GlueKey::OWN);
    caller
}

/// Lent memory, before and after a revoke, keeps the owner's rules for every implementation of his volatile bytes.
mod lent_conformance {
    wcontainers_volatile_bytes_conformance::tests!(super::lent_at(super::block()));
}

mod revoked_conformance {
    wcontainers_volatile_bytes_conformance::tests!(super::revoked());
}

/// Returns every byte of the view, read from the start.
fn all(bytes: &impl VolatileBytes) -> Vec<u8> {
    let mut into = vec![u8::MIN; LENGTH];
    assert_eq!(bytes.read(&mut into), LENGTH);
    into
}

#[test]
fn a_clone_held_through_a_revoke_keeps_the_length_and_the_bytes_as_they_were() {
    let address = block();
    let glue = lent_at(address);
    let mut caller = glue.clone();
    let mut other = glue.clone();
    assert_eq!(caller.write_at(10, &[1, 2, 3]), 3);
    glue.revoke(GlueKey::OWN);
    let mut expected = vec![FILL; LENGTH];
    expected[10..13].copy_from_slice(&[1, 2, 3]);
    assert_eq!(caller.len(), LENGTH as u64);
    assert_eq!(all(&caller), expected);
    // A write after the revoke reaches the copy, which every clone sees, and never the system's memory.
    assert_eq!(caller.write_at(0, &[7; 4]), 4);
    assert_eq!(other.read_array_at::<4>(0), Some([7; 4]));
    assert_eq!(all(&lent_at(address)), expected);
    // A second revoke, of another clone, keeps the copy.
    caller.clone().revoke(GlueKey::OWN);
    assert_eq!(caller.read_array_at::<4>(0), Some([7; 4]));
    assert_eq!(other.write_at(LENGTH as u64 - 1, &[9, 9]), 1);
    assert_eq!(caller.read_array_at::<1>(LENGTH as u64 - 1), Some([9]));
    assert_eq!(all(&lent_at(address)), expected);
}

#[test]
fn reads_and_writes_follow_the_owner_rules_at_the_end() {
    for revoked in [false, true] {
        let mut bytes = lent_at(block());
        let held = bytes.clone();
        if revoked {
            bytes.clone().revoke(GlueKey::OWN);
        }
        let end = LENGTH as u64;
        assert_eq!(bytes.read_array_at::<4>(end - 4), Some([FILL; 4]), "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<4>(end - 3), None, "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<0>(end), Some([]), "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<1>(end), None, "revoked {revoked}");
        let mut into = [u8::MIN; 8];
        assert_eq!(bytes.read_at(end - 3, &mut into), 3, "revoked {revoked}");
        assert_eq!(into, [FILL, FILL, FILL, 0, 0, 0, 0, 0], "revoked {revoked}");
        assert_eq!(bytes.read_at(end, &mut into), 0, "revoked {revoked}");
        assert_eq!(bytes.read_at(end + 1, &mut into), 0, "revoked {revoked}");
        assert_eq!(bytes.read_at(u64::MAX, &mut into), 0, "revoked {revoked}");
        // A write that does not fit writes nothing.
        assert!(!bytes.write_array_at(end - 1, [1, 2]), "revoked {revoked}");
        assert_eq!(held.read_array_at::<1>(end - 1), Some([FILL]), "revoked {revoked}");
        assert!(!bytes.write_array_at(u64::MAX, [1]), "revoked {revoked}");
        assert!(bytes.write_array_at(end - 2, [1, 2]), "revoked {revoked}");
        assert_eq!(held.read_array_at::<2>(end - 2), Some([1, 2]), "revoked {revoked}");
        assert_eq!(bytes.write_at(end - 1, &[3, 4, 5]), 1, "revoked {revoked}");
        assert_eq!(bytes.write_at(end, &[3]), 0, "revoked {revoked}");
        assert_eq!(bytes.write_at(end + 1, &[3]), 0, "revoked {revoked}");
        assert_eq!(held.read_array_at::<2>(end - 2), Some([1, 3]), "revoked {revoked}");
    }
}

#[test]
fn copy_from_moves_as_many_as_both_views_hold() {
    let source = lent_at(block());
    let mut source_writer = source.clone();
    let end = LENGTH as u64;
    assert_eq!(source_writer.write_at(0, &[1, 2, 3, 4, 5, 6, 7, 8]), 8);
    assert_eq!(source_writer.write_at(end - 3, &[9, 10, 11]), 3);
    let mut target = lent_at(block());
    // Cut by the target's room, then by the source's.
    assert_eq!(target.copy_from(end - 2, &source, 0, 5), 2);
    assert_eq!(target.read_array_at::<2>(end - 2), Some([1, 2]));
    assert_eq!(target.copy_from(0, &source, end - 3, 5), 3);
    assert_eq!(target.read_array_at::<4>(0), Some([9, 10, 11, FILL]));
    assert_eq!(target.copy_from(4, &source, 2, 3), 3);
    assert_eq!(target.read_array_at::<4>(3), Some([FILL, 3, 4, 5]));
    assert_eq!(target.copy_from(end + 1, &source, 0, 5), 0);
    assert_eq!(target.copy_from(0, &source, end + 1, 5), 0);
    // Between clones of one block, overlapping: as if every byte were read before any is written.
    let mut same = source.clone();
    assert_eq!(same.copy_from(2, &source, 0, 4), 4);
    assert_eq!(source.read_array_at::<8>(0), Some([1, 2, 1, 2, 3, 4, 7, 8]));
}

#[test]
fn a_shadow_keeps_what_was_filled_and_goes_back_to_the_pool_only_at_unmap() {
    let mut shadow = Shadow::allocate(LENGTH).expect("a small block");
    assert_eq!(shadow.length(), LENGTH);
    assert_eq!(shadow.fill(&[FILL; LENGTH + 1]), LENGTH);
    assert_eq!(shadow.contents(), Some(vec![FILL; LENGTH]));
    let address = shadow.address();
    shadow.give_back();
    let again = Shadow::allocate(LENGTH).expect("a small block");
    assert_eq!(again.address(), address, "a block given back at Unmap comes back from the pool");
    drop(again);
    let abandoned = super::ABANDONED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|block| block.address == address);
    assert!(abandoned, "a block dropped while lent waits among the abandoned, out of the pool");
    assert!(Shadow::allocate(usize::MAX).is_none());
}

#[test]
fn a_shadow_fills_from_one_read_and_empties_by_one_write_of_its_own_length() {
    // A length that is no size class, so that the block holds more than is lent.
    let mut shadow = Shadow::allocate(LENGTH - 1).expect("a small block");
    shadow.clear();
    let source = lent_at(block());
    let mut writer = source.clone();
    assert_eq!(writer.write_at(0, &[1, 2, 3]), 3);
    shadow.fill_from(&source);
    let mut expected = vec![FILL; LENGTH - 1];
    expected[..3].copy_from_slice(&[1, 2, 3]);
    assert_eq!(shadow.contents(), Some(expected.clone()));
    let mut target = lent_at(block());
    shadow.empty_into(&mut target);
    expected.push(FILL);
    assert_eq!(all(&target), expected);
    shadow.clear();
    assert_eq!(shadow.contents(), Some(vec![u8::MIN; LENGTH - 1]));
    shadow.give_back();
}
