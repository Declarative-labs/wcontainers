#![no_std]

use vstd::prelude::*;

verus! {

// VERUS: `PartialEq::eq` of the standard library cannot say `no_unwind`, so this trait has an `eq` that does.
pub trait InfalliblePartialEq: Sized {
    spec fn eq_spec(&self, other: &Self) -> bool;

    fn eq(&self, other: &Self) -> (equal: bool)
        ensures
            equal == self.eq_spec(other),
        no_unwind
    ;
}

} // verus!
