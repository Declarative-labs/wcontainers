//! Loom's thread-order models of the atomic interrupter, with no bound on the orders tried.
//!
//! The operations are making a pair, cloning an interrupter, interrupting, reading the flag, and dropping either half. An
//! interrupter interrupts by value on one thread, and a flag is read and an interrupter is cloned through a shared
//! reference, so these are every pair two threads can run at once:
//!
//! | pair                                                | model                                        |
//! |-----------------------------------------------------|----------------------------------------------|
//! | interrupt, read of its flag                         | `an_interrupt_beside_a_read`                 |
//! | interrupt, drop of its flag                         | `an_interrupt_beside_the_flag_dropped`       |
//! | interrupts of two clones                            | `two_clones_interrupt_at_once`               |
//! | interrupts of two clones, read of their flag        | `two_clones_interrupt_beside_a_read`         |
//! | interrupts of three clones                          | `three_clones_interrupt_at_once`             |
//! | interrupts of two clones, one inside the callback   | `a_clone_interrupts_inside_the_callback`     |
//! | interrupt, clone of another clone                   | `an_interrupt_beside_a_clone_made`           |
//! | interrupt, drop of another clone                    | `an_interrupt_beside_a_clone_dropped`        |
//! | clone, clone of the same interrupter                | `two_clones_made_at_once`                    |
//! | clone, drop of another clone                        | `a_clone_made_beside_a_clone_dropped`        |
//! | drops of two clones, read of their flag             | `every_clone_dropped_beside_a_read`          |
//! | drop of the interrupter, read of its flag           | `an_unused_interrupter_dropped_beside_a_read`|
//! | drop of the interrupter, drop of its flag           | `both_halves_dropped_at_once`                |
//! | read, read of one flag (an interrupt on a third)    | `two_reads_beside_an_interrupt`              |
//! | interrupt of an earlier pair, read of a later flag  | `a_stale_interrupt_beside_a_later_read`      |
//! | interrupt of an earlier pair, making a later pair   | `a_stale_interrupt_beside_a_later_pair_made` |
//! | interrupts of two pairs                             | `two_pairs_interrupted_at_once`              |
//!
//! A read and a drop of the same flag cannot run at once: the drop needs the flag by value while a reference to it is lent.
//! Cloning an interrupter and using its flag have no model, because they use no common atomic.
//! Every model checks that a callback runs exactly once for each clone that interrupts and only for its own pair, that it is
//! dropped exactly once when no clone is left, that a read seeing an interrupt also sees everything the callback wrote, and
//! that a read after any interrupt has returned sees it. Each `must_fail` model runs the same checks on a wrong protocol.

mod times;

use loom::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use loom::sync::{Arc, Mutex};
use loom::thread;

use times::{NEVER, ONCE, THRICE, TWICE};

/// The one step in which a protocol differs from the crate's.
#[derive(Clone, Copy, PartialEq)]
enum Mistake {
    Nothing,
    WaitsWhileTheCallbackRuns,
    LeavesTheFlagToTheFirstClone,
    SetsTheFlagBeforeTheCallback,
    NeverDropsTheCallback,
}

// VERUS: `vstd`'s atomic hides its `core` atomic from Loom, so the crate's protocol is restated here on Loom's atomics.
struct Interrupter {
    interrupt: Arc<InterruptWithCallback>,
}

struct InterruptFlag {
    interrupted: Arc<AtomicBool>,
}

/// The interrupt that all clones share, as in the crate.
struct InterruptWithCallback {
    callback: Callback,
    interrupted: Arc<AtomicBool>,
    // Only a wrong protocol uses it: the crate has no such atomic.
    is_requested: AtomicBool,
    mistake: Mistake,
}

