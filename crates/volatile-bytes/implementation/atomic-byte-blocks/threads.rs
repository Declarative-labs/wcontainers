//! Loom's thread-order models of the atomic bytes, with no bound on the orders tried.
//!
//! A model for each pair of operations two threads can run at once on the same bytes tries every order of their loads and stores.
//! Two more run a copy inside one allocation that overlaps itself beside a write over its bytes, and two parts of one allocation,
//! and its neighbour, on two threads. Every model runs at each view length up to `LENGTH`, shortest first.
//!
//! The operations that touch bytes are a read, a write and a copy, which reads its source and writes its target; every pair of
//! them on the same bytes has a model below:
//!
//! | pair on the same bytes             | model                                  |
//! |------------------------------------|----------------------------------------|
//! | read, read                         | `two_reads`                            |
//! | read, write                        | `a_read_beside_a_write`                |
//! | read, copy's source                | `a_read_of_a_copys_source`             |
//! | read, copy's target                | `a_read_of_a_copys_target`             |
//! | write, write                       | `two_writes`                           |
//! | write, copy's source               | `a_write_to_a_copys_source`            |
//! | write, copy's target               | `a_write_to_a_copys_target`            |
//! | copy's source, copy's source       | `two_copies_from_one_source`           |
//! | copy's source, copy's target       | `a_copy_from_another_copys_target`     |
//! | copy's target, copy's target       | `two_copies_into_one_target`           |
//! | both, each the other's source      | `two_copies_each_from_the_others_target` |
//! | a copy overlapping itself, a write | `an_overlapping_copy_beside_a_write`   |
//!
//! Slicing, splitting, taking bytes back and appending a write log change no byte, only the view a thread holds as its own value.
//! Making and ending an allocation take a core's memory by `&mut`, which one thread holds, and two cores' memories hold no block
//! in common. So no other pair can touch the same bytes.
//!
//! Each pair model checks every order against a reference that shares no code with the crate: each operation is a run of steps on
//! the bytes at one place of each allocation (a read loads, a write stores, a copy loads its source and then stores that into its
//! target), and every interleaving of the two operations' steps at that place gives the values that place can end with and the
//! values a read can see there. The values Loom's orders give must be exactly those: a value outside them is a byte that never held
//! it, and a value the reference allows that no order gives means the reference, or the model, is wrong.
use super::*;
use loom::thread;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::vec;

/// The most bytes a view the models use holds.
///
/// The largest at which the models finish in ten minutes on the rented machine: at 6 bytes alone they took 173 seconds, at 7
/// bytes alone 1340 (measured).
const LENGTH: usize = 6;

/// Runs a check, written `check(arguments)`, at each of the lengths, shortest first, and adds up the comparisons each made.
macro_rules! at_lengths {
    ($check:ident $arguments:tt, $($length:literal)*) => {
        0 $(+ $check::<$length> $arguments)*
    };
}

/// Runs a check, written `check(arguments)`, at each view length from one byte up to `LENGTH`, and adds up its comparisons.
///
/// A fault that a short view shows is found at once, with no wait for the longest views, whose orders are many more. Each test
/// asserts how many comparisons were made, so a check that compared nothing fails its test.
macro_rules! every_length {
    ($check:ident $arguments:tt) => {{
        const _: () = assert!(LENGTH == 6, "the lengths listed end at LENGTH");
        at_lengths!($check $arguments, 1 2 3 4 5 6)
    }};
}

/// How many allocations the pair models use.
const ALLOCATIONS: usize = 3;

/// How many bytes each table of values below holds: one for each place of the longest allocation a model uses.
const LONGEST: usize = LENGTH + 1;

// The values the models write: no two places of any of these tables hold the same value, so every byte read tells which write
// left it. The reference reads these tables itself; the models take them through `leading`.

/// What the bytes of each allocation hold before a pair model starts.
const BEFORE: [[u8; LONGEST]; ALLOCATIONS] = [
    [0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17],
    [0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27],
    [0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37],
];

/// What one thread writes.
const FIRST: [u8; LONGEST] = [0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7];

/// What another thread writes.
const SECOND: [u8; LONGEST] = [0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7];

/// What the allocation of the overlapping copies holds before the model starts.
const SPAN_BEFORE: [u8; LONGEST] = [0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47];

/// What the writer writes over every byte of that allocation.
const SPAN_WRITTEN: [u8; LONGEST] = [0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6, 0xC7];

/// Returns the first `N` values of a table.
fn leading<const N: usize>(values: &[u8; LONGEST]) -> [u8; N] {
    core::array::from_fn(|place| values[place])
}

