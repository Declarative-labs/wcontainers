//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue's lent memory before and after a revoke, and the serving glue's shadows.

use core::cell::RefCell;

use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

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

/// How long both views of a copy are.
const SIDE: usize = 32;
/// What every byte of a copy's target holds before it.
const BEFORE: u8 = 0xa5;

/// Copies, each as (target offset, source offset, length asked, how many bytes move: the shorter of the ask, the
/// source's bytes from its offset and the target's from its, as `BoundedBytes` documents for a request past the end).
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

/// Every copy of `COPIES` between lent memory: the target holds the source's bytes there and its own everywhere else,
/// and the source is unchanged.
#[test]
fn lent_memory_copies_as_many_bytes_as_the_ask_and_both_views_hold() {
    let mut writer = MemoryWriter::new();
    let numbered: Vec<u8> = (1..=SIDE)
        .map(|n| u8::try_from(n).unwrap_or(u8::MAX))
        .collect();
    for &(offset, source_offset, length, count) in COPIES {
        let source = lent_holding(&numbered);
        let mut target = lent_holding(&[BEFORE; SIDE]);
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

/// A clone shares the view: a copy from it reads before it writes, so no lock is held while the other is taken.
#[test]
fn lent_memory_copies_from_its_own_clone() {
    let mut writer = MemoryWriter::new();
    let mut memory = lent_holding(&[1, 2, 3, 4, 5]);
    let clone = memory.clone();
    memory.copy_from(&mut writer, 1, &clone, 0, 3);
    assert_eq!(clone.read_array_at::<5>(&mut writer, 0), [1, 1, 2, 3, 5]);
}

/// A revoked view copies as many as both hold, reading zeros and keeping nothing.
#[test]
fn revoked_memory_copies_zeros_and_keeps_nothing() {
    let mut writer = MemoryWriter::new();
    let source = lent_holding(&[1, 2, 3, 4]);
    let mut target = lent_holding(&[9; 4]);
    source.revoke(GlueKey::OWN);
    target.copy_from(&mut writer, 1, &source, 0, 8);
    assert_eq!(target.read_array_at::<4>(&mut writer, 0), [9, 0, 0, 0]);
    target.revoke(GlueKey::OWN);
    target.copy_from(&mut writer, 0, &source, 2, 8);
    assert_eq!(target.read_array_at::<4>(&mut writer, 0), [0; 4]);
}

/// Before the revoke a clone reads and writes the system's bytes, and a request past the end moves only the bytes
/// inside; after it, the length stays, a read gives zeros as long as both hold and leaves the rest of the buffer, and a
/// write is kept nowhere: the system's bytes are never reached again.
#[test]
fn revoked_memory_keeps_its_length_reads_zeros_and_keeps_no_write() {
    let mut writer = MemoryWriter::new();
    let mut memory = lent();
    let kept = memory.clone();
    let mut into = [0_u8; LENGTH];
    memory.read(&mut writer, &mut into);
    assert!(into.iter().all(|&byte| byte == FILL));
    memory.write_at(&mut writer, 1, &[7, 8]);
    assert_eq!(
        kept.read_array_at::<3>(&mut writer, 0),
        [FILL, 7, 8],
        "a clone sees the write"
    );
    memory.write_array_at(&mut writer, 3, [9, 10]);
    assert_eq!(
        kept.read_array_at::<3>(&mut writer, 2),
        [8, 9, 10],
        "an array written by value"
    );
    assert_eq!(
        memory.read_array_at::<2>(&mut writer, LENGTH as u64 - 1),
        [FILL, 0],
        "past the end, the byte inside and a zero"
    );
    memory.write_at(&mut writer, LENGTH as u64 - 1, &[3, 4]);
    let mut last = [BEFORE; 3];
    memory.read_at(&mut writer, LENGTH as u64 - 2, &mut last);
    assert_eq!(
        last,
        [FILL, 3, BEFORE],
        "the byte inside written, the buffer's byte past the end left"
    );
    memory.revoke(GlueKey::OWN);
    assert_eq!(kept.len(), LENGTH as u64);
    assert_eq!(memory.length(), LENGTH);
    let mut tail = [BEFORE; 6];
    kept.read_at(&mut writer, LENGTH as u64 - 4, &mut tail);
    assert_eq!(
        tail,
        [0, 0, 0, 0, BEFORE, BEFORE],
        "a revoked view reads zeros as long as both hold"
    );
    // Reads of 4 that end at the end, one past it, three past it and four past it: all, all but one, one and none of
    // them lie inside.
    for (offset, zeros) in [
        (LENGTH - 4, 4),
        (LENGTH - 3, 3),
        (LENGTH - 1, 1),
        (LENGTH, 0),
    ] {
        let mut four = [BEFORE; 4];
        kept.read_at(&mut writer, offset as u64, &mut four);
        let expected: Vec<u8> = (0..four.len())
            .map(|at| if at < zeros { 0 } else { BEFORE })
            .collect();
        assert_eq!(
            four.to_vec(),
            expected,
            "a revoked read of 4 at {offset}: {zeros} zeros"
        );
    }
    assert_eq!(kept.read_array_at::<2>(&mut writer, 0), [0, 0]);
    assert_eq!(
        kept.read_array_at::<2>(&mut writer, LENGTH as u64 - 1),
        [0, 0],
        "past the end, also revoked"
    );
    memory.write_at(&mut writer, LENGTH as u64 - 3, &[1; 8]);
    memory.write_array_at(&mut writer, 0, [1_u8; 4]);
    memory.write_array_at(&mut writer, LENGTH as u64 - 1, [1_u8; 2]);
    assert_eq!(
        memory.read_array_at::<4>(&mut writer, 0),
        [0; 4],
        "no write is kept"
    );
    let mut past = [BEFORE; 2];
    memory.read_at(&mut writer, LENGTH as u64 + 1, &mut past);
    assert_eq!(past, [BEFORE; 2], "nothing lies past the end");
}

/// The shadow copies an implementation's bytes in by one read and out by one write, of every byte lent when the
/// implementation's bytes are as long.
#[test]
fn a_shadow_fills_from_one_read_and_empties_by_one_write() {
    let mut writer = MemoryWriter::new();
    let mut source = lent();
    source.write_at(&mut writer, 0, &[1, 2, 3]);
    let mut shadow = Shadow::allocate(4, LENGTH as u64).expect("a small block");
    shadow.fill_from(&source, &mut writer);
    assert_eq!(shadow.contents(), Some(vec![1, 2, 3, FILL]));
    shadow.fill(&[9, 9]);
    let mut target = lent();
    shadow.empty_into(&mut target, &mut writer);
    assert_eq!(
        target.read_array_at::<5>(&mut writer, 0),
        [9, 9, 3, FILL, FILL],
        "the 4 bytes lent, not one more"
    );
    shadow.give_back();
}

/// Bytes of an implementation's whose every request must keep the owner's requirement, and that count their reads and
/// writes: a request past the end fails the test.
struct Strict(RefCell<Vec<u8>>, core::cell::Cell<usize>);

impl Strict {
    fn holding(bytes: &[u8]) -> Strict {
        Strict(RefCell::new(bytes.to_vec()), core::cell::Cell::new(0))
    }

    /// Fails the test unless `count` bytes from `offset` lie inside, counts the request, and returns where it starts.
    fn kept(&self, offset: u64, count: usize) -> usize {
        let length = self.0.borrow().len();
        let start = usize::try_from(offset).expect("an offset the requirement allows");
        assert!(
            start.checked_add(count).is_some_and(|end| end <= length),
            "{count} bytes at {offset} asked of {length}"
        );
        self.1.set(self.1.get() + 1);
        start
    }
}

impl VolatileBytes for Strict {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.borrow().len() as u64
    }

    fn read_array_at<const N: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; N] {
        let mut bytes = [u8::MIN; N];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let start = self.kept(offset, into.len());
        into.copy_from_slice(&self.0.borrow()[start..start + into.len()]);
    }
}

