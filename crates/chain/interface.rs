#![no_std]

use vstd::prelude::*;

verus! {

pub struct Chain<First, Second>(pub First, pub Second);

} // verus!
