//! Checks the views over blocks of atomic bytes, as the cores of the software memory management unit make them: each byte reads
//! back what was last written to it, two allocations never share a byte, and plain code that reaches past a view's end or takes
//! back bytes of another allocation, which the interface forbids, stops there and never reaches the allocation made right after
//! it in the same block.
use std::panic::{AssertUnwindSafe, catch_unwind};

use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::LogicalCore;
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_atomic_byte_blocks::{StaticBytes, StaticCoreMemory};

/// The views the checks make.
type View = Counted<StaticBytes>;

/// How many bytes each view the owner's volatile bytes suite runs on holds.
const SUITE_LENGTH: u64 = u16::MAX as u64;

/// Makes a machine of `cores` cores over fresh blocks, each core pointed at an empty table, and returns its cores in order.
fn new_machine(cores: u64) -> Vec<SoftwareLogicalCore<View>> {
    let (memory, registry) = SoftwareMemory::new(cores);
    let table = SoftwareMemoryCapabilityTable::new(&memory).expect("an empty table");
    let kinds: Vec<u64> = (u64::MIN..cores).collect();
    let made = SoftwareLogicalCore::new_machine(
        registry,
        &kinds,
        StaticCoreMemory::for_cores(cores),
        &table,
    );
    assert_eq!(made.len() as u64, cores);
    made
}

/// Makes the one core of a new machine.
fn one_core() -> SoftwareLogicalCore<View> {
    new_machine(1).pop().expect("the machine has a core")
}

/// Makes a view of a new allocation of `length` bytes that the core makes.
fn view_of(core: &mut SoftwareLogicalCore<View>, length: u64) -> View {
    core.allocate(length).expect("the core allocates the bytes")
}

/// Reads back the byte at the position in all the memory the core has made, in the order it made it.
fn read_made_byte(core: &SoftwareLogicalCore<View>, position: usize) -> Option<u8> {
    core.host().read_made_byte(position)
}

/// Makes a view of `SUITE_LENGTH` bytes from the one core of a new machine, for the owner's volatile bytes suite.
fn suite_view() -> View {
    view_of(&mut one_core(), SUITE_LENGTH)
}

mod volatile_bytes_suite {
    use super::*;

    wcontainers_volatile_bytes_conformance::tests!(suite_view());

    wcontainers_volatile_bytes_conformance::shared_tests!(suite_view());
}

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
    let mut core = one_core();
    let first_block = view_of(&mut core, LENGTH * 2);
    let view = view_of(&mut core, LENGTH);
    let mut neighbour = view_of(&mut core, LENGTH);
    neighbour.write_at(0, &[NEIGHBOUR_BYTE; LENGTH_BYTES]);
    // The neighbour's first byte is the byte right after the view's last, in the order the core made its memory.
    let view_end = (first_block.len() + view.len()) as usize;
    assert_eq!(read_made_byte(&core, view_end), Some(NEIGHBOUR_BYTE));
    assert_eq!(read_made_byte(&core, view_end - 1), Some(u8::MIN));
    (core, view, neighbour)
}

/// Makes a core's view of the first `LENGTH` bytes of an allocation of two views' worth, and the rest of that allocation right
/// after it, filled with `NEIGHBOUR_BYTE`: the same bytes of the same block as `view_with_a_neighbour`, but one allocation, so that
/// only the view's own end, not its allocation's, stops a reach past it.
fn view_with_its_rest() -> (SoftwareLogicalCore<View>, View, View) {
    let mut core = one_core();
    let first_block = view_of(&mut core, LENGTH * 2);
    let mut view = view_of(&mut core, LENGTH * 2);
    let mut rest = view.split_off(LENGTH);
    rest.write_at(0, &[NEIGHBOUR_BYTE; LENGTH_BYTES]);
    let view_end = (first_block.len() + view.len()) as usize;
    assert_eq!(read_made_byte(&core, view_end), Some(NEIGHBOUR_BYTE));
    assert_eq!(read_made_byte(&core, view_end - 1), Some(u8::MIN));
    (core, view, rest)
}

