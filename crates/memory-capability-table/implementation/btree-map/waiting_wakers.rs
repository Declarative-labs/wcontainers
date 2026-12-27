//! The wakers of the logical cores that wait until a change of a common address space ends.
use alloc::vec::Vec;
use vstd::atomic_ghost::{atomic_with_ghost, AtomicInvariantPredicate, AtomicU64};
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::cell::CellId;
use vstd::prelude::*;
use wcontainers_infallible_waker::InfallibleWaker;
use wcontainers_standard_library_assumptions::{
    new_ghost_atomic_u64, new_vector, pop_vector, try_push_vector,
};

verus! {

/// The word while no waker is in the list and no thread has the right to it.
const NO_WAKER: u64 = u64::MIN;

/// The word while the list has a waker and no thread has the right to it.
const HAS_WAKER: u64 = u64::MAX;

/// The word while one thread has the right to the list, for a few steps: neither of the two other values.
const IS_TAKEN: u64 = HAS_WAKER / 2;

/// The invariant of the word, which keeps the right to the list while no thread has it.
struct RightIsHereUnlessTaken;

impl AtomicInvariantPredicate<
    CellId,
    u64,
    Option<PointsTo<Vec<InfallibleWaker>>>,
> for RightIsHereUnlessTaken {
    closed spec fn atomic_inv(
        cell: CellId,
        word: u64,
        right: Option<PointsTo<Vec<InfallibleWaker>>>,
    ) -> bool {
        match right {
            Some(right) => word != IS_TAKEN && right.id() == cell,
            None => word == IS_TAKEN,
        }
    }
}

/// The wakers of the logical cores that wait until a change ends.
pub(crate) struct WaitingWakers {
    word: AtomicU64<CellId, Option<PointsTo<Vec<InfallibleWaker>>>, RightIsHereUnlessTaken>,
    wakers: PCell<Vec<InfallibleWaker>>,
}

/// The failure to have the right to the list while another thread has it.
struct ListTaken;

impl WaitingWakers {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.word.well_formed() && self.word.constant() == self.wakers.id()
    }

    pub(crate) fn new() -> Self
        no_unwind
    {
        let (wakers, Tracked(right)) = PCell::new(new_vector());
        let word = new_ghost_atomic_u64(Ghost(wakers.id()), NO_WAKER, Tracked(Some(right)));
        WaitingWakers { word, wakers }
    }

    /// Takes every waker out of the list, and the right to the list with them.
    fn take(&self) -> (taken: Result<
        (Vec<InfallibleWaker>, Tracked<PointsTo<Vec<InfallibleWaker>>>),
        ListTaken,
    >)
        ensures
            taken matches Ok((_, right)) ==> right@.id() == self.wakers.id(),
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        let tracked mut right: Option<PointsTo<Vec<InfallibleWaker>>> = None;
        let before =
            atomic_with_ghost!(&self.word => swap(IS_TAKEN); update before -> after; ghost kept => {
                vstd::modes::tracked_swap(&mut kept, &mut right);
            });
        if before == IS_TAKEN {
            return Err(ListTaken);
        }
        let tracked mut right = right.tracked_unwrap();
        let wakers = self.wakers.replace(Tracked(&mut right), new_vector());
        Ok((wakers, Tracked(right)))
    }

    /// Puts the wakers in the list, and gives the right to the list back.
    #[allow(reviewable::proof_only_argument, reason = "the right to a cell exists only in proofs")]
    fn put(
        &self,
        wakers: Vec<InfallibleWaker>,
        Tracked(right): Tracked<PointsTo<Vec<InfallibleWaker>>>,
    )
        requires
            right.id() == self.wakers.id(),
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        let word = if wakers.len() == usize::MIN {
            NO_WAKER
        } else {
            HAS_WAKER
        };
        let tracked mut right = right;
        drop_value(self.wakers.replace(Tracked(&mut right), wakers));
        atomic_with_ghost!(&self.word => store(word); ghost kept => {
            kept = Some(right);
        });
    }

    /// Adds the waker to the list; false when another thread has the right to the list, or when no memory is left for the waker.
    ///
    /// Without memory the list is emptied and every waker in it is woken, so that whoever still waits asks again.
    pub(crate) fn keep(&self, waker: InfallibleWaker) -> (kept: bool)
        no_unwind
    {
        let (mut wakers, Tracked(right)) = match self.take() {
            Ok(taken) => taken,
            Err(ListTaken) => {
                drop_value(waker);
                return false;
            },
        };
        let pushed = try_push_vector(&mut wakers, waker);
        let is_kept = pushed.is_ok();
        drop_value(pushed);
        if is_kept {
            self.put(wakers, Tracked(right));
            return true;
        }
        self.put(new_vector(), Tracked(right));
        wake_all(wakers);
        false
    }

    /// Wakes every waker in the list and empties it, which costs one load when it is empty.
    ///
    /// A thread that has the right to the list meanwhile looks at the change again after its `keep`, and then calls this itself.
    pub(crate) fn wake(&self)
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        let word = atomic_with_ghost!(&self.word => load(); ghost kept => {});
        if word == NO_WAKER {
            return;
        }
        let (wakers, Tracked(right)) = match self.take() {
            Ok(taken) => taken,
            Err(ListTaken) => return,
        };
        self.put(new_vector(), Tracked(right));
        wake_all(wakers);
    }
}

/// Wakes each of the wakers, which are in no list any more.
fn wake_all(wakers: Vec<InfallibleWaker>)
    no_unwind
{
    let mut wakers = wakers;
    while let Some(waker) = pop_vector(&mut wakers)
        decreases wakers@.len(),
    {
        waker.wake();
    }
    drop_value(wakers);
}

/// Drops the value.
// VERUS: no clause can say that the drop of a `dyn` type never unwinds, so such a value is dropped as one of a type parameter.
fn drop_value<T>(value: T)
    no_unwind
{
    let _ = value;
}

} // verus!
