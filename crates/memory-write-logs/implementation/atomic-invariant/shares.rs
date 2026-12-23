use vstd::prelude::*;
use vstd::resource::algebra::ResourceAlgebra;
use vstd::resource::pcm::{Resource, PCM};
use vstd::resource::relations::*;
use wcontainers_memory_write_logs::memory_allocation::AccessTurnLoc;

verus! {

broadcast use vstd::set::group_set_lemmas;

/// The name of one holder among the holders of a whole: a number nobody else of the whole has, and what the holder is.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct Name<T> {
    pub(crate) number: nat,
    pub(crate) tag: T,
}

/// What every holder of a whole agrees on, with what anyone may know of the whole while they do.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
#[verifier::reject_recursive_types(T)]
pub(crate) ghost struct Agreed<T, D> {
    pub(crate) facts: D,
    /// The turns there may be evidence of.
    pub(crate) turns: Set<AccessTurnLoc>,
    /// Whether the name may be known to be of some holder's fraction.
    pub(crate) allows_name: spec_fn(Name<T>) -> bool,
}

/// What one holder has of a whole that is 1 over all holders: a fraction, the names it is of, names known to exist, and what all holders agree on.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
#[verifier::reject_recursive_types(T)]
pub(crate) ghost enum Shares<T, D> {
    Empty,
    Value {
        /// How much of the whole the holder has, where 1 is all of it.
        fraction: real,
        /// The names this fraction is of; no other holder has a fraction of them.
        names: Set<Name<T>>,
        /// Names that are known to be names of some holder's fraction.
        known: Set<Name<T>>,
        /// What every holder of a fraction agrees on.
        data: Option<Agreed<T, D>>,
        /// Turns that are known to be among those that every holder of a fraction agrees on, now and later.
        seen: Set<AccessTurnLoc>,
        /// Whether this has the one anchor, which keeps what holders agree on with no fraction.
        anchor: bool,
    },
    Invalid,
}

impl<T, D> Shares<T, D> {
    /// Whether the fraction is not negative, and one of nothing is of no name and agrees on nothing unless it has the anchor.
    pub(crate) open spec fn is_sound(self) -> bool {
        match self {
            Shares::Value { fraction, names, known, data, seen, anchor } => {
                &&& fraction >= 0real
                &&& forall|name: Name<T>| fraction == 0real ==> !#[trigger] names.contains(name)
                &&& fraction == 0real && !anchor ==> data is None
            },
            _ => false,
        }
    }

    /// The evidence that some holder's fraction is of this name.
    pub(crate) open spec fn knows(name: Name<T>) -> Self {
        Shares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: Set::empty().insert(name),
            data: None,
            seen: Set::empty(),
            anchor: false,
        }
    }

    /// The evidence that the turn is among those that every holder agrees on.
    pub(crate) open spec fn saw(turn: AccessTurnLoc) -> Self {
        Shares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: Set::empty(),
            data: None,
            seen: Set::empty().insert(turn),
            anchor: false,
        }
    }

    /// Whether two holders agree on what every holder agrees on.
    pub(crate) open spec fn agrees(self, other: Self) -> bool {
        self->data is None || other->data is None || self->data == other->data
    }

    /// Whether the shares are a value of the algebra that holders may have.
    pub(crate) open spec fn is_valid(self) -> bool {
        match self {
            Shares::Empty => true,
            Shares::Value { fraction, names, known, data, seen, anchor } => {
                &&& self.is_sound()
                &&& fraction <= 1real
                &&& fraction == 1real ==> known.subset_of(names)
                &&& data matches Some(agreed) ==> {
                    &&& forall|name: Name<T>| #[trigger]
                        known.contains(name) ==> (agreed.allows_name)(name)
                    &&& forall|turn: AccessTurnLoc| #[trigger]
                        seen.contains(turn) ==> agreed.turns.contains(turn)
                }
            },
            Shares::Invalid => false,
        }
    }

    /// Shows that a value of the algebra is valid as `is_valid` defines.
    pub(crate) broadcast proof fn lemma_valid_is_defined(self)
        ensures
            #[trigger] self.valid() == self.is_valid(),
    {
    }
}

