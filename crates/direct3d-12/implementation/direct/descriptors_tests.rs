//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The descriptor rules on chosen values, each stating the right answer.

use super::{
    SERVED_INCREMENT, SERVED_MOST, served_address, served_descriptor, served_fits,
    served_gpu_descriptor, served_gpu_start, served_increment, served_start, system_address,
    system_gpu_address,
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

#[test]
fn the_served_increment_is_the_glues_own_for_each_heap_type() {
    // D3D12_DESCRIPTOR_HEAP_TYPE: CBV_SRV_UAV 0, SAMPLER 1, RTV 2, DSV 3; NUM_TYPES 4 is no heap's type.
    assert_eq!(served_increment(0), 32);
    assert_eq!(served_increment(1), 32);
    assert_eq!(served_increment(2), 32);
    assert_eq!(served_increment(3), 32);
    assert_eq!(
        served_increment(4),
        0,
        "D3D12_DESCRIPTOR_HEAP_TYPE_NUM_TYPES"
    );
    assert_eq!(served_increment(-1), 0);
    assert_eq!(served_increment(i32::MAX), 0);
    assert_eq!(served_increment(i32::MIN), 0);
}

#[test]
fn a_served_address_is_its_heaps_start_plus_the_index_times_thirty_two() {
    assert_eq!(served_address(0, 0), Some(1 << 44));
    assert_eq!(served_address(0, 1), Some((1 << 44) + 32));
    assert_eq!(
        served_address(3, 5),
        Some((1 << 44) + 3 * (1 << 32) + 5 * 32)
    );
    assert_eq!(
        served_address(3, (1 << 27) - 1),
        Some((1 << 44) + 4 * (1 << 32) - 32),
        "the span's last descriptor"
    );
    assert_eq!(
        served_address(3, 1 << 27),
        None,
        "past the span's room: the next heap's first"
    );
    assert_eq!(served_address(3, u64::from(u32::MAX)), None);
    assert_eq!(served_address(3, u64::MAX), None, "the widest index");
    assert_eq!(
        served_address(u32::MAX - 4096, (1 << 27) - 1),
        Some(usize::MAX - 31),
        "the largest address's descriptor"
    );
    assert_eq!(
        served_address(u32::MAX - 4095, 0),
        None,
        "a span past the largest address"
    );
    for (number, index) in [(0_u32, 0_u32), (9, 1), (200, (1 << 27) - 1)] {
        assert_eq!(
            served_address(number, u64::from(index)).and_then(served_descriptor),
            Some((number, index)),
            "decoded again"
        );
    }
}

#[test]
fn a_system_gpu_address_is_the_gpu_start_plus_the_index_times_the_increment_below_the_count() {
    const GPU: u64 = 0x7_0000_0000;
    assert_eq!(system_gpu_address(GPU, INCREMENT, COUNT, 0), Some(GPU));
    assert_eq!(
        system_gpu_address(GPU, INCREMENT, COUNT, 3),
        Some(GPU + 0x60),
        "the last descriptor"
    );
    assert_eq!(
        system_gpu_address(GPU, INCREMENT, COUNT, 4),
        None,
        "one past the last"
    );
    assert_eq!(
        system_gpu_address(GPU, INCREMENT, 0, 0),
        None,
        "an empty heap has no descriptor"
    );
    assert_eq!(
        system_gpu_address(GPU, 0, COUNT, 1),
        None,
        "an increment of zero"
    );
    assert_eq!(
        system_gpu_address(u64::MAX - 0x40, INCREMENT, COUNT, 3),
        None,
        "past the largest address"
    );
    assert_eq!(
        system_gpu_address(u64::MAX - 0x60, INCREMENT, COUNT, 3),
        Some(u64::MAX),
        "the largest address"
    );
    assert_eq!(
        system_gpu_address(0, u32::MAX, u32::MAX, u32::MAX - 1),
        Some(0xffff_fffd_0000_0002),
        "the widest product"
    );
}

#[test]
fn a_served_gpu_start_is_its_cpu_start_plus_sixteen_and_decodes_back_only_as_gpu() {
    assert_eq!(served_gpu_start(0), Some((1 << 44) + 16));
    assert_eq!(served_gpu_start(3), Some((1 << 44) + 3 * (1 << 32) + 16));
    assert_eq!(
        served_gpu_start(u32::MAX - 4096),
        Some(u64::MAX - 0xffff_ffff + 16),
        "the last span"
    );
    assert_eq!(
        served_gpu_start(u32::MAX - 4095),
        None,
        "a span past the largest address"
    );
    assert_eq!(served_gpu_descriptor((1 << 44) + 16), Some((0, 0)));
    assert_eq!(
        served_gpu_descriptor((1 << 44) + 3 * (1 << 32) + 16 + 5 * 32),
        Some((3, 5))
    );
    assert_eq!(
        served_gpu_descriptor(1 << 44),
        None,
        "a CPU descriptor is no GPU one"
    );
    assert_eq!(
        served_descriptor((1 << 44) + 16),
        None,
        "nor a GPU descriptor a CPU one"
    );
    assert_eq!(
        served_gpu_descriptor((1 << 44) + 32),
        None,
        "between two GPU descriptors"
    );
    assert_eq!(served_gpu_descriptor(0), None);
    assert_eq!(served_gpu_descriptor(15), None, "below the offset");
    assert_eq!(served_gpu_descriptor(usize::MAX), None);
}
