//! Copies between views of one host memory, each checked against its memory file read through the file itself.
#![cfg(target_os = "linux")]

use std::fs::File;
use std::ops::Range;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;

use rustix::fs::{MemfdFlags, SealFlags};
use wcontainers_volatile_bytes::VolatileBytesMut;
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::{DirectBytes, DirectHostMemory, DirectWasmtime};

/// The bytes each view holds.
const VIEW_LENGTH: usize = 64;
/// How far apart the starts of two overlapping views lie, and how far into a view a copy starts.
const SHIFT: usize = 16;
/// Where a view that overlaps no other starts.
const DISJOINT: usize = 2 * VIEW_LENGTH;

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

/// Copies from a view of the source offsets into a view of the destination offsets, and returns the count and the file.
fn copies(
    destination: Range<usize>,
    offset: u64,
    source: Range<usize>,
    source_offset: u64,
    length: usize,
) -> (usize, Vec<u8>) {
    let memory = NumberedMemory::new();
    let mut to = memory.view(destination);
    let from = memory.view(source);
    let count = to.copy_from(offset, &from, source_offset, length);
    (count, memory.file_bytes())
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
    assert_eq!(copied, (SHIFT, moved(SHIFT, DISJOINT, SHIFT)));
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
    assert_eq!(copied, (VIEW_LENGTH, moved(SHIFT, usize::MIN, VIEW_LENGTH)));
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
    assert_eq!(copied, (VIEW_LENGTH, moved(usize::MIN, SHIFT, VIEW_LENGTH)));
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
    assert_eq!(toward_the_end, (left, moved(SHIFT, usize::MIN, left)));
    let toward_the_start = copies(
        same.clone(),
        u64::MIN,
        same.clone(),
        offset_of(SHIFT),
        VIEW_LENGTH,
    );
    assert_eq!(toward_the_start, (left, moved(usize::MIN, SHIFT, left)));
    let onto_itself = copies(
        same.clone(),
        offset_of(SHIFT),
        same,
        offset_of(SHIFT),
        VIEW_LENGTH,
    );
    assert_eq!(onto_itself, (left, moved(SHIFT, SHIFT, left)));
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
    assert_eq!(copied, (SHIFT, moved(start, DISJOINT, SHIFT)));
    let copied = copies(
        usize::MIN..VIEW_LENGTH,
        u64::MIN,
        source,
        u64::MIN,
        usize::MAX,
    );
    assert_eq!(
        copied,
        (VIEW_LENGTH, moved(usize::MIN, DISJOINT, VIEW_LENGTH))
    );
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
    assert_eq!(copied, (SHIFT, moved(usize::MIN, DISJOINT + start, SHIFT)));
}

#[test]
fn copies_nothing_at_or_past_either_end() {
    let (destination, source) = (usize::MIN..VIEW_LENGTH, DISJOINT..DISJOINT + VIEW_LENGTH);
    let unchanged = (usize::MIN, moved(usize::MIN, usize::MIN, usize::MIN));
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
    let unchanged = (usize::MIN, moved(usize::MIN, usize::MIN, usize::MIN));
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
