//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue's judgment of a descriptor against the heap it recorded, and the serving glue's numbering, on chosen
//! values, each stating the right answer.

use super::{
    HeapRecord, number, same_owner, served_heap_fits, shader_visible, system_descriptor,
    system_gpu_descriptor,
};
use wcontainers_component_object_model_direct::Raw;
use wcontainers_direct3d_12::enumerations::{DescriptorHeapFlags, DescriptorHeapType};
use wcontainers_direct3d_12::structures::DescriptorHeapDesc;

/// A description of `count` descriptors of heap type `heap_type`.
fn desc(heap_type: i32, count: u32) -> DescriptorHeapDesc {
    DescriptorHeapDesc {
        type_: DescriptorHeapType(heap_type),
        num_descriptors: count,
        flags: DescriptorHeapFlags(0),
        node_mask: 0,
    }
}

/// The same, shader visible (D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, 1), with other flags' bits set too.
fn visible(heap_type: i32, count: u32) -> DescriptorHeapDesc {
    DescriptorHeapDesc {
        flags: DescriptorHeapFlags(0x7),
        ..desc(heap_type, count)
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
fn a_descriptor_of_a_recorded_heap_is_its_start_plus_the_index_times_the_increment() {
    let (device, _) = devices();
    // An RTV heap (type 2) of 3 descriptors from 0x9000, 48 bytes apart.
    let record = HeapRecord::new(&desc(2, 3), 0x9000, 0, 48).expect("a start");
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 2, 0),
        Some(0x9000)
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 2, 1),
        Some(0x9030)
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 2, 2),
        Some(0x9060),
        "the last"
    );
}

#[test]
fn a_descriptor_past_the_heap_of_another_type_or_device_or_of_no_record_is_refused() {
    let (device, other) = devices();
    let record = HeapRecord::new(&desc(2, 3), 0x9000, 0, 48).expect("a start");
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 2, 3),
        None,
        "an index past the heap's count"
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 2, u32::MAX),
        None
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 0, 1),
        None,
        "a CBV_SRV_UAV descriptor of an RTV heap"
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 3, 1),
        None,
        "a DSV descriptor of an RTV heap"
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(other), Some(device), 2, 1),
        None,
        "a heap of another device"
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(other), 2, 1),
        None,
        "a call of another device"
    );
    assert_eq!(
        system_descriptor(Some(&record), None, Some(device), 2, 1),
        None,
        "a heap no device made"
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), None, 2, 1),
        None,
        "a call of an object no device made"
    );
    assert_eq!(
        system_descriptor(Some(&record), None, None, 2, 1),
        None,
        "no device on either side"
    );
    assert_eq!(
        system_descriptor(None, Some(device), Some(device), 2, 1),
        None,
        "a heap the glue did not record"
    );
}

#[test]
fn a_heap_whose_start_is_zero_gets_no_record() {
    assert!(HeapRecord::new(&desc(0, 4), 0, 0, 32).is_none());
    assert!(HeapRecord::new(&desc(0, 4), 1, 0, 32).is_some());
}

#[test]
fn an_increment_of_zero_or_an_empty_heap_passes_no_descriptor() {
    let (device, _) = devices();
    let zero = HeapRecord::new(&desc(1, 4), 0x4000, 0, 0).expect("a start");
    assert_eq!(
        system_descriptor(Some(&zero), Some(device), Some(device), 1, 1),
        None
    );
    let empty = HeapRecord::new(&desc(1, 0), 0x4000, 0, 32).expect("a start");
    assert_eq!(
        system_descriptor(Some(&empty), Some(device), Some(device), 1, 0),
        None
    );
}

#[test]
fn numbers_are_given_once_each_in_order() {
    let first = number().expect("a number");
    let second = number().expect("a number");
    let third = number().expect("a number");
    assert_eq!(second.0, first.0 + 1);
    assert_eq!(third.0, second.0 + 1);
    drop(second);
    assert_eq!(
        number().expect("a number").0,
        third.0 + 1,
        "a number given back is not given again"
    );
}