/// A view and, right after it in the same block, the next allocation, and then the rest of the view's own allocation.
fn views_with_what_follows() -> [(SoftwareLogicalCore<View>, View, View); 2] {
    [view_with_a_neighbour(), view_with_its_rest()]
}

/// Checks that the neighbour still holds only what it was filled with, read through it and through the core's own record of the
/// memory it made, which reads the block and shares no code with the views.
fn neighbour_is_untouched(core: &SoftwareLogicalCore<View>, neighbour: &View) {
    assert_eq!(
        neighbour.read_array_at::<LENGTH_BYTES>(0),
        [NEIGHBOUR_BYTE; LENGTH_BYTES],
        "a call past the view's end reached the bytes right after it"
    );
    let neighbour_start = (LENGTH * 3) as usize;
    for position in neighbour_start..neighbour_start + LENGTH_BYTES {
        assert_eq!(read_made_byte(core, position), Some(NEIGHBOUR_BYTE));
    }
}

#[test]
fn reads_back_each_byte_written_and_keeps_allocations_apart() {
    let mut core = one_core();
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
    let mut core = one_core();
    let mut view = view_of(&mut core, LENGTH);
    // An array of four bytes at the second byte, then a buffer of three at the sixth: each byte is read back alone, and through
    // the core's own record of the memory it made, which reads the block and shares no code with the view.
    view.write_array_at(1, [0x11, 0x22, 0x33, 0x44]);
    view.write_at(5, &[0x55, 0x66, 0x77]);
    let expected = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
    for (offset, byte) in expected.into_iter().enumerate() {
        assert_eq!(view.read_array_at::<1>(offset as u64), [byte]);
        assert_eq!(read_made_byte(&core, offset), Some(byte));
    }
    // An array as long as the view, written at its start.
    view.write_array_at(0, [0xF0, 0xE1, 0xD2, 0xC3, 0xB4, 0xA5, 0x96, 0x87]);
    for (offset, byte) in [0xF0, 0xE1, 0xD2, 0xC3, 0xB4, 0xA5, 0x96, 0x87]
        .into_iter()
        .enumerate()
    {
        assert_eq!(read_made_byte(&core, offset), Some(byte));
    }
}