/// The shares that two holders have together.
pub(crate) open spec fn joined<T, D>(a: Shares<T, D>, b: Shares<T, D>) -> Shares<T, D> {
    match (a, b) {
        (Shares::Empty, _) => b,
        (_, Shares::Empty) => a,
        (
            Shares::Value {
                fraction: fraction_a,
                names: names_a,
                known: known_a,
                data: data_a,
                seen: seen_a,
                anchor: anchor_a,
            },
            Shares::Value {
                fraction: fraction_b,
                names: names_b,
                known: known_b,
                data: data_b,
                seen: seen_b,
                anchor: anchor_b,
            },
        ) => {
            if a.is_sound() && b.is_sound() && names_a.disjoint(names_b) && a.agrees(b) && !(
            anchor_a && anchor_b) {
                Shares::Value {
                    fraction: fraction_a + fraction_b,
                    names: names_a.union(names_b),
                    known: known_a.union(known_b),
                    data: if data_a is Some {
                        data_a
                    } else {
                        data_b
                    },
                    seen: seen_a.union(seen_b),
                    anchor: anchor_a || anchor_b,
                }
            } else {
                Shares::Invalid
            }
        },
        _ => Shares::Invalid,
    }
}

impl<T, D> ResourceAlgebra for Shares<T, D> {
    closed spec fn valid(self) -> bool {
        self.is_valid()
    }

    closed spec fn op(a: Self, b: Self) -> Self {
        joined(a, b)
    }

    proof fn associative(a: Self, b: Self, c: Self) {
        if a is Value && b is Value && c is Value {
            let bc = Self::op(b, c);
            let ab = Self::op(a, b);
            if a.is_sound() && b.is_sound() && c.is_sound() && a->names.disjoint(b->names)
                && a->names.disjoint(c->names) && b->names.disjoint(c->names) && a.agrees(b)
                && a.agrees(c) && b.agrees(c) && !(a->anchor && b->anchor) && !(a->anchor
                && c->anchor) && !(b->anchor && c->anchor) {
                assert(bc.is_sound());
                assert(ab.is_sound());
                assert(a->names.disjoint(bc->names));
                assert(ab->names.disjoint(c->names));
                assert(a->names.union(bc->names) =~= ab->names.union(c->names));
                assert(a->known.union(bc->known) =~= ab->known.union(c->known));
                assert(a->seen.union(bc->seen) =~= ab->seen.union(c->seen));
            } else {
                if bc is Value && a.is_sound() && bc.is_sound() && a->names.disjoint(bc->names)
                    && a.agrees(bc) && !(a->anchor && bc->anchor) {
                    assert(a->names.disjoint(b->names));
                    assert(a->names.disjoint(c->names));
                    assert(false);
                }
                if ab is Value && c.is_sound() && ab.is_sound() && ab->names.disjoint(c->names)
                    && ab.agrees(c) && !(ab->anchor && c->anchor) {
                    assert(a->names.disjoint(c->names));
                    assert(b->names.disjoint(c->names));
                    assert(false);
                }
            }
        }
    }

    proof fn commutative(a: Self, b: Self) {
        if a is Value && b is Value {
            assert(a->names.union(b->names) =~= b->names.union(a->names));
            assert(a->known.union(b->known) =~= b->known.union(a->known));
            assert(a->seen.union(b->seen) =~= b->seen.union(a->seen));
            assert(a->names.disjoint(b->names) == b->names.disjoint(a->names));
        }
    }

    proof fn valid_op(a: Self, b: Self) {
        if a is Value && b is Value {
            if a->fraction == 1real {
                assert(b->fraction == 0real);
                assert(a->names.union(b->names) =~= a->names);
                assert(a->known.subset_of(a->known.union(b->known)));
            }
            assert(a->known.subset_of(Self::op(a, b)->known));
            assert(a->seen.subset_of(Self::op(a, b)->seen));
        }
    }
}

