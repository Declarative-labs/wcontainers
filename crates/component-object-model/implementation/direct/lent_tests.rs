//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue's lent memory before and after a revoke, and the serving glue's shadows.

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::{ForeignLent, Shadow};
use crate::key::GlueKey;

const LENGTH: usize = 256;
const FILL: u8 = 0x5a;

/// Lent memory over a block of ours given up for the test's life.
fn lent() -> ForeignLent {
    let block = Box::into_raw(vec![FILL; LENGTH].into_boxed_slice()).cast::<u8>();
    #[expect(
        unsafe_code,
        reason = "the test's own block, standing for memory the system lends"
    )]
    // SAFETY: `Box::into_raw` gave up the block, which is never freed, so it is readable and writable for life.
    unsafe {
        ForeignLent::new(block.expose_provenance(), LENGTH, Vec::new())
    }
}

/// Before the revoke a clone reads and writes the system's bytes; after it, the length stays, a read gives zeros as
/// long as both hold, and a write is counted and kept nowhere: the system's bytes are never reached again.
#[test]
fn revoked_memory_keeps_its_length_reads_zeros_and_keeps_no_write() {
    let mut memory = lent();
    let kept = memory.clone();
    let mut into = [0_u8; LENGTH];
    assert_eq!(memory.read(&mut into), LENGTH);
    assert!(into.iter().all(|&byte| byte == FILL));
    assert_eq!(memory.write_at(1, &[7, 8]), 2);
    assert_eq!(
        kept.read_array_at::<3>(0),
        Some([FILL, 7, 8]),
        "a clone sees the write"
    );
    assert_eq!(
        memory.read_array_at::<2>(LENGTH as u64 - 1),
        None,
        "past the end"
    );
    memory.revoke(GlueKey::OWN);
    assert_eq!(kept.len(), LENGTH as u64);
    assert_eq!(memory.length(), LENGTH);
    assert_eq!(
        kept.read_at(LENGTH as u64 - 4, &mut into),
        4,
        "as many as both hold"
    );
    assert!(
        into[..4].iter().all(|&byte| byte == 0),
        "a revoked view reads zeros"
    );
    assert_eq!(kept.read_array_at::<2>(0), Some([0, 0]));
    assert_eq!(
        kept.read_array_at::<2>(LENGTH as u64 - 1),
        None,
        "past the end, also revoked"
    );
    assert_eq!(memory.write_at(LENGTH as u64 - 3, &[1; 8]), 3);
    assert!(memory.write_array_at(0, [1_u8; 4]));
    assert!(
        !memory.write_array_at(LENGTH as u64 - 1, [1_u8; 2]),
        "past the end, also revoked"
    );
    assert_eq!(
        memory.read_array_at::<4>(0),
        Some([0; 4]),
        "no write is kept"
    );
    assert_eq!(memory.read_at(LENGTH as u64 + 1, &mut into), 0);
}

/// The shadow copies an implementation's bytes in by one read, as many as both hold (a count past the buffer read as
/// the buffer), and out by one write of every byte lent.
#[test]
fn a_shadow_fills_from_one_read_and_empties_by_one_write() {
    let mut source = lent();
    source.write_at(0, &[1, 2, 3]);
    let mut shadow = Shadow::allocate(4).expect("a small block");
    shadow.fill_from(&source);
    assert_eq!(shadow.contents(), Some(vec![1, 2, 3, FILL]));
    shadow.fill(&[9, 9]);
    let mut target = lent();
    shadow.empty_into(&mut target);
    assert_eq!(
        target.read_array_at::<5>(0),
        Some([9, 9, 3, FILL, FILL]),
        "the 4 bytes lent, not one more"
    );
    shadow.give_back();
}

#[test]
fn a_shadow_keeps_what_was_filled_and_goes_back_to_the_pool_only_at_unmap() {
    let mut shadow = Shadow::allocate(LENGTH).expect("a small block");
    assert_eq!(shadow.fill(&[FILL; LENGTH]), LENGTH);
    assert_eq!(shadow.contents(), Some(vec![FILL; LENGTH]));
    let address = shadow.address();
    shadow.give_back();
    let again = Shadow::allocate(LENGTH).expect("a small block");
    assert_eq!(
        again.address(),
        address,
        "a block given back at Unmap comes back from the pool"
    );
    drop(again);
    let other = Shadow::allocate(LENGTH).expect("a small block");
    assert_ne!(
        other.address(),
        address,
        "a block dropped while lent is never lent again"
    );
    assert!(Shadow::allocate(usize::MAX).is_none());
}

/// A discarding Map lends a block an earlier lending left full of its bytes: `clear` writes zeros over every byte lent,
/// at lengths of one byte, one under, at and over the run of zeros it writes at a time, and two runs and a byte. (The
/// block is the one given back, so it held the earlier bytes.)
#[test]
fn a_cleared_shadow_holds_zeros_in_every_byte_lent() {
    for length in [1, 4095, 4096, 4097, 8193] {
        let mut earlier = Shadow::allocate(length).expect("a small block");
        assert_eq!(earlier.fill(&vec![FILL; length]), length);
        let address = earlier.address();
        earlier.give_back();
        let mut lent = Shadow::allocate(length).expect("a small block");
        assert_eq!(
            lent.address(),
            address,
            "the earlier lending's block, holding its bytes"
        );
        assert_eq!(
            lent.contents(),
            Some(vec![FILL; length]),
            "{length}: the earlier bytes, before the clear"
        );
        lent.clear();
        assert_eq!(
            lent.contents(),
            Some(vec![0; length]),
            "{length}: every byte lent reads zero"
        );
        lent.give_back();
    }
}
