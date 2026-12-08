//! Checks the views of the platform's memory that the tests run on: each byte reads back what was last written to it, two
//! allocations never share a byte, and plain code that reaches past a view's end, which the interface forbids, stops there and
//! never reaches the allocation made right after it in the same block.
use std::panic::{AssertUnwindSafe, catch_unwind};

use wcontainers_volatile_bytes::SharedVolatileBytesMut;

mod support;

use support::*;

/// How many bytes each view the checks make holds.
const LENGTH: u64 = LENGTH_BYTES as u64;

/// The same length, as an array length.
const LENGTH_BYTES: usize = u8::BITS as usize;

/// What the checks write into the allocation right after a view, to see that nothing past the view's end reaches it.
const NEIGHBOUR_BYTE: u8 = 0xA5;

/// Says whether the call stops the program, as a reach past a view's end must.
fn stops(call: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(call)).is_err()
}

/// Makes a core's view of `LENGTH` bytes and the allocation the core makes right after it in the same block, filled with
/// `NEIGHBOUR_BYTE`.
///
/// The core's memory hands out a block's bytes in order and starts a new block, at least as large as all it took before, only when
/// the last one is full: a first allocation of two views' worth fills the first block, so the next block holds two views' worth,
/// and the view and its neighbour are its first and second halves.
fn view_with_a_neighbour() -> (SoftwareLogicalCore<View>, View, View) {
    let (_, mut core) = last_core(1);
    let first_block = view_of(&mut core, LENGTH * 2);
    let view = view_of(&mut core, LENGTH);
    let mut neighbour = view_of(&mut core, LENGTH);
    neighbour.write_at(0, &[NEIGHBOUR_BYTE; LENGTH_BYTES]);
    // The neighbour's first byte is the byte right after the view's last, in the order the core made its memory.
    let view_end = (first_block.len() + view.len()) as usize;
    assert_eq!(core.read_made_byte(view_end), Some(NEIGHBOUR_BYTE));
    assert_eq!(core.read_made_byte(view_end - 1), Some(u8::MIN));
    (core, view, neighbour)
}

/// Checks that the neighbour still holds only what it was filled with, read through it and through the core's own record of the
/// memory it made, which reads the block and shares no code with the views.
fn neighbour_is_untouched(core: &SoftwareLogicalCore<View>, neighbour: &View) {
    assert_eq!(
        neighbour.read_array_at::<LENGTH_BYTES>(0),
        [NEIGHBOUR_BYTE; LENGTH_BYTES],
        "a call past the view's end reached the allocation right after it"
    );
    let neighbour_start = (LENGTH * 3) as usize;
    for position in neighbour_start..neighbour_start + LENGTH_BYTES {
        assert_eq!(core.read_made_byte(position), Some(NEIGHBOUR_BYTE));
    }
}

#[test]
fn reads_back_each_byte_written_and_keeps_allocations_apart() {
    let (_, mut core) = last_core(1);
    let mut first = view_of(&mut core, LENGTH);
    let mut second = view_of(&mut core, LENGTH);
    for offset in u64::MIN..LENGTH {
        first.write_array_at(offset, [offset as u8 + 1]);
        second.write_array_at(offset, [u8::MAX - offset as u8]);
    }
    for offset in u64::MIN..LENGTH {
        assert_eq!(first.read_array_at::<1>(offset), [offset as u8 + 1]);
        assert_eq!(second.read_array_at::<1>(offset), [u8::MAX - offset as u8]);
    }
    assert_eq!(
        first.read_array_at::<2>(LENGTH - 2),
        [LENGTH as u8 - 1, LENGTH as u8]
    );
    first.copy_from(1, &second, 2, 3);
    let copied: Vec<u8> = (1..4)
        .map(|offset| first.read_array_at::<1>(offset)[0])
        .collect();
    assert_eq!(copied, vec![u8::MAX - 2, u8::MAX - 3, u8::MAX - 4]);
    assert_eq!(first.read_array_at::<1>(0), [1]);
    assert_eq!(first.read_array_at::<1>(4), [5]);
    let sliced = first.slice(LENGTH - 3, 3);
    assert_eq!(sliced.len(), 3);
    assert_eq!(
        sliced.read_array_at::<3>(0),
        [LENGTH as u8 - 2, LENGTH as u8 - 1, LENGTH as u8]
    );
}

#[test]
fn stores_every_byte_of_an_array_and_of_a_buffer() {
    let (_, mut core) = last_core(1);
    let mut view = view_of(&mut core, LENGTH);
    // An array of four bytes at the second byte, then a buffer of three at the sixth: each byte is read back alone, and through
    // the core's own record of the memory it made, which reads the block and shares no code with the view.
    view.write_array_at(1, [0x11, 0x22, 0x33, 0x44]);
    view.write_at(5, &[0x55, 0x66, 0x77]);
    let expected = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
    for (offset, byte) in expected.into_iter().enumerate() {
        assert_eq!(view.read_array_at::<1>(offset as u64), [byte]);
        assert_eq!(core.read_made_byte(offset), Some(byte));
    }
    // An array as long as the view, written at its start.
    view.write_array_at(0, [0xF0, 0xE1, 0xD2, 0xC3, 0xB4, 0xA5, 0x96, 0x87]);
    for (offset, byte) in [0xF0, 0xE1, 0xD2, 0xC3, 0xB4, 0xA5, 0x96, 0x87]
        .into_iter()
        .enumerate()
    {
        assert_eq!(core.read_made_byte(offset), Some(byte));
    }
}

