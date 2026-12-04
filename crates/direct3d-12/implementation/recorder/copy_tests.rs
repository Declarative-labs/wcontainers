//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! `copy_from` of the bytes this crate lends, against the count and the bytes the owner's `VolatileBytesMut` documents.

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::RecordedBytes;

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

/// Bytes of this crate's kind that hold `bytes`.
fn make(bytes: &[u8]) -> RecordedBytes {
    RecordedBytes(std::sync::Arc::new(std::sync::Mutex::new(bytes.to_vec())))
}

/// Every copy of `COPIES`: the count is the documented one, the target holds the source's bytes there and its own
/// everywhere else, and the source is unchanged.
#[test]
fn a_copy_moves_as_many_bytes_as_the_ask_and_both_views_hold() {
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