impl InterruptWithCallback {
    fn interrupt(&self) {
        match self.mistake {
            Mistake::WaitsWhileTheCallbackRuns => {
                if self.is_requested.swap(true, Ordering::SeqCst) {
                    while !self.interrupted.load(Ordering::SeqCst) {
                        thread::yield_now();
                    }
                    return;
                }
            }
            Mistake::LeavesTheFlagToTheFirstClone => {
                if self.is_requested.swap(true, Ordering::SeqCst) {
                    return self.callback.call();
                }
            }
            Mistake::SetsTheFlagBeforeTheCallback => {
                self.interrupted.store(true, Ordering::SeqCst);
            }
            Mistake::Nothing | Mistake::NeverDropsTheCallback => {}
        }
        self.callback.call();
        self.interrupted.store(true, Ordering::SeqCst);
    }
}

/// Makes a pair as the crate does when memory does not run out, which Loom does not model.
fn new(on_interrupt_requested: Callback, mistake: Mistake) -> (Interrupter, InterruptFlag) {
    let interrupted = Arc::new(AtomicBool::new(false));
    let interrupter = Interrupter {
        interrupt: Arc::new(InterruptWithCallback {
            callback: on_interrupt_requested,
            interrupted: interrupted.clone(),
            is_requested: AtomicBool::new(false),
            mistake,
        }),
    };
    if mistake == Mistake::NeverDropsTheCallback {
        std::mem::forget(interrupter.clone());
    }
    (interrupter, InterruptFlag { interrupted })
}

impl Clone for Interrupter {
    fn clone(&self) -> Self {
        Interrupter {
            interrupt: self.interrupt.clone(),
        }
    }
}

impl Interrupter {
    fn interrupt(self) {
        self.interrupt.interrupt()
    }
}

impl InterruptFlag {
    fn read(&self) -> Option<()> {
        self.interrupted.load(Ordering::SeqCst).then_some(())
    }
}

/// The calls and the drops of one callback.
///
/// The adds are relaxed, so only the flag can order a call before a read.
///
/// The models share it behind the standard library's `Arc`, whose orders Loom does not try, because the crate has no such `Arc`.
struct Counts {
    calls: AtomicUsize,
    drops: AtomicUsize,
}

impl Counts {
    /// Checks what the callback did in all, when every clone of its interrupter is gone.
    fn check(&self, interrupts: usize) {
        assert_eq!(
            self.calls.load(Ordering::Relaxed),
            interrupts,
            "the callback did not run once for each clone that interrupted"
        );
        assert_eq!(
            self.drops.load(Ordering::Relaxed),
            ONCE,
            "the callback was not dropped exactly once"
        );
    }
}

/// The two kinds of callback that the models give an interrupter.
enum Callback {
    Counted(Counted),
    InterruptsAClone(InterruptsAClone),
}

impl Callback {
    fn call(&self) {
        match self {
            Callback::Counted(counted) => counted.call(),
            Callback::InterruptsAClone(interrupts_a_clone) => interrupts_a_clone.call(),
        }
    }
}

/// A callback that counts its calls and its drops.
struct Counted {
    counts: std::sync::Arc<Counts>,
}

impl Counted {
    fn call(&self) {
        self.counts.calls.fetch_add(ONCE, Ordering::Relaxed);
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.counts.drops.fetch_add(ONCE, Ordering::Relaxed);
    }
}

fn counted() -> (Counted, std::sync::Arc<Counts>) {
    let counts = std::sync::Arc::new(Counts {
        calls: AtomicUsize::new(NEVER),
        drops: AtomicUsize::new(NEVER),
    });
    let counted = Counted {
        counts: counts.clone(),
    };
    (counted, counts)
}

fn counted_pair() -> (Interrupter, InterruptFlag, std::sync::Arc<Counts>) {
    Mistake::Nothing.make_counted_pair()
}

/// A callback whose first call interrupts a clone of its own interrupter.
struct InterruptsAClone {
    counted: Counted,
    clone: Arc<Mutex<Option<Interrupter>>>,
}

