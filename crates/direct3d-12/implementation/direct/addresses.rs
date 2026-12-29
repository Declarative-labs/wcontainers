//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The (resource, offset) GPU address line's rules (src/api.rs `Exception::Addresses`): a GPU virtual address
//! (`D3D12_GPU_VIRTUAL_ADDRESS`, a UINT64 the system reads GPU memory at) crosses only as a buffer the call holds and an
//! offset into it.
//!
//! - The calling glue turns (resource, offset) into the system's address: the system's own answer for the buffer plus the
//!   offset, only when what the system reads from there (`need` bytes: one for a root view, whose size the root signature
//!   gives) stays within the buffer's width.
//! - The serving glue hands the C side addresses of its own, never the implementation's: each buffer it serves gets a
//!   range of its own, `width` bytes from a start aligned as d3d12.h aligns a buffer, above every 32-bit number, and never
//!   given twice; an address the C side passes back is decoded to (buffer, offset) by the range holding it, or refused.
//!
//! Pure functions of numbers: no object is reached here.

use wcontainers_direct3d_12 as direct3d_12;

/// Where the serving glue's first buffer starts: above every 32-bit number, so that null or a small number is no address.
pub(crate) const SERVED_BASE: u64 = 1 << 32;

/// How the serving glue aligns each buffer's start: D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT (64 KiB), the alignment
/// d3d12.h gives a buffer's address.
pub(crate) const SERVED_ALIGNMENT: u64 = 1 << 16;

/// Whether `need` bytes read at `offset` stay within a buffer `width` bytes wide: they end at or before its end.
pub(crate) fn fits(width: u64, offset: u64, need: u64) -> bool {
    width.checked_sub(offset).is_some_and(|room| need <= room)
}

/// The system's address of the byte `offset` of a buffer whose addresses start at `start`, `width` bytes, from which the
/// system reads `need` bytes; none for a start of zero (no address answered) or bytes past the width.
pub(crate) fn system_address(start: u64, width: u64, offset: u64, need: u64) -> Option<u64> {
    if start == 0 || !fits(width, offset, need) {
        return None;
    }
    start.checked_add(offset)
}

/// The range the serving glue gives the next buffer, `width` bytes, when its addresses may start at `next`: the buffer's
/// start (`next` itself) and where the one after it may start (its end, rounded up to `SERVED_ALIGNMENT`). None for a
/// width of zero, or a range past the largest address.
pub(crate) fn served_range(next: u64, width: u64) -> Option<(u64, u64)> {
    if width == 0 {
        return None;
    }
    let end = next.checked_add(width)?;
    let after = end.checked_next_multiple_of(SERVED_ALIGNMENT)?;
    Some((next, after))
}

/// Returns whether a view's description holds no address of the GPU's, which would cross as a number.
///
/// That of an acceleration structure does: "The GPU virtual address of the acceleration structure"
/// (<https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_raytracing_acceleration_structure_srv>).
pub(crate) fn checked_view(
    desc: &wcontainers_direct3d_12::structures::ShaderResourceViewDesc,
) -> bool {
    desc.view_dimension != wcontainers_direct3d_12::enumerations::D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE
}

#[cfg(test)]
#[path = "addresses_tests.rs"]
mod tests;
