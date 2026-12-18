use core::convert::Infallible;

use vstd::prelude::*;

use crate::{BoundedSinkError, Sink};

verus! {

/// Refuses every item, as a sink that is closed from the start.
impl<Item> Sink<Item> for () {
    type Error = BoundedSinkError<Infallible>;

    open spec fn received(&self) -> Seq<Item> {
        Seq::empty()
    }

    open spec fn capacity(&self) -> Option<nat> {
        Some(0)
    }

    fn receive(&mut self, _item: Item) -> Result<(), BoundedSinkError<Infallible>> {
        Err(BoundedSinkError::Closed)
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_sink_is_closed() {
        assert_eq!(().receive(u8::MAX), Err(BoundedSinkError::Closed));
    }
}
