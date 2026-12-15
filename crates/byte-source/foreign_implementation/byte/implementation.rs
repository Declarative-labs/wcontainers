use vstd::prelude::*;

use crate::ByteExpectation;

verus! {

/// A byte expects exactly itself.
impl ByteExpectation for u8 {
    open spec fn is_met_by(&self, byte: u8) -> bool {
        *self == byte
    }
}

} // verus!
