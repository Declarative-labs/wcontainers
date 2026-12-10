//! A search of every operation that checks its range, in the release build the tests run, where a sum past the top wraps.
//!
//! A read, a write, a copy, a slice, a split and taking bytes back stop when their bytes do not lie inside their view, and no byte
//! of the block changes; every other call returns and gives the stated view; and making an allocation gives exactly the length
//! asked, or none when no block can hold it.
//!
//! SEARCH EXHAUSTIVENESS FALLBACK: Kani 0.68 checks every `+` for overflow and stops the path there; no switch turns that off (a
//! profile setting, RUSTFLAGS, KANIFLAGS, `[profile.dev] overflow-checks = false` and `--no-overflow-checks` all still stop,
//! measured), so Kani's harnesses cannot see a release build where an index sum wraps around to bytes inside the allocation.
//! proptest runs that build instead, drawing each number from anywhere in its type and from next to both its ends, where a sum
//! wraps, most often from next to zero, where a call lands inside the allocation but past its view.
use super::*;
use proptest::prelude::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// How many bytes the allocation of the views holds; its neighbour in the same block holds as many.
const ALLOCATION: usize = 4;

/// How many cases each search draws, so that every run draws many times a call that lands inside the allocation past its view.
///
/// Such a call comes from a few draws in a hundred.
const CASES: u32 = 4096;

/// Draws any number of the type, or one next to either of its ends, most often next to zero.
fn any_u64() -> impl Strategy<Value = u64> {
    prop_oneof![
        1 => any::<u64>(),
        1 => (0..=8u64).prop_map(|step| u64::MAX - step),
        3 => 0..=8u64
    ]
}

/// Draws any length of the type, or one next to either of its ends, most often next to zero.
fn any_usize() -> impl Strategy<Value = usize> {
    prop_oneof![
        1 => any::<usize>(),
        1 => (0..=8usize).prop_map(|step| usize::MAX - step),
        3 => 0..=8usize
    ]
}

/// Draws a place and a length that end inside the allocation.
fn any_place() -> impl Strategy<Value = (usize, usize)> {
    (0..=ALLOCATION).prop_flat_map(|start| (Just(start), 0..=ALLOCATION - start))
}

/// Returns a core's memory whose last block holds the views' allocation and its neighbour, and a view of the first at the place.
///
/// Every byte of both allocations holds its place in the block plus one.
fn view_at((start, length): (usize, usize)) -> (StaticCoreMemory, StaticBytes) {
    let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
    let whole = memory
        .make(2 * ALLOCATION as u64, Ghost::assume_new())
        .unwrap();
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

/// Tells whether `count` bytes from `offset` lie inside a view of `length` bytes, in arithmetic that cannot wrap.
fn inside(offset: u64, count: u128, length: usize) -> bool {
    offset as u128 + count <= length as u128
}

/// Checks that the call returns when its bytes end inside its view, and otherwise stops with no byte of the block changed.
///
/// Every byte still holds its place plus one. A macro, so that the check is part of each search's own test.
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
    #![proptest_config(ProptestConfig::with_cases(CASES))]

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
            let sliced = view.slice_bare(offset, length);
            assert_eq!((sliced.start, sliced.length as u64), (view.start + offset as usize, length));
        });
    }

    #[test]
    fn a_split_stops_exactly_when_its_offset_is_past_the_views_end(place in any_place(), offset in any_u64()) {
        let (memory, mut view) = view_at(place);
        let fits = inside(offset, 0, view.length);
        assert_stops_exactly_outside!(memory, fits, || {
            let rest = view.split_off_bare(offset);
            assert_eq!((view.start, view.length as u64), (place.0, offset));
            assert_eq!((rest.start as u64, rest.length as u64), (place.0 as u64 + offset, place.1 as u64 - offset));
        });
        if !fits {
            assert_eq!((view.start, view.length), place);
        }
    }

    #[test]
    fn taking_back_stops_exactly_when_the_rest_is_not_right_after_the_view_in_its_allocation(
        place in any_place(),
        rest_place in any_place(),
        rest_in_neighbour in any::<bool>(),
    ) {
        let (memory, mut view) = view_at(place);
        let block = *memory.chunks.last().unwrap();
        let rest = StaticBytes {
            allocation: if rest_in_neighbour { &block[ALLOCATION..] } else { &block[..ALLOCATION] },
            start: rest_place.0,
            length: rest_place.1,
        };
        let fits = !rest_in_neighbour && rest_place.0 == place.0 + place.1;
        assert_stops_exactly_outside!(memory, fits, || view.unsplit_bare(rest));
        let length = if fits { place.1 + rest_place.1 } else { place.1 };
        assert_eq!((view.start, view.length), (place.0, length));
    }

    #[test]
    fn making_gives_the_length_asked_or_none_when_no_block_can_hold_it(
        length in prop_oneof![(isize::MAX as u64 + 1)..=u64::MAX, 0..=8u64],
    ) {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let made = memory.make(length, Ghost::assume_new());
        // A block holds at most `isize::MAX` bytes: https://doc.rust-lang.org/std/alloc/struct.Layout.html#method.array
        let holds = length <= isize::MAX as u64;
        assert_eq!(made.map(|bytes| (bytes.start, bytes.len())), holds.then_some((0, length)));
        assert_eq!(memory.chunks.len(), usize::from(holds && length > 0));
    }
}
