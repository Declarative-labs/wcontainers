#![no_std]

use vstd::prelude::*;

verus! {

/// Bytes of any length that can be borrowed as a slice, which is what `AsRef<[u8]>` is.
// VERUS: no support for `AsRef<[u8]>`, so this trait stands in for it.
pub trait ByteSliceRef: View<V = Seq<u8>> {
    fn as_ref(&self) -> (bytes: &[u8])
        ensures
            bytes@ == self@,
        no_unwind
    ;
}

} // verus!
