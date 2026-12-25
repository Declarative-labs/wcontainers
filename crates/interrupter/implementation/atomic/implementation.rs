#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use vstd::atomic_ghost::atomic_with_ghost;
use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate};
use vstd::prelude::*;
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_interrupter::{InterruptFlag, InterruptRequestedCallback, Interrupter, NewError};
use wcontainers_standard_library_assumptions::{
    new_ghost_atomic_bool, try_new_arc, try_new_arc_ghost_atomic_bool,
};

verus! {

pub struct AtomicInterrupter {
    // Every clone of the interrupter has the same one, so the callback in it is dropped with the last clone.
    interrupt: Arc<dyn InterruptWithAnyCallback>,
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

impl SharedFlag {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.atomic.well_formed()
    }

    /// What the callback ensures once it has returned.
    spec fn callback_returned(&self) -> bool {
        self.atomic.constant()
    }
}

// VERUS: no unsizing of a struct whose last field is the callback, so what all clones of an interrupter share is behind this trait instead.
trait InterruptWithAnyCallback: Send + Sync {
    spec fn may_interrupt(&self) -> bool;

    spec fn interrupted(&self) -> SharedFlag;

    fn interrupt(&self)
        requires
            self.may_interrupt(),
        ensures
            self.interrupted().callback_returned(),
        no_unwind
    ;
}

struct InterruptWithCallback<Callback: InterruptRequestedCallback> {
    callback: Callback,
    interrupted: SharedFlag,
}

impl<Callback: InterruptRequestedCallback> InterruptWithCallback<Callback> {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.interrupted.callback_returned() == self.callback.ensures_on_call()
    }
}

impl<Callback: InterruptRequestedCallback> InterruptWithAnyCallback for InterruptWithCallback<
    Callback,
> {
    spec fn may_interrupt(&self) -> bool {
        self.callback.call_requirements()
    }

    spec fn interrupted(&self) -> SharedFlag {
        self.interrupted
    }

    fn interrupt(&self) {
        proof {
            use_type_invariant(self);
            use_type_invariant(&self.interrupted);
        }
        self.callback.call();
        atomic_with_ghost!(&*self.interrupted.atomic => store(true); ghost no_ghost_state => {});
    }
}

impl InfallibleClone for AtomicInterrupter {
    fn clone(&self) -> (copy: Self) {
        AtomicInterrupter { interrupt: self.interrupt.clone() }
    }
}

impl Interrupter for AtomicInterrupter {
    type InterruptFlag = AtomicInterruptFlag;

    closed spec fn is_paired_with(&self, interrupt_flag: AtomicInterruptFlag) -> bool {
        self.interrupt.interrupted() == interrupt_flag.interrupted
    }

    closed spec fn may_request_interrupt(&self) -> bool {
        self.interrupt.may_interrupt()
    }

    fn new(on_interrupt_requested: impl InterruptRequestedCallback) -> (made: Result<
        (AtomicInterrupter, AtomicInterruptFlag),
        NewError,
    >) {
        let ghost ensures_on_call = on_interrupt_requested.ensures_on_call();
        let atomic = match try_new_arc_ghost_atomic_bool(
            new_ghost_atomic_bool(Ghost(ensures_on_call), false, Tracked(())),
        ) {
            Ok(atomic) => atomic,
            Err(_) => return Err(NewError::OutOfMemory),
        };
        let interrupt_flag = AtomicInterruptFlag {
            interrupted: SharedFlag { atomic: atomic.clone() },
        };
        let interrupt = InterruptWithCallback {
            callback: on_interrupt_requested,
            interrupted: SharedFlag { atomic },
        };
        // This drops the callback if no memory is left, and Verus accepts only a `Drop` that never unwinds.
        match try_new_arc(interrupt) {
            Ok(interrupt) => Ok((AtomicInterrupter { interrupt }, interrupt_flag)),
            Err(_) => Err(NewError::OutOfMemory),
        }
    }

    fn interrupt(self) {
        self.interrupt.interrupt()
    }
}

impl InterruptFlag for AtomicInterruptFlag {
    type InterruptReceipt = AtomicInterruptReceipt;

    closed spec fn was_interrupted(&self, interrupt_receipt: AtomicInterruptReceipt) -> bool {
        self.interrupted.callback_returned()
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
