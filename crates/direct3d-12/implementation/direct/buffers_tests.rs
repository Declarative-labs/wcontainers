//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue's judgment of a GPU address against the buffer it recorded, and the serving glue's ranges, on chosen
//! values, each stating the right answer.

use super::{BufferRecord, is_buffer, range, system_buffer_address};
use wcontainers_component_object_model_direct::Raw;
use wcontainers_direct3d_12::enumerations::{ResourceDimension, ResourceFlags, TextureLayout};
use wcontainers_direct3d_12::structures::ResourceDesc;
use wcontainers_directx_graphics_infrastructure::enumerations::Format;
use wcontainers_directx_graphics_infrastructure::structures::SampleDesc;

/// A resource description of dimension `dimension` (D3D12_RESOURCE_DIMENSION: 1 a buffer, 3 a 2D texture), `width` wide.
fn desc(dimension: i32, width: u64) -> ResourceDesc {
    ResourceDesc {
        dimension: ResourceDimension(dimension),
        alignment: 0,
        width,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: Format(0),
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: TextureLayout(1),
        flags: ResourceFlags(0),
    }
}

/// Two devices, as the calling glue compares them: by their pointers.
fn devices() -> (Raw, Raw) {
    (
        core::ptr::without_provenance_mut(0x1000),
        core::ptr::without_provenance_mut(0x2000),
    )
}

#[test]
fn only_a_buffer_of_some_bytes_is_a_buffer() {
    assert!(is_buffer(&desc(1, 256)));
    assert!(is_buffer(&desc(1, 1)));
    assert!(!is_buffer(&desc(1, 0)), "a buffer of no bytes");
    assert!(!is_buffer(&desc(3, 256)), "a 2D texture");
    assert!(!is_buffer(&desc(0, 256)), "an unknown dimension");
    assert!(!is_buffer(&desc(2, 256)), "a 1D texture");
}

#[test]
fn an_address_of_a_recorded_buffer_is_its_start_plus_the_offset() {
    let (device, _) = devices();
    let record = BufferRecord::new(&desc(1, 256), 0x7_0000).expect("a buffer");
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 0, 1),
        Some(0x7_0000)
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 16, 32),
        Some(0x7_0010)
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 255, 1),
        Some(0x7_00ff),
        "the last byte"
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 0, 256),
        Some(0x7_0000),
        "the whole buffer"
    );
}

#[test]
fn an_address_past_the_buffer_of_another_device_or_of_no_record_is_refused() {
    let (device, other) = devices();
    let record = BufferRecord::new(&desc(1, 256), 0x7_0000).expect("a buffer");
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 256, 1),
        None,
        "a byte at the width"
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 256, 0),
        Some(0x7_0100),
        "nothing read at the width"
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), 16, 241),
        None,
        "bytes past the width"
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(device), u64::MAX, 1),
        None
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(other), Some(device), 16, 1),
        None,
        "a buffer of another device"
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), Some(other), 16, 1),
        None,
        "a call of another device"
    );
    assert_eq!(
        system_buffer_address(Some(&record), None, Some(device), 16, 1),
        None,
        "a buffer no device made"
    );
    assert_eq!(
        system_buffer_address(Some(&record), Some(device), None, 16, 1),
        None,
        "a call of an object no device made"
    );
    assert_eq!(
        system_buffer_address(Some(&record), None, None, 16, 1),
        None,
        "no device on either side"
    );
    assert_eq!(
        system_buffer_address(None, Some(device), Some(device), 16, 1),
        None,
        "a resource the glue did not record"
    );
}

#[test]
fn a_texture_or_a_start_of_zero_gets_no_record() {
    assert!(
        BufferRecord::new(&desc(3, 256), 0x7_0000).is_none(),
        "a texture"
    );
    assert!(
        BufferRecord::new(&desc(1, 256), 0).is_none(),
        "no address answered"
    );
    assert!(
        BufferRecord::new(&desc(1, 0), 0x7_0000).is_none(),
        "a buffer of no bytes"
    );
    assert!(BufferRecord::new(&desc(1, 256), 1).is_some());
}

#[test]
fn ranges_follow_each_other_aligned_and_a_texture_gets_none() {
    let first = range(&desc(1, 256)).expect("room").expect("a buffer");
    let second = range(&desc(1, 65_537)).expect("room").expect("a buffer");
    let third = range(&desc(1, 1)).expect("room").expect("a buffer");
    assert_eq!(first.width, 256);
    assert_eq!(first.start % 65_536, 0, "a start aligned to 64 KiB");
    assert!(first.start >= 1 << 32, "above every 32-bit number");
    assert_eq!(
        second.start,
        first.start + 65_536,
        "the next 64 KiB after 256 bytes"
    );
    assert_eq!(
        third.start,
        second.start + 131_072,
        "two blocks of 64 KiB after 65,537 bytes"
    );
    assert!(
        range(&desc(3, 256))
            .expect("a texture needs no room")
            .is_none()
    );
    assert!(
        range(&desc(1, 0))
            .expect("a buffer of no bytes needs no room")
            .is_none()
    );
    drop(second);
    let fourth = range(&desc(1, 1)).expect("room").expect("a buffer");
    assert_eq!(
        fourth.start,
        third.start + 65_536,
        "a range given back is not given again"
    );
    // No range is left for a width past the largest address; the next is still given after it, where it would have been.
    // (One test: the ranges are the process's, in order.)
    assert!(range(&desc(1, u64::MAX)).is_none());
    let fifth = range(&desc(1, 16)).expect("room").expect("a buffer");
    assert_eq!(fifth.start, fourth.start + 65_536);
}
