//! Loom's thread-order models of a table that waits until another table's change of the address space ends.
//!
//! The protocol of `poll_changeable`, `end_change` and `waiting_wakers.rs` is restated on Loom's atomics, because `vstd`'s atomic
//! hides its `core` atomic from Loom. A core that sleeps for ever is a deadlock, which Loom reports. The `Arc` is the standard
//! library's, because dropping Loom's own one after a deadlock aborts the process.
//!
//! Every access of the crate is `SeqCst`, so all of them have one total order. Loom regards a `SeqCst` load or store as weaker and
//! says that this gives false alarms, so each is restated as a read-modify-write, which always has the latest value.
use std::sync::Arc;

use loom::sync::atomic::{AtomicU64, Ordering::SeqCst};
use loom::sync::{Condvar, Mutex};
use loom::thread;

/// The number while a table's change is in progress, which leaves out every other table.
const CHANGED: u64 = u64::MAX;

/// The three values of the list's word.
const NOBODY: u64 = u64::MIN;
const SOMEBODY: u64 = u64::MAX;
const TAKEN: u64 = SOMEBODY / 2;

fn latest(atomic: &AtomicU64) -> u64 {
    atomic.fetch_add(0, SeqCst)
}

/// A logical core that sleeps until it is woken, and keeps a wake that comes before its park.
struct Core {
    is_woken: Mutex<bool>,
    woken: Condvar,
}

impl Core {
    fn new() -> Arc<Self> {
        Arc::new(Core {
            is_woken: Mutex::new(false),
            woken: Condvar::new(),
        })
    }

    fn wake(&self) {
        *self.is_woken.lock().unwrap() = true;
        self.woken.notify_one();
    }

    fn park(&self) {
        let mut is_woken = self.is_woken.lock().unwrap();
        while !*is_woken {
            is_woken = self.woken.wait(is_woken).unwrap();
        }
        *is_woken = false;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mistake {
    Nothing,
    DoesNotLookAgain,
    LooksAgainAndWakesNobody,
}

struct Storage {
    number: AtomicU64,
    word: AtomicU64,
    wakers: Mutex<Vec<Arc<Core>>>,
    mistake: Mistake,
}

impl Storage {
    fn in_change(mistake: Mistake) -> Arc<Self> {
        Arc::new(Storage {
            number: AtomicU64::new(CHANGED),
            word: AtomicU64::new(NOBODY),
            wakers: Mutex::new(Vec::new()),
            mistake,
        })
    }

    fn take(&self) -> Result<Vec<Arc<Core>>, ()> {
        if self.word.swap(TAKEN, SeqCst) == TAKEN {
            return Err(());
        }
        Ok(std::mem::take(&mut *self.wakers.lock().unwrap()))
    }

    fn put(&self, wakers: Vec<Arc<Core>>) {
        let word = if wakers.is_empty() { NOBODY } else { SOMEBODY };
        *self.wakers.lock().unwrap() = wakers;
        self.word.swap(word, SeqCst);
    }

    fn keep(&self, core: &Arc<Core>) -> bool {
        let Ok(mut wakers) = self.take() else {
            return false;
        };
        wakers.push(core.clone());
        self.put(wakers);
        true
    }

    fn wake(&self) {
        if latest(&self.word) == NOBODY {
            return;
        }
        if let Ok(wakers) = self.take() {
            self.put(Vec::new());
            wakers.into_iter().for_each(|core| core.wake());
        }
    }

    fn end_change(&self) {
        self.number.fetch_sub(CHANGED, SeqCst);
        self.wake();
    }

    fn is_changed(&self) -> bool {
        latest(&self.number) == CHANGED
    }

    /// Answers whether the core may try again, and keeps its waker when not.
    fn poll_changeable(&self, core: &Arc<Core>) -> bool {
        if !self.is_changed() || !self.keep(core) {
            return true;
        }
        if self.mistake == Mistake::DoesNotLookAgain || self.is_changed() {
            return false;
        }
        if self.mistake != Mistake::LooksAgainAndWakesNobody {
            self.wake();
        }
        true
    }

    fn wait_until_changeable(&self, core: &Arc<Core>) {
        while self.is_changed() {
            if !self.poll_changeable(core) {
                core.park();
            } else {
                // Another thread has the right to the list, so the model lets it go on.
                thread::yield_now();
            }
        }
    }
}

fn waiters_of_one_change(waiters: usize, mistake: Mistake) {
    let mut model = loom::model::Builder::new();
    // Every order of three threads takes longer than seven minutes, so the model stops a thread in the middle of its work this often at most.
    model.preemption_bound = (waiters > 1).then_some(6);
    model.check(move || {
        let storage = Storage::in_change(mistake);
        let waiting: Vec<_> = (1..waiters)
            .map(|_| {
                let storage = storage.clone();
                thread::spawn(move || storage.wait_until_changeable(&Core::new()))
            })
            .collect();
        let changing = {
            let storage = storage.clone();
            thread::spawn(move || storage.end_change())
        };
        storage.wait_until_changeable(&Core::new());
        changing.join().unwrap();
        for waiting in waiting {
            waiting.join().unwrap();
        }
    });
}

#[test]
fn a_core_that_waits_is_woken_in_every_order() {
    waiters_of_one_change(1, Mistake::Nothing);
}

#[test]
fn two_cores_that_wait_are_both_woken() {
    waiters_of_one_change(2, Mistake::Nothing);
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_waiter_that_does_not_look_again_after_it_kept_its_waker() {
    waiters_of_one_change(1, Mistake::DoesNotLookAgain);
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_waiter_that_sees_the_end_and_wakes_nobody() {
    waiters_of_one_change(2, Mistake::LooksAgainAndWakesNobody);
}
