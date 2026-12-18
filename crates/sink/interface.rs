#![no_std]

use vstd::prelude::*;

verus! {

/// A zero cost receiver of items, which its caller hands over in sequence.
pub trait Sink<Item> {
    type Error;

    /// Every item this sink has received, in order.
    spec fn received(&self) -> Seq<Item>;

    fn receive(&mut self, item: Item) -> (received: Result<(), Self::Error>)
        ensures
            match received {
                Ok(()) => final(self).received() == old(self).received().push(item),
                Err(_) => final(self).received() == old(self).received(),
            },
        no_unwind
    ;
}

} // verus!
