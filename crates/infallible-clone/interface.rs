#![no_std]

use vstd::prelude::*;

verus! {

// VERUS: `Clone::clone` of the standard library cannot say `no_unwind`, so this trait has a `clone` that does.
pub trait InfallibleClone: Sized {
    fn clone(&self) -> (copy: Self)
        ensures
            copy == *self,
        no_unwind
    ;
}

} // verus!
