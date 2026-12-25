// The access turns that a scheduler made, each with its own index, which is what tells two of them apart at run time.
use alloc::vec::Vec;
use vstd::prelude::*;
use vstd::resource::Loc;
use vstd::resource::frac_opt::Frac;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo, GhostPersistentSubmap};
use wcontainers_memory_write_logs::memory_allocation::{AccessTurn, AccessTurnLoc};
use wcontainers_standard_library_assumptions::{
    insert_within_capacity_vector, new_vector, pop_vector, try_reserve_vector,
};
use wcontainers_task_scheduler::*;

use crate::AccessTurnIndex;
use crate::call_log::SchedulerIdentityToken;

verus! {

/// The index of one access turn, with the proof-only tokens that say which turn it is and which scheduler made it.
pub(crate) struct IndexedTurn {
    index: u64,
    entry: Tracked<&'static GhostPersistentPointsTo<nat, AccessTurnLoc>>,
    identity_token: Tracked<&'static SchedulerIdentityToken>,
}

impl Copy for IndexedTurn {

}

impl Clone for IndexedTurn {
    fn clone(&self) -> (copy: Self)
        ensures
            copy == *self,
    {
        *self
    }
}

impl IndexedTurn {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& self.entry@.key() == self.index
        &&& self.entry@.id() == self.identity_token@.value()@.made_turns
    }
}

impl AccessTurnIdentifier for AccessTurnIndex {
    closed spec fn scheduler(&self) -> SchedulerLoc {
        SchedulerLoc(self.turn.identity_token@.loc())
    }

    closed spec fn turn(&self) -> AccessTurnLoc {
        self.turn.entry@.value()
    }
}

/// Makes the identifier of the access turn with this index.
#[allow(
    reviewable::proof_only_argument,
    reason = "which access turn has the index is known only to proofs"
)]
pub(crate) fn make_turn_identifier(
    index: u64,
    Tracked(entry): Tracked<GhostPersistentPointsTo<nat, AccessTurnLoc>>,
    Tracked(identity_token): Tracked<SchedulerIdentityToken>,
) -> (made: AccessTurnIndex)
    requires
        entry.key() == index,
        entry.id() == identity_token.value()@.made_turns,
    ensures
        made.scheduler() == SchedulerLoc(identity_token.loc()),
        made.turn() == entry.value(),
    no_unwind
{
    AccessTurnIndex {
        turn: IndexedTurn {
            index,
            entry: Tracked(vstd::modes::tracked_static_ref(entry)),
            identity_token: Tracked(vstd::modes::tracked_static_ref(identity_token)),
        },
    }
}

/// Returns the index of the access turn, which is one that the scheduler made.
#[allow(reviewable::proof_only_argument, reason = "what a scheduler made is known only to proofs")]
pub(crate) fn index_of_turn(
    identifier: AccessTurnIndex,
    Tracked(identity_token): Tracked<&SchedulerIdentityToken>,
    Tracked(made_turns): Tracked<&GhostMapAuth<nat, AccessTurnLoc>>,
) -> (index: u64)
    requires
        identifier.scheduler() == SchedulerLoc(identity_token.loc()),
        made_turns.id() == identity_token.value()@.made_turns,
    ensures
        made_turns@.contains_key(index as nat),
        made_turns@.index(index as nat) == identifier.turn(),
    no_unwind
{
    let turn = identifier.turn;
    proof {
        use_type_invariant(turn);
        vstd::resource::agree::lemma_agree(*turn.identity_token.borrow(), identity_token);
        turn.entry.borrow().agree(made_turns);
    }
    turn.index
}

/// What the line knows of one access turn that the scheduler made.
#[derive(Clone, Copy)]
pub(crate) struct MadeTurn {
    /// Whether the access ordering of the turn is `Serial`.
    pub(crate) is_exclusive: bool,
    /// Whether a given task has all of the turn's ownership.
    pub(crate) is_given_whole: bool,
    /// Whether the turn is serial while given tasks still have parts of its ownership from before.
    pub(crate) awaits_parts: bool,
}

impl MadeTurn {
    /// Whether each given task that has the turn keeps each waiting task from running that needs it.
    pub(crate) open spec fn is_kept_away(self) -> bool {
        self.is_given_whole || self.awaits_parts
    }

