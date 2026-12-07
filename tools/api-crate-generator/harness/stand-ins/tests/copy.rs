//! `copy_from` of the front's mapped bytes: inside both views the bytes the owner's `VolatileBytesMut` documents, and
//! past an end, which its requirement rules out, the bytes inside both, as the front's bytes document.

use wcontainers_direct3d_11_direct_harness::front::FrontMapped;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// How long both views of a copy are.
const SIDE: usize = 32;
/// What every byte of a copy's target holds before it.
const BEFORE: u8 = 0xa5;

/// Copies, each as (target offset, source offset, length asked, how many bytes move: the shorter of the ask, the
/// source's bytes from its offset and the target's from its).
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

/// The front's mapped bytes that hold `bytes`.
fn make(bytes: &[u8]) -> FrontMapped {
    FrontMapped::holding(bytes)
}

/// Every copy of `COPIES`: the target holds the source's bytes there and its own
/// everywhere else, and the source is unchanged.
#[test]
fn a_copy_moves_as_many_bytes_as_the_ask_and_both_views_hold() {
    let numbered: Vec<u8> = (1..=SIDE).map(|n| u8::try_from(n).unwrap_or(u8::MAX)).collect();
    for &(offset, source_offset, length, count) in COPIES {
        let source = make(&numbered);
        let mut target = make(&[BEFORE; SIDE]);
        target.copy_from(offset, &source, source_offset, length);
        let mut expected = vec![BEFORE; SIDE];
        if count > 0 {
            let (at, from) = (offset as usize, source_offset as usize);
            expected[at..at + count].copy_from_slice(&numbered[from..from + count]);
        }
        let (mut held, mut kept) = (vec![0; SIDE], vec![0; SIDE]);
        target.read(&mut held);
        source.read(&mut kept);
        assert_eq!(held, expected, "the target after copy_from({offset}, {source_offset}, {length})");
        assert_eq!(kept, numbered, "the source after copy_from({offset}, {source_offset}, {length})");
    }
}
