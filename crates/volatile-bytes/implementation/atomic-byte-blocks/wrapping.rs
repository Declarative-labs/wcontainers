//! A search, in the build the tests run (`cargo test --release`), where a sum past the largest number wraps instead of stopping:
//! every call whose bytes do not end inside its view stops, and no byte of the block changes; every other call returns.
//!
//! SEARCH EXHAUSTIVENESS FALLBACK: Kani 0.68 checks every `+` for overflow and stops the path there; no switch turns that off (a
//! profile setting, RUSTFLAGS, KANIFLAGS, `[profile.dev] overflow-checks = false` and `--no-overflow-checks` all still stop,
//! measured), so Kani's harnesses cannot see a release build where an index sum wraps around to bytes inside the allocation.
//! proptest runs that build instead, drawing each number from anywhere in its type and from next to both its ends, where a sum
//! wraps.
use super::*;
use proptest::prelude::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// How many bytes the allocation of the views holds; its neighbour in the same block holds as many.
const ALLOCATION: usize = 4;

/// Any number of the type, or one next to either of its ends.
fn any_u64() -> impl Strategy<Value = u64> {
    prop_oneof![
        any::<u64>(),
        (0..=8u64).prop_map(|step| u64::MAX - step),
        0..=8u64
    ]
}

/// Any length of the type, or one next to either of its ends.
fn any_usize() -> impl Strategy<Value = usize> {
    prop_oneof![
        any::<usize>(),
        (0..=8usize).prop_map(|step| usize::MAX - step),
        0..=8usize
    ]
}

/// A place and a length that end inside the allocation.
fn any_place() -> impl Strategy<Value = (usize, usize)> {
    (0..=ALLOCATION).prop_flat_map(|start| (Just(start), 0..=ALLOCATION - start))
}

/// A core's memory whose last block holds the allocation of the views and its neighbour, every byte of both set to its place in
/// the block plus one, and a view of the bytes at the place in the first of them.
fn view_at((start, length): (usize, usize)) -> (StaticCoreMemory, StaticBytes) {
    let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
    let whole = memory.allocate(2 * ALLOCATION as u64).unwrap();
    assert_eq!(whole.allocation.len(), 2 * ALLOCATION);
    assert!(
        start + length <= ALLOCATION,
        "the view lies inside its allocation"
    );
    for (place, byte) in whole.allocation.iter().enumerate() {
        byte.store(place as u8 + 1, Ordering::SeqCst);
    }
    let view = StaticBytes {
        allocation: &whole.allocation[..ALLOCATION],
        start,
        length,
    };
    (memory, view)
}

/// Whether `count` bytes from `offset` lie inside a view of `length` bytes, in arithmetic that cannot wrap.
fn inside(offset: u64, count: u128, length: usize) -> bool {
    offset as u128 + count <= length as u128
}

/// Checks that the call returns when its bytes end inside its view, and otherwise stops with every byte of the block still
/// holding its place plus one. A macro, so that the check is part of each search's own test.
macro_rules! assert_stops_exactly_outside {
    ($memory:expr, $inside:expr, $call:expr) => {
        let returned = catch_unwind(AssertUnwindSafe($call)).is_ok();
        assert_eq!(
            returned, $inside,
            "a call returned exactly when its bytes end inside its view"
        );
        if !$inside {
            for (place, byte) in $memory.chunks.last().unwrap().iter().enumerate() {
                assert_eq!(byte.load(Ordering::SeqCst), place as u8 + 1);
            }
        }
    };
}

proptest! {
    #[test]
    fn a_read_or_write_stops_exactly_when_it_does_not_end_inside_the_view(place in any_place(), offset in any_u64()) {
        let (memory, mut view) = view_at(place);
        let fits = inside(offset, 2, view.length);
        assert_stops_exactly_outside!(memory, fits, || {
            view.read_array_at::<2>(offset);
        });
        assert_stops_exactly_outside!(memory, fits, || view.write_array_at(offset, [0; 2]));
    }

    #[test]
    fn a_copy_stops_exactly_when_its_target_or_source_does_not_end_inside_its_view(
        place in any_place(),
        source_place in any_place(),
        offset in any_u64(),
        source_offset in any_u64(),
        length in any_usize(),
    ) {
        let (memory, mut target) = view_at(place);
        let source = StaticBytes {
            allocation: &memory.chunks.last().unwrap()[ALLOCATION..],
            start: source_place.0,
            length: source_place.1,
        };
        let fits = inside(offset, length as u128, target.length)
            && inside(source_offset, length as u128, source.length);
        assert_stops_exactly_outside!(memory, fits, || target.copy_from(offset, &source, source_offset, length));
    }

    #[test]
    fn a_slice_stops_exactly_when_it_does_not_end_inside_the_view(
        place in any_place(),
        offset in any_u64(),
        length in any_u64(),
    ) {
        let (memory, view) = view_at(place);
        let fits = inside(offset, length as u128, view.length);
        assert_stops_exactly_outside!(memory, fits, || {
            view.slice_bare(offset, length);
        });
    }
}
