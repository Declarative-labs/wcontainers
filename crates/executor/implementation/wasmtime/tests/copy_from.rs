//! Copies between borrowed views of one guest memory near the end of window 0, each stating the count and every byte.

use std::ops::Range;

use wcontainers_executor::Executor;
use wcontainers_executor::memory_space::MemorySpace;
use wcontainers_executor_wasmtime::{WasmtimeExecutor, WasmtimeTranslatorConfig};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The bytes of address one window holds.
const WINDOW: u64 = 1 << u32::BITS;
/// The bytes each view holds.
const VIEW_LENGTH: usize = 64;
/// How far apart the starts of two overlapping views lie, and how far into a view a copy starts.
const SHIFT: usize = 16;
/// Where a view that overlaps no other starts.
const DISJOINT: usize = 2 * VIEW_LENGTH;
/// The bytes the tests number and read back.
const NUMBERED: usize = DISJOINT + VIEW_LENGTH;
/// The address of the first numbered byte: half a view below the end of window 0, so the first views hold two parts.
const BASE: u64 = WINDOW - (VIEW_LENGTH / 2) as u64;

/// The byte a test starts with at an index of the numbered bytes: its low byte.
fn numbered(index: usize) -> u8 {
    index.to_le_bytes()[usize::MIN]
}

/// Returns an index as a view offset.
fn offset_of(index: usize) -> u64 {
    u64::try_from(index).expect("an index fits an offset")
}

/// The addresses of indexes of the numbered bytes.
fn addresses(indexes: Range<usize>) -> Range<u64> {
    BASE + offset_of(indexes.start)..BASE + offset_of(indexes.end)
}

/// The numbered bytes after `count` moved from index `from` to index `to`, every byte read before any is written.
fn moved(to: usize, from: usize, count: usize) -> Vec<u8> {
    (usize::MIN..NUMBERED)
        .map(|index| {
            if (to..to + count).contains(&index) {
                numbered(index - to + from)
            } else {
                numbered(index)
            }
        })
        .collect()
}

/// Copies from a view of the source indexes into a view of the destination indexes of a new guest memory's numbered
/// bytes, and returns the count and the numbered bytes after it.
fn copies(
    destination: Range<usize>,
    offset: u64,
    source: Range<usize>,
    source_offset: u64,
    length: usize,
) -> (usize, Vec<u8>) {
    let (memory, _) = WasmtimeExecutor::new(WasmtimeTranslatorConfig::default())
        .create_guest_memory()
        .expect("a space");
    let numbers: Vec<u8> = (usize::MIN..NUMBERED).map(numbered).collect();
    let mut all = memory
        .borrow(addresses(usize::MIN..NUMBERED))
        .expect("the numbered addresses");
    assert_eq!(all.write(&numbers), NUMBERED);
    let mut to = memory
        .borrow(addresses(destination))
        .expect("the destination's addresses");
    let from = memory
        .borrow(addresses(source))
        .expect("the source's addresses");
    let count = to.copy_from(offset, &from, source_offset, length);
    let mut after = vec![u8::MIN; NUMBERED];
    assert_eq!(all.read(&mut after), NUMBERED);
    (count, after)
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
