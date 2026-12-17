#![no_std]

use vstd::prelude::*;

verus! {

// VERUS: `Iterator::next` of the standard library cannot say `no_unwind`, so this trait has a `next` that does.
pub trait InfallibleIterator {
    type Item;

    /// The items that the iterator will still produce, in order.
    #[verifier::prophetic]
    spec fn remaining(&self) -> Seq<Self::Item>;

    fn next(&mut self) -> (next: Option<Self::Item>)
        ensures
            match next {
                Some(item) => {
                    &&& old(self).remaining().len() > 0
                    &&& item == old(self).remaining().first()
                    &&& final(self).remaining() == old(self).remaining().drop_first()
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