impl VolatileBytesMut for Strict {
    fn write_array_at<const N: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; N],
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

/// An implementation's bytes shorter than the memory lent (a length the description's pitches make longer than what
/// it answered): one read fills only as many as it holds, the rest of the shadow as it was, and one write gives back
/// only as many; neither asks past its end.
#[test]
fn a_shadow_longer_than_the_implementations_bytes_reads_and_writes_only_theirs() {
    let mut writer = MemoryWriter::new();
    let source = Strict::holding(&[1, 2, 3]);
    let mut shadow = Shadow::allocate(5, source.len()).expect("a small block");
    shadow.fill(&[7; 5]);
    shadow.fill_from(&source, &mut writer);
    assert_eq!(shadow.contents(), Some(vec![1, 2, 3, 7, 7]));
    assert_eq!(source.1.get(), 1, "one read");
    shadow.fill(&[9; 5]);
    let mut target = Strict::holding(&[4; 3]);
    shadow.empty_into(&mut target, &mut writer);
    assert_eq!(*target.0.borrow(), vec![9; 3]);
    assert_eq!(target.1.get(), 1, "one write");
    shadow.give_back();
}

/// An implementation's bytes longer than the memory lent: one read and one write of exactly the bytes lent.
#[test]
fn a_shadow_shorter_than_the_implementations_bytes_reads_and_writes_the_bytes_lent() {
    let mut writer = MemoryWriter::new();
    let source = Strict::holding(&[1, 2, 3, 4, 5]);
    let mut shadow = Shadow::allocate(3, source.len()).expect("a small block");
    shadow.fill_from(&source, &mut writer);
    assert_eq!(shadow.contents(), Some(vec![1, 2, 3]));
    let mut target = Strict::holding(&[4; 5]);
    shadow.empty_into(&mut target, &mut writer);
    assert_eq!(*target.0.borrow(), vec![1, 2, 3, 4, 4]);
    shadow.give_back();
}