/// Every order the three allocations can be made in, so that every copy runs in both directions across them.
///
/// A copy picks its direction by where its two ranges lie.
const ORDERS: [[usize; ALLOCATIONS]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// An operation of one thread on whole allocations, each named by its place in `BEFORE`.
///
/// A write writes the leading values of its table.
#[derive(Clone, Copy)]
enum Operation {
    Read(usize),
    Write(usize, &'static [u8; LONGEST]),
    Copy { into: usize, from: usize },
}

/// A step of an operation at one place of the allocations: a load from an allocation, or a store into one.
///
/// A store stores its value, or the operation's last load when it has none.
#[derive(Clone, Copy)]
enum Step {
    Load(usize),
    Store(usize, Option<u8>),
}

/// The values each place of each allocation ended with, and each place of what each operation read, over every run.
#[derive(Debug, PartialEq)]
struct Seen {
    ended: Vec<Vec<BTreeSet<u8>>>,
    read: Vec<Vec<BTreeSet<u8>>>,
}

impl Seen {
    /// Returns a record of no values for views of `length` bytes.
    fn new(length: usize) -> Seen {
        let places = || vec![BTreeSet::new(); length];
        Seen {
            ended: vec![places(); ALLOCATIONS],
            read: vec![places(); 2],
        }
    }
}

/// Returns the steps of an operation at `place`.
fn steps(operation: Operation, place: usize) -> Vec<Step> {
    match operation {
        Operation::Read(at) => Vec::from([Step::Load(at)]),
        Operation::Write(at, values) => Vec::from([Step::Store(at, Some(values[place]))]),
        Operation::Copy { into, from } => Vec::from([Step::Load(from), Step::Store(into, None)]),
    }
}

/// Returns what the reference allows for two operations run at once: every interleaving of their steps at each place.
fn reference<const N: usize>(operations: [Operation; 2]) -> Seen {
    let mut allowed = Seen::new(N);
    for place in 0..N {
        let runs = operations.map(|operation| steps(operation, place));
        let total = runs[0].len() + runs[1].len();
        // Each interleaving is the set of positions the first operation's steps take, as the bits of a number.
        for positions in 0..1u32 << total {
            if positions.count_ones() as usize != runs[0].len() {
                continue;
            }
            let mut held = BEFORE.map(|bytes| bytes[place]);
            let mut taken = [0; 2];
            let mut loaded = [None; 2];
            for position in 0..total {
                let who = if positions >> position & 1 == 1 { 0 } else { 1 };
                match runs[who][taken[who]] {
                    Step::Load(at) => {
                        loaded[who] = Some(held[at]);
                        if let Operation::Read(_) = operations[who] {
                            allowed.read[who][place].insert(held[at]);
                        }
                    }
                    Step::Store(at, value) => held[at] = value.or(loaded[who]).unwrap(),
                }
                taken[who] += 1;
            }
            for (ended, value) in allowed.ended.iter_mut().zip(held) {
                ended[place].insert(value);
            }
        }
    }
    allowed
}

/// Runs the operation on the views and returns what a read read.
fn run<const N: usize>(operation: Operation, views: [StaticBytes; ALLOCATIONS]) -> Option<[u8; N]> {
    match operation {
        Operation::Read(at) => Some(views[at].read_array_at(0)),
        Operation::Write(at, values) => {
            let mut target = views[at];
            target.write_array_at(0, leading::<N>(values));
            None
        }
        Operation::Copy { into, from } => {
            let mut target = views[into];
            target.copy_from(0, &views[from], 0, N);
            None
        }
    }
}

/// Runs the two operations at once, one on a new thread, in every order Loom finds, and returns every value seen.
///
/// They run on three allocations of `N` bytes made in `order` through `make` in one block.
fn observe<const N: usize>(operations: [Operation; 2], order: [usize; ALLOCATIONS]) -> Seen {
    let seen = Arc::new(Mutex::new(Seen::new(N)));
    let kept = Arc::clone(&seen);
    loom::model(move || {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        // A first allocation fills the first block, so the next block, as large as it, holds the three allocations; Loom replays
        // the steps of earlier runs, so the copies' directions must be the same in every run, and within one block they are.
        let mut make = |length: usize| memory.make(length as u64, Ghost::assume_new()).unwrap();
        make(ALLOCATIONS * N);
        let mut made = [None; ALLOCATIONS];
        for at in order {
            made[at] = Some(make(N));
        }
        assert_eq!(memory.chunks.len(), 2, "the allocations lie in one block");
        let views = made.map(Option::unwrap);
        for (mut view, values) in views.into_iter().zip(&BEFORE) {
            view.write_array_at(0, leading::<N>(values));
        }
        let other = thread::spawn(move || run::<N>(operations[1], views));
        let here = run::<N>(operations[0], views);
        let there = other.join().unwrap();
        let mut seen = kept.lock().unwrap();
        for (who, read) in [here, there].into_iter().enumerate() {
            for (place, byte) in read.into_iter().flatten().enumerate() {
                seen.read[who][place].insert(byte);
            }
        }
        for (at, view) in views.iter().enumerate() {
            for (place, byte) in view.read_array_at::<N>(0).into_iter().enumerate() {
                seen.ended[at][place].insert(byte);
            }
        }
    });
    Arc::try_unwrap(seen).ok().unwrap().into_inner().unwrap()
}

/// Checks that the values Loom's orders give for the two operations on views of `N` bytes are exactly the reference's.
///
/// Returns how many orders of making the allocations it compared.
fn pair<const N: usize>(operations: [Operation; 2]) -> usize {
    let mut compared = 0;
    for order in ORDERS {
        assert_eq!(observe::<N>(operations, order), reference::<N>(operations));
        compared += 1;
    }
    compared
}

/// How many comparisons a pair model makes: six orders at each of six lengths.
const PAIR_COMPARISONS: usize = 36;

#[test]
fn two_reads() {
    assert_eq!(
        every_length!(pair([Operation::Read(0), Operation::Read(0)])),
        PAIR_COMPARISONS
    );
}

#[test]
fn a_read_beside_a_write() {
    assert_eq!(
        every_length!(pair([Operation::Read(0), Operation::Write(0, &FIRST)])),
        PAIR_COMPARISONS
    );
}

#[test]
fn a_read_of_a_copys_source() {
    assert_eq!(
        every_length!(pair([
            Operation::Read(0),
            Operation::Copy { into: 1, from: 0 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn a_read_of_a_copys_target() {
    assert_eq!(
        every_length!(pair([
            Operation::Read(1),
            Operation::Copy { into: 1, from: 0 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn two_writes() {
    assert_eq!(
        every_length!(pair([
            Operation::Write(0, &FIRST),
            Operation::Write(0, &SECOND)
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn a_write_to_a_copys_source() {
    assert_eq!(
        every_length!(pair([
            Operation::Write(0, &FIRST),
            Operation::Copy { into: 1, from: 0 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn a_write_to_a_copys_target() {
    assert_eq!(
        every_length!(pair([
            Operation::Write(1, &FIRST),
            Operation::Copy { into: 1, from: 0 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn two_copies_from_one_source() {
    assert_eq!(
        every_length!(pair([
            Operation::Copy { into: 1, from: 0 },
            Operation::Copy { into: 2, from: 0 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn a_copy_from_another_copys_target() {
    assert_eq!(
        every_length!(pair([
            Operation::Copy { into: 1, from: 0 },
            Operation::Copy { into: 2, from: 1 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn two_copies_into_one_target() {
    assert_eq!(
        every_length!(pair([
            Operation::Copy { into: 1, from: 0 },
            Operation::Copy { into: 1, from: 2 }
        ])),
        PAIR_COMPARISONS
    );
}

#[test]
fn two_copies_each_from_the_others_target() {
    assert_eq!(
        every_length!(pair([
            Operation::Copy { into: 1, from: 0 },
            Operation::Copy { into: 0, from: 1 }
        ])),
        PAIR_COMPARISONS
    );
}

/// Returns what the reference allows each byte of an allocation of `span` bytes to end with, after a copy beside the write.
///
/// The copy moves all but one byte from `from` to `into`, reading each source byte as it was before the copy (the documented
/// behavior), then storing it into its target byte; the writer stores into each byte once. Every interleaving of those steps at
/// each target byte, and of the writer's stores into that byte and into its source byte in either order, gives the values that
/// byte can end with; every other byte ends written.
fn overlapping_reference(span: usize, into: usize, from: usize) -> Vec<BTreeSet<u8>> {
    (0..span)
        .map(|byte| {
            if !(into..into + span - 1).contains(&byte) {
                return BTreeSet::from([SPAN_WRITTEN[byte]]);
            }
            let source = byte - into + from;
            let mut allowed = BTreeSet::new();
            // The writer's two stores in either order, and the copy's load then its store, at any two of the four positions.
            for writes in [[source, byte], [byte, source]] {
                for load in 0..4 {
                    for store in load + 1..4 {
                        let (mut held, mut loaded, mut next) =
                            (SPAN_BEFORE, None, writes.into_iter());
                        for position in 0..4 {
                            if position == load {
                                loaded = Some(held[source]);
                            } else if position == store {
                                held[byte] = loaded.unwrap();
                            } else {
                                let at = next.next().unwrap();
                                held[at] = SPAN_WRITTEN[at];
                            }
                        }
                        allowed.insert(held[byte]);
                    }
                }
            }
            allowed
        })
        .collect()
}

/// Runs a copy inside one allocation beside a write over it, in every order Loom finds, and returns what each byte ended with.
///
/// The copy moves `SPAN - 1` bytes from `from` to `into` in an allocation of `SPAN` bytes; the other thread writes over it all.
fn observe_overlapping<const SPAN: usize>(into: usize, from: usize) -> Vec<BTreeSet<u8>> {
    let seen = Arc::new(Mutex::new(vec![BTreeSet::new(); SPAN]));
    let kept = Arc::clone(&seen);
    loom::model(move || {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let mut view = memory.make(SPAN as u64, Ghost::assume_new()).unwrap();
        view.write_array_at(0, leading::<SPAN>(&SPAN_BEFORE));
        let mut writer = view;
        let writing =
            thread::spawn(move || writer.write_array_at(0, leading::<SPAN>(&SPAN_WRITTEN)));
        let source = view;
        view.copy_from(into as u64, &source, from as u64, SPAN - 1);
        writing.join().unwrap();
        let mut seen = kept.lock().unwrap();
        for (ended, byte) in seen.iter_mut().zip(view.read_array_at::<SPAN>(0)) {
            ended.insert(byte);
        }
    });
    Arc::try_unwrap(seen).ok().unwrap().into_inner().unwrap()
}

/// Checks a copy one byte toward the end, and one toward the start, inside an allocation of `SPAN` bytes.
///
/// Returns how many directions it compared.
fn overlapping<const SPAN: usize>() -> usize {
    let mut compared = 0;
    for (into, from) in [(1, 0), (0, 1)] {
        assert_eq!(
            observe_overlapping::<SPAN>(into, from),
            overlapping_reference(SPAN, into, from)
        );
        compared += 1;
    }
    compared
}

#[test]
fn an_overlapping_copy_beside_a_write() {
    // Copies of one byte up to `LENGTH` bytes, each in an allocation one byte longer.
    const _: () = assert!(LENGTH == 6, "the copies listed end at LENGTH bytes");
    // Two directions at each of six lengths.
    assert_eq!(at_lengths!(overlapping(), 2 3 4 5 6 7), 12);
}

/// Checks that each byte read holds one of the values the stated writes left in its own place.
///
/// A macro, so that the check is part of the model's own test.
macro_rules! assert_each_byte_one_of {
    ($read:expr, $held:expr) => {
        for (place, byte) in $read.into_iter().enumerate() {
            assert!(
                $held.iter().any(|values| values[place] == byte),
                "byte {place} read {byte:#x}, which it never held"
            );
        }
    };
}

/// Checks that two parts of one allocation of `2 * N` bytes, each written on its own thread, and its neighbour keep their bytes.
///
/// Returns how many bytes of the three views it compared at the end of the last run.
fn two_parts<const N: usize>() -> usize {
    let checked = Arc::new(Mutex::new(0));
    let kept = Arc::clone(&checked);
    loom::model(move || {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let mut make = |length: usize| memory.make(length as u64, Ghost::assume_new()).unwrap();
        // One allocation cut in two, and the allocation made right after it in the same block: a first allocation fills the
        // first block, so the next block, as large as it, holds the next two.
        make(3 * N);
        let mut front = make(2 * N);
        let mut neighbour = make(N);
        assert_eq!(
            memory.chunks.len(),
            2,
            "the allocation and its neighbour lie in one block"
        );
        let mut back = front.split_off_bare(N as u64);
        let (held, first, second) = (
            leading::<N>(&BEFORE[0]),
            leading::<N>(&FIRST),
            leading::<N>(&SECOND),
        );
        front.write_array_at(0, held);
        back.write_array_at(0, held);
        neighbour.write_array_at(0, held);
        let (mut front_writer, mut back_writer) = (front, back);
        let writing_front = thread::spawn(move || front_writer.write_array_at(0, first));
        let writing_back = thread::spawn(move || {
            back_writer.write_array_at(0, second);
            assert_each_byte_one_of!(front.read_array_at::<N>(0), [held, first]);
        });
        assert_eq!(neighbour.read_array_at::<N>(0), held);
        assert_each_byte_one_of!(back.read_array_at::<N>(0), [held, second]);
        writing_front.join().unwrap();
        writing_back.join().unwrap();
        assert_eq!(front.read_array_at::<N>(0), first);
        assert_eq!(back.read_array_at::<N>(0), second);
        assert_eq!(neighbour.read_array_at::<N>(0), held);
        *kept.lock().unwrap() = front.len() + back.len() + neighbour.len();
    });
    let checked = *checked.lock().unwrap();
    usize::try_from(checked).unwrap()
}

#[test]
fn two_parts_of_one_allocation_on_two_threads_and_its_neighbour_keep_their_own_bytes() {
    // The three views' bytes at the end of a run, at each of six lengths: 3 * (1 + 2 + 3 + 4 + 5 + 6).
    assert_eq!(every_length!(two_parts()), 63);
}
