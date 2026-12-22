//! Runs the standard library's own functions and checks every clause that crates/standard-library-assumptions assumes of them.
#![no_std]

extern crate alloc;

#[cfg(kani)]
mod proofs;

use alloc::boxed::Box;
use alloc::collections::TryReserveError;
use alloc::sync::Arc;
use alloc::task::Wake;
use alloc::vec::Vec;
use core::slice::GetDisjointMutError;
use core::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use core::task::{Context, Waker};

/// The largest slice the checks build, which with one more index past its end covers every case that small arrays reach.
pub const LONGEST_SLICE: usize = 5;

/// The values the checks store, from the smallest to the largest of their type.
pub const STORED_VALUES: [u64; 3] = [u64::MIN, LONGEST_SLICE as u64, u64::MAX];

/// The byte values the checks write, from the smallest to the largest of their type.
const STORED_BYTES: [u8; 3] = [u8::MIN, LONGEST_SLICE as u8, u8::MAX];

/// The value an element holds before a call, different for every position.
pub fn value_before(position: usize) -> u64 {
    position as u64
}

/// The value written through the reference at `index`, different from every value an element had before.
pub fn value_written(index: usize) -> u64 {
    (LONGEST_SLICE + 1 + index) as u64
}

/// Builds the vector of `length` elements the checks start from, each holding `value_before` of its position.
pub fn vector_before(length: usize) -> Vec<u64> {
    (0..length).map(value_before).collect()
}

/// Calls `get_disjoint_mut` on a slice of `length` elements and panics on the first assumed clause the result breaks.
pub fn check_get_disjoint_mut<const N: usize>(
    get_disjoint_mut: &mut impl for<'slice> FnMut(
        &'slice mut [u64],
        [usize; N],
    )
        -> Result<[&'slice mut u64; N], GetDisjointMutError>,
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
    let found = get_disjoint_mut(slice, indices);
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
pub fn check_every_case<const N: usize, Operation>(mut get_disjoint_mut: Operation) -> [usize; 3]
where
    Operation: for<'slice> FnMut(
        &'slice mut [u64],
        [usize; N],
    ) -> Result<[&'slice mut u64; N], GetDisjointMutError>,
{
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
            match check_get_disjoint_mut(&mut get_disjoint_mut, length, indices) {
                Ok(()) => counts[0] += 1,
                Err(GetDisjointMutError::IndexOutOfBounds) => counts[1] += 1,
                Err(GetDisjointMutError::OverlappingIndices) => counts[2] += 1,
            }
        }
    }
    counts
}

/// Checks that each mapped element is the function's value of the element at its place.
pub fn check_map<const N: usize, Map>(map: Map)
where
    Map: Fn([u64; N], &mut dyn FnMut(u64) -> u64) -> [u64; N],
{
    let array: [u64; N] = core::array::from_fn(value_before);
    let shifted = |element: u64| element + value_written(0);
    let mut function = shifted;
    let mapped = map(array, &mut function);
    for (index, element) in array.iter().enumerate() {
        assert_eq!(
            mapped[index],
            shifted(*element),
            "an element is not the function's value"
        );
    }
}

/// Counts the wakes of the task it stands for.
struct CountedTask {
    wakes: AtomicUsize,
}

impl Wake for CountedTask {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, SeqCst);
    }
}

/// Makes a waker of a counted task, and gives back both.
fn counted_waker() -> (Waker, Arc<CountedTask>) {
    let task = Arc::new(CountedTask {
        wakes: AtomicUsize::new(0),
    });
    (Waker::from(task.clone()), task)
}

/// Checks that the waker a context hands out is the one it was made from.
pub fn check_context_waker(
    waker_of: impl for<'context, 'waker> Fn(&'context Context<'waker>) -> &'waker Waker,
) {
    let (waker, _task) = counted_waker();
    let context = Context::from_waker(&waker);
    let handed_out = waker_of(&context);
    assert!(
        handed_out.data() == waker.data() && handed_out.vtable() == waker.vtable(),
        "the context hands out another waker"
    );
}

/// Checks that a waker and its clone wake the same task and that wakers of two tasks do not.
pub fn check_will_wake(will_wake: impl Fn(&Waker, &Waker) -> bool) {
    let (first, _first_task) = counted_waker();
    let (second, _second_task) = counted_waker();
    assert!(
        will_wake(&first, &first.clone()),
        "a clone does not wake the same task"
    );
    assert!(
        !will_wake(&first, &second),
        "wakers of two tasks wake the same task"
    );
}

/// Checks that waking wakes the task once.
pub fn check_wake(wake: impl Fn(Waker)) {
    let (waker, task) = counted_waker();
    wake(waker);
    assert_eq!(task.wakes.load(SeqCst), 1, "the task was not woken once");
}

