//! A machine's registry, which numbers each of its cores once and ties the numbers of its address spaces to the machine.
use vstd::prelude::*;
use vstd::resource::algebra::ResourceAlgebra;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo};
use vstd::resource::pcm::{Resource, PCM};
use vstd::resource::Loc;
use vstd::tokens::InstanceId;

use crate::shared::BoardPredicate;

verus! {

broadcast use {vstd::set::group_set_lemmas, vstd::set_lib::range_set_properties};

/// The places a machine's registry names: of its address-space numbers, and of each core number's record of the address spaces
/// it has joined; and how many cores the machine has.
pub type Places = (Loc, Map<nat, Loc>, nat);

/// Core numbers owned together, with the places of the machine and its core count.
///
/// Two parts combine only when they own no number in common and agree on those places; every number owned lies below the
/// core count.
#[verifier::ext_equal]
pub enum CoreNumbers {
    Owned(Set<nat>, Option<Places>),
    Invalid,
}

/// Whether two parts agree on the places.
pub open spec fn places_agree(first: Option<Places>, second: Option<Places>) -> bool {
    first is None || second is None || first == second
}

/// Whether every number lies below the core count the places name, when they name one.
pub open spec fn numbers_lie_below(numbers: Set<nat>, place: Option<Places>) -> bool {
    place matches Some((_, _, count)) ==> forall|number: nat| #[trigger]
        numbers.contains(number) ==> number < count
}

/// The places two agreeing parts name together.
pub open spec fn place_of(first: Option<Places>, second: Option<Places>) -> Option<Places> {
    if first is Some {
        first
    } else {
        second
    }
}

impl ResourceAlgebra for CoreNumbers {
    open spec fn valid(self) -> bool {
        self matches CoreNumbers::Owned(numbers, place) && numbers_lie_below(numbers, place)
    }

    open spec fn op(a: Self, b: Self) -> Self {
        match (a, b) {
            (
                CoreNumbers::Owned(first, here),
                CoreNumbers::Owned(second, there),
            ) => if first.disjoint(second) && places_agree(here, there) {
                CoreNumbers::Owned(first.union(second), place_of(here, there))
            } else {
                CoreNumbers::Invalid
            },
            _ => CoreNumbers::Invalid,
        }
    }

    proof fn associative(a: Self, b: Self, c: Self) {
        if let (CoreNumbers::Owned(x, p), CoreNumbers::Owned(y, q), CoreNumbers::Owned(z, r)) = (
            a,
            b,
            c,
        ) {
            assert(x.union(y).union(z) =~= x.union(y.union(z)));
            if x.disjoint(y) && x.union(y).disjoint(z) {
                assert(y.disjoint(z));
                assert(x.disjoint(y.union(z)));
            }
            if y.disjoint(z) && x.disjoint(y.union(z)) {
                assert(x.disjoint(y));
                assert(x.union(y).disjoint(z));
            }
        }
    }

    proof fn commutative(a: Self, b: Self) {
        if let (CoreNumbers::Owned(x, p), CoreNumbers::Owned(y, q)) = (a, b) {
            assert(x.union(y) =~= y.union(x));
        }
    }

    proof fn valid_op(a: Self, b: Self) {
        if let (CoreNumbers::Owned(x, p), CoreNumbers::Owned(y, q)) = (a, b) {
            if x.disjoint(y) && places_agree(p, q) && numbers_lie_below(
                x.union(y),
                place_of(p, q),
            ) {
                if p is Some {
                    assert forall|number: nat| #[trigger] x.contains(number) implies number
                        < p->Some_0.2 by {
                        assert(x.union(y).contains(number));
                    }
                }
            }
        }
    }
}

impl PCM for CoreNumbers {
    open spec fn unit() -> Self {
        CoreNumbers::Owned(Set::empty(), None)
    }

    proof fn op_unit(self) {
        if let CoreNumbers::Owned(x, p) = self {
            assert(x.union(Set::empty()) =~= x);
        }
    }

    proof fn unit_valid() {
    }
}

/// The numbers below `count`.
pub open spec fn numbers_below(count: nat) -> Set<nat> {
    Set::<nat>::range(0, count)
}

/// A core value's one number, of a registry that names the place of its address-space numbers.
pub open spec fn holds_number(token: Resource<CoreNumbers>, number: nat) -> bool {
    &&& token.value() is Owned
    &&& token.value()->Owned_0 == Set::empty().insert(number)
    &&& token.value()->Owned_1 is Some
}

/// The place of the address-space numbers that a part of a registry names.
pub open spec fn spaces_of(token: Resource<CoreNumbers>) -> Loc {
    token.value()->Owned_1->Some_0.0
}

/// The place of each core number's record of the address spaces it has joined, that a part of a registry names.
pub open spec fn memberships_of(token: Resource<CoreNumbers>) -> Map<nat, Loc> {
    token.value()->Owned_1->Some_0.1
}

/// How many cores the machine has whose registry a part belongs to.
pub open spec fn cores_of(token: Resource<CoreNumbers>) -> nat {
    token.value()->Owned_1->Some_0.2
}

/// A machine's core numbers not yet given out, each with its empty record of the address spaces it has joined.
pub tracked struct Registry {
    pub tracked numbers: Resource<CoreNumbers>,
    pub tracked memberships: Map<nat, GhostMapAuth<u64, u64>>,
}

/// One core value's number, with its record of the address spaces it has joined: each one's number and the length it covers.
pub tracked struct CoreNumber {
    pub tracked token: Resource<CoreNumbers>,
    pub tracked memberships: GhostMapAuth<u64, u64>,
}

/// Whether a registry holds the numbers and each one's empty record, at the place its token names.
pub open spec fn registry_is_well_formed(registry: Registry) -> bool {
    &&& registry.numbers.value() is Owned
    &&& registry.numbers.value()->Owned_1 is Some
    &&& forall|number: nat| #[trigger]
        registry.numbers.value()->Owned_0.contains(number) ==> {
            &&& registry.memberships.contains_key(number)
            &&& memberships_of(registry.numbers).contains_key(number)
            &&& registry.memberships[number].id() == memberships_of(registry.numbers)[number]
            &&& registry.memberships[number]@ == Map::<u64, u64>::empty()
        }
}

/// Whether a core number holds one number, of a registry that names its places, with that number's record.
pub open spec fn holds_core_number(core_number: CoreNumber, number: nat) -> bool {
    &&& holds_number(core_number.token, number)
    &&& memberships_of(core_number.token).contains_key(number)
    &&& core_number.memberships.id() == memberships_of(core_number.token)[number]
}

/// Makes `count` empty records of joined address spaces, under the numbers below `count`.
proof fn make_memberships(count: nat) -> (tracked made: Map<nat, GhostMapAuth<u64, u64>>)
    ensures
        made.dom() == numbers_below(count),
        forall|number: nat| #[trigger]
            made.contains_key(number) ==> made[number]@ == Map::<u64, u64>::empty(),
    decreases count,
{
    if count == 0 {
        let tracked made = Map::tracked_empty();
        assert(made.dom() =~= numbers_below(0));
        made
    } else {
        let tracked mut made = make_memberships((count - 1) as nat);
        let tracked (record, _all) = GhostMapAuth::<u64, u64>::new(Map::empty());
        made.tracked_insert((count - 1) as nat, record);
        assert(made.dom() =~= numbers_below(count));
        made
    }
}

/// Makes the resource and records of a registry of `count` numbers that names `names` as the place of its address-space numbers.
proof fn make_registry(count: nat, names: Loc) -> (tracked registry: Registry)
    ensures
        registry_is_well_formed(registry),
        registry.numbers.value()->Owned_0 == numbers_below(count),
        spaces_of(registry.numbers) == names,
        memberships_of(registry.numbers).dom() == numbers_below(count),
        cores_of(registry.numbers) == count,
{
    let tracked memberships = make_memberships(count);
    let ghost ids = Map::new(memberships.dom(), |number: nat| memberships[number].id());
    let tracked numbers = Resource::alloc(
        CoreNumbers::Owned(numbers_below(count), Some((names, ids, count))),
    );
    Registry { numbers, memberships }
}

/// Makes a registry that holds every core number below `count` and names a place for address-space numbers.
pub proof fn new_registry(count: nat) -> (tracked registry: Registry)
    ensures
        registry_is_well_formed(registry),
        registry.numbers.value()->Owned_0 == numbers_below(count),
        cores_of(registry.numbers) == count,
{
    let tracked (names, _all) = GhostMapAuth::<u64, BoardPredicate>::new(Map::empty());
    make_registry(count, names.id())
}

/// A number a part holds lies below the machine's core count.
pub proof fn lemma_number_lies_below_cores(tracked token: &Resource<CoreNumbers>, number: nat)
    requires
        holds_number(*token, number),
    ensures
        number < cores_of(*token),
{
    token.validate();
    assert(token.value()->Owned_0.contains(number));
}

/// Takes one number out of a registry, with its record, for one core value.
pub proof fn take_number(tracked registry: &mut Registry, number: nat) -> (tracked core_number:
    CoreNumber)
    requires
        registry_is_well_formed(*old(registry)),
        old(registry).numbers.value()->Owned_0.contains(number),
    ensures
        registry_is_well_formed(*final(registry)),
        final(registry).numbers.loc() == old(registry).numbers.loc(),
        final(registry).numbers.value() == CoreNumbers::Owned(
            old(registry).numbers.value()->Owned_0.remove(number),
            old(registry).numbers.value()->Owned_1,
        ),
        core_number.token.loc() == old(registry).numbers.loc(),
        holds_core_number(core_number, number),
        core_number.memberships@ == Map::<u64, u64>::empty(),
        core_number.token.value()->Owned_1 == old(registry).numbers.value()->Owned_1,
{
    let ghost rest = old(registry).numbers.value()->Owned_0.remove(number);
    let ghost one = Set::empty().insert(number);
    let ghost place = old(registry).numbers.value()->Owned_1;
    assert(rest.disjoint(one));
    assert(rest.union(one) =~= old(registry).numbers.value()->Owned_0);
    let tracked whole = registry.numbers.extract();
    let tracked (left, right) = whole.split(
        CoreNumbers::Owned(rest, place),
        CoreNumbers::Owned(one, place),
    );
    registry.numbers = left;
    let tracked memberships = registry.memberships.tracked_remove(number);
    assert forall|other: nat| #[trigger] registry.numbers.value()->Owned_0.contains(other) implies {
        &&& registry.memberships.contains_key(other)
        &&& memberships_of(registry.numbers).contains_key(other)
        &&& registry.memberships[other].id() == memberships_of(registry.numbers)[other]
        &&& registry.memberships[other]@ == Map::<u64, u64>::empty()
    } by {
        assert(old(registry).numbers.value()->Owned_0.contains(other));
    }
    CoreNumber { token: right, memberships }
}

