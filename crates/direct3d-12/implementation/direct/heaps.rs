//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The (heap, index) descriptor line's records (src/api.rs `Exception::Descriptors`): what each glue keeps of a heap, and
//! how a descriptor a caller passes is judged against it. The rules of numbers are descriptors.rs's.
//!
//! - The calling glue keeps a `HeapRecord` in each heap it made (CreateDescriptorHeap): the system's start, the count and
//!   type of the description passed, and the device's increment for that type; the heap's device is the object's own (the
//!   device whose method made it). A descriptor is judged against these only: no map keyed by address, so that no record
//!   outlives its heap or is found for another.
//! - The serving glue numbers each heap it serves from CreateDescriptorHeap (`HeapNumber`, held in the heap's record) and
//!   finds a heap again by its number while the heap lives; the number leaves the numbering when the heap dies and is never
//!   given again, so that a descriptor of a dead heap finds nothing, not a later heap.
//! - Each glue compares owners the same way: the heap's device against the call's, both alive. No device recorded on
//!   either side, or one no longer alive, is no owner, and a descriptor is refused when either side has none. The
//!   serving glue serves a list or a numbered heap only with its device recorded (`device_record`): an export, which has
//!   no device (D3D12CreateDevice serves whatever kind the implementation answers), refuses one.
//! - An object a description holds (a root signature in a pipeline state's description) is judged by the same owners
//!   (`owned_by`): the device that made it and the call's, both alive; an object no device method made has none, and is
//!   refused.
//! - A GPU descriptor is judged the same way, of a shader-visible heap: the system only reads it, and the implementation,
//!   which holds the heap, judges its type against the root signature. Only a CBV_SRV_UAV or SAMPLER heap is shader
//!   visible: d3d12.h's flag is invalid on an RTV or DSV heap.

use core::sync::atomic::{AtomicU32, Ordering};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use wcontainers_component_object_model_direct::{
    Counted, Found, Raw, Record, Recorded, Weak, object, record_related, related_of,
};
use wcontainers_direct3d_12::enumerations::{
    D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
    D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
};
use wcontainers_direct3d_12::structures::DescriptorHeapDesc;

use crate::descriptors::{
    served_address, served_descriptor, served_fits, served_gpu_descriptor, served_gpu_start,
    served_start, system_address, system_gpu_address,
};

/// Whether a heap of this description is shader visible: its descriptors have GPU handles.
///
/// The flag D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, on a CBV_SRV_UAV or SAMPLER heap only ("setting the flag on
/// descriptor heaps of type RTV or DSV is invalid", d3d12.h's D3D12_DESCRIPTOR_HEAP_FLAGS).
pub(crate) fn shader_visible(desc: &DescriptorHeapDesc) -> bool {
    desc.flags.0 & D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE.0 != 0
        && (desc.type_.0 == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV.0
            || desc.type_.0 == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER.0)
}

// ---- The calling glue.

/// What the calling glue recorded of a heap it made.
///
/// Where the system's descriptors start (and its GPU descriptors, zero for a heap not shader visible), how many the
/// description asked for and of which type, and the device's increment for that type.
#[derive(Debug)]
pub(crate) struct HeapRecord {
    start: usize,
    gpu_start: u64,
    count: u32,
    heap_type: i32,
    increment: u32,
}

impl HeapRecord {
    /// The record of a heap made with `desc`, its descriptors from `start` (its GPU descriptors from `gpu_start`, which the
    /// glue asks only of a shader-visible heap: zero otherwise), `increment` bytes apart.
    ///
    /// None for a start of zero, where the system answered no heap memory.
    pub(crate) fn new(
        desc: &DescriptorHeapDesc,
        start: usize,
        gpu_start: u64,
        increment: u32,
    ) -> Option<HeapRecord> {
        (start != 0).then_some(HeapRecord {
            start,
            gpu_start,
            count: desc.num_descriptors,
            heap_type: desc.type_.0,
            increment,
        })
    }
}

/// The system's address of descriptor `index` of a heap the calling glue recorded.
///
/// `record` was made by the device `heap_device`; the call is of the device `device` and takes a descriptor of a heap of
/// type `heap_type`. None for a heap with no record or no device, of another device or type, or an index past its count.
pub(crate) fn system_descriptor(
    record: Option<&HeapRecord>,
    heap_device: Option<Raw>,
    device: Option<Raw>,
    heap_type: i32,
    index: u32,
) -> Option<usize> {
    let record = record?;
    if heap_device? != device? || record.heap_type != heap_type {
        return None;
    }
    system_address(record.start, record.increment, record.count, index)
}

