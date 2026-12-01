#![no_std]

use vstd::prelude::*;

verus! {

pub trait Interrupter: Sized + Send + Sync {
    type InterruptFlag: InterruptFlag;

    /// Whether `interrupt_flag` was made with this interrupter.
    spec fn is_paired_with(&self, interrupt_flag: Self::InterruptFlag) -> bool;

    /// Whether `on_interrupt_requested` may run.
    spec fn may_request_interrupt(&self) -> bool;

    /// Returns an interrupter and its flag; using it sets the flag and runs `on_interrupt_requested`.
    fn new(on_interrupt_requested: impl FnOnce() + Send + Sync + 'static) -> (made: (
        Self,
        Self::InterruptFlag,
    ))
        ensures
            made.0.is_paired_with(made.1),
            made.0.may_request_interrupt() == on_interrupt_requested.requires(()),
            forall|interrupt_receipt| #[trigger]
                made.1.was_interrupted(interrupt_receipt) ==> on_interrupt_requested.ensures(
                    (),
                    (),
                ),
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
    ;
}

} // verus!
