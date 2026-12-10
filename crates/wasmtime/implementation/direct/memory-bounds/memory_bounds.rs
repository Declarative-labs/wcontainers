//! The direct crate's memory bounds: what one reserves, how it grows, which host memory it fits, which bytes it takes.
//!
//! Also the slot a host memory is lent through: when its value is taken, and whether it was.
#![no_std]

use vstd::prelude::*;

verus! {

/// A place a growing memory's bytes are in once it grows, and its `size` after: the bytes opened from its start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryGrowth {
    /// Its own reservation, which already holds the new size.
    InPlace { size: usize },
    /// A fresh reservation of `capacity` bytes, into which the memory's first `copied` bytes move.
    Moved { capacity: usize, copied: usize, size: usize },
}

impl MemoryGrowth {
    /// The memory's size after the growth.
    pub open spec fn size_after(self) -> usize {
        match self {
            MemoryGrowth::InPlace { size } => size,
            MemoryGrowth::Moved { size, .. } => size,
        }
    }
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

/// Returns the bytes a reservation of `length` bytes and a guard of `guard` maps: both, and one `host_page` at least.
///
/// A host page is `host_page` bytes. None when the length and the guard together pass the address space.
pub fn reserved_bytes(length: usize, guard: usize, host_page: usize) -> (reserved: Option<usize>)
    ensures
        reserved is Some <==> length + guard <= usize::MAX,
        reserved matches Some(bytes) ==> length + guard <= bytes && host_page <= bytes && (bytes
            == length + guard || bytes == host_page),
{
    if length > usize::MAX - guard {
        return None;
    }
    Some((length + guard).max(host_page))
}

/// Returns whether `size` bytes fit a reservation of `length` bytes.
pub fn fits_reservation(size: usize, length: usize) -> (fits: bool)
    ensures
        fits <==> size <= length,
{
    size <= length
}

/// Returns how a memory of `size` bytes reserving `length` grows to `new_size`; none past its `maximum`.
///
/// A move copies the bytes it has, never more than the new size.
pub fn memory_growth(
    length: usize,
    maximum: Option<usize>,
    size: usize,
    new_size: usize,
) -> (growth: Option<MemoryGrowth>)
    ensures
        growth is None <==> (maximum matches Some(most) && new_size > most),
        growth matches Some(grown) ==> grown.size_after() == new_size,
        (growth matches Some(MemoryGrowth::InPlace { .. })) <==> (growth is Some && new_size
            <= length),
        growth matches Some(MemoryGrowth::Moved { capacity, copied, .. }) ==> (new_size <= capacity
            && least_moved_capacity(length, maximum) <= capacity && (capacity == new_size
            || capacity == least_moved_capacity(length, maximum)) && copied <= new_size && (size
            <= new_size ==> copied == size)),
{
    let most = maximum.unwrap_or(usize::MAX);
    if new_size > most {
        None
    } else if new_size <= length {
        Some(MemoryGrowth::InPlace { size: new_size })
    } else {
        let least = length.saturating_add(length).min(most);
        Some(
            MemoryGrowth::Moved {
                capacity: new_size.max(least),
                copied: size.min(new_size),
                size: new_size,
            },
        )
    }
}

/// Returns the bytes a memory of its own reserves when made: the reservation asked, or its minimum when that is more.
pub fn own_memory_capacity(minimum: usize, reserved: Option<usize>) -> (capacity: usize)
    ensures
        minimum <= capacity,
        reserved matches Some(asked) ==> asked <= capacity,
        capacity == minimum || reserved == Some(capacity),
{
    let asked = match reserved {
        Some(asked) => asked,
        None => minimum,
    };
    asked.max(minimum)
}

/// Returns whether a memory wasmtime asked for fits a host memory of `length` bytes with a guard of `host_guard`.
///
/// It fits when its `maximum`, its `reserved` bytes and its `guard` are each inside the host memory's; one with no maximum
/// never does.
pub fn fits_host_memory(
    maximum: Option<usize>,
    reserved: Option<usize>,
    guard: usize,
    length: usize,
    host_guard: usize,
) -> (fits: bool)
    ensures
        fits <==> (maximum matches Some(most) && most <= length && (reserved matches Some(asked)
            ==> asked <= length) && guard <= host_guard),
{
    let maximum_fits = match maximum {
        Some(most) => most <= length,
        None => false,
    };
    let reserved_fits = match reserved {
        Some(asked) => asked <= length,
        None => true,
    };
    maximum_fits && reserved_fits && guard <= host_guard
}

/// Returns the start and the length of the offsets from `start` to `end` of `length` bytes.
///
/// None for offsets past the length or that end before they start.
pub fn offsets_inside(start: u64, end: u64, length: usize) -> (range: Option<(usize, usize)>)
    ensures
        range is Some <==> start <= end <= length,
        range matches Some((at, count)) ==> at == start && count == end - start,
{
    if start > end || end > length as u64 {
        return None;
    }
    Some((start as usize, (end - start) as usize))
}

/// Returns the start and the count of the `wanted` bytes from `offset` that lie inside `length` bytes.
pub fn bytes_inside(length: u64, offset: u64, wanted: usize) -> (inside: (u64, usize))
    ensures
        offset <= length ==> inside.0 == offset,
        offset > length ==> inside.0 == length,
        inside.1 <= wanted,
        inside.0 + inside.1 <= length,
        inside.1 == wanted || inside.0 + inside.1 == length,
{
    let at = offset.min(length);
    (at, (length - at).min(wanted as u64) as usize)
}

/// Returns whether `bytes` is a whole number of pages of `page` bytes; with pages of no bytes, only no bytes is.
pub fn whole_pages(bytes: u64, page: u64) -> (whole: bool)
    ensures
        whole <==> if page == u64::MIN {
            bytes == u64::MIN
        } else {
            bytes % page == u64::MIN
        },
{
    match bytes.checked_rem(page) {
        Some(left) => left == u64::MIN,
        None => bytes == u64::MIN,
    }
}

/// Returns whether a file of `size` bytes holds the `length` bytes from `offset`.
pub fn file_holds(size: u64, offset: u64, length: usize) -> (holds: bool)
    ensures
        holds <==> offset + length <= size,
{
    match offset.checked_add(length as u64) {
        Some(end) => end <= size,
        None => false,
    }
}

/// Returns the value the slot holds when `is_match`, leaving it empty; otherwise none, leaving the slot as it was.
pub fn take_matching<T>(slot: &mut Option<T>, is_match: bool) -> (taken: Option<T>)
    ensures
        is_match ==> taken == *old(slot) && *final(slot) is None,
        !is_match ==> taken is None && *final(slot) == *old(slot),
{
    if is_match {
        slot.take()
    } else {
        None
    }
}

/// Returns whether the slot is empty: what it held was taken.
pub fn emptied<T>(slot: &Option<T>) -> (empty: bool)
    ensures
        empty <==> *slot is None,
{
    slot.is_none()
}

} // verus!
