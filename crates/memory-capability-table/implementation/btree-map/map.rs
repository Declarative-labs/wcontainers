use alloc::boxed::Box;
use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_standard_library_assumptions::{
    insert_within_capacity_vector, new_vector, pop_vector, remove_vector, try_new_box,
    try_reserve_vector,
};

verus! {

/// The most entries a node holds before it splits, as in the standard library's `BTreeMap`.
const ENTRIES_PER_NODE: usize = 11;

/// The entries a full node keeps when it splits: the next one moves up, and the rest move to a new node.
const ENTRIES_KEPT_ON_SPLIT: usize = ENTRIES_PER_NODE / 2;

/// How many entries an insert or a split adds to one node.
const ENTRIES_ADDED_AT_ONCE: usize = 1;

/// The most entries a merged node holds, which leaves room for one insert before it splits.
const ENTRIES_AFTER_MERGE: usize = ENTRIES_PER_NODE - ENTRIES_ADDED_AT_ONCE;

/// A key and its value, with the subtree of the keys between the previous entry's key and this one.
struct Entry<Value> {
    key: u64,
    value: Value,
    before: Option<Box<Node<Value>>>,
}

/// Entries sorted by key, each with the subtree before it, and the subtree after the last entry.
struct Node<Value> {
    entries: Vec<Entry<Value>>,
    last: Option<Box<Node<Value>>>,
    contents: Ghost<Map<u64, Value>>,
    #[allow(dead_code, reason = "only Verus reads the height")]
    height: Ghost<nat>,
}

impl<Value> Node<Value> {
    spec fn key(&self, at: int) -> u64 {
        self.entries@[at].key
    }

    spec fn child(&self, at: int) -> Option<Box<Node<Value>>> {
        if at < self.entries@.len() {
            self.entries@[at].before
        } else {
            self.last
        }
    }

    spec fn child_contents(&self, at: int) -> Map<u64, Value> {
        match self.child(at) {
            Some(child) => child.contents@,
            None => Map::empty(),
        }
    }

    /// Whether the key lies after the entry before `low` and before the entry at `high`.
    spec fn in_span(&self, low: int, high: int, key: u64) -> bool {
        &&& (low == 0 || self.key(low - 1) < key)
        &&& (high == self.entries@.len() || key < self.key(high))
    }

    spec fn in_range(&self, at: int, key: u64) -> bool {
        &&& 0 <= at <= self.entries@.len()
        &&& self.in_span(at, at, key)
    }

    spec fn contents_within(&self, low: int, high: int) -> Map<u64, Value> {
        Map::new(
            self.contents@.dom().filter(|key: u64| self.in_span(low, high, key)),
            |key: u64| self.contents@[key],
        )
    }

    #[verifier::opaque]
    spec fn is_sorted(&self) -> bool {
        forall|first: int, second: int|
            0 <= first < second < self.entries@.len() ==> #[trigger] self.key(first)
                < #[trigger] self.key(second)
    }

    spec fn has_entry_key(&self, key: u64) -> bool {
        exists|at: int| 0 <= at < self.entries@.len() && #[trigger] self.key(at) == key
    }

    spec fn has_child_key(&self, key: u64) -> bool {
        exists|at: int|
            0 <= at <= self.entries@.len() && #[trigger] self.child_contents(at).contains_key(key)
    }

    #[verifier::opaque]
    spec fn is_locally_well_formed(&self) -> bool {
        &&& self.is_sorted()
        &&& forall|at: int, key: u64|
            0 <= at <= self.entries@.len() && #[trigger] self.child_contents(at).contains_key(key)
                ==> self.in_range(at, key)
        &&& forall|at: int, key: u64|
            0 <= at <= self.entries@.len() && #[trigger] self.child_contents(at).contains_key(key)
                ==> self.contents@.contains_key(key) && self.contents@[key] == self.child_contents(
                at,
            )[key]
        &&& forall|at: int|
            0 <= at < self.entries@.len() ==> self.contents@.contains_key(#[trigger] self.key(at))
                && self.contents@[self.key(at)] == self.entries@[at].value
        &&& forall|key: u64| #[trigger]
            self.contents@.contains_key(key) ==> self.has_entry_key(key) || self.has_child_key(key)
    }

    #[verifier::opaque]
    spec fn is_well_formed(&self) -> bool
        decreases self.height@,
    {
        &&& self.entries@.len() <= ENTRIES_PER_NODE
        &&& self.is_locally_well_formed()
        &&& forall|at: int|
            0 <= at <= self.entries@.len() ==> match #[trigger] self.child(at) {
                Some(child) => child.height@ < self.height@ && child.is_well_formed(),
                None => true,
            }
    }

    proof fn lemma_unfold(&self)
        requires
            self.is_well_formed(),
        ensures
            self.entries@.len() <= ENTRIES_PER_NODE,
            self.is_locally_well_formed(),
            self.is_sorted(),
            forall|at: int|
                0 <= at <= self.entries@.len() ==> match #[trigger] self.child(at) {
                    Some(child) => child.height@ < self.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        reveal_with_fuel(Node::is_well_formed, 1);
        reveal(Node::is_locally_well_formed);
    }

    proof fn lemma_fold(&self)
        requires
            self.entries@.len() <= ENTRIES_PER_NODE,
            self.is_locally_well_formed(),
            forall|at: int|
                0 <= at <= self.entries@.len() ==> match #[trigger] self.child(at) {
                    Some(child) => child.height@ < self.height@ && child.is_well_formed(),
                    None => true,
                },
        ensures
            self.is_well_formed(),
    {
        reveal_with_fuel(Node::is_well_formed, 1);
    }

    proof fn lemma_entry_in_contents_of_well_formed(&self, at: int)
        requires
            self.is_well_formed(),
            0 <= at < self.entries@.len(),
        ensures
            self.contents@.contains_key(self.key(at)),
            self.contents@[self.key(at)] == self.entries@[at].value,
    {
        self.lemma_unfold();
        self.lemma_entry_in_contents(at);
    }

    proof fn lemma_sorted_from_pairs(&self)
        requires
            forall|first: int, second: int|
                0 <= first < second < self.entries@.len() ==> #[trigger] self.key(first)
                    < #[trigger] self.key(second),
        ensures
            self.is_sorted(),
    {
        reveal(Node::is_sorted);
    }

    proof fn lemma_sorted(&self, first: int, second: int)
        requires
            self.is_sorted(),
            0 <= first < second < self.entries@.len(),
        ensures
            self.key(first) < self.key(second),
    {
        reveal(Node::is_sorted);
    }

    proof fn lemma_entry_in_contents(&self, at: int)
        requires
            self.is_locally_well_formed(),
            0 <= at < self.entries@.len(),
        ensures
            self.contents@.contains_key(self.key(at)),
            self.contents@[self.key(at)] == self.entries@[at].value,
    {
        reveal(Node::is_locally_well_formed);
    }

    proof fn lemma_in_range_unique(&self, first: int, second: int, key: u64)
        requires
            self.is_sorted(),
            self.in_range(first, key),
            self.in_range(second, key),
        ensures
            first == second,
    {
        if first < second - 1 {
            self.lemma_sorted(first, second - 1);
        }
        if second < first - 1 {
            self.lemma_sorted(second, first - 1);
        }
    }

    proof fn lemma_in_range_is_no_entry(&self, at: int, key: u64)
        requires
            self.is_sorted(),
            self.in_range(at, key),
        ensures
            forall|entry: int|
                0 <= entry < self.entries@.len() ==> #[trigger] self.key(entry) != key,
            !self.has_entry_key(key),
    {
        assert forall|entry: int| 0 <= entry < self.entries@.len() implies #[trigger] self.key(
            entry,
        ) != key by {
            if entry < at - 1 {
                self.lemma_sorted(entry, at - 1);
            }
            if entry > at {
                self.lemma_sorted(at, entry);
            }
        }
    }

    proof fn lemma_find(&self, at: int, key: u64)
        requires
            self.is_locally_well_formed(),
            self.in_range(at, key),
        ensures
            self.contents@.contains_key(key) == self.child_contents(at).contains_key(key),
            self.child_contents(at).contains_key(key) ==> self.contents@[key]
                == self.child_contents(at)[key],
    {
        reveal(Node::is_locally_well_formed);
        self.lemma_in_range_is_no_entry(at, key);
        if self.contents@.contains_key(key) {
            assert(self.has_child_key(key));
            let other = choose|other: int|
                0 <= other <= self.entries@.len() && #[trigger] self.child_contents(
                    other,
                ).contains_key(key);
            self.lemma_in_range_unique(at, other, key);
        }
    }

    proof fn lemma_child_facts(&self, at: int)
        requires
            self.is_locally_well_formed(),
            0 <= at <= self.entries@.len(),
        ensures
            forall|inner: u64| #[trigger]
                self.child_contents(at).contains_key(inner) ==> self.in_range(at, inner)
                    && self.contents@.contains_key(inner) && self.contents@[inner]
                    == self.child_contents(at)[inner],
    {
        reveal(Node::is_locally_well_formed);
    }

    /// The new node is the old one with the child at `at` changed at most at one key, and the node changed the same way.
    proof fn lemma_replace_child(new: &Self, old: &Self, at: int, key: u64)
        requires
            old.is_well_formed(),
            0 <= at <= old.entries@.len(),
            new.entries@.len() == old.entries@.len(),
            new.height == old.height,
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                    == old.entries@[entry].key && new.entries@[entry].value
                    == old.entries@[entry].value,
            forall|other: int|
                0 <= other <= old.entries@.len() && other != at ==> #[trigger] new.child(other)
                    == old.child(other),
            new.child(at) matches Some(child) ==> child.height@ < old.height@
                && child.is_well_formed(),
            forall|inner: u64|
                inner != key ==> (#[trigger] new.contents@.contains_key(inner)
                    == old.contents@.contains_key(inner)) && (old.contents@.contains_key(inner)
                    ==> new.contents@[inner] == old.contents@[inner]),
            forall|inner: u64|
                inner != key ==> (#[trigger] new.child_contents(at).contains_key(inner)
                    == old.child_contents(at).contains_key(inner)) && (old.child_contents(
                    at,
                ).contains_key(inner) ==> new.child_contents(at)[inner] == old.child_contents(
                    at,
                )[inner]),
            ({
                &&& new.contents@.contains_key(key) == old.contents@.contains_key(key)
                &&& old.contents@.contains_key(key) ==> new.contents@[key] == old.contents@[key]
                &&& new.child_contents(at).contains_key(key) == old.child_contents(at).contains_key(
                    key,
                )
                &&& old.child_contents(at).contains_key(key) ==> new.child_contents(at)[key]
                    == old.child_contents(at)[key]
            }) || ({
                &&& old.in_range(at, key)
                &&& new.contents@.contains_key(key) == new.child_contents(at).contains_key(key)
                &&& new.contents@.contains_key(key) ==> new.contents@[key] == new.child_contents(
                    at,
                )[key]
            }),
        ensures
            new.is_well_formed(),
    {
        old.lemma_unfold();
        old.lemma_child_facts(at);
        assert forall|inner: u64| #[trigger]
            new.child_contents(at).contains_key(inner) implies old.in_range(at, inner) by {
            if inner != key || old.child_contents(at).contains_key(key) {
                assert(old.child_contents(at).contains_key(inner));
            }
        }
        assert forall|inner: u64| old.in_range(at, inner) implies (
        #[trigger] new.contents@.contains_key(inner) == new.child_contents(at).contains_key(
            inner,
        )) by {
            old.lemma_find(at, inner);
        }
        assert forall|inner: u64|
            old.in_range(at, inner) && #[trigger] new.child_contents(at).contains_key(
                inner,
            ) implies new.contents@[inner] == new.child_contents(at)[inner] by {
            old.lemma_find(at, inner);
            if inner != key || old.child_contents(at).contains_key(key) {
                assert(old.child_contents(at).contains_key(inner));
                assert(old.contents@.contains_key(inner));
                assert(old.contents@[inner] == old.child_contents(at)[inner]);
                if inner != key {
                    assert(new.contents@.contains_key(inner));
                    assert(new.contents@[inner] == old.contents@[inner]);
                    assert(new.child_contents(at)[inner] == old.child_contents(at)[inner]);
                }
            }
        }
        assert forall|inner: u64| !old.in_range(at, inner) implies (
        #[trigger] new.contents@.contains_key(inner) == old.contents@.contains_key(inner)) by {
            if inner == key {
                assert(!old.in_range(at, key));
            }
        }
        assert forall|inner: u64|
            !old.in_range(at, inner) && #[trigger] old.contents@.contains_key(
                inner,
            ) implies new.contents@[inner] == old.contents@[inner] by {
            assert(new.contents@.contains_key(inner) == old.contents@.contains_key(inner));
            if inner == key {
                assert(!old.in_range(at, key));
            }
        }
        Node::lemma_replace_child_within_range(new, old, at);
    }

    /// The new node is the old one with the child at `at` replaced by one whose keys lie in its range.
    spec fn replace_child_within_range_requirements(new: &Self, old: &Self, at: int) -> bool {
        &&& (old.is_well_formed())
        &&& (0 <= at <= old.entries@.len())
        &&& (new.entries@.len() == old.entries@.len())
        &&& (new.height == old.height)
        &&& (forall|entry: int|
            0 <= entry < old.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                == old.entries@[entry].key && new.entries@[entry].value
                == old.entries@[entry].value)
        &&& (forall|other: int|
            0 <= other <= old.entries@.len() && other != at ==> #[trigger] new.child(other)
                == old.child(other))
        &&& (new.child(at) matches Some(child) ==> child.height@ < old.height@
            && child.is_well_formed())
        &&& (forall|key: u64| #[trigger]
            new.child_contents(at).contains_key(key) ==> old.in_range(at, key))
        &&& (forall|key: u64|
            old.in_range(at, key) ==> (#[trigger] new.contents@.contains_key(key)
                == new.child_contents(at).contains_key(key)))
        &&& (forall|key: u64|
            old.in_range(at, key) && #[trigger] new.child_contents(at).contains_key(key)
                ==> new.contents@[key] == new.child_contents(at)[key])
        &&& (forall|key: u64|
            !old.in_range(at, key) ==> (#[trigger] new.contents@.contains_key(key)
                == old.contents@.contains_key(key)))
        &&& (forall|key: u64|
            !old.in_range(at, key) && #[trigger] old.contents@.contains_key(key)
                ==> new.contents@[key] == old.contents@[key])
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_keys(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
        ensures
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|entry: int| 0 <= entry < old.entries@.len() implies #[trigger] new.key(entry)
            == old.key(entry) by {
            assert(new.entries@[entry].key == old.entries@[entry].key);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_part_1(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
        ensures
            forall|other: int, key: u64| #[trigger]
                new.in_range(other, key) == old.in_range(other, key),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|other: int, key: u64| #[trigger]
            new.in_range(other, key) == old.in_range(other, key) by {
            if 0 <= other <= old.entries@.len() {
                if other > 0 {
                    assert(new.key(other - 1) == old.key(other - 1));
                }
                if other < old.entries@.len() {
                    assert(new.key(other) == old.key(other));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_part_2(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
            forall|other: int, key: u64| #[trigger]
                new.in_range(other, key) == old.in_range(other, key),
        ensures
            new.is_sorted(),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(new.is_sorted()) by {
            assert forall|first: int, second: int|
                0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
                < #[trigger] new.key(second) by {
                old.lemma_sorted(first, second);
            }
            new.lemma_sorted_from_pairs();
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_part_3(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
            forall|other: int, key: u64| #[trigger]
                new.in_range(other, key) == old.in_range(other, key),
        ensures
            forall|other: int, key: u64|
                0 <= other <= new.entries@.len() && #[trigger] new.child_contents(
                    other,
                ).contains_key(key) ==> new.in_range(other, key) && new.contents@.contains_key(key)
                    && new.contents@[key] == new.child_contents(other)[key],
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|other: int, key: u64|
            0 <= other <= new.entries@.len() && #[trigger] new.child_contents(other).contains_key(
                key,
            ) implies new.in_range(other, key) && new.contents@.contains_key(key)
            && new.contents@[key] == new.child_contents(other)[key] by {
            if other != at {
                assert(new.child(other) == old.child(other));
                assert(old.child_contents(other).contains_key(key));
                if old.in_range(at, key) {
                    old.lemma_in_range_unique(at, other, key);
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_part_4(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
            forall|other: int, key: u64| #[trigger]
                new.in_range(other, key) == old.in_range(other, key),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> new.contents@.contains_key(
                    #[trigger] new.key(entry),
                ) && new.contents@[new.key(entry)] == new.entries@[entry].value,
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|entry: int|
            0 <= entry < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(entry),
        ) && new.contents@[new.key(entry)] == new.entries@[entry].value by {
            assert(old.key(entry) == new.key(entry));
            if old.in_range(at, old.key(entry)) {
                old.lemma_in_range_is_no_entry(at, old.key(entry));
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_part_5(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
            forall|other: int, key: u64| #[trigger]
                new.in_range(other, key) == old.in_range(other, key),
        ensures
            forall|key: u64| #[trigger]
                new.contents@.contains_key(key) ==> new.has_entry_key(key) || new.has_child_key(
                    key,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|key: u64| #[trigger]
            new.contents@.contains_key(key) implies new.has_entry_key(key) || new.has_child_key(
            key,
        ) by {
            if old.in_range(at, key) {
                assert(new.child_contents(at).contains_key(key));
            } else {
                assert(old.contents@.contains_key(key));
                if old.has_entry_key(key) {
                    let entry = choose|entry: int|
                        0 <= entry < old.entries@.len() && #[trigger] old.key(entry) == key;
                    assert(new.key(entry) == key);
                } else {
                    let other = choose|other: int|
                        0 <= other <= old.entries@.len() && #[trigger] old.child_contents(
                            other,
                        ).contains_key(key);
                    assert(other != at);
                    assert(new.child(other) == old.child(other));
                    assert(new.child_contents(other).contains_key(key));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_child_within_range_part_6(new: &Self, old: &Self, at: int)
        requires
            Node::replace_child_within_range_requirements(new, old, at),
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
            forall|other: int, key: u64| #[trigger]
                new.in_range(other, key) == old.in_range(other, key),
        ensures
            forall|other: int|
                0 <= other <= new.entries@.len() ==> match #[trigger] new.child(other) {
                    Some(child) => child.height@ < new.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|other: int|
            0 <= other <= new.entries@.len() implies match #[trigger] new.child(other) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            if other != at {
                assert(new.child(other) == old.child(other));
            }
        }
    }

    proof fn lemma_replace_child_within_range(new: &Self, old: &Self, at: int)
        requires
            old.is_well_formed(),
            0 <= at <= old.entries@.len(),
            new.entries@.len() == old.entries@.len(),
            new.height == old.height,
            forall|entry: int|
                0 <= entry < old.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                    == old.entries@[entry].key && new.entries@[entry].value
                    == old.entries@[entry].value,
            forall|other: int|
                0 <= other <= old.entries@.len() && other != at ==> #[trigger] new.child(other)
                    == old.child(other),
            new.child(at) matches Some(child) ==> child.height@ < old.height@
                && child.is_well_formed(),
            forall|key: u64| #[trigger]
                new.child_contents(at).contains_key(key) ==> old.in_range(at, key),
            forall|key: u64|
                old.in_range(at, key) ==> (#[trigger] new.contents@.contains_key(key)
                    == new.child_contents(at).contains_key(key)),
            forall|key: u64|
                old.in_range(at, key) && #[trigger] new.child_contents(at).contains_key(key)
                    ==> new.contents@[key] == new.child_contents(at)[key],
            forall|key: u64|
                !old.in_range(at, key) ==> (#[trigger] new.contents@.contains_key(key)
                    == old.contents@.contains_key(key)),
            forall|key: u64|
                !old.in_range(at, key) && #[trigger] old.contents@.contains_key(key)
                    ==> new.contents@[key] == old.contents@[key],
        ensures
            new.is_well_formed(),
    {
        Node::lemma_replace_child_within_range_keys(new, old, at);
        Node::lemma_replace_child_within_range_part_1(new, old, at);
        Node::lemma_replace_child_within_range_part_2(new, old, at);
        Node::lemma_replace_child_within_range_part_3(new, old, at);
        Node::lemma_replace_child_within_range_part_4(new, old, at);
        Node::lemma_replace_child_within_range_part_5(new, old, at);
        Node::lemma_replace_child_within_range_part_6(new, old, at);
        reveal(Node::is_locally_well_formed);
        old.lemma_unfold();
        new.lemma_fold();
    }

    spec fn inserts_entry(new: &Self, old: &Self, at: int, key: u64, value: Value) -> bool {
        &&& (old.in_range(at, key))
        &&& (new.entries@.len() == old.entries@.len() + 1)
        &&& (new.height == old.height)
        &&& (new.key(at) == key)
        &&& (new.entries@[at].value == value)
        &&& (forall|entry: int|
            0 <= entry < at ==> (#[trigger] new.entries@[entry]).key == old.entries@[entry].key
                && new.entries@[entry].value == old.entries@[entry].value)
        &&& (forall|entry: int|
            at < entry < new.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                == old.entries@[entry - 1].key && new.entries@[entry].value == old.entries@[entry
                - 1].value)
        &&& (forall|other: int| 0 <= other < at ==> #[trigger] new.child(other) == old.child(other))
        &&& (forall|other: int|
            at + 1 < other <= new.entries@.len() ==> #[trigger] new.child(other) == old.child(
                other - 1,
            ))
        &&& (new.child(at) matches Some(child) ==> child.height@ < old.height@
            && child.is_well_formed())
        &&& (new.child(at + 1) matches Some(child) ==> child.height@ < old.height@
            && child.is_well_formed())
        &&& (forall|inner: u64| #[trigger]
            new.child_contents(at).contains_key(inner) ==> old.in_range(at, inner) && inner < key)
        &&& (forall|inner: u64| #[trigger]
            new.child_contents(at + 1).contains_key(inner) ==> old.in_range(at, inner) && key
                < inner)
        &&& (new.contents@.contains_key(key))
        &&& (new.contents@[key] == value)
        &&& (forall|inner: u64|
            old.in_range(at, inner) && inner != key ==> (#[trigger] new.contents@.contains_key(
                inner,
            ) == (new.child_contents(at).contains_key(inner) || new.child_contents(
                at + 1,
            ).contains_key(inner))))
        &&& (forall|inner: u64|
            #![trigger new.child_contents(at).contains_key(inner)]
            new.child_contents(at).contains_key(inner) ==> new.contents@[inner]
                == new.child_contents(at)[inner])
        &&& (forall|inner: u64|
            #![trigger new.child_contents(at + 1).contains_key(inner)]
            new.child_contents(at + 1).contains_key(inner) ==> new.contents@[inner]
                == new.child_contents(at + 1)[inner])
        &&& (forall|inner: u64|
            !old.in_range(at, inner) ==> (#[trigger] new.contents@.contains_key(inner)
                == old.contents@.contains_key(inner)))
        &&& (forall|inner: u64|
            !old.in_range(at, inner) && #[trigger] old.contents@.contains_key(inner)
                ==> new.contents@[inner] == old.contents@[inner])
    }

    #[verifier::rlimit(400)]
    proof fn lemma_insert_entry_keys(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            Node::inserts_entry(new, old, at, key, value),
        ensures
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at < entry <= old.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry - 1,
                ),
            new.is_sorted(),
    {
        old.lemma_unfold();
        let length = old.entries@.len() as int;
        assert forall|entry: int| 0 <= entry < at implies #[trigger] new.key(entry) == old.key(
            entry,
        ) by {
            assert(new.entries@[entry].key == old.entries@[entry].key);
        }
        assert forall|entry: int| at < entry <= length implies #[trigger] new.key(entry) == old.key(
            entry - 1,
        ) by {
            assert(new.entries@[entry].key == old.entries@[entry - 1].key);
        }
        assert(new.is_sorted()) by {
            assert forall|first: int, second: int|
                0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
                < #[trigger] new.key(second) by {
                if second < at {
                    old.lemma_sorted(first, second);
                } else if first > at {
                    old.lemma_sorted(first - 1, second - 1);
                } else if first < at && second > at {
                    if first < at - 1 {
                        old.lemma_sorted(first, at - 1);
                    }
                    if second - 1 > at {
                        old.lemma_sorted(at, second - 1);
                    }
                } else if first == at {
                    if second - 1 > at {
                        old.lemma_sorted(at, second - 1);
                    }
                } else {
                    if first < at - 1 {
                        old.lemma_sorted(first, at - 1);
                    }
                }
            }
            new.lemma_sorted_from_pairs();
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_insert_entry_children_contents(
        new: &Self,
        old: &Self,
        at: int,
        key: u64,
        value: Value,
    )
        requires
            old.is_well_formed(),
            Node::inserts_entry(new, old, at, key, value),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at < entry <= old.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry - 1,
                ),
        ensures
            forall|other: int, inner: u64|
                0 <= other <= new.entries@.len() && #[trigger] new.child_contents(
                    other,
                ).contains_key(inner) ==> new.in_range(other, inner) && new.contents@.contains_key(
                    inner,
                ) && new.contents@[inner] == new.child_contents(other)[inner],
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let length = old.entries@.len() as int;
        assert forall|other: int, inner: u64|
            0 <= other <= new.entries@.len() && #[trigger] new.child_contents(other).contains_key(
                inner,
            ) implies new.in_range(other, inner) && new.contents@.contains_key(inner)
            && new.contents@[inner] == new.child_contents(other)[inner] by {
            if other < at {
                assert(new.child(other) == old.child(other));
                assert(old.child_contents(other).contains_key(inner));
                assert(old.in_range(other, inner));
                if other > 0 {
                    assert(new.key(other - 1) == old.key(other - 1));
                }
                assert(new.key(other) == old.key(other));
                if old.in_range(at, inner) {
                    old.lemma_in_range_unique(at, other, inner);
                }
            } else if other == at {
                if at > 0 {
                    assert(new.key(at - 1) == old.key(at - 1));
                }
            } else if other == at + 1 {
                if at + 1 < new.entries@.len() {
                    assert(new.key(at + 1) == old.key(at));
                }
            } else {
                assert(new.child(other) == old.child(other - 1));
                assert(old.child_contents(other - 1).contains_key(inner));
                assert(old.in_range(other - 1, inner));
                assert(new.key(other - 1) == old.key(other - 2));
                if other < new.entries@.len() {
                    assert(new.key(other) == old.key(other - 1));
                }
                if old.in_range(at, inner) {
                    old.lemma_in_range_unique(at, other - 1, inner);
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_insert_entry_entries(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            Node::inserts_entry(new, old, at, key, value),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at < entry <= old.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry - 1,
                ),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> new.contents@.contains_key(
                    #[trigger] new.key(entry),
                ) && new.contents@[new.key(entry)] == new.entries@[entry].value,
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let length = old.entries@.len() as int;
        assert forall|entry: int|
            0 <= entry < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(entry),
        ) && new.contents@[new.key(entry)] == new.entries@[entry].value by {
            if entry < at {
                if old.in_range(at, old.key(entry)) {
                    old.lemma_in_range_is_no_entry(at, old.key(entry));
                }
            } else if entry > at {
                assert(new.entries@[entry].value == old.entries@[entry - 1].value);
                if old.in_range(at, old.key(entry - 1)) {
                    old.lemma_in_range_is_no_entry(at, old.key(entry - 1));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_insert_entry_complete(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            Node::inserts_entry(new, old, at, key, value),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at < entry <= old.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry - 1,
                ),
        ensures
            forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) ==> new.has_entry_key(inner) || new.has_child_key(
                    inner,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let length = old.entries@.len() as int;
        assert forall|inner: u64| #[trigger]
            new.contents@.contains_key(inner) implies new.has_entry_key(inner) || new.has_child_key(
            inner,
        ) by {
            if inner == key {
                assert(new.key(at) == key);
            } else if old.in_range(at, inner) {
                if new.child_contents(at).contains_key(inner) {
                    assert(new.has_child_key(inner));
                } else {
                    assert(new.child_contents(at + 1).contains_key(inner));
                    assert(new.has_child_key(inner));
                }
            } else {
                assert(old.contents@.contains_key(inner));
                if old.has_entry_key(inner) {
                    let entry = choose|entry: int|
                        0 <= entry < old.entries@.len() && #[trigger] old.key(entry) == inner;
                    if entry < at {
                        assert(new.key(entry) == inner);
                    } else {
                        assert(new.key(entry + 1) == inner);
                    }
                } else {
                    let other = choose|other: int|
                        0 <= other <= old.entries@.len() && #[trigger] old.child_contents(
                            other,
                        ).contains_key(inner);
                    assert(other != at);
                    if other < at {
                        assert(new.child(other) == old.child(other));
                        assert(new.child_contents(other).contains_key(inner));
                    } else {
                        assert(new.child(other + 1) == old.child(other));
                        assert(new.child_contents(other + 1).contains_key(inner));
                    }
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_insert_entry_children(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            Node::inserts_entry(new, old, at, key, value),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at < entry <= old.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry - 1,
                ),
        ensures
            forall|other: int|
                0 <= other <= new.entries@.len() ==> match #[trigger] new.child(other) {
                    Some(child) => child.height@ < new.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let length = old.entries@.len() as int;
        assert forall|other: int|
            0 <= other <= new.entries@.len() implies match #[trigger] new.child(other) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            if other < at {
                assert(new.child(other) == old.child(other));
            } else if other > at + 1 {
                assert(new.child(other) == old.child(other - 1));
            }
        }
    }

    /// The new node is the old one with an entry inserted at `at`, between two children that split its range.
    proof fn lemma_insert_entry(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            old.entries@.len() < ENTRIES_PER_NODE,
            old.in_range(at, key),
            new.entries@.len() == old.entries@.len() + 1,
            new.height == old.height,
            new.key(at) == key,
            new.entries@[at].value == value,
            forall|entry: int|
                0 <= entry < at ==> (#[trigger] new.entries@[entry]).key == old.entries@[entry].key
                    && new.entries@[entry].value == old.entries@[entry].value,
            forall|entry: int|
                at < entry < new.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                    == old.entries@[entry - 1].key && new.entries@[entry].value
                    == old.entries@[entry - 1].value,
            forall|other: int| 0 <= other < at ==> #[trigger] new.child(other) == old.child(other),
            forall|other: int|
                at + 1 < other <= new.entries@.len() ==> #[trigger] new.child(other) == old.child(
                    other - 1,
                ),
            new.child(at) matches Some(child) ==> child.height@ < old.height@
                && child.is_well_formed(),
            new.child(at + 1) matches Some(child) ==> child.height@ < old.height@
                && child.is_well_formed(),
            forall|inner: u64| #[trigger]
                new.child_contents(at).contains_key(inner) ==> old.in_range(at, inner) && inner
                    < key,
            forall|inner: u64| #[trigger]
                new.child_contents(at + 1).contains_key(inner) ==> old.in_range(at, inner) && key
                    < inner,
            new.contents@.contains_key(key),
            new.contents@[key] == value,
            forall|inner: u64|
                old.in_range(at, inner) && inner != key ==> (#[trigger] new.contents@.contains_key(
                    inner,
                ) == (new.child_contents(at).contains_key(inner) || new.child_contents(
                    at + 1,
                ).contains_key(inner))),
            forall|inner: u64|
                #![trigger new.child_contents(at).contains_key(inner)]
                new.child_contents(at).contains_key(inner) ==> new.contents@[inner]
                    == new.child_contents(at)[inner],
            forall|inner: u64|
                #![trigger new.child_contents(at + 1).contains_key(inner)]
                new.child_contents(at + 1).contains_key(inner) ==> new.contents@[inner]
                    == new.child_contents(at + 1)[inner],
            forall|inner: u64|
                !old.in_range(at, inner) ==> (#[trigger] new.contents@.contains_key(inner)
                    == old.contents@.contains_key(inner)),
            forall|inner: u64|
                !old.in_range(at, inner) && #[trigger] old.contents@.contains_key(inner)
                    ==> new.contents@[inner] == old.contents@[inner],
        ensures
            new.is_well_formed(),
    {
        Node::lemma_insert_entry_keys(new, old, at, key, value);
        Node::lemma_insert_entry_children_contents(new, old, at, key, value);
        Node::lemma_insert_entry_entries(new, old, at, key, value);
        Node::lemma_insert_entry_complete(new, old, at, key, value);
        Node::lemma_insert_entry_children(new, old, at, key, value);
        reveal(Node::is_locally_well_formed);
        old.lemma_unfold();
        new.lemma_fold();
    }

    /// The new node is the old one without the entry at `at`, which had no keys on one side.
    spec fn remove_entry_requirements(new: &Self, old: &Self, at: int, keeps_before: bool) -> bool {
        &&& (old.is_well_formed())
        &&& (0 <= at < old.entries@.len())
        &&& (new.entries@.len() == old.entries@.len() - 1)
        &&& (new.height == old.height)
        &&& (forall|entry: int|
            0 <= entry < at ==> (#[trigger] new.entries@[entry]).key == old.entries@[entry].key
                && new.entries@[entry].value == old.entries@[entry].value)
        &&& (forall|entry: int|
            at <= entry < new.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                == old.entries@[entry + 1].key && new.entries@[entry].value == old.entries@[entry
                + 1].value)
        &&& (forall|other: int| 0 <= other < at ==> #[trigger] new.child(other) == old.child(other))
        &&& (forall|other: int|
            at < other <= new.entries@.len() ==> #[trigger] new.child(other) == old.child(
                other + 1,
            ))
        &&& (keeps_before ==> old.child(at + 1) is None && new.child(at) == old.child(at))
        &&& (!keeps_before ==> old.child(at) is None && new.child(at) == old.child(at + 1))
        &&& (new.contents@ == old.contents@.remove(old.key(at)))
    }

    #[verifier::rlimit(400)]
    proof fn lemma_remove_entry_keys(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            Node::remove_entry_requirements(new, old, at, keeps_before),
        ensures
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry + 1,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let removed = old.key(at);
        assert forall|entry: int| 0 <= entry < at implies #[trigger] new.key(entry) == old.key(
            entry,
        ) by {
            assert(new.entries@[entry].key == old.entries@[entry].key);
        }
        assert forall|entry: int| at <= entry < new.entries@.len() implies #[trigger] new.key(entry)
            == old.key(entry + 1) by {
            assert(new.entries@[entry].key == old.entries@[entry + 1].key);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_remove_entry_part_1(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            Node::remove_entry_requirements(new, old, at, keeps_before),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry + 1,
                ),
        ensures
            new.is_sorted(),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let removed = old.key(at);
        assert(new.is_sorted()) by {
            assert forall|first: int, second: int|
                0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
                < #[trigger] new.key(second) by {
                if second < at {
                    old.lemma_sorted(first, second);
                } else if first >= at {
                    old.lemma_sorted(first + 1, second + 1);
                } else {
                    old.lemma_sorted(first, second + 1);
                }
            }
            new.lemma_sorted_from_pairs();
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_remove_entry_part_2(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            Node::remove_entry_requirements(new, old, at, keeps_before),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry + 1,
                ),
        ensures
            forall|other: int, inner: u64|
                0 <= other <= new.entries@.len() && #[trigger] new.child_contents(
                    other,
                ).contains_key(inner) ==> new.in_range(other, inner) && new.contents@.contains_key(
                    inner,
                ) && new.contents@[inner] == new.child_contents(other)[inner],
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let removed = old.key(at);
        assert forall|other: int, inner: u64|
            0 <= other <= new.entries@.len() && #[trigger] new.child_contents(other).contains_key(
                inner,
            ) implies new.in_range(other, inner) && new.contents@.contains_key(inner)
            && new.contents@[inner] == new.child_contents(other)[inner] by {
            let source = if other < at {
                other
            } else if other > at {
                other + 1
            } else if keeps_before {
                at
            } else {
                at + 1
            };
            assert(new.child(other) == old.child(source));
            assert(old.child_contents(source).contains_key(inner));
            assert(old.in_range(source, inner));
            old.lemma_in_range_is_no_entry(source, inner);
            assert(inner != removed);
            if other > 0 {
                if other - 1 < at {
                    assert(new.key(other - 1) == old.key(other - 1));
                } else {
                    assert(new.key(other - 1) == old.key(other));
                }
            }
            if other < new.entries@.len() {
                if other < at {
                    assert(new.key(other) == old.key(other));
                } else {
                    assert(new.key(other) == old.key(other + 1));
                }
            }
            if other == at && other > 0 && !keeps_before {
                old.lemma_sorted(at - 1, at);
            }
            if other == at && other < new.entries@.len() && keeps_before {
                old.lemma_sorted(at, at + 1);
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_remove_entry_part_3(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            Node::remove_entry_requirements(new, old, at, keeps_before),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry + 1,
                ),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> new.contents@.contains_key(
                    #[trigger] new.key(entry),
                ) && new.contents@[new.key(entry)] == new.entries@[entry].value,
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let removed = old.key(at);
        assert forall|entry: int|
            0 <= entry < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(entry),
        ) && new.contents@[new.key(entry)] == new.entries@[entry].value by {
            if entry < at {
                old.lemma_sorted(entry, at);
            } else {
                assert(new.entries@[entry].value == old.entries@[entry + 1].value);
                old.lemma_sorted(at, entry + 1);
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_remove_entry_part_4(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            Node::remove_entry_requirements(new, old, at, keeps_before),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry + 1,
                ),
        ensures
            forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) ==> new.has_entry_key(inner) || new.has_child_key(
                    inner,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let removed = old.key(at);
        assert forall|inner: u64| #[trigger]
            new.contents@.contains_key(inner) implies new.has_entry_key(inner) || new.has_child_key(
            inner,
        ) by {
            assert(old.contents@.contains_key(inner));
            assert(inner != removed);
            if old.has_entry_key(inner) {
                let entry = choose|entry: int|
                    0 <= entry < old.entries@.len() && #[trigger] old.key(entry) == inner;
                if entry < at {
                    assert(new.key(entry) == inner);
                } else {
                    assert(new.key(entry - 1) == inner);
                }
            } else {
                let other = choose|other: int|
                    0 <= other <= old.entries@.len() && #[trigger] old.child_contents(
                        other,
                    ).contains_key(inner);
                if other < at {
                    assert(new.child(other) == old.child(other));
                    assert(new.child_contents(other).contains_key(inner));
                } else if other > at + 1 {
                    assert(new.child(other - 1) == old.child(other));
                    assert(new.child_contents(other - 1).contains_key(inner));
                } else if other == at {
                    assert(keeps_before);
                    assert(new.child_contents(at).contains_key(inner));
                } else {
                    assert(!keeps_before);
                    assert(new.child_contents(at).contains_key(inner));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_remove_entry_part_5(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            Node::remove_entry_requirements(new, old, at, keeps_before),
            forall|entry: int| 0 <= entry < at ==> #[trigger] new.key(entry) == old.key(entry),
            forall|entry: int|
                at <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(
                    entry + 1,
                ),
        ensures
            forall|other: int|
                0 <= other <= new.entries@.len() ==> match #[trigger] new.child(other) {
                    Some(child) => child.height@ < new.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let removed = old.key(at);
        assert forall|other: int|
            0 <= other <= new.entries@.len() implies match #[trigger] new.child(other) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            if other < at {
                assert(new.child(other) == old.child(other));
            } else if other > at {
                assert(new.child(other) == old.child(other + 1));
            } else if keeps_before {
                assert(new.child(at) == old.child(at));
            } else {
                assert(new.child(at) == old.child(at + 1));
            }
        }
    }

    proof fn lemma_remove_entry(new: &Self, old: &Self, at: int, keeps_before: bool)
        requires
            old.is_well_formed(),
            0 <= at < old.entries@.len(),
            new.entries@.len() == old.entries@.len() - 1,
            new.height == old.height,
            forall|entry: int|
                0 <= entry < at ==> (#[trigger] new.entries@[entry]).key == old.entries@[entry].key
                    && new.entries@[entry].value == old.entries@[entry].value,
            forall|entry: int|
                at <= entry < new.entries@.len() ==> (#[trigger] new.entries@[entry]).key
                    == old.entries@[entry + 1].key && new.entries@[entry].value
                    == old.entries@[entry + 1].value,
            forall|other: int| 0 <= other < at ==> #[trigger] new.child(other) == old.child(other),
            forall|other: int|
                at < other <= new.entries@.len() ==> #[trigger] new.child(other) == old.child(
                    other + 1,
                ),
            keeps_before ==> old.child(at + 1) is None && new.child(at) == old.child(at),
            !keeps_before ==> old.child(at) is None && new.child(at) == old.child(at + 1),
            new.contents@ == old.contents@.remove(old.key(at)),
        ensures
            new.is_well_formed(),
    {
        Node::lemma_remove_entry_keys(new, old, at, keeps_before);
        Node::lemma_remove_entry_part_1(new, old, at, keeps_before);
        Node::lemma_remove_entry_part_2(new, old, at, keeps_before);
        Node::lemma_remove_entry_part_3(new, old, at, keeps_before);
        Node::lemma_remove_entry_part_4(new, old, at, keeps_before);
        Node::lemma_remove_entry_part_5(new, old, at, keeps_before);
        reveal(Node::is_locally_well_formed);
        old.lemma_unfold();
        new.lemma_fold();
    }

    /// The new node is the old one with the entry at `at` holding a new key between its neighbors' keys.
    spec fn rekey_entry_requirements(
        new: &Self,
        old: &Self,
        at: int,
        key: u64,
        value: Value,
    ) -> bool {
        &&& (old.is_well_formed())
        &&& (0 <= at < old.entries@.len())
        &&& (at == 0 || old.key(at - 1) < key)
        &&& (key < old.key(at))
        &&& (!old.contents@.contains_key(key))
        &&& (forall|inner: u64| #[trigger]
            old.child_contents(at).contains_key(inner) ==> inner < key)
        &&& (new.entries@.len() == old.entries@.len())
        &&& (new.height == old.height)
        &&& (new.key(at) == key)
        &&& (new.entries@[at].value == value)
        &&& (forall|entry: int|
            0 <= entry < old.entries@.len() && entry != at ==> (#[trigger] new.entries@[entry]).key
                == old.entries@[entry].key && new.entries@[entry].value
                == old.entries@[entry].value)
        &&& (forall|other: int|
            0 <= other <= old.entries@.len() ==> #[trigger] new.child(other) == old.child(other))
        &&& (new.contents@ == old.contents@.remove(old.key(at)).insert(key, value))
    }

    #[verifier::rlimit(400)]
    proof fn lemma_rekey_entry_keys(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::rekey_entry_requirements(new, old, at, key, value),
        ensures
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> #[trigger] new.key(entry)
                    == old.key(entry),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let replaced = old.key(at);
        assert forall|entry: int|
            0 <= entry < old.entries@.len() && entry != at implies #[trigger] new.key(entry)
            == old.key(entry) by {
            assert(new.entries@[entry].key == old.entries@[entry].key);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_rekey_entry_part_1(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::rekey_entry_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> #[trigger] new.key(entry)
                    == old.key(entry),
        ensures
            new.is_sorted(),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let replaced = old.key(at);
        assert(new.is_sorted()) by {
            assert forall|first: int, second: int|
                0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
                < #[trigger] new.key(second) by {
                if first == at {
                    old.lemma_sorted(at, second);
                } else if second == at {
                    if first < at - 1 {
                        old.lemma_sorted(first, at - 1);
                    }
                } else {
                    old.lemma_sorted(first, second);
                }
            }
            new.lemma_sorted_from_pairs();
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_rekey_entry_part_2(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::rekey_entry_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> #[trigger] new.key(entry)
                    == old.key(entry),
        ensures
            forall|other: int, inner: u64|
                0 <= other <= new.entries@.len() && #[trigger] new.child_contents(
                    other,
                ).contains_key(inner) ==> new.in_range(other, inner) && new.contents@.contains_key(
                    inner,
                ) && new.contents@[inner] == new.child_contents(other)[inner],
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let replaced = old.key(at);
        assert forall|other: int, inner: u64|
            0 <= other <= new.entries@.len() && #[trigger] new.child_contents(other).contains_key(
                inner,
            ) implies new.in_range(other, inner) && new.contents@.contains_key(inner)
            && new.contents@[inner] == new.child_contents(other)[inner] by {
            assert(new.child(other) == old.child(other));
            assert(old.child_contents(other).contains_key(inner));
            assert(old.in_range(other, inner));
            old.lemma_in_range_is_no_entry(other, inner);
            if other > 0 && other - 1 != at {
                assert(new.key(other - 1) == old.key(other - 1));
            }
            if other < new.entries@.len() && other != at {
                assert(new.key(other) == old.key(other));
            }
            if other == at + 1 {
                assert(key < old.key(at));
            }
            if inner == key {
                assert(old.contents@.contains_key(key));
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_rekey_entry_part_3(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::rekey_entry_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> #[trigger] new.key(entry)
                    == old.key(entry),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> new.contents@.contains_key(
                    #[trigger] new.key(entry),
                ) && new.contents@[new.key(entry)] == new.entries@[entry].value,
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let replaced = old.key(at);
        assert forall|entry: int|
            0 <= entry < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(entry),
        ) && new.contents@[new.key(entry)] == new.entries@[entry].value by {
            if entry != at {
                assert(new.key(entry) == old.key(entry));
                assert(old.key(entry) != replaced) by {
                    if entry < at {
                        old.lemma_sorted(entry, at);
                    } else {
                        old.lemma_sorted(at, entry);
                    }
                }
                assert(old.key(entry) != key);
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_rekey_entry_part_4(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::rekey_entry_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> #[trigger] new.key(entry)
                    == old.key(entry),
        ensures
            forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) ==> new.has_entry_key(inner) || new.has_child_key(
                    inner,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let replaced = old.key(at);
        assert forall|inner: u64| #[trigger]
            new.contents@.contains_key(inner) implies new.has_entry_key(inner) || new.has_child_key(
            inner,
        ) by {
            if inner == key {
                assert(new.key(at) == key);
            } else {
                assert(old.contents@.contains_key(inner));
                if old.has_entry_key(inner) {
                    let entry = choose|entry: int|
                        0 <= entry < old.entries@.len() && #[trigger] old.key(entry) == inner;
                    assert(entry != at);
                    assert(new.key(entry) == inner);
                } else {
                    let other = choose|other: int|
                        0 <= other <= old.entries@.len() && #[trigger] old.child_contents(
                            other,
                        ).contains_key(inner);
                    assert(new.child(other) == old.child(other));
                    assert(new.child_contents(other).contains_key(inner));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_rekey_entry_part_5(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::rekey_entry_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> #[trigger] new.key(entry)
                    == old.key(entry),
        ensures
            forall|other: int|
                0 <= other <= new.entries@.len() ==> match #[trigger] new.child(other) {
                    Some(child) => child.height@ < new.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let replaced = old.key(at);
        assert forall|other: int|
            0 <= other <= new.entries@.len() implies match #[trigger] new.child(other) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            assert(new.child(other) == old.child(other));
        }
    }

    proof fn lemma_rekey_entry(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            0 <= at < old.entries@.len(),
            at == 0 || old.key(at - 1) < key,
            key < old.key(at),
            !old.contents@.contains_key(key),
            forall|inner: u64| #[trigger]
                old.child_contents(at).contains_key(inner) ==> inner < key,
            new.entries@.len() == old.entries@.len(),
            new.height == old.height,
            new.key(at) == key,
            new.entries@[at].value == value,
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> (
                #[trigger] new.entries@[entry]).key == old.entries@[entry].key
                    && new.entries@[entry].value == old.entries@[entry].value,
            forall|other: int|
                0 <= other <= old.entries@.len() ==> #[trigger] new.child(other) == old.child(
                    other,
                ),
            new.contents@ == old.contents@.remove(old.key(at)).insert(key, value),
        ensures
            new.is_well_formed(),
    {
        Node::lemma_rekey_entry_keys(new, old, at, key, value);
        Node::lemma_rekey_entry_part_1(new, old, at, key, value);
        Node::lemma_rekey_entry_part_2(new, old, at, key, value);
        Node::lemma_rekey_entry_part_3(new, old, at, key, value);
        Node::lemma_rekey_entry_part_4(new, old, at, key, value);
        Node::lemma_rekey_entry_part_5(new, old, at, key, value);
        reveal(Node::is_locally_well_formed);
        old.lemma_unfold();
        new.lemma_fold();
    }

    /// The new node is the old one with another value under the key of the entry at `at`.
    spec fn replace_value_requirements(
        new: &Self,
        old: &Self,
        at: int,
        key: u64,
        value: Value,
    ) -> bool {
        &&& (old.is_well_formed())
        &&& (0 <= at < old.entries@.len())
        &&& (old.key(at) == key)
        &&& (new.entries@.len() == old.entries@.len())
        &&& (new.height == old.height)
        &&& (new.entries@[at].key == key)
        &&& (new.entries@[at].value == value)
        &&& (forall|entry: int|
            0 <= entry < old.entries@.len() && entry != at ==> (#[trigger] new.entries@[entry]).key
                == old.entries@[entry].key && new.entries@[entry].value
                == old.entries@[entry].value)
        &&& (forall|other: int|
            0 <= other <= old.entries@.len() ==> #[trigger] new.child(other) == old.child(other))
        &&& (new.contents@ == old.contents@.insert(key, value))
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_value_keys(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::replace_value_requirements(new, old, at, key, value),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(old.contents@.contains_key(key));
        assert forall|other: int| 0 <= other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other) by {}
        assert forall|entry: int| 0 <= entry < new.entries@.len() implies #[trigger] new.key(entry)
            == old.key(entry) by {
            if entry != at {
                assert(new.entries@[entry].key == old.entries@[entry].key);
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_value_part_1(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::replace_value_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
        ensures
            new.is_sorted(),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(old.contents@.contains_key(key));
        assert forall|other: int| 0 <= other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other) by {}
        assert(new.is_sorted()) by {
            assert forall|first: int, second: int|
                0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
                < #[trigger] new.key(second) by {
                old.lemma_sorted(first, second);
            }
            new.lemma_sorted_from_pairs();
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_value_part_2(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::replace_value_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
        ensures
            forall|other: int, inner: u64|
                0 <= other <= new.entries@.len() && #[trigger] new.child_contents(
                    other,
                ).contains_key(inner) ==> new.in_range(other, inner) && new.contents@.contains_key(
                    inner,
                ) && new.contents@[inner] == new.child_contents(other)[inner],
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(old.contents@.contains_key(key));
        assert forall|other: int| 0 <= other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other) by {}
        assert forall|other: int, inner: u64|
            0 <= other <= new.entries@.len() && #[trigger] new.child_contents(other).contains_key(
                inner,
            ) implies new.in_range(other, inner) && new.contents@.contains_key(inner)
            && new.contents@[inner] == new.child_contents(other)[inner] by {
            assert(old.child_contents(other).contains_key(inner));
            assert(old.in_range(other, inner));
            old.lemma_in_range_is_no_entry(other, inner);
            assert(old.key(at) == key);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_value_part_3(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::replace_value_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> new.contents@.contains_key(
                    #[trigger] new.key(entry),
                ) && new.contents@[new.key(entry)] == new.entries@[entry].value,
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(old.contents@.contains_key(key));
        assert forall|other: int| 0 <= other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other) by {}
        assert forall|entry: int|
            0 <= entry < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(entry),
        ) && new.contents@[new.key(entry)] == new.entries@[entry].value by {
            if entry != at {
                assert(old.key(entry) != key) by {
                    if entry < at {
                        old.lemma_sorted(entry, at);
                    } else {
                        old.lemma_sorted(at, entry);
                    }
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_value_part_4(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::replace_value_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
        ensures
            forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) ==> new.has_entry_key(inner) || new.has_child_key(
                    inner,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(old.contents@.contains_key(key));
        assert forall|other: int| 0 <= other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other) by {}
        assert forall|inner: u64| #[trigger]
            new.contents@.contains_key(inner) implies new.has_entry_key(inner) || new.has_child_key(
            inner,
        ) by {
            if inner == key {
                assert(new.key(at) == key);
            } else {
                assert(old.contents@.contains_key(inner));
                if old.has_entry_key(inner) {
                    let entry = choose|entry: int|
                        0 <= entry < old.entries@.len() && #[trigger] old.key(entry) == inner;
                    assert(new.key(entry) == inner);
                } else {
                    let other = choose|other: int|
                        0 <= other <= old.entries@.len() && #[trigger] old.child_contents(
                            other,
                        ).contains_key(inner);
                    assert(new.child_contents(other).contains_key(inner));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_replace_value_part_5(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            Node::replace_value_requirements(new, old, at, key, value),
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> #[trigger] new.key(entry) == old.key(entry),
        ensures
            forall|other: int|
                0 <= other <= new.entries@.len() ==> match #[trigger] new.child(other) {
                    Some(child) => child.height@ < new.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(old.contents@.contains_key(key));
        assert forall|other: int| 0 <= other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other) by {}
        assert forall|other: int|
            0 <= other <= new.entries@.len() implies match #[trigger] new.child(other) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            assert(new.child(other) == old.child(other));
        }
    }

    proof fn lemma_replace_value(new: &Self, old: &Self, at: int, key: u64, value: Value)
        requires
            old.is_well_formed(),
            0 <= at < old.entries@.len(),
            old.key(at) == key,
            new.entries@.len() == old.entries@.len(),
            new.height == old.height,
            new.entries@[at].key == key,
            new.entries@[at].value == value,
            forall|entry: int|
                0 <= entry < old.entries@.len() && entry != at ==> (
                #[trigger] new.entries@[entry]).key == old.entries@[entry].key
                    && new.entries@[entry].value == old.entries@[entry].value,
            forall|other: int|
                0 <= other <= old.entries@.len() ==> #[trigger] new.child(other) == old.child(
                    other,
                ),
            new.contents@ == old.contents@.insert(key, value),
        ensures
            new.is_well_formed(),
    {
        Node::lemma_replace_value_keys(new, old, at, key, value);
        Node::lemma_replace_value_part_1(new, old, at, key, value);
        Node::lemma_replace_value_part_2(new, old, at, key, value);
        Node::lemma_replace_value_part_3(new, old, at, key, value);
        Node::lemma_replace_value_part_4(new, old, at, key, value);
        Node::lemma_replace_value_part_5(new, old, at, key, value);
        reveal(Node::is_locally_well_formed);
        old.lemma_unfold();
        new.lemma_fold();
    }

    /// The new node holds the old one's entries from `low` up to `high`, with their children and keys.
    spec fn sub_node_requirements(new: &Self, old: &Self, low: int, high: int) -> bool {
        &&& (old.is_well_formed())
        &&& (0 <= low <= high <= old.entries@.len())
        &&& (new.entries@.len() == high - low)
        &&& (new.height == old.height)
        &&& (forall|entry: int|
            0 <= entry < high - low ==> (#[trigger] new.entries@[entry]).key == old.entries@[low
                + entry].key && new.entries@[entry].value == old.entries@[low + entry].value)
        &&& (forall|other: int|
            0 <= other <= high - low ==> #[trigger] new.child(other) == old.child(low + other))
        &&& (new.contents@ == old.contents_within(low, high))
    }

    #[verifier::rlimit(400)]
    proof fn lemma_sub_node_keys(new: &Self, old: &Self, low: int, high: int)
        requires
            Node::sub_node_requirements(new, old, low, high),
        ensures
            forall|entry: int|
                0 <= entry < high - low ==> #[trigger] new.key(entry) == old.key(low + entry),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|entry: int| 0 <= entry < high - low implies #[trigger] new.key(entry)
            == old.key(low + entry) by {
            assert(new.entries@[entry].key == old.entries@[low + entry].key);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_sub_node_part_1(new: &Self, old: &Self, low: int, high: int)
        requires
            Node::sub_node_requirements(new, old, low, high),
            forall|entry: int|
                0 <= entry < high - low ==> #[trigger] new.key(entry) == old.key(low + entry),
        ensures
            new.is_sorted(),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(new.is_sorted()) by {
            assert forall|first: int, second: int|
                0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
                < #[trigger] new.key(second) by {
                old.lemma_sorted(low + first, low + second);
            }
            new.lemma_sorted_from_pairs();
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_sub_node_part_2(new: &Self, old: &Self, low: int, high: int)
        requires
            Node::sub_node_requirements(new, old, low, high),
            forall|entry: int|
                0 <= entry < high - low ==> #[trigger] new.key(entry) == old.key(low + entry),
        ensures
            forall|other: int, inner: u64|
                0 <= other <= new.entries@.len() && #[trigger] new.child_contents(
                    other,
                ).contains_key(inner) ==> new.in_range(other, inner) && new.contents@.contains_key(
                    inner,
                ) && new.contents@[inner] == new.child_contents(other)[inner],
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|other: int, inner: u64|
            0 <= other <= new.entries@.len() && #[trigger] new.child_contents(other).contains_key(
                inner,
            ) implies new.in_range(other, inner) && new.contents@.contains_key(inner)
            && new.contents@[inner] == new.child_contents(other)[inner] by {
            assert(new.child(other) == old.child(low + other));
            assert(old.child_contents(low + other).contains_key(inner));
            assert(old.in_range(low + other, inner));
            if other > 0 {
                assert(new.key(other - 1) == old.key(low + other - 1));
            }
            if other < new.entries@.len() {
                assert(new.key(other) == old.key(low + other));
            }
            if low > 0 && other > 0 {
                assert(old.key(low - 1) <= old.key(low + other - 1)) by {
                    if low - 1 < low + other - 1 {
                        old.lemma_sorted(low - 1, low + other - 1);
                    }
                }
            }
            if high < old.entries@.len() && low + other < high {
                old.lemma_sorted(low + other, high);
            }
            assert(old.in_span(low, high, inner));
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_sub_node_part_3(new: &Self, old: &Self, low: int, high: int)
        requires
            Node::sub_node_requirements(new, old, low, high),
            forall|entry: int|
                0 <= entry < high - low ==> #[trigger] new.key(entry) == old.key(low + entry),
        ensures
            forall|entry: int|
                0 <= entry < new.entries@.len() ==> new.contents@.contains_key(
                    #[trigger] new.key(entry),
                ) && new.contents@[new.key(entry)] == new.entries@[entry].value,
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|entry: int|
            0 <= entry < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(entry),
        ) && new.contents@[new.key(entry)] == new.entries@[entry].value by {
            assert(new.key(entry) == old.key(low + entry));
            if low > 0 {
                old.lemma_sorted(low - 1, low + entry);
            }
            if high < old.entries@.len() {
                old.lemma_sorted(low + entry, high);
            }
            assert(new.entries@[entry].value == old.entries@[low + entry].value);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_sub_node_part_4(new: &Self, old: &Self, low: int, high: int)
        requires
            Node::sub_node_requirements(new, old, low, high),
            forall|entry: int|
                0 <= entry < high - low ==> #[trigger] new.key(entry) == old.key(low + entry),
        ensures
            forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) ==> new.has_entry_key(inner) || new.has_child_key(
                    inner,
                ),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|inner: u64| #[trigger]
            new.contents@.contains_key(inner) implies new.has_entry_key(inner) || new.has_child_key(
            inner,
        ) by {
            assert(old.contents@.contains_key(inner));
            assert(old.in_span(low, high, inner));
            if old.has_entry_key(inner) {
                let entry = choose|entry: int|
                    0 <= entry < old.entries@.len() && #[trigger] old.key(entry) == inner;
                if entry < low {
                    assert(old.key(entry) <= old.key(low - 1)) by {
                        if entry < low - 1 {
                            old.lemma_sorted(entry, low - 1);
                        }
                    }
                }
                if entry >= high {
                    assert(old.key(high) <= old.key(entry)) by {
                        if high < entry {
                            old.lemma_sorted(high, entry);
                        }
                    }
                }
                assert(new.key(entry - low) == inner);
            } else {
                let other = choose|other: int|
                    0 <= other <= old.entries@.len() && #[trigger] old.child_contents(
                        other,
                    ).contains_key(inner);
                assert(old.in_range(other, inner));
                if other < low {
                    assert(old.key(other) <= old.key(low - 1)) by {
                        if other < low - 1 {
                            old.lemma_sorted(other, low - 1);
                        }
                    }
                }
                if other > high {
                    assert(old.key(high) <= old.key(other - 1)) by {
                        if high < other - 1 {
                            old.lemma_sorted(high, other - 1);
                        }
                    }
                }
                assert(new.child(other - low) == old.child(other));
                assert(new.child_contents(other - low).contains_key(inner));
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_sub_node_part_5(new: &Self, old: &Self, low: int, high: int)
        requires
            Node::sub_node_requirements(new, old, low, high),
            forall|entry: int|
                0 <= entry < high - low ==> #[trigger] new.key(entry) == old.key(low + entry),
        ensures
            forall|other: int|
                0 <= other <= new.entries@.len() ==> match #[trigger] new.child(other) {
                    Some(child) => child.height@ < new.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|other: int|
            0 <= other <= new.entries@.len() implies match #[trigger] new.child(other) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            assert(new.child(other) == old.child(low + other));
        }
    }

    proof fn lemma_sub_node(new: &Self, old: &Self, low: int, high: int)
        requires
            old.is_well_formed(),
            0 <= low <= high <= old.entries@.len(),
            new.entries@.len() == high - low,
            new.height == old.height,
            forall|entry: int|
                0 <= entry < high - low ==> (#[trigger] new.entries@[entry]).key == old.entries@[low
                    + entry].key && new.entries@[entry].value == old.entries@[low + entry].value,
            forall|other: int|
                0 <= other <= high - low ==> #[trigger] new.child(other) == old.child(low + other),
            new.contents@ == old.contents_within(low, high),
        ensures
            new.is_well_formed(),
    {
        Node::lemma_sub_node_keys(new, old, low, high);
        Node::lemma_sub_node_part_1(new, old, low, high);
        Node::lemma_sub_node_part_2(new, old, low, high);
        Node::lemma_sub_node_part_3(new, old, low, high);
        Node::lemma_sub_node_part_4(new, old, low, high);
        Node::lemma_sub_node_part_5(new, old, low, high);
        reveal(Node::is_locally_well_formed);
        old.lemma_unfold();
        new.lemma_fold();
    }

    /// The merged node holds the left node's entries, the separator over the left node's last child, then the right node's.
    spec fn concatenates(merged: &Self, left: &Self, right: &Self, key: u64, value: Value) -> bool {
        &&& (left.is_well_formed())
        &&& (right.is_well_formed())
        &&& (forall|inner: u64| #[trigger] left.contents@.contains_key(inner) ==> inner < key)
        &&& (forall|inner: u64| #[trigger] right.contents@.contains_key(inner) ==> key < inner)
        &&& (merged.entries@.len() == left.entries@.len() + 1 + right.entries@.len())
        &&& (merged.entries@.len() <= ENTRIES_PER_NODE)
        &&& (forall|entry: int|
            0 <= entry < left.entries@.len() ==> #[trigger] merged.entries@[entry]
                == left.entries@[entry])
        &&& (merged.entries@[left.entries@.len() as int] == Entry { key, value, before: left.last })
        &&& (forall|entry: int|
            left.entries@.len() < entry < merged.entries@.len()
                ==> #[trigger] merged.entries@[entry] == right.entries@[entry - left.entries@.len()
                - 1])
        &&& (merged.last == right.last)
        &&& (merged.contents@ == left.contents@.union_prefer_right(right.contents@).insert(
            key,
            value,
        ))
        &&& (left.height@ <= merged.height@)
        &&& (right.height@ <= merged.height@)
    }

    #[verifier::rlimit(400)]
    proof fn lemma_concatenate_shape(
        merged: &Self,
        left: &Self,
        right: &Self,
        key: u64,
        value: Value,
    )
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            forall|at: int|
                0 <= at <= left.entries@.len() ==> #[trigger] merged.child(at) == left.child(at),
            forall|at: int|
                left.entries@.len() < at <= merged.entries@.len() ==> #[trigger] merged.child(at)
                    == right.child(at - left.entries@.len() - 1),
            forall|at: int|
                0 <= at < left.entries@.len() ==> #[trigger] merged.key(at) == left.key(at),
            merged.key(left.entries@.len() as int) == key,
            forall|at: int|
                left.entries@.len() < at < merged.entries@.len() ==> #[trigger] merged.key(at)
                    == right.key(at - left.entries@.len() - 1),
    {
        let length = left.entries@.len() as int;
        assert forall|at: int| 0 <= at <= length implies #[trigger] merged.child(at) == left.child(
            at,
        ) by {
            if at < length {
                assert(merged.entries@[at] == left.entries@[at]);
            } else {
                assert(merged.entries@[length] == Entry { key, value, before: left.last });
            }
        }
        assert forall|at: int| length < at <= merged.entries@.len() implies #[trigger] merged.child(
            at,
        ) == right.child(at - length - 1) by {
            if at < merged.entries@.len() {
                assert(merged.entries@[at] == right.entries@[at - length - 1]);
            }
        }
        assert forall|at: int| 0 <= at < length implies #[trigger] merged.key(at) == left.key(
            at,
        ) by {
            assert(merged.entries@[at] == left.entries@[at]);
        }
        assert forall|at: int| length < at < merged.entries@.len() implies #[trigger] merged.key(at)
            == right.key(at - length - 1) by {
            assert(merged.entries@[at] == right.entries@[at - length - 1]);
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_concatenate_sorted(
        merged: &Self,
        left: &Self,
        right: &Self,
        key: u64,
        value: Value,
    )
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            merged.is_sorted(),
    {
        Node::lemma_concatenate_shape(merged, left, right, key, value);
        left.lemma_unfold();
        right.lemma_unfold();
        let length = left.entries@.len() as int;
        assert forall|first: int, second: int|
            0 <= first < second < merged.entries@.len() implies #[trigger] merged.key(first)
            < #[trigger] merged.key(second) by {
            if first < length {
                left.lemma_entry_in_contents(first);
            }
            if second < length {
                left.lemma_entry_in_contents(second);
                left.lemma_sorted(first, second);
            }
            if second > length {
                right.lemma_entry_in_contents(second - length - 1);
            }
            if first > length {
                right.lemma_entry_in_contents(first - length - 1);
                right.lemma_sorted(first - length - 1, second - length - 1);
            }
        }
        merged.lemma_sorted_from_pairs();
    }

    #[verifier::rlimit(400)]
    proof fn lemma_concatenate_children_contents(
        merged: &Self,
        left: &Self,
        right: &Self,
        key: u64,
        value: Value,
    )
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            forall|at: int, inner: u64|
                0 <= at <= merged.entries@.len() && #[trigger] merged.child_contents(
                    at,
                ).contains_key(inner) ==> merged.in_range(at, inner)
                    && merged.contents@.contains_key(inner) && merged.contents@[inner]
                    == merged.child_contents(at)[inner],
    {
        Node::lemma_concatenate_shape(merged, left, right, key, value);
        left.lemma_unfold();
        right.lemma_unfold();
        let length = left.entries@.len() as int;
        assert forall|at: int, inner: u64|
            0 <= at <= merged.entries@.len() && #[trigger] merged.child_contents(at).contains_key(
                inner,
            ) implies merged.in_range(at, inner) && merged.contents@.contains_key(inner)
            && merged.contents@[inner] == merged.child_contents(at)[inner] by {
            if at <= length {
                assert(merged.child_contents(at) == left.child_contents(at));
                left.lemma_child_facts(at);
                assert(left.contents@.contains_key(inner));
                assert(!right.contents@.contains_key(inner));
                if at > 0 {
                    assert(merged.key(at - 1) == left.key(at - 1));
                }
                if at < length {
                    assert(merged.key(at) == left.key(at));
                }
            } else {
                let other = at - length - 1;
                assert(merged.child_contents(at) == right.child_contents(other));
                right.lemma_child_facts(other);
                assert(right.contents@.contains_key(inner));
                if other > 0 {
                    assert(merged.key(at - 1) == right.key(other - 1));
                }
                if at < merged.entries@.len() {
                    assert(merged.key(at) == right.key(other));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_concatenate_entries(
        merged: &Self,
        left: &Self,
        right: &Self,
        key: u64,
        value: Value,
    )
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            forall|at: int|
                0 <= at < merged.entries@.len() ==> merged.contents@.contains_key(
                    #[trigger] merged.key(at),
                ) && merged.contents@[merged.key(at)] == merged.entries@[at].value,
    {
        Node::lemma_concatenate_shape(merged, left, right, key, value);
        left.lemma_unfold();
        right.lemma_unfold();
        let length = left.entries@.len() as int;
        assert forall|at: int|
            0 <= at < merged.entries@.len() implies merged.contents@.contains_key(
            #[trigger] merged.key(at),
        ) && merged.contents@[merged.key(at)] == merged.entries@[at].value by {
            if at < length {
                left.lemma_entry_in_contents(at);
                assert(merged.entries@[at] == left.entries@[at]);
                assert(!right.contents@.contains_key(left.key(at)));
            } else if at > length {
                right.lemma_entry_in_contents(at - length - 1);
                assert(merged.entries@[at] == right.entries@[at - length - 1]);
            } else {
                assert(merged.entries@[length] == Entry { key, value, before: left.last });
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_concatenate_complete(
        merged: &Self,
        left: &Self,
        right: &Self,
        key: u64,
        value: Value,
    )
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            forall|inner: u64| #[trigger]
                merged.contents@.contains_key(inner) ==> merged.has_entry_key(inner)
                    || merged.has_child_key(inner),
    {
        Node::lemma_concatenate_shape(merged, left, right, key, value);
        left.lemma_unfold();
        right.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        let length = left.entries@.len() as int;
        assert forall|inner: u64| #[trigger]
            merged.contents@.contains_key(inner) implies merged.has_entry_key(inner)
            || merged.has_child_key(inner) by {
            if inner == key {
                assert(merged.key(length) == inner);
            } else if right.contents@.contains_key(inner) {
                if right.has_entry_key(inner) {
                    let at = choose|at: int|
                        0 <= at < right.entries@.len() && #[trigger] right.key(at) == inner;
                    assert(merged.key(length + 1 + at) == inner);
                } else {
                    let at = choose|at: int|
                        0 <= at <= right.entries@.len() && #[trigger] right.child_contents(
                            at,
                        ).contains_key(inner);
                    assert(merged.child_contents(length + 1 + at) == right.child_contents(at));
                    assert(merged.child_contents(length + 1 + at).contains_key(inner));
                }
            } else {
                assert(left.contents@.contains_key(inner));
                if left.has_entry_key(inner) {
                    let at = choose|at: int|
                        0 <= at < left.entries@.len() && #[trigger] left.key(at) == inner;
                    assert(merged.key(at) == inner);
                } else {
                    let at = choose|at: int|
                        0 <= at <= left.entries@.len() && #[trigger] left.child_contents(
                            at,
                        ).contains_key(inner);
                    assert(merged.child_contents(at) == left.child_contents(at));
                    assert(merged.child_contents(at).contains_key(inner));
                }
            }
        }
    }

    #[verifier::rlimit(400)]
    proof fn lemma_concatenate_children(
        merged: &Self,
        left: &Self,
        right: &Self,
        key: u64,
        value: Value,
    )
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            forall|at: int|
                0 <= at <= merged.entries@.len() ==> match #[trigger] merged.child(at) {
                    Some(child) => child.height@ < merged.height@ && child.is_well_formed(),
                    None => true,
                },
    {
        Node::lemma_concatenate_shape(merged, left, right, key, value);
        left.lemma_unfold();
        right.lemma_unfold();
        let length = left.entries@.len() as int;
        assert forall|at: int|
            0 <= at <= merged.entries@.len() implies match #[trigger] merged.child(at) {
            Some(child) => child.height@ < merged.height@ && child.is_well_formed(),
            None => true,
        } by {
            if at <= length {
                assert(merged.child(at) == left.child(at));
            } else {
                assert(merged.child(at) == right.child(at - length - 1));
            }
        }
    }

    proof fn lemma_concatenate(merged: &Self, left: &Self, right: &Self, key: u64, value: Value)
        requires
            Node::concatenates(merged, left, right, key, value),
        ensures
            merged.is_well_formed(),
    {
        Node::lemma_concatenate_sorted(merged, left, right, key, value);
        Node::lemma_concatenate_children_contents(merged, left, right, key, value);
        Node::lemma_concatenate_entries(merged, left, right, key, value);
        Node::lemma_concatenate_complete(merged, left, right, key, value);
        Node::lemma_concatenate_children(merged, left, right, key, value);
        reveal(Node::is_locally_well_formed);
        merged.lemma_fold();
    }

    /// A node that differs from a well-formed one only in what its views do not show is well formed.
    proof fn lemma_same_view(new: &Self, old: &Self)
        requires
            old.is_well_formed(),
            new.entries@ == old.entries@,
            new.last == old.last,
            new.contents == old.contents,
            new.height == old.height,
        ensures
            new.is_well_formed(),
    {
        old.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|at: int| #[trigger] new.child(at) == old.child(at) by {}
        assert forall|at: int| #[trigger] new.child_contents(at) == old.child_contents(at) by {
            assert(new.child(at) == old.child(at));
        }
        assert forall|at: int| #[trigger] new.key(at) == old.key(at) by {}
        assert forall|first: int, second: int|
            0 <= first < second < new.entries@.len() implies #[trigger] new.key(first)
            < #[trigger] new.key(second) by {
            old.lemma_sorted(first, second);
        }
        new.lemma_sorted_from_pairs();
        assert forall|key: u64| #[trigger]
            new.contents@.contains_key(key) implies new.has_entry_key(key) || new.has_child_key(
            key,
        ) by {
            if old.has_entry_key(key) {
                let at = choose|at: int|
                    0 <= at < old.entries@.len() && #[trigger] old.key(at) == key;
                assert(new.key(at) == key);
            } else {
                let at = choose|at: int|
                    0 <= at <= old.entries@.len() && #[trigger] old.child_contents(at).contains_key(
                        key,
                    );
                assert(new.child_contents(at).contains_key(key));
            }
        }
        assert forall|at: int, key: u64|
            0 <= at <= new.entries@.len() && #[trigger] new.child_contents(at).contains_key(
                key,
            ) implies new.in_range(at, key) && new.contents@.contains_key(key) && new.contents@[key]
            == new.child_contents(at)[key] by {
            assert(old.child_contents(at).contains_key(key));
            if at > 0 {
                assert(new.key(at - 1) == old.key(at - 1));
            }
            if at < new.entries@.len() {
                assert(new.key(at) == old.key(at));
            }
        }
        assert forall|at: int| 0 <= at < new.entries@.len() implies new.contents@.contains_key(
            #[trigger] new.key(at),
        ) && new.contents@[new.key(at)] == new.entries@[at].value by {
            old.lemma_entry_in_contents(at);
        }
        assert forall|at: int| 0 <= at <= new.entries@.len() implies match #[trigger] new.child(
            at,
        ) {
            Some(child) => child.height@ < new.height@ && child.is_well_formed(),
            None => true,
        } by {
            assert(new.child(at) == old.child(at));
        }
        new.lemma_fold();
    }

    /// The only child of a node with no entries holds what the node holds.
    proof fn lemma_only_child(&self)
        requires
            self.is_well_formed(),
            self.entries@.len() == 0,
            self.last is Some,
        ensures
            self.last->Some_0.is_well_formed(),
            self.last->Some_0.contents@ == self.contents@,
    {
        self.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert(self.child(0) == self.last);
        let child = self.last->Some_0;
        assert forall|inner: u64| #[trigger]
            self.contents@.contains_key(inner) implies child.contents@.contains_key(inner) by {
            if self.has_child_key(inner) {
                let at = choose|at: int|
                    0 <= at <= self.entries@.len() && #[trigger] self.child_contents(
                        at,
                    ).contains_key(inner);
                assert(at == 0);
            }
        }
        assert forall|inner: u64| #[trigger]
            child.contents@.contains_key(inner) implies self.contents@.contains_key(inner)
            && self.contents@[inner] == child.contents@[inner] by {
            assert(self.child_contents(0).contains_key(inner));
        }
        assert(child.contents@ =~= self.contents@);
    }

    fn new(height: Ghost<nat>) -> (made: Self)
        ensures
            made.is_well_formed(),
            made.contents@ == Map::<u64, Value>::empty(),
            made.height == height,
            made.entries@.len() == 0,
        no_unwind
    {
        let made = Node {
            entries: new_vector(),
            last: None,
            contents: Ghost(Map::empty()),
            height,
        };
        proof {
            reveal(Node::is_locally_well_formed);
            reveal(Node::is_sorted);
            assert(made.child_contents(0) == Map::<u64, Value>::empty());
            made.lemma_fold();
        }
        made
    }

    /// Finds the entry with the key, or the child whose range holds it.
    fn find(&self, key: u64) -> (found: Result<usize, usize>)
        requires
            self.is_sorted(),
        ensures
            match found {
                Ok(at) => at < self.entries@.len() && self.key(at as int) == key,
                Err(at) => self.in_range(at as int, key),
            },
        no_unwind
    {
        let entries = self.entries.as_slice();
        let mut at = usize::MIN;
        while at < entries.len()
            invariant
                entries@ == self.entries@,
                at <= entries@.len(),
                at == 0 || self.key(at - 1) < key,
            decreases entries@.len() - at,
        {
            let entry_key = entries[at].key;
            if entry_key == key {
                return Ok(at);
            }
            if entry_key > key {
                return Err(at);
            }
            at += 1;
        }
        Err(at)
    }

    fn get(&self, key: u64) -> (value: Option<&Value>)
        requires
            self.is_well_formed(),
        ensures
            match value {
                Some(value) => self.contents@.contains_key(key) && self.contents@[key] == *value,
                None => !self.contents@.contains_key(key),
            },
        decreases self.height@,
        no_unwind
    {
        proof {
            self.lemma_unfold();
        }
        match self.find(key) {
            Ok(at) => {
                proof {
                    reveal(Node::is_locally_well_formed);
                }
                Some(&self.entries.as_slice()[at].value)
            },
            Err(at) => {
                proof {
                    self.lemma_find(at as int, key);
                }
                let child = if at < self.entries.len() {
                    &self.entries.as_slice()[at].before
                } else {
                    &self.last
                };
                match child {
                    Some(child) => {
                        proof {
                            assert(self.child(at as int) == Some(*child));
                        }
                        child.get(key)
                    },
                    None => None,
                }
            },
        }
    }

    /// Shows that a key at most `key`, which is in the range of the child at `at`, is in that child or at most the key before it.
    proof fn lemma_keys_at_most(&self, at: int, key: u64, other: u64)
        requires
            self.is_locally_well_formed(),
            self.in_range(at, key),
            self.contents@.contains_key(other),
            other <= key,
        ensures
            self.child_contents(at).contains_key(other) || (at > 0 && other <= self.key(at - 1)),
    {
        reveal(Node::is_locally_well_formed);
        if self.has_entry_key(other) {
            let entry = choose|entry: int|
                0 <= entry < self.entries@.len() && #[trigger] self.key(entry) == other;
            if entry > at {
                self.lemma_sorted(at, entry);
            }
            if entry < at - 1 {
                self.lemma_sorted(entry, at - 1);
            }
        } else {
            assert(self.has_child_key(other));
            let child = choose|child: int|
                0 <= child <= self.entries@.len() && #[trigger] self.child_contents(
                    child,
                ).contains_key(other);
            assert(self.in_range(child, other));
            if child - 1 > at {
                self.lemma_sorted(at, child - 1);
            }
            if child < at - 1 {
                self.lemma_sorted(child, at - 1);
            }
        }
    }

    /// Finds the entry with the greatest key that is at most `key`.
    fn last_at_most(&self, key: u64) -> (found: Option<(u64, &Value)>)
        requires
            self.is_well_formed(),
        ensures
            match found {
                Some((found_key, value)) => {
                    &&& self.contents@.contains_key(found_key)
                    &&& self.contents@[found_key] == *value
                    &&& found_key <= key
                    &&& forall|other: u64| #[trigger]
                        self.contents@.contains_key(other) && other <= key ==> other <= found_key
                },
                None => forall|other: u64| #[trigger]
                    self.contents@.contains_key(other) ==> other > key,
            },
        decreases self.height@,
        no_unwind
    {
        proof {
            self.lemma_unfold();
        }
        match self.find(key) {
            Ok(at) => {
                proof {
                    reveal(Node::is_locally_well_formed);
                }
                Some((key, &self.entries.as_slice()[at].value))
            },
            Err(at) => {
                let child = if at < self.entries.len() {
                    &self.entries.as_slice()[at].before
                } else {
                    &self.last
                };
                let below = match child {
                    Some(child) => {
                        proof {
                            assert(self.child(at as int) == Some(*child));
                        }
                        child.last_at_most(key)
                    },
                    None => None,
                };
                proof {
                    let inside = self.child_contents(at as int);
                    assert(match below {
                        Some((found_key, value)) => {
                            &&& inside.contains_key(found_key)
                            &&& inside[found_key] == *value
                            &&& found_key <= key
                            &&& forall|other: u64| #[trigger]
                                inside.contains_key(other) && other <= key ==> other <= found_key
                        },
                        None => forall|other: u64| #[trigger]
                            inside.contains_key(other) ==> other > key,
                    });
                    self.lemma_child_facts(at as int);
                    assert forall|other: u64| #[trigger]
                        self.contents@.contains_key(other) && other
                            <= key implies self.child_contents(at as int).contains_key(other) || (at
                        > 0 && other <= self.key(at - 1)) by {
                        self.lemma_keys_at_most(at as int, key, other);
                    }
                }
                match below {
                    Some(found) => {
                        proof {
                            assert(self.in_range(at as int, found.0));
                            assert forall|other: u64| #[trigger]
                                self.contents@.contains_key(other) && other <= key implies other
                                <= found.0 by {}
                        }
                        Some(found)
                    },
                    None => {
                        if at > 0 {
                            proof {
                                self.lemma_entry_in_contents(at - 1);
                                assert forall|other: u64| #[trigger]
                                    self.contents@.contains_key(other) && other <= key implies other
                                    <= self.key(at - 1) by {}
                            }
                            let entry = &self.entries.as_slice()[at - 1];
                            Some((entry.key, &entry.value))
                        } else {
                            None
                        }
                    },
                }
            },
        }
    }

    fn child_is_full(&self, at: usize) -> (full: bool)
        requires
            at <= self.entries@.len(),
        ensures
            full == (self.child(at as int) is Some && self.child(at as int)->Some_0.entries@.len()
                >= ENTRIES_PER_NODE),
        no_unwind
    {
        let child = if at < self.entries.len() {
            &self.entries.as_slice()[at].before
        } else {
            &self.last
        };
        match child {
            Some(child) => child.entries.len() >= ENTRIES_PER_NODE,
            None => false,
        }
    }

    spec fn is_same_except_child(&self, other: &Self, at: int) -> bool {
        &&& self.entries@.len() == other.entries@.len()
        &&& self.height == other.height
        &&& forall|entry: int|
            0 <= entry < self.entries@.len() ==> (#[trigger] self.entries@[entry]).key
                == other.entries@[entry].key && self.entries@[entry].value
                == other.entries@[entry].value
        &&& forall|child: int|
            0 <= child <= self.entries@.len() && child != at ==> #[trigger] self.child(child)
                == other.child(child)
    }

    fn take_child(&mut self, at: usize) -> (child: Option<Box<Node<Value>>>)
        requires
            at <= old(self).entries@.len(),
        ensures
            child == old(self).child(at as int),
            final(self).child(at as int) is None,
            final(self).is_same_except_child(old(self), at as int),
            final(self).contents == old(self).contents,
        no_unwind
    {
        if at < self.entries.len() {
            self.entries[at].before.take()
        } else {
            self.last.take()
        }
    }

    fn put_child(
        &mut self,
        at: usize,
        child: Option<Box<Node<Value>>>,
        contents: Ghost<Map<u64, Value>>,
    )
        requires
            at <= old(self).entries@.len(),
            old(self).child(at as int) is None,
        ensures
            final(self).child(at as int) == child,
            final(self).is_same_except_child(old(self), at as int),
            final(self).contents == contents,
        no_unwind
    {
        self.contents = contents;
        let mut child = child;
        if at < self.entries.len() {
            core::mem::swap(&mut self.entries[at].before, &mut child);
        } else {
            core::mem::swap(&mut self.last, &mut child);
        }
    }

    /// Splits the full child at `at` around its middle entry, which moves into this node; false when memory runs out.
    fn try_split_child(&mut self, at: usize) -> (split: bool)
        requires
            old(self).is_well_formed(),
            old(self).entries@.len() < ENTRIES_PER_NODE,
            at <= old(self).entries@.len(),
            old(self).child(at as int) matches Some(child) && child.entries@.len()
                >= ENTRIES_PER_NODE,
        ensures
            final(self).is_well_formed(),
            final(self).contents == old(self).contents,
            final(self).height == old(self).height,
            split ==> final(self).entries@.len() == old(self).entries@.len() + 1,
            split ==> forall|entry: int|
                0 <= entry < at ==> #[trigger] final(self).key(entry) == old(self).key(entry),
            split ==> forall|entry: int|
                at < entry < final(self).entries@.len() ==> #[trigger] final(self).key(entry)
                    == old(self).key(entry - 1),
            split ==> final(self).child(at as int) is Some && final(self).child(
                at as int,
            )->Some_0.entries@.len() < ENTRIES_PER_NODE,
            split ==> final(self).child(at + 1) is Some && final(self).child(
                at + 1,
            )->Some_0.entries@.len() < ENTRIES_PER_NODE,
        no_unwind
    {
        let ghost whole_node = *self;
        proof {
            reveal(Node::is_locally_well_formed);
            whole_node.lemma_unfold();
        }
        let taken = self.take_child(at);
        let ghost taken_state = *self;
        let mut left = match taken {
            Some(left) => left,
            None => {
                proof {
                    reveal(Node::is_locally_well_formed);
                    assert(false);
                }
                return false;
            },
        };
        let ghost whole = *left;
        let ghost height = left.height@;
        proof {
            reveal(Node::is_locally_well_formed);
            assert(whole_node.child_contents(at as int) == whole.contents@);
            assert(whole.height@ < whole_node.height@ && whole.is_well_formed());
        }
        let mut right = match try_new_box(Node::new(Ghost(height))) {
            Ok(right) => right,
            Err(_) => {
                self.put_child(at, Some(left), Ghost(self.contents@));
                proof {
                    reveal(Node::is_locally_well_formed);
                    Node::lemma_replace_child(&*self, &whole_node, at as int, 0);
                }
                return false;
            },
        };
        proof {
            whole.lemma_unfold();
        }
        if try_reserve_vector(&mut self.entries, ENTRIES_ADDED_AT_ONCE).is_err()
            || try_reserve_vector(&mut right.entries, ENTRIES_PER_NODE).is_err() {
            self.put_child(at, Some(left), Ghost(self.contents@));
            proof {
                reveal(Node::is_locally_well_formed);
                Node::lemma_replace_child(&*self, &whole_node, at as int, 0);
            }
            return false;
        }
        let ghost reserved_node = *self;
        let ghost total = whole.entries@.len();
        move_upper_entries(
            &mut left.entries,
            &mut right.entries,
            ENTRIES_KEPT_ON_SPLIT + ENTRIES_ADDED_AT_ONCE,
        );
        let middle = match pop_vector(&mut left.entries) {
            Some(middle) => middle,
            None => {
                proof {
                    reveal(Node::is_locally_well_formed);
                    assert(false);
                }
                return false;
            },
        };
        let ghost middle_index = ENTRIES_KEPT_ON_SPLIT as int;
        proof {
            reveal(Node::is_locally_well_formed);
            assert(middle == whole.entries@[middle_index]);
            assert(left.entries@ =~= whole.entries@.subrange(0, middle_index));
        }
        let key = middle.key;
        let value = middle.value;
        right.last = left.last.take();
        left.last = middle.before;
        let ghost value_held = value;
        left.contents = Ghost(whole.contents_within(0, middle_index));
        right.contents = Ghost(whole.contents_within(middle_index + 1, total as int));
        proof {
            reveal(Node::is_locally_well_formed);
            assert(whole.is_well_formed());
            assert forall|other: int| 0 <= other <= middle_index implies #[trigger] left.child(
                other,
            ) == whole.child(other) by {}
            Node::lemma_sub_node(&*left, &whole, 0, middle_index);
            assert forall|other: int|
                0 <= other <= total - middle_index - 1 implies #[trigger] right.child(other)
                == whole.child(middle_index + 1 + other) by {}
            Node::lemma_sub_node(&*right, &whole, middle_index + 1, total as int);
            assert(whole.key(middle_index) == key);
            whole.lemma_unfold();
            whole.lemma_entry_in_contents(middle_index);
            whole_node.lemma_child_facts(at as int);
            assert(whole_node.child_contents(at as int).contains_key(key));
            assert(whole_node.in_range(at as int, key));
            assert(whole_node.contents@[key] == value_held);
            assert(left.entries@.len() < ENTRIES_PER_NODE);
            assert(right.entries@.len() < ENTRIES_PER_NODE);
        }
        let ghost left_held = left;
        let ghost right_held = right;
        insert_within_capacity_vector(
            &mut self.entries,
            at,
            Entry { key, value, before: Some(left) },
        );
        let after = if at < self.entries.len() {
            at + 1
        } else {
            at
        };
        self.put_child(after, Some(right), Ghost(self.contents@));
        proof {
            reveal(Node::is_locally_well_formed);
            whole_node.lemma_child_facts(at as int);
            let new = *self;
            assert forall|entry: int| 0 <= entry < at implies #[trigger] new.child(entry)
                == whole_node.child(entry) by {
                assert(taken_state.child(entry) == whole_node.child(entry));
                assert(reserved_node.child(entry) == whole_node.child(entry));
            }
            assert forall|entry: int|
                at + 1 < entry <= new.entries@.len() implies #[trigger] new.child(entry)
                == whole_node.child(entry - 1) by {
                assert(taken_state.child(entry - 1) == whole_node.child(entry - 1));
                assert(reserved_node.child(entry - 1) == whole_node.child(entry - 1));
            }
            assert forall|entry: int| 0 <= entry < at implies (#[trigger] new.entries@[entry]).key
                == whole_node.entries@[entry].key && new.entries@[entry].value
                == whole_node.entries@[entry].value by {
                assert(reserved_node.entries@[entry].key == whole_node.entries@[entry].key);
            }
            assert forall|entry: int| at < entry < new.entries@.len() implies (
            #[trigger] new.entries@[entry]).key == whole_node.entries@[entry - 1].key
                && new.entries@[entry].value == whole_node.entries@[entry - 1].value by {
                assert(reserved_node.entries@[entry - 1].key == whole_node.entries@[entry - 1].key);
            }
            assert forall|inner: u64|
                whole_node.in_range(at as int, inner) && inner != key implies (
            #[trigger] new.contents@.contains_key(inner) == (new.child_contents(
                at as int,
            ).contains_key(inner) || new.child_contents(at as int + 1).contains_key(inner))) by {
                whole_node.lemma_find(at as int, inner);
            }
            assert forall|inner: u64|
                #![trigger new.child_contents(at as int).contains_key(inner)]
                new.child_contents(at as int).contains_key(inner) implies new.contents@[inner]
                == new.child_contents(at as int)[inner] by {
                assert(whole_node.child_contents(at as int).contains_key(inner));
            }
            assert forall|inner: u64|
                #![trigger new.child_contents(at as int + 1).contains_key(inner)]
                new.child_contents(at as int + 1).contains_key(inner) implies new.contents@[inner]
                == new.child_contents(at as int + 1)[inner] by {
                assert(whole_node.child_contents(at as int).contains_key(inner));
            }
            assert forall|inner: u64| !whole_node.in_range(at as int, inner) implies (
            #[trigger] new.contents@.contains_key(inner) == whole_node.contents@.contains_key(
                inner,
            )) by {}
            assert(new.contents@[key] == value_held);
            Node::lemma_insert_entry(&new, &whole_node, at as int, key, value_held);
            assert(new.child(at as int) == Some(left_held));
            assert(new.child(at as int + 1) == Some(right_held));
        }
        true
    }

    /// Puts the value under the key, giving back the value it replaced, or gives the value back when memory runs out.
    fn insert(&mut self, key: u64, value: Value) -> (inserted: Result<Option<Value>, Value>)
        requires
            old(self).is_well_formed(),
            old(self).entries@.len() < ENTRIES_PER_NODE,
        ensures
            final(self).is_well_formed(),
            final(self).height == old(self).height,
            match inserted {
                Ok(Some(previous)) => {
                    &&& old(self).contents@.contains_key(key)
                    &&& previous == old(self).contents@[key]
                    &&& final(self).contents@ == old(self).contents@.insert(key, value)
                },
                Ok(None) => !old(self).contents@.contains_key(key) && final(self).contents@ == old(
                    self,
                ).contents@.insert(key, value),
                Err(returned) => returned == value && final(self).contents@ == old(self).contents@,
            },
        decreases old(self).height@,
        no_unwind
    {
        let ghost inserted_value = value;
        proof {
            reveal(Node::is_locally_well_formed);
            self.lemma_unfold();
        }
        let mut found = self.find(key);
        let full_child = match found {
            Ok(_) => None,
            Err(at) => if self.child_is_full(at) {
                Some(at)
            } else {
                None
            },
        };
        if let Some(at) = full_child {
            let ghost unsplit = *self;
            if !self.try_split_child(at) {
                return Err(value);
            }
            proof {
                reveal(Node::is_locally_well_formed);
                self.lemma_unfold();
            }
            found = self.find(key);
            proof {
                let split = *self;
                if let Err(found_at) = found {
                    assert(unsplit.in_range(at as int, key));
                    split.lemma_in_range_is_no_entry(found_at as int, key);
                    if key < split.key(at as int) {
                        assert(split.in_range(at as int, key));
                        split.lemma_in_range_unique(found_at as int, at as int, key);
                    } else {
                        assert(split.in_range(at as int + 1, key));
                        split.lemma_in_range_unique(found_at as int, at as int + 1, key);
                    }
                }
            }
        }
        let ghost before = *self;
        proof {
            reveal(Node::is_locally_well_formed);
            before.lemma_unfold();
            assert(found matches Err(found_at) ==> (before.child(found_at as int) is Some
                ==> before.child(found_at as int)->Some_0.entries@.len() < ENTRIES_PER_NODE));
            assert(found matches Err(found_at) ==> (before.entries@.len() < ENTRIES_PER_NODE
                || before.child(found_at as int) is Some));
        }
        match found {
            Ok(at) => {
                let mut replaced = value;
                core::mem::swap(&mut self.entries[at].value, &mut replaced);
                self.contents = Ghost(self.contents@.insert(key, inserted_value));
                proof {
                    reveal(Node::is_locally_well_formed);
                    let new = *self;
                    assert forall|other: int|
                        0 <= other <= new.entries@.len() implies #[trigger] new.child(other)
                        == before.child(other) by {}
                    assert forall|entry: int|
                        0 <= entry < new.entries@.len() && entry != at implies (
                    #[trigger] new.entries@[entry]).key == before.entries@[entry].key
                        && new.entries@[entry].value == before.entries@[entry].value by {}
                    before.lemma_entry_in_contents(at as int);
                    Node::lemma_replace_value(&new, &before, at as int, key, inserted_value);
                }
                Ok(Some(replaced))
            },
            Err(at) => {
                proof {
                    reveal(Node::is_locally_well_formed);
                    before.lemma_find(at as int, key);
                }
                let taken = self.take_child(at);
                let ghost taken_state = *self;
                match taken {
                    None => {
                        if try_reserve_vector(&mut self.entries, ENTRIES_ADDED_AT_ONCE).is_err() {
                            proof {
                                let new = *self;
                                assert forall|other: int|
                                    0 <= other <= before.entries@.len() && other
                                        != at as int implies #[trigger] new.child(other)
                                    == before.child(other) by {
                                    assert(taken_state.child(other) == before.child(other));
                                }
                                Node::lemma_replace_child(&new, &before, at as int, key);
                            }
                            return Err(value);
                        }
                        let ghost reserved = *self;
                        insert_within_capacity_vector(
                            &mut self.entries,
                            at,
                            Entry { key, value, before: None },
                        );
                        self.contents = Ghost(before.contents@.insert(key, inserted_value));
                        proof {
                            reveal(Node::is_locally_well_formed);
                            let new = *self;
                            assert forall|entry: int| 0 <= entry < at implies #[trigger] new.child(
                                entry,
                            ) == before.child(entry) by {
                                assert(taken_state.child(entry) == before.child(entry));
                                assert(reserved.child(entry) == before.child(entry));
                            }
                            assert forall|entry: int|
                                at + 1 < entry <= new.entries@.len() implies #[trigger] new.child(
                                entry,
                            ) == before.child(entry - 1) by {
                                assert(taken_state.child(entry - 1) == before.child(entry - 1));
                                assert(reserved.child(entry - 1) == before.child(entry - 1));
                            }
                            assert(new.child(at as int + 1) == reserved.child(at as int));
                            assert forall|entry: int| 0 <= entry < at implies (
                            #[trigger] new.entries@[entry]).key == before.entries@[entry].key
                                && new.entries@[entry].value == before.entries@[entry].value by {
                                assert(reserved.entries@[entry].key == before.entries@[entry].key);
                            }
                            assert forall|entry: int| at < entry < new.entries@.len() implies (
                            #[trigger] new.entries@[entry]).key == before.entries@[entry - 1].key
                                && new.entries@[entry].value == before.entries@[entry
                                - 1].value by {
                                assert(reserved.entries@[entry - 1].key == before.entries@[entry
                                    - 1].key);
                            }
                            assert forall|inner: u64|
                                before.in_range(at as int, inner) && inner != key implies (
                            #[trigger] new.contents@.contains_key(inner) == (new.child_contents(
                                at as int,
                            ).contains_key(inner) || new.child_contents(at as int + 1).contains_key(
                                inner,
                            ))) by {
                                before.lemma_find(at as int, inner);
                            }
                            Node::lemma_insert_entry(&new, &before, at as int, key, inserted_value);
                        }
                        Ok(None)
                    },
                    Some(mut child) => {
                        proof {
                            reveal(Node::is_locally_well_formed);
                            assert(before.child(at as int) == Some(child));
                        }
                        let ghost child_before = *child;
                        let inserted = child.insert(key, value);
                        let ghost changed = child.contents@;
                        self.put_child(
                            at,
                            Some(child),
                            Ghost(
                                match inserted {
                                    Err(_) => before.contents@,
                                    _ => before.contents@.insert(key, inserted_value),
                                },
                            ),
                        );
                        proof {
                            reveal(Node::is_locally_well_formed);
                            let new = *self;
                            assert(before.child_contents(at as int) == child_before.contents@);
                            assert forall|inner: u64| #[trigger]
                                new.child_contents(at as int).contains_key(
                                    inner,
                                ) implies before.in_range(at as int, inner) by {
                                if inner != key {
                                    assert(before.child_contents(at as int).contains_key(inner));
                                }
                            }
                            assert forall|inner: u64| before.in_range(at as int, inner) implies (
                            #[trigger] new.contents@.contains_key(inner) == new.child_contents(
                                at as int,
                            ).contains_key(inner)) by {
                                before.lemma_find(at as int, inner);
                            }
                            assert forall|inner: u64|
                                before.in_range(at as int, inner) && #[trigger] new.child_contents(
                                    at as int,
                                ).contains_key(inner) implies new.contents@[inner]
                                == new.child_contents(at as int)[inner] by {
                                before.lemma_find(at as int, inner);
                            }
                            assert forall|other: int|
                                0 <= other <= before.entries@.len() && other
                                    != at as int implies #[trigger] new.child(other)
                                == before.child(other) by {
                                assert(taken_state.child(other) == before.child(other));
                            }
                            Node::lemma_replace_child(&new, &before, at as int, key);
                        }
                        inserted
                    },
                }
            },
        }
    }

    fn child_length(&self, at: usize) -> (length: Option<usize>)
        requires
            at <= self.entries@.len(),
        ensures
            match length {
                Some(length) => self.child(at as int) is Some && length == self.child(
                    at as int,
                )->Some_0.entries@.len(),
                None => self.child(at as int) is None,
            },
        no_unwind
    {
        let child = if at < self.entries.len() {
            &self.entries.as_slice()[at].before
        } else {
            &self.last
        };
        let child = child.as_ref()?;
        Some(child.entries.len())
    }

    /// The new node is the old one with the child at `at` and its keys taken out.
    proof fn lemma_without_child(new: &Self, old: &Self, at: int)
        requires
            old.is_well_formed(),
            0 <= at <= old.entries@.len(),
            new.is_same_except_child(old, at),
            new.child(at) is None,
            new.contents@ == old.contents@.remove_keys(old.child_contents(at).dom()),
        ensures
            new.is_well_formed(),
    {
        old.lemma_unfold();
        old.lemma_child_facts(at);
        assert(new.child_contents(at) == Map::<u64, Value>::empty());
        assert forall|inner: u64| old.in_range(at, inner) implies (
        #[trigger] new.contents@.contains_key(inner) == new.child_contents(at).contains_key(
            inner,
        )) by {
            old.lemma_find(at, inner);
        }
        assert forall|inner: u64| !old.in_range(at, inner) implies (
        #[trigger] new.contents@.contains_key(inner) == old.contents@.contains_key(inner)) by {
            if old.child_contents(at).contains_key(inner) {
                assert(old.in_range(at, inner));
            }
        }
        Node::lemma_replace_child_within_range(new, old, at);
    }

    /// The new node is the old one without the entry at `at`, whose child before it is gone.
    proof fn lemma_without_separator(new: &Self, old: &Self, at: int)
        requires
            old.is_well_formed(),
            0 <= at < old.entries@.len(),
            old.child(at) is None,
            new.entries@ == old.entries@.remove(at),
            new.last == old.last,
            new.height == old.height,
            new.contents@ == old.contents@.remove(old.key(at)),
        ensures
            new.is_well_formed(),
            forall|other: int| 0 <= other < at ==> #[trigger] new.key(other) == old.key(other),
            forall|other: int|
                at <= other < new.entries@.len() ==> #[trigger] new.key(other) == old.key(
                    other + 1,
                ),
            new.child(at) == old.child(at + 1),
    {
        assert forall|other: int| 0 <= other < at implies #[trigger] new.child(other) == old.child(
            other,
        ) by {}
        assert forall|other: int| at < other <= new.entries@.len() implies #[trigger] new.child(
            other,
        ) == old.child(other + 1) by {}
        assert(new.child(at) == old.child(at + 1));
        Node::lemma_remove_entry(new, old, at, false);
    }

    /// The new node is the old one with the child at `at` replaced by one holding more keys of the same range.
    proof fn lemma_with_wider_child(new: &Self, old: &Self, at: int)
        requires
            old.is_well_formed(),
            0 <= at <= old.entries@.len(),
            new.is_same_except_child(old, at),
            new.child(at) is Some,
            new.child(at)->Some_0.is_well_formed(),
            new.child(at)->Some_0.height@ < old.height@,
            forall|inner: u64| #[trigger]
                new.child_contents(at).contains_key(inner) ==> old.in_range(at, inner),
            forall|inner: u64| #[trigger]
                old.child_contents(at).contains_key(inner) ==> new.child_contents(at).contains_key(
                    inner,
                ) && new.child_contents(at)[inner] == old.child_contents(at)[inner],
            new.contents@ == old.contents@.union_prefer_right(new.child_contents(at)),
        ensures
            new.is_well_formed(),
    {
        old.lemma_unfold();
        old.lemma_child_facts(at);
        assert forall|inner: u64| old.in_range(at, inner) implies (
        #[trigger] new.contents@.contains_key(inner) == new.child_contents(at).contains_key(
            inner,
        )) by {
            old.lemma_find(at, inner);
        }
        assert forall|inner: u64|
            old.in_range(at, inner) && #[trigger] new.child_contents(at).contains_key(
                inner,
            ) implies new.contents@[inner] == new.child_contents(at)[inner] by {}
        assert forall|inner: u64| !old.in_range(at, inner) implies (
        #[trigger] new.contents@.contains_key(inner) == old.contents@.contains_key(inner)) by {
            if new.child_contents(at).contains_key(inner) {
                assert(old.in_range(at, inner));
            }
        }
        assert forall|inner: u64|
            !old.in_range(at, inner) && #[trigger] old.contents@.contains_key(
                inner,
            ) implies new.contents@[inner] == old.contents@[inner] by {
            if new.child_contents(at).contains_key(inner) {
                assert(old.in_range(at, inner));
            }
        }
        Node::lemma_replace_child_within_range(new, old, at);
    }

    /// Merges the children on both sides of the entry at `at` with that entry, when the merged node leaves room for an insert.
    #[verifier::rlimit(400)]
    fn try_merge_children(&mut self, at: usize)
        requires
            old(self).is_well_formed(),
            at < old(self).entries@.len(),
        ensures
            final(self).is_well_formed(),
            final(self).contents == old(self).contents,
            final(self).height == old(self).height,
        no_unwind
    {
        let ghost original = *self;
        proof {
            original.lemma_unfold();
        }
        let (left_length, right_length) = match (self.child_length(at), self.child_length(at + 1)) {
            (Some(left_length), Some(right_length)) => (left_length, right_length),
            _ => return,
        };
        proof {
            original.child(at as int)->Some_0.lemma_unfold();
            original.child(at + 1)->Some_0.lemma_unfold();
        }
        if left_length + ENTRIES_ADDED_AT_ONCE + right_length > ENTRIES_AFTER_MERGE {
            return;
        }
        let taken = self.take_child(at);
        let ghost taken_left = *self;
        let mut left = match taken {
            Some(left) => left,
            None => {
                proof {
                    assert(false);
                }
                return;
            },
        };
        let ghost left_before = *left;
        if try_reserve_vector(&mut left.entries, right_length + ENTRIES_ADDED_AT_ONCE).is_err() {
            proof {
                Node::lemma_same_view(&*left, &left_before);
            }
            self.put_child(at, Some(left), Ghost(self.contents@));
            proof {
                reveal(Node::is_locally_well_formed);
                Node::lemma_replace_child(&*self, &original, at as int, 0);
            }
            return;
        }
        let ghost left_held = *left;
        proof {
            Node::lemma_same_view(&left_held, &left_before);
            original.lemma_child_facts(at as int);
            original.lemma_child_facts(at as int + 1);
            original.lemma_entry_in_contents(at as int);
        }
        self.put_child(
            at,
            None,
            Ghost(original.contents@.remove_keys(original.child_contents(at as int).dom())),
        );
        let ghost without_left = *self;
        proof {
            assert forall|other: int|
                0 <= other <= original.entries@.len() && other
                    != at as int implies #[trigger] without_left.child(other) == original.child(
                other,
            ) by {
                assert(taken_left.child(other) == original.child(other));
            }
            Node::lemma_without_child(&without_left, &original, at as int);
        }
        let separator = remove_vector(&mut self.entries, at);
        let ghost separator_key = separator.key;
        let ghost separator_value = separator.value;
        self.contents = Ghost(without_left.contents@.remove(separator_key));
        let ghost without_separator = *self;
        proof {
            Node::lemma_without_separator(&without_separator, &without_left, at as int);
        }
        let taken = self.take_child(at);
        let ghost taken_right = *self;
        let mut right = match taken {
            Some(right) => right,
            None => {
                proof {
                    assert(false);
                }
                return;
            },
        };
        let ghost right_held = *right;
        let length = left.entries.len();
        let before = left.last.take();
        insert_within_capacity_vector(
            &mut left.entries,
            length,
            Entry { key: separator.key, value: separator.value, before },
        );
        append_entries(&mut left.entries, &mut right.entries);
        left.last = right.last.take();
        left.contents = Ghost(
            left_held.contents@.union_prefer_right(right_held.contents@).insert(
                separator_key,
                separator_value,
            ),
        );
        left.height = Ghost(
            if left_held.height@ >= right_held.height@ {
                left_held.height@
            } else {
                right_held.height@
            },
        );
        let ghost merged = *left;
        proof {
            assert(right_held == *original.child(at + 1)->Some_0);
            assert(original.key(at as int) == separator_key);
            assert forall|inner: u64| #[trigger]
                left_held.contents@.contains_key(inner) implies inner < separator_key
                && original.in_range(at as int, inner) by {
                assert(original.child_contents(at as int).contains_key(inner));
            }
            assert forall|inner: u64| #[trigger]
                right_held.contents@.contains_key(inner) implies separator_key < inner
                && original.in_range(at + 1, inner) by {
                assert(original.child_contents(at as int + 1).contains_key(inner));
            }
            assert forall|entry: int|
                0 <= entry < left_held.entries@.len() implies #[trigger] merged.entries@[entry]
                == left_held.entries@[entry] by {}
            assert forall|entry: int|
                left_held.entries@.len() < entry
                    < merged.entries@.len() implies #[trigger] merged.entries@[entry]
                == right_held.entries@[entry - left_held.entries@.len() - 1] by {}
            Node::lemma_concatenate(
                &merged,
                &left_held,
                &right_held,
                separator_key,
                separator_value,
            );
        }
        self.put_child(
            at,
            Some(left),
            Ghost(without_separator.contents@.union_prefer_right(merged.contents@)),
        );
        proof {
            let new = *self;
            let old = without_separator;
            assert forall|other: int|
                0 <= other <= old.entries@.len() && other != at as int implies #[trigger] new.child(
                other,
            ) == old.child(other) by {
                assert(taken_right.child(other) == old.child(other));
            }
            assert(old.child_contents(at as int) == right_held.contents@);
            assert(new.child_contents(at as int) == merged.contents@);
            if at > 0 {
                assert(old.key(at - 1) == original.key(at - 1));
            }
            if at < old.entries@.len() {
                assert(old.key(at as int) == original.key(at + 1));
                original.lemma_sorted(at as int, at + 1);
            }
            if at > 0 {
                original.lemma_sorted(at - 1, at as int);
            }
            assert forall|inner: u64| #[trigger]
                new.child_contents(at as int).contains_key(inner) implies old.in_range(
                at as int,
                inner,
            ) by {
                if inner != separator_key {
                    if right_held.contents@.contains_key(inner) {
                        assert(original.in_range(at + 1, inner));
                    } else {
                        assert(left_held.contents@.contains_key(inner));
                        assert(original.in_range(at as int, inner));
                    }
                }
            }
            Node::lemma_with_wider_child(&new, &old, at as int);
            assert forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) == original.contents@.contains_key(inner) by {
                if original.child_contents(at as int + 1).contains_key(inner) {
                    assert(right_held.contents@.contains_key(inner));
                }
                if original.child_contents(at as int).contains_key(inner) {
                    assert(left_held.contents@.contains_key(inner));
                }
            }
            assert forall|inner: u64| #[trigger]
                new.contents@.contains_key(inner) implies new.contents@[inner]
                == original.contents@[inner] by {
                if right_held.contents@.contains_key(inner) {
                    assert(original.child_contents(at as int + 1).contains_key(inner));
                } else if left_held.contents@.contains_key(inner) {
                    assert(original.child_contents(at as int).contains_key(inner));
                }
            }
            assert(new.contents@ =~= original.contents@);
        }
    }

    /// Merges the child at `at` with a neighbor, when the two fit in one node with room for an insert.
    fn merge_around(&mut self, at: usize)
        requires
            old(self).is_well_formed(),
            at <= old(self).entries@.len(),
        ensures
            final(self).is_well_formed(),
            final(self).contents == old(self).contents,
            final(self).height == old(self).height,
        no_unwind
    {
        if at < self.entries.len() {
            self.try_merge_children(at);
        } else if at > usize::MIN {
            self.try_merge_children(at - 1);
        }
    }

    proof fn lemma_largest_in_last_child(&self, key: u64)
        requires
            self.is_well_formed(),
            self.child_contents(self.entries@.len() as int).contains_key(key),
            forall|inner: u64| #[trigger]
                self.child_contents(self.entries@.len() as int).contains_key(inner) ==> inner
                    <= key,
        ensures
            forall|other: u64| #[trigger] self.contents@.contains_key(other) ==> other <= key,
    {
        let length = self.entries@.len() as int;
        self.lemma_unfold();
        self.lemma_child_facts(length);
        reveal(Node::is_locally_well_formed);
        assert forall|other: u64| #[trigger] self.contents@.contains_key(other) implies other
            <= key by {
            assert(self.in_range(length, key));
            if self.in_range(length, other) {
                self.lemma_find(length, other);
            } else if self.has_entry_key(other) {
                let entry = choose|entry: int|
                    0 <= entry < self.entries@.len() && #[trigger] self.key(entry) == other;
                if entry < length - 1 {
                    self.lemma_sorted(entry, length - 1);
                }
            } else {
                let source = choose|source: int|
                    0 <= source <= self.entries@.len() && #[trigger] self.child_contents(
                        source,
                    ).contains_key(other);
                assert(self.in_range(source, other));
                if source < length - 1 {
                    self.lemma_sorted(source, length - 1);
                }
            }
        }
    }

    proof fn lemma_largest_in_last_entry(&self)
        requires
            self.is_well_formed(),
            self.entries@.len() > 0,
            self.child(self.entries@.len() as int) is None,
        ensures
            forall|other: u64| #[trigger]
                self.contents@.contains_key(other) ==> other <= self.key(self.entries@.len() - 1),
    {
        let last = self.entries@.len() - 1;
        self.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|other: u64| #[trigger] self.contents@.contains_key(other) implies other
            <= self.key(last) by {
            if self.has_entry_key(other) {
                let entry = choose|entry: int|
                    0 <= entry < self.entries@.len() && #[trigger] self.key(entry) == other;
                if entry < last {
                    self.lemma_sorted(entry, last);
                }
            } else {
                let source = choose|source: int|
                    0 <= source <= self.entries@.len() && #[trigger] self.child_contents(
                        source,
                    ).contains_key(other);
                assert(self.in_range(source, other));
                if source < last {
                    self.lemma_sorted(source, last);
                }
            }
        }
    }

    proof fn lemma_empty(&self)
        requires
            self.is_well_formed(),
            self.entries@.len() == 0,
            self.child(0) is None,
        ensures
            self.contents@ == Map::<u64, Value>::empty(),
    {
        self.lemma_unfold();
        reveal(Node::is_locally_well_formed);
        assert forall|inner: u64| !#[trigger] self.contents@.contains_key(inner) by {
            if self.contents@.contains_key(inner) {
                if self.has_child_key(inner) {
                    let source = choose|source: int|
                        0 <= source <= self.entries@.len() && #[trigger] self.child_contents(
                            source,
                        ).contains_key(inner);
                }
            }
        }
        assert(self.contents@ =~= Map::<u64, Value>::empty());
    }

    /// Takes out the entry with the largest key, if the node holds any.
    fn take_largest(&mut self) -> (largest: Option<(u64, Value)>)
        requires
            old(self).is_well_formed(),
        ensures
            final(self).is_well_formed(),
            final(self).height == old(self).height,
            match largest {
                Some((key, value)) => {
                    &&& old(self).contents@.contains_key(key)
                    &&& old(self).contents@[key] == value
                    &&& forall|other: u64| #[trigger]
                        old(self).contents@.contains_key(other) ==> other <= key
                    &&& final(self).contents@ == old(self).contents@.remove(key)
                },
                None => old(self).contents@ == Map::<u64, Value>::empty() && final(self).contents
                    == old(self).contents,
            },
        decreases old(self).height@,
        no_unwind
    {
        let ghost before = *self;
        proof {
            before.lemma_unfold();
        }
        let length = self.entries.len();
        let taken = self.take_child(length);
        let ghost taken_state = *self;
        if let Some(mut child) = taken {
            proof {
                assert(before.child(length as int) == Some(child));
            }
            let ghost child_before = *child;
            let largest = child.take_largest();
            if let Some((key, value)) = largest {
                {
                    self.put_child(length, Some(child), Ghost(before.contents@.remove(key)));
                    proof {
                        let new = *self;
                        assert(before.child_contents(length as int) == child_before.contents@);
                        before.lemma_child_facts(length as int);
                        assert forall|other: int|
                            0 <= other <= before.entries@.len() && other
                                != length as int implies #[trigger] new.child(other)
                            == before.child(other) by {
                            assert(taken_state.child(other) == before.child(other));
                        }
                        Node::lemma_replace_child(&new, &before, length as int, key);
                        before.lemma_largest_in_last_child(key);
                    }
                    self.merge_around(length);
                    return Some((key, value));
                }
            } else {
                {
                    proof {
                        let new = *self;
                        assert(before.child_contents(length as int) == child_before.contents@);
                        assert(new.child_contents(length as int) =~= before.child_contents(
                            length as int,
                        ));
                        assert forall|other: int|
                            0 <= other <= before.entries@.len() && other
                                != length as int implies #[trigger] new.child(other)
                            == before.child(other) by {
                            assert(taken_state.child(other) == before.child(other));
                        }
                        Node::lemma_replace_child(&new, &before, length as int, 0);
                    }
                }
            }
        } else {
            proof {
                Node::lemma_replace_child(&*self, &before, length as int, 0);
            }
        }
        let ghost emptied = *self;
        if self.entries.is_empty() {
            proof {
                emptied.lemma_empty();
            }
            return None;
        }
        let popped = pop_vector(&mut self.entries);
        match popped {
            Some(entry) => {
                let key = entry.key;
                let value = entry.value;
                self.last = entry.before;
                self.contents = Ghost(emptied.contents@.remove(key));
                proof {
                    let new = *self;
                    let removed_at = length - 1;
                    assert(emptied.key(removed_at as int) == key);
                    assert(emptied.child(length as int) is None);
                    assert forall|entry: int| 0 <= entry < removed_at implies (
                    #[trigger] new.entries@[entry]).key == emptied.entries@[entry].key
                        && new.entries@[entry].value == emptied.entries@[entry].value by {}
                    assert forall|other: int| 0 <= other < removed_at implies #[trigger] new.child(
                        other,
                    ) == emptied.child(other) by {}
                    assert(new.child(removed_at as int) == emptied.child(removed_at as int));
                    Node::lemma_remove_entry(&new, &emptied, removed_at as int, true);
                    emptied.lemma_largest_in_last_entry();
                    emptied.lemma_entry_in_contents_of_well_formed(removed_at as int);
                }
                Some((key, value))
            },
            None => {
                proof {
                    assert(false);
                }
                None
            },
        }
    }

    /// Takes the value under the key out, if any.
    fn remove(&mut self, key: u64) -> (removed: Option<Value>)
        requires
            old(self).is_well_formed(),
        ensures
            final(self).is_well_formed(),
            final(self).height == old(self).height,
            match removed {
                Some(value) => {
                    &&& old(self).contents@.contains_key(key)
                    &&& value == old(self).contents@[key]
                    &&& final(self).contents@ == old(self).contents@.remove(key)
                },
                None => !old(self).contents@.contains_key(key) && final(self).contents@ == old(
                    self,
                ).contents@,
            },
        decreases old(self).height@,
        no_unwind
    {
        let ghost before = *self;
        proof {
            reveal(Node::is_locally_well_formed);
            before.lemma_unfold();
        }
        match self.find(key) {
            Err(at) => {
                proof {
                    reveal(Node::is_locally_well_formed);
                    before.lemma_find(at as int, key);
                }
                let taken = self.take_child(at);
                let ghost taken_state = *self;
                match taken {
                    Some(mut child) => {
                        proof {
                            reveal(Node::is_locally_well_formed);
                            assert(before.child(at as int) == Some(child));
                        }
                        let removed = child.remove(key);
                        self.put_child(at, Some(child), Ghost(before.contents@.remove(key)));
                        proof {
                            reveal(Node::is_locally_well_formed);
                            let new = *self;
                            assert forall|inner: u64| #[trigger]
                                new.child_contents(at as int).contains_key(
                                    inner,
                                ) implies before.in_range(at as int, inner) by {
                                assert(before.child_contents(at as int).contains_key(inner));
                            }
                            assert forall|inner: u64| before.in_range(at as int, inner) implies (
                            #[trigger] new.contents@.contains_key(inner) == new.child_contents(
                                at as int,
                            ).contains_key(inner)) by {
                                before.lemma_find(at as int, inner);
                            }
                            assert forall|inner: u64|
                                before.in_range(at as int, inner) && #[trigger] new.child_contents(
                                    at as int,
                                ).contains_key(inner) implies new.contents@[inner]
                                == new.child_contents(at as int)[inner] by {
                                before.lemma_find(at as int, inner);
                            }
                            assert forall|other: int|
                                0 <= other <= before.entries@.len() && other
                                    != at as int implies #[trigger] new.child(other)
                                == before.child(other) by {
                                assert(taken_state.child(other) == before.child(other));
                            }
                            Node::lemma_replace_child(&new, &before, at as int, key);
                            if removed is None {
                                assert(new.contents@ =~= before.contents@);
                            }
                        }
                        self.merge_around(at);
                        removed
                    },
                    None => {
                        proof {
                            reveal(Node::is_locally_well_formed);
                            Node::lemma_replace_child(&*self, &before, at as int, key);
                        }
                        None
                    },
                }
            },
            Ok(at) => {
                proof {
                    reveal(Node::is_locally_well_formed);
                    before.lemma_entry_in_contents(at as int);
                }
                let taken = self.take_child(at);
                let ghost taken_state = *self;
                if let Some(mut child) = taken {
                    proof {
                        reveal(Node::is_locally_well_formed);
                        assert(before.child(at as int) == Some(child));
                    }
                    let ghost child_before = *child;
                    proof {
                        reveal(Node::is_locally_well_formed);
                        assert(before.child_contents(at as int) == child_before.contents@);
                    }
                    let largest = child.take_largest();
                    if let Some((largest_key, largest_value)) = largest {
                        {
                            self.put_child(
                                at,
                                Some(child),
                                Ghost(before.contents@.remove(largest_key)),
                            );
                            let ghost shrunk = *self;
                            proof {
                                reveal(Node::is_locally_well_formed);
                                assert(before.child_contents(at as int).contains_key(largest_key));
                                assert(before.in_range(at as int, largest_key));
                                assert forall|inner: u64| #[trigger]
                                    shrunk.child_contents(at as int).contains_key(
                                        inner,
                                    ) implies before.in_range(at as int, inner) by {
                                    assert(before.child_contents(at as int).contains_key(inner));
                                }
                                assert forall|inner: u64|
                                    before.in_range(at as int, inner) implies (
                                #[trigger] shrunk.contents@.contains_key(inner)
                                    == shrunk.child_contents(at as int).contains_key(inner)) by {
                                    before.lemma_find(at as int, inner);
                                }
                                assert forall|inner: u64|
                                    before.in_range(at as int, inner)
                                        && #[trigger] shrunk.child_contents(at as int).contains_key(
                                        inner,
                                    ) implies shrunk.contents@[inner] == shrunk.child_contents(
                                    at as int,
                                )[inner] by {
                                    before.lemma_find(at as int, inner);
                                }
                                assert forall|other: int|
                                    0 <= other <= before.entries@.len() && other
                                        != at as int implies #[trigger] shrunk.child(other)
                                    == before.child(other) by {
                                    assert(taken_state.child(other) == before.child(other));
                                }
                                Node::lemma_replace_child(&shrunk, &before, at as int, largest_key);
                            }
                            self.entries[at].key = largest_key;
                            let mut value = largest_value;
                            core::mem::swap(&mut self.entries[at].value, &mut value);
                            self.contents = Ghost(before.contents@.remove(key));
                            proof {
                                reveal(Node::is_locally_well_formed);
                                let new = *self;
                                assert(shrunk.key(at as int) == key);
                                assert forall|inner: u64| #[trigger]
                                    shrunk.child_contents(at as int).contains_key(
                                        inner,
                                    ) implies inner < largest_key by {
                                    assert(before.child_contents(at as int).contains_key(inner));
                                }
                                assert(new.contents@ =~= shrunk.contents@.remove(key).insert(
                                    largest_key,
                                    largest_value,
                                ));
                                assert forall|other: int|
                                    0 <= other <= new.entries@.len() implies #[trigger] new.child(
                                    other,
                                ) == shrunk.child(other) by {}
                                Node::lemma_rekey_entry(
                                    &new,
                                    &shrunk,
                                    at as int,
                                    largest_key,
                                    largest_value,
                                );
                            }
                            self.merge_around(at);
                            return Some(value);
                        }
                    } else {
                        proof {
                            reveal(Node::is_locally_well_formed);
                            let new = *self;
                            assert forall|inner: u64| before.in_range(at as int, inner) implies (
                            #[trigger] new.contents@.contains_key(inner) == new.child_contents(
                                at as int,
                            ).contains_key(inner)) by {
                                before.lemma_find(at as int, inner);
                            }
                            assert forall|other: int|
                                0 <= other <= before.entries@.len() && other
                                    != at as int implies #[trigger] new.child(other)
                                == before.child(other) by {
                                assert(taken_state.child(other) == before.child(other));
                            }
                            Node::lemma_replace_child(&new, &before, at as int, key);
                        }
                    }

                } else {
                    proof {
                        reveal(Node::is_locally_well_formed);
                        Node::lemma_replace_child(&*self, &before, at as int, key);
                    }
                }
                let ghost emptied = *self;
                let entry = remove_vector(&mut self.entries, at);
                self.contents = Ghost(before.contents@.remove(key));
                proof {
                    reveal(Node::is_locally_well_formed);
                    let new = *self;
                    assert(emptied.key(at as int) == key);
                    assert forall|other: int| 0 <= other < at implies #[trigger] new.child(other)
                        == emptied.child(other) by {}
                    assert forall|other: int|
                        at < other <= new.entries@.len() implies #[trigger] new.child(other)
                        == emptied.child(other + 1) by {}
                    assert(new.child(at as int) == emptied.child(at as int + 1));
                    Node::lemma_remove_entry(&new, &emptied, at as int, false);
                }
                Some(entry.value)
            },
        }
    }
}

/// Moves every entry of one vector to the end of the other, in order.
fn append_entries<Value>(into: &mut Vec<Entry<Value>>, from: &mut Vec<Entry<Value>>)
    requires
        wcontainers_standard_library_assumptions::vector_capacity(*old(into)) >= old(into)@.len()
            + old(from)@.len(),
    ensures
        final(into)@ == old(into)@ + old(from)@,
        final(from)@.len() == 0,
    no_unwind
{
    let ghost start = into@;
    let ghost whole = from@;
    let position = into.len();
    while !from.is_empty()
        invariant
            position == start.len(),
            from@.len() <= whole.len(),
            from@ == whole.subrange(0, from@.len() as int),
            into@ == start + whole.subrange(from@.len() as int, whole.len() as int),
            wcontainers_standard_library_assumptions::vector_capacity(*into) >= start.len()
                + whole.len(),
        decreases from@.len(),
    {
        if let Some(entry) = pop_vector(from) {
            insert_within_capacity_vector(into, position, entry);
        }
        proof {
            assert(from@ =~= whole.subrange(0, from@.len() as int));
            assert(into@ =~= start + whole.subrange(from@.len() as int, whole.len() as int));
        }
    }
    proof {
        assert(into@ =~= start + whole);
    }
}

/// Moves the entries past `kept` from the end of one vector to the empty other, in order.
fn move_upper_entries<Value>(
    from: &mut Vec<Entry<Value>>,
    into: &mut Vec<Entry<Value>>,
    kept: usize,
)
    requires
        kept <= old(from)@.len(),
        old(into)@.len() == 0,
        wcontainers_standard_library_assumptions::vector_capacity(*old(into)) >= old(from)@.len()
            - kept,
    ensures
        final(from)@ == old(from)@.subrange(0, kept as int),
        final(into)@ == old(from)@.subrange(kept as int, old(from)@.len() as int),
    no_unwind
{
    let ghost whole = from@;
    let ghost total = from@.len();
    while from.len() > kept
        invariant
            kept <= from@.len() <= total,
            total == whole.len(),
            from@ == whole.subrange(0, from@.len() as int),
            into@ == whole.subrange(from@.len() as int, total as int),
            wcontainers_standard_library_assumptions::vector_capacity(*into) >= total - kept,
        decreases from@.len(),
    {
        if let Some(entry) = pop_vector(from) {
            insert_within_capacity_vector(into, usize::MIN, entry);
        }
        proof {
            assert(from@ =~= whole.subrange(0, from@.len() as int));
            assert(into@ =~= whole.subrange(from@.len() as int, total as int));
        }
    }
}

/// Values under `u64` keys in a B-tree, with the behavior vstd states for `BTreeMap` and an insert that can fail.
pub(crate) struct BTreeMap<Value> {
    root: Node<Value>,
}

impl<Value> View for BTreeMap<Value> {
    type V = Map<u64, Value>;

    closed spec fn view(&self) -> Map<u64, Value> {
        self.root.contents@
    }
}

impl<Value> BTreeMap<Value> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        self.root.is_well_formed()
    }

    pub(crate) fn new() -> (made: Self)
        ensures
            made@ == Map::<u64, Value>::empty(),
        no_unwind
    {
        BTreeMap { root: Node::new(Ghost(0nat)) }
    }

    pub(crate) fn get(&self, key: &u64) -> (value: Option<&Value>)
        ensures
            match value {
                Some(value) => self@.contains_key(*key) && self@[*key] == *value,
                None => !self@.contains_key(*key),
            },
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        self.root.get(*key)
    }

    /// Finds the entry with the greatest key that is at most `key`.
    pub(crate) fn last_at_most(&self, key: &u64) -> (found: Option<(u64, &Value)>)
        ensures
            match found {
                Some((found_key, value)) => {
                    &&& self@.contains_key(found_key)
                    &&& self@[found_key] == *value
                    &&& found_key <= *key
                    &&& forall|other: u64| #[trigger]
                        self@.contains_key(other) && other <= *key ==> other <= found_key
                },
                None => forall|other: u64| #[trigger] self@.contains_key(other) ==> other > *key,
            },
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        self.root.last_at_most(*key)
    }

    // VERUS: no mutable borrow of a field of a type with a type invariant, so the root is taken out and put back.
    fn take_root(&mut self) -> (root: Node<Value>)
        ensures
            root.is_well_formed(),
            root.contents@ == old(self)@,
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut taken = BTreeMap::new();
        core::mem::swap(self, &mut taken);
        proof {
            use_type_invariant(&taken);
        }
        taken.root
    }

    /// Puts the value under the key, giving back the value it replaced, or gives the value back when memory runs out.
    pub(crate) fn insert(&mut self, key: u64, value: Value) -> (inserted: Result<Option<Value>, Value>)
        ensures
            match inserted {
                Ok(Some(previous)) => {
                    &&& old(self)@.contains_key(key)
                    &&& previous == old(self)@[key]
                    &&& final(self)@ == old(self)@.insert(key, value)
                },
                Ok(None) => !old(self)@.contains_key(key) && final(self)@ == old(self)@.insert(
                    key,
                    value,
                ),
                Err(returned) => returned == value && final(self)@ == old(self)@,
            },
        no_unwind
    {
        let mut root = self.take_root();
        if root.entries.len() >= ENTRIES_PER_NODE {
            let ghost full = root;
            let height = Ghost(root.height@ + 1);
            let mut below = Node::new(height);
            core::mem::swap(&mut root, &mut below);
            match try_new_box(below) {
                Ok(boxed) => {
                    root.contents = Ghost(full.contents@);
                    root.last = Some(boxed);
                    proof {
                        reveal(Node::is_locally_well_formed);
                        reveal(Node::is_sorted);
                        full.lemma_unfold();
                        assert(root.child_contents(0) == full.contents@);
                        assert forall|inner: u64| #[trigger]
                            root.contents@.contains_key(inner) implies root.has_entry_key(inner)
                            || root.has_child_key(inner) by {
                            assert(root.child_contents(0).contains_key(inner));
                        }
                        assert forall|at: int|
                            0 <= at <= root.entries@.len() implies match #[trigger] root.child(at) {
                            Some(child) => child.height@ < root.height@ && child.is_well_formed(),
                            None => true,
                        } by {}
                        root.lemma_fold();
                    }
                },
                Err((_, below)) => {
                    *self = BTreeMap { root: below };
                    return Err(value);
                },
            }
        }
        let inserted = root.insert(key, value);
        *self = BTreeMap { root };
        inserted
    }

    /// Takes the value under the key out, if any.
    pub(crate) fn remove(&mut self, key: &u64) -> (removed: Option<Value>)
        ensures
            match removed {
                Some(value) => {
                    &&& old(self)@.contains_key(*key)
                    &&& value == old(self)@[*key]
                    &&& final(self)@ == old(self)@.remove(*key)
                },
                None => !old(self)@.contains_key(*key) && final(self)@ == old(self)@,
            },
        no_unwind
    {
        let mut root = self.take_root();
        let removed = root.remove(*key);
        if root.entries.is_empty() {
            let ghost emptied = root;
            if let Some(below) = root.last.take() {
                proof {
                    emptied.lemma_only_child();
                }
                root = *below;
            }
        }
        *self = BTreeMap { root };
        removed
    }
}

} // verus!
