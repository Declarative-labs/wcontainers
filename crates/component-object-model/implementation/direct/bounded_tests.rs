//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The bounded view: every request at, across and past the end of the bytes, against a view under it that fails the
//! test on any request its requirement rules out, and against the owner's pointer view with guard bytes past its end.

use core::cell::RefCell;

use vstd::prelude::Ghost;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

use super::{BoundedBytes, inside};

/// How long the bytes under test are.
const SIDE: usize = 8;
/// What every byte of a buffer or a target holds before a request.
const BEFORE: u8 = 0xa5;
/// What the guard bytes past the end of a pointer view hold.
const GUARD: u8 = 0x3c;
/// How many guard bytes follow a pointer view.
const GUARDS: usize = 8;

/// Bytes whose every request must keep the owner's requirement: one that reaches past the end, an empty one at an offset
/// past the end included, fails the test.
struct Strict(RefCell<Vec<u8>>);

impl Strict {
    fn holding(bytes: &[u8]) -> BoundedBytes<Strict> {
        BoundedBytes::new(Strict(RefCell::new(bytes.to_vec())))
    }

    /// Fails the test unless `count` bytes from `offset` lie inside, and returns where they start.
    fn kept(&self, offset: u64, count: usize) -> usize {
        let length = self.0.borrow().len();
        let start = usize::try_from(offset).expect("an offset the requirement allows");
        assert!(
            start.checked_add(count).is_some_and(|end| end <= length),
            "{count} bytes at {offset} asked of {length}"
        );
        start
    }
}

impl VolatileBytes for Strict {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.borrow().len() as u64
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

    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let start = self.kept(offset, into.len());
        into.copy_from_slice(&self.0.borrow()[start..start + into.len()]);
    }
}

impl VolatileBytesMut for Strict {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let start = self.kept(offset, bytes.len());
        self.0.borrow_mut()[start..start + bytes.len()].copy_from_slice(bytes);
    }

    fn copy_from(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Strict,
        source_offset: u64,
        length: usize,
    ) {
        let from = source.kept(source_offset, length);
        let moved = source.0.borrow()[from..from + length].to_vec();
        self.write_at(memory_writer, offset, &moved);
    }
}

/// The bytes 1, 2, .. `SIDE`.
fn numbered() -> Vec<u8> {
    (1..=SIDE)
        .map(|n| u8::try_from(n).unwrap_or(u8::MAX))
        .collect()
}

/// Offsets at, inside, at the end of and past the bytes.
const OFFSETS: [u64; 7] = [0, 1, 5, 7, 8, 9, u64::MAX];
/// Lengths asked: none, one, some, all, more than all, and the most.
const LENGTHS: [usize; 6] = [0, 1, 3, 8, 9, usize::MAX];

/// The positions of the bytes a request of `wanted` bytes from `offset` reaches that lie inside `SIDE` bytes, counted one
/// by one with no shortcut.
fn positions(offset: u64, wanted: usize) -> Vec<usize> {
    (0..wanted.min(2 * SIDE))
        .filter_map(|step| offset.checked_add(step as u64))
        .filter(|at| *at < SIDE as u64)
        .map(|at| at as usize)
        .collect()
}

#[test]
fn inside_counts_the_bytes_of_a_request_that_lie_inside() {
    for offset in OFFSETS {
        for wanted in LENGTHS {
            assert_eq!(
                inside(SIDE as u64, offset, wanted),
                positions(offset, wanted).len(),
                "{wanted} bytes at {offset}"
            );
        }
    }
    assert_eq!(inside(u64::MAX, 0, usize::MAX), usize::MAX);
}

/// A buffer read takes the bytes inside into the buffer's start and leaves the rest of it as it was.
#[test]
fn a_read_takes_the_bytes_inside_and_leaves_the_rest_of_the_buffer() {
    let mut writer = MemoryWriter::new();
    let bytes = Strict::holding(&numbered());
    for offset in OFFSETS {
        for wanted in [0, 1, 3, 8, 9, 20] {
            let mut into = vec![BEFORE; wanted];
            bytes.read_at(&mut writer, offset, &mut into);
            let mut expected = vec![BEFORE; wanted];
            for (step, at) in positions(offset, wanted).into_iter().enumerate() {
                expected[step] = numbered()[at];
            }
            assert_eq!(into, expected, "read_at({offset}) of {wanted}");
        }
    }
    let mut whole = [BEFORE; SIDE + 1];
    bytes.read(&mut writer, &mut whole);
    assert_eq!(whole[..SIDE], numbered()[..]);
    assert_eq!(whole[SIDE], BEFORE);
}

/// An array read gives the bytes inside and zero for each byte outside.
#[test]
fn an_array_read_gives_zero_for_each_byte_outside() {
    let mut writer = MemoryWriter::new();
    let bytes = Strict::holding(&numbered());
    assert_eq!(bytes.read_array_at::<3>(&mut writer, 2), [3, 4, 5]);
    assert_eq!(bytes.read_array_at::<3>(&mut writer, 6), [7, 8, 0]);
    assert_eq!(bytes.read_array_at::<2>(&mut writer, 8), [0, 0]);
    assert_eq!(bytes.read_array_at::<2>(&mut writer, u64::MAX), [0, 0]);
}

