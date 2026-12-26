use vstd::prelude::*;

use crate::InfallibleIterator;

verus! {

/// Gives the item of the option, if it has one.
impl<Item> InfallibleIterator for Option<Item> {
    type Item = Item;

    #[verifier::prophetic]
    open spec fn remaining(&self) -> Seq<Item> {
        match self {
            Some(item) => seq![*item],
            None => Seq::empty(),
        }
    }

    open spec fn maximum_remaining_count(&self) -> nat {
        match self {
            Some(_) => 1,
            None => 0,
        }
    }

    fn next(&mut self) -> Option<Item> {
        let next = self.take();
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
    use crate::InfallibleIterator;

    #[test]
    fn an_option_gives_its_item_once() {
        let mut option = Some(u8::MAX);
        assert_eq!(option.next(), Some(u8::MAX));
        assert_eq!(option.next(), None);
    }
}
