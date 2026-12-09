//! Entries kept in the first places of a vector whose later places are empty: one is added or taken out in place, with no step
//! that can unwind, and the vector is made again, twice as long, only when every place is taken.
use alloc::vec::Vec;
use vstd::prelude::*;

verus! {

/// A sequence kept in the first places of a vector; every later place is empty.
#[verifier::reject_recursive_types(T)]
pub struct Slots<T> {
    places: Vec<Option<T>>,
    live: usize,
    // How many times an entry moved one place, to make room for an added one or to close the place of one taken out.
    moved: u64,
    // How many times the vector was made again, longer.
    made: u64,
}

/// Puts the held item into a place and takes out what the place held, without a step that can unwind.
// VERUS: vstd states that indexing a vector cannot unwind, and does not state it for a slice, so the vector itself is passed.
#[allow(clippy::ptr_arg, reason = "Verus needs the vector form, as the note above says")]
fn exchange<T>(places: &mut Vec<Option<T>>, place: usize, held: &mut Option<T>)
    requires
        place < old(places)@.len(),
    ensures
        final(places)@ == old(places)@.update(place as int, *old(held)),
        *final(held) == old(places)@[place as int],
    no_unwind
{
    core::mem::swap(&mut places[place], held);
}

/// Swaps what two places hold, without a step that can unwind.
#[allow(clippy::ptr_arg, reason = "Verus needs the vector form, as the note on `exchange` says")]
fn swap_places<T>(places: &mut Vec<Option<T>>, first: usize, second: usize)
    requires
        first < old(places)@.len(),
        second < old(places)@.len(),
        first != second,
    ensures
        final(places)@ == old(places)@.update(first as int, old(places)@[second as int]).update(
            second as int,
            old(places)@[first as int],
        ),
    no_unwind
{
    let ghost before = places@;
    let mut held: Option<T> = None;
    exchange(places, first, &mut held);
    exchange(places, second, &mut held);
    exchange(places, first, &mut held);
    proof {
        assert(places@ =~= before.update(first as int, before[second as int]).update(
            second as int,
            before[first as int],
        ));
    }
}

/// Adds one to a count, stopping at the largest.
fn one_more(count: u64) -> (more: u64)
    no_unwind
{
    if count < u64::MAX {
        count + 1
    } else {
        count
    }
}

impl<T> View for Slots<T> {
    type V = Seq<T>;

    closed spec fn view(&self) -> Seq<T> {
        Seq::new(self.live as nat, |place: int| self.places@[place]->0)
    }
}

impl<T> Slots<T> {
    /// Whether the entries fill exactly the first places.
    pub closed spec fn is_well_formed(&self) -> bool {
        &&& self.live <= self.places@.len()
        &&& forall|place: int|
            0 <= place < self.places@.len() ==> (#[trigger] self.places@[place] is Some <==> place
                < self.live)
    }

    /// How many places are free.
    pub closed spec fn room(&self) -> nat {
        (self.places@.len() - self.live) as nat
    }

    /// No entries, and no places.
    pub fn empty() -> (made: Self)
        ensures
            made.is_well_formed(),
            made@ == Seq::<T>::empty(),
    {
        let made = Slots { places: Vec::new(), live: 0, moved: 0, made: 0 };
        proof {
            assert(made@ =~= Seq::<T>::empty());
        }
        made
    }

    /// How many entries there are.
    pub fn count(&self) -> (count: usize)
        ensures
            count == self@.len(),
        no_unwind
    {
        self.live
    }

    /// The entry at a position.
    pub fn get(&self, position: usize) -> (item: &T)
        requires
            self.is_well_formed(),
            position < self@.len(),
        ensures
            *item == self@[position as int],
    {
        proof {
            assert(self.places@[position as int] is Some);
        }
        self.places[position].as_ref().unwrap()
    }

    /// Counts the times an entry moved one place.
    pub fn moved(&self) -> u64 {
        self.moved
    }

    /// Counts the times the vector was made again, longer.
    pub fn made(&self) -> u64 {
        self.made
    }

    /// No places when one is free; else empty places, twice as many as there are now and at least four, for `take_places`.
    pub fn spare_places(&self) -> (spare: Vec<Option<T>>)
        requires
            self.is_well_formed(),
        ensures
            self.room() > 0 || spare@.len() > self@.len(),
            forall|place: int| 0 <= place < spare@.len() ==> #[trigger] spare@[place] is None,
    {
        let mut spare: Vec<Option<T>> = Vec::new();
        if self.live < self.places.len() {
            return spare;
        }
        let mut place: usize = 0;
        while place < self.places.len()
            invariant
                self.live == self.places@.len(),
                place <= self.places@.len(),
                spare@.len() == 2 * place,
                forall|at: int| 0 <= at < spare@.len() ==> #[trigger] spare@[at] is None,
            decreases self.places@.len() - place,
        {
            spare.push(None);
            spare.push(None);
            place += 1;
        }
        while spare.len() < 4
            invariant
                self.live == self.places@.len(),
                spare@.len() >= 2 * self.places@.len(),
                forall|at: int| 0 <= at < spare@.len() ==> #[trigger] spare@[at] is None,
            decreases 4 - spare@.len(),
        {
            spare.push(None);
        }
        spare
    }

    /// Moves the entries into the spare places when there is no free place, so that one is free after, without a step that can
    /// unwind.
    pub fn take_places(&mut self, spare: Vec<Option<T>>)
        requires
            old(self).is_well_formed(),
            old(self).room() > 0 || spare@.len() > old(self)@.len(),
            forall|place: int| 0 <= place < spare@.len() ==> #[trigger] spare@[place] is None,
        ensures
            final(self).is_well_formed(),
            final(self)@ == old(self)@,
            final(self).room() > 0,
        no_unwind
    {
        if self.live < self.places.len() {
            return;
        }
        let mut spare = spare;
        let live = self.live;
        let mut place: usize = 0;
        while place < live
            invariant
                place <= live,
                live == self.live,
                live == self.places@.len(),
                live < spare@.len(),
                self.moved == old(self).moved,
                self.places@.len() == old(self).places@.len(),
                old(self).is_well_formed(),
                old(self).live == live,
                forall|at: int| 0 <= at < place ==> #[trigger] spare@[at] == old(self).places@[at],
                forall|at: int|
                    place <= at < live ==> #[trigger] self.places@[at] == old(self).places@[at],
                forall|at: int| place <= at < spare@.len() ==> #[trigger] spare@[at] is None,
            decreases live - place,
        {
            let mut held: Option<T> = None;
            exchange(&mut self.places, place, &mut held);
            exchange(&mut spare, place, &mut held);
            place += 1;
        }
        self.places = spare;
        self.made = one_more(self.made);
        proof {
            assert forall|at: int| 0 <= at < self.places@.len() implies (
            #[trigger] self.places@[at] is Some <==> at < self.live) by {
                if at < live {
                    assert(old(self).places@[at] is Some);
                }
            }
            assert(self@ =~= old(self)@);
        }
    }

    /// Adds an entry at a position, moving each later one a place on, without a step that can unwind.
    pub fn insert(&mut self, position: usize, item: T)
        requires
            old(self).is_well_formed(),
            old(self).room() > 0,
            position <= old(self)@.len(),
        ensures
            final(self).is_well_formed(),
            final(self)@ == old(self)@.insert(position as int, item),
        no_unwind
    {
        let live = self.live;
        let length = self.places.len();
        let mut held = Some(item);
        exchange(&mut self.places, live, &mut held);
        let mut place = live;
        while place > position
            invariant
                position <= place <= live,
                live == self.live,
                live < self.places@.len(),
                length == self.places@.len(),
                self.places@.len() == old(self).places@.len(),
                old(self).is_well_formed(),
                old(self).live == live,
                forall|at: int|
                    0 <= at < place ==> #[trigger] self.places@[at] == old(self).places@[at],
                self.places@[place as int] == Some(item),
                forall|at: int|
                    place < at <= live ==> #[trigger] self.places@[at] == old(self).places@[at - 1],
                forall|at: int|
                    live < at < self.places@.len() ==> #[trigger] self.places@[at] == old(
                        self,
                    ).places@[at],
            decreases place,
        {
            swap_places(&mut self.places, place - 1, place);
            self.moved = one_more(self.moved);
            place -= 1;
        }
        self.live = live + 1;
        proof {
            assert forall|at: int| 0 <= at < self.places@.len() implies (
            #[trigger] self.places@[at] is Some <==> at < self.live) by {
                if at < position {
                    assert(old(self).places@[at] is Some);
                } else if at > position && at <= live {
                    assert(old(self).places@[at - 1] is Some);
                } else if at > live {
                    assert(old(self).places@[at] is None);
                }
            }
            assert(self@ =~= old(self)@.insert(position as int, item));
        }
    }

    /// Takes out the entry at a position, moving each later one a place back, without a step that can unwind.
    pub fn remove(&mut self, position: usize) -> (removed: Option<T>)
        requires
            old(self).is_well_formed(),
            position < old(self)@.len(),
        ensures
            final(self).is_well_formed(),
            final(self)@ == old(self)@.remove(position as int),
            removed == Some(old(self)@[position as int]),
            final(self).room() > 0,
        no_unwind
    {
        let live = self.live;
        let mut place = position;
        while place + 1 < live
            invariant
                position <= place < live,
                live == self.live,
                live <= self.places@.len(),
                self.places@.len() == old(self).places@.len(),
                old(self).is_well_formed(),
                old(self).live == live,
                forall|at: int|
                    0 <= at < position ==> #[trigger] self.places@[at] == old(self).places@[at],
                forall|at: int|
                    position <= at < place ==> #[trigger] self.places@[at] == old(self).places@[at
                        + 1],
                self.places@[place as int] == old(self).places@[position as int],
                forall|at: int|
                    place < at < self.places@.len() ==> #[trigger] self.places@[at] == old(
                        self,
                    ).places@[at],
            decreases live - place,
        {
            swap_places(&mut self.places, place, place + 1);
            self.moved = one_more(self.moved);
            place += 1;
        }
        proof {
            assert(old(self).places@[position as int] is Some);
        }
        let mut removed: Option<T> = None;
        exchange(&mut self.places, live - 1, &mut removed);
        self.live = live - 1;
        proof {
            assert forall|at: int| 0 <= at < self.places@.len() implies (
            #[trigger] self.places@[at] is Some <==> at < self.live) by {
                if at < position {
                    assert(old(self).places@[at] is Some);
                } else if at < live - 1 {
                    assert(old(self).places@[at + 1] is Some);
                } else if at >= live {
                    assert(old(self).places@[at] is None);
                }
            }
            assert(self@ =~= old(self)@.remove(position as int));
        }
        removed
    }
}

} // verus!