/// Two numbers of one listing held at once are different.
pub proof fn lemma_numbers_differ(
    tracked first: &mut Resource<CoreNumbers>,
    tracked second: &Resource<CoreNumbers>,
    first_number: nat,
    second_number: nat,
)
    requires
        old(first).loc() == second.loc(),
        holds_number(*old(first), first_number),
        holds_number(*second, second_number),
    ensures
        *final(first) == *old(first),
        first_number != second_number,
{
    first.validate_2(second);
    if first_number == second_number {
        assert(Set::empty().insert(first_number).contains(first_number));
        assert(!Set::empty().insert(first_number).disjoint(Set::empty().insert(second_number)));
    }
}

/// Two parts of one registry name the same places and the same core count.
pub proof fn lemma_places_agree(
    tracked first: &Resource<CoreNumbers>,
    tracked second: &Resource<CoreNumbers>,
)
    requires
        first.loc() == second.loc(),
        first.value() is Owned,
        first.value()->Owned_1 is Some,
        second.value() is Owned,
        second.value()->Owned_1 is Some,
    ensures
        first.value()->Owned_1 == second.value()->Owned_1,
        spaces_of(*first) == spaces_of(*second),
        memberships_of(*first) == memberships_of(*second),
        cores_of(*first) == cores_of(*second),
{
    let tracked both = first.join_shared(second);
    both.validate();
    let with_first = choose|other: CoreNumbers|
        CoreNumbers::op(first.value(), other) == both.value();
    let with_second = choose|other: CoreNumbers|
        CoreNumbers::op(second.value(), other) == both.value();
    assert(CoreNumbers::op(first.value(), with_first) == both.value());
    assert(CoreNumbers::op(second.value(), with_second) == both.value());
}