impl InterruptsAClone {
    fn call(&self) {
        self.counted.call();
        let clone = self.clone.lock().unwrap().take();
        if let Some(clone) = clone {
            clone.interrupt();
        }
    }
}

/// Reads the flag and, when it shows an interrupt, checks that the callback's write is seen.
fn read_checked(interrupt_flag: &InterruptFlag, counts: &Counts) -> bool {
    let interrupted = interrupt_flag.read().is_some();
    if interrupted {
        assert_ne!(
            counts.calls.load(Ordering::Relaxed),
            NEVER,
            "the flag shows an interrupt while no callback has returned"
        );
    }
    interrupted
}

/// Checks that the flag shows an interrupt by the time the interrupt returns.
fn interrupt_checked(interrupter: Interrupter, interrupt_flag: &InterruptFlag, counts: &Counts) {
    interrupter.interrupt();
    assert!(
        read_checked(interrupt_flag, counts),
        "an interrupt returned while its flag shows none"
    );
}

impl Mistake {
    fn make_counted_pair(self) -> (Interrupter, InterruptFlag, std::sync::Arc<Counts>) {
        let (counted, counts) = counted();
        let (interrupter, interrupt_flag) = new(Callback::Counted(counted), self);
        (interrupter, interrupt_flag, counts)
    }

    fn two_clones_interrupt_at_once(self) {
        loom::model(move || {
            let (interrupter, interrupt_flag, counts) = self.make_counted_pair();
            let interrupt_flag = std::sync::Arc::new(interrupt_flag);
            let clone = interrupter.clone();
            let (shared_flag, shared_counts) = (interrupt_flag.clone(), counts.clone());
            let interrupting =
                thread::spawn(move || interrupt_checked(clone, &shared_flag, &shared_counts));
            interrupt_checked(interrupter, &interrupt_flag, &counts);
            interrupting.join().unwrap();
            counts.check(TWICE);
        });
    }

    fn two_clones_interrupt_beside_a_read(self) {
        loom::model(move || {
            let (interrupter, interrupt_flag, counts) = self.make_counted_pair();
            let interrupting = [interrupter.clone(), interrupter]
                .map(|clone| thread::spawn(move || clone.interrupt()));
            let first = read_checked(&interrupt_flag, &counts);
            let second = read_checked(&interrupt_flag, &counts);
            assert!(!first || second, "a flag went back from interrupted");
            for clone in interrupting {
                clone.join().unwrap();
            }
            assert!(read_checked(&interrupt_flag, &counts));
            counts.check(TWICE);
        });
    }

    fn a_clone_interrupts_inside_the_callback(self) {
        loom::model(move || {
            let (counted, counts) = counted();
            let clone = Arc::new(Mutex::new(None));
            let on_interrupt_requested = Callback::InterruptsAClone(InterruptsAClone {
                counted,
                clone: clone.clone(),
            });
            let (interrupter, interrupt_flag) = new(on_interrupt_requested, self);
            *clone.lock().unwrap() = Some(interrupter.clone());
            let beside = interrupter.clone();
            let interrupting = thread::spawn(move || beside.interrupt());
            interrupt_checked(interrupter, &interrupt_flag, &counts);
            interrupting.join().unwrap();
            counts.check(THRICE);
        });
    }

    fn every_clone_dropped_beside_a_read(self) {
        loom::model(move || {
            let (interrupter, interrupt_flag, counts) = self.make_counted_pair();
            let dropping =
                [interrupter.clone(), interrupter].map(|clone| thread::spawn(move || drop(clone)));
            assert!(!read_checked(&interrupt_flag, &counts));
            for clone in dropping {
                clone.join().unwrap();
            }
            assert!(!read_checked(&interrupt_flag, &counts));
            counts.check(NEVER);
        });
    }
}

#[test]
fn two_clones_interrupt_at_once() {
    Mistake::Nothing.two_clones_interrupt_at_once();
}