/// A write keeps the bytes that land inside and none of the others.
#[test]
fn a_write_keeps_the_bytes_that_land_inside() {
    let mut writer = MemoryWriter::new();
    for offset in OFFSETS {
        for wanted in [0, 1, 3, 8, 9, 20] {
            let mut bytes = Strict::holding(&[BEFORE; SIDE]);
            let written: Vec<u8> = numbered().into_iter().cycle().take(wanted).collect();
            bytes.write_at(&mut writer, offset, &written);
            let mut expected = vec![BEFORE; SIDE];
            for (step, at) in positions(offset, wanted).into_iter().enumerate() {
                expected[at] = written[step];
            }
            assert_eq!(
                *bytes.0.0.borrow(),
                expected,
                "write_at({offset}) of {wanted}"
            );
        }
    }
    let mut bytes = Strict::holding(&[BEFORE; SIDE]);
    bytes.write_array_at(&mut writer, 6, [1, 2, 3]);
    bytes.write(&mut writer, &[9; SIDE + 2]);
    assert_eq!(*bytes.0.0.borrow(), vec![9; SIDE]);
    bytes.write_array_at(&mut writer, 7, [1, 2, 3]);
    assert_eq!(bytes.0.0.borrow()[SIDE - 1], 1);
}

/// A copy moves as many bytes as the ask and both views hold from their offsets, and changes nothing else.
#[test]
fn a_copy_moves_as_many_bytes_as_the_ask_and_both_views_hold() {
    let mut writer = MemoryWriter::new();
    for offset in OFFSETS {
        for source_offset in OFFSETS {
            for length in LENGTHS {
                let source = Strict::holding(&numbered());
                let mut target = Strict::holding(&[BEFORE; SIDE]);
                target.copy_from(&mut writer, offset, &source, source_offset, length);
                let (to, from) = (positions(offset, length), positions(source_offset, length));
                let mut expected = vec![BEFORE; SIDE];
                for (at, read) in to.iter().zip(from.iter()) {
                    expected[*at] = numbered()[*read];
                }
                assert_eq!(
                    *target.0.0.borrow(),
                    expected,
                    "copy_from({offset}, {source_offset}, {length})"
                );
                assert_eq!(
                    *source.0.0.borrow(),
                    numbered(),
                    "the source after copy_from({offset}, {source_offset}, {length})"
                );
            }
        }
    }
}

/// A pointer view over the first `SIDE` bytes of a block of ours, given up for the test's life, whose `GUARDS` bytes
/// after them hold `GUARD`; and the block's address.
fn guarded() -> (BoundedBytes<PointerBytes>, usize) {
    let mut held = vec![BEFORE; SIDE];
    held.extend([GUARD; GUARDS]);
    let block = Box::into_raw(held.into_boxed_slice()).cast::<u8>();
    #[expect(unsafe_code, reason = "the test's own block")]
    // SAFETY: `Box::into_raw` gave up the block, which is never freed and over which no reference is formed while the
    // view lives, so its first `SIDE` bytes are readable and writable from any thread for life.
    let config = unsafe { PointerAndLength::new(block, SIDE, Ghost::assume_new()) };
    (
        BoundedBytes::new(PointerBytes::new(config, &mut MemoryWriter::new())),
        block.expose_provenance(),
    )
}

/// The bytes of the block at `address` past the view's end.
fn guards(address: usize) -> Vec<u8> {
    let mut held = [u8::MIN; GUARDS];
    #[expect(unsafe_code, reason = "the test's own block")]
    // SAFETY: the block of `guarded` is `SIDE + GUARDS` bytes and never freed; the view writes only its first `SIDE`.
    let read = unsafe {
        crate::read_bytes(
            core::ptr::with_exposed_provenance::<u8>(address + SIDE),
            &mut held,
        )
    };
    assert!(read);
    held.to_vec()
}

/// No request of any offset and length reaches the bytes past a pointer view's end, which a pointer view itself does
/// not check in a release build.
#[test]
fn no_request_through_a_pointer_view_reaches_past_its_end() {
    let mut writer = MemoryWriter::new();
    let (mut view, address) = guarded();
    let (mut other, _) = guarded();
    assert_eq!(view.len(), SIDE as u64, "the length of the view under it");
    for offset in OFFSETS {
        for wanted in [0, 1, 3, 8, 9, 20] {
            view.write_at(&mut writer, offset, &vec![0x11; wanted]);
            let mut into = vec![BEFORE; wanted];
            view.read_at(&mut writer, offset, &mut into);
            view.copy_from(&mut writer, offset, &other, 0, wanted);
            other.copy_from(&mut writer, 0, &view, offset, wanted);
        }
    }
    view.write_array_at(&mut writer, SIDE as u64 - 1, [0x22; 4]);
    assert_eq!(
        view.read_array_at::<4>(&mut writer, SIDE as u64 - 1),
        [0x22, 0, 0, 0]
    );
    assert_eq!(guards(address), vec![GUARD; GUARDS]);
}