    /// Checks whether each given task that has the turn keeps each waiting task from running that needs it.
    pub(crate) fn check_kept_away(self) -> (kept_away: bool)
        ensures
            kept_away == self.is_kept_away(),
        no_unwind
    {
        self.is_given_whole || self.awaits_parts
    }

    /// Whether this is what the line knows of the access turn, by which turns are serial and what the line keeps of each.
    pub(crate) open spec fn is_known_of(
        self,
        turn: AccessTurnLoc,
        serial_turns: Set<AccessTurnLoc>,
        kept_turns: Map<AccessTurnLoc, real>,
    ) -> bool {
        &&& self.is_exclusive == serial_turns.contains(turn)
        &&& self.is_given_whole == !kept_turns.contains_key(turn)
        &&& self.awaits_parts == (serial_turns.contains(turn) && kept_turns.contains_key(turn)
            && kept_turns.index(turn) < 1real)
    }
}

/// Says of each serial access turn with one of the indices that a given task has all of its ownership.
pub(crate) fn give_serial_turns(turns: &mut Vec<MadeTurn>, indices: &TurnIndices)
    requires
        old(turns)@.len() <= usize::MAX,
        indices.is_well_formed(),
        forall|at: int| 0 <= at < indices@.len() ==> #[trigger] indices@[at] < old(turns)@.len(),
    ensures
        final(turns)@.len() == old(turns)@.len(),
        forall|index: int|
            0 <= index < old(turns)@.len() ==> #[trigger] final(turns)@[index] == (MadeTurn {
                is_given_whole: old(turns)@[index].is_given_whole || (old(
                    turns,
                )@[index].is_exclusive && indices@.contains(index as u64)),
                ..old(turns)@[index]
            }),
    no_unwind
{
    let ghost before = turns@;
    let mut at: usize = usize::MIN;
    while at < indices.len()
        invariant
            indices.is_well_formed(),
            at <= indices@.len(),
            before == old(turns)@,
            turns@.len() == before.len() <= usize::MAX,
            forall|at: int| 0 <= at < indices@.len() ==> #[trigger] indices@[at] < before.len(),
            forall|index: int|
                0 <= index < before.len() ==> #[trigger] turns@[index] == (MadeTurn {
                    is_given_whole: before[index].is_given_whole || (before[index].is_exclusive
                        && indices@.take(at as int).contains(index as u64)),
                    ..before[index]
                }),
        decreases indices@.len() - at,
    {
        let index = indices.get(at) as usize;
        if turns[index].is_exclusive {
            turns[index].is_given_whole = true;
        }
        proof {
            lemma_take_one_more(indices@, at as int);
        }
        at += 1;
    }
    assert(indices@.take(at as int) =~= indices@);
}

/// Shows that the first indices of a list, with the next one, are those that one more take has.
pub(crate) proof fn lemma_take_one_more(indices: Seq<u64>, at: int)
    requires
        0 <= at < indices.len(),
    ensures
        forall|index: u64| #[trigger]
            indices.take(at + 1).contains(index) == (indices.take(at).contains(index) || index
                == indices[at]),
{
    let more = indices.take(at + 1);
    assert(more =~= indices.take(at).push(indices[at]));
    assert forall|index: u64| #[trigger]
        more.contains(index) == (indices.take(at).contains(index) || index == indices[at]) by {
        if indices.take(at).contains(index) {
            let there = choose|there: int| 0 <= there < at && indices.take(at)[there] == index;
            assert(more[there] == index);
        }
        if index == indices[at] {
            assert(more[at] == index);
        }
        if more.contains(index) {
            let there = choose|there: int| 0 <= there < more.len() && more[there] == index;
            if there < at {
                assert(indices.take(at)[there] == index);
            }
        }
    }
}

