// The logical cores that sleep until a task is runnable, and what wakes them when access turns come back or a change of an address space has ended.
use alloc::sync::Arc;
use alloc::vec::Vec;
use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate, atomic_with_ghost};
use vstd::prelude::*;
use wcontainers_address_space::AddressSpaceCapability;
use wcontainers_infallible_waker::{InfallibleWake, InfallibleWaker};
use wcontainers_standard_library_assumptions::{
    new_ghost_atomic_bool, new_vector, try_push_vector,
};

use crate::awaited_changes::AwaitedChanges;
use crate::group_keys::{GroupKey, has_key_that_refuses_core};
use crate::model::AllowedCores;
use crate::spin_lock::{AnyValue, SpinLock};
use crate::value_drop::drop_value;

verus! {

/// The statement of a flag that only says when to look: nothing.
struct SaysNothing;

impl AtomicInvariantPredicate<(), bool, ()> for SaysNothing {
    closed spec fn atomic_inv(constant: (), flag: bool, state: ()) -> bool {
        true
    }
}

/// A flag that logical cores read and write in one order, the same for all of them.
pub(crate) struct SharedFlag {
    flag: AtomicBool<(), (), SaysNothing>,
}

impl SharedFlag {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.flag.well_formed()
    }

    pub(crate) fn new(value: bool) -> (made: Self)
        no_unwind
    {
        SharedFlag { flag: new_ghost_atomic_bool(Ghost(()), value, Tracked(())) }
    }

    pub(crate) fn load(&self) -> bool
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        atomic_with_ghost!(&self.flag => load(); ghost state => {})
    }

    pub(crate) fn store(&self, value: bool)
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        atomic_with_ghost!(&self.flag => store(value); ghost state => {});
    }
}

/// The waker of the last poll for one logical core that answered pending, until it is removed to be woken.
///
/// For example, a later poll for the same core replaces the waker, as with the standard library's `Future::poll`.
struct CoreWaker {
    core_index: u64,
    waker: Option<InfallibleWaker>,
    /// Whether a task may be runnable on the core once other tasks give access turns back.
    awaits_turns: bool,
    /// Whether a task that lacks only access turns was enqueued since the waker was kept.
    is_told_of_turns: bool,
    /// Whether a task was enqueued for which the core is to be woken.
    is_called: bool,
}

/// The kind of waiting logical cores that one step wakes.
#[derive(Clone, Copy)]
enum Woken {
    EveryCore,
    CalledCores,
    CoresThatAwaitTurns,
}

/// One entry for each logical core that ever waited, in the order in which they first did.
struct CoreWakers {
    entries: Vec<CoreWaker>,
}

