//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The bytes this crate lends, each method: inside, what the owner's `VolatileBytes` and `VolatileBytesMut` document;
//! past an end, which their requirements rule out, the bytes inside only, as the crate's bytes document (a buffer read
//! leaves the rest of the buffer, an array read gives zero for each byte outside, a write or a copy keeps the bytes that
//! land inside). Every expected value is worked out byte by byte here, sharing no code with the bytes.

use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::RecordedBytes;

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
    (28, 0, 4, 4),
    (29, 0, 4, 3),
    (0, 28, 4, 4),
    (0, 29, 4, 3),
    (0, 31, 4, 1),
    (5, 32, 4, 0),
    (32, 0, 4, 0),
    (0, u64::MAX, 4, 0),
    (u64::MAX, 0, 4, 0),
    (1, 1, 0, 0),
    (0, 0, usize::MAX, 32),
];

/// Reads and writes, each as (offset, length): inside, across the end, at it, past it, and at the last offset there is;
/// and of 4 bytes ending at the end, one past it and three past it, so that all, all but one and one of them land inside.
const ASKS: &[(u64, usize)] = &[
    (0, 4),
    (5, 8),
    (28, 8),
    (31, 1),
    (32, 4),
    (40, 4),
    (u64::MAX, 4),
    (3, 0),
    (0, 32),
    (28, 4),
    (29, 4),
    (31, 4),
];

/// The bytes 1, 2, ... `SIDE`.
fn numbered() -> Vec<u8> {
    (1..=SIDE)
        .map(|n| u8::try_from(n).unwrap_or(u8::MAX))
        .collect()
}

/// The place of byte `at` of an ask at `offset` in bytes `SIDE` long, if it lies inside.
fn place(offset: u64, at: usize) -> Option<usize> {
    usize::try_from(offset)
        .ok()
        .and_then(|offset| offset.checked_add(at))
        .filter(|place| *place < SIDE)
}

/// Bytes of this crate's kind that hold `bytes`.
fn make(bytes: &[u8]) -> RecordedBytes {
    RecordedBytes(std::sync::Arc::new(std::sync::Mutex::new(bytes.to_vec())))
}

/// Every copy of `COPIES`: the target holds the source's bytes there and its own everywhere else, and the source is
/// unchanged.
#[test]
fn a_copy_moves_as_many_bytes_as_the_ask_and_both_views_hold() {
    let mut writer = MemoryWriter::new();
    let numbered = numbered();
    for &(offset, source_offset, length, count) in COPIES {
        let source = make(&numbered);
        let mut target = make(&[BEFORE; SIDE]);
        target.copy_from(&mut writer, offset, &source, source_offset, length);
        let mut expected = vec![BEFORE; SIDE];
        if count > 0 {
            let (at, from) = (offset as usize, source_offset as usize);
            expected[at..at + count].copy_from_slice(&numbered[from..from + count]);
        }
        let (mut held, mut kept) = (vec![0; SIDE], vec![0; SIDE]);
        target.read(&mut writer, &mut held);
        source.read(&mut writer, &mut kept);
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

/// `len`: as many bytes as are held.
#[test]
fn the_length_is_the_bytes_held() {
    assert_eq!(
        make(&numbered()).len(),
        u64::try_from(SIDE).unwrap_or(u64::MAX)
    );
    assert_eq!(make(&[]).len(), u64::MIN);
}

/// Every read of `ASKS` into a buffer of `BEFORE`: each byte of the buffer whose place lies inside holds the byte there;
/// every other keeps `BEFORE`.
#[test]
fn a_read_takes_the_bytes_inside_and_leaves_the_rest_of_the_buffer() {
    let mut writer = MemoryWriter::new();
    let numbered = numbered();
    let bytes = make(&numbered);
    for &(offset, length) in ASKS {
        let mut into = vec![BEFORE; length];
        bytes.read_at(&mut writer, offset, &mut into);
        let expected: Vec<u8> = (0..length)
            .map(|at| place(offset, at).map_or(BEFORE, |place| numbered[place]))
            .collect();
        assert_eq!(into, expected, "read_at({offset}) of {length} bytes");
    }
}

/// An array read at each offset of `ASKS`: the byte there where it lies inside, zero where it does not.
#[test]
fn an_array_read_gives_zero_for_each_byte_outside() {
    let mut writer = MemoryWriter::new();
    let numbered = numbered();
    let bytes = make(&numbered);
    for &(offset, _) in ASKS {
        let got: [u8; 4] = bytes.read_array_at(&mut writer, offset);
        let expected: Vec<u8> = (0..got.len())
            .map(|at| place(offset, at).map_or(u8::MIN, |place| numbered[place]))
            .collect();
        assert_eq!(got.to_vec(), expected, "read_array_at({offset})");
    }
}

/// Every write of `ASKS` of numbered bytes onto bytes of `BEFORE`: each byte written whose place lies inside lands
/// there; every other byte held keeps `BEFORE`.
#[test]
fn a_write_keeps_the_bytes_that_land_inside() {
    let mut writer = MemoryWriter::new();
    let numbered = numbered();
    for &(offset, length) in ASKS {
        let mut bytes = make(&[BEFORE; SIDE]);
        bytes.write_at(&mut writer, offset, &numbered[..length]);
        let mut expected = vec![BEFORE; SIDE];
        for (at, byte) in numbered[..length].iter().enumerate() {
            if let Some(place) = place(offset, at) {
                expected[place] = *byte;
            }
        }
        let mut held = vec![0; SIDE];
        bytes.read(&mut writer, &mut held);
        assert_eq!(held, expected, "write_at({offset}) of {length} bytes");
    }
}

/// An array write at each offset of `ASKS`: as `a_write_keeps_the_bytes_that_land_inside`.
#[test]
fn an_array_write_keeps_the_bytes_that_land_inside() {
    let mut writer = MemoryWriter::new();
    let written = [0x11, 0x22, 0x33, 0x44];
    for &(offset, _) in ASKS {
        let mut bytes = make(&[BEFORE; SIDE]);
        bytes.write_array_at(&mut writer, offset, written);
        let mut expected = vec![BEFORE; SIDE];
        for (at, byte) in written.iter().enumerate() {
            if let Some(place) = place(offset, at) {
                expected[place] = *byte;
            }
        }
        let mut held = vec![0; SIDE];
        bytes.read(&mut writer, &mut held);
        assert_eq!(held, expected, "write_array_at({offset})");
    }
}
