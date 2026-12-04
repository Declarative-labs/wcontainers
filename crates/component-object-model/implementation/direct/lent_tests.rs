//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue's lent memory before and after a revoke, and the serving glue's shadows.

use core::cell::RefCell;

use wcontainers_volatile_bytes::{StandaloneVolatileBytes, VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

use super::{ForeignLent, Shadow};
use crate::key::GlueKey;

const LENGTH: usize = 256;
const FILL: u8 = 0x5a;

/// Lent memory over a block of ours given up for the test's life.
fn lent() -> ForeignLent {
    lent_holding(&[FILL; LENGTH])
}

/// Lent memory over a block of ours, given up for the test's life, that holds `bytes`.
fn lent_holding(bytes: &[u8]) -> ForeignLent {
    let block = Box::into_raw(bytes.to_vec().into_boxed_slice()).cast::<u8>();
    #[expect(
        unsafe_code,
        reason = "the test's own block, standing for memory the system lends"
    )]
    // SAFETY: `Box::into_raw` gave up the block, which is never freed, so it is readable and writable for life.
    unsafe {
        ForeignLent::new(block.expose_provenance(), bytes.len(), Vec::new())
    }
}

/// A view of the pointer kind over a block of ours, given up for the test's life, that holds `bytes`.
fn pointer_holding(bytes: &[u8]) -> PointerBytes {
    let block = Box::into_raw(bytes.to_vec().into_boxed_slice()).cast::<u8>();
    #[expect(unsafe_code, reason = "the test's own block")]
    // SAFETY: `Box::into_raw` gave up the block, which is never freed and over which no reference is formed again, so
    // it is readable and writable from any thread for life.
    let config = unsafe { PointerAndLength::new(block, bytes.len()) };
    PointerBytes::new(config)
}

/// How long both views of a copy are.
const SIDE: usize = 32;
/// What every byte of a copy's target holds before it.
const BEFORE: u8 = 0xa5;

/// Copies, each as (target offset, source offset, length asked, the count `copy_from` documents: the shorter of the
/// ask, the source's bytes from its offset and the target's from its).
const COPIES: &[(u64, u64, usize, usize)] = &[
    (2, 3, 4, 4),
    (7, 9, 20, 20),
    (0, 30, 8, 2),
    (31, 0, 8, 1),
    (5, 32, 4, 0),
    (32, 0, 4, 0),
    (0, u64::MAX, 4, 0),
    (u64::MAX, 0, 4, 0),
    (1, 1, 0, 0),
    (0, 0, usize::MAX, 32),
];

/// Runs every copy of `COPIES` on views `make` gives: the count is the documented one, the target holds the source's
/// bytes there and its own everywhere else, and the source is unchanged.
fn copies_as_documented<B: VolatileBytesMut>(make: impl Fn(&[u8]) -> B) {
    let numbered: Vec<u8> = (1..=SIDE)
        .map(|n| u8::try_from(n).unwrap_or(u8::MAX))
        .collect();
    for &(offset, source_offset, length, count) in COPIES {
        let source = make(&numbered);
        let mut target = make(&[BEFORE; SIDE]);
        assert_eq!(
            target.copy_from(offset, &source, source_offset, length),
            count,
            "copy_from({offset}, {source_offset}, {length})"
        );
        let mut expected = vec![BEFORE; SIDE];
        if count > 0 {
            let (at, from) = (offset as usize, source_offset as usize);
            expected[at..at + count].copy_from_slice(&numbered[from..from + count]);
        }
        let (mut held, mut kept) = (vec![0; SIDE], vec![0; SIDE]);
        assert_eq!(
            (target.read(&mut held), source.read(&mut kept)),
            (SIDE, SIDE)
        );
        assert_eq!(
            held, expected,
            "the target after copy_from({offset}, {source_offset}, {length})"
        );
        assert_eq!(
            kept, numbered,
            "the source after copy_from({offset}, {source_offset}, {length})"
        );
    }
}

#[test]
fn lent_memory_copies_as_many_bytes_as_the_ask_and_both_views_hold() {
    copies_as_documented(lent_holding);
}

/// A clone shares the view: a copy from it reads before it writes, so no lock is held while the other is taken.
#[test]
fn lent_memory_copies_from_its_own_clone() {
    let mut memory = lent_holding(&[1, 2, 3, 4, 5]);
    let clone = memory.clone();
    assert_eq!(memory.copy_from(1, &clone, 0, 3), 3);
    assert_eq!(clone.read_array_at::<5>(0), Some([1, 1, 2, 3, 5]));
}

/// A revoked view copies as many as both hold, reading zeros and keeping nothing.
#[test]
fn revoked_memory_copies_zeros_and_keeps_nothing() {
    let source = lent_holding(&[1, 2, 3, 4]);
    let mut target = lent_holding(&[9; 4]);
    source.revoke(GlueKey::OWN);
    assert_eq!(target.copy_from(1, &source, 0, 8), 3);
    assert_eq!(target.read_array_at::<4>(0), Some([9, 0, 0, 0]));
    target.revoke(GlueKey::OWN);
    assert_eq!(target.copy_from(0, &source, 2, 8), 2);
    assert_eq!(target.read_array_at::<4>(0), Some([0; 4]));
}

#[test]
fn pointer_bytes_copy_as_many_bytes_as_the_ask_and_both_views_hold() {
    copies_as_documented(pointer_holding);
}

#[test]
fn a_borrowed_slice_copies_as_many_bytes_as_the_ask_and_both_views_hold() {
    copies_as_documented(|bytes: &[u8]| RefCell::new(Box::leak(bytes.to_vec().into_boxed_slice())));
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
