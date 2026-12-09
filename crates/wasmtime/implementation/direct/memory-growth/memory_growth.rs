//! The rule by which a memory wasmtime asked for grows in place, moves to a fresh reservation, or is refused.
#![no_std]

use vstd::prelude::*;

verus! {

/// A place a growing memory's bytes are in once it grows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryGrowth {
    /// Its own reservation, which already holds the new size.
    InPlace,
    /// A fresh reservation of `capacity` bytes, into which the memory moves.
    Moved { capacity: usize },
}

/// Returns the least capacity a move reserves: twice the reservation's length, inside the maximum.
pub open spec fn least_moved_capacity(length: usize, maximum: Option<usize>) -> int {
    let doubled = length + length;
    let most = match maximum {
        Some(most) => most as int,
        None => usize::MAX as int,
    };
    if doubled < most {
        doubled
    } else {
        most
    }
}

/// Returns where a memory reserving `length` bytes, of at most `maximum`, grows to `new_size`; none past the maximum.
pub fn memory_growth(length: usize, maximum: Option<usize>, new_size: usize) -> (growth: Option<
    MemoryGrowth,
>)
    ensures
        growth is None <==> (maximum matches Some(most) && new_size > most),
        (growth == Some(MemoryGrowth::InPlace)) <==> (growth is Some && new_size <= length),
        growth matches Some(MemoryGrowth::Moved { capacity }) ==> (new_size <= capacity
            && least_moved_capacity(length, maximum) <= capacity && (capacity == new_size
            || capacity == least_moved_capacity(length, maximum))),
{
    let most = maximum.unwrap_or(usize::MAX);
    if new_size > most {
        None
    } else if new_size <= length {
        Some(MemoryGrowth::InPlace)
    } else {
        let least = length.saturating_add(length).min(most);
        Some(MemoryGrowth::Moved { capacity: new_size.max(least) })
    }
}

} // verus!