impl CoreWakers {
    /// Finds the entry of the logical core.
    fn find(&self, core_index: u64) -> (found: Option<usize>)
        ensures
            found matches Some(at) ==> at < self.entries@.len(),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.entries.len()
            decreases self.entries@.len() - at,
        {
            if self.entries[at].core_index == core_index {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    /// Puts the waker in the entry of the logical core in place of the one there, which goes to the caller; false when no memory is left for an entry.
    fn keep(&mut self, core_index: u64, spare: &mut Option<InfallibleWaker>) -> (kept: bool)
        no_unwind
    {
        if let Some(at) = self.find(core_index) {
            core::mem::swap(&mut self.entries[at].waker, spare);
            self.entries[at].awaits_turns = true;
            self.entries[at].is_told_of_turns = false;
            self.entries[at].is_called = false;
            return true;
        }
        let mut waker: Option<InfallibleWaker> = None;
        core::mem::swap(&mut waker, spare);
        let entry = CoreWaker {
            core_index,
            waker,
            awaits_turns: true,
            is_told_of_turns: false,
            is_called: false,
        };
        let pushed = try_push_vector(&mut self.entries, entry);
        let kept = pushed.is_ok();
        drop_value(pushed);
        kept
    }

    /// Calls each waiting logical core that may run the task and need not await a change of its address spaces, and returns whether there is one.
    fn call<Capability: AddressSpaceCapability>(
        &mut self,
        allowed: AllowedCores,
        changes: &AwaitedChanges<Capability>,
        key: &Option<GroupKey<Capability>>,
    ) -> (called: bool)
        no_unwind
    {
        let mut is_one_called = false;
        let mut at: usize = usize::MIN;
        while at < self.entries.len()
            decreases self.entries@.len() - at,
        {
            let core_index = self.entries[at].core_index;
            if self.entries[at].waker.is_some() && allowed.allows(core_index)
                && !changes.refuses_core(core_index) && !has_key_that_refuses_core(
                key,
                core_index,
            ) {
                self.entries[at].is_called = true;
                is_one_called = true;
            }
            at += 1;
        }
        is_one_called
    }

    /// Has each waiting logical core await access turns that may run the task once the task has them.
    fn tell_of_turns<Capability: AddressSpaceCapability>(
        &mut self,
        allowed: AllowedCores,
        changes: &AwaitedChanges<Capability>,
        key: &Option<GroupKey<Capability>>,
    )
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.entries.len()
            decreases self.entries@.len() - at,
        {
            let core_index = self.entries[at].core_index;
            if self.entries[at].waker.is_some() && allowed.allows(core_index)
                && !changes.refuses_core(core_index) && !has_key_that_refuses_core(
                key,
                core_index,
            ) {
                self.entries[at].awaits_turns = true;
                self.entries[at].is_told_of_turns = true;
            }
            at += 1;
        }
    }

    /// Removes and returns the waker of the first entry, from `from` on, that has one and whose logical core is one to wake, and where to go on.
    fn remove(&mut self, from: usize, woken: Woken) -> (removed: Option<(InfallibleWaker, usize)>)
        ensures
            removed matches Some((_, after)) ==> from < after,
        no_unwind
    {
        let mut at = from;
        while at < self.entries.len()
            invariant
                from <= at,
            decreases self.entries@.len() - at,
        {
            let is_to_wake = match woken {
                Woken::EveryCore => true,
                Woken::CalledCores => self.entries[at].is_called,
                Woken::CoresThatAwaitTurns => self.entries[at].awaits_turns,
            };
            if is_to_wake {
                let mut waker: Option<InfallibleWaker> = None;
                core::mem::swap(&mut self.entries[at].waker, &mut waker);
                self.entries[at].is_called = false;
                if let Some(waker) = waker {
                    return Some((waker, at + 1));
                }
            }
            at += 1;
        }
        None
    }

    /// Checks whether no logical core has a waker here.
    fn has_no_waker(&self) -> bool
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.entries.len()
            decreases self.entries@.len() - at,
        {
            if self.entries[at].waker.is_some() {
                return false;
            }
            at += 1;
        }
        true
    }
}

/// The logical cores that sleep until a task is runnable, and what wakes them when a change of an address space has ended.
pub(crate) struct WaitingCores {
    /// False only while no logical core waits, so that a step that makes a task runnable then pays for one load.
    may_wait: SharedFlag,
    wakers: SpinLock<CoreWakers, AnyValue>,
}

impl WaitingCores {
    pub(crate) fn new() -> (made: Self)
        no_unwind
    {
        let wakers = CoreWakers { entries: new_vector() };
        WaitingCores {
            may_wait: SharedFlag::new(false),
            wakers: SpinLock::new(wakers, Ghost(AnyValue)),
        }
    }

    /// Keeps the waker until a task becomes runnable on the logical core; false when no memory is left for it.
    ///
    /// A caller that then finds nothing runnable is woken by every later step that makes a task runnable there.
    pub(crate) fn keep(&self, core_index: u64, waker: InfallibleWaker) -> (kept: bool)
        no_unwind
    {
        // The waker that was here goes out with `spare`, so that its maker's code runs once the lock is unlocked.
        let mut spare = Some(waker);
        let mut guard = self.wakers.lock();
        let kept = self.wakers.value_mut(&mut guard).keep(core_index, &mut spare);
        self.may_wait.store(true);
        self.wakers.unlock(guard);
        drop_value(spare);
        kept
    }

