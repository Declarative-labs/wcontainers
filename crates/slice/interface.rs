#![no_std]

use core::ops::Range;
use vstd::prelude::*;

verus! {

/// A view of items of a value that lie in a range.
pub struct Slice<Inner>(pub Inner, pub Range<u64>);

} // verus!