impl<T, D> PCM for Shares<T, D> {
    closed spec fn unit() -> Self {
        Shares::Empty
    }

    proof fn op_unit(self) {
    }

    proof fn unit_valid() {
    }
}

/// Shows that two values of the algebra join as `joined` defines.
pub(crate) broadcast proof fn lemma_op_is_defined<T, D>(a: Shares<T, D>, b: Shares<T, D>)
    ensures
        #[trigger] Shares::op(a, b) == joined(a, b),
{
}

/// Shows that the unit of the algebra is the empty value.
pub(crate) broadcast proof fn lemma_unit_is_empty<T, D>()
    ensures
        #[trigger] Shares::<T, D>::unit() == Shares::<T, D>::Empty,
{
}

/// The definitions of the algebra's operations, which the other files of this crate see only through these lemmas.
pub(crate) broadcast group group_shares {
    Shares::lemma_valid_is_defined,
    lemma_op_is_defined,
    lemma_unit_is_empty,
}

/// Shows that a number is above the number of every name in a set of names.
pub(crate) proof fn lemma_names_are_bounded<T>(names: Set<Name<T>>) -> (bound: nat)
    ensures
        forall|name: Name<T>| names.contains(name) ==> name.number < bound,
    decreases names.len(),
{
    if names.len() == 0 {
        names.lemma_len0_is_empty();
        0
    } else {
        let name = names.choose();
        let rest = lemma_names_are_bounded(names.remove(name));
        if rest > name.number {
            rest
        } else {
            name.number + 1
        }
    }
}

/// What a holder has when its fraction is of one more name with the tag.
pub(crate) open spec fn with_one_more_name<T, D>(value: Shares<T, D>, tag: T) -> ISet<
    Shares<T, D>,
> {
    ISet::new(
        |after: Shares<T, D>|
            exists|number: nat|
                {
                    &&& !value->names.contains(Name { number, tag })
                    &&& after == Shares::Value {
                        fraction: value->fraction,
                        names: value->names.insert(Name { number, tag }),
                        known: value->known,
                        data: value->data,
                        seen: value->seen,
                        anchor: value->anchor,
                    }
                },
    )
}

/// Shows that a holder with a positive fraction may have its fraction be of one more name that nobody has.
pub(crate) proof fn lemma_one_more_name_keeps_every_other_holder<T, D>(value: Shares<T, D>, tag: T)
    requires
        value is Value,
        value->fraction > 0real,
    ensures
        frame_preserving_update_nondeterministic(value, with_one_more_name(value, tag)),
{
    assert forall|other: Shares<T, D>|
        #![trigger Shares::op(value, other)]
        Shares::op(value, other).valid() implies exists|after: Shares<T, D>| #[trigger]
        with_one_more_name(value, tag).contains(after) && Shares::op(after, other).valid() by {
        let taken = if other is Value {
            value->names.union(other->names)
        } else {
            value->names
        };
        let number = lemma_names_are_bounded(taken);
        let name = Name { number, tag };
        assert(!taken.contains(name));
        let after = Shares::Value {
            fraction: value->fraction,
            names: value->names.insert(name),
            known: value->known,
            data: value->data,
            seen: value->seen,
            anchor: value->anchor,
        };
        assert(with_one_more_name(value, tag).contains(after));
        if other is Value {
            assert(after.is_sound());
            assert(after->names.disjoint(other->names));
            assert(after.agrees(other));
            let joined = Shares::op(after, other);
            let before = Shares::op(value, other);
            assert(joined->fraction == before->fraction);
            assert(before->names.subset_of(joined->names));
            assert(joined->known =~= before->known);
            assert(joined->seen =~= before->seen);
            assert(joined.valid());
        } else {
            assert(after.valid());
        }
    }
}

