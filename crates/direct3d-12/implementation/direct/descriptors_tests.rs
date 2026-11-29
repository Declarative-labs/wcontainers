//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The descriptor rules on chosen values, each stating the right answer.

use super::{
    SERVED_INCREMENT, SERVED_MOST, served_descriptor, served_fits, served_start, system_address,
    system_range,
};

/// A heap of the system's: four descriptors of 32 bytes from 0x1000.
const START: usize = 0x1000;
const INCREMENT: u32 = 32;
const COUNT: u32 = 4;

#[test]
fn a_system_address_is_the_start_plus_the_index_times_the_increment_below_the_count() {
    assert_eq!(system_address(START, INCREMENT, COUNT, 0), Some(0x1000));
    assert_eq!(system_address(START, INCREMENT, COUNT, 1), Some(0x1020));
    assert_eq!(
        system_address(START, INCREMENT, COUNT, 3),
        Some(0x1060),
        "the last descriptor"
    );
    assert_eq!(
        system_address(START, INCREMENT, COUNT, 4),
        None,
        "one past the last"
    );
    assert_eq!(system_address(START, INCREMENT, COUNT, u32::MAX), None);
    assert_eq!(
        system_address(START, INCREMENT, 0, 0),
        None,
        "an empty heap has no descriptor"
    );
    assert_eq!(
        system_address(START, 0, COUNT, 1),
        None,
        "an increment of zero"
    );
    assert_eq!(
        system_address(usize::MAX - 0x40, INCREMENT, COUNT, 3),
        None,
        "past the largest address"
    );
    assert_eq!(
        system_address(usize::MAX - 0x60, INCREMENT, COUNT, 3),
        Some(usize::MAX),
        "the largest address"
    );
}

#[test]
fn a_system_range_ends_inside_the_heap() {
    assert_eq!(
        system_range(START, INCREMENT, COUNT, 0, 4),
        Some(0x1000),
        "the whole heap"
    );
    assert_eq!(
        system_range(START, INCREMENT, COUNT, 2, 2),
        Some(0x1040),
        "the last two"
    );
    assert_eq!(
        system_range(START, INCREMENT, COUNT, 3, 1),
        Some(0x1060),
        "the last alone"
    );
    assert_eq!(
        system_range(START, INCREMENT, COUNT, 2, 3),
        None,
        "one past the last"
    );
    assert_eq!(
        system_range(START, INCREMENT, COUNT, 0, 5),
        None,
        "one more than the heap holds"
    );
    assert_eq!(
        system_range(START, INCREMENT, COUNT, 1, 0),
        None,
        "an empty range"
    );
    assert_eq!(
        system_range(START, INCREMENT, COUNT, u32::MAX, 2),
        None,
        "an index whose range wraps"
    );
    assert_eq!(
        system_range(START, 1, u32::MAX, u32::MAX - 2, 2),
        Some(START + (u32::MAX - 2) as usize),
        "a range ending at the largest heap's last"
    );
    assert_eq!(
        system_range(START, 1, u32::MAX, u32::MAX - 1, 3),
        None,
        "a range of the largest heap whose last index wraps"
    );
}

#[test]
fn served_heaps_start_in_spans_of_their_own() {
    assert_eq!(served_start(0), Some(1 << 44));
    assert_eq!(served_start(1), Some((1 << 44) + (1 << 32)));
    assert_eq!(served_start(7), Some((1 << 44) + 7 * (1 << 32)));
    assert_eq!(
        served_start(u32::MAX - 4096),
        Some(usize::MAX - 0xffff_ffff),
        "the last span, whose last byte is the largest address"
    );
    assert_eq!(
        served_start(u32::MAX - 4095),
        None,
        "a span past the largest address"
    );
    assert_eq!(served_start(u32::MAX), None);
}

#[test]
fn a_served_heap_holds_at_most_its_spans_room() {
    assert_eq!(SERVED_INCREMENT, 32);
    assert_eq!(SERVED_MOST, 1 << 27);
    assert!(served_fits(0));
    assert!(served_fits(1 << 27));
    assert!(!served_fits((1 << 27) + 1));
}

#[test]
fn a_served_address_decodes_to_its_heap_and_index_and_no_other() {
    let start = served_start(5).expect("a span");
    assert_eq!(served_descriptor(start), Some((5, 0)));
    assert_eq!(served_descriptor(start + 7 * 32), Some((5, 7)));
    assert_eq!(
        served_descriptor(start + (1 << 32) - 32),
        Some((5, (1 << 27) - 1)),
        "the span's last descriptor"
    );
    assert_eq!(
        served_descriptor(start + (1 << 32)),
        Some((6, 0)),
        "the next heap's first"
    );
    assert_eq!(
        served_descriptor(start + 1),
        None,
        "between two descriptors"
    );
    assert_eq!(
        served_descriptor(start + 31),
        None,
        "between two descriptors"
    );
    assert_eq!(
        served_descriptor(start + 16),
        None,
        "between two descriptors"
    );
    assert_eq!(
        served_descriptor((1 << 44) - 32),
        None,
        "below the first heap"
    );
    assert_eq!(served_descriptor(0), None, "null");
    assert_eq!(
        served_descriptor(usize::MAX - 31),
        Some((u32::MAX - (1 << 12), (1 << 27) - 1)),
        "the largest address's descriptor"
    );
}
