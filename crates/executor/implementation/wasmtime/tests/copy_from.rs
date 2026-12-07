//! Copies into, out of and between borrowed views of one guest memory near the end of window 0, each stating every byte.

use std::ops::Range;

use wcontainers_executor::Executor;
use wcontainers_executor::memory_space::MemorySpace;
use wcontainers_executor_wasmtime::{WasmtimeExecutor, WasmtimeMemory, WasmtimeTranslatorConfig};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The bytes of address one window holds.
const WINDOW: u64 = 1 << u32::BITS;
/// The bytes each view holds.
const VIEW_LENGTH: usize = 96;
/// How far apart the starts of two overlapping views lie, and how far into a view a copy starts.
const SHIFT: usize = 24;
/// Where a view that overlaps no other starts.
const DISJOINT: usize = 2 * VIEW_LENGTH;
/// The bytes the tests number and read back.
const NUMBERED: usize = DISJOINT + VIEW_LENGTH;
/// The address of the first numbered byte: half a view below the end of window 0, so the first views hold two parts.
const BASE: u64 = WINDOW - HALF as u64;
/// The bytes of the first view in window 0, and in window 1.
const HALF: usize = VIEW_LENGTH / 2;
/// The byte the tests write, and the one a read leaves where no byte of the view lies: no index of the numbered bytes
/// within two views' length of the first has it as its low byte.
const UNTOUCHED: u8 = 0xee;
/// An odd count of bytes, apart from every other count and offset of the rows.
const ODD: usize = 3;
/// One byte.
const BYTE: usize = size_of::<u8>();
/// The bytes of a word, which the by-value reads and writes move.
const WORD: usize = size_of::<u64>();
/// Each row: an offset into the first view, how many bytes are asked from it, and how many of them lie inside the view,
/// which are the ones moved; offsets and counts below, at and past the end and the end of window 0, apart from each other.
const PAST_THE_END: [(u64, usize, usize); 12] = [
    (u64::MIN, VIEW_LENGTH + SHIFT, VIEW_LENGTH),
    (SHIFT as u64, VIEW_LENGTH, VIEW_LENGTH - SHIFT),
    ((SHIFT + ODD) as u64, ODD, ODD),
    ((HALF - ODD) as u64, SHIFT, SHIFT),
    ((HALF + ODD) as u64, SHIFT, SHIFT),
    ((HALF + ODD) as u64, VIEW_LENGTH, HALF - ODD),
    ((VIEW_LENGTH - ODD) as u64, SHIFT, ODD),
    ((VIEW_LENGTH - BYTE) as u64, SHIFT, BYTE),
    (VIEW_LENGTH as u64, SHIFT, usize::MIN),
    ((VIEW_LENGTH + ODD) as u64, SHIFT, usize::MIN),
    (u64::MAX, SHIFT, usize::MIN),
    (u64::MIN, usize::MIN, usize::MIN),
];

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

/// The numbered bytes of a new guest memory after the change.
fn changed(change: impl FnOnce(&WasmtimeMemory)) -> Vec<u8> {
    let (memory, _) = WasmtimeExecutor::new(WasmtimeTranslatorConfig::default())
        .create_guest_memory()
        .expect("a space");
    let numbers: Vec<u8> = (usize::MIN..NUMBERED).map(numbered).collect();
    let mut all = memory
        .borrow(addresses(usize::MIN..NUMBERED))
        .expect("the numbered addresses");
    assert_eq!(all.len(), NUMBERED as u64, "the bytes borrowed");
    all.write(&numbers);
    change(&memory);
    let mut after = vec![u8::MIN; NUMBERED];
    all.read(&mut after);
    after
}

/// The numbered bytes after a copy between views of a new guest memory's numbered bytes.
fn copies(
    destination: Range<usize>,
    offset: u64,
    source: Range<usize>,
    source_offset: u64,
    length: usize,
) -> Vec<u8> {
    changed(|memory| {
        let mut to = memory
            .borrow(addresses(destination))
            .expect("the destination's addresses");
        let from = memory
            .borrow(addresses(source))
            .expect("the source's addresses");
        to.copy_from(offset, &from, source_offset, length);
    })
}

/// The numbered bytes after `count` from index `at` were set to [`UNTOUCHED`].
fn written(at: usize, count: usize) -> Vec<u8> {
    let mut bytes = moved(usize::MIN, usize::MIN, usize::MIN);
    bytes[at..at + count].fill(UNTOUCHED);
    bytes
}

/// Returns an offset into the first view as an index of the numbered bytes, for an offset inside the view.
fn index_of(offset: u64) -> usize {
    usize::try_from(offset).expect("an offset inside the view")
}

/// The bytes a read of `wanted` bytes at the offset of the first view gives, `inside` of them from the view.
fn read_from_the_first_view(offset: u64, wanted: usize, inside: usize, left: u8) -> Vec<u8> {
    (usize::MIN..wanted)
        .map(|index| {
            if index < inside {
                numbered(index_of(offset) + index)
            } else {
                left
            }
        })
        .collect()
}

#[test]
fn reads_only_the_bytes_inside_a_view() {
    let after = changed(|memory| {
        let view = memory
            .borrow(addresses(usize::MIN..VIEW_LENGTH))
            .expect("the first view's addresses");
        for (offset, wanted, inside) in PAST_THE_END {
            let mut buffer = vec![UNTOUCHED; wanted];
            view.read_at(offset, &mut buffer);
            assert_eq!(
                buffer,
                read_from_the_first_view(offset, wanted, inside, UNTOUCHED),
                "{wanted} bytes read at {offset}"
            );
        }
    });
    assert_eq!(
        after,
        written(usize::MIN, usize::MIN),
        "the bytes after the reads"
    );
}

#[test]
fn writes_only_the_bytes_inside_a_view() {
    for (offset, wanted, inside) in PAST_THE_END {
        let after = changed(|memory| {
            let mut view = memory
                .borrow(addresses(usize::MIN..VIEW_LENGTH))
                .expect("the first view's addresses");
            view.write_at(offset, &vec![UNTOUCHED; wanted]);
        });
        let at = if inside == usize::MIN {
            usize::MIN
        } else {
            index_of(offset)
        };
        assert_eq!(
            after,
            written(at, inside),
            "{wanted} bytes written at {offset}"
        );
    }
}

#[test]
fn reads_and_writes_by_value_only_the_bytes_inside_a_view() {
    // Each row: an offset into the first view and how many of the word's bytes from it lie inside.
    for (offset, inside) in [
        ((HALF - ODD) as u64, WORD),
        ((VIEW_LENGTH - ODD) as u64, ODD),
        ((VIEW_LENGTH - WORD) as u64, WORD),
        (VIEW_LENGTH as u64, usize::MIN),
        (u64::MAX, usize::MIN),
    ] {
        let after = changed(|memory| {
            let mut view = memory
                .borrow(addresses(usize::MIN..VIEW_LENGTH))
                .expect("the first view's addresses");
            let read: [u8; WORD] = view.read_array_at(offset);
            assert_eq!(
                read.to_vec(),
                read_from_the_first_view(offset, WORD, inside, u8::MIN),
                "a word read at {offset}"
            );
            view.write_array_at(offset, [UNTOUCHED; WORD]);
        });
        let at = if inside == usize::MIN {
            usize::MIN
        } else {
            index_of(offset)
        };
        assert_eq!(after, written(at, inside), "a word written at {offset}");
    }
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