/// The system's GPU address of descriptor `index` of a shader-visible heap the calling glue recorded.
///
/// As `system_descriptor`, of a heap of any type; none also for a heap whose GPU start is zero (not shader visible, or the
/// system answered none).
pub(crate) fn system_gpu_descriptor(
    record: Option<&HeapRecord>,
    heap_device: Option<Raw>,
    device: Option<Raw>,
    index: u32,
) -> Option<u64> {
    let record = record?;
    if heap_device? != device? || record.gpu_start == 0 {
        return None;
    }
    system_gpu_address(record.gpu_start, record.increment, record.count, index)
}

/// Whether an object the device `owner` made (an object field of a description: a root signature) may pass to a call of
/// the device `device`.
///
/// The same device on both sides; no device on either side (none recorded) is no owner: false.
pub(crate) fn same_owner(owner: Option<Raw>, device: Option<Raw>) -> bool {
    owner.is_some_and(|owner| device == Some(owner))
}

// ---- The serving glue.

/// The role the device that made an object plays in its record (its kind's name).
pub(crate) const DEVICE_ROLE: &str = "Device";

/// The record of an object the line judges by its device (a list, a heap the making method made): `device`, the device the
/// call is of, related as `DEVICE_ROLE`.
///
/// None where the call has no device to record (an export, or a device no longer alive as the call made the object): the
/// object is then refused, never served without its device.
pub(crate) fn device_record(device: Option<Weak>) -> Option<Record> {
    device.map(|weak| record_related(DEVICE_ROLE, weak))
}

/// The number of a heap the serving glue serves, held in the heap's record.
///
/// The heap leaves the numbering when its record drops.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct HeapNumber(u32);

impl Drop for HeapNumber {
    fn drop(&mut self) {
        // A `Weak` holds no reference: nothing of either side runs as it leaves.
        lock().remove(&self.0);
    }
}

/// The next number to give; numbers are never given twice.
static NEXT: AtomicU32 = AtomicU32::new(0);

/// Each heap served and alive, by its number; no implementation code runs under its lock.
static SERVED: LazyLock<Mutex<HashMap<u32, Weak>>> = LazyLock::new(Mutex::default);

fn lock() -> std::sync::MutexGuard<'static, HashMap<u32, Weak>> {
    SERVED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A new heap's number, for its record; none once every number whose span ends below the largest address is given.
pub(crate) fn number() -> Option<HeapNumber> {
    let number = NEXT
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
            next.checked_add(1)
        })
        .ok()?;
    served_start(number).map(|_| HeapNumber(number))
}

/// Whether the serving glue serves a heap of this description: one whose descriptors fit the span each heap gets.
pub(crate) fn served_heap_fits(desc: &DescriptorHeapDesc) -> bool {
    served_fits(desc.num_descriptors)
}

/// Enters the heap of type `H` that `served` counts in the numbering, by the number its record holds.
///
/// Nothing for an object whose record holds none (an equal value served again is the first object, with its record).
pub(crate) fn enter<H: Send + Sync + 'static>(served: &Counted) {
    let Some(found) = object::<H>(crate::KEY, served.address()) else {
        return;
    };
    let Some(number) = found.part::<HeapNumber>() else {
        return;
    };
    lock().entry(number.0).or_insert_with(|| served.weak());
}

/// How many heaps are in the serving glue's numbering now (alive, made by CreateDescriptorHeap), which a test reads.
pub fn heaps_numbered() -> usize {
    lock().len()
}

/// The start the serving glue answers for one of its heaps: its number's.
///
/// Zero for an object whose record holds no number (a heap no CreateDescriptorHeap of the serving glue made).
pub(crate) fn served_start_of<H>(found: &Found<H>) -> usize {
    found
        .part::<HeapNumber>()
        .and_then(|number| served_start(number.0))
        .unwrap_or(0)
}

/// The GPU start the serving glue answers for one of its heaps: its number's, for a shader-visible description.
///
/// Zero for an object whose record holds no number or a description not shader visible.
pub(crate) fn served_gpu_start_of<H>(found: &Found<H>) -> u64 {
    found
        .part::<HeapNumber>()
        .zip(found.part::<Recorded<DescriptorHeapDesc>>())
        .filter(|(_, Recorded(desc))| shader_visible(desc))
        .and_then(|(number, _)| served_gpu_start(number.0))
        .unwrap_or(0)
}