/// Shows that evidence of a name may be made by a holder whose fraction is of that name.
pub(crate) proof fn lemma_evidence_keeps_every_other_holder<T, D>(
    value: Shares<T, D>,
    name: Name<T>,
)
    requires
        value is Value,
        value.is_sound(),
        value->names.contains(name),
        value->data matches Some(agreed) && (agreed.allows_name)(name),
    ensures
        frame_preserving_update(value, Shares::op(Shares::knows(name), value)),
        Shares::<T, D>::op(Shares::knows(name), value) == (Shares::Value {
            fraction: value->fraction,
            names: value->names,
            known: value->known.insert(name),
            data: value->data,
            seen: value->seen,
            anchor: value->anchor,
        }),
{
    let evidence = Shares::<T, D>::knows(name);
    let with_evidence = Shares::op(evidence, value);
    assert(evidence.is_sound());
    assert(Set::<Name<T>>::empty().disjoint(value->names));
    assert(with_evidence->names =~= value->names);
    assert(with_evidence->known =~= value->known.insert(name));
    assert(with_evidence->seen =~= value->seen);
    assert(with_evidence->fraction == value->fraction);
    assert forall|other: Shares<T, D>|
        #![trigger Shares::op(value, other), Shares::op(with_evidence, other)]
        Shares::op(value, other).valid() implies Shares::op(with_evidence, other).valid() by {
        if other is Value {
            let before = Shares::op(value, other);
            let joined = Shares::op(with_evidence, other);
            assert(with_evidence.is_sound());
            assert(joined->names =~= before->names);
            assert(joined->fraction == before->fraction);
            assert(joined->known =~= before->known.insert(name));
            assert(joined->seen =~= before->seen);
            assert(before->names.contains(name));
        }
    }
}

/// Shows that evidence of a turn may be made by a holder that agrees on it with every other.
pub(crate) proof fn lemma_seen_turn_keeps_every_other_holder<T, D>(
    value: Shares<T, D>,
    turn: AccessTurnLoc,
)
    requires
        value is Value,
        value.is_sound(),
        value->data matches Some(agreed) && agreed.turns.contains(turn),
    ensures
        frame_preserving_update(value, Shares::op(Shares::saw(turn), value)),
{
    let evidence = Shares::<T, D>::saw(turn);
    let with_evidence = Shares::op(evidence, value);
    assert(evidence.is_sound());
    assert(Set::<Name<T>>::empty().disjoint(value->names));
    assert(with_evidence->names =~= value->names);
    assert(with_evidence->known =~= value->known);
    assert(with_evidence->fraction == value->fraction);
    assert forall|other: Shares<T, D>|
        #![trigger Shares::op(value, other), Shares::op(with_evidence, other)]
        Shares::op(value, other).valid() implies Shares::op(with_evidence, other).valid() by {
        if other is Value {
            let before = Shares::op(value, other);
            let joined = Shares::op(with_evidence, other);
            assert(with_evidence.is_sound());
            assert(joined->names =~= before->names);
            assert(joined->known =~= before->known);
            assert(joined->fraction == before->fraction);
            assert(joined->seen =~= before->seen.insert(turn));
        }
    }
}

/// Shows that what a holder agrees on with every other allows each name there is evidence of.
pub(crate) proof fn lemma_known_name_is_allowed<T, D>(
    holder: Shares<T, D>,
    name: Name<T>,
    joined: Shares<T, D>,
)
    requires
        holder is Value,
        holder->data is Some,
        incl(holder, joined),
        incl(Shares::<T, D>::knows(name), joined),
        joined.valid(),
    ensures
        (holder->data->Some_0.allows_name)(name),
{
    let rest = choose|rest: Shares<T, D>| Shares::op(holder, rest) == joined;
    let more = choose|more: Shares<T, D>| Shares::op(Shares::<T, D>::knows(name), more) == joined;
    assert(joined->data == holder->data);
    assert(joined->known.contains(name));
}