#[test]
fn stops_plain_code_that_reaches_one_byte_past_a_views_end_before_the_allocation_after_it() {
    let (core, mut view, mut neighbour) = view_with_a_neighbour();
    let source = neighbour.slice(0, LENGTH);
    assert!(stops(|| {
        view.read_array_at::<1>(LENGTH);
    }));
    assert!(stops(|| {
        view.read_array_at::<2>(LENGTH - 1);
    }));
    assert!(stops(|| {
        view.read_array_at::<1>(u64::MAX);
    }));
    assert!(stops(|| view.write_array_at(LENGTH, [1])));
    assert!(stops(|| view.write_array_at(LENGTH - 1, [1, 2])));
    assert!(stops(|| view.write_at(LENGTH - 1, &[1, 2])));
    assert!(stops(|| view.copy_from(LENGTH - 1, &source, 0, 2)));
    assert!(stops(|| view.copy_from(LENGTH, &source, 0, 1)));
    assert!(stops(|| {
        view.slice(LENGTH - 1, 2);
    }));
    assert!(stops(|| {
        view.slice(LENGTH, 1);
    }));
    assert!(stops(|| {
        view.split_off(LENGTH + 1);
    }));
    neighbour_is_untouched(&core, &neighbour);
    // Exactly to the end is allowed.
    assert!(!stops(|| {
        view.read_array_at::<1>(LENGTH - 1);
    }));
    assert!(!stops(|| view.write_array_at(LENGTH - 1, [1])));
    assert!(!stops(|| view.copy_from(
        LENGTH - 2,
        &source,
        LENGTH - 2,
        2
    )));
    assert_eq!(view.read_array_at::<2>(LENGTH - 2), [NEIGHBOUR_BYTE; 2]);
    neighbour_is_untouched(&core, &neighbour);
}

#[test]
fn stops_a_slice_that_reaches_past_its_view_before_it_is_used() {
    let (core, mut view, neighbour) = view_with_a_neighbour();
    let half = LENGTH / 2;
    let mut back = view.split_off(half);
    assert_eq!((view.len(), back.len()), (half, LENGTH - half));
    // The back half ends where the view ended: one byte past it is the neighbour's.
    assert!(stops(|| {
        back.read_array_at::<1>(LENGTH - half);
    }));
    assert!(stops(|| back.write_array_at(LENGTH - half, [1])));
    // The front half ends where the back half starts.
    assert!(stops(|| view.write_array_at(half, [1])));
    back.write_array_at(0, [0x5A]);
    view.unsplit(back);
    assert_eq!(view.len(), LENGTH);
    assert_eq!(view.read_array_at::<1>(half), [0x5A]);
    assert!(stops(|| {
        view.read_array_at::<1>(LENGTH);
    }));
    neighbour_is_untouched(&core, &neighbour);
}

#[test]
fn stops_taking_back_bytes_that_are_not_right_after_a_view() {
    let (_, mut core) = last_core(1);
    let mut first = view_of(&mut core, LENGTH);
    let second = view_of(&mut core, LENGTH);
    let mut front = view_of(&mut core, LENGTH);
    let mut middle = front.split_off(1);
    let rest = middle.split_off(1);
    // Bytes of another allocation, and bytes of the same allocation that are not right after the view.
    assert!(stops(|| first.unsplit(second)));
    assert!(stops(|| front.unsplit(rest)));
}

#[test]
fn hands_out_the_bytes_of_each_block_in_order_and_starts_a_block_only_when_one_is_full() {
    let (_, mut core) = last_core(1);
    // A block of 4; then a block at least as large as everything taken, 4, holding 1 and then the 3 that fit beside it; then a
    // block of 8 for the 2 that no longer fit.
    let lengths = [4u64, 1, 3, 2];
    let mut views = Vec::new();
    for (made, length) in lengths.into_iter().enumerate() {
        let mut view = view_of(&mut core, length);
        for offset in u64::MIN..length {
            view.write_array_at(offset, [(made as u8 + 1) * 16 + offset as u8]);
        }
        views.push(view);
    }
    let expected: Vec<Option<u8>> = [
        0x10, 0x11, 0x12, 0x13, 0x20, 0x30, 0x31, 0x32, 0x40, 0x41, 0, 0, 0, 0, 0, 0,
    ]
    .into_iter()
    .map(Some)
    .chain([None])
    .collect();
    let read: Vec<Option<u8>> = (0..expected.len())
        .map(|position| core.read_made_byte(position))
        .collect();
    assert_eq!(read, expected);
    for (made, view) in views.iter().enumerate() {
        for offset in u64::MIN..view.len() {
            assert_eq!(
                view.read_array_at::<1>(offset),
                [(made as u8 + 1) * 16 + offset as u8]
            );
        }
    }
}

#[test]
fn each_core_allocates_from_memory_of_its_own() {
    let (_, mut cores) = new_machine(2);
    let mut first = view_of(&mut cores[0], LENGTH);
    let mut second = view_of(&mut cores[1], LENGTH);
    first.write_at(0, &[1; LENGTH_BYTES]);
    second.write_at(0, &[2; LENGTH_BYTES]);
    assert_eq!(cores[0].read_made_byte(0), Some(1));
    assert_eq!(cores[1].read_made_byte(0), Some(2));
    assert_eq!(cores[0].read_made_byte(LENGTH_BYTES), None);
    cores[0].deallocate(first);
    cores[1].deallocate(second);
}
