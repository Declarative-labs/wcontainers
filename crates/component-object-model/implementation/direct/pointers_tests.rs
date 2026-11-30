//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The text reader's bounds: a text is read only up to `most` units, of a unit of one to eight bytes, and never through
//! a null pointer; no reader or writer goes through a null pointer, also for no bytes.

use super::{read_bytes, read_only_at, read_text, writable_at, write_bytes};

/// Reads a text of `units` units of `unit` bytes (each 0x41) and its zero unit, with at most `most` units.
fn text_of(units: usize, unit: usize, most: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0x41_u8; units * unit];
    bytes.extend(vec![0_u8; unit]);
    #[expect(
        unsafe_code,
        reason = "the test's own text, standing for one the C side passes"
    )]
    // SAFETY: `bytes` holds every unit up to and including the zero unit, readable for the call.
    unsafe {
        read_text(bytes.as_ptr(), unit, most)
    }
}

/// A text whose zero unit is the `most`th unit is read whole; one a unit longer has no zero unit within `most` and is
/// refused, as is any longer one.
#[test]
fn a_text_is_read_only_while_its_zero_unit_is_within_most_units() {
    for unit in [1, 2] {
        assert_eq!(
            text_of(3, unit, 4),
            Some(vec![0x41; 3 * unit]),
            "unit {unit}: three units and the zero, within four"
        );
        assert_eq!(
            text_of(4, unit, 4),
            None,
            "unit {unit}: four units, the zero the fifth"
        );
        assert_eq!(text_of(9, unit, 4), None, "unit {unit}: nine units");
        assert_eq!(
            text_of(0, unit, 1),
            Some(Vec::new()),
            "unit {unit}: the empty text"
        );
        assert_eq!(
            text_of(0, unit, 0),
            None,
            "unit {unit}: no unit at all may be read"
        );
    }
}

/// A unit of one to eight bytes is read; one of none or of nine is refused, as is a null pointer.
#[test]
fn a_unit_of_none_or_past_eight_bytes_and_a_null_text_are_refused() {
    assert_eq!(text_of(2, 8, 4), Some(vec![0x41; 16]), "eight-byte units");
    assert_eq!(text_of(2, 1, 4), Some(vec![0x41; 2]), "one-byte units");
    assert_eq!(text_of(2, 9, 4), None, "nine-byte units");
    assert_eq!(text_of(2, 0, 4), None, "units of no bytes");
    #[expect(
        unsafe_code,
        reason = "a null text standing for the C side's, which the reader refuses before any read"
    )]
    // SAFETY: a null pointer is never read.
    let null = unsafe { read_text(core::ptr::null(), 2, 4) };
    assert_eq!(null, None, "a null text");
}

/// Every reader and writer refuses a null pointer, also for no bytes; the same calls on bytes of ours succeed.
#[test]
fn no_reader_or_writer_goes_through_a_null_pointer() {
    let null = core::ptr::null_mut::<u8>();
    let mut into = [0_u8; 4];
    #[expect(
        unsafe_code,
        reason = "a null pointer standing for the C side's, which the reader refuses before any copy"
    )]
    // SAFETY: a null pointer is never read.
    let read = unsafe { read_bytes(null, &mut into) };
    #[expect(
        unsafe_code,
        reason = "a null pointer standing for the C side's, which the reader refuses before any copy"
    )]
    // SAFETY: a null pointer is never read.
    let read_none = unsafe { read_bytes(null, &mut []) };
    #[expect(
        unsafe_code,
        reason = "a null pointer standing for the C side's, which the reader refuses before any copy"
    )]
    // SAFETY: a null pointer is never read.
    let copied = unsafe { read_only_at(null, 4) };
    #[expect(
        unsafe_code,
        reason = "a null pointer standing for the C side's, which the writer refuses before any view"
    )]
    // SAFETY: a null pointer is never viewed.
    let viewed = unsafe { writable_at(null, 4) }.is_none();
    #[expect(
        unsafe_code,
        reason = "a null pointer standing for the C side's, which the writer refuses before any copy"
    )]
    // SAFETY: a null pointer is never written.
    let written = unsafe { write_bytes(null, &[1]) };
    assert_eq!(
        (read, read_none, copied, viewed, written),
        (false, false, None, true, false),
        "null refused by every reader and writer"
    );
    let mut ours = [7_u8; 4];
    let pointer = ours.as_mut_ptr();
    #[expect(unsafe_code, reason = "bytes of ours, standing for the C side's")]
    // SAFETY: `ours` holds four bytes, writable for the call, with no reference over them meanwhile.
    let written = unsafe { write_bytes(pointer, &[1, 2]) };
    #[expect(unsafe_code, reason = "bytes of ours, standing for the C side's")]
    // SAFETY: as above, readable.
    let read = unsafe { read_bytes(pointer, &mut into) };
    #[expect(unsafe_code, reason = "bytes of ours, standing for the C side's")]
    // SAFETY: as above, readable.
    let copied = unsafe { read_only_at(pointer, 3) };
    assert_eq!((written, read, copied), (true, true, Some(vec![1, 2, 7])));
    assert_eq!(into, [1, 2, 7, 7]);
}
