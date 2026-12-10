//! Loom's thread-order models of the atomic bytes, with no bound on the orders tried.
//!
//! A model for each pair of operations two threads can run at once on the same bytes tries every order of their loads and stores.
//! Two more run a copy inside one allocation that overlaps itself beside a write over its bytes, and two parts of one allocation,
//! and its neighbour, on two threads.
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

/// How many bytes each view the models use holds.
///
/// The largest whose models finish in ten minutes on the rented machine: 6 took 173 seconds, 7 took 1340 (measured).
const LENGTH: usize = 6;

/// How many allocations the pair models use.
const ALLOCATIONS: usize = 3;

/// How many values a run of bytes the models use takes: a sixteenth of a byte's values, so that no two runs share a value.
const RUN: u8 = 0x10;

/// Returns `LENGTH`-many bytes counting up from `first`, one more at each place.
const fn counting<const LENGTH: usize>(first: u8) -> [u8; LENGTH] {
    let mut bytes = [first; LENGTH];
    let mut place = 0;
    while place < LENGTH {
        bytes[place] = first + place as u8;
        place += 1;
    }
    bytes
}

/// What the bytes of each allocation hold before a model starts: every byte a value no model writes and no other byte holds.
const BEFORE: [[u8; LENGTH]; ALLOCATIONS] = [
    counting(RUN + 1),
    counting(2 * RUN + 1),
    counting(3 * RUN + 1),
];

/// What one thread writes.
const FIRST: [u8; LENGTH] = counting(0xA * RUN + 1);