    /// Says that no task lacks only access turns on the logical core, by a look at the line that came after the core's waker was kept.
    pub(crate) fn await_no_turns(&self, core_index: u64)
        no_unwind
    {
        let mut guard = self.wakers.lock();
        let wakers = self.wakers.value_mut(&mut guard);
        if let Some(at) = wakers.find(core_index) {
            // A task that came after the look may lack an access turn.
            wakers.entries[at].awaits_turns = wakers.entries[at].is_told_of_turns;
        }
        self.wakers.unlock(guard);
    }

    /// Hints whether a logical core waits; one that begins to wait while the line is locked looks at the line after that.
    pub(crate) fn has_waiting_core(&self) -> bool
        no_unwind
    {
        self.may_wait.load()
    }

    /// Calls each waiting logical core on which the task may be runnable, while the line is locked, and returns whether there is one to wake.
    ///
    /// A core that would only find that another task still changes an address space of the task is not called.
    pub(crate) fn call<Capability: AddressSpaceCapability>(
        &self,
        allowed: AllowedCores,
        changes: &AwaitedChanges<Capability>,
        key: &Option<GroupKey<Capability>>,
    ) -> (called: bool)
        no_unwind
    {
        if !self.may_wait.load() {
            return false;
        }
        let mut guard = self.wakers.lock();
        let called = self.wakers.value_mut(&mut guard).call(allowed, changes, key);
        self.wakers.unlock(guard);
        called
    }

    /// Has each waiting logical core await access turns that may run the task once the task has them, while the line is locked.
    pub(crate) fn tell_of_turns<Capability: AddressSpaceCapability>(
        &self,
        allowed: AllowedCores,
        changes: &AwaitedChanges<Capability>,
        key: &Option<GroupKey<Capability>>,
    )
        no_unwind
    {
        if !self.may_wait.load() {
            return;
        }
        let mut guard = self.wakers.lock();
        self.wakers.value_mut(&mut guard).tell_of_turns(allowed, changes, key);
        self.wakers.unlock(guard);
    }

    /// Wakes each logical core that was called, once the line is unlocked.
    pub(crate) fn wake_cores_that_are_called(&self)
        no_unwind
    {
        self.wake(Woken::CalledCores);
    }

    /// Wakes each waiting logical core on which a task may be runnable now that a task gave access turns back.
    pub(crate) fn wake_cores_that_await_turns(&self)
        no_unwind
    {
        self.wake(Woken::CoresThatAwaitTurns);
    }

    fn wake(&self, woken: Woken)
        no_unwind
    {
        if !self.may_wait.load() {
            return;
        }
        let mut from: usize = usize::MIN;
        loop
            decreases usize::MAX - from,
        {
            let mut guard = self.wakers.lock();
            let wakers = self.wakers.value_mut(&mut guard);
            let removed = wakers.remove(from, woken);
            if removed.is_none() && wakers.has_no_waker() {
                self.may_wait.store(false);
            }
            self.wakers.unlock(guard);
            // No waker's own code runs while this thread has the lock.
            match removed {
                Some((waker, after)) => {
                    waker.wake();
                    from = after;
                },
                None => return,
            }
        }
    }
}

/// The end of one change of an address space, whose waker the table wakes then.
pub(crate) struct ChangeEnd {
    /// False once the change has ended.
    is_awaited: SharedFlag,
    cores: Arc<WaitingCores>,
}

impl ChangeEnd {
    /// Makes the end of a change that may still be in progress.
    pub(crate) fn new(cores: Arc<WaitingCores>) -> Self
        no_unwind
    {
        ChangeEnd { is_awaited: SharedFlag::new(true), cores }
    }

    /// Checks whether the change may still be in progress.
    pub(crate) fn is_awaited(&self) -> bool
        no_unwind
    {
        self.is_awaited.load()
    }

    /// Says that the change has ended, and has every waiting logical core look for a runnable task.
    fn end_change(&self)
        no_unwind
    {
        self.is_awaited.store(false);
        self.cores.wake(Woken::EveryCore);
    }
}

impl InfallibleWake for ChangeEnd {
    fn wake(self: Arc<Self>) {
        self.end_change();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.end_change();
    }
}

} // verus!