/// Shows that what a holder agrees on with every other has each turn there is evidence of.
pub(crate) proof fn lemma_seen_turn_is_agreed<T, D>(
    holder: Shares<T, D>,
    turn: AccessTurnLoc,
    joined: Shares<T, D>,
)
    requires
        holder is Value,
        holder->data is Some,
        incl(holder, joined),
        incl(Shares::<T, D>::saw(turn), joined),
        joined.valid(),
    ensures
        holder->data->Some_0.turns.contains(turn),
{
    let rest = choose|rest: Shares<T, D>| Shares::op(holder, rest) == joined;
    let more = choose|more: Shares<T, D>| Shares::op(Shares::<T, D>::saw(turn), more) == joined;
    assert(joined->data == holder->data);
    assert(joined->seen.contains(turn));
}

/// Shows that a holder of the whole has a fraction of every name there is evidence of.
pub(crate) proof fn lemma_whole_is_of_every_known_name<T, D>(
    whole: Shares<T, D>,
    name: Name<T>,
    joined: Shares<T, D>,
)
    requires
        whole is Value,
        whole->fraction == 1real,
        incl(whole, joined),
        incl(Shares::<T, D>::knows(name), joined),
        joined.valid(),
    ensures
        whole->names.contains(name),
{
    let rest = choose|rest: Shares<T, D>| Shares::op(whole, rest) == joined;
    let more = choose|more: Shares<T, D>| Shares::op(Shares::<T, D>::knows(name), more) == joined;
    assert(joined is Value);
    if rest is Value {
        assert(rest->fraction == 0real);
        assert(joined->names =~= whole->names);
    }
    assert(joined->fraction == 1real);
    assert(more is Value);
    assert(joined->known.contains(name));
}

/// Shows that two holders whose fractions are of one name are one holder: both cannot be held.
pub(crate) proof fn lemma_names_are_of_one_holder<T, D>(
    first: Shares<T, D>,
    second: Shares<T, D>,
    name: Name<T>,
)
    requires
        first is Value,
        second is Value,
        first->names.contains(name),
        second->names.contains(name),
    ensures
        !Shares::op(first, second).valid(),
{
}

/// Shows that two shares of one whole that both have its data have the same data.
pub(crate) proof fn lemma_shares_agree<T, D>(
    first: Shares<T, D>,
    second: Shares<T, D>,
    both: Shares<T, D>,
)
    requires
        first is Value,
        second is Value,
        first->data is Some,
        second->data is Some,
        incl(first, both),
        incl(second, both),
        both.valid(),
    ensures
        first->data == second->data,
{
    let rest = choose|rest: Shares<T, D>| Shares::op(first, rest) == both;
    let more = choose|more: Shares<T, D>| Shares::op(second, more) == both;
    assert(both->data == first->data);
    assert(both->data == second->data);
}

/// Shows that a holder of the whole with the anchor may change what every holder agrees on, when that allows its names and has every turn it had.
pub(crate) proof fn lemma_whole_may_change_data<T, D>(value: Shares<T, D>, data: Agreed<T, D>)
    requires
        value is Value,
        value->fraction == 1real,
        value->anchor,
        value->data is Some,
        forall|name: Name<T>| #[trigger] value->names.contains(name) ==> (data.allows_name)(name),
        value->data->Some_0.turns.subset_of(data.turns),
    ensures
        frame_preserving_update(
            value,
            Shares::Value {
                fraction: value->fraction,
                names: value->names,
                known: value->known,
                data: Some(data),
                seen: value->seen,
                anchor: value->anchor,
            },
        ),
{
    let after = Shares::Value {
        fraction: value->fraction,
        names: value->names,
        known: value->known,
        data: Some(data),
        seen: value->seen,
        anchor: value->anchor,
    };
    assert forall|other: Shares<T, D>|
        #![trigger Shares::op(value, other), Shares::op(after, other)]
        Shares::op(value, other).valid() implies Shares::op(after, other).valid() by {
        if other is Value {
            let before = Shares::op(value, other);
            assert(other->fraction == 0real);
            assert(!other->anchor);
            assert(after.is_sound());
            assert(after.agrees(other));
            let joined = Shares::op(after, other);
            assert(joined->names =~= before->names);
            assert(joined->known =~= before->known);
            assert(joined->seen =~= before->seen);
            assert(before->names =~= value->names);
        }
    }
}

} // verus!