#[test]
fn three_clones_interrupt_at_once() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let interrupting = [interrupter.clone(), interrupter.clone()]
            .map(|clone| thread::spawn(move || clone.interrupt()));
        interrupter.interrupt();
        for clone in interrupting {
            clone.join().unwrap();
        }
        // No clone checks the flag beside the others, which makes the orders ten times as many; the model of two clones does.
        assert!(read_checked(&interrupt_flag, &counts));
        counts.check(THRICE);
    });
}

#[test]
fn two_clones_interrupt_beside_a_read() {
    Mistake::Nothing.two_clones_interrupt_beside_a_read();
}

#[test]
fn a_clone_interrupts_inside_the_callback() {
    Mistake::Nothing.a_clone_interrupts_inside_the_callback();
}

#[test]
fn every_clone_dropped_beside_a_read() {
    Mistake::Nothing.every_clone_dropped_beside_a_read();
}

#[test]
#[should_panic(expected = "an interrupt returned while its flag shows none")]
fn must_fail_a_protocol_that_leaves_the_flag_to_the_first_clone() {
    Mistake::LeavesTheFlagToTheFirstClone.two_clones_interrupt_at_once();
}

#[test]
#[should_panic(expected = "the callback did not run once for each clone that interrupted")]
fn must_fail_a_protocol_that_runs_the_callback_for_one_clone_only() {
    Mistake::WaitsWhileTheCallbackRuns.two_clones_interrupt_at_once();
}

// Loom stops an order that never ends with this message.
#[test]
#[should_panic(expected = "Model exceeded maximum number of branches")]
fn must_fail_a_protocol_that_waits_inside_the_callback() {
    Mistake::WaitsWhileTheCallbackRuns.a_clone_interrupts_inside_the_callback();
}

#[test]
#[should_panic(expected = "the flag shows an interrupt while no callback has returned")]
fn must_fail_a_protocol_that_sets_the_flag_before_the_callback() {
    Mistake::SetsTheFlagBeforeTheCallback.two_clones_interrupt_beside_a_read();
}

#[test]
#[should_panic(expected = "the callback was not dropped exactly once")]
fn must_fail_a_protocol_that_never_drops_the_callback() {
    Mistake::NeverDropsTheCallback.every_clone_dropped_beside_a_read();
}

#[test]
fn an_interrupt_beside_a_clone_made() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let first = interrupter.clone();
        let interrupting = thread::spawn(move || first.interrupt());
        let second = interrupter.clone();
        drop(interrupter);
        interrupt_checked(second, &interrupt_flag, &counts);
        interrupting.join().unwrap();
        counts.check(TWICE);
    });
}

#[test]
fn an_interrupt_beside_a_clone_dropped() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let clone = interrupter.clone();
        let dropping = thread::spawn(move || drop(clone));
        interrupt_checked(interrupter, &interrupt_flag, &counts);
        dropping.join().unwrap();
        assert!(read_checked(&interrupt_flag, &counts));
        counts.check(ONCE);
    });
}

#[test]
fn two_clones_made_at_once() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let interrupter = Arc::new(interrupter);
        let shared = interrupter.clone();
        let cloning = thread::spawn(move || Interrupter::clone(&shared));
        let here = Interrupter::clone(&interrupter);
        let there = cloning.join().unwrap();
        drop(interrupter);
        interrupt_checked(here, &interrupt_flag, &counts);
        interrupt_checked(there, &interrupt_flag, &counts);
        counts.check(TWICE);
    });
}

#[test]
fn a_clone_made_beside_a_clone_dropped() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let dropped = interrupter.clone();
        let dropping = thread::spawn(move || drop(dropped));
        let clone = interrupter.clone();
        drop(interrupter);
        dropping.join().unwrap();
        interrupt_checked(clone, &interrupt_flag, &counts);
        counts.check(ONCE);
    });
}

