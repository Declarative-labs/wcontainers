#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use vstd::prelude::*;
use wcontainers_infallible_clone::InfallibleClone;

// A copy of the standard library's `Wake`, `Waker` and `Context` in their own shape, which is not this project's design to review.
// VERUS: the standard `Wake`, `Waker` and `Context` cannot say `no_unwind`, so these copy them, as concrete types with their one-line bodies.
verus! {

/// The implementation of waking a task on an executor.
pub trait InfallibleWake {
    /// Wake this task.
    fn wake(self: Arc<Self>)
        no_unwind
    ;

    /// Wake this task without consuming the waker.
    fn wake_by_ref(self: &Arc<Self>)
        no_unwind
    {
        self.clone().wake();
    }
}

/// An `InfallibleWaker` is a handle for waking up a task by notifying its executor that it is ready to be run.
pub struct InfallibleWaker {
    waker: Arc<dyn ErasedWake>,
}

impl InfallibleWaker {
    /// Wakes up the task associated with this `InfallibleWaker`.
    pub fn wake(self)
        no_unwind
    {
        self.waker.wake()
    }

    /// Wakes up the task associated with this `InfallibleWaker` without consuming the `InfallibleWaker`.
    pub fn wake_by_ref(&self)
        no_unwind
    {
        self.waker.clone().wake_by_ref()
    }

    /// Use an [`InfallibleWake`]-able type as an `InfallibleWaker`.
    // VERUS: an implementation of `From` cannot say `no_unwind`, so `from` is a function of the type itself.
    pub fn from<W: InfallibleWake + Send + Sync + 'static>(waker: Arc<W>) -> InfallibleWaker
        no_unwind
    {
        InfallibleWaker { waker }
    }
}

// VERUS: an implementation of `Clone` cannot say `no_unwind`, so `clone` is the one of `InfallibleClone`.
impl InfallibleClone for InfallibleWaker {
    fn clone(&self) -> (copy: Self) {
        InfallibleWaker { waker: self.waker.clone() }
    }
}

/// The context of an asynchronous task.
pub struct InfallibleContext<'a> {
    waker: &'a InfallibleWaker,
}

impl<'a> InfallibleContext<'a> {
    /// Creates a new `InfallibleContext` from a [`&InfallibleWaker`](InfallibleWaker).
    #[must_use]
    pub const fn from_waker(waker: &'a InfallibleWaker) -> Self
        no_unwind
    {
        InfallibleContext { waker }
    }

    /// Returns a reference to the [`InfallibleWaker`] for the current task.
    #[must_use]
    pub const fn waker(&self) -> &'a InfallibleWaker
        no_unwind
    {
        self.waker
    }
}

/// An [`InfallibleWake`] whose type is erased.
// Rust makes no `dyn` of a trait with a `&Arc<Self>` receiver, so `wake_by_ref` takes a clone of the `Arc` here.
trait ErasedWake: Send + Sync {
    fn wake(self: Arc<Self>)
        no_unwind
    ;

    fn wake_by_ref(self: Arc<Self>)
        no_unwind
    ;
}

impl<W: InfallibleWake + Send + Sync + 'static> ErasedWake for W {
    fn wake(self: Arc<Self>) {
        InfallibleWake::wake(self)
    }

    fn wake_by_ref(self: Arc<Self>) {
        InfallibleWake::wake_by_ref(&self)
    }
}

} // verus!