/// What another thread writes.
const SECOND: [u8; LENGTH] = counting(0xB * RUN + 1);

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
#[derive(Clone, Copy)]
enum Operation {
    Read(usize),
    Write(usize, [u8; LENGTH]),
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
#[derive(Debug, Default, PartialEq)]
struct Seen {
    ended: [[BTreeSet<u8>; LENGTH]; ALLOCATIONS],
    read: [[BTreeSet<u8>; LENGTH]; 2],
}

/// Returns the steps of an operation at `place`.
fn steps(operation: Operation, place: usize) -> Vec<Step> {
    match operation {
        Operation::Read(at) => Vec::from([Step::Load(at)]),
        Operation::Write(at, bytes) => Vec::from([Step::Store(at, Some(bytes[place]))]),
        Operation::Copy { into, from } => Vec::from([Step::Load(from), Step::Store(into, None)]),
    }
}

/// Returns what the reference allows for two operations run at once: every interleaving of their steps at each place.
fn reference(operations: [Operation; 2]) -> Seen {
    let mut allowed = Seen::default();
    for place in 0..LENGTH {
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
fn run(operation: Operation, views: [StaticBytes; ALLOCATIONS]) -> Option<[u8; LENGTH]> {
    match operation {
        Operation::Read(at) => Some(views[at].read_array_at(0)),
        Operation::Write(at, bytes) => {
            let mut target = views[at];
            target.write_array_at(0, bytes);
            None
        }
        Operation::Copy { into, from } => {
            let mut target = views[into];
            target.copy_from(0, &views[from], 0, LENGTH);
            None
        }
    }
}

/// Runs the two operations at once, one on a new thread, in every order Loom finds, and returns every value seen.
///
/// They run on three allocations made in `order` through `make` in one block.
fn observe(operations: [Operation; 2], order: [usize; ALLOCATIONS]) -> Seen {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let kept = Arc::clone(&seen);
    loom::model(move || {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        // A first allocation fills the first block, so the next block, as large as it, holds the three allocations; Loom replays
        // the steps of earlier runs, so the copies' directions must be the same in every run, and within one block they are.
        let mut make = |length: usize| memory.make(length as u64, Ghost::assume_new()).unwrap();
        make(ALLOCATIONS * LENGTH);
        let mut made = [None; ALLOCATIONS];
        for at in order {
            made[at] = Some(make(LENGTH));
        }
        assert_eq!(memory.chunks.len(), 2, "the allocations lie in one block");
        let views = made.map(Option::unwrap);
        for (mut view, bytes) in views.into_iter().zip(BEFORE) {
            view.write_array_at(0, bytes);
        }
        let other = thread::spawn(move || run(operations[1], views));
        let here = run(operations[0], views);
        let there = other.join().unwrap();
        let mut seen = kept.lock().unwrap();
        for (who, read) in [here, there].into_iter().enumerate() {
            for (place, byte) in read.into_iter().flatten().enumerate() {
                seen.read[who][place].insert(byte);
            }
        }
        for (at, view) in views.iter().enumerate() {
            for (place, byte) in view.read_array_at::<LENGTH>(0).into_iter().enumerate() {
                seen.ended[at][place].insert(byte);
            }
        }
    });
    Arc::try_unwrap(seen).ok().unwrap().into_inner().unwrap()
}

#[test]
fn two_reads() {
    let operations = [Operation::Read(0), Operation::Read(0)];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn a_read_beside_a_write() {
    let operations = [Operation::Read(0), Operation::Write(0, FIRST)];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn a_read_of_a_copys_source() {
    let operations = [Operation::Read(0), Operation::Copy { into: 1, from: 0 }];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn a_read_of_a_copys_target() {
    let operations = [Operation::Read(1), Operation::Copy { into: 1, from: 0 }];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn two_writes() {
    let operations = [Operation::Write(0, FIRST), Operation::Write(0, SECOND)];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn a_write_to_a_copys_source() {
    let operations = [
        Operation::Write(0, FIRST),
        Operation::Copy { into: 1, from: 0 },
    ];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn a_write_to_a_copys_target() {
    let operations = [
        Operation::Write(1, FIRST),
        Operation::Copy { into: 1, from: 0 },
    ];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn two_copies_from_one_source() {
    let operations = [
        Operation::Copy { into: 1, from: 0 },
        Operation::Copy { into: 2, from: 0 },
    ];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn a_copy_from_another_copys_target() {
    let operations = [
        Operation::Copy { into: 1, from: 0 },
        Operation::Copy { into: 2, from: 1 },
    ];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn two_copies_into_one_target() {
    let operations = [
        Operation::Copy { into: 1, from: 0 },
        Operation::Copy { into: 1, from: 2 },
    ];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

#[test]
fn two_copies_each_from_the_others_target() {
    let operations = [
        Operation::Copy { into: 1, from: 0 },
        Operation::Copy { into: 0, from: 1 },
    ];
    for order in ORDERS {
        assert_eq!(observe(operations, order), reference(operations));
    }
}

/// How many bytes the allocation of the overlapping copies holds: a copy of `LENGTH` bytes one byte along overlaps itself in it.
const SPAN: usize = LENGTH + 1;

/// What the bytes of that allocation hold before the model starts.
const SPAN_BEFORE: [u8; SPAN] = counting(4 * RUN + 1);

/// What the writer writes over every byte of that allocation.
const SPAN_WRITTEN: [u8; SPAN] = counting(0xC * RUN + 1);

/// Returns what the reference allows each byte of the allocation to end with, after a copy from `from` to `into` beside the write.
///
/// The copy reads each source byte as it was before the copy (the documented behavior), then stores it into its target byte; the
/// writer stores into each byte once. Every interleaving of those steps at each target byte, and of the writer's stores into that
/// byte and into its source byte in either order, gives the values that byte can end with; every other byte ends written.
fn overlapping_reference(into: usize, from: usize) -> [BTreeSet<u8>; SPAN] {
    core::array::from_fn(|byte| {
        if !(into..into + LENGTH).contains(&byte) {
            return BTreeSet::from([SPAN_WRITTEN[byte]]);
        }
        let source = byte - into + from;
        let mut allowed = BTreeSet::new();
        // The writer's two stores in either order, and the copy's load then its store, at any two of the four positions.
        for writes in [[source, byte], [byte, source]] {
            for load in 0..4 {
                for store in load + 1..4 {
                    let (mut held, mut loaded, mut next) = (SPAN_BEFORE, None, writes.into_iter());
                    for position in 0..4 {
                        if position == load {
                            loaded = Some(held[source]);
                        } else if position == store {
                            held[byte] = loaded.unwrap();
                        } else {
                            let written = next.next().unwrap();
                            held[written] = SPAN_WRITTEN[written];
                        }
                    }
                    allowed.insert(held[byte]);
                }
            }
        }
        allowed
    })
}

/// Runs a copy inside one allocation beside a write over it, in every order Loom finds, and returns what each byte ended with.
///
/// The copy moves `LENGTH` bytes from `from` to `into` in an allocation of `SPAN` bytes; the other thread writes `SPAN_WRITTEN`.
fn observe_overlapping(into: usize, from: usize) -> [BTreeSet<u8>; SPAN] {
    let seen = Arc::new(Mutex::new(core::array::from_fn(|_| BTreeSet::new())));
    let kept = Arc::clone(&seen);
    loom::model(move || {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let mut view = memory.make(SPAN as u64, Ghost::assume_new()).unwrap();
        view.write_array_at(0, SPAN_BEFORE);
        let mut writer = view;
        let writing = thread::spawn(move || writer.write_array_at(0, SPAN_WRITTEN));
        let source = view;
        view.copy_from(into as u64, &source, from as u64, LENGTH);
        writing.join().unwrap();
        let mut seen = kept.lock().unwrap();
        for (ended, byte) in seen.iter_mut().zip(view.read_array_at::<SPAN>(0)) {
            ended.insert(byte);
        }
    });
    Arc::try_unwrap(seen).ok().unwrap().into_inner().unwrap()
}

#[test]
fn an_overlapping_copy_beside_a_write() {
    // A copy one byte toward the end, and one toward the start.
    for (into, from) in [(1, 0), (0, 1)] {
        assert_eq!(
            observe_overlapping(into, from),
            overlapping_reference(into, from)
        );
    }
}

/// Checks that each byte read holds one of the values the stated writes left in its own place.
///
/// A macro, so that the check is part of the model's own test.
macro_rules! assert_each_byte_one_of {
    ($read:expr, $held:expr) => {
        let read: [u8; LENGTH] = $read;
        for (place, byte) in read.into_iter().enumerate() {
            assert!(
                $held
                    .iter()
                    .any(|values: &[u8; LENGTH]| values[place] == byte),
                "byte {place} read {byte:#x}, which it never held"
            );
        }
    };
}

#[test]
fn two_parts_of_one_allocation_on_two_threads_and_its_neighbour_keep_their_own_bytes() {
    loom::model(|| {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let mut make = |length: usize| memory.make(length as u64, Ghost::assume_new()).unwrap();
        // One allocation cut in two, and the allocation made right after it in the same block: a first allocation fills the
        // first block, so the next block, as large as it, holds the next two.
        make(3 * LENGTH);
        let mut front = make(2 * LENGTH);
        let mut neighbour = make(LENGTH);
        assert_eq!(
            memory.chunks.len(),
            2,
            "the allocation and its neighbour lie in one block"
        );
        let mut back = front.split_off_bare(LENGTH as u64);
        let before = BEFORE[0];
        front.write_array_at(0, before);
        back.write_array_at(0, before);
        neighbour.write_array_at(0, before);
        let (mut front_writer, mut back_writer) = (front, back);
        let writing_front = thread::spawn(move || front_writer.write_array_at(0, FIRST));
        let writing_back = thread::spawn(move || {
            back_writer.write_array_at(0, SECOND);
            assert_each_byte_one_of!(front.read_array_at(0), [before, FIRST]);
        });
        assert_eq!(neighbour.read_array_at::<LENGTH>(0), before);
        assert_each_byte_one_of!(back.read_array_at(0), [before, SECOND]);
        writing_front.join().unwrap();
        writing_back.join().unwrap();
        assert_eq!(front.read_array_at::<LENGTH>(0), FIRST);
        assert_eq!(back.read_array_at::<LENGTH>(0), SECOND);
        assert_eq!(neighbour.read_array_at::<LENGTH>(0), before);
    });
}
