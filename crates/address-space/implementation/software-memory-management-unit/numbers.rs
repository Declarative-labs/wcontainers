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

/// The place of a machine's address-space numbers, and how many cores the machine has.
pub type MachinePlace = (Loc, nat);

/// A part of a machine's registry: some core numbers, and the place of its address-space numbers with its core count.
///
/// Two parts combine only when they own no number in common and agree on that place; every number owned lies below the
/// core count.
#[verifier::ext_equal]
pub enum CoreNumbers {
    Owned(Set<nat>, Option<MachinePlace>),
    Invalid,
}

/// Whether two parts agree on the place of the address-space numbers.
pub open spec fn places_agree(first: Option<MachinePlace>, second: Option<MachinePlace>) -> bool {
    first is None || second is None || first == second
}

/// Whether every number lies below the core count the place names, when it names one.
pub open spec fn numbers_lie_below(numbers: Set<nat>, place: Option<MachinePlace>) -> bool {
    place matches Some((_, count)) ==> forall|number: nat| #[trigger]
        numbers.contains(number) ==> number < count
}

/// The place two agreeing parts name together.
pub open spec fn place_of(first: Option<MachinePlace>, second: Option<MachinePlace>) -> Option<
    MachinePlace,
> {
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
                        < p->Some_0.1 by {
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

/// How many cores the machine has whose registry a part belongs to.
pub open spec fn cores_of(token: Resource<CoreNumbers>) -> nat {
    token.value()->Owned_1->Some_0.1
}

/// Makes a registry that holds every core number below `count` and names a place for address-space numbers.
pub proof fn new_registry(count: nat) -> (tracked registry: Resource<CoreNumbers>)
    ensures
        registry.value() is Owned,
        registry.value()->Owned_0 == numbers_below(count),
        registry.value()->Owned_1 is Some,
        cores_of(registry) == count,
{
    let tracked (names, _all) = GhostMapAuth::<u64, BoardPredicate>::new(Map::empty());
    Resource::alloc(CoreNumbers::Owned(numbers_below(count), Some((names.id(), count))))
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

/// Takes one number out of a registry, for one core value.
pub proof fn take_number(
    tracked registry: &mut Resource<CoreNumbers>,
    number: nat,
) -> (tracked token: Resource<CoreNumbers>)
    requires
        old(registry).value() is Owned,
        old(registry).value()->Owned_0.contains(number),
        old(registry).value()->Owned_1 is Some,
    ensures
        final(registry).loc() == old(registry).loc(),
        final(registry).value() == CoreNumbers::Owned(
            old(registry).value()->Owned_0.remove(number),
            old(registry).value()->Owned_1,
        ),
        token.loc() == old(registry).loc(),
        holds_number(token, number),
        spaces_of(token) == spaces_of(*old(registry)),
        cores_of(token) == cores_of(*old(registry)),
{
    let ghost rest = old(registry).value()->Owned_0.remove(number);
    let ghost one = Set::empty().insert(number);
    let ghost place = old(registry).value()->Owned_1;
    assert(rest.disjoint(one));
    assert(rest.union(one) =~= old(registry).value()->Owned_0);
    let tracked whole = registry.extract();
    let tracked (left, right) = whole.split(
        CoreNumbers::Owned(rest, place),
        CoreNumbers::Owned(one, place),
    );
    *registry = left;
    right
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

/// Two parts of one registry name one place for its address-space numbers, and one core count.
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
        spaces_of(*first) == spaces_of(*second),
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
    &&& tie.value() == CoreNumbers::Owned(Set::empty(), Some((name.id(), board.cores)))
}

impl SpaceNumbers {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& self.tie@.value() == CoreNumbers::Owned(
            Set::empty(),
            Some((self.names@.id(), self.cores as nat)),
        )
        &&& forall|number: u64| #[trigger] self.names@@.contains_key(number) ==> number < self.next
    }

    /// The machine whose address spaces these numbers name.
    pub closed spec fn machine(self) -> InstanceId {
        self.tie@.loc()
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
    pub fn new_machine(count: u64) -> (made: (Tracked<Resource<CoreNumbers>>, SpaceNumbers))
        ensures
            made.0@.value() is Owned,
            made.0@.value()->Owned_0 == numbers_below(count as nat),
            made.0@.value()->Owned_1 is Some,
            cores_of(made.0@) == count,
            made.0@.loc() == made.1.machine(),
            made.1.core_count() == count,
            made.1.next() == 0,
    {
        let tracked (names, _all) = GhostMapAuth::<u64, BoardPredicate>::new(Map::empty());
        let ghost count_nat = count as nat;
        let ghost place = Some((names.id(), count_nat));
        let tracked whole = Resource::alloc(CoreNumbers::Owned(numbers_below(count_nat), place));
        proof {
            assert(numbers_below(count_nat).union(Set::empty()) =~= numbers_below(count_nat));
        }
        let tracked (cores, tie) = whole.split(
            CoreNumbers::Owned(numbers_below(count_nat), place),
            CoreNumbers::Owned(Set::empty(), place),
        );
        (
            Tracked(cores),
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
