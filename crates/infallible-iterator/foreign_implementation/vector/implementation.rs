use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_standard_library_assumptions::pop_vector;

use crate::InfallibleIterator;

verus! {

/// Gives the items of the vector, from the last to the first.
impl<Item> InfallibleIterator for Vec<Item> {
    type Item = Item;

    #[verifier::prophetic]
    open spec fn remaining(&self) -> Seq<Item> {
        self@.reverse()
    }

    open spec fn maximum_remaining_count(&self) -> nat {
        self@.len()
    }

    fn next(&mut self) -> Option<Item> {
        let next = pop_vector(self);
        proof {
            if next is Some {
                assert(self.remaining() =~= old(self).remaining().drop_first());
            }
        }
        next
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use alloc::vec;

    use crate::InfallibleIterator;

    #[test]
    fn a_vector_gives_its_items_from_the_last_to_the_first() {
        let mut vector = vec![u8::MIN, u8::MAX];
        assert_eq!(vector.next(), Some(u8::MAX));
        assert_eq!(vector.next(), Some(u8::MIN));
        assert_eq!(vector.next(), None);
    }
}