#[test]
fn stops_plain_code_that_reaches_one_byte_past_a_views_end_before_the_bytes_after_it() {
    for (core, mut view, mut neighbour) in views_with_what_follows() {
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
}

#[test]
fn stops_a_slice_that_reaches_past_its_view_before_it_is_used() {
    for (core, mut view, neighbour) in views_with_what_follows() {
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
}

#[test]
fn stops_taking_back_bytes_that_are_not_right_after_a_view() {
    let mut core = one_core();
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
fn stops_taking_back_bytes_of_another_block_that_start_where_a_view_ends_by_number() {
    let mut core = one_core();
    let half = LENGTH / 2;
    // The first allocation fills a block of `LENGTH`; the next block holds as much as all taken before, `LENGTH`, and its two
    // halves are the next two allocations, so the second of them starts at `half` in that block.
    let mut front = view_of(&mut core, LENGTH);
    let _first_half_of_the_second_block = view_of(&mut core, half);
    let mut elsewhere = view_of(&mut core, half);
    elsewhere.write_at(0, &[NEIGHBOUR_BYTE]);
    let elsewhere_position = (LENGTH + half) as usize;
    assert_eq!(
        read_made_byte(&core, elsewhere_position),
        Some(NEIGHBOUR_BYTE)
    );
    assert_eq!(read_made_byte(&core, elsewhere_position - 1), Some(u8::MIN));
    // The front half of the first block ends at `half`, the number the other block's view starts at.
    let back = front.split_off(half);
    assert!(stops(|| front.unsplit(elsewhere)));
    assert_eq!(front.len(), half);
    assert!(stops(|| front.write_array_at(half, [1])));
    // Its own back half, in its own block right after it, is taken back.
    front.unsplit(back);
    assert_eq!(front.len(), LENGTH);
}

#[test]
fn stops_taking_back_the_allocation_made_right_after_a_view_in_the_same_block() {
    let (core, mut view, mut neighbour) = view_with_a_neighbour();
    // The neighbour starts right where the view ends in the block, but it is another allocation.
    let whole_neighbour = neighbour.slice(0, LENGTH);
    assert!(stops(|| view.unsplit(whole_neighbour)));
    assert_eq!(view.len(), LENGTH);
    assert!(stops(|| view.write_array_at(LENGTH, [0x11])));
    // Cut the view at its half and take the neighbour's back half: that starts, in its own allocation, where the view's front half
    // ends in the view's, so only the allocations differ.
    let half = LENGTH / 2;
    let back = view.split_off(half);
    let neighbours_back = neighbour.slice(half, LENGTH - half);
    assert!(stops(|| view.unsplit(neighbours_back)));
    assert_eq!(view.len(), half);
    assert!(stops(|| view.write_array_at(half, [0x11])));
    neighbour_is_untouched(&core, &neighbour);
    // The view's own back half is taken back.
    view.unsplit(back);
    assert_eq!(view.len(), LENGTH);
}

#[test]
fn stops_an_allocation_of_no_bytes_taking_the_allocation_made_right_after_it() {
    let mut core = one_core();
    // The first allocation fills a block of two views' worth; the next block holds as much, `LENGTH` bytes for the first view of
    // it, none at `LENGTH`, and then `LENGTH` more from that same byte.
    let _first_block = view_of(&mut core, LENGTH * 2);
    let mut before = view_of(&mut core, LENGTH);
    let mut empty = view_of(&mut core, 0);
    let mut next = view_of(&mut core, LENGTH);
    next.write_at(0, &[NEIGHBOUR_BYTE; LENGTH_BYTES]);
    let next_start = (LENGTH * 3) as usize;
    assert_eq!(read_made_byte(&core, next_start), Some(NEIGHBOUR_BYTE));
    assert_eq!(read_made_byte(&core, next_start - 1), Some(u8::MIN));
    // The allocation of no bytes and the next one start at the same byte, and the next one starts at the start of its allocation,
    // where the empty view ends.
    let taken = next.slice(0, LENGTH);
    assert!(stops(|| empty.unsplit(taken)));
    assert_eq!(empty.len(), 0);
    assert!(stops(|| {
        empty.read_array_at::<1>(0);
    }));
    // Nor does the allocation before it take the allocation of no bytes, from a front of no bytes that ends where that one starts.
    let all_of_before = before.split_off(0);
    let empty_again = empty.slice(0, 0);
    assert!(stops(|| before.unsplit(empty_again)));
    assert_eq!(before.len(), 0);
    before.unsplit(all_of_before);
    assert_eq!(before.len(), LENGTH);
    // With the block full, another allocation of no bytes sits at its end: two allocations of no bytes at different bytes are
    // different allocations.
    let mut empty_at_the_end = view_of(&mut core, 0);
    let other_empty = empty_at_the_end.slice(0, 0);
    assert!(stops(|| empty.unsplit(other_empty)));
    assert_eq!(read_made_byte(&core, next_start + LENGTH_BYTES), None);
    assert_eq!(
        next.read_array_at::<LENGTH_BYTES>(0),
        [NEIGHBOUR_BYTE; LENGTH_BYTES]
    );
    for position in next_start..next_start + LENGTH_BYTES {
        assert_eq!(read_made_byte(&core, position), Some(NEIGHBOUR_BYTE));
    }
}

#[test]
fn stops_taking_back_bytes_that_start_inside_a_view() {
    let mut core = one_core();
    let mut view = view_of(&mut core, LENGTH);
    let half = LENGTH / 2;
    let back = view.split_off(half);
    // Bytes of the same allocation that start one byte into the view, not right after it.
    let inside = view.slice(1, 1);
    assert!(stops(|| view.unsplit(inside)));
    assert_eq!(view.len(), half);
    view.unsplit(back);
    assert_eq!(view.len(), LENGTH);
}

#[test]
fn stops_an_offset_whose_end_wraps_past_the_largest_number_on_a_view_inside_its_block() {
    // The neighbour starts `LENGTH` bytes into its block, and the rest `LENGTH` bytes into its allocation, so an end that wrapped
    // would land on the view right before it.
    for (core, mut view, mut neighbour) in views_with_what_follows() {
        view.write_at(0, &[0x3C; LENGTH_BYTES]);
        assert!(stops(|| {
            neighbour.read_array_at::<1>(u64::MAX);
        }));
        assert!(stops(|| neighbour.write_array_at(u64::MAX, [1])));
        assert!(stops(|| neighbour.write_at(u64::MAX, &[1])));
        let source = view.slice(0, LENGTH);
        assert!(stops(|| neighbour.copy_from(0, &source, u64::MAX, 1)));
        assert!(stops(|| view.copy_from(0, &neighbour, u64::MAX, 1)));
        assert!(stops(|| {
            neighbour.slice(u64::MAX, 1);
        }));
        assert_eq!(view.read_array_at::<LENGTH_BYTES>(0), [0x3C; LENGTH_BYTES]);
        neighbour_is_untouched(&core, &neighbour);
    }
}

#[test]
fn stops_a_copy_whose_source_alone_reaches_past_its_end() {
    for (core, mut view, mut neighbour) in views_with_what_follows() {
        // The target range lies inside the neighbour; the source range runs one byte past the view, onto the neighbour's first byte.
        let source = view.slice(0, LENGTH);
        assert!(stops(|| neighbour.copy_from(0, &source, LENGTH - 1, 2)));
        assert!(stops(|| neighbour.copy_from(0, &source, LENGTH, 1)));
        neighbour_is_untouched(&core, &neighbour);
    }
}

#[test]
fn hands_out_the_bytes_of_each_block_in_order_and_starts_a_block_only_when_one_is_full() {
    let mut core = one_core();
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
        .map(|position| read_made_byte(&core, position))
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
    let mut cores = new_machine(2);
    let mut first = view_of(&mut cores[0], LENGTH);
    let mut second = view_of(&mut cores[1], LENGTH);
    first.write_at(0, &[1; LENGTH_BYTES]);
    second.write_at(0, &[2; LENGTH_BYTES]);
    assert_eq!(read_made_byte(&cores[0], 0), Some(1));
    assert_eq!(read_made_byte(&cores[1], 0), Some(2));
    assert_eq!(read_made_byte(&cores[0], LENGTH_BYTES), None);
    cores[0].deallocate(first);
    cores[1].deallocate(second);
}

#[test]
fn allocates_no_bytes_before_and_after_the_core_has_a_block() {
    let mut core = one_core();
    let empty = view_of(&mut core, 0);
    assert_eq!(empty.len(), 0);
    // No block was taken for it.
    assert_eq!(read_made_byte(&core, 0), None);
    let mut view = view_of(&mut core, LENGTH);
    let again = view_of(&mut core, 0);
    assert_eq!(again.len(), 0);
    // The allocation of no bytes took none: the view starts at the first byte the core made, and the allocation of no bytes after
    // it, with the block full, took no new block.
    view.write_at(0, &[0x77; LENGTH_BYTES]);
    assert_eq!(read_made_byte(&core, 0), Some(0x77));
    assert_eq!(read_made_byte(&core, LENGTH_BYTES - 1), Some(0x77));
    assert_eq!(read_made_byte(&core, LENGTH_BYTES), None);
    core.deallocate(empty);
    core.deallocate(again);
}
