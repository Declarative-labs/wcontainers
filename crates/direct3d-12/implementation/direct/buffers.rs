//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The (resource, offset) GPU address line's records (src/api.rs `Exception::Addresses`): what each glue keeps of a buffer,
//! and how an address a caller passes is judged against it. The rules of numbers are addresses.rs's; the owner comparison
//! is the descriptor line's (heaps.rs `DEVICE_ROLE`).
//!
//! - The calling glue keeps a `BufferRecord` in each buffer it made (CreateCommittedResource of a buffer description): the
//!   system's GPU address of the buffer and its width; the buffer's device is the object's own (the device whose method
//!   made it). An address is judged against these only.
//! - The serving glue gives each buffer it serves from CreateCommittedResource a `BufferRange` (held in the buffer's
//!   record) and finds a buffer again by an address in its range while the buffer lives; the range leaves the map when
//!   the buffer dies and is never given again, so that an address of a dead buffer finds nothing, not a later buffer.
//! - Each glue compares owners as the descriptor line does: the buffer's device against the call's, both alive; no device
//!   on either side is no owner, and the address is refused. The serving glue serves a resource CreateCommittedResource
//!   made only with its device recorded.
//! - A resource that is not a buffer (a texture) has no GPU address: d3d12.h answers zero for it, and every address of it
//!   is refused.

use core::sync::atomic::{AtomicU64, Ordering};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use wcontainers_component_object_model_direct::{Counted, Found, Raw, Weak, object, related_of};
use wcontainers_direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER;
use wcontainers_direct3d_12::structures::ResourceDesc;

use crate::addresses::{SERVED_BASE, fits, served_range, system_address};
use crate::heaps::DEVICE_ROLE;

/// Whether a resource of this description is a buffer of some bytes: only such a resource has GPU addresses.
pub(crate) fn is_buffer(desc: &ResourceDesc) -> bool {
    desc.dimension.0 == D3D12_RESOURCE_DIMENSION_BUFFER.0 && desc.width != 0
}

// ---- The calling glue.

/// What the calling glue recorded of a buffer it made: the system's GPU address of its first byte, and its width.
#[derive(Debug)]
pub(crate) struct BufferRecord {
    start: u64,
    width: u64,
}

impl BufferRecord {
    /// The record of a resource made with `desc` whose GPU address the system answered as `start`.
    ///
    /// None for a resource that is no buffer, or a start of zero, where the system answered no address.
    pub(crate) fn new(desc: &ResourceDesc, start: u64) -> Option<BufferRecord> {
        (is_buffer(desc) && start != 0).then_some(BufferRecord {
            start,
            width: desc.width,
        })
    }

    /// The buffer's width in bytes, as its description gave it.
    pub(crate) fn width(&self) -> u64 {
        self.width
    }
}

/// The system's GPU address of byte `offset` of a buffer the calling glue recorded, from which the system reads `need`
/// bytes.
///
/// `record` was made by the device `buffer_device`; the call is of the device `device`. None for a resource with no
/// record or no device, of another device, or bytes past its width.
pub(crate) fn system_buffer_address(
    record: Option<&BufferRecord>,
    buffer_device: Option<Raw>,
    device: Option<Raw>,
    offset: u64,
    need: u64,
) -> Option<u64> {
    let record = record?;
    if !crate::heaps::same_owner(buffer_device, device) {
        return None;
    }
    system_address(record.start, record.width, offset, need)
}

// ---- The serving glue.

/// The range of GPU addresses the serving glue gives a buffer it serves, held in the buffer's record.
///
/// The range leaves the map when the record drops.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct BufferRange {
    start: u64,
    width: u64,
}

impl Drop for BufferRange {
    fn drop(&mut self) {
        // A `Weak` holds no reference: nothing of either side runs as it leaves.
        lock().remove(&self.start);
    }
}

/// Where the next range may start; ranges are never given twice.
static NEXT: AtomicU64 = AtomicU64::new(SERVED_BASE);

/// Each buffer served and alive, by its range's start: its width and the buffer. No implementation code runs under its
/// lock.
static SERVED: LazyLock<Mutex<BTreeMap<u64, (u64, Weak)>>> = LazyLock::new(Mutex::default);

fn lock() -> std::sync::MutexGuard<'static, BTreeMap<u64, (u64, Weak)>> {
    SERVED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The range for a resource made with `desc`, taken before the implementation is asked: `Some(None)` for a resource that
/// is no buffer (it gets none), `Some(Some(range))` for a buffer, and none once no range of its width is left below the
/// largest address (the resource is then refused).
pub(crate) fn range(desc: &ResourceDesc) -> Option<Option<BufferRange>> {
    if !is_buffer(desc) {
        return Some(None);
    }
    let width = desc.width;
    let start = NEXT
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
            served_range(next, width).map(|(_, after)| after)
        })
        .ok()?;
    Some(Some(BufferRange { start, width }))
}

/// Enters the buffer of type `R` that `served` counts in the map, by the range its record holds.
///
/// Nothing for an object whose record holds none (an equal value served again is the first object, with its record).
pub(crate) fn enter<R: Send + Sync + 'static>(served: &Counted) {
    let Some(found) = object::<R>(crate::KEY, served.address()) else {
        return;
    };
    let Some(range) = found.part::<BufferRange>() else {
        return;
    };
    lock()
        .entry(range.start)
        .or_insert_with(|| (range.width, served.weak()));
}

/// How many buffers are in the serving glue's map now (alive, made by CreateCommittedResource), which a test reads.
pub fn buffers_ranged() -> usize {
    lock().len()
}

/// The GPU address the serving glue answers for one of its resources: its range's start.
///
/// Zero for an object whose record holds no range (a texture, or a resource no CreateCommittedResource of the serving glue
/// made), as d3d12.h answers zero for a texture.
pub(crate) fn served_start_of<R>(found: &Found<R>) -> u64 {
    found.part::<BufferRange>().map_or(0, |range| range.start)
}

/// The buffer of type `R` holding `address`, and the address's offset into it.
///
/// The C side passed `address` to a call of the device `device`, and the system reads `need` bytes from it. None for an
/// address in no live buffer's range, bytes past the buffer's width, a buffer no longer alive or not an `R`, of another
/// device, or no device on either side (none recorded, or none alive).
pub(crate) fn served_buffer<R: Send + Sync + 'static>(
    address: u64,
    need: u64,
    device: Option<&Counted>,
) -> Option<(Found<R>, u64)> {
    let (start, width, weak) = {
        let map = lock();
        let (&start, &(width, weak)) = map.range(..=address).next_back()?;
        (start, width, weak)
    };
    let offset = address.checked_sub(start)?;
    if !fits(width, offset, need) {
        return None;
    }
    // The map holds a buffer only while it lives, by the range it holds: the object found is the one whose range this is.
    let counted = weak.upgrade()?;
    let found = object::<R>(crate::KEY, counted.address())?;
    crate::heaps::same_device(related_of(&found, DEVICE_ROLE, 0), device).then_some((found, offset))
}

#[cfg(test)]
#[path = "buffers_tests.rs"]
mod tests;
