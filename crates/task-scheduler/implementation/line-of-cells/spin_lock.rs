// A lock that lets one thread at a time change its value, which waits by trying one compare-and-swap again and again.
use core::marker::PhantomData;
use vstd::atomic_ghost::atomic_with_ghost;
use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate};
use vstd::cell::CellId;
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::predicate::Predicate;
use vstd::prelude::*;
use wcontainers_standard_library_assumptions::new_ghost_atomic_bool;

verus! {

/// A lock of one value, with a statement that is true of the value whenever no thread has the lock.
pub(crate) struct SpinLock<Value, Statement: Predicate<Value>> {
    is_locked: AtomicBool<
        SpinLockConstant<Statement>,
        Option<PointsTo<Value>>,
        ValueOfUnlockedLock<Statement>,
    >,
    value: PCell<Value>,
}

/// The cell with the value of one lock, and the statement of that value.
ghost struct SpinLockConstant<Statement> {
    cell: CellId,
    statement: Statement,
}

/// The invariant of a lock's flag, which keeps the access to the value while no thread has the lock.
struct ValueOfUnlockedLock<Statement> {
    statement: PhantomData<Statement>,
}

impl<Value, Statement: Predicate<Value>> AtomicInvariantPredicate<
    SpinLockConstant<Statement>,
    bool,
    Option<PointsTo<Value>>,
> for ValueOfUnlockedLock<Statement> {
    closed spec fn atomic_inv(
        identity: SpinLockConstant<Statement>,
        is_locked: bool,
        access: Option<PointsTo<Value>>,
    ) -> bool {
        if is_locked {
            access is None
        } else {
            &&& access is Some
            &&& access->0.id() == identity.cell
            &&& identity.statement.predicate(*access->0.value())
        }
    }
}

/// The predicate that is true of any value.
pub(crate) struct AnyValue;

impl<Value> Predicate<Value> for AnyValue {
    open spec fn predicate(&self, value: Value) -> bool {
        true
    }
}

/// The proof-only access to the value of a lock for the thread that has the lock.
pub(crate) struct SpinLockGuard<Value> {
    access: Tracked<PointsTo<Value>>,
}

impl<Value> SpinLockGuard<Value> {
    /// The value of the lock.
    pub(crate) closed spec fn value(self) -> Value {
        *self.access@.value()
    }
}

impl<Value, Statement: Predicate<Value>> SpinLock<Value, Statement> {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.is_locked.well_formed() && self.is_locked.constant().cell == self.value.id()
    }
}

impl<Value: Send, Statement: Predicate<Value>> SpinLock<Value, Statement> {
    /// What is true of the value whenever no thread has the lock.
    pub(crate) closed spec fn statement(&self) -> Statement {
        self.is_locked.constant().statement
    }

    pub(crate) closed spec fn is_guard_of(&self, guard: SpinLockGuard<Value>) -> bool {
        guard.access@.id() == self.value.id()
    }

    /// Makes an unlocked lock of the value.
    #[allow(reviewable::proof_only_argument, reason = "the statement of a value exists only in proofs")]
    pub(crate) fn new(value: Value, statement: Ghost<Statement>) -> (made: Self)
        requires
            statement@.predicate(value),
        ensures
            made.statement() == statement@,
        no_unwind
    {
        let (value, Tracked(access)) = PCell::new(value);
        let ghost identity = SpinLockConstant { cell: value.id(), statement: statement@ };
        let is_locked = new_ghost_atomic_bool(Ghost(identity), false, Tracked(Some(access)));
        SpinLock { is_locked, value }
    }

    // VERUS: this loop has no proof that it ends, because nothing here says that another thread unlocks or that this thread ever wins the flag.
    /// Waits until no other thread has the lock, and locks it.
    #[verifier::exec_allows_no_decreases_clause]
    pub(crate) fn lock(&self) -> (guard: SpinLockGuard<Value>)
        ensures
            self.is_guard_of(guard),
            self.statement().predicate(guard.value()),
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        loop
            invariant
                self.is_locked.well_formed(),
                self.is_locked.constant().cell == self.value.id(),
        {
            // A thread that waits only reads the flag, so that it does not take the flag's memory away from the thread that has the lock.
            if atomic_with_ghost!(&self.is_locked => load(); ghost access => {}) {
                continue;
            }
            let tracked mut locked: Option<PointsTo<Value>> = None;
            let swapped =
                atomic_with_ghost!(&self.is_locked => compare_exchange(false, true);
                    returning swapped;
                    ghost access => {
                        if swapped is Ok {
                            locked = access;
                            access = None;
                        }
                    }
                );
            if swapped.is_ok() {
                return SpinLockGuard { access: Tracked(locked.tracked_unwrap()) };
            }
        }
    }

    /// Shows that a lock is never locked twice at once.
    pub(crate) proof fn lemma_one_thread_has_the_lock(
        &self,
        tracked first: &mut SpinLockGuard<Value>,
        tracked second: &SpinLockGuard<Value>,
    )
        requires
            self.is_guard_of(*old(first)),
            self.is_guard_of(*second),
        ensures
            false,
    {
        first.access.borrow_mut().is_exclusive(second.access.borrow());
    }

    /// Borrows the value for the thread that has the lock.
    pub(crate) fn value_mut<'guard>(
        &'guard self,
        guard: &'guard mut SpinLockGuard<Value>,
    ) -> (value: &'guard mut Value)
        requires
            self.is_guard_of(*old(guard)),
        ensures
            *value == old(guard).value(),
            *final(value) == final(guard).value(),
            self.is_guard_of(*final(guard)),
        no_unwind
    {
        self.value.borrow_mut(Tracked(guard.access.borrow_mut()))
    }

    pub(crate) fn unlock(&self, guard: SpinLockGuard<Value>)
        requires
            self.is_guard_of(guard),
            self.statement().predicate(guard.value()),
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        let tracked access = guard.access.get();
        atomic_with_ghost!(&self.is_locked => store(false);
            ghost unlocked => {
                unlocked = Some(access);
            }
        );
    }
}

} // verus!
