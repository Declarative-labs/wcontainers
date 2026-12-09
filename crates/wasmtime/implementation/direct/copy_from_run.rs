//! Copies into, out of and between views of one host memory, each checked against its file read through the file.
#![cfg(target_os = "linux")]

use std::fs::File;
use std::ops::Range;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;

use rustix::fs::{MemfdFlags, SealFlags};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::{DirectBytes, DirectHostMemory, DirectWasmtime};

/// The bytes each view holds.
const VIEW_LENGTH: usize = 64;
/// How far apart the starts of two overlapping views lie, and how far into a view a copy starts.
const SHIFT: usize = 16;
/// Where a view that overlaps no other starts.
const DISJOINT: usize = 2 * VIEW_LENGTH;
/// The byte the tests write and a read leaves past the end, the low byte of no file offset near the views.
const UNTOUCHED: u8 = 0x5a;
/// Rows of an offset into the view at [`DISJOINT`], the bytes asked from it and how many of them lie inside it.
///
/// Only those inside move; the offsets and counts lie below, at and past the end, apart from each other.
const PAST_THE_END: [(u64, usize, usize); 9] = [
    (u64::MIN, VIEW_LENGTH + SHIFT, VIEW_LENGTH),
    (SHIFT as u64, VIEW_LENGTH, VIEW_LENGTH - SHIFT),
    ((SHIFT + ODD) as u64, ODD, ODD),
    ((VIEW_LENGTH - ODD) as u64, SHIFT, ODD),
    (
        (VIEW_LENGTH - size_of::<u8>()) as u64,
        SHIFT,
        size_of::<u8>(),
    ),
    (VIEW_LENGTH as u64, SHIFT, usize::MIN),
    ((VIEW_LENGTH + ODD) as u64, SHIFT, usize::MIN),
    (u64::MAX, SHIFT, usize::MIN),
    (u64::MIN, usize::MIN, usize::MIN),
];
/// An odd count of bytes, apart from every other count and offset of the rows.
const ODD: usize = 3;

/// A host memory of two pages over a sealed memory file whose every byte starts as `numbered` of its offset.
struct NumberedMemory {
    file: File,
    wasmtime: DirectWasmtime,
    memory: DirectHostMemory,
}

/// The byte a file offset starts with: its low byte.
fn numbered(offset: usize) -> u8 {
    offset.to_le_bytes()[usize::MIN]
}

/// Returns an index as a view offset.
fn offset_of(index: usize) -> u64 {
    u64::try_from(index).expect("an index fits an offset")
}

impl NumberedMemory {
    fn new() -> NumberedMemory {
        let length = 2 * rustix::param::page_size();
        let file =
            rustix::fs::memfd_create("copy from", MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
                .expect("a memory file");
        let file = File::from(file);
        let numbers: Vec<u8> = (usize::MIN..length).map(numbered).collect();
        file.write_all_at(&numbers, u64::MIN)
            .expect("the file's bytes");
        rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
        let wasmtime = DirectWasmtime::default();
        let memory = wasmtime
            .new_host_memory(file.as_fd(), length, rustix::param::page_size())
            .expect("a host memory");
        NumberedMemory {
            file,
            wasmtime,
            memory,
        }
    }

    fn view(&self, offsets: Range<usize>) -> DirectBytes {
        self.wasmtime
            .host_memory_bytes(
                &self.memory,
                offset_of(offsets.start)..offset_of(offsets.end),
            )
            .expect("offsets inside the memory")
    }

    /// Every byte of the file, read through the file and not through any view.
    fn file_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![u8::MIN; 2 * rustix::param::page_size()];
        self.file
            .read_exact_at(&mut bytes, u64::MIN)
            .expect("the file's bytes");
        bytes
    }
}

/// The file after `count` bytes moved from file offset `from` to file offset `to`, every byte read before any is written.
fn moved(to: usize, from: usize, count: usize) -> Vec<u8> {
    (usize::MIN..2 * rustix::param::page_size())
        .map(|offset| {
            if (to..to + count).contains(&offset) {
                numbered(offset - to + from)
            } else {
                numbered(offset)
            }
        })
        .collect()
}

/// The file after a copy from a view of the source offsets into a view of the destination offsets.
fn copies(
    destination: Range<usize>,
    offset: u64,
    source: Range<usize>,
    source_offset: u64,
    length: usize,
) -> Vec<u8> {
    let memory = NumberedMemory::new();
    let mut to = memory.view(destination);
    let from = memory.view(source);
    to.copy_from(offset, &from, source_offset, length);
    memory.file_bytes()
}

