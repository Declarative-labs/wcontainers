#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_infallible_clone::InfallibleClone;

verus! {

pub trait Interrupter: Sized + Send + Sync + InfallibleClone {
    type InterruptFlag: InterruptFlag;

    /// Whether `interrupt_flag` was made with this interrupter.
    spec fn is_paired_with(&self, interrupt_flag: Self::InterruptFlag) -> bool;

    /// Whether `on_interrupt_requested` may run.
    spec fn may_request_interrupt(&self) -> bool;

    /// Returns an interrupter and its flag; using it sets the flag and runs `on_interrupt_requested`.
    fn new(on_interrupt_requested: impl InterruptRequestedCallback) -> (made: Result<
        (Self, Self::InterruptFlag),
        NewError,
    >)
        ensures
            made matches Ok((interrupter, interrupt_flag)) ==> {
                &&& interrupter.is_paired_with(interrupt_flag)
                &&& interrupter.may_request_interrupt()
                    == on_interrupt_requested.call_requirements()
                &&& forall|interrupt_receipt| #[trigger]
                    interrupt_flag.was_interrupted(interrupt_receipt)
                        ==> on_interrupt_requested.ensures_on_call()
            },
        no_unwind
    ;

    /// Triggers an interrupt to whatever this interrupter instance is associated with, through the `on_interrupt_requested` callback.
    fn interrupt(self)
        requires
            self.may_request_interrupt(),
        ensures
            forall|interrupt_flag: Self::InterruptFlag, interrupt_receipt|
                self.is_paired_with(interrupt_flag) ==> #[trigger] interrupt_flag.was_interrupted(
                    interrupt_receipt,
                ),
        no_unwind
    ;
}

// VERUS: what an `InfallibleClosure` ensures is prophetic, which an invariant cannot hold, so the callback is a trait of its own.
#[allow(
    reviewable::independent_trait,
    reason = "it is the callback that `Interrupter::new` is given, whose promise the interrupter keeps in an invariant"
)]
pub trait InterruptRequestedCallback: Send + Sync + 'static {
    spec fn call_requirements(&self) -> bool;

    spec fn ensures_on_call(&self) -> bool;

    fn call(&self)
        requires
            self.call_requirements(),
        ensures
            self.ensures_on_call(),
        no_unwind
    ;
}

pub trait InterruptFlag {
    /// A value that represents an interrupt that was triggered at some point in time.
    type InterruptReceipt;

    spec fn was_interrupted(&self, interrupt_receipt: Self::InterruptReceipt) -> bool;

    /// Returns the interrupt receipt of the associated interrupter, if it has been triggered.
    fn read(&self) -> (interrupt_receipt: Option<Self::InterruptReceipt>)
        ensures
            interrupt_receipt matches Some(interrupt_receipt) ==> self.was_interrupted(
                interrupt_receipt,
            ),
        no_unwind
    ;
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum NewError {
    #[error("no memory is left for the interrupter")]
    OutOfMemory,
}

} // verus!
