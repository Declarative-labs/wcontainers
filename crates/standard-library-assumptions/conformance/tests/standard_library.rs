//! Checks the assumed clauses against the standard library on every small case.
use wcontainers_standard_library_assumptions_conformance::{LONGEST_SLICE, check_every_case};

#[test]
fn get_disjoint_mut_of_no_index() {
    let counts = check_every_case::<0>();
    assert_eq!(counts, [LONGEST_SLICE + 1, 0, 0]);
}

#[test]
fn get_disjoint_mut_of_one_index() {
    let counts = check_every_case::<1>();
    assert!(counts[0] > 0 && counts[1] > 0);
    assert_eq!(counts[2], 0);
}

#[test]
fn get_disjoint_mut_of_two_indices() {
    let counts = check_every_case::<2>();
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
fn get_disjoint_mut_of_three_indices() {
    let counts = check_every_case::<3>();
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
fn get_disjoint_mut_of_five_indices() {
    let counts = check_every_case::<5>();
    assert!(counts.iter().all(|count| *count > 0));
}

#[test]
fn map_calls_the_function_on_each_element_in_order() {
    let mut calls = Vec::new();
    let mapped = [3u64, 1, 4, 1, 5].map(|element| {
        calls.push(element);
        element * 2
    });
    assert_eq!(mapped, [6, 2, 8, 2, 10]);
    assert_eq!(calls, [3, 1, 4, 1, 5]);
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
