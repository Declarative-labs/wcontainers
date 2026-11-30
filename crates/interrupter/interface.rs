#![no_std]

use vstd::prelude::*;

verus! {

pub trait Interrupter: Sized + Send + Sync {
    type InterruptFlag: InterruptFlag;

    /// Whether `interrupt_flag` was made with this interrupter.
    spec fn is_paired_with(&self, interrupt_flag: Self::InterruptFlag) -> bool;

    /// Returns an interrupter and its flag; using it sets the flag and runs `on_interrupt_requested`.
    // VERUS: no call of a closure without its precondition, so `new` requires it.
    fn new(on_interrupt_requested: impl FnOnce() + Send + Sync + 'static) -> (made: (
        Self,
        Self::InterruptFlag,
    ))
        requires
            on_interrupt_requested.requires(()),
        ensures
            made.0.is_paired_with(made.1),
    ;

    /// Triggers an interrupt to whatever this interrupter instance is associated with, through the `on_interrupt_requested` callback.
    fn interrupt(self);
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
