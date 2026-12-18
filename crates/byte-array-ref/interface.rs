#![no_std]

use vstd::prelude::*;

verus! {

/// A fixed-size array of bytes that can be borrowed as a slice, which is what `AsRef<[u8]>` is for an array.
// VERUS: no support for `AsRef<[u8]>` and no slice constant in a trait, so this trait stands in for it, for arrays only.
pub trait ByteArrayRef: View<V = Seq<u8>> + sealed::Sealed {
    fn as_ref(&self) -> (bytes: &[u8])
        ensures
            bytes@ == self@,
        no_unwind
    ;
}

impl<const LENGTH: usize> ByteArrayRef for [u8; LENGTH] {
    fn as_ref(&self) -> (bytes: &[u8]) {
        <[u8; LENGTH]>::as_slice(self)
    }
}

mod sealed {
    pub trait Sealed {

    }

    impl<const LENGTH: usize> Sealed for [u8; LENGTH] {

    }

}

} // verus!
