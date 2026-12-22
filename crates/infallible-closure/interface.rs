#![no_std]

use vstd::prelude::*;

verus! {

// VERUS: `FnOnce::call_once` of the standard library cannot say `no_unwind`, so this trait has a `call` that does.
pub trait InfallibleClosure<Arguments>: Sized {
    type Output;

    spec fn requires(self, arguments: Arguments) -> bool;

    #[verifier::prophetic]
    spec fn ensures(self, arguments: Arguments, output: Self::Output) -> bool;

    fn call(self, arguments: Arguments) -> (output: Self::Output)
        requires
            self.requires(arguments),
        ensures
            self.ensures(arguments, output),
        no_unwind
    ;
}

} // verus!
