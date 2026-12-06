//! A vector of keyed entries read as a map: the last entry under a key wins, and keys are kept unique.
use vstd::prelude::*;

verus! {

pub open spec fn keys_unique<X>(entries: Seq<(u64, X)>) -> bool {
    forall|first: int, second: int|
        0 <= first < entries.len() && 0 <= second < entries.len() && first != second
            ==> #[trigger] entries[first].0 != #[trigger] entries[second].0
}

pub open spec fn view_of<X>(entries: Seq<(u64, X)>) -> Map<u64, X>
    decreases entries.len(),
{
    if entries.len() == 0 {
        Map::empty()
    } else {
        view_of(entries.drop_last()).insert(entries.last().0, entries.last().1)
    }
}

pub proof fn lemma_view_contains<X>(entries: Seq<(u64, X)>, key: u64)
    ensures
        view_of(entries).contains_key(key) <==> exists|index: int|
            0 <= index < entries.len() && #[trigger] entries[index].0 == key,
    decreases entries.len(),
{
    if entries.len() > 0 {
        let rest = entries.drop_last();
        lemma_view_contains(rest, key);
        if view_of(entries).contains_key(key) {
            if key != entries.last().0 {
                let index = choose|index: int|
                    0 <= index < rest.len() && #[trigger] rest[index].0 == key;
                assert(entries[index].0 == key);
            } else {
                assert(entries[entries.len() - 1].0 == key);
            }
        }
        if exists|index: int| 0 <= index < entries.len() && #[trigger] entries[index].0 == key {
            let index = choose|index: int|
                0 <= index < entries.len() && #[trigger] entries[index].0 == key;
            if index < entries.len() - 1 {
                assert(rest[index].0 == key);
            }
        }
    }
}

pub proof fn lemma_view_index<X>(entries: Seq<(u64, X)>, index: int)
    requires
        keys_unique(entries),
        0 <= index < entries.len(),
    ensures
        view_of(entries).contains_key(entries[index].0),
        view_of(entries)[entries[index].0] == entries[index].1,
    decreases entries.len(),
{
    let rest = entries.drop_last();
    if index < entries.len() - 1 {
        assert(keys_unique(rest)) by {
            assert forall|first: int, second: int|
                0 <= first < rest.len() && 0 <= second < rest.len() && first
                    != second implies #[trigger] rest[first].0 != #[trigger] rest[second].0 by {
                assert(rest[first] == entries[first]);
                assert(rest[second] == entries[second]);
            }
        }
        lemma_view_index(rest, index);
        assert(rest[index] == entries[index]);
        assert(entries[entries.len() - 1].0 != entries[index].0);
    }
}

pub proof fn lemma_view_push<X>(entries: Seq<(u64, X)>, entry: (u64, X))
    ensures
        view_of(entries.push(entry)) == view_of(entries).insert(entry.0, entry.1),
{
    assert(entries.push(entry).drop_last() =~= entries);
}

pub proof fn lemma_push_keeps_unique<X>(entries: Seq<(u64, X)>, entry: (u64, X))
    requires
        keys_unique(entries),
        !view_of(entries).contains_key(entry.0),
    ensures
        keys_unique(entries.push(entry)),
{
    let pushed = entries.push(entry);
    assert forall|first: int, second: int|
        0 <= first < pushed.len() && 0 <= second < pushed.len() && first
            != second implies #[trigger] pushed[first].0 != #[trigger] pushed[second].0 by {
        if first < entries.len() && second < entries.len() {
            assert(pushed[first] == entries[first]);
            assert(pushed[second] == entries[second]);
        } else if first < entries.len() {
            assert(pushed[first] == entries[first]);
            lemma_view_contains(entries, entry.0);
            if pushed[first].0 == entry.0 {
                assert(entries[first].0 == entry.0);
            }
        } else {
            assert(pushed[second] == entries[second]);
            lemma_view_contains(entries, entry.0);
            if pushed[second].0 == entry.0 {
                assert(entries[second].0 == entry.0);
            }
        }
    }
}

