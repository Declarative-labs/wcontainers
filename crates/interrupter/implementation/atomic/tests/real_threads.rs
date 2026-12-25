//! Checks of the crate itself on real threads, because the thread-order models restate its protocol and do not run it.
//!
//! Verus accepts an interrupt that never sets its flag or runs the callback twice, and a flag that never reads as interrupted
//! or does so only once.

mod times;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_interrupter::{InterruptFlag, InterruptRequestedCallback, Interrupter};
use wcontainers_interrupter_atomic::{AtomicInterruptFlag, AtomicInterrupter};

use times::{NEVER, ONCE, THRICE, TWICE};

/// How many clones interrupt at once, each on its own thread.
const CLONES: usize = 8;

/// How often that many clones interrupt at once.
const ROUNDS: usize = 1000;

/// Far longer than any check takes, so a check that has not ended by then never ends.
const LONGEST_WAIT: Duration = Duration::from_secs(60);

/// The calls and the drops of one callback.
#[derive(Default)]
struct Counts {
    calls: AtomicUsize,
    drops: AtomicUsize,
}

impl Counts {
    fn check(&self, calls: usize, drops: usize) {
        assert_eq!(self.calls.load(Ordering::Relaxed), calls);
        assert_eq!(self.drops.load(Ordering::Relaxed), drops);
    }
}

/// A callback that counts its calls and its drops.
#[derive(Default)]
struct Counted {
    counts: Arc<Counts>,
}

impl InterruptRequestedCallback for Counted {
    fn call(&self) {
        // The other clones get the processor while the callback runs, so that its calls overlap.
        thread::yield_now();
        self.counts.calls.fetch_add(ONCE, Ordering::Relaxed);
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.counts.drops.fetch_add(ONCE, Ordering::Relaxed);
    }
}

/// A callback whose first call interrupts a clone of its own interrupter.
struct InterruptsAClone {
    counted: Counted,
    clone: Arc<Mutex<Option<AtomicInterrupter>>>,
}

impl InterruptRequestedCallback for InterruptsAClone {
    fn call(&self) {
        self.counted.call();
        let clone = self.clone.lock().unwrap().take();
        if let Some(clone) = clone {
            clone.interrupt();
        }
    }
}

fn pair(
    on_interrupt_requested: impl InterruptRequestedCallback,
) -> (AtomicInterrupter, AtomicInterruptFlag) {
    let Ok(pair) = AtomicInterrupter::new(on_interrupt_requested) else {
        panic!("no memory is left for an interrupter");
    };
    pair
}

fn counted_pair() -> (AtomicInterrupter, AtomicInterruptFlag, Arc<Counts>) {
    let counted = Counted::default();
    let counts = counted.counts.clone();
    let (interrupter, interrupt_flag) = pair(counted);
    (interrupter, interrupt_flag, counts)
}

/// Checks that each read of the flag shows an interrupt once the interrupt has returned.
fn interrupt_checked(interrupter: AtomicInterrupter, interrupt_flag: &AtomicInterruptFlag) {
    interrupter.interrupt();
    for _ in 0..TWICE {
        assert!(
            interrupt_flag.read().is_some(),
            "an interrupt returned while its flag shows none"
        );
    }
}

/// Runs the check on a thread of its own, and fails when it never ends.
fn ends(check: impl FnOnce() + Send + 'static) {
    let (ended, wait) = mpsc::channel();
    let checking = thread::spawn(move || {
        check();
        let _ = ended.send(());
    });
    if let Err(RecvTimeoutError::Timeout) = wait.recv_timeout(LONGEST_WAIT) {
        panic!("an interrupt never returns");
    }
    checking.join().unwrap();
}

#[test]
fn clones_interrupt_one_after_the_other() {
    ends(|| {
        let (interrupter, interrupt_flag, counts) = counted_pair();
        let clone = interrupter.clone();
        assert!(interrupt_flag.read().is_none());
        interrupt_checked(clone, &interrupt_flag);
        counts.check(ONCE, NEVER);
        interrupt_checked(interrupter.clone(), &interrupt_flag);
        counts.check(TWICE, NEVER);
        interrupt_checked(interrupter, &interrupt_flag);
        counts.check(THRICE, ONCE);
    });
}

#[test]
fn clones_interrupt_at_once() {
    ends(|| {
        for _ in 0..ROUNDS {
            let (interrupter, interrupt_flag, counts) = counted_pair();
            let every_thread_runs = Barrier::new(CLONES);
            thread::scope(|threads| {
                for _ in 0..CLONES {
                    let clone = interrupter.clone();
                    threads.spawn(|| {
                        every_thread_runs.wait();
                        interrupt_checked(clone, &interrupt_flag);
                    });
                }
                drop(interrupter);
            });
            counts.check(CLONES, ONCE);
        }
    });
}

#[test]
fn a_clone_interrupts_inside_the_callback() {
    ends(|| {
        let counted = Counted::default();
        let counts = counted.counts.clone();
        let clone = Arc::new(Mutex::new(None));
        let (interrupter, interrupt_flag) = pair(InterruptsAClone {
            counted,
            clone: clone.clone(),
        });
        *clone.lock().unwrap() = Some(interrupter.clone());
        interrupt_checked(interrupter, &interrupt_flag);
        counts.check(TWICE, ONCE);
    });
}

#[test]
fn every_clone_dropped_unused() {
    let (interrupter, interrupt_flag, counts) = counted_pair();
    drop(interrupter.clone());
    counts.check(NEVER, NEVER);
    drop(interrupter);
    counts.check(NEVER, ONCE);
    assert!(interrupt_flag.read().is_none());
}