/// Whether the indices are those of exactly the needed access turns.
pub(crate) open spec fn are_indices_of(
    indices: Seq<u64>,
    made_turns: Map<nat, AccessTurnLoc>,
    relevant_turns: Set<AccessTurnLoc>,
) -> bool {
    &&& forall|at: int|
        0 <= at < indices.len() ==> made_turns.contains_key(#[trigger] indices[at] as nat)
            && relevant_turns.contains(made_turns.index(indices[at] as nat))
    &&& forall|turn: AccessTurnLoc| #[trigger]
        relevant_turns.contains(turn) ==> exists|at: int|
            0 <= at < indices.len() && made_turns.index(#[trigger] indices[at] as nat) == turn
}

/// Whether each access turn has one index, and every index is below the limit.
pub(crate) open spec fn are_indexed(made_turns: Map<nat, AccessTurnLoc>, limit: nat) -> bool {
    &&& forall|index: nat| #[trigger] made_turns.contains_key(index) ==> index < limit
    &&& forall|first: nat, second: nat|
        #![trigger made_turns.contains_key(first), made_turns.contains_key(second)]
        made_turns.contains_key(first) && made_turns.contains_key(second) && made_turns.index(first)
            == made_turns.index(second) ==> first == second
}

/// Shows that a list has the index of an access turn exactly when the turn is one of the needed ones, and has only indices below the limit.
pub(crate) proof fn lemma_listed_index(
    indices: Seq<u64>,
    made_turns: Map<nat, AccessTurnLoc>,
    relevant_turns: Set<AccessTurnLoc>,
    limit: nat,
)
    requires
        are_indices_of(indices, made_turns, relevant_turns),
        are_indexed(made_turns, limit),
        limit <= u64::MAX + 1,
    ensures
        forall|index: nat| #[trigger]
            made_turns.contains_key(index) ==> indices.contains(index as u64)
                == relevant_turns.contains(made_turns.index(index)),
        forall|at: int| 0 <= at < indices.len() ==> #[trigger] indices[at] < limit,
{
    assert forall|index: nat| #[trigger] made_turns.contains_key(index) implies indices.contains(
        index as u64,
    ) == relevant_turns.contains(made_turns.index(index)) by {
        if indices.contains(index as u64) {
            let at = choose|at: int| 0 <= at < indices.len() && indices[at] == index as u64;
            assert(relevant_turns.contains(made_turns.index(indices[at] as nat)));
        }
        if relevant_turns.contains(made_turns.index(index)) {
            let at = choose|at: int|
                0 <= at < indices.len() && made_turns.index(#[trigger] indices[at] as nat)
                    == made_turns.index(index);
            assert(made_turns.contains_key(indices[at] as nat));
            assert(indices[at] == index as u64);
        }
    }
    assert forall|at: int| 0 <= at < indices.len() implies #[trigger] indices[at] < limit by {
        assert(made_turns.contains_key(indices[at] as nat));
    }
}

/// Shows that indices of access turns stay those indices when one more access turn is made.
pub(crate) proof fn lemma_indices_stay(
    indices: Seq<u64>,
    made_turns: Map<nat, AccessTurnLoc>,
    relevant_turns: Set<AccessTurnLoc>,
    index: nat,
    turn: AccessTurnLoc,
)
    requires
        are_indices_of(indices, made_turns, relevant_turns),
        !made_turns.contains_key(index),
    ensures
        are_indices_of(indices, made_turns.insert(index, turn), relevant_turns),
{
    let after = made_turns.insert(index, turn);
    assert forall|needed: AccessTurnLoc| #[trigger] relevant_turns.contains(needed) implies exists|
        at: int,
    |
        0 <= at < indices.len() && after.index(#[trigger] indices[at] as nat) == needed by {
        let at = choose|at: int|
            0 <= at < indices.len() && made_turns.index(#[trigger] indices[at] as nat) == needed;
        assert(after.index(indices[at] as nat) == needed);
    }
}

/// Shows that there are indices of access turns exactly when there are access turns, and that the scheduler made each of those.
pub(crate) proof fn lemma_indices_have_turns(
    indices: Seq<u64>,
    made_turns: Map<nat, AccessTurnLoc>,
    relevant_turns: Set<AccessTurnLoc>,
)
    requires
        are_indices_of(indices, made_turns, relevant_turns),
    ensures
        (indices.len() == 0) == relevant_turns.is_empty(),
        relevant_turns.subset_of(made_turns.values()),
{
    if indices.len() > 0 {
        assert(relevant_turns.contains(made_turns.index(indices[0] as nat)));
    } else {
        assert(relevant_turns =~= Set::empty());
    }
    assert forall|turn: AccessTurnLoc|
        relevant_turns.contains(turn) implies made_turns.values().contains(turn) by {
        let at = choose|at: int|
            0 <= at < indices.len() && made_turns.index(#[trigger] indices[at] as nat) == turn;
        assert(made_turns.contains_key(indices[at] as nat));
    }
}

/// Shows that the access turns after one more was made are those before with that one.
pub(crate) proof fn lemma_values_with_made_turn(
    made_turns: Map<nat, AccessTurnLoc>,
    index: nat,
    turn: AccessTurnLoc,
)
    requires
        !made_turns.contains_key(index),
    ensures
        made_turns.insert(index, turn).values() == made_turns.values().insert(turn),
{
    broadcast use vstd::set::group_set_lemmas;

    let after = made_turns.insert(index, turn);
    assert forall|other: AccessTurnLoc|
        after.values().contains(other) == made_turns.values().insert(turn).contains(other) by {
        if made_turns.values().contains(other) {
            let at = choose|at: nat| #[trigger]
                made_turns.contains_key(at) && made_turns.index(at) == other;
            assert(after.contains_key(at) && after.index(at) == other);
        }
        if other == turn {
            assert(after.contains_key(index));
        }
        if after.values().contains(other) && other != turn {
            let at = choose|at: nat| #[trigger] after.contains_key(at) && after.index(at) == other;
            assert(made_turns.contains_key(at) && made_turns.index(at) == other);
        }
    }
    assert(after.values() =~= made_turns.values().insert(turn));
}

/// Makes all of a new access turn that is none of the others.
///
/// Each new turn that is one of the others is set aside whole, and no turn is whole twice, so at some point none of the others is left.
pub(crate) proof fn new_turn_that_is_none_of(others: Set<AccessTurnLoc>) -> (tracked made: Frac<
    AccessTurn,
>)
    ensures
        made.frac() == 1real,
        !others.contains(AccessTurnLoc(made.id())),
{
    let tracked mut set_aside = Map::tracked_empty();
    new_turn_that_is_not_set_aside(others, &mut set_aside)
}

/// Makes all of a new access turn that is none of the others, when each of those that is no more among them is set aside whole.
proof fn new_turn_that_is_not_set_aside(
    others: Set<AccessTurnLoc>,
    tracked set_aside: &mut Map<AccessTurnLoc, Frac<AccessTurn>>,
) -> (tracked made: Frac<AccessTurn>)
    requires
        forall|turn: AccessTurnLoc| #[trigger]
            old(set_aside).contains_key(turn) ==> AccessTurnLoc(old(set_aside).index(turn).id())
                == turn && old(set_aside).index(turn).frac() == 1real,
    ensures
        made.frac() == 1real,
        !others.contains(AccessTurnLoc(made.id())),
        !old(set_aside).contains_key(AccessTurnLoc(made.id())),
    decreases others.len(),
{
    broadcast use vstd::set::group_set_lemmas;

    let tracked mut token = Frac::new(AccessTurn {  });
    let turn = AccessTurnLoc(token.id());
    if set_aside.contains_key(turn) {
        token.bounded_with(set_aside.tracked_borrow(turn));
        assert(false);
    }
    if others.contains(turn) {
        set_aside.tracked_insert(turn, token);
        new_turn_that_is_not_set_aside(others.remove(turn), set_aside)
    } else {
        token
    }
}

/// Indices of access turns, in a list with memory for the most that it was made for.
pub(crate) struct TurnIndices {
    /// The indices, and after them what earlier ones left.
    list: Vec<u64>,
    count: usize,
    /// The first index, if there is one: most tasks need one access turn, and a walk that reads this follows no pointer.
    first: u64,
}

impl View for TurnIndices {
    type V = Seq<u64>;

    closed spec fn view(&self) -> Seq<u64> {
        self.list@.take(self.count as int)
    }
}

impl TurnIndices {
    /// How many indices fit.
    pub(crate) closed spec fn capacity(self) -> nat {
        self.list@.len()
    }

    pub(crate) closed spec fn is_well_formed(self) -> bool {
        &&& self.count <= self.list@.len()
        &&& self.count > 0 ==> self.first == self.list@[0]
    }

    /// Makes a list for no index, which allocates nothing.
    pub(crate) fn for_none() -> (made: Self)
        ensures
            made.is_well_formed(),
            made.capacity() == 0,
            made@ == Seq::<u64>::empty(),
        no_unwind
    {
        let made = TurnIndices { list: new_vector(), count: usize::MIN, first: u64::MIN };
        assert(made@ =~= Seq::<u64>::empty());
        made
    }

    /// Makes an empty list for so many indices, or nothing when no memory is left.
    fn new(most: usize) -> (made: Option<Self>)
        ensures
            made matches Some(indices) ==> {
                &&& indices.is_well_formed()
                &&& indices.capacity() == most
                &&& indices@ == Seq::<u64>::empty()
            },
        no_unwind
    {
        let mut list: Vec<u64> = new_vector();
        if try_reserve_vector(&mut list, most).is_err() {
            return None;
        }
        while list.len() < most
            invariant
                list@.len() <= most <= wcontainers_standard_library_assumptions::vector_capacity(
                    list,
                ),
            decreases most - list@.len(),
        {
            let length = list.len();
            insert_within_capacity_vector(&mut list, length, u64::MIN);
        }
        let made = TurnIndices { list, count: usize::MIN, first: u64::MIN };
        assert(made@ =~= Seq::<u64>::empty());
        Some(made)
    }

    pub(crate) fn len(&self) -> (length: usize)
        requires
            self.is_well_formed(),
        ensures
            length == self@.len(),
        no_unwind
    {
        self.count
    }

    pub(crate) fn get(&self, at: usize) -> (index: u64)
        requires
            self.is_well_formed(),
            at < self@.len(),
        ensures
            index == self@[at as int],
        no_unwind
    {
        if at == usize::MIN {
            self.first
        } else {
            self.list[at]
        }
    }

    /// Makes the list the same as another one that fits.
    fn copy_from(&mut self, other: &TurnIndices)
        requires
            other.is_well_formed(),
            other@.len() <= old(self).capacity(),
        ensures
            final(self).is_well_formed(),
            final(self).capacity() == old(self).capacity(),
            final(self)@ == other@,
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < other.count
            invariant
                at <= other.count <= other.list@.len(),
                other.count <= self.list@.len(),
                self.list@.len() == old(self).list@.len(),
                forall|earlier: int|
                    0 <= earlier < at ==> #[trigger] self.list@[earlier] == other.list@[earlier],
            decreases other.count - at,
        {
            self.list[at] = other.list[at];
            at += 1;
        }
        self.count = other.count;
        self.first = other.first;
        assert(self@ =~= other@);
    }
}

/// The access turns that a task needs, as its scheduling parameters list them.
pub(crate) struct RelevantTurns {
    /// Nothing for a task that needs no turn; else the indices, and after them an empty list for the line when its own is too short for them.
    lists: Vec<TurnIndices>,
    /// Whether the line has yet to be given the indices, which the next `enqueue` does.
    is_changed: bool,
    turns: Ghost<Set<AccessTurnLoc>>,
    /// What shows that the scheduler made the turns with these indices.
    known: Tracked<GhostPersistentSubmap<nat, AccessTurnLoc>>,
    /// Whether the scheduling parameters were of no scheduler when the turns were replaced.
    is_unbound: Ghost<bool>,
}

/// The index in `lists` of the list that the scheduling parameters keep.
const OWN: usize = usize::MIN;

/// The index in `lists` of the list that the next `enqueue` gives to the line.
const FOR_LINE: usize = OWN + 1;

impl RelevantTurns {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& self.lists@.len() <= 2
        &&& self.lists@.len() == 0 ==> !self.is_changed && self.turns@.is_empty()
        &&& self.lists@.len() > 0 ==> {
            &&& self.lists@[OWN as int].is_well_formed()
            &&& self.turns@.len() <= self.lists@[OWN as int].capacity()
        }
        &&& self.lists@.len() == 2 ==> {
            &&& self.lists@[FOR_LINE as int].is_well_formed()
            &&& self.lists@[FOR_LINE as int].capacity() == self.lists@[OWN as int].capacity()
        }
    }

    pub(crate) closed spec fn turns(self) -> Set<AccessTurnLoc> {
        self.turns@
    }

    /// Whether these are of a cell whose line knows its task to need the turns, unless they were changed since, and has a list for so many indices.
    pub(crate) closed spec fn is_of_cell(
        self,
        made_turns: Loc,
        relevant_in_line: Set<AccessTurnLoc>,
        capacity_in_line: nat,
    ) -> bool {
        &&& !self.is_unbound@
        &&& self.known@.id() == made_turns
        &&& self.lists@.len() == 0 ==> relevant_in_line.is_empty()
        &&& self.lists@.len() == 1 ==> capacity_in_line == self.lists@[OWN as int].capacity()
        &&& if self.is_changed {
            forall|made_turns: Map<nat, AccessTurnLoc>|
                self.known@@ <= made_turns ==> #[trigger] are_indices_of(
                    self.lists@[OWN as int]@,
                    made_turns,
                    self.turns@,
                )
        } else {
            self.turns@ == relevant_in_line
        }
    }

    /// Makes the needed turns of a new task, which are none.
    #[allow(reviewable::proof_only_argument, reason = "what a scheduler made is known only to proofs")]
    pub(crate) fn new(no_turn: Tracked<GhostPersistentSubmap<nat, AccessTurnLoc>>) -> (made: Self)
        ensures
            made.turns() == Set::<AccessTurnLoc>::empty(),
            forall|capacity: nat|
                made.is_of_cell(no_turn@.id(), Set::<AccessTurnLoc>::empty(), capacity),
        no_unwind
    {
        RelevantTurns {
            lists: new_vector(),
            is_changed: false,
            turns: Ghost(Set::empty()),
            known: no_turn,
            is_unbound: Ghost(false),
        }
    }

    /// Checks whether there is a list of indices, and without one the task needs no access turn and the line knows so.
    pub(crate) fn has_list(&self) -> (found: bool)
        ensures
            !found ==> self.turns().is_empty(),
            forall|made_turns: Loc, relevant_in_line: Set<AccessTurnLoc>, capacity_in_line: nat|
                !found && #[trigger] self.is_of_cell(made_turns, relevant_in_line, capacity_in_line)
                    ==> relevant_in_line.is_empty(),
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        self.lists.len() > OWN
    }

    /// Whether the line has yet to be given the indices.
    pub(crate) closed spec fn is_to_be_given(self) -> bool {
        self.is_changed
    }

    /// Checks whether the line has yet to be given the indices, and else the line knows which access turns the task needs.
    pub(crate) fn check_to_be_given(&self) -> (to_be_given: bool)
        ensures
            to_be_given == self.is_to_be_given(),
            forall|made_turns: Loc, relevant_in_line: Set<AccessTurnLoc>, capacity_in_line: nat|
                !to_be_given && #[trigger] self.is_of_cell(
                    made_turns,
                    relevant_in_line,
                    capacity_in_line,
                ) ==> self.turns() == relevant_in_line,
        no_unwind
    {
        self.is_changed
    }

    /// Makes both lists long enough for so many indices, or changes nothing when no memory is left.
    fn ensure_capacity(&mut self, count: usize) -> (made: Result<(), SetRelevantTurnsError>)
        ensures
            made is Err ==> *final(self) == *old(self) && count > old(self).turns@.len(),
            made is Ok ==> {
                &&& *final(self) == (RelevantTurns { lists: final(self).lists, ..*old(self) })
                &&& count > 0 ==> final(self).lists@.len() > 0
                &&& final(self).lists@.len() > 0 ==> count
                    <= final(self).lists@[OWN as int].capacity()
                &&& final(self).lists == old(self).lists || final(self).lists@.len() == 2
            },
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
        }
        if self.lists.len() > OWN {
            if count <= self.lists[OWN].list.len() {
                return Ok(());
            }
        } else if count == usize::MIN {
            return Ok(());
        }
        let mut lists: Vec<TurnIndices> = new_vector();
        if try_reserve_vector(&mut lists, FOR_LINE + 1).is_err() {
            return Err(SetRelevantTurnsError::OutOfMemory);
        }
        let (own, for_line) = match (TurnIndices::new(count), TurnIndices::new(count)) {
            (Some(own), Some(for_line)) => (own, for_line),
            _ => return Err(SetRelevantTurnsError::OutOfMemory),
        };
        insert_within_capacity_vector(&mut lists, OWN, own);
        insert_within_capacity_vector(&mut lists, FOR_LINE, for_line);
        self.exchange_lists(lists);
        Ok(())
    }

    /// Replaces the lists by longer ones.
    fn exchange_lists(&mut self, lists: Vec<TurnIndices>)
        requires
            lists@.len() == 2,
            lists@[OWN as int].is_well_formed(),
            lists@[FOR_LINE as int].is_well_formed(),
            lists@[FOR_LINE as int].capacity() == lists@[OWN as int].capacity(),
            old(self).turns@.len() <= lists@[OWN as int].capacity(),
        ensures
            *final(self) == (RelevantTurns { lists, ..*old(self) }),
        no_unwind
    {
        self.lists = lists;
    }

    /// Replaces the turns by those of the identifiers, or changes nothing when no memory is left.
    #[allow(
        reviewable::proof_only_argument,
        reason = "which scheduler made the access turns is known only to proofs"
    )]
    pub(crate) fn replace(
        &mut self,
        identifiers: &[AccessTurnIndex],
        Tracked(identity_token): Tracked<&SchedulerIdentityToken>,
        is_bound: Ghost<bool>,
    ) -> (replaced: Result<(), SetRelevantTurnsError>)
        requires
            forall|at: int|
                0 <= at < identifiers@.len() ==> (#[trigger] identifiers@[at]).scheduler()
                    == SchedulerLoc(identity_token.loc()),
            is_bound@ ==> exists|needed: Set<AccessTurnLoc>, capacity: nat|
                old(self).is_of_cell(identity_token.value()@.made_turns, needed, capacity),
        ensures
            match replaced {
                Ok(()) => {
                    &&& final(self).turns() == identified_turns(identifiers@)
                    &&& is_bound@ ==> forall|needed: Set<AccessTurnLoc>, capacity: nat|
                        old(self).is_of_cell(identity_token.value()@.made_turns, needed, capacity)
                            ==> #[trigger] final(self).is_of_cell(
                            identity_token.value()@.made_turns,
                            needed,
                            capacity,
                        )
                    &&& !is_bound@ ==> forall|
                        made_turns: Loc,
                        needed: Set<AccessTurnLoc>,
                        capacity: nat,
                    |
                        !#[trigger] final(self).is_of_cell(made_turns, needed, capacity)
                },
                Err(_) => *final(self) == *old(self) && identifiers@.len() > old(
                    self,
                ).turns().len(),
            },
        no_unwind
    {
        let count = identifiers.len();
        // VERUS: `?` converts the error by a call that may unwind, so the error is returned by hand.
        if let Err(error) = self.ensure_capacity(count) {
            return Err(error);
        }
        let ghost location = identity_token.value()@.made_turns;
        let ghost turns = identified_turns(identifiers@);
        proof {
            use_type_invariant(&*self);
            let of_identifiers = identifiers@.map_values(
                |identifier: AccessTurnIndex| identifier.turn(),
            );
            of_identifiers.lemma_cardinality_of_set();
            assert(turns == of_identifiers.to_set());
        }
        self.is_unbound = Ghost(!is_bound@);
        if self.lists.len() == OWN {
            proof {
                assert(identifiers@.len() == 0);
                assert(turns =~= Set::empty());
                self.turns = Ghost(turns);
            }
            return Ok(());
        }
        let ghost grown = *self;
        self.is_changed = false;
        self.turns = Ghost(Set::empty());
        let mut lists: Vec<TurnIndices> = new_vector();
        core::mem::swap(&mut self.lists, &mut lists);
        let mut own = TurnIndices::for_none();
        core::mem::swap(&mut lists[OWN], &mut own);
        let ghost capacity = own.capacity();
        proof {
            self.known = Tracked(self.known.borrow().empty());
        }
        let mut at: usize = usize::MIN;
        while at < count
            invariant
                at <= count == identifiers@.len() <= capacity,
                own.list@.len() == capacity,
                location == identity_token.value()@.made_turns,
                forall|earlier: int|
                    0 <= earlier < identifiers@.len() ==> (
                    #[trigger] identifiers@[earlier]).scheduler() == SchedulerLoc(
                        identity_token.loc(),
                    ),
                self.lists@.len() == 0,
                !self.is_changed,
                self.turns@.is_empty(),
                self.is_unbound@ == !is_bound@,
                is_bound@ ==> self.known@.id() == location,
                is_bound@ ==> forall|earlier: int|
                    0 <= earlier < at ==> self.known@@.contains_pair(
                        #[trigger] own.list@[earlier] as nat,
                        identifiers@[earlier].turn(),
                    ),
            decreases count - at,
        {
            let identifier = identifiers[at].turn;
            own.list[at] = identifier.index;
            proof {
                assert(identifiers@[at as int].scheduler() == SchedulerLoc(identity_token.loc()));
                use_type_invariant(identifier);
                vstd::resource::agree::lemma_agree(
                    *identifier.identity_token.borrow(),
                    identity_token,
                );
                if is_bound@ {
                    self.known.borrow_mut().combine_points_to(
                        identifier.entry.borrow().duplicate(),
                    );
                }
            }
            at += 1;
        }
        own.count = count;
        if count > usize::MIN {
            own.first = own.list[usize::MIN];
        }
        proof {
            if is_bound@ {
                lemma_indices_are_known(identifiers@, own.list@, self.known@@);
                assert(own@ =~= own.list@.take(identifiers@.len() as int));
            }
        }
        core::mem::swap(&mut lists[OWN], &mut own);
        core::mem::swap(&mut self.lists, &mut lists);
        self.turns = Ghost(turns);
        self.is_changed = true;
        Ok(())
    }

    /// Gives the line's list of the task's cell the indices, which were changed since the line had them.
    #[allow(reviewable::proof_only_argument, reason = "what a scheduler made is known only to proofs")]
    pub(crate) fn give_to_line(
        &mut self,
        list: &mut TurnIndices,
        Tracked(made_turns): Tracked<&GhostMapAuth<nat, AccessTurnLoc>>,
        relevant_in_line: Ghost<Set<AccessTurnLoc>>,
    )
        requires
            old(self).is_to_be_given(),
            old(list).is_well_formed(),
            old(self).is_of_cell(made_turns.id(), relevant_in_line@, old(list).capacity()),
        ensures
            final(list).is_well_formed(),
            final(self).turns() == old(self).turns(),
            final(self).is_of_cell(made_turns.id(), old(self).turns(), final(list).capacity()),
            are_indices_of(final(list)@, made_turns@, old(self).turns()),
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
            self.known.borrow().agree(made_turns);
        }
        if self.lists.len() > FOR_LINE {
            if let Some(longer) = pop_vector(&mut self.lists) {
                *list = longer;
            }
        }
        list.copy_from(&self.lists[OWN]);
        self.is_changed = false;
    }
}