#[test]
fn copies_between_disjoint_views() {
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        offset_of(SHIFT),
        DISJOINT..DISJOINT + VIEW_LENGTH,
        u64::MIN,
        SHIFT,
    );
    assert_eq!(copied, moved(SHIFT, DISJOINT, SHIFT));
}

#[test]
fn copies_toward_the_end_between_overlapping_views() {
    let copied = copies(
        SHIFT..SHIFT + VIEW_LENGTH,
        u64::MIN,
        usize::MIN..VIEW_LENGTH,
        u64::MIN,
        VIEW_LENGTH,
    );
    assert_eq!(copied, moved(SHIFT, usize::MIN, VIEW_LENGTH));
}

#[test]
fn copies_toward_the_start_between_overlapping_views() {
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        u64::MIN,
        SHIFT..SHIFT + VIEW_LENGTH,
        u64::MIN,
        VIEW_LENGTH,
    );
    assert_eq!(copied, moved(usize::MIN, SHIFT, VIEW_LENGTH));
}

#[test]
fn copies_inside_two_views_of_the_same_bytes() {
    let same = usize::MIN..VIEW_LENGTH;
    let left = VIEW_LENGTH - SHIFT;
    let toward_the_end = copies(
        same.clone(),
        offset_of(SHIFT),
        same.clone(),
        u64::MIN,
        VIEW_LENGTH,
    );
    assert_eq!(toward_the_end, moved(SHIFT, usize::MIN, left));
    let toward_the_start = copies(
        same.clone(),
        u64::MIN,
        same.clone(),
        offset_of(SHIFT),
        VIEW_LENGTH,
    );
    assert_eq!(toward_the_start, moved(usize::MIN, SHIFT, left));
    let onto_itself = copies(
        same.clone(),
        offset_of(SHIFT),
        same,
        offset_of(SHIFT),
        VIEW_LENGTH,
    );
    assert_eq!(onto_itself, moved(SHIFT, SHIFT, left));
}

#[test]
fn copies_only_what_the_destination_holds() {
    let start = VIEW_LENGTH - SHIFT;
    let source = DISJOINT..DISJOINT + VIEW_LENGTH;
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        offset_of(start),
        source.clone(),
        u64::MIN,
        VIEW_LENGTH,
    );
    assert_eq!(copied, moved(start, DISJOINT, SHIFT));
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        u64::MIN,
        source,
        u64::MIN,
        usize::MAX,
    );
    assert_eq!(copied, moved(usize::MIN, DISJOINT, VIEW_LENGTH));
}

#[test]
fn copies_only_what_the_source_holds() {
    let start = VIEW_LENGTH - SHIFT;
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        u64::MIN,
        DISJOINT..DISJOINT + VIEW_LENGTH,
        offset_of(start),
        VIEW_LENGTH,
    );
    assert_eq!(copied, moved(usize::MIN, DISJOINT + start, SHIFT));
}

/// A view of [`SHIFT`] bytes holds fewer than the other, so the copy stops at its end, as a source or a destination.
#[test]
fn copies_only_what_the_shorter_view_holds() {
    let (long, short) = (usize::MIN..VIEW_LENGTH, DISJOINT..DISJOINT + SHIFT);
    for (source_offset, from) in [(u64::MIN, usize::MIN), (offset_of(ODD), ODD)] {
        let copied = copies(
            long.clone(),
            u64::MIN,
            short.clone(),
            source_offset,
            VIEW_LENGTH,
        );
        assert_eq!(
            copied,
            moved(usize::MIN, DISJOINT + from, SHIFT - from),
            "from the short view at {source_offset}"
        );
        let copied = copies(
            short.clone(),
            source_offset,
            long.clone(),
            u64::MIN,
            VIEW_LENGTH,
        );
        assert_eq!(
            copied,
            moved(DISJOINT + from, usize::MIN, SHIFT - from),
            "into the short view at {source_offset}"
        );
    }
}

