#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};
use vstd::prelude::*;
use wcontainers_interrupter::{InterruptFlag, Interrupter};

verus! {

pub struct AtomicInterrupter {
    interrupted: Arc<AtomicBool>,
    on_interrupt_requested: Box<dyn CallableOnce>,
}

pub struct AtomicInterruptFlag {
    interrupted: Arc<AtomicBool>,
}

#[derive(Debug)]
pub struct AtomicInterruptReceipt;

// VERUS: no `dyn FnOnce()`, so the closure is boxed behind this trait.
trait CallableOnce: Send + Sync {
    fn call_once(self: Box<Self>);
}

// VERUS: a closure's precondition is not part of its type, so this wrapper holds it as a type invariant.
struct CallableClosure<Closure: FnOnce()> {
    closure: Closure,
}

impl<Closure: FnOnce()> CallableClosure<Closure> {
    #[verifier::type_invariant]
    closed spec fn is_callable(&self) -> bool {
        self.closure.requires(())
    }
}

impl<Closure: FnOnce() + Send + Sync> CallableOnce for CallableClosure<Closure> {
    fn call_once(self: Box<Self>) {
        proof {
            use_type_invariant(&*self);
        }
        (self.closure)()
    }
}

impl Interrupter for AtomicInterrupter {
    type InterruptFlag = AtomicInterruptFlag;

    closed spec fn is_paired_with(&self, interrupt_flag: AtomicInterruptFlag) -> bool {
        self.interrupted == interrupt_flag.interrupted
    }

    fn new(on_interrupt_requested: impl FnOnce() + Send + Sync + 'static) -> (made: (
        AtomicInterrupter,
        AtomicInterruptFlag,
    )) {
        let interrupted = Arc::new(AtomicBool::new(false));
        (
            AtomicInterrupter {
                interrupted: interrupted.clone(),
                on_interrupt_requested: Box::new(
                    CallableClosure { closure: on_interrupt_requested },
                ),
            },
            AtomicInterruptFlag { interrupted },
        )
    }

    fn interrupt(self) {
        self.interrupted.store(true, Ordering::Release);
        self.on_interrupt_requested.call_once();
    }
}

impl InterruptFlag for AtomicInterruptFlag {
    type InterruptReceipt = AtomicInterruptReceipt;

    closed spec fn was_interrupted(&self, interrupt_receipt: AtomicInterruptReceipt) -> bool {
        true
    }

    fn read(&self) -> (interrupt_receipt: Option<AtomicInterruptReceipt>) {
        if self.interrupted.load(Ordering::Acquire) {
            Some(AtomicInterruptReceipt)
        } else {
            None
        }
    }
}

} // verus!
