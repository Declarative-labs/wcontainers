//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The (heap, index) descriptor line's rules: a CPU descriptor handle (`D3D12_CPU_DESCRIPTOR_HANDLE.ptr`, an address the
//! system writes descriptors at) crosses only as a heap the call holds and an index into it.
//!
//! - The calling glue turns (heap, index) into the system's address: the heap's start plus the index times the device's
//!   increment for the heap's type, only for an index below the heap's count, so that no address past the heap reaches the
//!   system (a list is passed as an array of such addresses, never as a range).
//! - The serving glue hands the C side addresses of its own, never the implementation's: each heap it serves gets a span
//!   of its own, numbered as heaps cross, and its descriptors are `SERVED_INCREMENT` bytes apart; an address the C side
//!   passes back is decoded to (heap number, index) or refused. The increment is the glue's, not the implementation's:
//!   an implementation answering 0, or one past the span, would make every address decode to one descriptor, or none.
//!
//! Pure functions of numbers: no object is reached here.

/// The bytes between two descriptors of a heap the serving glue serves, which it answers for every heap type.
pub(crate) const SERVED_INCREMENT: u32 = 32;

/// Where the serving glue's first heap starts: far above zero, so that a null or small number is no descriptor.
const SERVED_BASE: u64 = 1 << 44;

/// The bytes of address each served heap spans: room for `SERVED_MOST` descriptors.
const HEAP_SPAN: u64 = 1 << 32;

/// The most descriptors a heap the serving glue serves may hold: its span's room.
pub(crate) const SERVED_MOST: u32 = (HEAP_SPAN / SERVED_INCREMENT as u64) as u32;

/// The system's address of descriptor `index` of a heap whose descriptors start at `start`, `increment` bytes apart,
/// `count` of them; none for an index at or past the count, an increment of zero, or an address past the largest.
pub(crate) fn system_address(
    start: usize,
    increment: u32,
    count: u32,
    index: u32,
) -> Option<usize> {
    if index >= count || increment == 0 {
        return None;
    }
    let index = usize::try_from(index).ok()?;
    let offset = index.checked_mul(usize::try_from(increment).ok()?)?;
    start.checked_add(offset)
}

/// The start the serving glue answers for the heap it numbered `number`; none past the largest address.
pub(crate) fn served_start(number: u32) -> Option<usize> {
    // A u32 times 2^32 is below 2^64: only the addition of the base can pass the largest address.
    let start = SERVED_BASE.checked_add(u64::from(number) * HEAP_SPAN)?;
    usize::try_from(start).ok()
}

/// Where a served heap's GPU descriptors are from its CPU ones: half an increment on, between two CPU descriptors, so that
/// neither kind of handle decodes as the other.
const SERVED_GPU_OFFSET: usize = SERVED_INCREMENT as usize / 2;

/// The GPU start the serving glue answers for the heap it numbered `number`: its CPU start plus `SERVED_GPU_OFFSET`.
pub(crate) fn served_gpu_start(number: u32) -> Option<u64> {
    // A served start is at most 2^64 - 2^32: the offset never passes the largest address.
    u64::try_from(served_start(number)? + SERVED_GPU_OFFSET).ok()
}

/// Decodes a GPU descriptor handle's address the C side passes, as `served_descriptor` a CPU one, `SERVED_GPU_OFFSET` on.
pub(crate) fn served_gpu_descriptor(address: usize) -> Option<(u32, u32)> {
    // Below the offset, the address becomes zero: below the first heap, no descriptor.
    served_descriptor(address.saturating_sub(SERVED_GPU_OFFSET))
}

/// The system's GPU address of descriptor `index` of a heap whose GPU descriptors start at `start`, `increment` bytes apart,
/// `count` of them; none as `system_address`.
pub(crate) fn system_gpu_address(
    start: u64,
    increment: u32,
    count: u32,
    index: u32,
) -> Option<u64> {
    if index >= count || increment == 0 {
        return None;
    }
    start.checked_add(u64::from(index) * u64::from(increment))
}

/// Whether a heap of `count` descriptors fits the span the serving glue gives each heap.
pub(crate) fn served_fits(count: u32) -> bool {
    count <= SERVED_MOST
}

/// The kinds of heap (D3D12_DESCRIPTOR_HEAP_TYPE_NUM_TYPES): types 0 to 3 are heaps' types, any other none.
const HEAP_TYPES: i32 = 4;

/// The increment the serving glue answers for a heap type: `SERVED_INCREMENT` for each of the four types, zero for a value
/// that is no heap type.
pub(crate) fn served_increment(heap_type: i32) -> u32 {
    if (0..HEAP_TYPES).contains(&heap_type) {
        SERVED_INCREMENT
    } else {
        0
    }
}

/// The address the serving glue answers for descriptor `index` of the heap it numbered `number`; none for an index past the
/// span's room or an address past the largest. The index is wide, so that a range's index plus its step never overflows.
pub(crate) fn served_address(number: u32, index: u64) -> Option<usize> {
    if index >= u64::from(SERVED_MOST) {
        return None;
    }
    // Below SERVED_MOST (2^27), the index times 32 is below 2^32.
    served_start(number)?.checked_add(usize::try_from(index * u64::from(SERVED_INCREMENT)).ok()?)
}

/// Decodes an address the C side passes to the serving glue: the heap number and the index of the descriptor at it, or
/// none for an address below the first heap or between two descriptors. The caller bounds the index by that heap's
/// count.
pub(crate) fn served_descriptor(address: usize) -> Option<(u32, u32)> {
    let offset = u64::try_from(address).ok()?.checked_sub(SERVED_BASE)?;
    let number = u32::try_from(offset / HEAP_SPAN).ok()?;
    let within = offset % HEAP_SPAN;
    if !within.is_multiple_of(u64::from(SERVED_INCREMENT)) {
        return None;
    }
    let index = u32::try_from(within / u64::from(SERVED_INCREMENT)).ok()?;
    Some((number, index))
}

#[cfg(test)]
#[path = "descriptors_tests.rs"]
mod tests;