pub proof fn lemma_view_remove<X>(entries: Seq<(u64, X)>, index: int)
    requires
        keys_unique(entries),
        0 <= index < entries.len(),
    ensures
        view_of(entries.remove(index)) == view_of(entries).remove(entries[index].0),
        keys_unique(entries.remove(index)),
    decreases entries.len(),
{
    let removed = entries.remove(index);
    assert(keys_unique(removed)) by {
        assert forall|first: int, second: int|
            0 <= first < removed.len() && 0 <= second < removed.len() && first
                != second implies #[trigger] removed[first].0 != #[trigger] removed[second].0 by {
            let a = if first < index {
                first
            } else {
                first + 1
            };
            let b = if second < index {
                second
            } else {
                second + 1
            };
            assert(removed[first] == entries[a]);
            assert(removed[second] == entries[b]);
        }
    }
    let rest = entries.drop_last();
    assert(keys_unique(rest)) by {
        assert forall|first: int, second: int|
            0 <= first < rest.len() && 0 <= second < rest.len() && first
                != second implies #[trigger] rest[first].0 != #[trigger] rest[second].0 by {
            assert(rest[first] == entries[first]);
            assert(rest[second] == entries[second]);
        }
    }
    if index == entries.len() - 1 {
        assert(removed =~= rest);
        lemma_view_contains(rest, entries[index].0);
        assert forall|other: int| 0 <= other < rest.len() implies #[trigger] rest[other].0
            != entries[index].0 by {
            assert(rest[other] == entries[other]);
        }
        assert(view_of(entries).remove(entries[index].0) =~= view_of(rest));
    } else {
        lemma_view_remove(rest, index);
        assert(rest.remove(index) =~= removed.drop_last());
        assert(removed.last() == entries.last());
        assert(entries[entries.len() - 1].0 != entries[index].0);
        assert(rest[index] == entries[index]);
        assert(view_of(removed) =~= view_of(entries).remove(entries[index].0));
    }
}

} // verus!
verus! {

/// Finds the entry under a key.
pub fn find_key<X>(entries: &alloc::vec::Vec<(u64, X)>, key: u64) -> (found: Option<usize>)
    ensures
        match found {
            Some(index) => index < entries@.len() && entries@[index as int].0 == key,
            None => forall|index: int|
                0 <= index < entries@.len() ==> #[trigger] entries@[index].0 != key,
        },
{
    let mut index: usize = 0;
    while index < entries.len()
        invariant
            index <= entries@.len(),
            forall|earlier: int| 0 <= earlier < index ==> #[trigger] entries@[earlier].0 != key,
        decreases entries@.len() - index,
    {
        if entries[index].0 == key {
            return Some(index);
        }
        index += 1;
    }
    None
}

pub proof fn lemma_view_update<X>(entries: Seq<(u64, X)>, index: int, value: X)
    requires
        keys_unique(entries),
        0 <= index < entries.len(),
    ensures
        view_of(entries.update(index, (entries[index].0, value))) == view_of(entries).insert(
            entries[index].0,
            value,
        ),
        keys_unique(entries.update(index, (entries[index].0, value))),
    decreases entries.len(),
{
    let updated = entries.update(index, (entries[index].0, value));
    assert(keys_unique(updated)) by {
        assert forall|first: int, second: int|
            0 <= first < updated.len() && 0 <= second < updated.len() && first
                != second implies #[trigger] updated[first].0 != #[trigger] updated[second].0 by {
            assert(updated[first].0 == entries[first].0);
            assert(updated[second].0 == entries[second].0);
        }
    }
    let rest = entries.drop_last();
    assert(keys_unique(rest)) by {
        assert forall|first: int, second: int|
            0 <= first < rest.len() && 0 <= second < rest.len() && first
                != second implies #[trigger] rest[first].0 != #[trigger] rest[second].0 by {
            assert(rest[first] == entries[first]);
            assert(rest[second] == entries[second]);
        }
    }
    if index == entries.len() - 1 {
        assert(updated.drop_last() =~= rest);
        assert(view_of(updated) =~= view_of(entries).insert(entries[index].0, value));
    } else {
        lemma_view_update(rest, index, value);
        assert(updated.drop_last() =~= rest.update(index, (entries[index].0, value)));
        assert(entries[entries.len() - 1].0 != entries[index].0);
        assert(view_of(updated) =~= view_of(entries).insert(entries[index].0, value));
    }
}

} // verus!
