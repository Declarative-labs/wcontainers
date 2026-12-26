//! Checks the assumed clauses against the standard library on every small case, and checks that each check refuses a wrong stand-in.
use std::alloc::AllocError;
use std::collections::TryReserveError;
use std::slice::GetDisjointMutError;
use std::sync::Arc;
use std::thread::{self, park_timeout};
use std::time::Duration;

use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate, AtomicU64};
use vstd::prelude::*;
use wcontainers_standard_library_assumptions::{
    copy_byte_slice, fill_array, insert_within_capacity_vector, new_ghost_atomic_bool,
    new_ghost_atomic_u64, new_vector, pop_vector, remove_vector, swap_remove_vector, try_new_arc,
    try_new_arc_ghost_atomic_bool, try_new_box, try_push_vector, try_reserve_vector,
    try_resize_byte_vector,
};
use wcontainers_standard_library_assumptions_conformance as suite;

/// The length of the arrays the checks of `map` and `fill_array` build.
const ARRAY_LENGTH: usize = suite::LONGEST_SLICE;

/// An invariant every value meets, for atomics the checks make; its meaning exists only for Verus, which never reads
/// this test.
struct AnyValue;

impl AtomicInvariantPredicate<(), bool, ()> for AnyValue {}

/// An atomic the checks make.
type CheckedAtomic = AtomicBool<(), (), AnyValue>;

fn make_atomic(value: bool) -> CheckedAtomic {
    new_ghost_atomic_bool::<(), (), AnyValue>(Ghost::assume_new(), value, Tracked::assume_new())
}

fn load_atomic(atomic: &CheckedAtomic) -> bool {
    atomic.load()
}

impl AtomicInvariantPredicate<(), u64, ()> for AnyValue {}

/// The atomic that `new_ghost_atomic_u64` makes for the checks, under an invariant that every value meets.
type CheckedAtomicU64 = AtomicU64<(), (), AnyValue>;

fn make_atomic_u64(value: u64) -> CheckedAtomicU64 {
    new_ghost_atomic_u64::<(), (), AnyValue>(Ghost::assume_new(), value, Tracked::assume_new())
}

fn load_atomic_u64(atomic: &CheckedAtomicU64) -> u64 {
    atomic.load()
}

/// Stands in for `get_disjoint_mut` and says every index is out of bounds.
fn get_disjoint_mut_refusing_all<const N: usize>(
    _slice: &mut [u64],
    _indices: [usize; N],
) -> Result<[&mut u64; N], GetDisjointMutError> {
    Err(GetDisjointMutError::IndexOutOfBounds)
}

#[test]
fn get_disjoint_mut_of_no_index() {
    let counts = suite::check_every_case::<0, _>(<[u64]>::get_disjoint_mut::<usize, 0>);
    assert_eq!(counts, [suite::LONGEST_SLICE + 1, 0, 0]);
}

#[test]
fn get_disjoint_mut_of_one_index() {
    let counts = suite::check_every_case::<1, _>(<[u64]>::get_disjoint_mut::<usize, 1>);
    assert!(counts[0] > 0 && counts[1] > 0);
    assert_eq!(counts[2], 0);
}

