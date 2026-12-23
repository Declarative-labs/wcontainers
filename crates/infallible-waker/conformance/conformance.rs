//! Checks that a waker wakes the task it was made from, as the standard library's waker does.
#![cfg(test)]

use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_waker::{InfallibleContext, InfallibleWake, InfallibleWaker};

/// Counts the wakes of the task it stands for.
#[derive(Default)]
struct CountedTask {
    wakes: AtomicUsize,
}

impl InfallibleWake for CountedTask {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, SeqCst);
    }
}

/// Counts the wakes of each kind apart.
#[derive(Default)]
struct TaskWithBothMethods {
    wakes: AtomicUsize,
    wakes_by_ref: AtomicUsize,
}

impl InfallibleWake for TaskWithBothMethods {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.wakes_by_ref.fetch_add(1, SeqCst);
    }
}

#[test]
fn wake_wakes_once_and_drops_the_waker() {
    let task = Arc::new(CountedTask::default());
    InfallibleWaker::from(task.clone()).wake();
    assert_eq!(task.wakes.load(SeqCst), 1);
    assert_eq!(Arc::strong_count(&task), 1);
}

#[test]
fn wake_by_ref_wakes_once_and_keeps_the_waker() {
    let task = Arc::new(CountedTask::default());
    let waker = InfallibleWaker::from(task.clone());
    waker.wake_by_ref();
    assert_eq!(task.wakes.load(SeqCst), 1);
    assert_eq!(Arc::strong_count(&task), 2);
    waker.wake();
    assert_eq!(task.wakes.load(SeqCst), 2);
}

#[test]
fn each_method_reaches_the_method_of_the_same_name() {
    let task = Arc::new(TaskWithBothMethods::default());
    let waker = InfallibleWaker::from(task.clone());
    waker.wake_by_ref();
    assert_eq!(task.wakes.load(SeqCst), 0);
    assert_eq!(task.wakes_by_ref.load(SeqCst), 1);
    waker.wake();
    assert_eq!(task.wakes.load(SeqCst), 1);
    assert_eq!(task.wakes_by_ref.load(SeqCst), 1);
}

#[test]
fn clone_wakes_the_same_task() {
    let task = Arc::new(CountedTask::default());
    let other_task = Arc::new(CountedTask::default());
    let waker = InfallibleWaker::from(task.clone());
    let _other_waker = InfallibleWaker::from(other_task.clone());
    waker.clone().wake();
    waker.wake();
    assert_eq!(task.wakes.load(SeqCst), 2);
    assert_eq!(other_task.wakes.load(SeqCst), 0);
}

#[test]
fn context_gives_back_its_waker() {
    let waker = InfallibleWaker::from(Arc::new(CountedTask::default()));
    let context = InfallibleContext::from_waker(&waker);
    assert!(ptr::eq(context.waker(), &waker));
}
