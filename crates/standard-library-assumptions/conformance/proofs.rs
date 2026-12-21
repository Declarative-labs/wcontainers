//! Kani's harnesses on the standard library functions that the assumptions say never unwind.

use alloc::vec::Vec;
use core::slice::GetDisjointMutError;
use core::sync::atomic::{AtomicBool, Ordering::SeqCst};

/// The most elements a harness puts in a vector or slice.
const BOUND: usize = 4;

/// Makes a vector of any length up to `BOUND`, of any elements, with spare capacity `spare`.
fn any_vector(spare: usize) -> Vec<u64> {
    let length: usize = kani::any();
    kani::assume(length <= BOUND);
    let mut vector = Vec::with_capacity(BOUND + spare);
    for _ in 0..length {
        vector.push(kani::any());
    }
    vector
}

/// Tells whether two slices hold the same elements, compared one by one so the loop stays within the harness bound.
fn same<T: PartialEq>(first: &[T], second: &[T]) -> bool {
    first.len() == second.len() && (0..first.len()).all(|index| first[index] == second[index])
}

fn check_disjoint<const N: usize>() {
    let mut storage: [u64; BOUND] = kani::any();
    let before = storage;
    let length: usize = kani::any();
    kani::assume(length <= BOUND);
    let indices: [usize; N] = kani::any();
    let found = storage[..length].get_disjoint_mut(indices);
    let in_bounds = indices.iter().all(|index| *index < length);
    let mut overlapping = false;
    for second in 0..N {
        for first in 0..second {
            overlapping |= indices[first] == indices[second];
        }
    }
    match found {
        Ok(references) => {
            assert!(in_bounds && !overlapping);
            for (index, reference) in references.into_iter().enumerate() {
                assert!(*reference == before[indices[index]]);
            }
        }
        Err(GetDisjointMutError::IndexOutOfBounds) => assert!(!in_bounds),
        Err(GetDisjointMutError::OverlappingIndices) => assert!(overlapping),
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn get_disjoint_mut_of_two_indices_never_panics_and_keeps_its_clauses() {
    check_disjoint::<2>();
}

#[kani::proof]
#[kani::unwind(5)]
fn get_disjoint_mut_of_three_indices_never_panics_and_keeps_its_clauses() {
    check_disjoint::<3>();
}

#[kani::proof]
fn vec_new_never_panics_and_is_empty() {
    let made: Vec<u64> = Vec::new();
    assert!(made.is_empty() && made.capacity() == 0);
}

#[kani::proof]
#[kani::unwind(10)]
fn pop_never_panics_and_hands_back_the_last() {
    let mut vector = any_vector(0);
    let before = vector.clone();
    let value = vector.pop();
    match before.split_last() {
        Some((last, rest)) => assert!(value == Some(*last) && same(&vector, rest)),
        None => assert!(value.is_none() && vector.is_empty()),
    }
}

#[kani::proof]
#[kani::unwind(6)]
fn swap_remove_below_the_length_never_panics() {
    let mut vector = any_vector(0);
    let before = vector.clone();
    let index: usize = kani::any();
    kani::assume(index < vector.len());
    let element = vector.swap_remove(index);
    assert!(element == before[index] && vector.len() == before.len() - 1);
    if index < vector.len() {
        assert!(vector[index] == before[before.len() - 1]);
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn remove_below_the_length_never_panics() {
    let mut vector = any_vector(0);
    let before = vector.clone();
    let index: usize = kani::any();
    kani::assume(index < vector.len());
    let element = vector.remove(index);
    assert!(
        element == before[index]
            && same(&vector[..index], &before[..index])
            && same(&vector[index..], &before[index + 1..])
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn insert_below_the_capacity_never_panics_and_keeps_the_capacity() {
    let mut vector = any_vector(1);
    let capacity = vector.capacity();
    let index: usize = kani::any();
    kani::assume(index <= vector.len() && vector.len() < capacity);
    let element: u64 = kani::any();
    vector.insert(index, element);
    assert!(vector[index] == element && vector.capacity() == capacity);
}

#[kani::proof]
#[kani::unwind(5)]
fn from_fn_of_a_copy_never_panics_and_fills() {
    let value: u64 = kani::any();
    let filled: [u64; BOUND] = core::array::from_fn(|_| value);
    assert!(filled.iter().all(|element| *element == value));
}

#[kani::proof]
#[kani::unwind(5)]
fn copy_from_slice_of_equal_lengths_never_panics_and_copies() {
    let source: [u8; BOUND] = kani::any();
    let mut destination: [u8; BOUND] = kani::any();
    let length: usize = kani::any();
    kani::assume(length <= BOUND);
    destination[..length].copy_from_slice(&source[..length]);
    assert!(same(&destination[..length], &source[..length]));
}

#[kani::proof]
#[kani::unwind(10)]
fn try_reserve_never_panics_and_holds_the_places() {
    let mut vector = any_vector(0);
    let before = vector.clone();
    let additional: usize = kani::any();
    kani::assume(additional <= BOUND || additional > isize::MAX as usize);
    let reserved = vector.try_reserve(additional);
    assert!(same(&vector, &before));
    if reserved.is_ok() {
        assert!(vector.capacity() >= vector.len() + additional);
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn try_reserve_then_push_never_panics() {
    let mut vector = any_vector(0);
    let before = vector.clone();
    let value: u64 = kani::any();
    match vector.try_reserve(1) {
        Ok(()) => {
            vector.push(value);
            assert!(same(&vector[..before.len()], &before) && vector[before.len()] == value);
        }
        Err(_) => assert!(same(&vector, &before)),
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn try_reserve_then_resize_of_bytes_never_panics() {
    let length: usize = kani::any();
    kani::assume(length <= BOUND);
    let mut vector: Vec<u8> = Vec::new();
    for _ in 0..length {
        vector.push(kani::any());
    }
    let before = vector.clone();
    let target: usize = kani::any();
    kani::assume((length <= target && target <= 2 * BOUND) || target == usize::MAX);
    let value: u8 = kani::any();
    match vector.try_reserve(target - length) {
        Ok(()) => {
            vector.resize(target, value);
            assert!(vector.len() == target && same(&vector[..length], &before));
            assert!(vector[length..].iter().all(|byte| *byte == value));
        }
        Err(_) => assert!(same(&vector, &before)),
    }
}

#[kani::proof]
fn atomic_bool_new_never_panics_and_holds_the_value() {
    let value: bool = kani::any();
    assert!(AtomicBool::new(value).load(SeqCst) == value);
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(6)]
fn swap_remove_at_the_length_panics() {
    let mut vector = any_vector(0);
    let index = vector.len();
    vector.swap_remove(index);
}
