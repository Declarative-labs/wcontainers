#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::sync::Arc;
use vstd::atomic_ghost::atomic_with_ghost;
use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate};
use vstd::prelude::*;
use wcontainers_interrupter::{InterruptFlag, InterruptRequestedCallback, Interrupter, NewError};
use wcontainers_standard_library_assumptions::{
    new_ghost_atomic_bool, try_new_arc_ghost_atomic_bool, try_new_box,
};

verus! {

pub struct AtomicInterrupter {
    state: InterrupterState,
}

pub struct AtomicInterruptFlag {
    interrupted: SharedFlag,
}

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

struct SharedFlag {
    atomic: Arc<AtomicBool<bool, (), SetOnlyAfterCallbackReturned>>,
}

struct InterrupterState {
    interrupted: SharedFlag,
    on_interrupt_requested: Box<dyn CallableOnce>,
}

impl SharedFlag {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.atomic.well_formed()
    }
}

impl InterrupterState {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.interrupted.atomic.constant() == self.on_interrupt_requested.was_called()
    }
}

// A `dyn` cannot be called with `self` by value, so the callback is boxed behind this trait, whose call takes the box.
trait CallableOnce: Send + Sync {
    spec fn is_callable(&self) -> bool;

    spec fn was_called(&self) -> bool;

    fn call_once(self: Box<Self>)
        requires
            self.is_callable(),
        ensures
            self.was_called(),
        no_unwind
    ;
}

struct BoxedCallback<Callback: InterruptRequestedCallback> {
    callback: Callback,
}

impl<Callback: InterruptRequestedCallback> CallableOnce for BoxedCallback<Callback> {
    spec fn is_callable(&self) -> bool {
        self.callback.call_requirements()
    }

    spec fn was_called(&self) -> bool {
        self.callback.ensures_on_call()
    }

    fn call_once(self: Box<Self>) {
        self.callback.call()
    }
}

impl Interrupter for AtomicInterrupter {
    type InterruptFlag = AtomicInterruptFlag;

    closed spec fn is_paired_with(&self, interrupt_flag: AtomicInterruptFlag) -> bool {
        self.state.interrupted.atomic == interrupt_flag.interrupted.atomic
    }

    closed spec fn may_request_interrupt(&self) -> bool {
        self.state.on_interrupt_requested.is_callable()
    }

    fn new(on_interrupt_requested: impl InterruptRequestedCallback) -> (made: Result<
        (AtomicInterrupter, AtomicInterruptFlag),
        NewError,
    >) {
        let boxed = match try_new_box(BoxedCallback { callback: on_interrupt_requested }) {
            Ok(boxed) => boxed,
            Err(_) => return Err(NewError::OutOfMemory),
        };
        let on_interrupt_requested: Box<dyn CallableOnce> = boxed;
        let atomic = match try_new_arc_ghost_atomic_bool(
            new_ghost_atomic_bool(Ghost(on_interrupt_requested.was_called()), false, Tracked(())),
        ) {
            Ok(atomic) => atomic,
            Err(_) => return Err(NewError::OutOfMemory),
        };
        let interrupt_flag = AtomicInterruptFlag {
            interrupted: SharedFlag { atomic: atomic.clone() },
        };
        let state = InterrupterState { interrupted: SharedFlag { atomic }, on_interrupt_requested };
        Ok((AtomicInterrupter { state }, interrupt_flag))
    }

    fn interrupt(self) {
        proof {
            use_type_invariant(&self.state);
            use_type_invariant(&self.state.interrupted);
        }
        self.state.on_interrupt_requested.call_once();
        atomic_with_ghost!(&*self.state.interrupted.atomic => store(true); ghost no_ghost_state => {});
    }
}

impl InterruptFlag for AtomicInterruptFlag {
    type InterruptReceipt = AtomicInterruptReceipt;

    closed spec fn was_interrupted(&self, interrupt_receipt: AtomicInterruptReceipt) -> bool {
        self.interrupted.atomic.constant()
    }

    fn read(&self) -> (interrupt_receipt: Option<AtomicInterruptReceipt>) {
        proof {
            use_type_invariant(&self.interrupted);
        }
        let interrupted =
            atomic_with_ghost!(&*self.interrupted.atomic => load(); ghost no_ghost_state => {});
        if interrupted {
            Some(AtomicInterruptReceipt)
        } else {
            None
        }
    }
}

} // verus!
