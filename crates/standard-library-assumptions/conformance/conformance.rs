//! Runs the standard library's own functions and checks every clause that crates/standard-library-assumptions assumes of them.
#![no_std]

use core::slice::GetDisjointMutError;

/// The largest slice the checks build, which with one more index past its end covers every case that small arrays reach.
pub const LONGEST_SLICE: usize = 5;

/// The value an element holds before a call, different for every position.
pub fn value_before(position: usize) -> u64 {
    position as u64
}

/// The value written through the reference at `index`, different from every value an element had before.
pub fn value_written(index: usize) -> u64 {
    (LONGEST_SLICE + 1 + index) as u64
}

/// Calls `get_disjoint_mut` on a slice of `length` elements and panics on the first assumed clause the result breaks.
pub fn check_get_disjoint_mut<const N: usize>(
    length: usize,
    indices: [usize; N],
) -> Result<(), GetDisjointMutError> {
    let mut storage = [0u64; LONGEST_SLICE];
    for (position, element) in storage.iter_mut().enumerate() {
        *element = value_before(position);
    }
    let before = storage;
    let slice = &mut storage[..length];
    let in_bounds = indices.iter().all(|index| *index < length);
    let overlapping =
        (0..N).any(|second| (0..second).any(|first| indices[first] == indices[second]));
    let found = slice.get_disjoint_mut(indices);
    let answer = match found {
        Ok(found) => {
            assert!(
                in_bounds,
                "Ok with an index out of bounds: {indices:?} on {length}"
            );
            assert!(!overlapping, "Ok with overlapping indices: {indices:?}");
            for (index, reference) in found.into_iter().enumerate() {
                assert_eq!(
                    *reference, before[indices[index]],
                    "the reference does not start as the element"
                );
                *reference = value_written(index);
            }
            Ok(())
        }
        Err(error) => {
            match error {
                GetDisjointMutError::IndexOutOfBounds => {
                    assert!(
                        !in_bounds,
                        "IndexOutOfBounds with every index in bounds: {indices:?} on {length}"
                    )
                }
                GetDisjointMutError::OverlappingIndices => {
                    assert!(
                        overlapping,
                        "OverlappingIndices with no two the same: {indices:?}"
                    )
                }
            }
            Err(error)
        }
    };
    assert_eq!(slice.len(), length, "the length changed");
    for position in 0..LONGEST_SLICE {
        let written = indices.iter().position(|index| *index == position);
        match (answer.is_ok(), written) {
            (true, Some(index)) => assert_eq!(
                storage[position],
                value_written(index),
                "a write did not reach the slice"
            ),
            _ => assert_eq!(
                storage[position], before[position],
                "an element no index reached changed"
            ),
        }
    }
    answer
}

/// Calls `check_get_disjoint_mut` for every array of `N` indices below `LONGEST_SLICE + 1` and every slice length, and counts the answers.
pub fn check_every_case<const N: usize>() -> [usize; 3] {
    let mut counts = [0usize; 3];
    let bound = LONGEST_SLICE + 1;
    let cases = bound.pow(N as u32);
    for length in 0..=LONGEST_SLICE {
        for case in 0..cases {
            let mut indices = [0usize; N];
            let mut rest = case;
            for index in indices.iter_mut() {
                *index = rest % bound;
                rest /= bound;
            }
            match check_get_disjoint_mut(length, indices) {
                Ok(()) => counts[0] += 1,
                Err(GetDisjointMutError::IndexOutOfBounds) => counts[1] += 1,
                Err(GetDisjointMutError::OverlappingIndices) => counts[2] += 1,
            }
        }
    }
    counts
}