/// The heap of type `H` holding the descriptor at `address`, and the descriptor's index.
///
/// The C side passed `address` to a call of the device `device` taking a descriptor of a heap of type `heap_type`. None for
/// an address that is no descriptor of a served heap, a heap no longer alive or not an `H`, a heap of another device or
/// heap type, an index past the count of its description, or no device on either side (none recorded, or none alive).
pub(crate) fn served_heap<H: Send + Sync + 'static>(
    address: usize,
    heap_type: i32,
    device: Option<&Counted>,
) -> Option<(Found<H>, u32)> {
    let (number, index) = served_descriptor(address)?;
    judged::<H>(number, index, |desc| desc.type_.0 == heap_type, device)
}

/// The heap of type `H` holding the GPU descriptor at `address`, and the descriptor's index.
///
/// As `served_heap`, of a shader-visible heap of any type.
pub(crate) fn served_gpu_heap<H: Send + Sync + 'static>(
    address: usize,
    device: Option<&Counted>,
) -> Option<(Found<H>, u32)> {
    let (number, index) = served_gpu_descriptor(address)?;
    judged::<H>(number, index, shader_visible, device)
}

/// The heap numbered `number` and `index`, when the heap is alive, an `H`, of a description `takes` takes, of the device
/// `device` (both alive), and the index is below its count.
fn judged<H: Send + Sync + 'static>(
    number: u32,
    index: u32,
    takes: impl Fn(&DescriptorHeapDesc) -> bool,
    device: Option<&Counted>,
) -> Option<(Found<H>, u32)> {
    let weak = lock().get(&number).copied()?;
    let counted = weak.upgrade()?;
    let found = object::<H>(crate::KEY, counted.address())?;
    let Recorded(desc) = found.part::<Recorded<DescriptorHeapDesc>>()?;
    if !takes(desc) || index >= desc.num_descriptors {
        return None;
    }
    let heap_device = related_of(&found, DEVICE_ROLE, 0)?;
    (heap_device.address() == device?.address()).then_some((found, index))
}

/// The heaps and indices of a list of `count` descriptors the C side passed to a call of the device `device`.
///
/// The list is the addresses it gave (the caller reads `count` of them), or with `range` that many from each address given
/// (the caller reads one), in its heap. None when any is refused as `served_heap` refuses one, or when a range passes the
/// heap's count.
pub(crate) fn served_list<H: Send + Sync + 'static>(
    addresses: &[usize],
    range: bool,
    count: u32,
    heap_type: i32,
    device: Option<&Counted>,
) -> Option<Vec<(Found<H>, u32)>> {
    let listed: Vec<Option<usize>> = if range {
        addresses
            .iter()
            .flat_map(|&first| {
                (0..count).map(move |at| {
                    let (number, index) = served_descriptor(first)?;
                    served_address(number, u64::from(index) + u64::from(at))
                })
            })
            .collect()
    } else {
        addresses.iter().copied().map(Some).collect()
    };
    listed
        .into_iter()
        .map(|address| served_heap::<H>(address?, heap_type, device))
        .collect()
}

/// Whether the object `found` (an object argument, or an object field of a description) belongs to the device `device`.
///
/// The device that made it, recorded as `DEVICE_ROLE`, is `device`, both alive. No device on either side (none recorded,
/// or none alive) is no owner: false.
pub(crate) fn owned_by<O>(found: &Found<O>, device: Option<&Counted>) -> bool {
    same_device(related_of(found, DEVICE_ROLE, 0), device)
}

/// Whether `owner`, the device an object's record relates it to (a `Found` enum's `related`), is `device`, both alive.
/// None on either side is no owner: false.
pub(crate) fn same_device(owner: Option<Counted>, device: Option<&Counted>) -> bool {
    owner.is_some_and(|owner| device.is_some_and(|device| owner.address() == device.address()))
}

/// The first word of an object, the one its identity answers, as a reference the call holds.
///
/// What `served_heap` compares devices by.
pub(crate) fn identity_of<V: Send + Sync + 'static>(found: &Found<V>) -> Option<Counted> {
    found.weak()?.upgrade()
}

#[cfg(test)]
#[path = "heaps_tests.rs"]
mod tests;