/// The numbers a machine gives its address spaces, with the board each one names and the registry part that ties them to it.
pub struct SpaceNumbers {
    next: u64,
    cores: u64,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    names: Tracked<GhostMapAuth<u64, BoardPredicate>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    tie: Tracked<Resource<CoreNumbers>>,
}

/// Whether an address space's number names its board in the numbers of the machine whose registry part `tie` is.
pub open spec fn names_board(
    number: u64,
    name: GhostPersistentPointsTo<u64, BoardPredicate>,
    tie: Resource<CoreNumbers>,
    board: BoardPredicate,
) -> bool {
    &&& name.key() == number
    &&& name.value() == board
    &&& tie.value() is Owned
    &&& tie.value()->Owned_0 == Set::<nat>::empty()
    &&& tie.value()->Owned_1 is Some
    &&& spaces_of(tie) == name.id()
    &&& cores_of(tie) == board.cores
}

impl SpaceNumbers {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& self.tie@.value() is Owned
        &&& self.tie@.value()->Owned_0 == Set::<nat>::empty()
        &&& self.tie@.value()->Owned_1 is Some
        &&& spaces_of(self.tie@) == self.names@.id()
        &&& cores_of(self.tie@) == self.cores as nat
        &&& forall|number: u64| #[trigger] self.names@@.contains_key(number) ==> number < self.next
    }

    /// The machine whose address spaces these numbers name.
    pub closed spec fn machine(self) -> InstanceId {
        self.tie@.loc()
    }

    /// Where each core number's record of the address spaces it joined lies.
    pub closed spec fn records(self) -> Map<nat, Loc> {
        memberships_of(self.tie@)
    }

    /// The next number free.
    pub closed spec fn next(self) -> u64 {
        self.next
    }

    /// How many cores the machine has.
    pub closed spec fn core_count(self) -> nat {
        self.cores as nat
    }

    /// Reads how many cores the machine has.
    pub fn cores(&self) -> (cores: u64)
        ensures
            cores as nat == self.core_count(),
    {
        self.cores
    }

    /// Makes the registry of a machine with `count` cores: its core numbers, and the numbers of its address spaces.
    pub fn new_machine(count: u64) -> (made: (Tracked<Registry>, SpaceNumbers))
        ensures
            registry_is_well_formed(made.0@),
            made.0@.numbers.value()->Owned_0 == numbers_below(count as nat),
            made.0@.numbers.loc() == made.1.machine(),
            cores_of(made.0@.numbers) == count,
            made.1.core_count() == count,
            made.1.next() == 0,
            made.1.records().dom() == numbers_below(count as nat),
    {
        let tracked (names, _all) = GhostMapAuth::<u64, BoardPredicate>::new(Map::empty());
        let ghost count_nat = count as nat;
        let tracked mut registry = make_registry(count_nat, names.id());
        let ghost place = registry.numbers.value()->Owned_1;
        proof {
            assert(numbers_below(count_nat).union(Set::empty()) =~= numbers_below(count_nat));
        }
        let tracked whole = registry.numbers.extract();
        let tracked (cores, tie) = whole.split(
            CoreNumbers::Owned(numbers_below(count_nat), place),
            CoreNumbers::Owned(Set::empty(), place),
        );
        proof {
            registry.numbers = cores;
        }
        (
            Tracked(registry),
            SpaceNumbers { next: 0, cores: count, names: Tracked(names), tie: Tracked(tie) },
        )
    }

    /// Says whether a number is left to give.
    pub fn has_room(&self) -> (room: bool)
        ensures
            room == (self.next() < u64::MAX),
    {
        self.next < u64::MAX
    }

    /// Gives the next number to the address space whose board is `board`.
    pub fn number(&mut self, Ghost(board): Ghost<BoardPredicate>) -> (named: (
        u64,
        Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
        Tracked<Resource<CoreNumbers>>,
    ))
        requires
            old(self).next() < u64::MAX,
            board.cores == old(self).core_count(),
        ensures
            final(self).machine() == old(self).machine(),
            final(self).core_count() == old(self).core_count(),
            named.2@.loc() == old(self).machine(),
            names_board(named.0, named.1@, named.2@, board),
            memberships_of(named.2@) == old(self).records(),
            final(self).records() == old(self).records(),
    {
        proof {
            use_type_invariant(&*self);
        }
        let number = self.next;
        let tracked name;
        let tracked tie;
        proof {
            assert(!self.names@@.contains_key(number));
        }
        self.next = self.next + 1;
        proof {
            name = self.names.borrow_mut().insert(number, board).persist();
            assert(CoreNumbers::op(self.tie@.value(), self.tie@.value()) =~= self.tie@.value());
            tie = self.tie.borrow().duplicate_previous(self.tie@.value());
        }
        (number, Tracked(name), Tracked(tie))
    }
}

} // verus!