/// Checks that a new vector holds nothing and allocates nothing.
pub fn check_new_vector(new: impl Fn() -> Vec<u64>) {
    let made = new();
    assert!(made.is_empty(), "the new vector holds an element");
    assert_eq!(made.capacity(), 0, "the new vector allocated");
}

/// Checks that the stated capacity is the length plus the spare places and that filling it keeps the buffer in place.
pub fn check_vector_capacity(capacity: impl Fn(&Vec<u64>) -> usize) {
    for length in 0..=LONGEST_SLICE {
        let mut vector = vector_before(length);
        vector.reserve(LONGEST_SLICE);
        let stated = capacity(&vector);
        assert_eq!(
            stated,
            vector.len() + vector.spare_capacity_mut().len(),
            "the capacity is not the length plus the spare places"
        );
        let buffer = vector.as_ptr();
        while vector.len() < stated {
            vector.push(value_written(vector.len()));
        }
        assert_eq!(
            vector.as_ptr(),
            buffer,
            "the vector moved before it held its capacity"
        );
    }
}

/// Checks that popping hands back the last element and leaves the rest, or leaves an empty vector as it was.
pub fn check_pop(pop: impl Fn(&mut Vec<u64>) -> Option<u64>) {
    for length in 0..=LONGEST_SLICE {
        let before = vector_before(length);
        let mut vector = before.clone();
        let value = pop(&mut vector);
        match before.split_last() {
            Some((last, rest)) => {
                assert_eq!(value, Some(*last), "pop did not hand back the last element");
                assert_eq!(vector, rest, "pop did not leave the other elements");
            }
            None => {
                assert_eq!(value, None, "pop handed back an element of an empty vector");
                assert_eq!(vector, before, "pop changed an empty vector");
            }
        }
    }
}

/// Checks that swap-removing hands back the element and puts the last one in its place.
pub fn check_swap_remove(swap_remove: impl Fn(&mut Vec<u64>, usize) -> u64) {
    for length in 1..=LONGEST_SLICE {
        let before = vector_before(length);
        let last = length - 1;
        for index in 0..length {
            let mut vector = before.clone();
            let element = swap_remove(&mut vector, index);
            let expected: Vec<u64> = (0..last)
                .map(|position| {
                    if position == index {
                        before[last]
                    } else {
                        before[position]
                    }
                })
                .collect();
            assert_eq!(
                element, before[index],
                "swap_remove handed back another element"
            );
            assert_eq!(
                vector, expected,
                "swap_remove did not put the last element in the place"
            );
        }
    }
}

/// Checks that removing hands back the element and keeps the others in order.
pub fn check_remove(remove: impl Fn(&mut Vec<u64>, usize) -> u64) {
    for length in 1..=LONGEST_SLICE {
        let before = vector_before(length);
        for index in 0..length {
            let mut vector = before.clone();
            let element = remove(&mut vector, index);
            let expected: Vec<u64> = before[..index]
                .iter()
                .chain(&before[index + 1..])
                .copied()
                .collect();
            assert_eq!(element, before[index], "remove handed back another element");
            assert_eq!(vector, expected, "remove did not keep the others in order");
        }
    }
}

/// Checks that inserting below the capacity puts the element in its place and keeps the capacity and the buffer.
pub fn check_insert_within_capacity(insert: impl Fn(&mut Vec<u64>, usize, u64)) {
    for length in 0..=LONGEST_SLICE {
        for index in 0..=length {
            let mut vector = Vec::with_capacity(LONGEST_SLICE + 1);
            vector.extend(vector_before(length));
            let before = vector.clone();
            let capacity = vector.capacity();
            let buffer = vector.as_ptr();
            let element = value_written(index);
            insert(&mut vector, index, element);
            let expected: Vec<u64> = before[..index]
                .iter()
                .copied()
                .chain([element])
                .chain(before[index..].iter().copied())
                .collect();
            assert_eq!(
                vector, expected,
                "insert did not put the element in its place"
            );
            assert_eq!(vector.capacity(), capacity, "insert changed the capacity");
            assert_eq!(vector.as_ptr(), buffer, "insert moved the buffer");
        }
    }
}

/// Checks that every element of the filled array is the value.
pub fn check_fill_array<const N: usize, Fill>(fill: Fill)
where
    Fill: Fn(u64) -> [u64; N],
{
    for value in STORED_VALUES {
        assert!(
            fill(value).iter().all(|element| *element == value),
            "an element is not the value"
        );
    }
}

/// Checks that copying between byte slices of equal length leaves the destination equal to the source.
pub fn check_copy_byte_slice(copy: impl Fn(&mut [u8], &[u8])) {
    for length in 0..=LONGEST_SLICE {
        for value in STORED_BYTES {
            let source: Vec<u8> = (0..length).map(|position| value ^ position as u8).collect();
            let mut destination: Vec<u8> = source.iter().map(|byte| !byte).collect();
            copy(&mut destination, &source);
            assert_eq!(destination, source, "the destination is not the source");
        }
    }
}

