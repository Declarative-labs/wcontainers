#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "slice/implementation.rs"]
    mod slice;
    #[path = "unit/implementation.rs"]
    mod unit;
    #[path = "vector/implementation.rs"]
    mod vector;
}

use thiserror::Error;
use vstd::prelude::*;

verus! {

/// A zero cost receiver of items, which its caller hands over in sequence.
pub trait Sink<Item> {
    type Error;

    /// Every item this sink has received, in order.
    spec fn received(&self) -> Seq<Item>;

    /// The number of items that the sink can receive in total, if it has a limit.
    spec fn capacity(&self) -> Option<nat>;

    fn receive(&mut self, item: Item) -> (received: Result<(), Self::Error>)
        ensures
            match received {
                Ok(()) => {
                    &&& final(self).received() == old(self).received().push(item)
                    &&& old(self).capacity() matches Some(capacity) ==> old(self).received().len()
                        < capacity
                },
                Err(_) => final(self).received() == old(self).received(),
            },
            final(self).capacity() == old(self).capacity(),
        no_unwind
    ;
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum BoundedSinkError<Error> {
    #[error("the sink takes no more bytes")]
    Closed,
    #[error("the sink can take no bytes now")]
    Full,
    #[error(transparent)]
    Failed(Error),
}

} // verus!