#[test]
fn get_disjoint_mut_of_two_indices() {
    let counts = suite::check_every_case::<2, _>(<[u64]>::get_disjoint_mut::<usize, 2>);
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
fn get_disjoint_mut_of_three_indices() {
    let counts = suite::check_every_case::<3, _>(<[u64]>::get_disjoint_mut::<usize, 3>);
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
fn get_disjoint_mut_of_five_indices() {
    let counts = suite::check_every_case::<5, _>(<[u64]>::get_disjoint_mut::<usize, 5>);
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
#[should_panic(expected = "IndexOutOfBounds with every index in bounds")]
fn get_disjoint_mut_check_refuses_a_stand_in_that_refuses_all() {
    suite::check_every_case::<1, _>(get_disjoint_mut_refusing_all::<1>);
}

#[test]
fn map_gives_the_function_of_each_element() {
    suite::check_map::<ARRAY_LENGTH, _>(|array, function| array.map(function));
}

#[test]
#[should_panic(expected = "an element is not the function's value")]
fn map_check_refuses_a_stand_in_that_reverses() {
    suite::check_map::<ARRAY_LENGTH, _>(|array, function| {
        let mut mapped = array.map(function);
        mapped.reverse();
        mapped
    });
}

#[test]
fn map_of_references_hands_back_the_same_places() {
    let mut storage = [Some(1u64), Some(2), Some(3)];
    let [a, b, c] = storage.each_mut();
    let unwrapped = [a, b, c].map(|entry| entry.as_mut().unwrap());
    let [x, y, z] = unwrapped;
    *x = 10;
    *y = 20;
    *z = 30;
    assert_eq!(storage, [Some(10), Some(20), Some(30)]);
}

#[test]
fn new_vector_is_empty() {
    suite::check_new_vector(new_vector::<u64>);
}

#[test]
#[should_panic(expected = "the new vector holds an element")]
fn new_vector_check_refuses_a_stand_in_with_an_element() {
    suite::check_new_vector(|| vec![suite::STORED_VALUES[0]]);
}

#[test]
fn vector_capacity_is_the_places_before_moving() {
    suite::check_vector_capacity(Vec::capacity);
}

#[test]
#[should_panic(expected = "the capacity is not the length plus the spare places")]
fn vector_capacity_check_refuses_a_stand_in_one_too_large() {
    suite::check_vector_capacity(|vector| vector.capacity() + 1);
}

#[test]
fn pop_hands_back_the_last() {
    suite::check_pop(pop_vector::<u64>);
}

#[test]
#[should_panic(expected = "pop did not hand back the last element")]
fn pop_check_refuses_a_stand_in_that_takes_the_first() {
    suite::check_pop(|vector| (!vector.is_empty()).then(|| vector.remove(0)));
}

#[test]
fn swap_remove_puts_the_last_in_the_place() {
    suite::check_swap_remove(swap_remove_vector::<u64>);
}

#[test]
#[should_panic(expected = "swap_remove did not put the last element in the place")]
fn swap_remove_check_refuses_a_stand_in_that_keeps_order() {
    suite::check_swap_remove(Vec::remove);
}

#[test]
fn remove_keeps_the_order() {
    suite::check_remove(remove_vector::<u64>);
}

#[test]
#[should_panic(expected = "remove did not keep the others in order")]
fn remove_check_refuses_a_stand_in_that_swaps() {
    suite::check_remove(Vec::swap_remove);
}

#[test]
fn insert_within_capacity_keeps_the_capacity() {
    suite::check_insert_within_capacity(insert_within_capacity_vector::<u64>);
}

#[test]
#[should_panic(expected = "insert changed the capacity")]
fn insert_within_capacity_check_refuses_a_stand_in_that_shrinks() {
    suite::check_insert_within_capacity(|vector, index, element| {
        vector.insert(index, element);
        vector.shrink_to_fit();
    });
}

#[test]
fn fill_array_fills_every_element() {
    suite::check_fill_array::<ARRAY_LENGTH, _>(fill_array::<u64, ARRAY_LENGTH>);
}

#[test]
#[should_panic(expected = "an element is not the value")]
fn fill_array_check_refuses_a_stand_in_that_counts() {
    suite::check_fill_array::<ARRAY_LENGTH, _>(|value| {
        std::array::from_fn(|index| value ^ index as u64)
    });
}

#[test]
fn copy_byte_slice_copies_every_byte() {
    suite::check_copy_byte_slice(copy_byte_slice);
}

#[test]
#[should_panic(expected = "the destination is not the source")]
fn copy_byte_slice_check_refuses_a_stand_in_that_leaves_the_last_byte() {
    suite::check_copy_byte_slice(|destination, source| {
        let copied = source.len().saturating_sub(1);
        destination[..copied].copy_from_slice(&source[..copied]);
    });
}

#[test]
fn try_reserve_holds_the_places_or_fails() {
    let counts = suite::check_try_reserve(try_reserve_vector::<u64>);
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
#[should_panic(expected = "the vector does not hold the additional places")]
fn try_reserve_check_refuses_a_stand_in_that_reserves_one_too_few() {
    suite::check_try_reserve(|vector, additional| {
        vector.try_reserve_exact(additional.saturating_sub(1))
    });
}

#[test]
fn try_push_appends() {
    suite::check_try_push(try_push_vector::<u64>);
}

#[test]
#[should_panic(expected = "push did not append the value")]
fn try_push_check_refuses_a_stand_in_that_appends_twice() {
    suite::check_try_push(|vector, value| {
        vector.push(value);
        vector.push(value);
        Ok(())
    });
}

#[test]
#[should_panic(expected = "a failed push changed the vector")]
fn try_push_check_refuses_a_stand_in_that_fails_after_appending() {
    suite::check_try_push(|vector, value| {
        vector.push(value);
        let error: TryReserveError = Vec::<u64>::new().try_reserve(usize::MAX).unwrap_err();
        Err((error, value))
    });
}

#[test]
fn try_resize_appends_the_byte_or_fails() {
    let counts = suite::check_try_resize(try_resize_byte_vector);
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
#[should_panic(expected = "an added byte is not the value")]
fn try_resize_check_refuses_a_stand_in_with_another_byte() {
    suite::check_try_resize(|vector, length, value| {
        vector.try_reserve(length - vector.len())?;
        vector.resize(length, value.wrapping_add(1));
        Ok(())
    });
}

#[test]
fn try_new_box_holds_the_value() {
    suite::check_try_new_box(try_new_box::<u64>, suite::STORED_VALUES);
    suite::check_try_new_box(try_new_box::<()>, [()]);
}

#[test]
#[should_panic(expected = "the box holds another value")]
fn try_new_box_check_refuses_a_stand_in_with_another_value() {
    suite::check_try_new_box(
        |value: u64| Ok::<_, (AllocError, u64)>(Box::new(value ^ 1)),
        suite::STORED_VALUES,
    );
}

#[test]
#[should_panic(expected = "the failure handed back another value")]
fn try_new_box_check_refuses_a_stand_in_that_loses_the_value() {
    suite::check_try_new_box(
        |value: u64| Err::<Box<u64>, _>((AllocError, value ^ 1)),
        suite::STORED_VALUES,
    );
}

#[test]
fn new_ghost_atomic_bool_holds_the_value() {
    suite::check_new_atomic(make_atomic, load_atomic);
}

#[test]
#[should_panic(expected = "the atomic holds another value")]
fn new_ghost_atomic_bool_check_refuses_a_stand_in_with_the_other_value() {
    suite::check_new_atomic(|value: bool| make_atomic(!value), load_atomic);
}

#[test]
fn new_ghost_atomic_u64_holds_the_value() {
    suite::check_new_atomic_u64(make_atomic_u64, load_atomic_u64);
}

#[test]
#[should_panic(expected = "the atomic holds another value")]
fn new_ghost_atomic_u64_check_refuses_a_stand_in_with_another_value() {
    suite::check_new_atomic_u64(|value: u64| make_atomic_u64(value ^ 1), load_atomic_u64);
}

#[test]
fn try_new_arc_shares_the_value() {
    suite::check_try_new_arc(make_atomic, load_atomic, try_new_arc);
}

#[test]
fn try_new_arc_ghost_atomic_bool_shares_the_atomic() {
    suite::check_try_new_arc(make_atomic, load_atomic, try_new_arc_ghost_atomic_bool);
}

#[test]
#[should_panic(expected = "the shared atomic holds another value")]
fn try_new_arc_check_refuses_a_stand_in_with_a_new_atomic() {
    suite::check_try_new_arc(make_atomic, load_atomic, |atomic: CheckedAtomic| {
        Ok::<_, AllocError>(Arc::new(make_atomic(!load_atomic(&atomic))))
    });
}

#[test]
fn a_duration_of_any_nanoseconds_never_unwinds() {
    for nanoseconds in suite::STORED_VALUES {
        assert_eq!(
            Duration::from_nanos(nanoseconds).as_nanos(),
            u128::from(nanoseconds)
        );
    }
}

#[test]
fn park_timeout_for_any_duration_and_unpark_never_unwind() {
    let durations = [
        Duration::ZERO,
        Duration::from_nanos(u64::MAX),
        Duration::MAX,
    ];
    for longest in durations {
        // It returns at once, because the thread has been unparked before.
        thread::current().unpark();
        park_timeout(longest);
        let parked = thread::spawn(move || park_timeout(longest));
        let parked_thread = parked.thread().clone();
        while !parked.is_finished() {
            parked_thread.unpark();
            thread::yield_now();
        }
        parked.join().unwrap();
        // The thread has ended.
        parked_thread.unpark();
    }
}