/// The access turns that the identifiers identify.
pub(crate) open spec fn identified_turns(identifiers: Seq<AccessTurnIndex>) -> Set<AccessTurnLoc> {
    identifiers.map_values(|identifier: AccessTurnIndex| identifier.turn()).to_set()
}

/// Shows that the listed indices of identifiers are those of the turns that they identify, wherever those are known.
proof fn lemma_indices_are_known(
    identifiers: Seq<AccessTurnIndex>,
    list: Seq<u64>,
    known: Map<nat, AccessTurnLoc>,
)
    requires
        identifiers.len() <= list.len(),
        forall|at: int|
            0 <= at < identifiers.len() ==> known.contains_pair(
                #[trigger] list[at] as nat,
                identifiers[at].turn(),
            ),
    ensures
        forall|made_turns: Map<nat, AccessTurnLoc>|
            known <= made_turns ==> #[trigger] are_indices_of(
                list.take(identifiers.len() as int),
                made_turns,
                identified_turns(identifiers),
            ),
{
    let indices = list.take(identifiers.len() as int);
    let needed = identified_turns(identifiers);
    let turns = identifiers.map_values(|identifier: AccessTurnIndex| identifier.turn());
    assert forall|made_turns: Map<nat, AccessTurnLoc>|
        known <= made_turns implies #[trigger] are_indices_of(indices, made_turns, needed) by {
        assert forall|at: int| 0 <= at < indices.len() implies made_turns.contains_key(
            #[trigger] indices[at] as nat,
        ) && needed.contains(made_turns.index(indices[at] as nat)) by {
            assert(indices[at] == list[at]);
            assert(known.contains_pair(indices[at] as nat, identifiers[at].turn()));
            assert(known.dom().contains(indices[at] as nat));
            assert(made_turns.contains_pair(indices[at] as nat, identifiers[at].turn()));
            assert(turns[at] == identifiers[at].turn());
            assert(turns.contains(turns[at]));
            assert(turns.to_set().contains(turns[at]));
        }
        assert forall|turn: AccessTurnLoc| #[trigger] needed.contains(turn) implies exists|at: int|
            0 <= at < indices.len() && made_turns.index(#[trigger] indices[at] as nat) == turn by {
            assert(turns.contains(turn));
            let at = choose|at: int| 0 <= at < turns.len() && turns[at] == turn;
            assert(indices[at] == list[at]);
            assert(known.contains_pair(indices[at] as nat, identifiers[at].turn()));
        }
    }
}

} // verus!
