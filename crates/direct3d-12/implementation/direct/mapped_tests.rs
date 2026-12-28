//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue's records of memory Map lends, on chosen values, each stating the right answer from d3d12.h's
//! documentation of Map and Unmap (nested Maps counted; the address the same while the resource stays mapped; the last
//! Unmap ends the memory) and of a buffer (its data its Width bytes, its one subresource 0).

use super::{Views, lent_key, mapped_length};
use crate::buffers::BufferRecord;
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

#[test]
fn only_a_recorded_buffers_one_subresource_is_lent_its_width_long() {
    let buffer = BufferRecord::new(&desc(1, 256), 0x7000).expect("a buffer's record");
    assert_eq!(mapped_length(Some(&buffer), 0), Some(256));
    assert_eq!(
        mapped_length(Some(&buffer), 1),
        None,
        "a buffer has one subresource"
    );
    assert_eq!(mapped_length(Some(&buffer), u32::MAX), None);
    assert_eq!(
        mapped_length(None, 0),
        None,
        "a resource the glue did not record (a texture, or one no device made)"
    );
    let one = BufferRecord::new(&desc(1, 1), 0x7000).expect("a buffer's record");
    assert_eq!(mapped_length(Some(&one), 0), Some(1));
}

/// A view as the tests hold it: the Map it was made for.
type View = &'static str;

#[test]
fn nested_maps_share_the_first_view_and_only_the_last_unmap_ends_it() {
    let views: Views<View> = Views::new();
    let key = 0x1000;
    assert_eq!(
        views.shared(key, 0x9000, "first"),
        (Some("first"), None),
        "the first Map: its own view, kept"
    );
    assert_eq!(
        views.shared(key, 0x9000, "second"),
        (Some("first"), Some("second")),
        "a nested Map: the first view, its own given back"
    );
    assert_eq!(
        views.shared(key, 0x9000, "third"),
        (Some("first"), Some("third"))
    );
    assert_eq!(views.outstanding(), 3);
    assert_eq!(
        views.ended(key),
        Some(None),
        "one of three ended: the view stays"
    );
    assert_eq!(
        views.ended(key),
        Some(None),
        "one of two ended: the view stays"
    );
    assert_eq!(views.outstanding(), 1);
    assert_eq!(
        views.ended(key),
        Some(Some("first")),
        "the last: the view, to revoke before the system's Unmap"
    );
    assert_eq!(views.outstanding(), 0);
    assert_eq!(
        views.ended(key),
        None,
        "no Map through the glue: the Unmap is refused"
    );
    assert_eq!(
        views.shared(key, 0xa000, "again"),
        (Some("again"), None),
        "mapped again after the last Unmap: a view of its own, at any address"
    );
}

#[test]
fn a_nested_map_at_another_address_is_not_shared_and_ends_nothing() {
    let views: Views<View> = Views::new();
    let key = 0x1000;
    assert_eq!(views.shared(key, 0x9000, "first"), (Some("first"), None));
    assert_eq!(
        views.shared(key, 0x9001, "moved"),
        (None, Some("moved")),
        "another address: refused, its view given back"
    );
    assert_eq!(views.outstanding(), 1, "the refused Map holds nothing");
    assert_eq!(views.ended(key), Some(Some("first")));
}

#[test]
fn each_resource_has_its_own_view_and_only_its_one_subresource_is_ended() {
    let views: Views<View> = Views::new();
    assert_eq!(views.shared(0x1000, 0x9000, "a"), (Some("a"), None));
    assert_eq!(
        views.shared(0x2000, 0x9000, "b"),
        (Some("b"), None),
        "another resource, even at the same address"
    );
    assert_eq!(views.ended(0x2000), Some(Some("b")));
    assert_eq!(views.ended(0x3000), None, "a resource never mapped");
    assert_eq!(views.outstanding(), 1);
    assert_eq!(
        lent_key(0x1000, 0),
        Some(0x1000),
        "the one subresource lent"
    );
    assert_eq!(lent_key(0x1000, 1), None, "no other subresource is lent");
    assert_eq!(lent_key(0x1000, u32::MAX), None);
}

#[test]
fn a_count_at_its_largest_refuses_one_more_map() {
    let views: Views<View> = Views::new();
    let key = 0x1000;
    assert_eq!(views.shared(key, 0x9000, "first"), (Some("first"), None));
    views
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)[0]
        .maps = u64::MAX;
    assert_eq!(
        views.shared(key, 0x9000, "one more"),
        (None, Some("one more")),
        "no count past the largest"
    );
    assert_eq!(views.outstanding(), u64::MAX);
}