#[test]
fn a_served_heap_fits_its_span() {
    assert!(served_heap_fits(&desc(0, 1 << 27)));
    assert!(!served_heap_fits(&desc(0, (1 << 27) + 1)));
    assert!(served_heap_fits(&desc(3, 0)));
}

#[test]
fn shader_visible_is_the_flags_first_bit() {
    assert!(!shader_visible(&desc(0, 1)));
    assert!(shader_visible(&visible(0, 1)));
    assert!(
        !shader_visible(&DescriptorHeapDesc {
            flags: DescriptorHeapFlags(0x6),
            ..desc(0, 1)
        }),
        "other bits only"
    );
    // Only a CBV_SRV_UAV (0) or SAMPLER (1) heap may be shader visible: the flag on an RTV (2) or DSV (3) heap is invalid.
    assert!(shader_visible(&visible(1, 1)), "a sampler heap");
    assert!(!shader_visible(&visible(2, 1)), "an RTV heap");
    assert!(!shader_visible(&visible(3, 1)), "a DSV heap");
    assert!(!shader_visible(&visible(4, 1)), "no heap type");
    assert!(!shader_visible(&visible(-1, 1)), "no heap type");
}

#[test]
fn a_gpu_descriptor_is_the_gpu_start_plus_the_index_times_the_increment_of_the_same_device() {
    let (device, other) = devices();
    // A shader-visible CBV_SRV_UAV heap of 3 descriptors, its GPU descriptors from 0x7_0000_0000, 64 bytes apart.
    let record = HeapRecord::new(&visible(0, 3), 0x9000, 0x7_0000_0000, 64).expect("a start");
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(device), Some(device), 0),
        Some(0x7_0000_0000),
        "same device"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(device), Some(device), 2),
        Some(0x7_0000_0080),
        "the last"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(device), Some(device), 3),
        None,
        "past the count"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(other), Some(device), 1),
        None,
        "a heap of another device"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(device), Some(other), 1),
        None,
        "a call of another device"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), None, Some(device), 1),
        None,
        "a heap no device made"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(device), None, 1),
        None,
        "a call of an object no device made"
    );
    assert_eq!(
        system_gpu_descriptor(Some(&record), None, None, 1),
        None,
        "no device on either side"
    );
    assert_eq!(
        system_gpu_descriptor(None, Some(device), Some(device), 1),
        None,
        "a heap the glue did not record"
    );
    // A heap of any type: a sampler heap's too.
    let samplers = HeapRecord::new(&visible(1, 2), 0x4000, 0x8_0000_0000, 16).expect("a start");
    assert_eq!(
        system_gpu_descriptor(Some(&samplers), Some(device), Some(device), 1),
        Some(0x8_0000_0010)
    );
}

#[test]
fn a_heap_with_no_gpu_start_passes_no_gpu_descriptor_but_its_cpu_ones() {
    let (device, _) = devices();
    let record = HeapRecord::new(&desc(0, 3), 0x9000, 0, 64).expect("a start");
    assert_eq!(
        system_gpu_descriptor(Some(&record), Some(device), Some(device), 1),
        None
    );
    assert_eq!(
        system_descriptor(Some(&record), Some(device), Some(device), 0, 1),
        Some(0x9040)
    );
}

#[test]
fn an_object_passes_only_to_a_call_of_the_device_that_made_it_and_no_device_is_no_owner() {
    let (device, other) = devices();
    assert!(
        same_owner(Some(device), Some(device)),
        "the same device on both sides"
    );
    assert!(
        !same_owner(Some(other), Some(device)),
        "an object of another device"
    );
    assert!(
        !same_owner(None, Some(device)),
        "an object no device made (adopted with `from_owned`, or the export's)"
    );
    assert!(
        !same_owner(Some(device), None),
        "a call of an object no device made"
    );
    assert!(!same_owner(None, None), "no device on either side");
}