#[test]
fn an_interrupt_beside_a_read() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let interrupting = thread::spawn(move || interrupter.interrupt());
        let first = read_checked(&interrupt_flag, &counts);
        let second = read_checked(&interrupt_flag, &counts);
        assert!(!first || second, "a flag went back from interrupted");
        interrupting.join().unwrap();
        assert!(read_checked(&interrupt_flag, &counts));
        counts.check(ONCE);
    });
}

#[test]
fn an_interrupt_beside_the_flag_dropped() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let interrupting = thread::spawn(move || interrupter.interrupt());
        drop(interrupt_flag);
        interrupting.join().unwrap();
        counts.check(ONCE);
    });
}

#[test]
fn an_unused_interrupter_dropped_beside_a_read() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let dropping = thread::spawn(move || drop(interrupter));
        assert!(!read_checked(&interrupt_flag, &counts));
        dropping.join().unwrap();
        assert!(!read_checked(&interrupt_flag, &counts));
        counts.check(NEVER);
    });
}

#[test]
fn both_halves_dropped_at_once() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let dropping = thread::spawn(move || drop(interrupter));
        drop(interrupt_flag);
        dropping.join().unwrap();
        counts.check(NEVER);
    });
}

#[test]
fn two_reads_beside_an_interrupt() {
    loom::model(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let interrupt_flag = Arc::new(interrupt_flag);
        let interrupting = thread::spawn(move || interrupter.interrupt());
        let (shared_flag, shared_counts) = (interrupt_flag.clone(), counts.clone());
        let reading = thread::spawn(move || read_checked(&shared_flag, &shared_counts));
        let here = read_checked(&interrupt_flag, &counts);
        let there = reading.join().unwrap();
        interrupting.join().unwrap();
        assert!(
            read_checked(&interrupt_flag, &counts),
            "an interrupt was lost ({here}, {there})"
        );
        counts.check(ONCE);
    });
}

#[test]
fn a_stale_interrupt_beside_a_later_read() {
    loom::model(|| {
        let (stale, _stale_flag, stale_counts) = counted_pair();
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let interrupting = thread::spawn(move || stale.interrupt());
        assert!(
            !read_checked(&interrupt_flag, &counts),
            "a stale interrupter set a later flag"
        );
        interrupting.join().unwrap();
        assert!(
            !read_checked(&interrupt_flag, &counts),
            "a stale interrupter set a later flag"
        );
        assert_eq!(counts.calls.load(Ordering::Relaxed), NEVER);
        stale_counts.check(ONCE);
        interrupt_checked(interrupter, &interrupt_flag, &counts);
        counts.check(ONCE);
    });
}

#[test]
fn a_stale_interrupt_beside_a_later_pair_made() {
    loom::model(|| {
        let (stale, stale_flag, stale_counts) = counted_pair();
        let interrupting = thread::spawn(move || stale.interrupt());
        let (interrupter, interrupt_flag, counts) = counted_pair();
        assert!(
            !read_checked(&interrupt_flag, &counts),
            "a stale interrupter set a later flag"
        );
        interrupting.join().unwrap();
        assert!(read_checked(&stale_flag, &stale_counts));
        stale_counts.check(ONCE);
        assert!(
            !read_checked(&interrupt_flag, &counts),
            "a stale interrupter set a later flag"
        );
        drop(interrupter);
        counts.check(NEVER);
    });
}

#[test]
fn two_pairs_interrupted_at_once() {
    loom::model(|| {
        let (first, first_flag, first_counts) = counted_pair();
        let (second, second_flag, second_counts) = counted_pair();
        let interrupting = thread::spawn(move || first.interrupt());
        read_checked(&first_flag, &first_counts);
        second.interrupt();
        read_checked(&first_flag, &first_counts);
        interrupting.join().unwrap();
        assert!(read_checked(&first_flag, &first_counts));
        assert!(read_checked(&second_flag, &second_counts));
        first_counts.check(ONCE);
        second_counts.check(ONCE);
    });
}