#[test]
fn copies_nothing_at_or_past_either_end() {
    let (destination, source) = (usize::MIN..VIEW_LENGTH, DISJOINT..DISJOINT + VIEW_LENGTH);
    let unchanged = moved(usize::MIN, usize::MIN, usize::MIN);
    let end = offset_of(VIEW_LENGTH);
    for (offset, source_offset) in [
        (end, u64::MIN),
        (u64::MIN, end),
        (end + 1, u64::MIN),
        (u64::MIN, end + 1),
        (u64::MAX, u64::MIN),
        (u64::MIN, u64::MAX),
    ] {
        let copied = copies(
            destination.clone(),
            offset,
            source.clone(),
            source_offset,
            VIEW_LENGTH,
        );
        assert_eq!(copied, unchanged, "{offset} {source_offset}");
    }
}

#[test]
fn copies_nothing_for_no_length() {
    let unchanged = moved(usize::MIN, usize::MIN, usize::MIN);
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        offset_of(SHIFT),
        DISJOINT..DISJOINT + VIEW_LENGTH,
        u64::MIN,
        usize::MIN,
    );
    assert_eq!(copied, unchanged);
    let copied = copies(
        SHIFT..SHIFT + VIEW_LENGTH,
        u64::MIN,
        usize::MIN..VIEW_LENGTH,
        u64::MIN,
        usize::MIN,
    );
    assert_eq!(copied, unchanged);
}

/// The file after `count` bytes from file offset `at` were set to [`UNTOUCHED`].
fn written(at: usize, count: usize) -> Vec<u8> {
    let mut bytes = moved(usize::MIN, usize::MIN, usize::MIN);
    bytes[at..at + count].fill(UNTOUCHED);
    bytes
}

/// Returns an offset into a view as an index of the file from the view at `start`, for an offset inside the view.
fn index_of(start: usize, offset: u64) -> usize {
    start + usize::try_from(offset).expect("an offset inside the view")
}

#[test]
fn reads_only_the_bytes_inside_a_view() {
    let memory = NumberedMemory::new();
    let view = memory.view(DISJOINT..DISJOINT + VIEW_LENGTH);
    for (offset, wanted, inside) in PAST_THE_END {
        let mut buffer = vec![UNTOUCHED; wanted];
        view.read_at(offset, &mut buffer);
        let expected: Vec<u8> = (usize::MIN..wanted)
            .map(|index| {
                if index < inside {
                    numbered(index_of(DISJOINT, offset) + index)
                } else {
                    UNTOUCHED
                }
            })
            .collect();
        assert_eq!(buffer, expected, "{wanted} bytes read at {offset}");
    }
    assert_eq!(
        memory.file_bytes(),
        written(usize::MIN, usize::MIN),
        "the file after the reads"
    );
}

#[test]
fn writes_only_the_bytes_inside_a_view() {
    for (offset, wanted, inside) in PAST_THE_END {
        let memory = NumberedMemory::new();
        let mut view = memory.view(DISJOINT..DISJOINT + VIEW_LENGTH);
        view.write_at(offset, &vec![UNTOUCHED; wanted]);
        let at = if inside == usize::MIN {
            DISJOINT
        } else {
            index_of(DISJOINT, offset)
        };
        assert_eq!(
            memory.file_bytes(),
            written(at, inside),
            "{wanted} bytes written at {offset}"
        );
    }
}

#[test]
fn reads_and_writes_by_value_only_the_bytes_inside_a_view() {
    // Each row: an offset into the view and how many of the word's bytes from it lie inside.
    for (offset, inside) in [
        ((VIEW_LENGTH - ODD) as u64, ODD),
        ((VIEW_LENGTH - size_of::<u64>()) as u64, size_of::<u64>()),
        (VIEW_LENGTH as u64, usize::MIN),
        (u64::MAX, usize::MIN),
    ] {
        let memory = NumberedMemory::new();
        let mut view = memory.view(DISJOINT..DISJOINT + VIEW_LENGTH);
        let read: [u8; size_of::<u64>()] = view.read_array_at(offset);
        let expected: Vec<u8> = (usize::MIN..size_of::<u64>())
            .map(|index| {
                if index < inside {
                    numbered(index_of(DISJOINT, offset) + index)
                } else {
                    u8::MIN
                }
            })
            .collect();
        assert_eq!(read.to_vec(), expected, "a word read at {offset}");
        view.write_array_at(offset, [UNTOUCHED; size_of::<u64>()]);
        let at = if inside == usize::MIN {
            DISJOINT
        } else {
            index_of(DISJOINT, offset)
        };
        assert_eq!(
            memory.file_bytes(),
            written(at, inside),
            "a word written at {offset}"
        );
    }
}
