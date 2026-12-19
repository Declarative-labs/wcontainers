use alloc::collections::TryReserveError;
use alloc::vec::Vec;

use vstd::prelude::*;
use wcontainers_standard_library_assumptions::try_push_vector;

use crate::Sink;

verus! {

/// Appends each item to the vector.
impl<Item> Sink<Item> for Vec<Item> {
    /// The vector's failure to grow by the item.
    type Error = TryReserveError;

    open spec fn received(&self) -> Seq<Item> {
        self@
    }

    open spec fn capacity(&self) -> Option<nat> {
        Some(usize::MAX as nat)
    }

    fn receive(&mut self, item: Item) -> Result<(), TryReserveError> {
        match try_push_vector(self, item) {
            Ok(()) => {
                proof {
                    // A vector's length is a `usize`, so the length before the push was below the largest one.
                    assert(self@.len() == self.len());
                }
                Ok(())
            },
            Err((error, _)) => Err(error),
        }
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vector_grows_by_the_item_after_what_it_held() {
        let held = b"held bytes";
        let mut vector = held.to_vec();
        assert_eq!(vector.receive(u8::MAX), Ok(()));
        assert_eq!(vector, [held.as_slice(), &[u8::MAX]].concat());
    }
}
