#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::sync::Arc;
use vstd::atomic_ghost::atomic_with_ghost;
use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate};
use vstd::prelude::*;
use wcontainers_interrupter::{InterruptFlag, Interrupter};

verus! {

pub struct AtomicInterrupter {
    interrupted: Arc<AtomicBool<bool, (), SetOnlyAfterCallbackReturned>>,
    on_interrupt_requested: Box<dyn CallableOnce>,
}

pub struct AtomicInterruptFlag {
    interrupted: Arc<AtomicBool<bool, (), SetOnlyAfterCallbackReturned>>,
}

#[derive(Debug)]
pub struct AtomicInterruptReceipt;

// VERUS: no invariant over a `core` atomic, so the flag is a `vstd` atomic, which is sequentially consistent.
struct SetOnlyAfterCallbackReturned;

impl AtomicInvariantPredicate<bool, bool, ()> for SetOnlyAfterCallbackReturned {
    open spec fn atomic_inv(
        callback_returned: bool,
        interrupted: bool,
        no_ghost_state: (),
    ) -> bool {
        interrupted ==> callback_returned
    }
}

// VERUS: no `dyn FnOnce()`, so the closure is boxed behind this trait.
trait CallableOnce: Send + Sync {
    spec fn is_callable(&self) -> bool;

    spec fn was_called(&self) -> bool;

    fn call_once(self: Box<Self>)
        requires
            self.is_callable(),
        ensures
            self.was_called(),
    ;
}

struct CallableClosure<Closure: FnOnce()> {
    closure: Closure,
}

impl<Closure: FnOnce() + Send + Sync> CallableOnce for CallableClosure<Closure> {
    spec fn is_callable(&self) -> bool {
        self.closure.requires(())
    }

    spec fn was_called(&self) -> bool {
        self.closure.ensures((), ())
    }

    fn call_once(self: Box<Self>) {
        (self.closure)()
    }
}

impl AtomicInterrupter {
    #[verifier::type_invariant]
    closed spec fn is_well_formed(&self) -> bool {
        &&& self.interrupted.well_formed()
        &&& self.interrupted.constant() == self.on_interrupt_requested.was_called()
    }
}

impl AtomicInterruptFlag {
    #[verifier::type_invariant]
    closed spec fn is_well_formed(&self) -> bool {
        self.interrupted.well_formed()
    }
}

impl Interrupter for AtomicInterrupter {
    type InterruptFlag = AtomicInterruptFlag;

    closed spec fn is_paired_with(&self, interrupt_flag: AtomicInterruptFlag) -> bool {
        self.interrupted == interrupt_flag.interrupted
    }

    closed spec fn may_request_interrupt(&self) -> bool {
        self.on_interrupt_requested.is_callable()
    }

    fn new(on_interrupt_requested: impl FnOnce() + Send + Sync + 'static) -> (made: (
        AtomicInterrupter,
        AtomicInterruptFlag,
    )) {
        let on_interrupt_requested: Box<dyn CallableOnce> = Box::new(
            CallableClosure { closure: on_interrupt_requested },
        );
        let interrupted = Arc::new(
            AtomicBool::new(Ghost(on_interrupt_requested.was_called()), false, Tracked(())),
        );
        (
            AtomicInterrupter { interrupted: interrupted.clone(), on_interrupt_requested },
            AtomicInterruptFlag { interrupted },
        )
    }

    fn interrupt(self) {
        proof {
            use_type_invariant(&self);
        }
        self.on_interrupt_requested.call_once();
        atomic_with_ghost!(&*self.interrupted => store(true); ghost no_ghost_state => {});
    }
}

impl InterruptFlag for AtomicInterruptFlag {
    type InterruptReceipt = AtomicInterruptReceipt;

    closed spec fn was_interrupted(&self, interrupt_receipt: AtomicInterruptReceipt) -> bool {
        self.interrupted.constant()
    }

    fn read(&self) -> (interrupt_receipt: Option<AtomicInterruptReceipt>) {
        proof {
            use_type_invariant(self);
        }
        let interrupted =
            atomic_with_ghost!(&*self.interrupted => load(); ghost no_ghost_state => {});
        if interrupted {
            Some(AtomicInterruptReceipt)
        } else {
            None
        }
    }
}

} // verus!