/// Checks that reserving leaves the elements and, when it succeeds, holds the additional places; counts successes and failures.
pub fn check_try_reserve(
    try_reserve: impl Fn(&mut Vec<u64>, usize) -> Result<(), TryReserveError>,
) -> [usize; 2] {
    let mut counts = [0usize; 2];
    for length in 0..=LONGEST_SLICE {
        for additional in [0, 1, LONGEST_SLICE, usize::MAX - length, usize::MAX] {
            let before = vector_before(length);
            let mut vector = before.clone();
            let reserved = try_reserve(&mut vector, additional);
            assert_eq!(vector, before, "reserving changed the elements");
            match reserved {
                Ok(()) => {
                    assert!(
                        vector.capacity() >= length + additional,
                        "the vector does not hold the additional places"
                    );
                    counts[0] += 1;
                }
                Err(_) => counts[1] += 1,
            }
        }
    }
    counts
}

/// Checks that a fallible push appends the value, or hands it back and leaves the vector as it was.
pub fn check_try_push(try_push: impl Fn(&mut Vec<u64>, u64) -> Result<(), (TryReserveError, u64)>) {
    for length in 0..=LONGEST_SLICE {
        let before = vector_before(length);
        let mut vector = before.clone();
        let value = value_written(length);
        match try_push(&mut vector, value) {
            Ok(()) => {
                let expected: Vec<u64> = before.iter().copied().chain([value]).collect();
                assert_eq!(vector, expected, "push did not append the value");
            }
            Err((_, returned)) => {
                assert_eq!(returned, value, "push handed back another value");
                assert_eq!(vector, before, "a failed push changed the vector");
            }
        }
    }
}

/// Checks that a fallible resize appends copies of the byte, or leaves the vector as it was; counts successes and failures.
pub fn check_try_resize(
    try_resize: impl Fn(&mut Vec<u8>, usize, u8) -> Result<(), TryReserveError>,
) -> [usize; 2] {
    let mut counts = [0usize; 2];
    for length in 0..=LONGEST_SLICE {
        for target in (length..=LONGEST_SLICE).chain([usize::MAX]) {
            for value in STORED_BYTES {
                let before: Vec<u8> = (0..length).map(|position| position as u8).collect();
                let mut vector = before.clone();
                match try_resize(&mut vector, target, value) {
                    Ok(()) => {
                        assert_eq!(vector.len(), target, "resize did not reach the length");
                        assert_eq!(vector[..length], before[..], "resize changed an element");
                        assert!(
                            vector[length..].iter().all(|byte| *byte == value),
                            "an added byte is not the value"
                        );
                        counts[0] += 1;
                    }
                    Err(_) => {
                        assert_eq!(vector, before, "a failed resize changed the vector");
                        counts[1] += 1;
                    }
                }
            }
        }
    }
    counts
}

/// Checks that a fallible box holds the value, or hands the value back.
pub fn check_try_new_box<Value, Error>(
    make: impl Fn(Value) -> Result<Box<Value>, (Error, Value)>,
    values: impl IntoIterator<Item = Value>,
) where
    Value: Clone + PartialEq + core::fmt::Debug,
{
    for value in values {
        match make(value.clone()) {
            Ok(boxed) => assert_eq!(*boxed, value, "the box holds another value"),
            Err((_, returned)) => {
                assert_eq!(returned, value, "the failure handed back another value")
            }
        }
    }
}

/// Checks that a new atomic holds the value it was made with.
pub fn check_new_atomic<Atomic>(make: impl Fn(bool) -> Atomic, load: impl Fn(&Atomic) -> bool) {
    for value in [false, true] {
        assert_eq!(load(&make(value)), value, "the atomic holds another value");
    }
}

/// Checks that a new 64-bit atomic holds the value it was made with.
pub fn check_new_atomic_u64<Atomic>(make: impl Fn(u64) -> Atomic, load: impl Fn(&Atomic) -> u64) {
    for value in STORED_VALUES {
        assert_eq!(load(&make(value)), value, "the atomic holds another value");
    }
}

/// Checks that a fallible shared atomic is the atomic it was made from.
pub fn check_try_new_arc<Atomic, Error>(
    make: impl Fn(bool) -> Atomic,
    load: impl Fn(&Atomic) -> bool,
    share: impl Fn(Atomic) -> Result<Arc<Atomic>, Error>,
) {
    for value in [false, true] {
        if let Ok(shared) = share(make(value)) {
            assert_eq!(
                load(&shared),
                value,
                "the shared atomic holds another value"
            );
        }
    }
}
