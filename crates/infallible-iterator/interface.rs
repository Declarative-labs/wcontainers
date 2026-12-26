#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "option/implementation.rs"]
    mod option;
    #[path = "vector/implementation.rs"]
    mod vector;
}

use vstd::prelude::*;

verus! {

// VERUS: `Iterator::next` of the standard library cannot say `no_unwind`, so this trait has a `next` that does.
pub trait InfallibleIterator {
    type Item;

    /// The items that the iterator will still produce, in order.
    #[verifier::prophetic]
    spec fn remaining(&self) -> Seq<Self::Item>;

    /// The most items that the iterator may still produce.
    // VERUS: no prophetic value in a `decreases` clause, so a loop over the iterator names this number there.
    spec fn maximum_remaining_count(&self) -> nat;

    fn next(&mut self) -> (next: Option<Self::Item>)
        ensures
            match next {
                Some(item) => {
                    &&& old(self).remaining().len() > 0
                    &&& item == old(self).remaining().first()
                    &&& final(self).remaining() == old(self).remaining().drop_first()
                    &&& final(self).maximum_remaining_count() < old(self).maximum_remaining_count()
                },
                None => {
                    &&& old(self).remaining().len() == 0
                    &&& final(self).remaining().len() == 0
                },
            },
        no_unwind
    ;
}

} // verus!
