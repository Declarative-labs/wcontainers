//! Entries kept in order in a vector whose free places are one run between them, the gap. An entry is added or taken out at the
//! gap, with no step that can unwind; reaching its place first moves each entry between the gap and that place across the gap, one
//! move each. Changes made in increasing order of place therefore move each entry at most once, however many there are. The vector
//! is made again, twice as long, only when every place is taken.
use alloc::vec::Vec;
use vstd::prelude::*;

verus! {

/// A sequence kept in a vector in order, with every free place in one run, the gap, after the first `front` entries.
#[verifier::reject_recursive_types(T)]
pub struct Slots<T> {
    places: Vec<Option<T>>,
    // How many entries come before the gap.
    front: usize,
    live: usize,
    // How many times an entry moved across the gap.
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
        Seq::new(self.live as nat, |position: int| self.places@[self.place_of(position)]->0)
    }
}

impl<T> Slots<T> {
    /// How many places the gap holds.
    closed spec fn gap(&self) -> int {
        self.places@.len() - self.live
    }

    /// The place of the entry at a position: before the gap for the first `front` entries, after it for the rest.
    closed spec fn place_of(&self, position: int) -> int {
        if position < self.front {
            position
        } else {
            position + self.gap()
        }
    }

    /// Whether the entries fill every place outside the gap, and only those.
    pub closed spec fn is_well_formed(&self) -> bool {
        &&& self.live <= self.places@.len()
        &&& self.front <= self.live
        &&& forall|place: int|
            0 <= place < self.places@.len() ==> (#[trigger] self.places@[place] is Some <==> (place
                < self.front || place >= self.front + self.gap()))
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
        let made = Slots { places: Vec::new(), front: 0, live: 0, moved: 0, made: 0 };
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
        let place = if position < self.front {
            position
        } else {
            position + (self.places.len() - self.live)
        };
        proof {
            assert(place == self.place_of(position as int));
            assert(self.places@[place as int] is Some);
        }
        self.places[place].as_ref().unwrap()
    }

    /// Counts the times an entry moved across the gap.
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
    /// unwind. With no free place, each entry is at the place of its position, and it keeps that place; the gap is then every
    /// place after the last entry.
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
                self.front == old(self).front,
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
        self.front = live;
        self.made = one_more(self.made);
        proof {
            assert forall|at: int| 0 <= at < self.places@.len() implies (
            #[trigger] self.places@[at] is Some <==> (at < self.front || at >= self.front
                + self.gap())) by {
                if at < live {
                    assert(old(self).places@[at] is Some);
                }
            }
            assert forall|position: int| 0 <= position < live implies self@[position] == old(
                self,
            )@[position] by {
                assert(old(self).place_of(position) == position);
                assert(self.place_of(position) == position);
            }
            assert(self@ =~= old(self)@);
        }
    }

    /// Moves the gap so that the first `target` entries come before it, moving each entry between the gap and the target across
    /// it, without a step that can unwind. With no free place there is nothing to move across.
    fn move_gap(&mut self, target: usize)
        requires
            old(self).is_well_formed(),
            target <= old(self)@.len(),
        ensures
            final(self).is_well_formed(),
            final(self)@ == old(self)@,
            final(self).front == target,
            final(self).live == old(self).live,
            final(self).places@.len() == old(self).places@.len(),
            final(self).made == old(self).made,
        no_unwind
    {
        // VERUS: the prover does not bound a vector's length by usize::MAX from its view, so the length is read, which bounds every
        // place below.
        let length = self.places.len();
        let gap = length - self.live;
        if gap == 0 {
            self.front = target;
            proof {
                assert forall|position: int| 0 <= position < self.live implies self@[position]
                    == old(self)@[position] by {
                    assert(old(self).place_of(position) == position);
                    assert(self.place_of(position) == position);
                }
                assert(self@ =~= old(self)@);
            }
            return;
        }
        while self.front > target
            invariant
                self.is_well_formed(),
                self@ == old(self)@,
                target <= self.live,
                length == self.places@.len(),
                gap > 0,
                gap == self.places@.len() - self.live,
                self.live == old(self).live,
                self.places@.len() == old(self).places@.len(),
                self.made == old(self).made,
            decreases self.front,
        {
            // The entry right before the gap goes to the gap's last place.
            let ghost before = *self;
            let front = self.front;
            swap_places(&mut self.places, front - 1, front - 1 + gap);
            self.front = front - 1;
            self.moved = one_more(self.moved);
            proof {
                assert forall|place: int| 0 <= place < self.places@.len() implies (
                #[trigger] self.places@[place] is Some <==> (place < self.front || place
                    >= self.front + self.gap())) by {
                    if place != front - 1 && place != front - 1 + gap {
                        assert(self.places@[place] == before.places@[place]);
                    }
                }
                assert forall|position: int| 0 <= position < self.live implies self@[position]
                    == before@[position] by {
                    if position < front - 1 {
                        assert(self.place_of(position) == position);
                        assert(before.place_of(position) == position);
                    } else if position == front - 1 {
                        assert(self.place_of(position) == front - 1 + gap);
                        assert(before.place_of(position) == front - 1);
                    } else {
                        assert(self.place_of(position) == position + gap);
                        assert(before.place_of(position) == position + gap);
                    }
                }
                assert(self@ =~= before@);
            }
        }
        while self.front < target
            invariant
                self.is_well_formed(),
                self@ == old(self)@,
                self.front <= target,
                target <= self.live,
                length == self.places@.len(),
                gap > 0,
                gap == self.places@.len() - self.live,
                self.live == old(self).live,
                self.places@.len() == old(self).places@.len(),
                self.made == old(self).made,
            decreases target - self.front,
        {
            // The entry right after the gap goes to the gap's first place.
            let ghost before = *self;
            let front = self.front;
            swap_places(&mut self.places, front, front + gap);
            self.front = front + 1;
            self.moved = one_more(self.moved);
            proof {
                assert forall|place: int| 0 <= place < self.places@.len() implies (
                #[trigger] self.places@[place] is Some <==> (place < self.front || place
                    >= self.front + self.gap())) by {
                    if place != front && place != front + gap {
                        assert(self.places@[place] == before.places@[place]);
                    }
                }
                assert forall|position: int| 0 <= position < self.live implies self@[position]
                    == before@[position] by {
                    if position < front {
                        assert(self.place_of(position) == position);
                        assert(before.place_of(position) == position);
                    } else if position == front {
                        assert(self.place_of(position) == front);
                        assert(before.place_of(position) == front + gap);
                    } else {
                        assert(self.place_of(position) == position + gap);
                        assert(before.place_of(position) == position + gap);
                    }
                }
                assert(self@ =~= before@);
            }
        }
    }

    /// Adds an entry at a position, at the gap moved there, without a step that can unwind.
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
        self.move_gap(position);
        let ghost before = *self;
        let front = self.front;
        // VERUS: as in `move_gap`, the length is read to bound the counts.
        let length = self.places.len();
        proof {
            assert(front <= self.live && self.live < length);
        }
        let mut held = Some(item);
        exchange(&mut self.places, front, &mut held);
        self.front = front + 1;
        self.live = self.live + 1;
        proof {
            assert(before.places@[front as int] is None);
            assert forall|place: int| 0 <= place < self.places@.len() implies (
            #[trigger] self.places@[place] is Some <==> (place < self.front || place >= self.front
                + self.gap())) by {
                if place != front {
                    assert(self.places@[place] == before.places@[place]);
                }
            }
            assert forall|at: int| 0 <= at < self.live implies self@[at] == old(self)@.insert(
                position as int,
                item,
            )[at] by {
                if at < position {
                    assert(self.place_of(at) == at);
                    assert(before.place_of(at) == at);
                } else if at == position {
                    assert(self.place_of(at) == front);
                } else {
                    assert(self.place_of(at) == before.place_of(at - 1));
                }
            }
            assert(self@ =~= old(self)@.insert(position as int, item));
        }
    }

    /// Takes out the entry at a position, at the gap moved there, without a step that can unwind.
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
        self.move_gap(position);
        let ghost before = *self;
        // The entry at the position is the first one after the gap.
        let at = self.front + (self.places.len() - self.live);
        proof {
            assert(at == before.place_of(position as int));
            assert(before.places@[at as int] is Some);
        }
        let mut removed: Option<T> = None;
        exchange(&mut self.places, at, &mut removed);
        self.live = self.live - 1;
        proof {
            assert(removed == Some(before@[position as int]));
            assert forall|place: int| 0 <= place < self.places@.len() implies (
            #[trigger] self.places@[place] is Some <==> (place < self.front || place >= self.front
                + self.gap())) by {
                if place != at {
                    assert(self.places@[place] == before.places@[place]);
                }
            }
            assert forall|index: int| 0 <= index < self.live implies self@[index] == old(
                self,
            )@.remove(position as int)[index] by {
                if index < position {
                    assert(self.place_of(index) == index);
                    assert(before.place_of(index) == index);
                } else {
                    assert(self.place_of(index) == before.place_of(index + 1));
                }
            }
            assert(self@ =~= old(self)@.remove(position as int));
        }
        removed
    }
}

} // verus!
