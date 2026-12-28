//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The GPU address line's rules of numbers, each stated from the line's design (addresses.rs's summary), never from its
//! code: a range is a buffer's width from an aligned start, and bytes read stay within it.

use super::{SERVED_ALIGNMENT, SERVED_BASE, fits, served_range, system_address};

/// 64 KiB, the alignment d3d12.h gives a buffer (D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT), written as the documentation
/// states it.
const DOCUMENTED_ALIGNMENT: u64 = 65_536;

#[test]
fn the_alignment_is_d3d12s_and_the_first_start_is_above_every_32_bit_number() {
    assert_eq!(SERVED_ALIGNMENT, DOCUMENTED_ALIGNMENT);
    assert_eq!(SERVED_BASE, 4_294_967_296);
}

#[test]
fn bytes_fit_only_within_the_width() {
    // A buffer of 256 bytes: its last byte is at 255.
    assert!(fits(256, 0, 256));
    assert!(fits(256, 255, 1));
    assert!(fits(256, 16, 240));
    assert!(fits(256, 16, 0));
    assert!(!fits(256, 16, 241));
    // No byte read at its end is within it; one byte is not, nor anything past it.
    assert!(fits(256, 256, 0));
    assert!(!fits(256, 256, 1));
    assert!(!fits(256, 257, 0));
    assert!(!fits(256, u64::MAX, 1));
    assert!(!fits(256, 0, 257));
    assert!(fits(0, 0, 0));
    assert!(!fits(0, 0, 1));
    // No overflow at the top: an offset and a need whose sum passes 2^64 do not fit.
    assert!(!fits(u64::MAX, u64::MAX - 1, 2));
    assert!(fits(u64::MAX, u64::MAX - 1, 1));
}

#[test]
fn the_systems_address_is_its_start_plus_the_offset_within_the_width() {
    assert_eq!(system_address(0x1_0000, 256, 16, 32), Some(0x1_0010));
    assert_eq!(system_address(0x1_0000, 256, 0, 1), Some(0x1_0000));
    assert_eq!(system_address(0x1_0000, 256, 255, 1), Some(0x1_00ff));
    assert_eq!(system_address(0x1_0000, 256, 255, 2), None);
    assert_eq!(system_address(0x1_0000, 256, 256, 1), None);
    assert_eq!(
        system_address(0x1_0000, 256, 256, 0),
        Some(0x1_0100),
        "nothing read at its end"
    );
    // A start of zero is no address the system answered.
    assert_eq!(system_address(0, 256, 16, 1), None);
    // A start near the top whose sum passes the largest address.
    assert_eq!(system_address(u64::MAX, 256, 16, 1), None);
    assert_eq!(system_address(u64::MAX - 16, 256, 16, 1), Some(u64::MAX));
}

#[test]
fn each_range_starts_where_asked_and_the_next_at_the_aligned_end() {
    let first = SERVED_BASE;
    // 256 bytes: the next buffer starts at the first's start plus 64 KiB.
    assert_eq!(served_range(first, 256), Some((first, first + 65_536)));
    // Exactly 64 KiB: the next starts at its end.
    assert_eq!(served_range(first, 65_536), Some((first, first + 65_536)));
    // One byte past 64 KiB: the next starts 128 KiB on.
    assert_eq!(served_range(first, 65_537), Some((first, first + 131_072)));
    // A width of zero has no range; nor one past the largest address.
    assert_eq!(served_range(first, 0), None);
    assert_eq!(served_range(u64::MAX - 10, 11), None);
    assert_eq!(served_range(u64::MAX - 65_536 - 10, 65_535), None);
}
