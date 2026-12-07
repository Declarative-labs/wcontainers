//! Checks the views of the platform's memory that the tests run on: each byte reads back what was last written to it, two
//! allocations never share a byte, and plain code that reaches past a view's end, which the interface forbids, stops there.
use std::panic::{AssertUnwindSafe, catch_unwind};

use wcontainers_volatile_bytes::SharedVolatileBytesMut;

mod support;

use support::*;

/// How many bytes each view the checks make holds.
const LENGTH: u64 = LENGTH_BYTES as u64;

/// The same length, as an array length.
const LENGTH_BYTES: usize = u8::BITS as usize;

/// Says whether the call stops the program, as a reach past a view's end must.
fn stops(call: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(call)).is_err()
}

#[test]
fn reads_back_each_byte_written_and_keeps_allocations_apart() {
    let (memory, _) = last_core(1);
    let mut first = view_of(&memory, LENGTH);
    let mut second = view_of(&memory, LENGTH);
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
    let narrowed = first.narrow(LENGTH - 3, 3);
    assert_eq!(narrowed.len(), 3);
    assert_eq!(
        narrowed.read_array_at::<3>(0),
        [LENGTH as u8 - 2, LENGTH as u8 - 1, LENGTH as u8]
    );
}

#[test]
fn stops_plain_code_that_reaches_past_a_views_end() {
    let (memory, _) = last_core(1);
    let mut view = view_of(&memory, LENGTH);
    let source = view_of(&memory, LENGTH);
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
    assert!(stops(|| view.copy_from(LENGTH - 1, &source, 0, 2)));
    assert!(stops(|| view.copy_from(0, &source, LENGTH - 1, 2)));
    assert!(stops(|| {
        view.narrow(LENGTH - 1, 2);
    }));
    // Nothing was written past the end of the view: the allocation made right after it still holds what it was made with.
    assert_eq!(
        source.read_array_at::<LENGTH_BYTES>(0),
        [u8::MIN; LENGTH_BYTES]
    );
    assert!(!stops(|| {
        view.read_array_at::<1>(LENGTH - 1);
    }));
    assert!(!stops(|| view.copy_from(
        LENGTH - 2,
        &source,
        LENGTH - 2,
        2
    )));
}

#[test]
fn hands_out_the_bytes_of_each_block_in_order_and_starts_a_block_only_when_one_is_full() {
    let (memory, _) = last_core(1);
    // A block of 4; then a block at least as large as everything taken, 4, holding 1 and then the 3 that fit beside it; then a
    // block of 8 for the 2 that no longer fit.
    let lengths = [4u64, 1, 3, 2];
    let mut views = Vec::new();
    for (made, length) in lengths.into_iter().enumerate() {
        let mut view = view_of(&memory, length);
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
        .map(|position| memory.read_made_byte(position))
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