/// An implementation's bytes of none, one, all but one and all of the 4 bytes lent: one read fills that many of the
/// shadow, the rest as it was, and one write gives back that many; neither asks past their end.
#[test]
fn a_shadow_reads_and_writes_as_many_of_the_implementations_bytes_as_it_holds() {
    let mut writer = MemoryWriter::new();
    let numbered = [1, 2, 3, 4];
    for held in [0, 1, 3, 4] {
        let source = Strict::holding(&numbered[..held]);
        let mut shadow = Shadow::allocate(numbered.len(), source.len()).expect("a small block");
        shadow.fill(&[7; 4]);
        shadow.fill_from(&source, &mut writer);
        let filled: Vec<u8> = (0..numbered.len())
            .map(|at| if at < held { numbered[at] } else { 7 })
            .collect();
        assert_eq!(shadow.contents(), Some(filled), "{held} bytes held: filled");
        shadow.fill(&[9; 4]);
        let mut target = Strict::holding(&vec![4; held]);
        shadow.empty_into(&mut target, &mut writer);
        assert_eq!(
            *target.0.borrow(),
            vec![9; held],
            "{held} bytes held: given back"
        );
        shadow.give_back();
    }
}

/// `fill` copies as many bytes as both hold and returns how many: of 4 bytes lent, none of none, one of one, all but
/// one of 3 (the last byte as it was), and all of 4 and of 5.
#[test]
fn a_shadow_fills_as_many_bytes_as_both_hold() {
    let mut shadow = Shadow::allocate(4, 4).expect("a small block");
    for (bytes, count, after) in [
        (vec![7; 4], 4, [7, 7, 7, 7]),
        (vec![], 0, [7, 7, 7, 7]),
        (vec![1], 1, [1, 7, 7, 7]),
        (vec![2; 3], 3, [2, 2, 2, 7]),
        (vec![3; 5], 4, [3, 3, 3, 3]),
    ] {
        assert_eq!(shadow.fill(&bytes), count, "a fill of {}", bytes.len());
        assert_eq!(
            shadow.contents(),
            Some(after.to_vec()),
            "after a fill of {}",
            bytes.len()
        );
    }
    shadow.give_back();
}

#[test]
fn a_shadow_keeps_what_was_filled_and_goes_back_to_the_pool_only_at_unmap() {
    let mut shadow = Shadow::allocate(LENGTH, LENGTH as u64).expect("a small block");
    assert_eq!(
        shadow.fill(&[FILL; LENGTH + 1]),
        LENGTH,
        "as many as both hold"
    );
    assert_eq!(shadow.contents(), Some(vec![FILL; LENGTH]));
    let address = shadow.address();
    shadow.give_back();
    let again = Shadow::allocate(LENGTH, LENGTH as u64).expect("a small block");
    assert_eq!(
        again.address(),
        address,
        "a block given back at Unmap comes back from the pool"
    );
    drop(again);
    let other = Shadow::allocate(LENGTH, LENGTH as u64).expect("a small block");
    assert_ne!(
        other.address(),
        address,
        "a block dropped while lent is never lent again"
    );
    assert!(Shadow::allocate(usize::MAX, 0).is_none());
}

/// A block dropped while lent is lent again only once more than `ABANDONED_BYTES` (64 MiB) of blocks dropped later wait
/// behind it: then the oldest goes back to the pool and a Map of its size class takes it. Blocks of 4 MiB, a class no
/// other test lends: the block comes back after 16 of them (68 MiB), or after 15 when another test's small block
/// dropped meanwhile also waits.
#[test]
fn a_block_dropped_while_lent_comes_back_after_64_mib_of_later_ones() {
    const CLASS: usize = 4 << 20;
    let first = Shadow::allocate(CLASS, 0).expect("a block of 4 MiB");
    let address = first.address();
    drop(first);
    let mut dropped_after = 0_usize;
    let again = loop {
        let block = Shadow::allocate(CLASS, 0).expect("a block of 4 MiB");
        if block.address() == address || dropped_after > 32 {
            break block;
        }
        drop(block);
        dropped_after += 1;
    };
    assert_eq!(
        again.address(),
        address,
        "the block dropped while lent came back"
    );
    assert!(
        [15, 16].contains(&dropped_after),
        "it came back after {dropped_after} later blocks of 4 MiB, not after 64 MiB of them"
    );
    again.give_back();
}

/// A discarding Map lends a block an earlier lending left full of its bytes: `clear` writes zeros over every byte lent,
/// at lengths of one byte, one under, at and over the run of zeros it writes at a time, and two runs and a byte. (The
/// block is the one given back, so it held the earlier bytes.)
#[test]
fn a_cleared_shadow_holds_zeros_in_every_byte_lent() {
    for length in [1, 4095, 4096, 4097, 8193] {
        let mut earlier = Shadow::allocate(length, length as u64).expect("a small block");
        assert_eq!(earlier.fill(&vec![FILL; length]), length);
        let address = earlier.address();
        earlier.give_back();
        let mut lent = Shadow::allocate(length, 0).expect("a small block");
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
