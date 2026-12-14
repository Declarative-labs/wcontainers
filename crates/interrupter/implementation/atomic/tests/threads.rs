//! Loom's thread-order models of the atomic interrupter, with no bound on the orders tried.
//!
//! The operations are making a pair, interrupting, reading the flag, and dropping either half. An interrupter is used by
//! value on one thread, and a flag is read through a shared reference, so these are every pair two threads can run at once:
//!
//! | pair                                                | model                                        |
//! |-----------------------------------------------------|----------------------------------------------|
//! | interrupt, read of its flag                         | `an_interrupt_beside_a_read`                 |
//! | interrupt, drop of its flag                         | `an_interrupt_beside_the_flag_dropped`       |
//! | drop of the interrupter, read of its flag           | `an_unused_interrupter_dropped_beside_a_read`|
//! | drop of the interrupter, drop of its flag           | `both_halves_dropped_at_once`                |
//! | read, read of one flag (an interrupt on a third)    | `two_reads_beside_an_interrupt`              |
//! | interrupt of an earlier pair, read of a later flag  | `a_stale_interrupt_beside_a_later_read`      |
//! | interrupt of an earlier pair, making a later pair   | `a_stale_interrupt_beside_a_later_pair_made` |
//! | interrupts of two pairs                             | `two_pairs_interrupted_at_once`              |
//!
//! A read and a drop of the same flag cannot run at once: the drop needs the flag by value while a reference to it is lent.
//! Every model checks that a callback runs exactly once per interrupt and only for its own pair, that a read seeing the
//! interrupt also sees everything the callback wrote, and that a read after an interrupt has returned sees it.

use loom::sync::Arc;
use loom::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use loom::thread;

const NEVER_CALLED: usize = 0;
const CALLED_ONCE: usize = 1;

// VERUS: `vstd`'s atomic hides its `core` atomic from Loom, so the crate's protocol is restated here on Loom's atomics.
struct Interrupter {
    interrupted: Arc<AtomicBool>,
    on_interrupt_requested: Box<dyn CallableOnce>,
}

struct InterruptFlag {
    interrupted: Arc<AtomicBool>,
}

/// The crate's callback, called once by value.
trait InterruptRequestedCallback: Send + Sync + 'static {
    fn call(self);
}

impl<Callback: FnOnce() + Send + Sync + 'static> InterruptRequestedCallback for Callback {
    fn call(self) {
        self()
    }
}

/// The boxed form the interrupter keeps, as in the crate.
trait CallableOnce: Send + Sync {
    fn call_once(self: Box<Self>);
}

struct BoxedCallback<Callback: InterruptRequestedCallback> {
    callback: Callback,
}

impl<Callback: InterruptRequestedCallback> CallableOnce for BoxedCallback<Callback> {
    fn call_once(self: Box<Self>) {
        self.callback.call()
    }
}

/// Makes a pair as the crate does when memory does not run out, which Loom does not model.
fn new(on_interrupt_requested: impl InterruptRequestedCallback) -> (Interrupter, InterruptFlag) {
    let on_interrupt_requested: Box<dyn CallableOnce> = Box::new(BoxedCallback {
        callback: on_interrupt_requested,
    });
    let interrupted = Arc::new(AtomicBool::new(false));
    (
        Interrupter {
            interrupted: interrupted.clone(),
            on_interrupt_requested,
        },
        InterruptFlag { interrupted },
    )
}

impl Interrupter {
    fn interrupt(self) {
        self.on_interrupt_requested.call_once();
        self.interrupted.store(true, Ordering::SeqCst);
    }
}

impl InterruptFlag {
    fn read(&self) -> Option<()> {
        self.interrupted.load(Ordering::SeqCst).then_some(())
    }
}

/// Makes a pair whose callback counts its calls with a relaxed add, so only the flag can order the count before a read.
fn counted_pair() -> (Interrupter, InterruptFlag, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(NEVER_CALLED));
    let counted = calls.clone();
    let (interrupter, interrupt_flag) = new(move || {
        counted.fetch_add(CALLED_ONCE, Ordering::Relaxed);
    });
    (interrupter, interrupt_flag, calls)
}

/// Reads the flag and, when it shows the interrupt, checks that the callback's write is seen.
fn read_checked(interrupt_flag: &InterruptFlag, calls: &AtomicUsize) -> bool {
    let interrupted = interrupt_flag.read().is_some();
    if interrupted {
        assert_eq!(calls.load(Ordering::Relaxed), CALLED_ONCE);
    }
    interrupted
}

