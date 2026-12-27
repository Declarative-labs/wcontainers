//! The drop of a value in a function that never unwinds.
use vstd::prelude::*;

verus! {

/// Drops the value.
// VERUS: no clause can say that the drop of a `dyn` or an associated type never unwinds, so such a value is dropped as one of a type parameter.
pub(crate) fn drop_value<T>(value: T)
    no_unwind
{
    let _ = value;
}

/// Puts the value in the place, and drops the one that was there.
pub(crate) fn set_value<T>(place: &mut T, value: T)
    ensures
        *final(place) == value,
    no_unwind
{
    *place = value;
}

} // verus!
