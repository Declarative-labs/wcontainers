#![no_std]

use vstd::prelude::*;
use wcontainers_interrupter::Interrupter;
use wcontainers_machine_owned::CoreIndex;

verus! {

/// The means of stopping whatever task runs on one logical core.
// https://man7.org/linux/man-pages/man7/sched.7.html#:~:text=the%20currently%20running%20thread%20will%20be%20preempted
pub trait CorePreempter: Sized {
    type Interrupter: Interrupter;

    /// The amount of running after which the preempter stops a run.
    // https://man7.org/linux/man-pages/man7/sched.7.html#:~:text=allowed%20to%20run%20only%20for%20a%20maximum%20time%20quantum
    type Quantum;

    spec fn bound_core_index(&self) -> CoreIndex;

    /// The preempter that an `arm` with the interrupter and the quantum turns this one into.
    spec fn after_arm(self, interrupter: Self::Interrupter, quantum: Self::Quantum) -> Self;

    broadcast proof fn lemma_always_true(
        &self,
        interrupter: Self::Interrupter,
        quantum: Self::Quantum,
    )
        ensures
            #[trigger] self.after_arm(interrupter, quantum).bound_core_index()
                == self.bound_core_index(),
    ;

    /// Arms the preempter with the interrupter and the quantum of the logical core's next run.
    // https://man7.org/linux/man-pages/man2/timer_settime.2.html#:~:text=arms%20(starts)%20the%20timer
    fn arm(&mut self, interrupter: Self::Interrupter, quantum: Self::Quantum)
        requires
            interrupter.may_request_interrupt(),
        ensures
            *final(self) == old(self).after_arm(interrupter, quantum),
        no_unwind
    ;
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_core_preempter_default {
    CorePreempter::lemma_always_true,
}

} // verus!