#[test]
fn an_interrupt_beside_a_read() {
    loom::model(|| {
        let (interrupter, interrupt_flag, calls) = counted_pair();
        let interrupting = thread::spawn(move || interrupter.interrupt());
        let first = read_checked(&interrupt_flag, &calls);
        let second = read_checked(&interrupt_flag, &calls);
        assert!(!first || second, "a flag went back from interrupted");
        interrupting.join().unwrap();
        assert!(read_checked(&interrupt_flag, &calls));
        assert_eq!(calls.load(Ordering::Relaxed), CALLED_ONCE);
    });
}

#[test]
fn an_interrupt_beside_the_flag_dropped() {
    loom::model(|| {
        let (interrupter, interrupt_flag, calls) = counted_pair();
        let interrupting = thread::spawn(move || interrupter.interrupt());
        drop(interrupt_flag);
        interrupting.join().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), CALLED_ONCE);
    });
}

#[test]
fn an_unused_interrupter_dropped_beside_a_read() {
    loom::model(|| {
        let (interrupter, interrupt_flag, calls) = counted_pair();
        let dropping = thread::spawn(move || drop(interrupter));
        assert!(!read_checked(&interrupt_flag, &calls));
        dropping.join().unwrap();
        assert!(!read_checked(&interrupt_flag, &calls));
        assert_eq!(calls.load(Ordering::Relaxed), NEVER_CALLED);
    });
}

#[test]
fn both_halves_dropped_at_once() {
    loom::model(|| {
        let (interrupter, interrupt_flag, calls) = counted_pair();
        let dropping = thread::spawn(move || drop(interrupter));
        drop(interrupt_flag);
        dropping.join().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), NEVER_CALLED);
    });
}

#[test]
fn two_reads_beside_an_interrupt() {
    loom::model(|| {
        let (interrupter, interrupt_flag, calls) = counted_pair();
        let interrupt_flag = Arc::new(interrupt_flag);
        let interrupting = thread::spawn(move || interrupter.interrupt());
        let (shared_flag, shared_calls) = (interrupt_flag.clone(), calls.clone());
        let reading = thread::spawn(move || read_checked(&shared_flag, &shared_calls));
        let here = read_checked(&interrupt_flag, &calls);
        let there = reading.join().unwrap();
        interrupting.join().unwrap();
        assert!(
            read_checked(&interrupt_flag, &calls),
            "an interrupt was lost ({here}, {there})"
        );
    });
}

#[test]
fn a_stale_interrupt_beside_a_later_read() {
    loom::model(|| {
        let (stale, _stale_flag, stale_calls) = counted_pair();
        let (interrupter, interrupt_flag, calls) = counted_pair();
        let interrupting = thread::spawn(move || stale.interrupt());
        assert!(
            !read_checked(&interrupt_flag, &calls),
            "a stale interrupter set a later flag"
        );
        interrupting.join().unwrap();
        assert!(
            !read_checked(&interrupt_flag, &calls),
            "a stale interrupter set a later flag"
        );
        assert_eq!(calls.load(Ordering::Relaxed), NEVER_CALLED);
        assert_eq!(stale_calls.load(Ordering::Relaxed), CALLED_ONCE);
        interrupter.interrupt();
        assert!(read_checked(&interrupt_flag, &calls));
    });
}

#[test]
fn a_stale_interrupt_beside_a_later_pair_made() {
    loom::model(|| {
        let (stale, stale_flag, stale_calls) = counted_pair();
        let interrupting = thread::spawn(move || stale.interrupt());
        let (interrupter, interrupt_flag, calls) = counted_pair();
        assert!(
            !read_checked(&interrupt_flag, &calls),
            "a stale interrupter set a later flag"
        );
        interrupting.join().unwrap();
        assert!(read_checked(&stale_flag, &stale_calls));
        assert!(
            !read_checked(&interrupt_flag, &calls),
            "a stale interrupter set a later flag"
        );
        drop(interrupter);
        assert_eq!(calls.load(Ordering::Relaxed), NEVER_CALLED);
    });
}

#[test]
fn two_pairs_interrupted_at_once() {
    loom::model(|| {
        let (first, first_flag, first_calls) = counted_pair();
        let (second, second_flag, second_calls) = counted_pair();
        let interrupting = thread::spawn(move || first.interrupt());
        read_checked(&first_flag, &first_calls);
        second.interrupt();
        read_checked(&first_flag, &first_calls);
        interrupting.join().unwrap();
        assert!(read_checked(&first_flag, &first_calls));
        assert!(read_checked(&second_flag, &second_calls));
        assert_eq!(first_calls.load(Ordering::Relaxed), CALLED_ONCE);
        assert_eq!(second_calls.load(Ordering::Relaxed), CALLED_ONCE);
    });
}
