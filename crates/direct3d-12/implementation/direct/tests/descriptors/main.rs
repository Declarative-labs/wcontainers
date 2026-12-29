//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The descriptor line across both glues (src/api.rs `Exception::Descriptors`), meant to run under AddressSanitizer too (C
//! in descriptors.c, compiled by build.rs under the `c-caller` feature). Every outcome stated is the line's, from
//! d3d12.h's documentation of each method and the serving glue's own addresses (descriptors.rs), never from the glues' code:
//!
//! - the serving glue, called by C as d3d12.dll is, over the recorder: a descriptor reaches the implementation as its heap
//!   and index; an address that is no descriptor, an index past the heap's count, a heap of another type or device, a
//!   heap no longer alive, and a call or heap whose device is no longer alive are each refused before the implementation is
//!   asked; a list the export D3D12CreateDevice would serve with no device is refused (E_NOINTERFACE);
//! - the calling glue, over a stand-in d3d12.dll in C: a descriptor reaches the system as the heap's start plus the index
//!   times the device's increment for its type, the stand-in's own; a heap the glue did not record, of another device or
//!   type, an index past the count, and an object no device made are each refused before the system is called. The
//!   stand-in writes or reads each descriptor it is passed for its type's increment, within a block of exactly the heap's
//!   size: a descriptor past its heap is an AddressSanitizer report.
//!
//! The GPU address line (src/api.rs `Exception::Addresses`) the same way, its outcomes from d3d12.h's documentation of
//! GetGPUVirtualAddress, the root views and the vertex, index and stream output buffer views, and the serving glue's own
//! ranges (addresses.rs): an address reaches the implementation as its buffer and offset, and the system as the buffer's
//! own address plus the offset; an address past its buffer's width (or from which the system reads past it), in no live
//! buffer's range, of a texture or of a resource the glue did not record, of another device or with no device on either
//! side is refused before either is asked. The stand-in reads each byte the system reads from an address, within a block
//! of exactly the buffer's width: an address past its buffer is an AddressSanitizer report.
//!
//! The recorder's log and the stand-in's record are the process's: each test holds `serial()` for its whole run (the
//! generator opens every test with it, src/glue_write.rs `serialized`), so the tests run one at a time on any number of
//! test threads.

use core::ptr::null_mut;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;

use wcontainers_component_object_model::structures::Guid;
use wcontainers_component_object_model_direct::{Raw, guid_bytes};
use wcontainers_direct3d_12::constants as ids;
use wcontainers_direct3d_12::enumerations::{
    BufferSrvFlags, CommandListType, DescriptorHeapFlags, DescriptorHeapType, SrvDimension,
};
use wcontainers_direct3d_12::names::{
    D3D12_CREATE_DEVICE, ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR, ID3D12_DEVICE_CREATE_COMMAND_LIST,
    ID3D12_DEVICE_CREATE_COMMAND_QUEUE, ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
    ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE, ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
    ID3D12_DEVICE_CREATE_FENCE, ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
    ID3D12_DEVICE_CREATE_QUERY_HEAP, ID3D12_DEVICE_CREATE_ROOT_SIGNATURE, ID3D12_RESOURCE_MAP,
    ID3D12_RESOURCE_UNMAP,
};
use wcontainers_direct3d_12::structures::{
    self, DescriptorHeapDesc, IndexBufferView, StreamOutputBufferView, VertexBufferView,
};
use wcontainers_direct3d_12::{
    Descriptor, Device as _, Direct3D12 as _, GpuAddress, GraphicsCommandList as _, UnknownObject,
};
use wcontainers_direct3d_12_direct::{
    Library, SystemDescriptorHeap, SystemDevice, SystemDirect3D12, SystemGraphicsCommandList,
    SystemResource, buffers_ranged, exports, heaps_numbered,
};
use wcontainers_direct3d_12_recorder::{
    Recorder, answer_next, arguments_logged, arguments_since, calls, during_next, live,
};
use wcontainers_direct3d_common::enumerations::FeatureLevel;

/// The one test running: held by each test for its whole run.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other test of this file runs, and holds that until the guard drops. A test that failed while holding it
/// leaves it to the next (the lock is taken back, not refused).
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[expect(
    unsafe_code,
    reason = "descriptors.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn desc_create_device(create: usize, riid: *const u8, out: *mut Raw) -> i32;
    fn desc_create_heap(
        device: Raw,
        heap_type: i32,
        count: u32,
        riid: *const u8,
        out: *mut Raw,
    ) -> i32;
    fn desc_create_heap_flagged(
        device: Raw,
        heap_type: i32,
        count: u32,
        flags: i32,
        riid: *const u8,
        out: *mut Raw,
    ) -> i32;
    fn desc_start(heap: Raw) -> u64;
    fn desc_gpu_start(heap: Raw) -> u64;
    fn desc_gpu_start_as(heap: Raw, this: Raw) -> u64;
    fn desc_set_table(list: Raw, index: u32, handle: u64);
    fn desc_increment(device: Raw, heap_type: i32) -> u32;
    fn desc_start_as(heap: Raw, this: Raw) -> u64;
    fn desc_increment_as(device: Raw, this: Raw, heap_type: i32) -> u32;
    fn desc_create_rtv(device: Raw, handle: u64);
    fn desc_create_srv(device: Raw, handle: u64);
    fn desc_create_srv_described(device: Raw, dimension: i32, location: u64, handle: u64);
    fn desc_create_list(
        device: Raw,
        allocator_riid: *const u8,
        list_riid: *const u8,
        allocator: *mut Raw,
        list: *mut Raw,
    ) -> i32;
    fn desc_create_by_allocator(device: Raw, riid: *const u8, out: *mut Raw) -> i32;
    fn desc_create_list_with(
        device: Raw,
        allocator: Raw,
        list_riid: *const u8,
        list: *mut Raw,
    ) -> i32;
    fn desc_clear(list: Raw, handle: u64);
    fn desc_om_set(
        list: Raw,
        count: u32,
        handles: *const u64,
        given: u32,
        range: i32,
        has_depth: i32,
        depth: u64,
    );
    fn desc_release(object: Raw) -> u32;
    fn standin_answer_next(kind: i32);
    fn standin_zero_start_next();
    fn standin_heap_start(heap: Raw) -> u64;
    fn standin_heap_gpu_start(heap: Raw) -> u64;
    fn standin_table_index() -> u32;
    fn standin_forget();
    fn standin_received_count() -> u32;
    fn standin_received(at: u32) -> u64;
    fn standin_om_count() -> u32;
    fn standin_om_range() -> i32;
    fn standin_om_depth() -> u64;
    fn standin_om_handles_null() -> i32;
    fn standin_live() -> i64;
}

#[expect(
    unsafe_code,
    reason = "descriptors.c's stand-in D3D12CreateDevice, the export the calling glue calls"
)]
unsafe extern "system" {
    fn standin_create_device(adapter: Raw, level: i32, riid: *const u8, out: *mut Raw) -> i32;
}

/// D3D12_DESCRIPTOR_HEAP_TYPE: CBV_SRV_UAV, SAMPLER, RTV and DSV.
const CBV_SRV_UAV: i32 = 0;
const SAMPLER: i32 = 1;
/// D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE.
const SHADER_VISIBLE: i32 = 1;
/// Where the serving glue's GPU descriptors are from its CPU ones (descriptors.rs, as its design states it: half an
/// increment on).
const SERVED_GPU_OFFSET: u64 = 16;
const RTV: i32 = 2;
const DSV: i32 = 3;
/// Where the serving glue's first heap starts, the span each heap gets and the bytes between two of its descriptors
/// (descriptors.rs, as its design states them).
const SERVED_BASE: u64 = 1 << 44;
const SPAN: u64 = 1 << 32;
const SERVED_INCREMENT: u64 = 32;
/// The stand-in's increments (descriptors.c `INCREMENTS`): CBV_SRV_UAV 64, SAMPLER 24, RTV 48, DSV 40.
const STAND_IN_CBV_SRV_UAV: u64 = 64;
const STAND_IN_SAMPLER: u64 = 24;
const STAND_IN_RTV: u64 = 48;
const STAND_IN_DSV: u64 = 40;
/// The stand-in's kinds of object (descriptors.c).
const STAND_IN_HEAP: i32 = 1;
const STAND_IN_LIST: i32 = 2;
/// E_INVALIDARG and E_NOINTERFACE, as C receives them.
const E_INVALIDARG: i32 = wcontainers_component_object_model::constants::E_INVALIDARG.0;
const E_NOINTERFACE: i32 = wcontainers_component_object_model::constants::E_NOINTERFACE.0;

fn iid(guid: &Guid) -> [u8; 16] {
    guid_bytes(guid)
}

// ---- The serving glue, over the recorder.

/// Calls C through the serving glue's exports of the recorder.
struct Served {
    create: usize,
}

impl Served {
    fn new() -> Served {
        Served {
            create: exports(Recorder).d_3d12_create_device as usize,
        }
    }

    fn device(&self) -> Raw {
        let mut device: Raw = null_mut();
        #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
        // SAFETY: `create` is the serving glue's export D3D12CreateDevice; the id and the out-pointer are ours.
        let status = unsafe {
            desc_create_device(
                self.create,
                iid(&ids::IID_ID3D12_DEVICE).as_ptr(),
                &raw mut device,
            )
        };
        assert_eq!(status, 0, "a device");
        device
    }
}

fn heap(device: Raw, heap_type: i32, count: u32, identity: u64) -> Raw {
    answer_next(identity);
    let mut heap: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_heap(
            device,
            heap_type,
            count,
            iid(&ids::IID_ID3D12_DESCRIPTOR_HEAP).as_ptr(),
            &raw mut heap,
        )
    };
    assert_eq!(status, 0, "a heap");
    heap
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn start(heap: Raw) -> u64 {
    // SAFETY: `heap` is a heap the serving glue served.
    unsafe { desc_start(heap) }
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn release(object: Raw) -> u32 {
    // SAFETY: `object` is an object of the serving glue's, one of whose references the test gives back.
    unsafe { desc_release(object) }
}

/// What the recorder received during `call`.
fn received_by_the_implementation(call: impl FnOnce()) -> Vec<String> {
    let before = arguments_logged();
    call();
    arguments_since(before)
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn create_rtv(device: Raw, handle: u64) -> Vec<String> {
    // SAFETY: `device` is a device the serving glue served; a descriptor's address is a number.
    received_by_the_implementation(|| unsafe { desc_create_rtv(device, handle) })
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn create_srv(device: Raw, handle: u64) -> Vec<String> {
    // SAFETY: as `create_rtv`.
    received_by_the_implementation(|| unsafe { desc_create_srv(device, handle) })
}

fn rtv_line(identity: u64, index: u32) -> Vec<String> {
    vec![format!(
        "ID3D12Device::CreateRenderTargetView(resource=\"none\", desc=None, dest_descriptor=\"#direct3d_12::DescriptorHeap@{identity} at {index}\")"
    )]
}

#[test]
fn a_heaps_start_is_its_own_span_and_every_heap_type_has_the_glues_increment() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let rtv = heap(device, RTV, 3, 7001);
    let first = start(rtv);
    assert!(
        first >= SERVED_BASE && (first - SERVED_BASE).is_multiple_of(SPAN),
        "a start is a whole span past 2^44: {first:#x}"
    );
    let second = start(heap(device, RTV, 3, 7002));
    assert!(
        second >= first + SPAN,
        "a later heap's start is a later span: {first:#x} then {second:#x}"
    );
    assert_eq!(start(rtv), first, "asked again, the same start");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served.
    let increments: Vec<u32> = [CBV_SRV_UAV, 1, RTV, DSV, 4, -1]
        .iter()
        .map(|t| unsafe { desc_increment(device, *t) })
        .collect();
    assert_eq!(
        increments,
        [32, 32, 32, 32, 0, 0],
        "32 for each heap type, zero for D3D12_DESCRIPTOR_HEAP_TYPE_NUM_TYPES and -1"
    );
    assert_eq!(
        calls("ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart"),
        Vec::<String>::new(),
        "the implementation is never asked a start"
    );
    assert_eq!(
        calls("ID3D12Device::GetDescriptorHandleIncrementSize"),
        Vec::<String>::new(),
        "nor an increment"
    );
}

#[test]
fn a_start_or_an_increment_asked_of_another_object_is_zero() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let gone_device = served.device();
    let rtv = heap(device, RTV, 2, 7081);
    let gone_heap = heap(device, RTV, 2, 7082);
    assert_eq!(release(gone_heap), 0, "the heap's last reference");
    assert_eq!(release(gone_device), 0, "the device's last reference");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `rtv` is a heap the serving glue served, whose start entry is called with a pointer of the serving glue's
    // objects, live or released: the glue finds its objects by address.
    let starts = unsafe { [desc_start_as(rtv, device), desc_start_as(rtv, gone_heap)] };
    assert_eq!(starts, [0, 0], "a device, a released heap: no heap's start");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above, the device's increment entry.
    let increments = unsafe {
        [
            desc_increment_as(device, rtv, RTV),
            desc_increment_as(device, gone_device, RTV),
            desc_increment_as(device, device, RTV),
        ]
    };
    assert_eq!(
        increments,
        [0, 0, 32],
        "a heap, a released device: no increment; the device itself, 32"
    );
}

#[test]
fn a_descriptor_reaches_the_implementation_as_its_heap_and_index() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let rtv = heap(device, RTV, 3, 7011);
    let first = start(rtv);
    assert_eq!(create_rtv(device, first), rtv_line(7011, 0));
    assert_eq!(
        create_rtv(device, first + 2 * SERVED_INCREMENT),
        rtv_line(7011, 2),
        "the heap's last"
    );
    let cbv = heap(device, CBV_SRV_UAV, 2, 7012);
    assert_eq!(
        create_srv(device, start(cbv) + SERVED_INCREMENT),
        vec!["ID3D12Device::CreateShaderResourceView(resource=\"none\", desc=None, dest_descriptor=\"#direct3d_12::DescriptorHeap@7012 at 1\")".to_string()]
    );
}

#[test]
fn an_address_that_is_no_descriptor_of_the_heap_is_refused_before_the_implementation() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let rtv = heap(device, RTV, 3, 7021);
    let first = start(rtv);
    let none: Vec<String> = Vec::new();
    assert_eq!(
        create_rtv(device, first + 3 * SERVED_INCREMENT),
        none,
        "one past the heap's count"
    );
    assert_eq!(
        create_rtv(device, first + 16),
        none,
        "between two descriptors"
    );
    assert_eq!(
        create_rtv(device, first + 1),
        none,
        "between two descriptors"
    );
    assert_eq!(create_rtv(device, 0), none, "null");
    assert_eq!(
        create_rtv(device, SERVED_BASE - SERVED_INCREMENT),
        none,
        "below every heap"
    );
    assert_eq!(create_rtv(device, u64::MAX), none, "the largest address");
}

#[test]
fn a_descriptor_of_a_heap_of_another_type_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let rtv = heap(device, RTV, 2, 7031);
    let dsv = heap(device, DSV, 2, 7032);
    let none: Vec<String> = Vec::new();
    assert_eq!(
        create_srv(device, start(rtv) + SERVED_INCREMENT),
        none,
        "a shader resource view into an RTV heap"
    );
    assert_eq!(
        create_rtv(device, start(dsv) + SERVED_INCREMENT),
        none,
        "a render target view into a DSV heap"
    );
    assert_eq!(
        create_rtv(device, start(rtv) + SERVED_INCREMENT),
        rtv_line(7031, 1),
        "the same into its own type"
    );
}

#[test]
fn a_descriptor_of_another_devices_heap_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let theirs = heap(other, RTV, 2, 7041);
    assert_eq!(
        create_rtv(device, start(theirs) + SERVED_INCREMENT),
        Vec::<String>::new()
    );
    assert_eq!(
        create_rtv(other, start(theirs) + SERVED_INCREMENT),
        rtv_line(7041, 1),
        "the same to its own device"
    );
    let theirs_cbv = heap(other, CBV_SRV_UAV, 2, 7042);
    assert_eq!(
        create_srv(device, start(theirs_cbv) + SERVED_INCREMENT),
        Vec::<String>::new(),
        "a shader resource view into another device's heap"
    );
}

#[test]
fn a_descriptor_of_a_heap_no_longer_alive_is_refused_and_its_span_never_given_again() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let gone = heap(device, RTV, 2, 7051);
    let gone_start = start(gone);
    assert_eq!(
        create_rtv(device, gone_start + SERVED_INCREMENT),
        rtv_line(7051, 1),
        "alive"
    );
    assert_eq!(release(gone), 0, "the last reference");
    assert_eq!(
        create_rtv(device, gone_start + SERVED_INCREMENT),
        Vec::<String>::new(),
        "no longer alive"
    );
    let later = heap(device, RTV, 2, 7052);
    assert!(
        start(later) >= gone_start + SPAN,
        "a later heap is given a later span, not the dead one's"
    );
    assert_eq!(
        create_rtv(device, gone_start + SERVED_INCREMENT),
        Vec::<String>::new(),
        "the dead heap's descriptor finds no later heap"
    );
}

#[test]
fn a_heap_is_numbered_while_it_lives_and_an_equal_one_is_the_same_heap() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let before = heaps_numbered();
    let a = heap(device, RTV, 2, 7101);
    let b = heap(device, CBV_SRV_UAV, 2, 7102);
    assert_eq!(heaps_numbered(), before + 2, "two heaps made");
    let again = heap(device, RTV, 2, 7101);
    assert_eq!(
        heaps_numbered(),
        before + 2,
        "the recorder's equal heap is the first one, not a third"
    );
    assert_eq!(start(again), start(a), "with the first one's start");
    assert_eq!(
        release(again),
        1,
        "a reference of the first heap given back, one left"
    );
    assert_eq!(release(a), 0);
    assert_eq!(
        heaps_numbered(),
        before + 1,
        "the first heap left the numbering when it died"
    );
    assert_eq!(release(b), 0);
    assert_eq!(heaps_numbered(), before, "and the second");
}

#[test]
fn a_heap_another_method_made_has_no_start_and_a_heap_past_the_span_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let mut other: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_by_allocator(
            device,
            iid(&ids::IID_ID3D12_DESCRIPTOR_HEAP).as_ptr(),
            &raw mut other,
        )
    };
    assert_eq!(
        status, 0,
        "the recorder answers a heap for the heap's interface id"
    );
    assert_eq!(
        start(other),
        0,
        "a heap no CreateDescriptorHeap made is given no span"
    );
    let asked = calls(ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP).len();
    let mut big: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above.
    let status = unsafe {
        desc_create_heap(
            device,
            RTV,
            (1 << 27) + 1,
            iid(&ids::IID_ID3D12_DESCRIPTOR_HEAP).as_ptr(),
            &raw mut big,
        )
    };
    assert_eq!(
        status, E_INVALIDARG,
        "2^27 + 1 descriptors do not fit a span of 2^32 bytes at 32 apart"
    );
    assert_eq!(
        calls(ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP).len(),
        asked,
        "refused before the implementation is asked"
    );
    assert!(big.is_null());
}

/// A command list of the serving glue's, made by `device`.
fn list(device: Raw) -> Raw {
    let (mut allocator, mut list): (Raw, Raw) = (null_mut(), null_mut());
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the ids and the out-pointers are ours.
    let status = unsafe {
        desc_create_list(
            device,
            iid(&ids::IID_ID3D12_COMMAND_ALLOCATOR).as_ptr(),
            iid(&ids::IID_ID3D12_GRAPHICS_COMMAND_LIST).as_ptr(),
            &raw mut allocator,
            &raw mut list,
        )
    };
    assert_eq!(status, 0, "a list");
    list
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn clear(list: Raw, handle: u64) -> Vec<String> {
    // SAFETY: `list` is a list the serving glue served.
    received_by_the_implementation(|| unsafe { desc_clear(list, handle) })
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn om_set(list: Raw, count: u32, handles: &[u64], range: bool, depth: Option<u64>) -> Vec<String> {
    let given = u32::try_from(handles.len()).expect("a few");
    // SAFETY: `list` is a list the serving glue served; `handles` holds `given` handles, copied by C to a block of exactly
    // that many.
    received_by_the_implementation(|| unsafe {
        desc_om_set(
            list,
            count,
            handles.as_ptr(),
            given,
            i32::from(range),
            i32::from(depth.is_some()),
            depth.unwrap_or(0),
        )
    })
}

fn om_line(targets: &[(u64, u32)], depth: Option<(u64, u32)>) -> Vec<String> {
    let targets: Vec<String> = targets
        .iter()
        .map(|(identity, index)| format!("#direct3d_12::DescriptorHeap@{identity} at {index}"))
        .collect();
    let depth = depth.map_or("none".to_string(), |(identity, index)| {
        format!("#direct3d_12::DescriptorHeap@{identity} at {index}")
    });
    vec![format!(
        "ID3D12GraphicsCommandList::OMSetRenderTargets(render_target_descriptors={targets:?}, depth_stencil_descriptor={depth:?})"
    )]
}

#[test]
fn a_list_passes_its_own_devices_descriptors_of_the_type_each_takes() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let rtv = heap(device, RTV, 3, 7061);
    let dsv = heap(device, DSV, 2, 7062);
    let (r, d) = (start(rtv), start(dsv));
    assert_eq!(
        clear(list, r + SERVED_INCREMENT),
        vec!["ID3D12GraphicsCommandList::ClearRenderTargetView(render_target_view=\"#direct3d_12::DescriptorHeap@7061 at 1\", color_rgba=[0.25, 0.5, 0.75, 1.0], rects=[])".to_string()]
    );
    assert_eq!(
        clear(list, d + SERVED_INCREMENT),
        Vec::<String>::new(),
        "a DSV descriptor cleared as a render target"
    );
    assert_eq!(
        om_set(
            list,
            2,
            &[r, r + 2 * SERVED_INCREMENT],
            false,
            Some(d + SERVED_INCREMENT)
        ),
        om_line(&[(7061, 0), (7061, 2)], Some((7062, 1))),
        "an array"
    );
    assert_eq!(
        om_set(list, 2, &[r + SERVED_INCREMENT], true, None),
        om_line(&[(7061, 1), (7061, 2)], None),
        "a range of two from the second"
    );
    assert_eq!(
        om_set(list, 0, &[], false, None),
        om_line(&[], None),
        "none"
    );
    assert_eq!(
        om_set(list, 0, &[], true, None),
        om_line(&[], None),
        "a range of none: no handle is read, the null pointer neither"
    );
}

#[test]
fn a_list_refuses_a_descriptor_past_its_heap_of_another_type_or_device_and_more_than_eight() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let list = list(device);
    let rtv = heap(device, RTV, 3, 7071);
    let dsv = heap(device, DSV, 2, 7072);
    let theirs = heap(other, RTV, 3, 7073);
    let big = heap(device, RTV, 9, 7074);
    let (r, d, t, b) = (start(rtv), start(dsv), start(theirs), start(big));
    let none: Vec<String> = Vec::new();
    assert_eq!(
        clear(list, t + SERVED_INCREMENT),
        none,
        "another device's heap"
    );
    assert_eq!(
        om_set(list, 2, &[r + 2 * SERVED_INCREMENT], true, None),
        none,
        "a range of two from the last"
    );
    assert_eq!(
        om_set(list, 2, &[r, r + 3 * SERVED_INCREMENT], false, None),
        none,
        "an array's second past the heap"
    );
    assert_eq!(
        om_set(list, 1, &[r], false, Some(r)),
        none,
        "an RTV descriptor as the depth stencil view's"
    );
    assert_eq!(
        om_set(list, 1, &[d], false, None),
        none,
        "a DSV descriptor as a render target's"
    );
    assert_eq!(
        om_set(list, 1, &[t], false, None),
        none,
        "another device's render target"
    );
    assert_eq!(
        om_set(list, 1, &[r], false, Some(t)),
        none,
        "another device's heap as the depth stencil view's (an RTV heap too)"
    );
    let their_dsv = heap(other, DSV, 2, 7075);
    assert_eq!(
        om_set(
            list,
            1,
            &[r],
            false,
            Some(start(their_dsv) + SERVED_INCREMENT)
        ),
        none,
        "another device's DSV heap as the depth stencil view's"
    );
    assert_eq!(
        om_set(list, 1, &[r], false, Some(d + SERVED_INCREMENT)),
        om_line(&[(7071, 0)], Some((7072, 1))),
        "its own device's"
    );
    let nine: Vec<u64> = (0..9).map(|at| b + at * SERVED_INCREMENT).collect();
    assert_eq!(
        om_set(list, 9, &nine, false, None),
        none,
        "nine render targets, past D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT"
    );
    assert_eq!(om_set(list, 9, &[b], true, None), none, "a range of nine");
    let eight: Vec<(u64, u32)> = (0..8).map(|at| (7074, at)).collect();
    assert_eq!(
        om_set(list, 8, &[b], true, None),
        om_line(&eight, None),
        "a range of eight, the most"
    );
    assert_eq!(
        om_set(list, 2, &[r + 1], true, None),
        none,
        "a range from an address between two descriptors"
    );
    // A heap as large as a span holds (2^27 descriptors): a range from its last passes its span's room.
    let widest = heap(device, RTV, 1 << 27, 7076);
    let last = start(widest) + ((1 << 27) - 1) * SERVED_INCREMENT;
    assert_eq!(
        om_set(list, 1, &[last], true, None),
        om_line(&[(7076, (1 << 27) - 1)], None),
        "the span's last descriptor"
    );
    assert_eq!(
        om_set(list, 2, &[last], true, None),
        none,
        "a range of two from the span's last"
    );
}

/// What the recorder logs for a clear of descriptor `index` of the heap `identity`, with descriptors.c's color.
fn clear_line(identity: u64, index: u32) -> Vec<String> {
    vec![format!(
        "ID3D12GraphicsCommandList::ClearRenderTargetView(render_target_view=\"#direct3d_12::DescriptorHeap@{identity} at {index}\", color_rgba=[0.25, 0.5, 0.75, 1.0], rects=[])"
    )]
}

// Owners: a descriptor passes only when its heap's device and the call's device are the same, both alive. Each refusal is
// stated for the three cases, same device, another device and no device (none recorded, or none alive).

#[test]
#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn the_export_refuses_a_list_it_would_serve_with_no_device() {
    let _serial = serial();
    // D3D12CreateDevice's riid is "the GUID for the device interface" (d3d12.h); a list answered for it would have no device
    // to judge its descriptors by: refused, the out-pointer written null, the implementation's list given back.
    let served = Served::new();
    let asked = calls(D3D12_CREATE_DEVICE).len();
    let before = live();
    let mut list: Raw = core::ptr::without_provenance_mut(1);
    // SAFETY: `create` is the serving glue's export D3D12CreateDevice; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_device(
            served.create,
            iid(&ids::IID_ID3D12_GRAPHICS_COMMAND_LIST).as_ptr(),
            &raw mut list,
        )
    };
    assert_eq!(
        calls(D3D12_CREATE_DEVICE).len(),
        asked + 1,
        "the implementation was asked, and answered a list"
    );
    assert_eq!(status, E_NOINTERFACE);
    assert!(list.is_null(), "nothing served");
    assert_eq!(live(), before, "the implementation's list given back");
    // The same of a root signature, which a description passes only with its device.
    let mut root: Raw = core::ptr::without_provenance_mut(1);
    // SAFETY: as above.
    let status = unsafe {
        desc_create_device(
            served.create,
            iid(&ids::IID_ID3D12_ROOT_SIGNATURE).as_ptr(),
            &raw mut root,
        )
    };
    assert_eq!(
        (status, root.is_null(), live()),
        (E_NOINTERFACE, true, before),
        "a root signature with no device: refused, given back"
    );
    let device = served.device();
    assert!(!device.is_null(), "a device is still served");
    assert_eq!(release(device), 0);
}

#[test]
fn a_list_whose_device_is_gone_has_no_owner_and_refuses_every_descriptor() {
    let _serial = serial();
    let served = Served::new();
    let gone = served.device();
    let device = served.device();
    let orphan = list(gone);
    let own = heap(gone, RTV, 2, 7201);
    let rtv = heap(device, RTV, 2, 7202);
    let dsv = heap(device, DSV, 2, 7203);
    let (o, r, d) = (start(own), start(rtv), start(dsv));
    assert_eq!(
        clear(orphan, o + SERVED_INCREMENT),
        clear_line(7201, 1),
        "same device, alive"
    );
    assert_eq!(
        clear(orphan, r + SERVED_INCREMENT),
        Vec::<String>::new(),
        "another device"
    );
    assert_eq!(
        release(gone),
        0,
        "the device's last reference: its list and heap hold none"
    );
    let none: Vec<String> = Vec::new();
    assert_eq!(
        clear(orphan, r + SERVED_INCREMENT),
        none,
        "a live device's heap cleared by a list with no device"
    );
    assert_eq!(
        om_set(orphan, 1, &[r], false, None),
        none,
        "as a render target"
    );
    assert_eq!(
        om_set(orphan, 2, &[r], true, None),
        none,
        "as a range of render targets"
    );
    assert_eq!(
        om_set(orphan, 0, &[], false, Some(d + SERVED_INCREMENT)),
        none,
        "as the depth stencil view's"
    );
    assert_eq!(
        clear(orphan, o + SERVED_INCREMENT),
        none,
        "its own heap: no device on either side"
    );
    assert_eq!(
        om_set(orphan, 1, &[o], false, None),
        none,
        "the same as a render target"
    );
    let alive = list(device);
    assert_eq!(
        clear(alive, r + SERVED_INCREMENT),
        clear_line(7202, 1),
        "the same descriptors pass on a list of their device"
    );
    assert_eq!(
        om_set(alive, 2, &[r], true, Some(d + SERVED_INCREMENT)),
        om_line(&[(7202, 0), (7202, 1)], Some((7203, 1)))
    );
}

#[test]
fn a_heap_whose_device_is_gone_has_no_owner_and_is_refused_to_every_device() {
    let _serial = serial();
    let served = Served::new();
    let gone = served.device();
    let device = served.device();
    let alive = list(device);
    let theirs = heap(gone, RTV, 2, 7211);
    let their_dsv = heap(gone, DSV, 2, 7212);
    let their_srv = heap(gone, CBV_SRV_UAV, 2, 7213);
    let rtv = heap(device, RTV, 1, 7214);
    let (t, td, ts, r) = (
        start(theirs),
        start(their_dsv),
        start(their_srv),
        start(rtv),
    );
    assert_eq!(
        create_rtv(gone, t + SERVED_INCREMENT),
        rtv_line(7211, 1),
        "same device, alive"
    );
    assert_eq!(
        create_rtv(device, t + SERVED_INCREMENT),
        Vec::<String>::new(),
        "another device"
    );
    assert_eq!(
        release(gone),
        0,
        "the device's last reference: its heaps hold none"
    );
    let none: Vec<String> = Vec::new();
    assert_eq!(
        create_rtv(device, t + SERVED_INCREMENT),
        none,
        "a render target view into a heap with no device"
    );
    assert_eq!(
        create_srv(device, ts + SERVED_INCREMENT),
        none,
        "a shader resource view into one"
    );
    assert_eq!(
        clear(alive, t + SERVED_INCREMENT),
        none,
        "cleared by a list of a live device"
    );
    assert_eq!(
        om_set(alive, 1, &[t], false, None),
        none,
        "as a render target"
    );
    assert_eq!(
        om_set(alive, 1, &[r], false, Some(td + SERVED_INCREMENT)),
        none,
        "as the depth stencil view's"
    );
    assert_eq!(
        om_set(alive, 1, &[r], false, None),
        om_line(&[(7214, 0)], None),
        "its own device's heap still passes"
    );
}

// GPU descriptors (SetGraphicsRootDescriptorTable): of a shader-visible heap, its GPU start the serving glue's own.

/// A shader-visible heap of the serving glue's, made by `device`.
fn visible_heap(device: Raw, heap_type: i32, count: u32, identity: u64) -> Raw {
    answer_next(identity);
    let mut heap: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_heap_flagged(
            device,
            heap_type,
            count,
            SHADER_VISIBLE,
            iid(&ids::IID_ID3D12_DESCRIPTOR_HEAP).as_ptr(),
            &raw mut heap,
        )
    };
    assert_eq!(status, 0, "a shader-visible heap");
    heap
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn gpu_start(heap: Raw) -> u64 {
    // SAFETY: `heap` is a heap the serving glue served.
    unsafe { desc_gpu_start(heap) }
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn set_table(list: Raw, index: u32, handle: u64) -> Vec<String> {
    // SAFETY: `list` is a list the serving glue served; a GPU handle is a number.
    received_by_the_implementation(|| unsafe { desc_set_table(list, index, handle) })
}

fn table_line(root: u32, identity: u64, index: u32) -> Vec<String> {
    vec![format!(
        "ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable(root_parameter_index={root}, base_descriptor=\"#direct3d_12::DescriptorHeap@{identity} at {index}\")"
    )]
}

#[test]
fn a_shader_visible_heaps_gpu_start_is_its_start_plus_sixteen_and_no_other_object_has_one() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let visible = visible_heap(device, CBV_SRV_UAV, 3, 7301);
    let samplers = visible_heap(device, SAMPLER, 2, 7302);
    let hidden = heap(device, CBV_SRV_UAV, 2, 7303);
    assert!(
        start(visible) >= SERVED_BASE && (start(visible) - SERVED_BASE).is_multiple_of(SPAN),
        "a span of its own"
    );
    assert_eq!(gpu_start(visible), start(visible) + SERVED_GPU_OFFSET);
    assert_eq!(
        gpu_start(samplers),
        start(samplers) + SERVED_GPU_OFFSET,
        "a sampler heap's too"
    );
    assert_eq!(gpu_start(hidden), 0, "a heap not shader visible has none");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `visible` is a heap the serving glue served, whose GPU start entry is called with another of its objects.
    let others = unsafe {
        [
            desc_gpu_start_as(visible, device),
            desc_gpu_start_as(visible, hidden),
        ]
    };
    assert_eq!(others, [0, 0], "a device, a heap not shader visible: none");
}

#[test]
fn a_gpu_descriptor_reaches_the_implementation_as_its_heap_and_index_of_a_shader_visible_heap_of_any_type()
 {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let visible = visible_heap(device, CBV_SRV_UAV, 3, 7311);
    let samplers = visible_heap(device, SAMPLER, 2, 7312);
    let g = gpu_start(visible);
    assert_eq!(
        set_table(list, 3, g + SERVED_INCREMENT),
        table_line(3, 7311, 1)
    );
    assert_eq!(
        set_table(list, 0, g + 2 * SERVED_INCREMENT),
        table_line(0, 7311, 2),
        "the last"
    );
    assert_eq!(
        set_table(list, 1, gpu_start(samplers)),
        table_line(1, 7312, 0),
        "a sampler table"
    );
}

#[test]
fn a_gpu_descriptor_past_its_heap_of_a_heap_not_shader_visible_or_a_cpu_one_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let visible = visible_heap(device, CBV_SRV_UAV, 3, 7321);
    let hidden = heap(device, CBV_SRV_UAV, 3, 7322);
    let g = gpu_start(visible);
    let none: Vec<String> = Vec::new();
    assert_eq!(
        set_table(list, 0, g + 3 * SERVED_INCREMENT),
        none,
        "one past the count"
    );
    assert_eq!(set_table(list, 0, g + 1), none, "between two descriptors");
    assert_eq!(
        set_table(list, 0, start(visible) + SERVED_INCREMENT),
        none,
        "a CPU descriptor of the same heap"
    );
    assert_eq!(
        set_table(
            list,
            0,
            start(hidden) + SERVED_GPU_OFFSET + SERVED_INCREMENT
        ),
        none,
        "a heap not shader visible"
    );
    assert_eq!(set_table(list, 0, 0), none, "zero");
    assert_eq!(set_table(list, 0, u64::MAX), none);
    assert_eq!(
        set_table(list, 0, g + SERVED_INCREMENT),
        table_line(0, 7321, 1),
        "the same heap's own GPU descriptor"
    );
    assert_eq!(release(visible), 0, "the heap's last reference");
    assert_eq!(
        set_table(list, 0, g + SERVED_INCREMENT),
        none,
        "a heap no longer alive"
    );
}

#[test]
fn a_gpu_descriptor_passes_only_with_the_same_device_on_both_sides_alive() {
    let _serial = serial();
    let served = Served::new();
    let gone = served.device();
    let device = served.device();
    let alive = list(device);
    let orphan = list(gone);
    let mine = visible_heap(device, CBV_SRV_UAV, 2, 7331);
    let theirs = visible_heap(gone, CBV_SRV_UAV, 2, 7332);
    let (m, t) = (gpu_start(mine), gpu_start(theirs));
    let none: Vec<String> = Vec::new();
    assert_eq!(
        set_table(alive, 0, m + SERVED_INCREMENT),
        table_line(0, 7331, 1),
        "same device"
    );
    assert_eq!(
        set_table(orphan, 0, t + SERVED_INCREMENT),
        table_line(0, 7332, 1),
        "same device, the other one"
    );
    assert_eq!(
        set_table(alive, 0, t + SERVED_INCREMENT),
        none,
        "another device's heap"
    );
    assert_eq!(
        set_table(orphan, 0, m + SERVED_INCREMENT),
        none,
        "another device's list"
    );
    assert_eq!(
        release(gone),
        0,
        "the device's last reference: its list and heap hold none"
    );
    assert_eq!(
        set_table(orphan, 0, m + SERVED_INCREMENT),
        none,
        "a list with no device"
    );
    assert_eq!(
        set_table(alive, 0, t + SERVED_INCREMENT),
        none,
        "a heap with no device"
    );
    assert_eq!(
        set_table(orphan, 0, t + SERVED_INCREMENT),
        none,
        "no device on either side"
    );
}

#[test]
fn a_shader_visible_rtv_or_dsv_heap_has_no_gpu_start_and_no_gpu_descriptor() {
    let _serial = serial();
    // d3d12.h's D3D12_DESCRIPTOR_HEAP_FLAGS: the shader-visible flag on an RTV or DSV heap is invalid.
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let none: Vec<String> = Vec::new();
    for (heap_type, identity) in [(RTV, 7341), (DSV, 7342)] {
        let invalid = visible_heap(device, heap_type, 2, identity);
        assert_eq!(gpu_start(invalid), 0, "type {heap_type}: no GPU start");
        assert_eq!(
            set_table(
                list,
                0,
                start(invalid) + SERVED_GPU_OFFSET + SERVED_INCREMENT
            ),
            none,
            "type {heap_type}: no GPU descriptor"
        );
    }
}

#[test]
fn an_object_of_any_kind_a_list_maker_makes_while_its_device_is_released_is_refused() {
    let _serial = serial();
    // CreateCommandList through the serving glue, asked for each kind but the device's while another holder releases the
    // device's last reference (the serving glue's allocator does not hold its device): refused and given back.
    let served = Served::new();
    // (Each allocator of its own identity: the serving glue serves objects the implementation holds equal as one.)
    for (riid, identity) in EVERY_KIND_BUT_THE_DEVICE.into_iter().zip(7891..) {
        let device = served.device();
        let allocator = made_by(
            device,
            identity,
            desc_create_by_allocator,
            &ids::IID_ID3D12_COMMAND_ALLOCATOR,
        );
        let address = device.expose_provenance();
        during_next(ID3D12_DEVICE_CREATE_COMMAND_LIST, move || {
            assert_eq!(
                release(core::ptr::with_exposed_provenance_mut(address)),
                0,
                "the device's last reference"
            )
        });
        let before = live();
        let mut made: Raw = null_mut();
        #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
        // SAFETY: `device` is a device the serving glue served, released only during the call, `allocator` its allocator;
        // the id and the out-pointer are ours.
        let status =
            unsafe { desc_create_list_with(device, allocator, iid(riid).as_ptr(), &raw mut made) };
        assert_eq!(
            (status, made.is_null()),
            (E_NOINTERFACE, true),
            "{riid:?}: refused"
        );
        assert_eq!(
            live(),
            before - 1,
            "{riid:?}: the object given back, and the device with it"
        );
    }
}

/// The interface ids of every kind of Direct3D 12's set but the device (each kind the device line judges by its device).
const EVERY_KIND_BUT_THE_DEVICE: [&Guid; 9] = [
    &ids::IID_ID3D12_COMMAND_ALLOCATOR,
    &ids::IID_ID3D12_COMMAND_QUEUE,
    &ids::IID_ID3D12_DESCRIPTOR_HEAP,
    &ids::IID_ID3D12_FENCE,
    &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    &ids::IID_ID3D12_PIPELINE_STATE,
    &ids::IID_ID3D12_QUERY_HEAP,
    &ids::IID_ID3D12_RESOURCE,
    &ids::IID_ID3D12_ROOT_SIGNATURE,
];

#[test]
fn an_object_whose_device_is_released_during_its_making_is_refused() {
    let _serial = serial();
    // Another holder of the device releases its last reference while the device's method runs: the object made has no
    // device to record, and is refused and given back.
    let served = Served::new();
    let release_during = |place: &'static str, device: Raw| {
        let address = device.expose_provenance();
        during_next(place, move || {
            assert_eq!(
                release(core::ptr::with_exposed_provenance_mut(address)),
                0,
                "{place}: the device's last reference"
            )
        });
    };
    let device = served.device();
    let mut allocator: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_by_allocator(
            device,
            iid(&ids::IID_ID3D12_COMMAND_ALLOCATOR).as_ptr(),
            &raw mut allocator,
        )
    };
    assert_eq!(status, 0, "an allocator");
    let before = live();
    release_during(ID3D12_DEVICE_CREATE_COMMAND_LIST, device);
    let mut list: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above, `allocator` an allocator the serving glue served.
    let status = unsafe {
        desc_create_list_with(
            device,
            allocator,
            iid(&ids::IID_ID3D12_GRAPHICS_COMMAND_LIST).as_ptr(),
            &raw mut list,
        )
    };
    assert_eq!((status, list.is_null()), (E_NOINTERFACE, true), "a list");
    assert_eq!(
        live(),
        before - 1,
        "the list given back, and the device with it"
    );
    let device = served.device();
    let numbered = heaps_numbered();
    release_during(ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP, device);
    let mut heap: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above.
    let status = unsafe {
        desc_create_heap(
            device,
            RTV,
            2,
            iid(&ids::IID_ID3D12_DESCRIPTOR_HEAP).as_ptr(),
            &raw mut heap,
        )
    };
    assert_eq!((status, heap.is_null()), (E_NOINTERFACE, true), "a heap");
    assert_eq!(heaps_numbered(), numbered, "its number given back");
    let device = served.device();
    let ranged = buffers_ranged();
    release_during(ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE, device);
    let mut buffer: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above.
    let status = unsafe {
        addr_create_resource(
            device,
            BUFFER,
            256,
            iid(&ids::IID_ID3D12_RESOURCE).as_ptr(),
            &raw mut buffer,
        )
    };
    assert_eq!(
        (status, buffer.is_null()),
        (E_NOINTERFACE, true),
        "a buffer"
    );
    assert_eq!(buffers_ranged(), ranged, "its range given back");
}

// ---- The calling glue, over the stand-in.

/// The calling glue over the stand-in d3d12.dll.
fn system() -> SystemDirect3D12 {
    #[expect(unsafe_code, reason = "the calling glue over descriptors.c's stand-in")]
    // SAFETY: `standin_create_device` is the stand-in's D3D12CreateDevice, which takes what d3d12.h's export takes.
    unsafe {
        SystemDirect3D12::new(Library {
            d_3d12_create_device: standin_create_device,
        })
    }
}

fn desc(heap_type: i32, count: u32) -> DescriptorHeapDesc {
    DescriptorHeapDesc {
        type_: DescriptorHeapType(heap_type),
        num_descriptors: count,
        flags: DescriptorHeapFlags(0),
        node_mask: 0,
    }
}

fn system_device(api: &SystemDirect3D12) -> SystemDevice<SystemDirect3D12> {
    match api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_DEVICE) {
        Ok(UnknownObject::Device(device)) => device,
        _ => panic!("the stand-in's device"),
    }
}

fn system_heap(
    device: &SystemDevice<SystemDirect3D12>,
    heap_type: i32,
    count: u32,
) -> SystemDescriptorHeap<SystemDirect3D12> {
    match device.create_descriptor_heap(&desc(heap_type, count), &ids::IID_ID3D12_DESCRIPTOR_HEAP) {
        Ok(UnknownObject::DescriptorHeap(heap)) => heap,
        _ => panic!("the stand-in's heap"),
    }
}

fn system_visible_heap(
    device: &SystemDevice<SystemDirect3D12>,
    heap_type: i32,
    count: u32,
) -> SystemDescriptorHeap<SystemDirect3D12> {
    let visible = DescriptorHeapDesc {
        flags: DescriptorHeapFlags(SHADER_VISIBLE),
        ..desc(heap_type, count)
    };
    match device.create_descriptor_heap(&visible, &ids::IID_ID3D12_DESCRIPTOR_HEAP) {
        Ok(UnknownObject::DescriptorHeap(heap)) => heap,
        _ => panic!("the stand-in's shader-visible heap"),
    }
}

#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn heap_gpu_start(heap: &SystemDescriptorHeap<SystemDirect3D12>) -> u64 {
    // SAFETY: the heap's pointer is a stand-in heap, live while `heap` is.
    unsafe { standin_heap_gpu_start(heap.raw()) }
}

fn system_list(
    device: &SystemDevice<SystemDirect3D12>,
) -> SystemGraphicsCommandList<SystemDirect3D12> {
    let Ok(UnknownObject::CommandAllocator(allocator)) =
        device.create_command_allocator(CommandListType(0), &ids::IID_ID3D12_COMMAND_ALLOCATOR)
    else {
        panic!("an allocator")
    };
    match device.create_command_list(
        0,
        CommandListType(0),
        &allocator,
        None,
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) {
        Ok(UnknownObject::GraphicsCommandList(list)) => list,
        _ => panic!("the stand-in's list"),
    }
}

#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn heap_start(heap: &SystemDescriptorHeap<SystemDirect3D12>) -> u64 {
    // SAFETY: the heap's pointer is a stand-in heap, live while `heap` is.
    unsafe { standin_heap_start(heap.raw()) }
}

/// The `at`th descriptor the stand-in was passed since it last forgot.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn system_received(at: u32) -> u64 {
    // SAFETY: the stand-in's record, read on the test's one thread.
    unsafe { standin_received(at) }
}

/// What the stand-in was passed during `call`: each descriptor, in order.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn received_by_the_system(call: impl FnOnce()) -> Vec<u64> {
    // SAFETY: the stand-in's record, forgotten on the test's one thread.
    unsafe { standin_forget() };
    call();
    // SAFETY: the stand-in's record, read on the test's one thread.
    let count = unsafe { standin_received_count() };
    (0..count).map(system_received).collect()
}

fn d(
    heap: &SystemDescriptorHeap<SystemDirect3D12>,
    index: u32,
) -> Descriptor<'_, SystemDirect3D12> {
    Descriptor { heap, index }
}

/// Returns a view's description of the dimension `dimension`, whose every member is zeros.
fn view_of(dimension: SrvDimension) -> structures::ShaderResourceViewDesc {
    let anonymous = structures::ShaderResourceViewDescAnonymous {
        buffer: structures::BufferSrv {
            first_element: 0,
            num_elements: 0,
            structure_byte_stride: 0,
            flags: BufferSrvFlags(0),
        },
        texture_1d: structures::Tex1DSrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            resource_min_lod_clamp: 0.0,
        },
        texture_1d_array: structures::Tex1DArraySrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            first_array_slice: 0,
            array_size: 0,
            resource_min_lod_clamp: 0.0,
        },
        texture_2d: structures::Tex2DSrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            plane_slice: 0,
            resource_min_lod_clamp: 0.0,
        },
        texture_2d_array: structures::Tex2DArraySrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            first_array_slice: 0,
            array_size: 0,
            plane_slice: 0,
            resource_min_lod_clamp: 0.0,
        },
        texture_2dms: structures::Tex2DmsSrv {
            unused_field_nothing_to_define: 0,
        },
        texture_2dms_array: structures::Tex2DmsArraySrv {
            first_array_slice: 0,
            array_size: 0,
        },
        texture_3d: structures::Tex3DSrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            resource_min_lod_clamp: 0.0,
        },
        texture_cube: structures::TexcubeSrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            resource_min_lod_clamp: 0.0,
        },
        texture_cube_array: structures::TexcubeArraySrv {
            most_detailed_mip: 0,
            mip_levels: 0,
            first_2d_array_face: 0,
            num_cubes: 0,
            resource_min_lod_clamp: 0.0,
        },
        raytracing_acceleration_structure: structures::RaytracingAccelerationStructureSrv {
            location: 0,
        },
    };
    structures::ShaderResourceViewDesc {
        format: wcontainers_directx_graphics_infrastructure::enumerations::Format(0),
        view_dimension: dimension,
        shader4_component_mapping: 0,
        anonymous,
    }
}

/// A view of an acceleration structure holds an address of the GPU's, which would cross as a number: no glue passes one on, and each passes every other.
///
/// (<https://learn.microsoft.com/windows/win32/api/d3d12/ne-d3d12-d3d12_srv_dimension>, whose twelve values are 0 to 11, the last of such a structure.)
#[test]
fn a_view_that_holds_an_address_is_refused_by_both_glues() {
    let _serial = serial();
    const OF_AN_ADDRESS: i32 = 11;
    let served = Served::new();
    let device = served.device();
    let at = start(heap(device, CBV_SRV_UAV, 2, 7013));
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as `create_rtv`.
    let described = |dimension| {
        received_by_the_implementation(|| unsafe {
            desc_create_srv_described(device, dimension, 0x1_0000, at)
        })
    };
    let api = system();
    let system_device = system_device(&api);
    let heap = system_heap(&system_device, CBV_SRV_UAV, 2);
    for dimension in 0..=OF_AN_ADDRESS + 1 {
        let is_passed = usize::from(dimension != OF_AN_ADDRESS);
        assert_eq!(described(dimension).len(), is_passed, "served, {dimension}");
        let received = received_by_the_system(|| {
            system_device.create_shader_resource_view(
                None,
                Some(&view_of(SrvDimension(dimension))),
                d(&heap, 0),
            )
        });
        assert_eq!(
            received,
            vec![heap_start(&heap); is_passed],
            "called, {dimension}"
        );
    }
}

#[test]
fn the_system_is_passed_the_heaps_start_plus_the_index_times_its_own_increment() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let rtv = system_heap(&device, RTV, 3);
    let cbv = system_heap(&device, CBV_SRV_UAV, 2);
    let r = heap_start(&rtv);
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&rtv, 0))),
        [r]
    );
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&rtv, 2))),
        [r + 2 * STAND_IN_RTV],
        "the last"
    );
    assert_eq!(
        received_by_the_system(|| device.create_shader_resource_view(None, None, d(&cbv, 1))),
        [heap_start(&cbv) + STAND_IN_CBV_SRV_UAV]
    );
}

#[test]
fn the_calling_glue_refuses_a_descriptor_past_its_heap_of_another_type_or_device_or_heap_it_did_not_record()
 {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let rtv = system_heap(&device, RTV, 3);
    let dsv = system_heap(&device, DSV, 2);
    let theirs = system_heap(&other, RTV, 3);
    let theirs_cbv = system_heap(&other, CBV_SRV_UAV, 2);
    let none: [u64; 0] = [];
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&rtv, 3))),
        none,
        "one past the count"
    );
    assert_eq!(
        received_by_the_system(|| device.create_shader_resource_view(
            None,
            None,
            d(&theirs_cbv, 1)
        )),
        none,
        "an SRV into another device's heap"
    );
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&rtv, u32::MAX))),
        none
    );
    assert_eq!(
        received_by_the_system(|| device.create_shader_resource_view(None, None, d(&rtv, 1))),
        none,
        "an SRV into an RTV heap"
    );
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&dsv, 1))),
        none,
        "an RTV into a DSV heap"
    );
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&theirs, 1))),
        none,
        "another device's heap"
    );
    // A heap another method made: no record of its start, count or type.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_HEAP)
    };
    let Ok(UnknownObject::DescriptorHeap(unrecorded)) =
        device.create_command_allocator(CommandListType(0), &ids::IID_ID3D12_DESCRIPTOR_HEAP)
    else {
        panic!("a heap by another method")
    };
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&unrecorded, 0))),
        none,
        "a heap no CreateDescriptorHeap made"
    );
    // A heap whose start the system answers as zero.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    unsafe {
        standin_zero_start_next()
    };
    let zero = system_heap(&device, RTV, 3);
    assert_eq!(
        received_by_the_system(|| device.create_render_target_view(None, None, d(&zero, 0))),
        none,
        "a heap of no memory"
    );
}

#[test]
fn the_calling_glue_passes_a_lists_own_devices_descriptors_as_an_array() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let list = system_list(&device);
    let rtv = system_heap(&device, RTV, 3);
    let dsv = system_heap(&device, DSV, 2);
    let (r, s) = (heap_start(&rtv), heap_start(&dsv));
    assert_eq!(
        received_by_the_system(|| list.clear_render_target_view(d(&rtv, 1), &[0.0; 4], &[])),
        [r + STAND_IN_RTV]
    );
    assert_eq!(
        received_by_the_system(
            || list.om_set_render_targets(&[d(&rtv, 0), d(&rtv, 2)], Some(d(&dsv, 1)))
        ),
        [r, r + 2 * STAND_IN_RTV]
    );
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's record, on the test's one thread.
    let (count, range, depth, null) = unsafe {
        (
            standin_om_count(),
            standin_om_range(),
            standin_om_depth(),
            standin_om_handles_null(),
        )
    };
    assert_eq!(
        (count, range, depth, null),
        (2, 0, s + STAND_IN_DSV, 0),
        "two, an array (FALSE) given, the depth stencil view's"
    );
    assert_eq!(
        received_by_the_system(|| list.om_set_render_targets(&[], None)),
        [0_u64; 0]
    );
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    let (count, range, depth, null) = unsafe {
        (
            standin_om_count(),
            standin_om_range(),
            standin_om_depth(),
            standin_om_handles_null(),
        )
    };
    assert_eq!(
        (count, range, depth, null),
        (0, 0, 0, 1),
        "none: no array (null, as the header's _In_opt_ allows), no depth stencil view"
    );
}

#[test]
fn the_calling_glue_refuses_a_lists_descriptor_past_its_heap_of_another_type_or_device_and_more_than_eight()
 {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let rtv = system_heap(&device, RTV, 3);
    let dsv = system_heap(&device, DSV, 2);
    let theirs = system_heap(&other, RTV, 3);
    let their_dsv = system_heap(&other, DSV, 2);
    let nine = system_heap(&device, RTV, 9);
    let none: [u64; 0] = [];
    let refused = |call: &dyn Fn()| {
        let passed = received_by_the_system(call);
        #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
        // SAFETY: the stand-in's record, on the test's one thread.
        let range = unsafe { standin_om_range() };
        (passed, range)
    };
    assert_eq!(
        refused(&|| list.clear_render_target_view(d(&theirs, 1), &[0.0; 4], &[])),
        (none.to_vec(), -1),
        "another device's heap"
    );
    assert_eq!(
        refused(&|| list.clear_render_target_view(d(&dsv, 1), &[0.0; 4], &[])),
        (none.to_vec(), -1),
        "a DSV descriptor cleared"
    );
    assert_eq!(
        refused(&|| list.om_set_render_targets(&[d(&rtv, 0), d(&rtv, 3)], None)),
        (none.to_vec(), -1),
        "the second past the heap"
    );
    assert_eq!(
        refused(&|| list.om_set_render_targets(&[d(&rtv, 0)], Some(d(&rtv, 1)))),
        (none.to_vec(), -1),
        "an RTV as the depth stencil view's"
    );
    assert_eq!(
        refused(&|| list.om_set_render_targets(&[d(&theirs, 0)], None)),
        (none.to_vec(), -1),
        "another device's render target"
    );
    assert_eq!(
        refused(&|| list.om_set_render_targets(&[d(&rtv, 0)], Some(d(&their_dsv, 1)))),
        (none.to_vec(), -1),
        "another device's DSV heap as the depth stencil view's"
    );
    let all: Vec<Descriptor<'_, SystemDirect3D12>> = (0..9).map(|at| d(&nine, at)).collect();
    assert_eq!(
        refused(&|| list.om_set_render_targets(&all, None)),
        (none.to_vec(), -1),
        "nine, past D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT"
    );
    assert_eq!(
        received_by_the_system(|| list.om_set_render_targets(&all[..8], None)).len(),
        8,
        "eight, the most"
    );
    // A list the library's export made: no device made it.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_LIST)
    };
    let Ok(UnknownObject::GraphicsCommandList(orphan)) = api.create_device(
        None,
        FeatureLevel(0xb000),
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) else {
        panic!("a list by the export")
    };
    assert_eq!(
        refused(&|| orphan.clear_render_target_view(d(&rtv, 1), &[0.0; 4], &[])),
        (none.to_vec(), -1),
        "a list no device made"
    );
}

// ---- Both glues, over the recorder.

#[test]
fn a_list_any_method_of_the_device_makes_passes_the_devices_descriptors_through_both_glues() {
    let _serial = serial();
    use wcontainers_direct3d_12::enumerations as kinds;
    use wcontainers_direct3d_12::structures as data;
    use wcontainers_directx_graphics_infrastructure as dxgi;
    // Every method of the device that hands out an object by interface id, asked for a list (the recorder answers the kind
    // the id names): each list records the device that made it, in both glues, and so clears a descriptor of that
    // device's heap.
    let api = wcontainers_direct3d_12_direct::served(Recorder);
    let device = system_device(&api);
    answer_next(7091);
    let rtv = system_heap(&device, RTV, 2);
    let Ok(UnknownObject::CommandAllocator(allocator)) =
        device.create_command_allocator(CommandListType(0), &ids::IID_ID3D12_COMMAND_ALLOCATOR)
    else {
        panic!("an allocator")
    };
    let list_id = &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST;
    let queue = data::CommandQueueDesc {
        type_: CommandListType(0),
        priority: 0,
        flags: kinds::CommandQueueFlags(0),
        node_mask: 0,
    };
    let heap_properties = data::HeapProperties {
        type_: kinds::HeapType(1),
        cpu_page_property: kinds::CpuPageProperty(0),
        memory_pool_preference: kinds::MemoryPool(0),
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let buffer = data::ResourceDesc {
        dimension: kinds::ResourceDimension(1),
        alignment: 0,
        width: 256,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: dxgi::enumerations::Format(0),
        sample_desc: dxgi::structures::SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: kinds::TextureLayout(1),
        flags: kinds::ResourceFlags(0),
    };
    let queries = data::QueryHeapDesc {
        type_: kinds::QueryHeapType(0),
        count: 1,
        node_mask: 0,
    };
    let made = [
        (
            "CreateCommandQueue",
            device.create_command_queue(&queue, list_id),
        ),
        (
            "CreateCommandAllocator",
            device.create_command_allocator(CommandListType(0), list_id),
        ),
        (
            "CreateCommandList",
            device.create_command_list(0, CommandListType(0), &allocator, None, list_id),
        ),
        (
            "CreateDescriptorHeap",
            device.create_descriptor_heap(&desc(RTV, 1), list_id),
        ),
        (
            "CreateRootSignature",
            device.create_root_signature(0, &[1, 2, 3], list_id),
        ),
        (
            "CreateCommittedResource",
            device.create_committed_resource(
                &heap_properties,
                kinds::HeapFlags(0),
                &buffer,
                kinds::ResourceStates(0),
                None,
                list_id,
            ),
        ),
        (
            "CreateFence",
            device.create_fence(0, kinds::FenceFlags(0), list_id),
        ),
        (
            "CreateQueryHeap",
            device.create_query_heap(&queries, list_id),
        ),
    ];
    let cleared = vec!["ID3D12GraphicsCommandList::ClearRenderTargetView(render_target_view=\"#direct3d_12::DescriptorHeap@7091 at 1\", color_rgba=[0.0, 0.0, 0.0, 0.0], rects=[])".to_string()];
    for (method, made) in made {
        let Ok(UnknownObject::GraphicsCommandList(list)) = made else {
            panic!("{method}: a list")
        };
        assert_eq!(
            received_by_the_implementation(|| list.clear_render_target_view(
                d(&rtv, 1),
                &[0.0; 4],
                &[]
            )),
            cleared,
            "a list {method} made"
        );
    }
}

#[test]
fn an_object_any_method_of_the_device_makes_while_the_device_is_released_is_refused_through_both_glues()
 {
    let _serial = serial();
    use wcontainers_component_object_model::constants::E_NOINTERFACE as REFUSED;
    use wcontainers_direct3d_12::enumerations as kinds;
    use wcontainers_direct3d_12::structures as data;
    use wcontainers_direct3d_12_direct::SystemCommandAllocator;
    // Each method of the device that hands out an object, asked for a list (and the line's makers for their own kind),
    // while the device's last reference is released during the call: the object has no device to record, and the
    // serving glue refuses it (E_NOINTERFACE) and gives it back. CreateCommandList takes an allocator of the device, which
    // holds the device (the calling glue's objects hold the device that made them): its last reference is not released
    // during the call, and the list is made.
    let api = wcontainers_direct3d_12_direct::served(Recorder);
    let queue = data::CommandQueueDesc {
        type_: CommandListType(0),
        priority: 0,
        flags: kinds::CommandQueueFlags(0),
        node_mask: 0,
    };
    let properties = data::HeapProperties {
        type_: kinds::HeapType(2),
        cpu_page_property: kinds::CpuPageProperty(0),
        memory_pool_preference: kinds::MemoryPool(0),
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let buffer = data::ResourceDesc {
        dimension: kinds::ResourceDimension(BUFFER),
        alignment: 0,
        width: 256,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: wcontainers_directx_graphics_infrastructure::enumerations::Format(0),
        sample_desc: wcontainers_directx_graphics_infrastructure::structures::SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: kinds::TextureLayout(1),
        flags: kinds::ResourceFlags(0),
    };
    let queries = data::QueryHeapDesc {
        type_: kinds::QueryHeapType(0),
        count: 1,
        node_mask: 0,
    };
    type Make<'a> = dyn Fn(
            &SystemDevice<SystemDirect3D12>,
            Option<&SystemCommandAllocator<SystemDirect3D12>>,
        ) -> Result<
            UnknownObject<SystemDirect3D12>,
            wcontainers_component_object_model::structures::HResult,
        > + 'a;
    // Each asked for every kind but the device (each a kind the device line judges by its device).
    for riid in EVERY_KIND_BUT_THE_DEVICE {
        let makers: [(&'static str, Box<Make<'_>>); 13] = [
            (
                ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
                Box::new(|device, _| device.create_command_queue(&queue, riid)),
            ),
            (
                ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
                Box::new(|device, _| device.create_command_allocator(CommandListType(0), riid)),
            ),
            (
                ID3D12_DEVICE_CREATE_COMMAND_LIST,
                Box::new(|device, allocator| {
                    device.create_command_list(
                        0,
                        CommandListType(0),
                        allocator.expect("an allocator"),
                        None,
                        riid,
                    )
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                Box::new(|device, _| device.create_descriptor_heap(&desc(RTV, 1), riid)),
            ),
            (
                ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
                Box::new(|device, _| {
                    device.create_descriptor_heap(&desc(RTV, 1), &ids::IID_ID3D12_DESCRIPTOR_HEAP)
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                Box::new(|device, _| device.create_root_signature(0, &[1, 2, 3], riid)),
            ),
            (
                ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                Box::new(|device, _| {
                    device.create_root_signature(0, &[1, 2, 3], &ids::IID_ID3D12_ROOT_SIGNATURE)
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                Box::new(|device, _| {
                    device.create_graphics_pipeline_state(&graphics_desc(None), riid)
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                Box::new(|device, _| {
                    device.create_compute_pipeline_state(&compute_desc(None), riid)
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                Box::new(|device, _| {
                    device.create_committed_resource(
                        &properties,
                        kinds::HeapFlags(0),
                        &buffer,
                        kinds::ResourceStates(0),
                        None,
                        riid,
                    )
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
                Box::new(|device, _| {
                    device.create_committed_resource(
                        &properties,
                        kinds::HeapFlags(0),
                        &buffer,
                        kinds::ResourceStates(0),
                        None,
                        &ids::IID_ID3D12_RESOURCE,
                    )
                }),
            ),
            (
                ID3D12_DEVICE_CREATE_FENCE,
                Box::new(|device, _| device.create_fence(0, kinds::FenceFlags(0), riid)),
            ),
            (
                ID3D12_DEVICE_CREATE_QUERY_HEAP,
                Box::new(|device, _| device.create_query_heap(&queries, riid)),
            ),
        ];
        for (place, make) in &makers {
            let device = system_device(&api);
            let takes_allocator = *place == ID3D12_DEVICE_CREATE_COMMAND_LIST;
            let allocator = takes_allocator.then(|| {
                match device.create_command_allocator(
                    CommandListType(0),
                    &ids::IID_ID3D12_COMMAND_ALLOCATOR,
                ) {
                    Ok(UnknownObject::CommandAllocator(allocator)) => allocator,
                    _ => panic!("an allocator"),
                }
            });
            let address = device.raw().expose_provenance();
            let left = u32::from(takes_allocator);
            during_next(place, move || {
                assert_eq!(
                    release(core::ptr::with_exposed_provenance_mut(address)),
                    left,
                    "the device's last reference, or all but the allocator's"
                )
            });
            let made = make(&device, allocator.as_ref());
            // The device's one reference was the calling glue's, released during the call.
            core::mem::forget(device);
            if takes_allocator {
                assert!(
                    made.is_ok(),
                    "{place}: the allocator holds the device, and the list is made"
                );
            } else {
                assert!(
                    matches!(made, Err(status) if status == REFUSED),
                    "{place}: refused"
                );
            }
        }
    }
}

#[test]
fn the_system_is_passed_a_shader_visible_heaps_gpu_start_plus_the_index_times_its_increment() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let list = system_list(&device);
    let visible = system_visible_heap(&device, CBV_SRV_UAV, 3);
    let samplers = system_visible_heap(&device, SAMPLER, 2);
    let g = heap_gpu_start(&visible);
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(2, d(&visible, 1))),
        [g + STAND_IN_CBV_SRV_UAV]
    );
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's record, on the test's one thread.
    let root = unsafe { standin_table_index() };
    assert_eq!(root, 2, "the root parameter index passed on");
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(0, d(&visible, 2))),
        [g + 2 * STAND_IN_CBV_SRV_UAV],
        "the last"
    );
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(1, d(&samplers, 1))),
        [heap_gpu_start(&samplers) + STAND_IN_SAMPLER],
        "a sampler table"
    );
}

#[test]
fn the_calling_glue_refuses_a_gpu_descriptor_past_its_heap_of_a_heap_not_shader_visible_or_of_another_device()
 {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let visible = system_visible_heap(&device, CBV_SRV_UAV, 3);
    let hidden = system_heap(&device, CBV_SRV_UAV, 3);
    let theirs = system_visible_heap(&other, CBV_SRV_UAV, 3);
    let none: [u64; 0] = [];
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(0, d(&visible, 3))),
        none,
        "one past the count"
    );
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(0, d(&hidden, 1))),
        none,
        "a heap not shader visible"
    );
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(0, d(&theirs, 1))),
        none,
        "another device's heap"
    );
    let theirs_list = system_list(&other);
    assert_eq!(
        received_by_the_system(|| theirs_list.set_graphics_root_descriptor_table(0, d(&visible, 1))),
        none,
        "another device's list"
    );
    assert_eq!(
        received_by_the_system(|| theirs_list.set_graphics_root_descriptor_table(0, d(&theirs, 1))),
        [heap_gpu_start(&theirs) + STAND_IN_CBV_SRV_UAV],
        "its own"
    );
    // A heap whose start the system answers as zero: no record, CPU or GPU.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_zero_start_next()
    };
    let zero = system_visible_heap(&device, CBV_SRV_UAV, 3);
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_descriptor_table(0, d(&zero, 0))),
        none,
        "a heap of no memory"
    );
    // An RTV or DSV heap made with the shader-visible flag, which is invalid on them: the stand-in answers a GPU start for
    // every heap, so only the glue's own reading of the description refuses.
    for heap_type in [RTV, DSV] {
        let invalid = system_visible_heap(&device, heap_type, 3);
        assert_eq!(
            received_by_the_system(|| list.set_graphics_root_descriptor_table(0, d(&invalid, 1))),
            none,
            "type {heap_type} shader visible"
        );
    }
}

#[test]
fn every_stand_in_object_is_given_back() {
    let _serial = serial();
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's count, read on the test's one thread.
    let before = unsafe { standin_live() };
    {
        let api = system();
        let device = system_device(&api);
        let list = system_list(&device);
        let rtv = system_heap(&device, RTV, 3);
        list.clear_render_target_view(d(&rtv, 1), &[0.0; 4], &[]);
        let buffer = system_resource(&device, BUFFER, 256);
        list.set_graphics_root_constant_buffer_view(0, ga(&buffer, 16));
    }
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    let after = unsafe { standin_live() };
    assert_eq!(
        after, before,
        "every object the calling glue held, and the device each recorded, given back"
    );
}

// ---- The GPU address line.

#[expect(
    unsafe_code,
    reason = "descriptors.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn addr_create_resource(
        device: Raw,
        dimension: i32,
        width: u64,
        riid: *const u8,
        out: *mut Raw,
    ) -> i32;
    fn addr_address_as(resource: Raw, this: Raw) -> u64;
    fn addr_root_view(list: Raw, slot: u32, index: u32, address: u64);
    fn addr_vertex_buffers(
        list: Raw,
        start: u32,
        count: u32,
        addresses: *const u64,
        sizes: *const u32,
    );
    fn addr_index_buffer(list: Raw, given: i32, address: u64, size: u32);
    fn addr_stream_output(list: Raw, start: u32, address: u64, size: u64, filled: u64);
    fn standin_resource_address(resource: Raw) -> u64;
}

/// Where the serving glue's first buffer may start, and how it aligns each: as addresses.rs's design states it, above every
/// 32-bit number, at D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT (64 KiB), as d3d12.h aligns a buffer.
const ADDRESS_BASE: u64 = 4_294_967_296;
const ALIGNMENT: u64 = 65_536;
/// D3D12_RESOURCE_DIMENSION: a buffer, a 2D texture.
const BUFFER: i32 = 1;
const TEXTURE_2D: i32 = 3;
/// The list's slots of the root views (d3d12.h): SetComputeRootConstantBufferView, SetGraphicsRootConstantBufferView,
/// SetComputeRootUnorderedAccessView.
const COMPUTE_CBV: u32 = 37;
const GRAPHICS_CBV: u32 = 38;
const COMPUTE_UAV: u32 = 41;
/// The stand-in's resource kind (descriptors.c).
const STAND_IN_RESOURCE: i32 = 4;
/// E_OUTOFMEMORY, as C receives it.
const E_OUTOFMEMORY: i32 = wcontainers_component_object_model::constants::E_OUTOFMEMORY.0;
/// DXGI_FORMAT_R16_UINT, the index format descriptors.c passes.
const R16_UINT: i32 = 57;

/// A committed resource of the serving glue's, of `dimension`, `width` bytes, the recorder's of identity `identity`.
fn resource(device: Raw, dimension: i32, width: u64, identity: u64) -> Raw {
    answer_next(identity);
    let mut resource: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        addr_create_resource(
            device,
            dimension,
            width,
            iid(&ids::IID_ID3D12_RESOURCE).as_ptr(),
            &raw mut resource,
        )
    };
    assert_eq!(status, 0, "a resource");
    resource
}

/// The GPU address the serving glue answers for `resource`.
#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn address(resource: Raw) -> u64 {
    // SAFETY: `resource` is a resource the serving glue served.
    unsafe { addr_address_as(resource, resource) }
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn root_view(list: Raw, slot: u32, index: u32, address: u64) -> Vec<String> {
    // SAFETY: `list` is a list the serving glue served; an address is a number.
    received_by_the_implementation(|| unsafe { addr_root_view(list, slot, index, address) })
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn vertex(list: Raw, start: u32, views: &[(u64, u32)]) -> Vec<String> {
    let (addresses, sizes): (Vec<u64>, Vec<u32>) = views.iter().copied().unzip();
    let count = u32::try_from(views.len()).expect("a few views");
    // SAFETY: as `root_view`; the arrays hold `count` each.
    received_by_the_implementation(|| unsafe {
        addr_vertex_buffers(list, start, count, addresses.as_ptr(), sizes.as_ptr())
    })
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn index(list: Raw, view: Option<(u64, u32)>) -> Vec<String> {
    let (address, size) = view.unwrap_or_default();
    // SAFETY: as `root_view`.
    received_by_the_implementation(|| unsafe {
        addr_index_buffer(list, i32::from(view.is_some()), address, size)
    })
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn stream(list: Raw, start: u32, address: u64, size: u64, filled: u64) -> Vec<String> {
    // SAFETY: as `root_view`.
    received_by_the_implementation(|| unsafe {
        addr_stream_output(list, start, address, size, filled)
    })
}

/// A GPU address as the recorder names it: its buffer's identity and its offset.
fn at(identity: u64, offset: u64) -> String {
    format!("#direct3d_12::Resource@{identity} at byte {offset}")
}

fn root_line(method: &str, index: u32, identity: u64, offset: u64) -> Vec<String> {
    vec![format!(
        "ID3D12GraphicsCommandList::{method}(root_parameter_index={index}, buffer_location={:?})",
        at(identity, offset)
    )]
}

/// Vertex buffer views of (identity, offset, size), each 8 bytes apart (descriptors.c).
fn vertex_line(start: u32, views: &[(u64, u64, u32)]) -> Vec<String> {
    let views: Vec<String> = views.iter().map(|&(identity, offset, size)| format!("VertexBufferView {{ buffer_location: {:?}, size_in_bytes: {size}, stride_in_bytes: 8 }}", at(identity, offset))).collect();
    vec![format!(
        "ID3D12GraphicsCommandList::IASetVertexBuffers(start_slot={start}, views={views:?})"
    )]
}

fn index_line(view: Option<(u64, u64, u32)>) -> Vec<String> {
    let view = view.map(|(identity, offset, size)| format!("IndexBufferView {{ buffer_location: {:?}, size_in_bytes: {size}, format: Format({R16_UINT}) }}", at(identity, offset)));
    vec![format!(
        "ID3D12GraphicsCommandList::IASetIndexBuffer(view={view:?})"
    )]
}

/// A stream output view of (identity, offset, size, the filled size's offset), or one of size zero, whose addresses are
/// unused.
fn stream_line(start: u32, view: Option<(u64, u64, u64, u64)>) -> Vec<String> {
    let view = match view {
        Some((identity, offset, size, filled)) => format!("StreamOutputBufferView {{ buffer_location: Some({:?}), size_in_bytes: {size}, buffer_filled_size_location: Some({:?}) }}", at(identity, offset), at(identity, filled)),
        None => "StreamOutputBufferView { buffer_location: None, size_in_bytes: 0, buffer_filled_size_location: None }".to_string(),
    };
    vec![format!(
        "ID3D12GraphicsCommandList::SOSetTargets(start_slot={start}, views={:?})",
        vec![view]
    )]
}

#[test]
fn a_buffers_gpu_address_is_a_range_of_its_own_and_a_texture_has_none() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let before = buffers_ranged();
    let a = resource(device, BUFFER, 256, 7401);
    let b = resource(device, BUFFER, 65_537, 7402);
    let c = resource(device, BUFFER, 1, 7403);
    let texture = resource(device, TEXTURE_2D, 256, 7404);
    let empty = resource(device, BUFFER, 0, 7405);
    let first = address(a);
    assert!(
        first >= ADDRESS_BASE && first.is_multiple_of(ALIGNMENT),
        "above every 32-bit number, aligned to 64 KiB: {first:#x}"
    );
    assert_eq!(
        address(b),
        first + 65_536,
        "the next 64 KiB after 256 bytes"
    );
    assert_eq!(
        address(c),
        first + 65_536 + 131_072,
        "two blocks of 64 KiB after 65,537 bytes"
    );
    assert_eq!(address(a), first, "asked again, the same");
    assert_eq!(
        address(texture),
        0,
        "zero for a texture, as d3d12.h answers"
    );
    assert_eq!(address(empty), 0, "a buffer of no bytes has none");
    assert_eq!(buffers_ranged(), before + 3, "three buffers ranged");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `a` is a resource the serving glue served, whose entry is called with another of its objects.
    let others = unsafe { addr_address_as(a, device) };
    assert_eq!(others, 0, "a device has none");
    assert_eq!(release(c), 0, "the last reference");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above, with a pointer of a released object of the serving glue's, which it finds by address.
    let released = unsafe { addr_address_as(a, c) };
    assert_eq!(released, 0, "a released buffer has none");
    assert_eq!(
        buffers_ranged(),
        before + 2,
        "the released buffer left the map"
    );
    for gone in [a, b] {
        assert_eq!(release(gone), 0);
    }
    assert_eq!(buffers_ranged(), before);
}

#[test]
fn a_gpu_address_reaches_the_implementation_as_its_buffer_and_offset() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let buffer = resource(device, BUFFER, 256, 7411);
    let s = address(buffer);
    assert_eq!(
        root_view(list, GRAPHICS_CBV, 3, s + 16),
        root_line("SetGraphicsRootConstantBufferView", 3, 7411, 16)
    );
    assert_eq!(
        root_view(list, COMPUTE_CBV, 0, s),
        root_line("SetComputeRootConstantBufferView", 0, 7411, 0),
        "its first byte"
    );
    assert_eq!(
        root_view(list, COMPUTE_UAV, 1, s + 255),
        root_line("SetComputeRootUnorderedAccessView", 1, 7411, 255),
        "its last byte"
    );
    assert_eq!(
        vertex(list, 2, &[(s + 16, 32), (s + 64, 192)]),
        vertex_line(2, &[(7411, 16, 32), (7411, 64, 192)]),
        "the second to its end"
    );
    assert_eq!(
        vertex(list, 0, &[(s + 256, 0)]),
        vertex_line(0, &[(7411, 256, 0)]),
        "no byte, at its end"
    );
    assert_eq!(
        index(list, Some((s, 256))),
        index_line(Some((7411, 0, 256))),
        "the whole buffer"
    );
    assert_eq!(index(list, None), index_line(None), "none");
    assert_eq!(
        stream(list, 1, s + 16, 32, s + 252),
        stream_line(1, Some((7411, 16, 32, 252))),
        "the filled size's 4 bytes to its end"
    );
    // A size of zero: both addresses unused, whatever they are ("can be any value").
    assert_eq!(stream(list, 1, u64::MAX, 0, 5), stream_line(1, None));
    assert_eq!(stream(list, 1, 0, 0, 0), stream_line(1, None));
}

#[test]
fn a_gpu_address_past_its_buffer_or_of_no_live_buffer_is_refused_before_the_implementation() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let buffer = resource(device, BUFFER, 256, 7421);
    let s = address(buffer);
    let none: Vec<String> = Vec::new();
    for (address, what) in [
        (s + 256, "at its width"),
        (s - 1, "below it"),
        (s + 300, "between it and the next range"),
        (0, "null"),
        (u64::MAX, "the largest"),
        (ADDRESS_BASE - 1, "below every range"),
    ] {
        assert_eq!(root_view(list, GRAPHICS_CBV, 0, address), none, "{what}");
    }
    // A root view reads at least one byte: none at the buffer's width, for each of the three.
    for slot in [COMPUTE_CBV, GRAPHICS_CBV, COMPUTE_UAV] {
        assert_eq!(
            root_view(list, slot, 0, s + 256),
            none,
            "slot {slot} at its width"
        );
        assert_eq!(
            root_view(list, slot, 0, s + 255).len(),
            1,
            "slot {slot} at its last byte"
        );
    }
    assert_eq!(
        vertex(list, 0, &[(s + 16, 32), (s + 255, 2)]),
        none,
        "the second view's second byte past its buffer"
    );
    assert_eq!(
        vertex(list, 0, &[(s + 16, 241)]),
        none,
        "241 bytes from 16 of 256"
    );
    assert_eq!(
        index(list, Some((s + 1, 256))),
        none,
        "256 bytes from 1 of 256"
    );
    assert_eq!(
        stream(list, 0, s + 240, 32, s),
        none,
        "its output past the buffer"
    );
    assert_eq!(
        stream(list, 0, s + 224, 33, s),
        none,
        "its output's last byte past the buffer"
    );
    assert_eq!(
        stream(list, 0, s + 224, 32, s),
        stream_line(0, Some((7421, 224, 32, 0))),
        "its output to the buffer's end"
    );
    assert_eq!(
        stream(list, 0, s, 32, s + 253),
        none,
        "its filled size's 4 bytes past the buffer"
    );
    assert_eq!(
        stream(list, 0, s, 32, 0),
        none,
        "a null filled size (the header: it can't be NULL)"
    );
    let gone = resource(device, BUFFER, 256, 7422);
    let g = address(gone);
    assert_eq!(
        root_view(list, GRAPHICS_CBV, 0, g + 16),
        root_line("SetGraphicsRootConstantBufferView", 0, 7422, 16),
        "alive"
    );
    assert_eq!(release(gone), 0, "the last reference");
    assert_eq!(
        root_view(list, GRAPHICS_CBV, 0, g + 16),
        none,
        "no longer alive"
    );
    let later = resource(device, BUFFER, 256, 7423);
    assert!(
        address(later) > g,
        "a later buffer is given a later range, not the dead one's"
    );
    assert_eq!(
        root_view(list, GRAPHICS_CBV, 0, g + 16),
        none,
        "the dead buffer's address finds no later buffer"
    );
}

/// Whether the implementation receives a call of the `method`th (the three root views, vertex, index and stream output
/// buffers) on `list` with the address `address` (16 bytes from it; a stream output's filled size at `filled`).
fn reaches(list: Raw, method: usize, address: u64, filled: u64) -> bool {
    let received = match method {
        0 => root_view(list, COMPUTE_CBV, 0, address),
        1 => root_view(list, GRAPHICS_CBV, 0, address),
        2 => root_view(list, COMPUTE_UAV, 0, address),
        3 => vertex(list, 0, &[(address, 16)]),
        4 => index(list, Some((address, 16))),
        _ => stream(list, 0, address, 16, filled),
    };
    !received.is_empty()
}

#[test]
fn a_gpu_address_passes_only_with_the_same_device_on_both_sides_alive() {
    let _serial = serial();
    let served = Served::new();
    let gone = served.device();
    let device = served.device();
    let alive = list(device);
    let orphan = list(gone);
    let (m, t) = (
        address(resource(device, BUFFER, 256, 7431)),
        address(resource(gone, BUFFER, 256, 7432)),
    );
    for method in 0..6 {
        assert!(
            reaches(alive, method, m + 16, m + 128),
            "method {method}: same device"
        );
        assert!(
            reaches(orphan, method, t + 16, t + 128),
            "method {method}: same device, the other one"
        );
        assert!(
            !reaches(alive, method, t + 16, t + 128),
            "method {method}: another device's buffer"
        );
        assert!(
            !reaches(orphan, method, m + 16, m + 128),
            "method {method}: another device's list"
        );
    }
    assert!(
        !reaches(alive, 5, m + 16, t + 128),
        "a stream output's filled size in another device's buffer"
    );
    assert!(
        !reaches(alive, 5, t + 16, m + 128),
        "its output in another device's buffer"
    );
    assert_eq!(
        release(gone),
        0,
        "the device's last reference: its list and buffer hold none"
    );
    for method in 0..6 {
        assert!(
            !reaches(orphan, method, m + 16, m + 128),
            "method {method}: a list with no device"
        );
        assert!(
            !reaches(alive, method, t + 16, t + 128),
            "method {method}: a buffer with no device"
        );
        assert!(
            !reaches(orphan, method, t + 16, t + 128),
            "method {method}: no device on either side"
        );
        assert!(
            reaches(alive, method, m + 16, m + 128),
            "method {method}: the live device's own, still"
        );
    }
}

#[test]
fn a_resource_another_method_made_has_no_gpu_address_and_a_buffer_past_the_room_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let mut other: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_by_allocator(
            device,
            iid(&ids::IID_ID3D12_RESOURCE).as_ptr(),
            &raw mut other,
        )
    };
    assert_eq!(
        status, 0,
        "the recorder answers a resource for the resource's interface id"
    );
    assert_eq!(
        address(other),
        0,
        "a resource no CreateCommittedResource made is given no range"
    );
    let asked = calls(ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE).len();
    let mut big: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above.
    let status = unsafe {
        addr_create_resource(
            device,
            BUFFER,
            u64::MAX,
            iid(&ids::IID_ID3D12_RESOURCE).as_ptr(),
            &raw mut big,
        )
    };
    assert_eq!(
        status, E_OUTOFMEMORY,
        "2^64 - 1 bytes of addresses are not left above 2^32"
    );
    assert_eq!(
        calls(ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE).len(),
        asked,
        "refused before the implementation is asked"
    );
    assert!(big.is_null());
}

// ---- The GPU address line's calling glue, over the stand-in.

fn system_resource(
    device: &SystemDevice<SystemDirect3D12>,
    dimension: i32,
    width: u64,
) -> SystemResource<SystemDirect3D12> {
    use wcontainers_direct3d_12::enumerations as kinds;
    use wcontainers_direct3d_12::structures as data;
    use wcontainers_directx_graphics_infrastructure as dxgi;
    let properties = data::HeapProperties {
        type_: kinds::HeapType(2),
        cpu_page_property: kinds::CpuPageProperty(0),
        memory_pool_preference: kinds::MemoryPool(0),
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let desc = data::ResourceDesc {
        dimension: kinds::ResourceDimension(dimension),
        alignment: 0,
        width,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: dxgi::enumerations::Format(0),
        sample_desc: dxgi::structures::SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: kinds::TextureLayout(i32::from(dimension == BUFFER)),
        flags: kinds::ResourceFlags(0),
    };
    match device.create_committed_resource(
        &properties,
        kinds::HeapFlags(0),
        &desc,
        kinds::ResourceStates(0xac3),
        None,
        &ids::IID_ID3D12_RESOURCE,
    ) {
        Ok(UnknownObject::Resource(resource)) => resource,
        _ => panic!("the stand-in's resource"),
    }
}

#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn resource_address(resource: &SystemResource<SystemDirect3D12>) -> u64 {
    // SAFETY: the resource's pointer is a stand-in resource, live while `resource` is.
    unsafe { standin_resource_address(resource.raw()) }
}

fn ga(
    resource: &SystemResource<SystemDirect3D12>,
    offset: u64,
) -> GpuAddress<'_, SystemDirect3D12> {
    GpuAddress { resource, offset }
}

#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn stand_in_counts() -> (u32, u32, i32) {
    // SAFETY: the stand-in's record, on the test's one thread.
    unsafe {
        (
            standin_table_index(),
            standin_om_count(),
            standin_om_handles_null(),
        )
    }
}

#[test]
fn the_system_is_passed_the_buffers_address_plus_the_offset() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let list = system_list(&device);
    let buffer = system_resource(&device, BUFFER, 256);
    let s = resource_address(&buffer);
    assert_eq!(
        received_by_the_system(|| list.set_graphics_root_constant_buffer_view(3, ga(&buffer, 16))),
        [s + 16]
    );
    assert_eq!(stand_in_counts().0, 3, "the root parameter index passed on");
    assert_eq!(
        received_by_the_system(|| list.set_compute_root_constant_buffer_view(0, ga(&buffer, 0))),
        [s],
        "its first byte"
    );
    assert_eq!(
        received_by_the_system(|| list.set_compute_root_unordered_access_view(1, ga(&buffer, 255))),
        [s + 255],
        "its last byte"
    );
    let views = [
        VertexBufferView {
            buffer_location: ga(&buffer, 16),
            size_in_bytes: 32,
            stride_in_bytes: 8,
        },
        VertexBufferView {
            buffer_location: ga(&buffer, 64),
            size_in_bytes: 192,
            stride_in_bytes: 4,
        },
    ];
    assert_eq!(
        received_by_the_system(|| list.ia_set_vertex_buffers(2, &views)),
        [s + 16, 32, 8, s + 64, 192, 4],
        "each view's address, size and stride"
    );
    assert_eq!(
        stand_in_counts(),
        (2, 2, 0),
        "from slot 2, two views, an array"
    );
    assert_eq!(
        received_by_the_system(|| list.ia_set_vertex_buffers(0, &[])),
        [0_u64; 0]
    );
    assert_eq!(
        stand_in_counts().2,
        1,
        "none: no array (null, as the header's _In_opt_ allows)"
    );
    let view = IndexBufferView {
        buffer_location: ga(&buffer, 0),
        size_in_bytes: 256,
        format: wcontainers_directx_graphics_infrastructure::enumerations::Format(R16_UINT),
    };
    assert_eq!(
        received_by_the_system(|| list.ia_set_index_buffer(Some(&view))),
        [s, 256, 57],
        "the whole buffer, its size and format"
    );
    assert_eq!(
        received_by_the_system(|| list.ia_set_index_buffer(None)),
        [0_u64; 0]
    );
    assert_eq!(stand_in_counts().2, 1, "none: null");
    let output = [StreamOutputBufferView {
        buffer_location: Some(ga(&buffer, 16)),
        size_in_bytes: 32,
        buffer_filled_size_location: Some(ga(&buffer, 252)),
    }];
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(1, &output)),
        [s + 16, 32, s + 252],
        "the output, its size, its filled size"
    );
    // A size of zero: both addresses unused, passed as zero whatever they are.
    let unused = [StreamOutputBufferView {
        buffer_location: Some(ga(&buffer, 1000)),
        size_in_bytes: 0,
        buffer_filled_size_location: None,
    }];
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(1, &unused)),
        [0, 0, 0]
    );
}

#[test]
fn the_calling_glue_refuses_an_address_past_its_buffer_of_another_device_or_resource_it_did_not_record()
 {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let theirs_list = system_list(&other);
    let buffer = system_resource(&device, BUFFER, 256);
    let theirs = system_resource(&other, BUFFER, 256);
    let texture = system_resource(&device, TEXTURE_2D, 256);
    let none: [u64; 0] = [];
    let cbv = |list: &SystemGraphicsCommandList<SystemDirect3D12>,
               address: GpuAddress<'_, SystemDirect3D12>| {
        received_by_the_system(|| list.set_graphics_root_constant_buffer_view(0, address))
    };
    assert_eq!(cbv(&list, ga(&buffer, 256)), none, "at its width");
    assert_eq!(
        received_by_the_system(|| list.set_compute_root_constant_buffer_view(0, ga(&buffer, 256))),
        none,
        "a compute view at its width"
    );
    assert_eq!(
        received_by_the_system(|| list.set_compute_root_unordered_access_view(0, ga(&buffer, 256))),
        none,
        "an unordered access view at its width"
    );
    assert_eq!(cbv(&list, ga(&buffer, u64::MAX)), none);
    let past = [VertexBufferView {
        buffer_location: ga(&buffer, 16),
        size_in_bytes: 241,
        stride_in_bytes: 8,
    }];
    assert_eq!(
        received_by_the_system(|| list.ia_set_vertex_buffers(0, &past)),
        none,
        "241 bytes from 16 of 256"
    );
    let one_past = [
        VertexBufferView {
            buffer_location: ga(&buffer, 0),
            size_in_bytes: 16,
            stride_in_bytes: 8,
        },
        VertexBufferView {
            buffer_location: ga(&buffer, 255),
            size_in_bytes: 2,
            stride_in_bytes: 8,
        },
    ];
    assert_eq!(
        received_by_the_system(|| list.ia_set_vertex_buffers(0, &one_past)),
        none,
        "the second view's second byte past its buffer: the whole call"
    );
    let past = IndexBufferView {
        buffer_location: ga(&buffer, 1),
        size_in_bytes: 256,
        format: wcontainers_directx_graphics_infrastructure::enumerations::Format(R16_UINT),
    };
    assert_eq!(
        received_by_the_system(|| list.ia_set_index_buffer(Some(&past))),
        none,
        "256 bytes from 1 of 256"
    );
    let output = |at: u64, filled: Option<u64>| {
        [StreamOutputBufferView {
            buffer_location: Some(ga(&buffer, at)),
            size_in_bytes: 32,
            buffer_filled_size_location: filled.map(|filled| ga(&buffer, filled)),
        }]
    };
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(0, &output(240, Some(0)))),
        none,
        "its output past the buffer"
    );
    let to_the_end = |size: u64| {
        [StreamOutputBufferView {
            buffer_location: Some(ga(&buffer, 224)),
            size_in_bytes: size,
            buffer_filled_size_location: Some(ga(&buffer, 0)),
        }]
    };
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(0, &to_the_end(33))),
        none,
        "its output's last byte past the buffer"
    );
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(0, &to_the_end(32))),
        [
            resource_address(&buffer) + 224,
            32,
            resource_address(&buffer)
        ],
        "its output to the buffer's end"
    );
    let ([fits], [past]) = (to_the_end(32), to_the_end(33));
    let one_past = [fits, past];
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(0, &one_past)),
        none,
        "the second view past its buffer: the whole call"
    );
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(0, &output(0, Some(253)))),
        none,
        "its filled size past the buffer"
    );
    assert_eq!(
        received_by_the_system(|| list.so_set_targets(0, &output(0, None))),
        none,
        "no filled size, its size not zero"
    );
    assert_eq!(cbv(&list, ga(&theirs, 16)), none, "another device's buffer");
    assert_eq!(
        cbv(&theirs_list, ga(&buffer, 16)),
        none,
        "another device's list"
    );
    assert_eq!(
        cbv(&theirs_list, ga(&theirs, 16)),
        [resource_address(&theirs) + 16],
        "its own"
    );
    assert_eq!(
        cbv(&list, ga(&texture, 16)),
        none,
        "a texture (the stand-in answers it an address)"
    );
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_zero_start_next()
    };
    let zero = system_resource(&device, BUFFER, 256);
    assert_eq!(
        cbv(&list, ga(&zero, 16)),
        none,
        "a buffer whose address the system answers as zero"
    );
    // A resource another method of the device made: its device, but no record of its address.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    unsafe {
        standin_answer_next(STAND_IN_RESOURCE)
    };
    let Ok(UnknownObject::Resource(unrecorded)) =
        device.create_command_allocator(CommandListType(0), &ids::IID_ID3D12_RESOURCE)
    else {
        panic!("a resource by another method")
    };
    assert_eq!(
        cbv(&list, ga(&unrecorded, 16)),
        none,
        "a resource no CreateCommittedResource made"
    );
    // A resource and a list the library's export made: no device made either.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    unsafe {
        standin_answer_next(STAND_IN_RESOURCE)
    };
    let Ok(UnknownObject::Resource(orphan)) =
        api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_RESOURCE)
    else {
        panic!("a resource by the export")
    };
    assert_eq!(
        cbv(&list, ga(&orphan, 16)),
        none,
        "a resource no device made"
    );
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    unsafe {
        standin_answer_next(STAND_IN_LIST)
    };
    let Ok(UnknownObject::GraphicsCommandList(orphan_list)) = api.create_device(
        None,
        FeatureLevel(0xb000),
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) else {
        panic!("a list by the export")
    };
    assert_eq!(
        cbv(&orphan_list, ga(&buffer, 16)),
        none,
        "a list no device made"
    );
    assert_eq!(
        cbv(&list, ga(&buffer, 16)),
        [resource_address(&buffer) + 16],
        "the list's own device's buffer, still"
    );
}

/// Whether the system receives a call of the `method`th (the three root views, vertex, index and stream output buffers) on
/// `list` with an address `offset` bytes into `buffer` (16 bytes from it; a stream output's filled size 128 bytes in).
fn system_reaches(
    list: &SystemGraphicsCommandList<SystemDirect3D12>,
    method: usize,
    buffer: &SystemResource<SystemDirect3D12>,
    offset: u64,
) -> bool {
    let format = wcontainers_directx_graphics_infrastructure::enumerations::Format(R16_UINT);
    let received = match method {
        0 => received_by_the_system(|| {
            list.set_compute_root_constant_buffer_view(0, ga(buffer, offset))
        }),
        1 => received_by_the_system(|| {
            list.set_graphics_root_constant_buffer_view(0, ga(buffer, offset))
        }),
        2 => received_by_the_system(|| {
            list.set_compute_root_unordered_access_view(0, ga(buffer, offset))
        }),
        3 => received_by_the_system(|| {
            list.ia_set_vertex_buffers(
                0,
                &[VertexBufferView {
                    buffer_location: ga(buffer, offset),
                    size_in_bytes: 16,
                    stride_in_bytes: 8,
                }],
            )
        }),
        4 => received_by_the_system(|| {
            list.ia_set_index_buffer(Some(&IndexBufferView {
                buffer_location: ga(buffer, offset),
                size_in_bytes: 16,
                format,
            }))
        }),
        _ => received_by_the_system(|| {
            list.so_set_targets(
                0,
                &[StreamOutputBufferView {
                    buffer_location: Some(ga(buffer, offset)),
                    size_in_bytes: 16,
                    buffer_filled_size_location: Some(ga(buffer, 128)),
                }],
            )
        }),
    };
    !received.is_empty()
}

#[test]
fn the_calling_glue_passes_an_address_only_with_the_same_device_on_both_sides() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let theirs_list = system_list(&other);
    let mine = system_resource(&device, BUFFER, 256);
    let theirs = system_resource(&other, BUFFER, 256);
    // A list and a buffer the library's export made: no device made either.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_LIST)
    };
    let Ok(UnknownObject::GraphicsCommandList(orphan_list)) = api.create_device(
        None,
        FeatureLevel(0xb000),
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) else {
        panic!("a list by the export")
    };
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    unsafe {
        standin_answer_next(STAND_IN_RESOURCE)
    };
    let Ok(UnknownObject::Resource(orphan)) =
        api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_RESOURCE)
    else {
        panic!("a resource by the export")
    };
    for method in 0..6 {
        assert!(
            system_reaches(&list, method, &mine, 16),
            "method {method}: same device"
        );
        assert!(
            system_reaches(&theirs_list, method, &theirs, 16),
            "method {method}: same device, the other one"
        );
        assert!(
            !system_reaches(&list, method, &theirs, 16),
            "method {method}: another device's buffer"
        );
        assert!(
            !system_reaches(&theirs_list, method, &mine, 16),
            "method {method}: another device's list"
        );
        assert!(
            !system_reaches(&orphan_list, method, &mine, 16),
            "method {method}: a list no device made"
        );
        assert!(
            !system_reaches(&list, method, &orphan, 16),
            "method {method}: a buffer no device made"
        );
        assert!(
            !system_reaches(&orphan_list, method, &orphan, 16),
            "method {method}: no device on either side"
        );
    }
    // A stream output's two addresses are each compared: one of another device refuses the call.
    let stream = |list: &SystemGraphicsCommandList<SystemDirect3D12>,
                  output: &SystemResource<SystemDirect3D12>,
                  filled: &SystemResource<SystemDirect3D12>| {
        received_by_the_system(|| {
            list.so_set_targets(
                0,
                &[StreamOutputBufferView {
                    buffer_location: Some(ga(output, 16)),
                    size_in_bytes: 16,
                    buffer_filled_size_location: Some(ga(filled, 128)),
                }],
            )
        })
    };
    let none: [u64; 0] = [];
    assert_eq!(
        stream(&list, &mine, &theirs),
        none,
        "its filled size in another device's buffer"
    );
    assert_eq!(
        stream(&list, &theirs, &mine),
        none,
        "its output in another device's buffer"
    );
    assert_eq!(
        stream(&theirs_list, &mine, &theirs),
        none,
        "another device's list, its filled size its own"
    );
    assert_eq!(
        stream(&theirs_list, &theirs, &mine),
        none,
        "another device's list, its output its own"
    );
}

#[test]
fn a_gpu_address_passes_through_both_glues_as_its_buffer_and_offset() {
    let _serial = serial();
    // The calling glue over the serving glue over the recorder: the calling glue records the address the serving glue
    // answers, and the serving glue finds the buffer again by it.
    let api = wcontainers_direct3d_12_direct::served(Recorder);
    let device = system_device(&api);
    let list = system_list(&device);
    answer_next(7491);
    let buffer = system_resource(&device, BUFFER, 256);
    assert_eq!(
        received_by_the_implementation(
            || list.set_graphics_root_constant_buffer_view(2, ga(&buffer, 16))
        ),
        root_line("SetGraphicsRootConstantBufferView", 2, 7491, 16)
    );
    let views = [VertexBufferView {
        buffer_location: ga(&buffer, 64),
        size_in_bytes: 192,
        stride_in_bytes: 8,
    }];
    assert_eq!(
        received_by_the_implementation(|| list.ia_set_vertex_buffers(1, &views)),
        vertex_line(1, &[(7491, 64, 192)])
    );
    let view = IndexBufferView {
        buffer_location: ga(&buffer, 16),
        size_in_bytes: 32,
        format: wcontainers_directx_graphics_infrastructure::enumerations::Format(R16_UINT),
    };
    assert_eq!(
        received_by_the_implementation(|| list.ia_set_index_buffer(Some(&view))),
        index_line(Some((7491, 16, 32)))
    );
    let output = [StreamOutputBufferView {
        buffer_location: Some(ga(&buffer, 16)),
        size_in_bytes: 32,
        buffer_filled_size_location: Some(ga(&buffer, 128)),
    }];
    assert_eq!(
        received_by_the_implementation(|| list.so_set_targets(0, &output)),
        stream_line(0, Some((7491, 16, 32, 128)))
    );
    assert_eq!(
        received_by_the_implementation(
            || list.set_compute_root_unordered_access_view(1, ga(&buffer, 255))
        ),
        root_line("SetComputeRootUnorderedAccessView", 1, 7491, 255)
    );
    assert_eq!(
        received_by_the_implementation(
            || list.set_graphics_root_constant_buffer_view(2, ga(&buffer, 256))
        ),
        Vec::<String>::new(),
        "at its width"
    );
}

// ---- The pipeline state descriptions (CreateGraphicsPipelineState, CreateComputePipelineState) and the texture copy's
// locations (CopyTextureRegion): each byte their pointers name reaches the other side, exactly the count or length the
// description states, and their root signature or resource passes only with the call's device, both alive (heaps.rs
// `owned_by` and `same_owner`). Each outcome is d3d12.h's documentation's (ns-d3d12-d3d12_shader_bytecode,
// -d3d12_stream_output_desc, -d3d12_input_layout_desc, -d3d12_cached_pipeline_state) and the descriptor line's rule of
// owners, never the glues' code: the C side lays every description out with descriptors.c's own declarations.

#[expect(
    unsafe_code,
    reason = "descriptors.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn pso_create_root_signature(device: Raw, riid: *const u8, out: *mut Raw) -> i32;
    fn pso_create_graphics(
        device: Raw,
        root: Raw,
        variant: i32,
        riid: *const u8,
        out: *mut Raw,
    ) -> i32;
    fn pso_create_compute(
        device: Raw,
        root: Raw,
        variant: i32,
        riid: *const u8,
        out: *mut Raw,
    ) -> i32;
    fn pso_copy_texture_region(list: Raw, destination: Raw, source: Raw);
    fn bar_resource_barrier(
        list: Raw,
        count: u32,
        types: *const i32,
        flags: *const i32,
        first: *const Raw,
        second: *const Raw,
    );
    fn pso_name_next(which: i32, name: *const core::ffi::c_char);
    fn standin_pipeline_text() -> *const core::ffi::c_char;
    fn standin_pipeline_calls() -> u32;
}

/// The stand-in's root signature kind (descriptors.c).
const STAND_IN_ROOT: i32 = 5;

/// The serving glue's documented limits on a description's lists (serve.rs's reading of each, as src/glue.rs states them
/// for both glues): 1 << 16 elements, and 1 << 24 bytes of a shader or a cached state.
const MOST_ELEMENTS: usize = 1 << 16;
const MOST_BYTES: usize = 1 << 24;

/// The serving glue's documented limit on a text (pointers.rs `read_text`): a text with no zero unit within 1 << 16 units is
/// refused, so the longest it copies is one unit shorter.
const TEXT_UNITS: usize = 1 << 16;

/// The graphics lists in descriptors.c's order (`pso_list`), each with its limit: VS, PS, DS, HS, GS, stream output
/// entries, strides, input elements, cached state.
const GRAPHICS_LISTS: [(&str, usize); 9] = [
    ("VS", MOST_BYTES),
    ("PS", MOST_BYTES),
    ("DS", MOST_BYTES),
    ("HS", MOST_BYTES),
    ("GS", MOST_BYTES),
    ("stream output entries", MOST_ELEMENTS),
    ("strides", MOST_ELEMENTS),
    ("input elements", MOST_ELEMENTS),
    ("cached state", MOST_BYTES),
];

/// `limit` bytes of list `list`, as descriptors.c's `list_block` lays them out: byte `at` is (at * 7 + list) mod 256.
fn bytes_at_limit(list: usize, limit: usize) -> Vec<u8> {
    (0..limit)
        .map(|at| u8::try_from((at * 7 + list) % 256).unwrap_or_default())
        .collect()
}

/// `graphics_desc` with list `list` exactly at its limit, as descriptors.c's `list_block` lays it out.
fn graphics_at_limit<'a, A: wcontainers_direct3d_12::Direct3D12>(
    root: Option<&'a A::RootSignature>,
    list: usize,
) -> wcontainers_direct3d_12::structures::GraphicsPipelineStateDesc<'a, A> {
    use wcontainers_direct3d_12::structures as data;
    let mut desc = graphics_desc::<A>(root);
    let limit = GRAPHICS_LISTS[list].1;
    let first = desc.input_layout.input_element_descs[0].clone();
    match list {
        0 => desc.vs.shader_bytecode = bytes_at_limit(list, limit),
        1 => desc.ps.shader_bytecode = bytes_at_limit(list, limit),
        2 => desc.ds.shader_bytecode = bytes_at_limit(list, limit),
        3 => desc.hs.shader_bytecode = bytes_at_limit(list, limit),
        4 => desc.gs.shader_bytecode = bytes_at_limit(list, limit),
        5 => {
            desc.stream_output.so_declaration = (0..limit)
                .map(|at| data::SoDeclarationEntry {
                    stream: u32::try_from(at % 4).unwrap_or_default(),
                    semantic_name: Some(c"A".into()),
                    semantic_index: u32::try_from(at).unwrap_or_default(),
                    start_component: u8::try_from(at % 3).unwrap_or_default(),
                    component_count: 1,
                    output_slot: u8::try_from(at % 4).unwrap_or_default(),
                })
                .collect();
        }
        6 => {
            desc.stream_output.buffer_strides = (0..limit)
                .map(|at| u32::try_from(at).unwrap_or_default())
                .collect()
        }
        7 => {
            desc.input_layout.input_element_descs = (0..limit)
                .map(|at| data::InputElementDesc {
                    semantic_name: c"A".into(),
                    semantic_index: u32::try_from(at).unwrap_or_default(),
                    input_slot: 0,
                    aligned_byte_offset: u32::try_from(4 * at).unwrap_or_default(),
                    input_slot_class: wcontainers_direct3d_12::enumerations::InputClassification(0),
                    instance_data_step_rate: 0,
                    ..first.clone()
                })
                .collect();
        }
        _ => desc.cached_pso.cached_blob = bytes_at_limit(list, limit),
    }
    desc
}

/// What the stand-in writes for list `list` of `graphics_desc` holding `count` elements as `graphics_at_limit` lays them
/// out (descriptors.c: a list past 16 elements as its count and sum), in place of the list's text in `graphics_text`.
fn long_list_text(list: usize, count: usize) -> (String, String) {
    let sum: usize = match list {
        // Each entry's stream, index, start, count and slot, and its name's one byte.
        5 => (0..count)
            .map(|at| at % 4 + at + at % 3 + 1 + at % 4 + 1)
            .sum(),
        6 => (0..count).sum(),
        // Each element's index, format (6), slot (0), offset, class (0), rate (0), and its name's one byte.
        7 => (0..count).map(|at| at + 6 + 4 * at + 1).sum(),
        _ => (0..count).map(|at| (at * 7 + list) % 256).sum(),
    };
    let names = ["vs", "ps", "ds", "hs", "gs"];
    let short = graphics_text(0);
    let (old, new) = match list {
        0..=4 => {
            let old = short
                .split(' ')
                .find(|part| part.starts_with(&format!("{}=", names[list])))
                .unwrap_or_default()
                .to_string();
            (old, format!("{}={count}:{sum}", names[list]))
        }
        5 => (
            "so=(1 SV_Position 2 0 4 0)(0 TEXCOORD 1 1 2 1)".to_string(),
            format!("so={count}:{sum}"),
        ),
        6 => (
            "strides=16,20,".to_string(),
            format!("strides={count}:{sum}"),
        ),
        7 => (
            "layout=(POSITION 0 6 0 0 0 0)(COLOR 1 28 1 12 1 2)".to_string(),
            format!("layout={count}:{sum}"),
        ),
        _ => (
            "cached=[119,136,153,170]".to_string(),
            format!("cached={count}:{sum}"),
        ),
    };
    (old, new)
}

/// The graphics pipeline state description descriptors.c's `pso_create_graphics` lays out (variant 0), its root signature
/// `root`: three bytes of vertex shader, two of pixel shader, none of domain shader, one of hull shader, none of geometry
/// shader; two stream output entries and two strides; eight render targets' blending, each its own; two input elements; four
/// bytes of cached state.
fn graphics_desc<'a, A: wcontainers_direct3d_12::Direct3D12>(
    root: Option<&'a A::RootSignature>,
) -> wcontainers_direct3d_12::structures::GraphicsPipelineStateDesc<'a, A> {
    use wcontainers_direct3d_12::enumerations as kinds;
    use wcontainers_direct3d_12::structures as data;
    use wcontainers_directx_graphics_infrastructure as dxgi;
    let target = |at: i32| data::RenderTargetBlendDesc {
        blend_enable: at % 2 == 1,
        logic_op_enable: false,
        src_blend: kinds::Blend(1 + at),
        dest_blend: kinds::Blend(2 + at),
        blend_op: kinds::BlendOp(1 + at % 5),
        src_blend_alpha: kinds::Blend(3 + at),
        dest_blend_alpha: kinds::Blend(4 + at),
        blend_op_alpha: kinds::BlendOp(1 + (at + 1) % 5),
        logic_op: kinds::LogicOp(at),
        render_target_write_mask: 1_u8 << at,
    };
    let element = |name: &core::ffi::CStr,
                   index: u32,
                   format: i32,
                   slot: u32,
                   offset: u32,
                   class: i32,
                   rate: u32| data::InputElementDesc {
        semantic_name: name.into(),
        semantic_index: index,
        format: dxgi::enumerations::Format(format),
        input_slot: slot,
        aligned_byte_offset: offset,
        input_slot_class: kinds::InputClassification(class),
        instance_data_step_rate: rate,
    };
    let op = |fail: i32, depth_fail: i32, pass: i32, func: i32| data::DepthStencilopDesc {
        stencil_fail_op: kinds::StencilOp(fail),
        stencil_depth_fail_op: kinds::StencilOp(depth_fail),
        stencil_pass_op: kinds::StencilOp(pass),
        stencil_func: kinds::ComparisonFunc(func),
    };
    let format = dxgi::enumerations::Format;
    data::GraphicsPipelineStateDesc {
        root_signature: root,
        vs: data::ShaderBytecode {
            shader_bytecode: vec![0x11, 0x12, 0x13],
        },
        ps: data::ShaderBytecode {
            shader_bytecode: vec![0x21, 0x22],
        },
        ds: data::ShaderBytecode {
            shader_bytecode: vec![],
        },
        hs: data::ShaderBytecode {
            shader_bytecode: vec![0x41],
        },
        gs: data::ShaderBytecode {
            shader_bytecode: vec![],
        },
        stream_output: data::StreamOutputDesc {
            so_declaration: vec![
                data::SoDeclarationEntry {
                    stream: 1,
                    semantic_name: Some(c"SV_Position".into()),
                    semantic_index: 2,
                    start_component: 0,
                    component_count: 4,
                    output_slot: 0,
                },
                data::SoDeclarationEntry {
                    stream: 0,
                    semantic_name: Some(c"TEXCOORD".into()),
                    semantic_index: 1,
                    start_component: 1,
                    component_count: 2,
                    output_slot: 1,
                },
            ],
            buffer_strides: vec![16, 20],
            rasterized_stream: 3,
        },
        blend_state: data::BlendDesc {
            alpha_to_coverage_enable: true,
            independent_blend_enable: true,
            render_target: core::array::from_fn(|at| target(i32::try_from(at).unwrap_or_default())),
        },
        sample_mask: 0xffff_fff0,
        rasterizer_state: data::RasterizerDesc {
            fill_mode: kinds::FillMode(3),
            cull_mode: kinds::CullMode(2),
            front_counter_clockwise: true,
            depth_bias: -5,
            depth_bias_clamp: 0.5,
            slope_scaled_depth_bias: 1.25,
            depth_clip_enable: true,
            multisample_enable: false,
            antialiased_line_enable: true,
            forced_sample_count: 4,
            conservative_raster: kinds::ConservativeRasterizationMode(1),
        },
        depth_stencil_state: data::DepthStencilDesc {
            depth_enable: true,
            depth_write_mask: kinds::DepthWriteMask(1),
            depth_func: kinds::ComparisonFunc(4),
            stencil_enable: true,
            stencil_read_mask: 0xf0,
            stencil_write_mask: 0x0f,
            front_face: op(2, 3, 4, 5),
            back_face: op(6, 7, 8, 1),
        },
        input_layout: data::InputLayoutDesc {
            input_element_descs: vec![
                element(c"POSITION", 0, 6, 0, 0, 0, 0),
                element(c"COLOR", 1, 28, 1, 12, 1, 2),
            ],
        },
        ib_strip_cut_value: kinds::IndexBufferStripCutValue(1),
        primitive_topology_type: kinds::PrimitiveTopologyType(3),
        num_render_targets: 2,
        rtv_formats: [
            format(28),
            format(87),
            format(0),
            format(0),
            format(0),
            format(0),
            format(0),
            format(0),
        ],
        dsv_format: format(40),
        sample_desc: dxgi::structures::SampleDesc {
            count: 1,
            quality: 0,
        },
        node_mask: 1,
        cached_pso: data::CachedPipelineState {
            cached_blob: vec![0x77, 0x88, 0x99, 0xaa],
        },
        flags: kinds::PipelineStateFlags(0),
    }
}

/// What the stand-in writes for `graphics_desc`, its root signature at `root` (descriptors.c `create_graphics`): an empty
/// shader passed as null.
fn graphics_text(root: usize) -> String {
    let targets: String = (0..8)
        .map(|at| {
            format!(
                "({} 0 {} {} {} {} {} {} {at} {})",
                at % 2,
                1 + at,
                2 + at,
                1 + at % 5,
                3 + at,
                4 + at,
                1 + (at + 1) % 5,
                1_u32 << at
            )
        })
        .collect();
    format!(
        "root={root:x} vs=[17,18,19] ps=[33,34] ds=null/0 hs=[65] gs=null/0 so=(1 SV_Position 2 0 4 0)(0 TEXCOORD 1 1 2 1) strides=16,20, rasterized=3 blend=1,1{targets} mask=fffffff0 raster=3,2,1,-5,0.5,1.25,1,0,1,4,1 depth=1,1,4,1,240,15,(2 3 4 5),(6 7 8 1) layout=(POSITION 0 6 0 0 0 0)(COLOR 1 28 1 12 1 2) cut=1 topology=3 targets=2 rtv=28,87,0,0,0,0,0,0, dsv=40 sample=1,0 node=1 cached=[119,136,153,170] flags=0"
    )
}

/// The compute description descriptors.c's `pso_create_compute` lays out, its root signature `root`.
fn compute_desc<'a, A: wcontainers_direct3d_12::Direct3D12>(
    root: Option<&'a A::RootSignature>,
) -> wcontainers_direct3d_12::structures::ComputePipelineStateDesc<'a, A> {
    use wcontainers_direct3d_12::structures as data;
    data::ComputePipelineStateDesc {
        root_signature: root,
        cs: data::ShaderBytecode {
            shader_bytecode: vec![0x51, 0x52],
        },
        node_mask: 1,
        cached_pso: data::CachedPipelineState {
            cached_blob: vec![0x66],
        },
        flags: wcontainers_direct3d_12::enumerations::PipelineStateFlags(0),
    }
}

/// A root signature of the serving glue's, made by `device`, the recorder's of identity `identity`.
fn root_signature(device: Raw, identity: u64) -> Raw {
    answer_next(identity);
    let mut root: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served; the id and the out-pointer are ours.
    let status = unsafe {
        pso_create_root_signature(
            device,
            iid(&ids::IID_ID3D12_ROOT_SIGNATURE).as_ptr(),
            &raw mut root,
        )
    };
    assert_eq!(status, 0, "a root signature");
    root
}

/// CreateGraphicsPipelineState through the serving glue (descriptors.c's `variant`): its status, and what the recorder
/// received.
fn graphics(device: Raw, root: Raw, variant: i32) -> (i32, Vec<String>) {
    let mut status = 0;
    let mut made: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served, `root` null or an object; the id and the out-pointer are ours.
    let received = received_by_the_implementation(|| {
        status = unsafe {
            pso_create_graphics(
                device,
                root,
                variant,
                iid(&ids::IID_ID3D12_PIPELINE_STATE).as_ptr(),
                &raw mut made,
            )
        }
    });
    if !made.is_null() {
        let _ = release(made);
    }
    (status, received)
}

/// CreateComputePipelineState through the serving glue (descriptors.c's `variant`): its status, and what the recorder
/// received.
fn compute(device: Raw, root: Raw, variant: i32) -> (i32, Vec<String>) {
    let mut status = 0;
    let mut made: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as `graphics`.
    let received = received_by_the_implementation(|| {
        status = unsafe {
            pso_create_compute(
                device,
                root,
                variant,
                iid(&ids::IID_ID3D12_PIPELINE_STATE).as_ptr(),
                &raw mut made,
            )
        }
    });
    if !made.is_null() {
        let _ = release(made);
    }
    (status, received)
}

/// What the recorder receives for the same description passed to it directly: a device and a root signature of its own,
/// the root signature of identity `identity` (none for `None`), then the creation made of `make`.
fn received_directly(
    identity: Option<u64>,
    make: impl FnOnce(
        &<Recorder as wcontainers_direct3d_12::Direct3D12>::Device,
        Option<&<Recorder as wcontainers_direct3d_12::Direct3D12>::RootSignature>,
    ),
) -> Vec<String> {
    let Ok(UnknownObject::Device(device)) =
        Recorder.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_DEVICE)
    else {
        panic!("the recorder's device")
    };
    let root = identity.map(|identity| {
        answer_next(identity);
        match device.create_root_signature(1, &[1, 2, 3, 4], &ids::IID_ID3D12_ROOT_SIGNATURE) {
            Ok(UnknownObject::RootSignature(root)) => root,
            _ => panic!("the recorder's root signature"),
        }
    });
    received_by_the_implementation(|| make(&device, root.as_ref()))
}

#[test]
fn a_pipeline_state_description_reaches_the_implementation_as_c_laid_it_out() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7601);
    let wanted = received_directly(Some(7601), |device, root| {
        let _ = device
            .create_graphics_pipeline_state(&graphics_desc(root), &ids::IID_ID3D12_PIPELINE_STATE);
    });
    assert_eq!(wanted.len(), 1, "one call, directly");
    assert!(
        wanted[0].contains("root_signature: #direct3d_12::RootSignature@7601, "),
        "the recorder names the root signature by its identity: {wanted:?}"
    );
    assert_eq!(
        graphics(device, root, 0),
        (0, wanted),
        "every field, every byte each pointer names, the root signature by its identity"
    );
    let none = received_directly(None, |device, _| {
        let _ = device
            .create_graphics_pipeline_state(&graphics_desc(None), &ids::IID_ID3D12_PIPELINE_STATE);
    });
    assert_eq!(
        graphics(device, null_mut(), 0),
        (0, none),
        "no root signature: none"
    );
    let wanted = received_directly(Some(7602), |device, root| {
        let _ = device
            .create_compute_pipeline_state(&compute_desc(root), &ids::IID_ID3D12_PIPELINE_STATE);
    });
    assert!(
        wanted[0].contains("root_signature: #direct3d_12::RootSignature@7602, "),
        "the recorder names the root signature by its identity: {wanted:?}"
    );
    let root = root_signature(device, 7602);
    assert_eq!(
        compute(device, root, 0),
        (0, wanted),
        "a compute description, every field"
    );
    let none = received_directly(None, |device, _| {
        let _ = device
            .create_compute_pipeline_state(&compute_desc(None), &ids::IID_ID3D12_PIPELINE_STATE);
    });
    assert_eq!(
        compute(device, null_mut(), 0),
        (0, none),
        "a compute description with no root signature: none"
    );
}

#[test]
fn every_list_of_a_description_may_be_empty_and_is_read_only_when_it_is_not() {
    let _serial = serial();
    use wcontainers_direct3d_12::structures::{CachedPipelineState, ShaderBytecode};
    /// `graphics_desc` with every list empty.
    fn empty(
        root: Option<&<Recorder as wcontainers_direct3d_12::Direct3D12>::RootSignature>,
    ) -> wcontainers_direct3d_12::structures::GraphicsPipelineStateDesc<'_, Recorder> {
        let mut desc = graphics_desc::<Recorder>(root);
        for shader in [
            &mut desc.vs,
            &mut desc.ps,
            &mut desc.ds,
            &mut desc.hs,
            &mut desc.gs,
        ] {
            *shader = ShaderBytecode {
                shader_bytecode: Vec::new(),
            };
        }
        desc.stream_output.so_declaration = Vec::new();
        desc.stream_output.buffer_strides = Vec::new();
        desc.input_layout.input_element_descs = Vec::new();
        desc.cached_pso = CachedPipelineState {
            cached_blob: Vec::new(),
        };
        desc
    }
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7641);
    let wanted = received_directly(Some(7641), |device, root| {
        let _ =
            device.create_graphics_pipeline_state(&empty(root), &ids::IID_ID3D12_PIPELINE_STATE);
    });
    assert_eq!(
        graphics(device, root, 6),
        (0, wanted.clone()),
        "every list empty, at null"
    );
    assert_eq!(
        graphics(device, root, 7),
        (0, wanted),
        "every list empty, at an address nothing may read: none read"
    );
    let wanted = received_directly(Some(7641), |device, root| {
        let desc = compute_desc::<Recorder>(root);
        let desc = wcontainers_direct3d_12::structures::ComputePipelineStateDesc {
            cs: ShaderBytecode {
                shader_bytecode: Vec::new(),
            },
            cached_pso: CachedPipelineState {
                cached_blob: Vec::new(),
            },
            ..desc
        };
        let _ = device.create_compute_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE);
    });
    assert_eq!(
        compute(device, root, 1),
        (0, wanted),
        "a compute description, both lists empty"
    );
}

#[test]
fn each_list_past_the_glues_limit_or_at_null_with_a_count_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7651);
    let none: Vec<String> = Vec::new();
    let lists = [
        "VS",
        "PS",
        "DS",
        "HS",
        "GS",
        "stream output entries",
        "strides",
        "input elements",
        "cached state",
    ];
    for (at, list) in (0..).zip(lists) {
        assert_eq!(
            graphics(device, root, 100 + at),
            (E_INVALIDARG, none.clone()),
            "{list}: one past the glue's limit (1 << 24 bytes, 1 << 16 elements), readable: refused, the implementation never asked"
        );
        assert_eq!(
            graphics(device, root, 400 + at),
            (E_INVALIDARG, none.clone()),
            "{list}: one past the glue's limit, at an address nothing may read: never read"
        );
        assert_eq!(
            graphics(device, root, 200 + at),
            (E_INVALIDARG, none.clone()),
            "{list}: one long, at null"
        );
    }
    for (at, list) in (0..).zip(["CS", "cached state"]) {
        assert_eq!(
            compute(device, root, 100 + at),
            (E_INVALIDARG, none.clone()),
            "compute {list}: one past the glue's limit, readable: refused, the implementation never asked"
        );
        assert_eq!(
            compute(device, root, 400 + at),
            (E_INVALIDARG, none.clone()),
            "compute {list}: one past the glue's limit, at an address nothing may read: never read"
        );
        assert_eq!(
            compute(device, root, 200 + at),
            (E_INVALIDARG, none.clone()),
            "compute {list}: one long, at null"
        );
    }
}

#[test]
fn a_description_past_the_glues_limit_null_where_it_counts_or_with_a_null_text_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7611);
    let none: Vec<String> = Vec::new();
    assert_eq!(
        graphics(device, root, 1),
        (E_INVALIDARG, none.clone()),
        "strides past the glue's limit (1 << 16)"
    );
    assert_eq!(
        graphics(device, root, 2),
        (E_INVALIDARG, none.clone()),
        "two input elements at null"
    );
    assert_eq!(
        graphics(device, root, 4),
        (E_INVALIDARG, none.clone()),
        "an input element's semantic name null"
    );
    assert_eq!(
        graphics(device, root, 5),
        (E_INVALIDARG, none),
        "three bytes of vertex shader at null"
    );
    // No strides at an address nothing may read: none read, the rest passed.
    let (status, received) = graphics(device, root, 3);
    assert_eq!((status, received.len()), (0, 1), "no strides");
    assert!(
        received[0].contains("buffer_strides: []"),
        "no strides reach the implementation: {received:?}"
    );
}

/// CreateGraphicsPipelineState through the serving glue with stream output entry 1's (`which` 0) or input element 1's (1)
/// semantic name `name` (null for none): its status, and what the recorder received.
fn graphics_named(
    device: Raw,
    root: Raw,
    which: i32,
    name: Option<&core::ffi::CStr>,
) -> (i32, Vec<String>) {
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: the name lives until the call below ends; descriptors.c only keeps it for that call.
    unsafe {
        pso_name_next(
            which,
            name.map_or(core::ptr::null(), core::ffi::CStr::as_ptr),
        )
    };
    graphics(device, root, 8)
}

/// `graphics_desc` with stream output entry 1's (`which` 0) or input element 1's (1) semantic name `name`.
fn graphics_named_desc<A: wcontainers_direct3d_12::Direct3D12>(
    root: Option<&A::RootSignature>,
    which: i32,
    name: Option<std::ffi::CString>,
) -> wcontainers_direct3d_12::structures::GraphicsPipelineStateDesc<'_, A> {
    let mut desc = graphics_desc::<A>(root);
    if which == 0 {
        desc.stream_output.so_declaration[1].semantic_name = name;
    } else {
        desc.input_layout.input_element_descs[1].semantic_name = name.unwrap_or_default();
    }
    desc
}

#[test]
fn a_stream_output_entry_with_no_semantic_name_is_a_gap_that_reaches_the_implementation_as_none() {
    let _serial = serial();
    // d3d12.h's D3D12_SO_DECLARATION_ENTRY: "If SemanticName is NULL then ComponentCount can be greater than 4 and the
    // described entry will be a gap in the stream out where no data will be written."
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7661);
    let wanted = received_directly(Some(7661), |device, root| {
        let _ = device.create_graphics_pipeline_state(
            &graphics_named_desc(root, 0, None),
            &ids::IID_ID3D12_PIPELINE_STATE,
        );
    });
    assert!(
        wanted[0]
            .contains("SoDeclarationEntry { stream: 0, semantic_name: None, semantic_index: 1, "),
        "the gap, directly: {wanted:?}"
    );
    assert_eq!(
        graphics_named(device, root, 0, None),
        (0, wanted),
        "a gap: accepted, its name none, every other field as given"
    );
}

#[test]
fn each_text_of_a_description_is_copied_whole_up_to_the_glues_limit_and_refused_past_it() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7671);
    let none: Vec<String> = Vec::new();
    let text = |units: usize| std::ffi::CString::new(vec![b'a'; units]).unwrap_or_default();
    for (which, field) in [
        (0, "a stream output entry's semantic name"),
        (1, "an input element's semantic name"),
    ] {
        for (units, what) in [
            (0, "empty"),
            (1, "one unit"),
            (TEXT_UNITS - 1, "at the glue's limit"),
        ] {
            let name = text(units);
            let wanted = received_directly(Some(7671), |device, root| {
                let _ = device.create_graphics_pipeline_state(
                    &graphics_named_desc(root, which, Some(name.clone())),
                    &ids::IID_ID3D12_PIPELINE_STATE,
                );
            });
            // (The recorder writes the description as a text, its quotes escaped.)
            let shown = format!(
                "semantic_name: {}",
                if which == 0 {
                    format!("Some({name:?})")
                } else {
                    format!("{name:?}")
                }
            );
            assert!(
                wanted[0].contains(&shown.escape_debug().to_string()),
                "{field}, {what}, directly"
            );
            assert_eq!(
                graphics_named(device, root, which, Some(&name)),
                (0, wanted),
                "{field}, {what}: copied whole"
            );
        }
        assert_eq!(
            graphics_named(device, root, which, Some(&text(TEXT_UNITS))),
            (E_INVALIDARG, none.clone()),
            "{field} one unit past the glue's limit: refused"
        );
    }
    assert_eq!(
        graphics_named(device, root, 1, None),
        (E_INVALIDARG, none),
        "an input element's semantic name null: refused (d3d12.h gives no meaning to it)"
    );
}

#[test]
fn each_list_of_a_description_at_the_glues_limit_is_read_whole() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let root = root_signature(device, 7681);
    for (at, (list, _)) in GRAPHICS_LISTS.iter().enumerate() {
        let wanted = received_directly(Some(7681), |device, root| {
            let _ = device.create_graphics_pipeline_state(
                &graphics_at_limit(root, at),
                &ids::IID_ID3D12_PIPELINE_STATE,
            );
        });
        assert_eq!(wanted.len(), 1, "{list} at its limit, directly");
        let variant = 300 + i32::try_from(at).unwrap_or_default();
        assert_eq!(
            graphics(device, root, variant),
            (0, wanted),
            "{list} exactly at the glue's limit: every element, as C laid it out"
        );
    }
    for (at, list) in [(0, "CS"), (1, "cached state")] {
        let wanted = received_directly(Some(7681), |device, root| {
            let mut desc = compute_desc::<Recorder>(root);
            if at == 0 {
                desc.cs.shader_bytecode = bytes_at_limit(at, MOST_BYTES);
            } else {
                desc.cached_pso.cached_blob = bytes_at_limit(at, MOST_BYTES);
            }
            let _ = device.create_compute_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE);
        });
        assert_eq!(
            compute(device, root, 300 + i32::try_from(at).unwrap_or_default()),
            (0, wanted),
            "compute {list} exactly at the glue's limit: every byte"
        );
    }
}

#[test]
fn a_root_signature_passes_only_with_the_same_device_on_both_sides_alive() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let gone = served.device();
    let none: Vec<String> = Vec::new();
    // Same device: passes (the first test compares every field).
    let mine = root_signature(device, 7621);
    assert_eq!(
        graphics(device, mine, 0).1.len(),
        1,
        "the same device's root signature"
    );
    assert_eq!(
        compute(device, mine, 0).1.len(),
        1,
        "the same device's root signature, compute"
    );
    // Another device's: refused before the implementation.
    let theirs = root_signature(other, 7622);
    assert_eq!(
        graphics(device, theirs, 0),
        (E_INVALIDARG, none.clone()),
        "another device's root signature"
    );
    assert_eq!(
        compute(device, theirs, 0),
        (E_INVALIDARG, none.clone()),
        "another device's root signature, compute"
    );
    // A device no longer alive (a root signature does not hold its device): no owner, refused to every device.
    let orphan = root_signature(gone, 7623);
    assert_eq!(release(gone), 0, "the device's last reference");
    assert_eq!(
        graphics(device, orphan, 0),
        (E_INVALIDARG, none.clone()),
        "a root signature whose device is gone"
    );
    assert_eq!(
        compute(other, orphan, 0),
        (E_INVALIDARG, none.clone()),
        "a root signature whose device is gone, compute"
    );
    // An object that is no root signature of the serving glue's.
    let heap = heap(device, RTV, 1, 7624);
    assert_eq!(
        graphics(device, heap, 0),
        (E_INVALIDARG, none),
        "a heap passed as a root signature"
    );
}

#[test]
fn a_root_signature_made_while_its_device_is_released_is_refused() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let address = device.expose_provenance();
    during_next(ID3D12_DEVICE_CREATE_ROOT_SIGNATURE, move || {
        assert_eq!(
            release(core::ptr::with_exposed_provenance_mut(address)),
            0,
            "the device's last reference"
        )
    });
    let before = live();
    let mut root: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served, released only during the call; the id and the out-pointer are ours.
    let status = unsafe {
        pso_create_root_signature(
            device,
            iid(&ids::IID_ID3D12_ROOT_SIGNATURE).as_ptr(),
            &raw mut root,
        )
    };
    assert_eq!(
        (status, root.is_null()),
        (E_NOINTERFACE, true),
        "a root signature with no device to record"
    );
    assert_eq!(
        live(),
        before - 1,
        "the root signature given back, and the device with it"
    );
}

/// CopyTextureRegion through the serving glue (descriptors.c): what the recorder received.
#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn copy_region(list: Raw, destination: Raw, source: Raw) -> Vec<String> {
    // SAFETY: `list` is a list the serving glue served, the resources null or objects.
    received_by_the_implementation(|| unsafe { pso_copy_texture_region(list, destination, source) })
}

#[test]
fn a_texture_copys_resources_pass_only_with_the_lists_device_on_both_sides_alive() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let gone = served.device();
    let list = list(device);
    let destination = resource(device, BUFFER, 512, 7631);
    let source = resource(device, TEXTURE_2D, 64, 7632);
    let received = copy_region(list, destination, source);
    assert_eq!(received.len(), 1, "both of the list's device");
    for (identity, what) in [(7631, "the destination"), (7632, "the source")] {
        assert!(
            received[0].contains(&format!("resource: #direct3d_12::Resource@{identity}")),
            "{what} by its identity: {received:?}"
        );
    }
    assert!(
        received[0].contains("dst_x=1, dst_y=2, dst_z=0"),
        "the place: {received:?}"
    );
    let none: Vec<String> = Vec::new();
    let theirs = resource(other, BUFFER, 512, 7633);
    assert_eq!(
        copy_region(list, theirs, source),
        none,
        "another device's destination"
    );
    assert_eq!(
        copy_region(list, destination, theirs),
        none,
        "another device's source"
    );
    let orphan = resource(gone, BUFFER, 512, 7634);
    let orphan_list = self::list(gone);
    let own = resource(gone, BUFFER, 512, 7635);
    assert_eq!(
        copy_region(orphan_list, own, own).len(),
        1,
        "the gone device's own, while it lives"
    );
    assert_eq!(release(gone), 0, "the device's last reference");
    assert_eq!(
        copy_region(list, orphan, source),
        none,
        "a destination whose device is gone"
    );
    assert_eq!(
        copy_region(orphan_list, own, own),
        none,
        "a list whose device is gone: no owner on the call's side"
    );
    assert_eq!(
        copy_region(orphan_list, destination, source),
        none,
        "a list whose device is gone, resources of a live device"
    );
}

// The calling glue, over the stand-in.

/// What the stand-in was passed by the last pipeline state creation or texture copy, and how many came.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn stand_in_pipeline() -> (u32, String) {
    // SAFETY: the stand-in's record, read on the test's one thread; its text ends at a zero byte.
    unsafe {
        (
            standin_pipeline_calls(),
            core::ffi::CStr::from_ptr(standin_pipeline_text())
                .to_string_lossy()
                .into_owned(),
        )
    }
}

fn system_root(
    device: &SystemDevice<SystemDirect3D12>,
) -> wcontainers_direct3d_12_direct::SystemRootSignature<SystemDirect3D12> {
    match device.create_root_signature(1, &[1, 2, 3, 4], &ids::IID_ID3D12_ROOT_SIGNATURE) {
        Ok(UnknownObject::RootSignature(root)) => root,
        _ => panic!("the stand-in's root signature"),
    }
}

#[test]
fn the_system_is_passed_every_field_and_a_copy_of_every_byte_the_description_names() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let root = system_root(&device);
    assert!(
        device
            .create_graphics_pipeline_state(
                &graphics_desc(Some(&root)),
                &ids::IID_ID3D12_PIPELINE_STATE
            )
            .is_ok(),
        "a pipeline state"
    );
    let (_, text) = stand_in_pipeline();
    assert_eq!(
        text,
        graphics_text(root.raw().addr()),
        "every field, each empty list null"
    );
    assert!(
        device
            .create_graphics_pipeline_state(&graphics_desc(None), &ids::IID_ID3D12_PIPELINE_STATE)
            .is_ok(),
        "no root signature"
    );
    assert_eq!(
        stand_in_pipeline().1,
        graphics_text(0),
        "no root signature: null"
    );
    assert!(
        device
            .create_compute_pipeline_state(
                &compute_desc(Some(&root)),
                &ids::IID_ID3D12_PIPELINE_STATE
            )
            .is_ok(),
        "a compute pipeline state"
    );
    assert_eq!(
        stand_in_pipeline().1,
        format!(
            "root={:x} cs=[81,82] node=1 cached=[102] flags=0",
            root.raw().addr()
        ),
        "every field"
    );
}

#[test]
fn the_system_is_passed_null_for_every_empty_list() {
    let _serial = serial();
    use wcontainers_direct3d_12::structures::{CachedPipelineState, ShaderBytecode};
    let api = system();
    let device = system_device(&api);
    let mut desc = graphics_desc::<SystemDirect3D12>(None);
    for shader in [
        &mut desc.vs,
        &mut desc.ps,
        &mut desc.ds,
        &mut desc.hs,
        &mut desc.gs,
    ] {
        *shader = ShaderBytecode {
            shader_bytecode: Vec::new(),
        };
    }
    desc.stream_output.so_declaration = Vec::new();
    desc.stream_output.buffer_strides = Vec::new();
    desc.input_layout.input_element_descs = Vec::new();
    desc.cached_pso = CachedPipelineState {
        cached_blob: Vec::new(),
    };
    assert!(
        device
            .create_graphics_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE)
            .is_ok(),
        "every list empty"
    );
    let wanted = graphics_text(0)
        .replace("vs=[17,18,19] ps=[33,34]", "vs=null/0 ps=null/0")
        .replace("hs=[65]", "hs=null/0")
        .replace(
            "so=(1 SV_Position 2 0 4 0)(0 TEXCOORD 1 1 2 1) strides=16,20,",
            "so=null strides=null",
        )
        .replace(
            "layout=(POSITION 0 6 0 0 0 0)(COLOR 1 28 1 12 1 2)",
            "layout=null",
        )
        .replace("cached=[119,136,153,170]", "cached=null/0");
    assert_eq!(
        stand_in_pipeline().1,
        wanted,
        "each empty list null, its count zero"
    );
    let desc = wcontainers_direct3d_12::structures::ComputePipelineStateDesc {
        cs: ShaderBytecode {
            shader_bytecode: Vec::new(),
        },
        cached_pso: CachedPipelineState {
            cached_blob: Vec::new(),
        },
        ..compute_desc::<SystemDirect3D12>(None)
    };
    assert!(
        device
            .create_compute_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE)
            .is_ok(),
        "both lists empty"
    );
    assert_eq!(
        stand_in_pipeline().1,
        "root=0 cs=null/0 node=1 cached=null/0 flags=0",
        "each empty list null"
    );
}

#[test]
fn the_calling_glue_passes_a_root_signature_only_of_the_calls_device() {
    let _serial = serial();
    use wcontainers_component_object_model::constants::E_INVALIDARG as REFUSED;
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let theirs = system_root(&other);
    // A root signature no device method made (the export's): no device recorded.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_ROOT)
    };
    let Ok(UnknownObject::RootSignature(unrecorded)) =
        api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_ROOT_SIGNATURE)
    else {
        panic!("a root signature by the export")
    };
    let mine = system_root(&device);
    let (before, _) = stand_in_pipeline();
    for (root, what) in [(&theirs, "another device's"), (&unrecorded, "no device's")] {
        assert!(
            matches!(device.create_graphics_pipeline_state(&graphics_desc(Some(root)), &ids::IID_ID3D12_PIPELINE_STATE), Err(status) if status == REFUSED),
            "{what} root signature"
        );
        assert!(
            matches!(device.create_compute_pipeline_state(&compute_desc(Some(root)), &ids::IID_ID3D12_PIPELINE_STATE), Err(status) if status == REFUSED),
            "{what} root signature, compute"
        );
    }
    assert_eq!(stand_in_pipeline().0, before, "the system never called");
    assert!(
        device
            .create_compute_pipeline_state(
                &compute_desc(Some(&mine)),
                &ids::IID_ID3D12_PIPELINE_STATE
            )
            .is_ok(),
        "the device's own"
    );
    assert_eq!(stand_in_pipeline().0, before + 1, "the system called once");
}

/// A texture copy location of `resource`: the placed footprint (offset 256, R8G8B8A8_UNORM, 4 x 2 x 1, rows 256 apart), or
/// subresource 2; each union member read from the same bytes, as the Rust form holds it.
fn location<'a>(
    resource: Option<&'a SystemResource<SystemDirect3D12>>,
    placed: bool,
) -> wcontainers_direct3d_12::structures::TextureCopyLocation<'a, SystemDirect3D12> {
    use wcontainers_direct3d_12::structures as data;
    let format = wcontainers_directx_graphics_infrastructure::enumerations::Format;
    let footprint = if placed {
        data::PlacedSubresourceFootprint {
            offset: 256,
            footprint: data::SubresourceFootprint {
                format: format(28),
                width: 4,
                height: 2,
                depth: 1,
                row_pitch: 256,
            },
        }
    } else {
        data::PlacedSubresourceFootprint {
            offset: 2,
            footprint: data::SubresourceFootprint {
                format: format(0),
                width: 0,
                height: 0,
                depth: 0,
                row_pitch: 0,
            },
        }
    };
    data::TextureCopyLocation {
        resource,
        type_: wcontainers_direct3d_12::enumerations::TextureCopyType(i32::from(placed)),
        anonymous: data::TextureCopyLocationAnonymous {
            placed_footprint: footprint,
            subresource_index: if placed { 256 } else { 2 },
        },
    }
}

#[test]
fn the_calling_glue_passes_a_texture_copys_resources_only_of_the_lists_device() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let destination = system_resource(&device, BUFFER, 512);
    let source = system_resource(&device, TEXTURE_2D, 64);
    list.copy_texture_region(
        &location(Some(&destination), true),
        1,
        2,
        0,
        &location(Some(&source), false),
        None,
    );
    let (calls, text) = stand_in_pipeline();
    assert_eq!(
        text,
        format!(
            "at=1,2,0 box=null dst={:x},1,256,28,4,2,1,256 src={:x},0,2",
            destination.raw().addr(),
            source.raw().addr()
        ),
        "both of the list's device, every field"
    );
    let theirs = system_resource(&other, BUFFER, 512);
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_RESOURCE)
    };
    let Ok(UnknownObject::Resource(unrecorded)) =
        api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_RESOURCE)
    else {
        panic!("a resource by the export")
    };
    list.copy_texture_region(
        &location(Some(&theirs), true),
        1,
        2,
        0,
        &location(Some(&source), false),
        None,
    );
    list.copy_texture_region(
        &location(Some(&destination), true),
        1,
        2,
        0,
        &location(Some(&theirs), false),
        None,
    );
    list.copy_texture_region(
        &location(Some(&unrecorded), true),
        1,
        2,
        0,
        &location(Some(&source), false),
        None,
    );
    // A list no device method made (the export's): no device on the call's side.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_LIST)
    };
    let Ok(UnknownObject::GraphicsCommandList(no_device)) = api.create_device(
        None,
        FeatureLevel(0xb000),
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) else {
        panic!("a list by the export")
    };
    no_device.copy_texture_region(
        &location(Some(&destination), true),
        1,
        2,
        0,
        &location(Some(&source), false),
        None,
    );
    assert_eq!(
        stand_in_pipeline().0,
        calls,
        "another device's resource, one no device made, or a list no device made: the system never called"
    );
}

#[test]
fn the_system_is_passed_each_shader_from_its_own_bytes() {
    let _serial = serial();
    // Every shader of its own length and bytes, none empty: a shader passed with another's bytes or length differs.
    let api = system();
    let device = system_device(&api);
    let mut desc = graphics_desc::<SystemDirect3D12>(None);
    desc.vs.shader_bytecode = vec![1, 2, 3];
    desc.ps.shader_bytecode = vec![4, 5];
    desc.ds.shader_bytecode = vec![6];
    desc.hs.shader_bytecode = vec![7, 8, 9, 10];
    desc.gs.shader_bytecode = vec![11, 12, 13, 14, 15];
    assert!(
        device
            .create_graphics_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE)
            .is_ok(),
        "five shaders"
    );
    let wanted = graphics_text(0).replace(
        "vs=[17,18,19] ps=[33,34] ds=null/0 hs=[65] gs=null/0",
        "vs=[1,2,3] ps=[4,5] ds=[6] hs=[7,8,9,10] gs=[11,12,13,14,15]",
    );
    assert_eq!(
        stand_in_pipeline().1,
        wanted,
        "each shader its own bytes, its own length"
    );
}

#[test]
fn the_system_is_passed_null_for_a_gap_and_every_other_text_as_given() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let mut desc = graphics_named_desc::<SystemDirect3D12>(None, 0, None);
    desc.input_layout.input_element_descs[1].semantic_name = std::ffi::CString::default();
    assert!(
        device
            .create_graphics_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE)
            .is_ok(),
        "a gap and an empty name"
    );
    let wanted = graphics_text(0)
        .replace("(0 TEXCOORD 1 1 2 1)", "(0 <gap> 1 1 2 1)")
        .replace("(COLOR 1 28 1 12 1 2)", "( 1 28 1 12 1 2)");
    assert_eq!(
        stand_in_pipeline().1,
        wanted,
        "the gap's name null, the empty name an empty text"
    );
}

#[test]
fn the_calling_glue_passes_each_list_at_the_glues_limit_and_refuses_one_past_it() {
    let _serial = serial();
    use wcontainers_component_object_model::constants::E_INVALIDARG as REFUSED;
    let api = system();
    let device = system_device(&api);
    for (at, (list, limit)) in GRAPHICS_LISTS.iter().enumerate() {
        assert!(
            device
                .create_graphics_pipeline_state(
                    &graphics_at_limit(None, at),
                    &ids::IID_ID3D12_PIPELINE_STATE
                )
                .is_ok(),
            "{list} at its limit"
        );
        let (calls, text) = stand_in_pipeline();
        let (old, new) = long_list_text(at, *limit);
        assert_eq!(
            text,
            graphics_text(0).replace(&old, &new),
            "{list} at its limit: every element, its count"
        );
        let mut past = graphics_at_limit::<SystemDirect3D12>(None, at);
        match at {
            0 => past.vs.shader_bytecode.push(1),
            1 => past.ps.shader_bytecode.push(1),
            2 => past.ds.shader_bytecode.push(1),
            3 => past.hs.shader_bytecode.push(1),
            4 => past.gs.shader_bytecode.push(1),
            5 => past
                .stream_output
                .so_declaration
                .push(past.stream_output.so_declaration[0].clone()),
            6 => past.stream_output.buffer_strides.push(1),
            7 => past
                .input_layout
                .input_element_descs
                .push(past.input_layout.input_element_descs[0].clone()),
            _ => past.cached_pso.cached_blob.push(1),
        }
        assert!(
            matches!(device.create_graphics_pipeline_state(&past, &ids::IID_ID3D12_PIPELINE_STATE), Err(status) if status == REFUSED),
            "{list} one past its limit: refused"
        );
        assert_eq!(
            stand_in_pipeline().0,
            calls,
            "{list} one past its limit: the system never called"
        );
    }
    for (at, list) in [(0, "cs"), (1, "cached")] {
        let mut desc = compute_desc::<SystemDirect3D12>(None);
        let bytes = bytes_at_limit(at, MOST_BYTES);
        let sum: usize = bytes.iter().map(|byte| usize::from(*byte)).sum();
        if at == 0 {
            desc.cs.shader_bytecode = bytes;
        } else {
            desc.cached_pso.cached_blob = bytes;
        }
        assert!(
            device
                .create_compute_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE)
                .is_ok(),
            "compute {list} at its limit"
        );
        let (calls, text) = stand_in_pipeline();
        let short = "root=0 cs=[81,82] node=1 cached=[102] flags=0";
        let old = if at == 0 {
            "cs=[81,82]"
        } else {
            "cached=[102]"
        };
        assert_eq!(
            text,
            short.replace(old, &format!("{list}={MOST_BYTES}:{sum}")),
            "compute {list} at its limit: every byte"
        );
        if at == 0 {
            desc.cs.shader_bytecode.push(1);
        } else {
            desc.cached_pso.cached_blob.push(1);
        }
        assert!(
            matches!(device.create_compute_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE), Err(status) if status == REFUSED),
            "compute {list} one past its limit: refused"
        );
        assert_eq!(
            stand_in_pipeline().0,
            calls,
            "compute {list} one past its limit: the system never called"
        );
    }
}

#[test]
fn the_system_is_passed_every_element_of_a_long_list() {
    let _serial = serial();
    use wcontainers_direct3d_12::structures::{InputElementDesc, SoDeclarationEntry};
    // Nine stream output entries and nine input elements (d3d12.h allows 512 and 32): each copied as C lays it out, none
    // short.
    let api = system();
    let device = system_device(&api);
    let mut desc = graphics_desc::<SystemDirect3D12>(None);
    let names = [c"A", c"B", c"C", c"D", c"E", c"F", c"G", c"H", c"I"];
    desc.stream_output.so_declaration = (0_u8..9)
        .zip(names)
        .map(|(at, name)| SoDeclarationEntry {
            stream: u32::from(at % 4),
            semantic_name: Some(name.into()),
            semantic_index: u32::from(at),
            start_component: at % 3,
            component_count: 1,
            output_slot: at % 4,
        })
        .collect();
    let first = desc.input_layout.input_element_descs[0].clone();
    desc.input_layout.input_element_descs = (0_u32..9)
        .zip(names)
        .map(|(at, name)| InputElementDesc {
            semantic_name: name.into(),
            semantic_index: at,
            aligned_byte_offset: 4 * at,
            ..first.clone()
        })
        .collect();
    assert!(
        device
            .create_graphics_pipeline_state(&desc, &ids::IID_ID3D12_PIPELINE_STATE)
            .is_ok(),
        "long lists"
    );
    let entries: String = (0_u32..9)
        .zip(["A", "B", "C", "D", "E", "F", "G", "H", "I"])
        .map(|(at, name)| format!("({} {name} {at} {} 1 {})", at % 4, at % 3, at % 4))
        .collect();
    let elements: String = (0_u32..9)
        .zip(["A", "B", "C", "D", "E", "F", "G", "H", "I"])
        .map(|(at, name)| format!("({name} {at} 6 0 {} 0 0)", 4 * at))
        .collect();
    let wanted = graphics_text(0)
        .replace(
            "so=(1 SV_Position 2 0 4 0)(0 TEXCOORD 1 1 2 1)",
            &format!("so={entries}"),
        )
        .replace(
            "layout=(POSITION 0 6 0 0 0 0)(COLOR 1 28 1 12 1 2)",
            &format!("layout={elements}"),
        );
    assert_eq!(stand_in_pipeline().1, wanted, "every element");
}

// ResourceBarrier (src/api.rs `Exception::Selected`): d3d12.h's D3D12_RESOURCE_BARRIER, whose `Type` "determines which type
// to use in the union below" (TRANSITION 0, ALIASING 1, UAV 2), each resource of it judged as every resource a list is
// passed is: of the list's device, both alive.

/// ResourceBarrier through the serving glue (descriptors.c), each barrier its (type, flags, first resource, second
/// resource): what the recorder received.
#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn barriers(list: Raw, each: &[(i32, i32, Raw, Raw)]) -> Vec<String> {
    let types: Vec<i32> = each.iter().map(|barrier| barrier.0).collect();
    let flags: Vec<i32> = each.iter().map(|barrier| barrier.1).collect();
    let first: Vec<Raw> = each.iter().map(|barrier| barrier.2).collect();
    let second: Vec<Raw> = each.iter().map(|barrier| barrier.3).collect();
    let count = u32::try_from(each.len()).unwrap_or(u32::MAX);
    // SAFETY: `list` is a list the serving glue served, each resource null or an object; the four lists are ours, `count`
    // long.
    received_by_the_implementation(|| unsafe {
        bar_resource_barrier(
            list,
            count,
            types.as_ptr(),
            flags.as_ptr(),
            first.as_ptr(),
            second.as_ptr(),
        )
    })
}

/// A transition of resource `identity` (or none) as the recorder shows it: subresource 5, from state 4 to 64
/// (descriptors.c's).
fn shown_transition(identity: Option<u64>, flags: i32) -> String {
    let resource = identity.map_or_else(
        || "none".to_string(),
        |identity| format!("#direct3d_12::Resource@{identity}"),
    );
    format!(
        "ResourceBarrier {{ flags: ResourceBarrierFlags({flags}), anonymous: Transition(ResourceTransitionBarrier {{ resource: {resource}, subresource: 5, state_before: ResourceStates(4), state_after: ResourceStates(64) }}) }}"
    )
}

#[test]
fn each_barrier_reaches_the_implementation_as_the_member_its_type_picks() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let a = resource(device, BUFFER, 512, 7641);
    let b = resource(device, TEXTURE_2D, 64, 7642);
    let none = null_mut();
    let received = barriers(
        list,
        &[
            (0, 0, a, none),
            (1, 2, a, b),
            (2, 0, b, none),
            (1, 0, none, b),
            (2, 1, none, none),
            (0, 0, none, none),
        ],
    );
    let wanted = [
        shown_transition(Some(7641), 0),
        "ResourceBarrier { flags: ResourceBarrierFlags(2), anonymous: Aliasing(ResourceAliasingBarrier { resource_before: #direct3d_12::Resource@7641, resource_after: #direct3d_12::Resource@7642 }) }".to_string(),
        "ResourceBarrier { flags: ResourceBarrierFlags(0), anonymous: Uav(ResourceUavBarrier { resource: #direct3d_12::Resource@7642 }) }".to_string(),
        "ResourceBarrier { flags: ResourceBarrierFlags(0), anonymous: Aliasing(ResourceAliasingBarrier { resource_before: none, resource_after: #direct3d_12::Resource@7642 }) }".to_string(),
        "ResourceBarrier { flags: ResourceBarrierFlags(1), anonymous: Uav(ResourceUavBarrier { resource: none }) }".to_string(),
        shown_transition(None, 0),
    ];
    assert_eq!(
        received,
        vec![format!(
            "ID3D12GraphicsCommandList::ResourceBarrier(barriers={wanted:?})"
        )],
        "every barrier, in order, as its type picks"
    );
    assert_eq!(
        barriers(list, &[]),
        vec!["ID3D12GraphicsCommandList::ResourceBarrier(barriers=[])".to_string()],
        "no barrier"
    );
}

#[test]
fn a_barrier_whose_type_picks_no_member_refuses_the_call() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let list = list(device);
    let a = resource(device, BUFFER, 512, 7643);
    let none: Vec<String> = Vec::new();
    for unknown in [3, -1, i32::MAX] {
        assert_eq!(
            barriers(list, &[(unknown, 0, a, a)]),
            none,
            "type {unknown} alone"
        );
        assert_eq!(
            barriers(list, &[(0, 0, a, null_mut()), (unknown, 0, a, a)]),
            none,
            "type {unknown} after a transition"
        );
    }
    assert_eq!(
        barriers(list, &[(2, 0, a, null_mut())]).len(),
        1,
        "a UAV barrier of the list's device passes"
    );
}

#[test]
fn a_barriers_resources_pass_only_with_the_lists_device_on_both_sides_alive() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let gone = served.device();
    let list = list(device);
    let mine = resource(device, BUFFER, 512, 7644);
    let theirs = resource(other, BUFFER, 512, 7645);
    let none = null_mut();
    let refused: Vec<String> = Vec::new();
    // The same owner passes; another device's resource, in each place a member holds one, refuses the call.
    assert_eq!(
        barriers(list, &[(0, 0, mine, none)]),
        vec![format!(
            "ID3D12GraphicsCommandList::ResourceBarrier(barriers={:?})",
            [shown_transition(Some(7644), 0)]
        )],
        "the list's device's"
    );
    for (each, what) in [
        ((0, 0, theirs, none), "a transition of another device's"),
        ((1, 0, theirs, mine), "an aliasing from another device's"),
        ((1, 0, mine, theirs), "an aliasing to another device's"),
        ((2, 0, theirs, none), "a UAV barrier of another device's"),
    ] {
        assert_eq!(
            barriers(list, &[(2, 0, mine, none), each]),
            refused,
            "{what}"
        );
    }
    // An object of another kind (the list itself) and an address that is no object of the serving glue's: refused.
    assert_eq!(
        barriers(list, &[(2, 0, mine, none), (2, 0, list, none)]),
        refused,
        "an object of another kind"
    );
    assert_eq!(
        barriers(
            list,
            &[
                (2, 0, mine, none),
                (1, 0, mine, core::ptr::without_provenance_mut(0x40))
            ]
        ),
        refused,
        "an address that is no object"
    );
    // No owner: a resource whose device is gone, and a list whose device is gone.
    let orphan = resource(gone, BUFFER, 512, 7646);
    let orphan_list = self::list(gone);
    let own = resource(gone, BUFFER, 512, 7647);
    assert_eq!(
        barriers(orphan_list, &[(1, 0, own, own)]).len(),
        1,
        "the gone device's own, while it lives"
    );
    assert_eq!(release(gone), 0, "the device's last reference");
    assert_eq!(
        barriers(list, &[(0, 0, orphan, none)]),
        refused,
        "a resource whose device is gone"
    );
    assert_eq!(
        barriers(orphan_list, &[(2, 0, own, none)]),
        refused,
        "a list whose device is gone: no owner on the call's side"
    );
    assert_eq!(
        barriers(orphan_list, &[(2, 0, mine, none)]),
        refused,
        "a list whose device is gone, a resource of a live device"
    );
    assert_eq!(
        barriers(orphan_list, &[(2, 0, none, none)]).len(),
        1,
        "a list whose device is gone, no resource to judge"
    );
}

/// A barrier of the Rust form: a transition (subresource 5, state 4 to 64), an aliasing or a UAV barrier, flags `flags`.
fn barrier<'a>(
    member: char,
    flags: i32,
    first: Option<&'a SystemResource<SystemDirect3D12>>,
    second: Option<&'a SystemResource<SystemDirect3D12>>,
) -> wcontainers_direct3d_12::structures::ResourceBarrier<'a, SystemDirect3D12> {
    use wcontainers_direct3d_12::enumerations::{ResourceBarrierFlags, ResourceStates};
    use wcontainers_direct3d_12::structures::{
        ResourceAliasingBarrier, ResourceBarrierAnonymous, ResourceTransitionBarrier,
        ResourceUavBarrier,
    };
    let anonymous = match member {
        't' => ResourceBarrierAnonymous::Transition(ResourceTransitionBarrier {
            resource: first,
            subresource: 5,
            state_before: ResourceStates(4),
            state_after: ResourceStates(64),
        }),
        'a' => ResourceBarrierAnonymous::Aliasing(ResourceAliasingBarrier {
            resource_before: first,
            resource_after: second,
        }),
        _ => ResourceBarrierAnonymous::Uav(ResourceUavBarrier { resource: first }),
    };
    wcontainers_direct3d_12::structures::ResourceBarrier {
        flags: ResourceBarrierFlags(flags),
        anonymous,
    }
}

#[test]
fn the_calling_glue_passes_each_barrier_with_its_type_and_resources_only_of_the_lists_device() {
    let _serial = serial();
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let a = system_resource(&device, BUFFER, 512);
    let b = system_resource(&device, TEXTURE_2D, 64);
    list.resource_barrier(&[
        barrier('t', 0, Some(&a), None),
        barrier('a', 2, Some(&a), Some(&b)),
        barrier('u', 0, Some(&b), None),
        barrier('a', 0, None, Some(&b)),
        barrier('u', 1, None, None),
    ]);
    let (calls, text) = stand_in_pipeline();
    let (a, b) = (a.raw().addr(), b.raw().addr());
    assert_eq!(
        text,
        format!("n=5 (0,0,{a:x},5,4,64) (1,2,{a:x},{b:x}) (2,0,{b:x}) (1,0,0,{b:x}) (2,1,0)"),
        "each barrier's type, flags and member, every resource"
    );
    list.resource_barrier(&[]);
    assert_eq!(
        stand_in_pipeline(),
        (calls + 1, "n=0".to_string()),
        "no barrier"
    );
    let calls = calls + 1;
    let a = system_resource(&device, BUFFER, 512);
    let theirs = system_resource(&other, BUFFER, 512);
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_RESOURCE)
    };
    let Ok(UnknownObject::Resource(unrecorded)) =
        api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_RESOURCE)
    else {
        panic!("a resource by the export")
    };
    for refused in [&theirs, &unrecorded] {
        list.resource_barrier(&[
            barrier('u', 0, Some(&a), None),
            barrier('t', 0, Some(refused), None),
        ]);
        list.resource_barrier(&[barrier('a', 0, Some(&a), Some(refused))]);
        list.resource_barrier(&[barrier('a', 0, Some(refused), Some(&a))]);
        list.resource_barrier(&[barrier('u', 0, Some(refused), None)]);
    }
    // A list no device method made (the export's): no device on the call's side.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_LIST)
    };
    let Ok(UnknownObject::GraphicsCommandList(no_device)) = api.create_device(
        None,
        FeatureLevel(0xb000),
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) else {
        panic!("a list by the export")
    };
    no_device.resource_barrier(&[barrier('u', 0, Some(&a), None)]);
    assert_eq!(
        stand_in_pipeline().0,
        calls,
        "another device's resource, one no device made, or a list no device made: the system never called"
    );
    list.resource_barrier(&[barrier('u', 0, Some(&a), None)]);
    assert_eq!(
        stand_in_pipeline(),
        (calls + 1, format!("n=1 (2,0,{:x})", a.raw().addr())),
        "the list's device's, once"
    );
}

// ---- The device line's plain object arguments: an object passes only to a call of the device that made it, both alive
// (d3d12.h: each object is of "the device that created" it, ID3D12DeviceChild::GetDevice). ExecuteCommandLists' lists
// are such objects too: each null, or a list of the queue's device.

#[expect(
    unsafe_code,
    reason = "descriptors.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn obj_create_queue(device: Raw, riid: *const u8, out: *mut Raw) -> i32;
    fn obj_create_fence(device: Raw, riid: *const u8, out: *mut Raw) -> i32;
    fn obj_execute(queue: Raw, count: u32, lists: *const Raw);
    fn obj_signal(queue: Raw, fence: Raw, value: u64) -> i32;
    fn obj_set_pipeline_state(list: Raw, state: Raw);
    fn obj_copy_buffer_region(list: Raw, destination: Raw, source: Raw);
    fn standin_object_calls() -> u32;
}

/// An object of identity `identity` that `make` (one of descriptors.c's makers) asks the serving glue's `device` for.
fn made_by(
    device: Raw,
    identity: u64,
    make: unsafe extern "C" fn(Raw, *const u8, *mut Raw) -> i32,
    riid: &Guid,
) -> Raw {
    answer_next(identity);
    let mut made: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served and `make` a maker of descriptors.c's; the id and the
    // out-pointer are ours.
    let status = unsafe { make(device, iid(riid).as_ptr(), &raw mut made) };
    assert_eq!(status, 0, "made");
    made
}

/// A list of identity `identity` that `device` makes with `allocator`, or the status it answers.
fn list_with(device: Raw, allocator: Raw, identity: u64) -> Result<Raw, i32> {
    answer_next(identity);
    let mut list: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served, `allocator` an object; the id and the out-pointer are ours.
    let status = unsafe {
        desc_create_list_with(
            device,
            allocator,
            iid(&ids::IID_ID3D12_GRAPHICS_COMMAND_LIST).as_ptr(),
            &raw mut list,
        )
    };
    if status == 0 { Ok(list) } else { Err(status) }
}

/// A list of identity `identity` made by `device`, with an allocator of its own (of identity `identity + 1`).
fn named_list(device: Raw, identity: u64) -> Raw {
    let allocator = made_by(
        device,
        identity + 1,
        desc_create_by_allocator,
        &ids::IID_ID3D12_COMMAND_ALLOCATOR,
    );
    list_with(device, allocator, identity).expect("a list")
}

/// A compute pipeline state of identity `identity` made by `device` with its root signature `root`.
fn pipeline(device: Raw, root: Raw, identity: u64) -> Raw {
    answer_next(identity);
    let mut made: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `device` is a device the serving glue served, `root` its root signature; the id and the out-pointer are ours.
    let status = unsafe {
        pso_create_compute(
            device,
            root,
            0,
            iid(&ids::IID_ID3D12_PIPELINE_STATE).as_ptr(),
            &raw mut made,
        )
    };
    assert_eq!(status, 0, "a pipeline state");
    made
}

/// ExecuteCommandLists of `lists` through the serving glue: what the recorder received.
#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn execute(queue: Raw, lists: &[Raw]) -> Vec<String> {
    let count = u32::try_from(lists.len()).expect("a short list");
    // SAFETY: `queue` is a queue the serving glue served; `lists` holds `count` objects or nulls.
    received_by_the_implementation(|| unsafe { obj_execute(queue, count, lists.as_ptr()) })
}

/// The recorder's line for an ExecuteCommandLists of the lists of these identities (none for `None`).
fn execute_line(identities: &[Option<u64>]) -> Vec<String> {
    let lists: Vec<String> = identities
        .iter()
        .map(|identity| {
            identity.map_or_else(
                || "\"none\"".to_string(),
                |identity| format!("\"#direct3d_12::GraphicsCommandList@{identity}\""),
            )
        })
        .collect();
    vec![format!(
        "ID3D12CommandQueue::ExecuteCommandLists(command_lists=[{}])",
        lists.join(", ")
    )]
}

#[test]
fn a_queue_runs_only_lists_of_its_own_device_both_alive() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let gone = served.device();
    let queue = made_by(
        device,
        7801,
        obj_create_queue,
        &ids::IID_ID3D12_COMMAND_QUEUE,
    );
    let first = named_list(device, 7802);
    let second = named_list(device, 7804);
    assert_eq!(
        execute(queue, &[first, null_mut(), second]),
        execute_line(&[Some(7802), None, Some(7804)]),
        "the queue's device's lists, and a null, in order"
    );
    assert_eq!(execute(queue, &[]), execute_line(&[]), "no list");
    let none: Vec<String> = Vec::new();
    let theirs = named_list(other, 7806);
    assert_eq!(
        execute(queue, &[first, theirs]),
        none,
        "another device's list, after one of the queue's"
    );
    let orphan = named_list(gone, 7808);
    let gone_queue = made_by(gone, 7810, obj_create_queue, &ids::IID_ID3D12_COMMAND_QUEUE);
    assert_eq!(
        execute(gone_queue, &[orphan]),
        execute_line(&[Some(7808)]),
        "the gone device's own, while it lives"
    );
    assert_eq!(release(gone), 0, "the device's last reference");
    assert_eq!(
        execute(queue, &[orphan]),
        none,
        "a list whose device is gone"
    );
    assert_eq!(
        execute(gone_queue, &[orphan]),
        none,
        "a queue whose device is gone: no owner on the call's side"
    );
    assert_eq!(
        execute(gone_queue, &[]),
        execute_line(&[]),
        "no list, for which no device is asked"
    );
    let rtv = heap(device, RTV, 1, 7811);
    assert_eq!(execute(queue, &[rtv]), none, "a heap passed as a list");
    let allocator = made_by(
        device,
        7812,
        desc_create_by_allocator,
        &ids::IID_ID3D12_COMMAND_ALLOCATOR,
    );
    assert_eq!(
        execute(queue, &[first, allocator]),
        none,
        "an allocator passed as a list"
    );
    let unknown: Raw = core::ptr::with_exposed_provenance_mut(SERVED_BASE as usize);
    assert_eq!(
        execute(queue, &[unknown]),
        none,
        "an address that is no object"
    );
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn signal(queue: Raw, fence: Raw) -> (i32, Vec<String>) {
    let mut status = 0;
    // SAFETY: `queue` is a queue the serving glue served, `fence` an object.
    let received =
        received_by_the_implementation(|| status = unsafe { obj_signal(queue, fence, 5) });
    (status, received)
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn set_pipeline_state(list: Raw, state: Raw) -> Vec<String> {
    // SAFETY: `list` is a list the serving glue served, `state` an object.
    received_by_the_implementation(|| unsafe { obj_set_pipeline_state(list, state) })
}

#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn copy_buffer(list: Raw, destination: Raw, source: Raw) -> Vec<String> {
    // SAFETY: `list` is a list the serving glue served, the resources objects.
    received_by_the_implementation(|| unsafe { obj_copy_buffer_region(list, destination, source) })
}

#[test]
fn each_plain_object_argument_passes_only_with_the_calls_device_both_alive() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let other = served.device();
    let gone = served.device();
    let none: Vec<String> = Vec::new();
    // Signal: a fence of the queue's device.
    let queue = made_by(
        device,
        7821,
        obj_create_queue,
        &ids::IID_ID3D12_COMMAND_QUEUE,
    );
    let fence = made_by(device, 7822, obj_create_fence, &ids::IID_ID3D12_FENCE);
    let their_fence = made_by(other, 7823, obj_create_fence, &ids::IID_ID3D12_FENCE);
    let orphan_fence = made_by(gone, 7824, obj_create_fence, &ids::IID_ID3D12_FENCE);
    assert_eq!(
        signal(queue, fence),
        (
            0,
            vec![
                "ID3D12CommandQueue::Signal(fence=\"#direct3d_12::Fence@7822\", value=5)"
                    .to_string()
            ]
        ),
        "the queue's device's fence"
    );
    assert_eq!(
        signal(queue, their_fence),
        (E_INVALIDARG, none.clone()),
        "another device's fence"
    );
    // SetPipelineState: a pipeline state of the list's device.
    let list = named_list(device, 7825);
    let state = pipeline(device, root_signature(device, 7827), 7828);
    let their_state = pipeline(other, root_signature(other, 7829), 7830);
    assert_eq!(set_pipeline_state(list, state), vec!["ID3D12GraphicsCommandList::SetPipelineState(pipeline_state=\"#direct3d_12::PipelineState@7828\")".to_string()], "the list's device's");
    assert_eq!(
        set_pipeline_state(list, their_state),
        none,
        "another device's pipeline state"
    );
    // CopyBufferRegion: both resources of the list's device.
    let (a, b) = (
        resource(device, BUFFER, 64, 7831),
        resource(device, BUFFER, 64, 7832),
    );
    let theirs = resource(other, BUFFER, 64, 7833);
    let copied = "ID3D12GraphicsCommandList::CopyBufferRegion(dst_buffer=\"#direct3d_12::Resource@7831\", dst_offset=4, src_buffer=\"#direct3d_12::Resource@7832\", src_offset=8, num_bytes=16)";
    assert_eq!(
        copy_buffer(list, a, b),
        vec![copied.to_string()],
        "both of the list's device"
    );
    assert_eq!(
        copy_buffer(list, theirs, b),
        none,
        "another device's destination"
    );
    assert_eq!(
        copy_buffer(list, a, theirs),
        none,
        "another device's source"
    );
    // CreateCommandList: an allocator of the device asked.
    let their_allocator = made_by(
        other,
        7834,
        desc_create_by_allocator,
        &ids::IID_ID3D12_COMMAND_ALLOCATOR,
    );
    let asked = calls(ID3D12_DEVICE_CREATE_COMMAND_LIST).len();
    assert_eq!(
        list_with(device, their_allocator, 7835),
        Err(E_INVALIDARG),
        "another device's allocator"
    );
    assert_eq!(
        calls(ID3D12_DEVICE_CREATE_COMMAND_LIST).len(),
        asked,
        "refused before the implementation is asked"
    );
    // A device gone: its objects have no owner, and a call of its objects none either.
    let gone_list = named_list(gone, 7836);
    let gone_resource = resource(gone, BUFFER, 64, 7838);
    assert_eq!(
        copy_buffer(gone_list, gone_resource, gone_resource).len(),
        1,
        "the gone device's own, while it lives"
    );
    assert_eq!(release(gone), 0, "the device's last reference");
    assert_eq!(
        signal(queue, orphan_fence),
        (E_INVALIDARG, none.clone()),
        "a fence whose device is gone"
    );
    assert_eq!(
        copy_buffer(list, a, gone_resource),
        none,
        "a resource whose device is gone"
    );
    assert_eq!(
        copy_buffer(gone_list, gone_resource, gone_resource),
        none,
        "a list whose device is gone"
    );
    // An object of another kind.
    assert_eq!(
        set_pipeline_state(list, fence),
        none,
        "a fence passed as a pipeline state"
    );
}

// The calling glue, over the stand-in.

/// How many calls passing plain objects the stand-in was made, and what it was passed during `call` (each object's
/// address, and the numbers beside it).
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn objects_passed(call: impl FnOnce()) -> (u32, Vec<u64>) {
    // SAFETY: the stand-in's count, read on the test's one thread.
    let before = unsafe { standin_object_calls() };
    let passed = received_by_the_system(call);
    // SAFETY: as above.
    (unsafe { standin_object_calls() } - before, passed)
}

fn system_queue(
    device: &SystemDevice<SystemDirect3D12>,
) -> wcontainers_direct3d_12_direct::SystemCommandQueue<SystemDirect3D12> {
    let desc = wcontainers_direct3d_12::structures::CommandQueueDesc {
        type_: CommandListType(0),
        priority: 0,
        flags: wcontainers_direct3d_12::enumerations::CommandQueueFlags(0),
        node_mask: 1,
    };
    match device.create_command_queue(&desc, &ids::IID_ID3D12_COMMAND_QUEUE) {
        Ok(UnknownObject::CommandQueue(queue)) => queue,
        _ => panic!("the stand-in's queue"),
    }
}

fn address_of(object: Raw) -> u64 {
    object.addr() as u64
}

#[test]
fn the_system_runs_only_lists_of_the_queues_device() {
    let _serial = serial();
    use wcontainers_direct3d_12::{CommandListRef, CommandQueue as _};
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let queue = system_queue(&device);
    let (first, second) = (system_list(&device), system_list(&device));
    let theirs = system_list(&other);
    let as_list = |list| Some(CommandListRef::GraphicsCommandList(list));
    assert_eq!(
        objects_passed(|| queue.execute_command_lists(&[as_list(&first), None, as_list(&second)])),
        (
            1,
            vec![address_of(first.raw()), 0, address_of(second.raw())]
        ),
        "the queue's device's lists and a null, in order"
    );
    assert_eq!(
        objects_passed(|| queue.execute_command_lists(&[])),
        (1, Vec::new()),
        "no list"
    );
    assert_eq!(
        objects_passed(|| queue.execute_command_lists(&[as_list(&first), as_list(&theirs)])),
        (0, Vec::new()),
        "another device's list: the system never called"
    );
    // A list no device method made (the export's): no device to compare.
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_LIST)
    };
    let Ok(UnknownObject::GraphicsCommandList(no_device)) = api.create_device(
        None,
        FeatureLevel(0xb000),
        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    ) else {
        panic!("a list by the export")
    };
    assert_eq!(
        objects_passed(|| queue.execute_command_lists(&[as_list(&no_device)])),
        (0, Vec::new()),
        "a list no device made"
    );
}

#[test]
fn the_system_is_passed_only_plain_objects_of_the_calls_device() {
    let _serial = serial();
    use wcontainers_direct3d_12::{CommandQueue as _, enumerations as kinds};
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let queue = system_queue(&device);
    let fence = |device: &SystemDevice<SystemDirect3D12>| match device.create_fence(
        0,
        kinds::FenceFlags(0),
        &ids::IID_ID3D12_FENCE,
    ) {
        Ok(UnknownObject::Fence(fence)) => fence,
        _ => panic!("the stand-in's fence"),
    };
    let (mine, theirs) = (fence(&device), fence(&other));
    assert_eq!(
        objects_passed(|| assert_eq!(queue.signal(&mine, 9), Ok(()))),
        (1, vec![address_of(mine.raw()), 9]),
        "the queue's device's fence"
    );
    assert_eq!(
        objects_passed(|| assert_eq!(
            queue.signal(&theirs, 9),
            Err(wcontainers_component_object_model::constants::E_INVALIDARG)
        )),
        (0, Vec::new()),
        "another device's fence"
    );
    let list = system_list(&device);
    let state = |device: &SystemDevice<SystemDirect3D12>| match device
        .create_compute_pipeline_state(&compute_desc(None), &ids::IID_ID3D12_PIPELINE_STATE)
    {
        Ok(UnknownObject::PipelineState(state)) => state,
        _ => panic!("the stand-in's pipeline state"),
    };
    let (my_state, their_state) = (state(&device), state(&other));
    assert_eq!(
        objects_passed(|| list.set_pipeline_state(&my_state)),
        (1, vec![address_of(my_state.raw())]),
        "the list's device's pipeline state"
    );
    assert_eq!(
        objects_passed(|| list.set_pipeline_state(&their_state)),
        (0, Vec::new()),
        "another device's pipeline state"
    );
    let (a, b) = (
        system_resource(&device, BUFFER, 64),
        system_resource(&device, BUFFER, 64),
    );
    let their_resource = system_resource(&other, BUFFER, 64);
    assert_eq!(
        objects_passed(|| list.copy_buffer_region(&a, 4, &b, 8, 16)),
        (1, vec![address_of(a.raw()), 4, address_of(b.raw()), 8, 16]),
        "both of the list's device"
    );
    assert_eq!(
        objects_passed(|| list.copy_buffer_region(&their_resource, 4, &b, 8, 16)),
        (0, Vec::new()),
        "another device's destination"
    );
    assert_eq!(
        objects_passed(|| list.copy_buffer_region(&a, 4, &their_resource, 8, 16)),
        (0, Vec::new()),
        "another device's source"
    );
    let Ok(UnknownObject::CommandAllocator(allocator)) =
        device.create_command_allocator(CommandListType(0), &ids::IID_ID3D12_COMMAND_ALLOCATOR)
    else {
        panic!("an allocator")
    };
    let Ok(UnknownObject::CommandAllocator(their_allocator)) =
        other.create_command_allocator(CommandListType(0), &ids::IID_ID3D12_COMMAND_ALLOCATOR)
    else {
        panic!("an allocator")
    };
    let made = |allocator, initial| {
        objects_passed(|| {
            assert!(
                device
                    .create_command_list(
                        0,
                        CommandListType(0),
                        allocator,
                        initial,
                        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST
                    )
                    .is_ok()
            )
        })
    };
    assert_eq!(
        made(&allocator, Some(&my_state)),
        (
            1,
            vec![address_of(allocator.raw()), address_of(my_state.raw())]
        ),
        "the device's allocator and initial state"
    );
    assert_eq!(
        made(&allocator, None),
        (1, vec![address_of(allocator.raw()), 0]),
        "no initial state"
    );
    let refused = |allocator, initial| {
        objects_passed(|| {
            assert!(
                device
                    .create_command_list(
                        0,
                        CommandListType(0),
                        allocator,
                        initial,
                        &ids::IID_ID3D12_GRAPHICS_COMMAND_LIST
                    )
                    .is_err()
            )
        })
    };
    assert_eq!(
        refused(&their_allocator, None),
        (0, Vec::new()),
        "another device's allocator"
    );
    assert_eq!(
        refused(&allocator, Some(&their_state)),
        (0, Vec::new()),
        "another device's initial state"
    );
}

#[expect(
    unsafe_code,
    reason = "descriptors.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn obj_create_query_heap(device: Raw, riid: *const u8, out: *mut Raw) -> i32;
    fn obj_call(
        this: Raw,
        slot: i32,
        shape: i32,
        a: Raw,
        b: Raw,
        handle: u64,
        riid: *const u8,
    ) -> i32;
}

/// One call of the slot and form `call` (descriptors.c `obj_call`) of the serving glue's object `this`, passing `a` and `b`
/// (and `handle` to a view): its status, and what the recorder received.
#[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
fn object_call(this: Raw, call: (i32, i32), a: Raw, b: Raw, handle: u64) -> (i32, Vec<String>) {
    let riid = iid(&ids::IID_ID3D12_GRAPHICS_COMMAND_LIST);
    let mut status = 0;
    // SAFETY: `this` is an object the serving glue served whose interface has the slot; `a` and `b` objects or null.
    let received = received_by_the_implementation(|| {
        status = unsafe { obj_call(this, call.0, call.1, a, b, handle, riid.as_ptr()) }
    });
    (status, received)
}

/// A device's objects of each kind a call below takes, each of its own identity from `base` on: a root signature, an
/// allocator, a pipeline state, a CBV_SRV_UAV heap, a query heap and a buffer.
struct Owned {
    root: Raw,
    allocator: Raw,
    state: Raw,
    heap: Raw,
    queries: Raw,
    buffer: Raw,
}

fn owned(device: Raw, base: u64) -> Owned {
    let root = root_signature(device, base);
    Owned {
        root,
        allocator: made_by(
            device,
            base + 1,
            desc_create_by_allocator,
            &ids::IID_ID3D12_COMMAND_ALLOCATOR,
        ),
        state: pipeline(device, root, base + 2),
        heap: heap(device, CBV_SRV_UAV, 2, base + 3),
        queries: made_by(
            device,
            base + 4,
            obj_create_query_heap,
            &ids::IID_ID3D12_QUERY_HEAP,
        ),
        buffer: resource(device, BUFFER, 64, base + 5),
    }
}

#[test]
fn every_other_object_argument_of_the_set_passes_only_with_the_calls_device() {
    let _serial = serial();
    let served = Served::new();
    let (device, other) = (served.device(), served.device());
    let list = named_list(device, 7851);
    let (mine, theirs) = (owned(device, 7860), owned(other, 7870));
    let srv = start(mine.heap);
    let rtv = start(heap(device, RTV, 1, 7880));
    // (what, receiver, (slot, form), the device's own objects, then the same call with each in turn of the other device's,
    // the descriptor a view is made at, the status a refusal answers): with the device's own each reaches the
    // implementation once, naming every object by its identity; with one of the other device's, never.
    let cases: [(&str, Raw, (i32, i32), [Raw; 2], Vec<[Raw; 2]>, u64, i32); 10] = [
        (
            "SetComputeRootSignature",
            list,
            (29, 0),
            [mine.root, null_mut()],
            vec![[theirs.root, null_mut()]],
            0,
            0,
        ),
        (
            "SetGraphicsRootSignature",
            list,
            (30, 0),
            [mine.root, null_mut()],
            vec![[theirs.root, null_mut()]],
            0,
            0,
        ),
        (
            "SetDescriptorHeaps",
            list,
            (28, 1),
            [mine.heap, null_mut()],
            vec![[theirs.heap, null_mut()]],
            0,
            0,
        ),
        (
            "BeginQuery",
            list,
            (52, 2),
            [mine.queries, null_mut()],
            vec![[theirs.queries, null_mut()]],
            0,
            0,
        ),
        (
            "EndQuery",
            list,
            (53, 2),
            [mine.queries, null_mut()],
            vec![[theirs.queries, null_mut()]],
            0,
            0,
        ),
        (
            "ResolveQueryData",
            list,
            (54, 3),
            [mine.queries, mine.buffer],
            vec![[theirs.queries, mine.buffer], [mine.queries, theirs.buffer]],
            0,
            0,
        ),
        (
            "Reset",
            list,
            (10, 4),
            [mine.allocator, mine.state],
            vec![
                [theirs.allocator, mine.state],
                [mine.allocator, theirs.state],
            ],
            0,
            E_INVALIDARG,
        ),
        (
            "CreateShaderResourceView",
            device,
            (18, 5),
            [mine.buffer, null_mut()],
            vec![[theirs.buffer, null_mut()]],
            srv,
            0,
        ),
        (
            "CreateRenderTargetView",
            device,
            (20, 5),
            [mine.buffer, null_mut()],
            vec![[theirs.buffer, null_mut()]],
            rtv,
            0,
        ),
        (
            "CreateCommandList",
            device,
            (12, 6),
            [mine.allocator, mine.state],
            vec![
                [mine.allocator, theirs.state],
                [theirs.allocator, mine.state],
            ],
            0,
            E_INVALIDARG,
        ),
    ];
    let identity = |object: Raw, of: &Owned, base: u64| -> Option<u64> {
        [
            of.root,
            of.allocator,
            of.state,
            of.heap,
            of.queries,
            of.buffer,
        ]
        .iter()
        .position(|held| *held == object && !object.is_null())
        .map(|at| base + at as u64)
    };
    for (what, this, call, own, others, handle, refused) in cases {
        let (status, received) = object_call(this, call, own[0], own[1], handle);
        assert_eq!(
            (status, received.len()),
            (0, 1),
            "{what}: the device's own reach the implementation once: {received:?}"
        );
        for object in own
            .iter()
            .filter_map(|object| identity(*object, &mine, 7860))
        {
            assert!(
                received[0].contains(&format!("@{object}")),
                "{what}: names {object}: {received:?}"
            );
        }
        for [a, b] in others {
            assert_eq!(
                object_call(this, call, a, b, handle),
                (refused, Vec::new()),
                "{what}: one of another device's"
            );
        }
    }
}

#[test]
fn the_system_is_passed_every_other_object_argument_only_of_the_calls_device() {
    let _serial = serial();
    use wcontainers_direct3d_12::{enumerations as kinds, structures as data};
    let api = system();
    let device = system_device(&api);
    let other = system_device(&api);
    let list = system_list(&device);
    let allocator = |device: &SystemDevice<SystemDirect3D12>| match device
        .create_command_allocator(CommandListType(0), &ids::IID_ID3D12_COMMAND_ALLOCATOR)
    {
        Ok(UnknownObject::CommandAllocator(allocator)) => allocator,
        _ => panic!("an allocator"),
    };
    let state = |device: &SystemDevice<SystemDirect3D12>| match device
        .create_compute_pipeline_state(&compute_desc(None), &ids::IID_ID3D12_PIPELINE_STATE)
    {
        Ok(UnknownObject::PipelineState(state)) => state,
        _ => panic!("a pipeline state"),
    };
    let queries = |device: &SystemDevice<SystemDirect3D12>| match device.create_query_heap(
        &data::QueryHeapDesc {
            type_: kinds::QueryHeapType(0),
            count: 2,
            node_mask: 1,
        },
        &ids::IID_ID3D12_QUERY_HEAP,
    ) {
        Ok(UnknownObject::QueryHeap(queries)) => queries,
        _ => panic!("a query heap"),
    };
    let (my_root, their_root) = (system_root(&device), system_root(&other));
    let (my_heap, their_heap) = (
        system_heap(&device, CBV_SRV_UAV, 2),
        system_heap(&other, CBV_SRV_UAV, 2),
    );
    let (my_queries, their_queries) = (queries(&device), queries(&other));
    let (my_buffer, their_buffer) = (
        system_resource(&device, BUFFER, 64),
        system_resource(&other, BUFFER, 64),
    );
    let (my_allocator, their_allocator) = (allocator(&device), allocator(&other));
    let (my_state, their_state) = (state(&device), state(&other));
    let rtv = system_heap(&device, RTV, 1);
    let at = |raw: Raw| address_of(raw);
    let none = (0, Vec::new());
    // Each with the device's own objects: the system is called once and passed each; with one of the other device's: never.
    assert_eq!(
        objects_passed(|| list.set_compute_root_signature(Some(&my_root))),
        (1, vec![at(my_root.raw())]),
        "SetComputeRootSignature"
    );
    assert_eq!(
        objects_passed(|| list.set_compute_root_signature(Some(&their_root))),
        none,
        "SetComputeRootSignature, another device's"
    );
    assert_eq!(
        objects_passed(|| list.set_graphics_root_signature(Some(&my_root))),
        (1, vec![at(my_root.raw())]),
        "SetGraphicsRootSignature"
    );
    assert_eq!(
        objects_passed(|| list.set_graphics_root_signature(Some(&their_root))),
        none,
        "SetGraphicsRootSignature, another device's"
    );
    assert_eq!(
        objects_passed(|| list.set_descriptor_heaps(&[Some(&my_heap)])),
        (1, vec![at(my_heap.raw())]),
        "SetDescriptorHeaps"
    );
    assert_eq!(
        objects_passed(|| list.set_descriptor_heaps(&[Some(&my_heap), Some(&their_heap)])),
        none,
        "SetDescriptorHeaps, another device's"
    );
    let occlusion = kinds::QueryType(0);
    assert_eq!(
        objects_passed(|| list.begin_query(&my_queries, occlusion, 1)),
        (1, vec![at(my_queries.raw()), 0, 1]),
        "BeginQuery"
    );
    assert_eq!(
        objects_passed(|| list.begin_query(&their_queries, occlusion, 1)),
        none,
        "BeginQuery, another device's"
    );
    assert_eq!(
        objects_passed(|| list.end_query(&my_queries, occlusion, 1)),
        (1, vec![at(my_queries.raw()), 0, 1]),
        "EndQuery"
    );
    assert_eq!(
        objects_passed(|| list.end_query(&their_queries, occlusion, 1)),
        none,
        "EndQuery, another device's"
    );
    assert_eq!(
        objects_passed(|| list.resolve_query_data(&my_queries, occlusion, 0, 1, &my_buffer, 8)),
        (
            1,
            vec![at(my_queries.raw()), 0, 0, 1, at(my_buffer.raw()), 8]
        ),
        "ResolveQueryData"
    );
    assert_eq!(
        objects_passed(|| list.resolve_query_data(&their_queries, occlusion, 0, 1, &my_buffer, 8)),
        none,
        "ResolveQueryData, another device's heap"
    );
    assert_eq!(
        objects_passed(|| list.resolve_query_data(&my_queries, occlusion, 0, 1, &their_buffer, 8)),
        none,
        "ResolveQueryData, another device's buffer"
    );
    assert_eq!(
        objects_passed(|| assert_eq!(list.reset(&my_allocator, Some(&my_state)), Ok(()))),
        (1, vec![at(my_allocator.raw()), at(my_state.raw())]),
        "Reset"
    );
    let refused = Err(wcontainers_component_object_model::constants::E_INVALIDARG);
    assert_eq!(
        objects_passed(|| assert_eq!(list.reset(&their_allocator, Some(&my_state)), refused)),
        none,
        "Reset, another device's allocator"
    );
    assert_eq!(
        objects_passed(|| assert_eq!(list.reset(&my_allocator, Some(&their_state)), refused)),
        none,
        "Reset, another device's initial state"
    );
    assert_eq!(
        objects_passed(|| device.create_shader_resource_view(
            Some(&my_buffer),
            None,
            d(&my_heap, 1)
        )),
        (1, vec![heap_start(&my_heap) + STAND_IN_CBV_SRV_UAV]),
        "CreateShaderResourceView"
    );
    assert_eq!(
        objects_passed(|| device.create_shader_resource_view(
            Some(&their_buffer),
            None,
            d(&my_heap, 1)
        )),
        none,
        "CreateShaderResourceView, another device's resource"
    );
    assert_eq!(
        objects_passed(|| device.create_render_target_view(Some(&my_buffer), None, d(&rtv, 0))),
        (1, vec![heap_start(&rtv)]),
        "CreateRenderTargetView"
    );
    assert_eq!(
        objects_passed(|| device.create_render_target_view(Some(&their_buffer), None, d(&rtv, 0))),
        none,
        "CreateRenderTargetView, another device's resource"
    );
}

/// An identity far past any the recorder gives by itself (`answer_next` names the next one).
const FAR: u64 = 1 << 40;

// ---- No device on either side (heaps.rs `same_owner` and `same_device`: "no device on either side ... is no owner"): an
// object whose device is not known passes to no call whose device is not known either, in both glues.

#[test]
fn the_serving_glue_refuses_every_object_argument_of_a_gone_device_to_a_list_of_the_same_gone_device()
 {
    let _serial = serial();
    let served = Served::new();
    let gone = served.device();
    // (Identities far past any the recorder numbers by itself, so that no earlier test's object is equal to one of these.)
    let list = named_list(gone, FAR + 1);
    let theirs = owned(gone, FAR + 10);
    // (what, (slot, form), the objects, the status a refusal answers): each list method of the set taking objects.
    let cases: [(&str, (i32, i32), [Raw; 2], i32); 7] = [
        (
            "SetComputeRootSignature",
            (29, 0),
            [theirs.root, null_mut()],
            0,
        ),
        (
            "SetGraphicsRootSignature",
            (30, 0),
            [theirs.root, null_mut()],
            0,
        ),
        ("SetDescriptorHeaps", (28, 1), [theirs.heap, null_mut()], 0),
        ("BeginQuery", (52, 2), [theirs.queries, null_mut()], 0),
        ("EndQuery", (53, 2), [theirs.queries, null_mut()], 0),
        (
            "ResolveQueryData",
            (54, 3),
            [theirs.queries, theirs.buffer],
            0,
        ),
        (
            "Reset",
            (10, 4),
            [theirs.allocator, theirs.state],
            E_INVALIDARG,
        ),
    ];
    for (what, call, [a, b], _) in cases {
        assert_eq!(
            object_call(list, call, a, b, 0).1.len(),
            1,
            "{what}: the gone device's own reach the implementation while it lives"
        );
    }
    assert_eq!(
        release(gone),
        0,
        "the device's last reference: its objects hold none"
    );
    for (what, call, [a, b], refused) in cases {
        assert_eq!(
            object_call(list, call, a, b, 0),
            (refused, Vec::new()),
            "{what}: no device on either side, refused"
        );
    }
    assert_eq!(
        set_pipeline_state(list, theirs.state),
        Vec::<String>::new(),
        "SetPipelineState: no device on either side"
    );
    assert_eq!(
        copy_buffer(list, theirs.buffer, theirs.buffer),
        Vec::<String>::new(),
        "CopyBufferRegion: no device on either side"
    );
    assert_eq!(
        object_call(list, (30, 0), null_mut(), null_mut(), 0)
            .1
            .len(),
        1,
        "a null object, for which no device is asked, still passes"
    );
}

/// A stand-in object of the kind `kind` (descriptors.c's numbering) that the calling glue adopts with the public `from_owned`
/// (`adopt`): no device method made it, so the glue knows no device of it.
#[expect(
    unsafe_code,
    reason = "descriptors.c's stand-in, and the public adoption of its object"
)]
fn adopted<T>(kind: i32, adopt: unsafe fn(Raw) -> Option<T>) -> T {
    let mut raw: Raw = null_mut();
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe { standin_answer_next(kind) };
    // SAFETY: the stand-in's D3D12CreateDevice; the id and the out-pointer are ours.
    let status = unsafe {
        standin_create_device(
            null_mut(),
            0xb000,
            iid(&ids::IID_ID3D12_DEVICE).as_ptr(),
            &raw mut raw,
        )
    };
    assert_eq!(status, 0, "a stand-in object");
    // SAFETY: `raw` is a live stand-in object of the kind `adopt` takes (descriptors.c answers each kind's calls by its
    // table), whose one reference the glue takes over.
    unsafe { adopt(raw) }.expect("adopted")
}

#[test]
fn the_calling_glue_refuses_every_object_adopted_with_no_device_to_a_call_of_an_object_adopted_with_none()
 {
    let _serial = serial();
    use wcontainers_direct3d_12::{CommandListRef, CommandQueue as _, enumerations as kinds};
    use wcontainers_direct3d_12_direct::{
        SystemCommandAllocator, SystemCommandQueue, SystemFence, SystemPipelineState,
        SystemQueryHeap, SystemRootSignature,
    };
    type S = SystemDirect3D12;
    // descriptors.c's kinds: HEAP 1, LIST 2, ALLOCATOR 3, RESOURCE 4, ROOT 5, PIPELINE 6, QUEUE 7, FENCE 8, QUERY_HEAP 9.
    let _api = system();
    let list = adopted(STAND_IN_LIST, SystemGraphicsCommandList::<S>::from_owned);
    let queue = adopted(7, SystemCommandQueue::<S>::from_owned);
    let root = adopted(STAND_IN_ROOT, SystemRootSignature::<S>::from_owned);
    let state = adopted(6, SystemPipelineState::<S>::from_owned);
    let buffer = adopted(STAND_IN_RESOURCE, SystemResource::<S>::from_owned);
    let heap = adopted(STAND_IN_HEAP, SystemDescriptorHeap::<S>::from_owned);
    let allocator = adopted(3, SystemCommandAllocator::<S>::from_owned);
    let fence = adopted(8, SystemFence::<S>::from_owned);
    let queries = adopted(9, SystemQueryHeap::<S>::from_owned);
    let none = (0, Vec::new());
    let occlusion = kinds::QueryType(0);
    let refused = Err(wcontainers_component_object_model::constants::E_INVALIDARG);
    // A call of no object asks no device: it reaches the system, so each refusal below is the owner's.
    assert_eq!(
        objects_passed(|| list.set_graphics_root_signature(None)),
        (1, vec![0]),
        "no root signature: passed"
    );
    assert_eq!(
        objects_passed(|| list.set_compute_root_signature(Some(&root))),
        none,
        "SetComputeRootSignature"
    );
    assert_eq!(
        objects_passed(|| list.set_graphics_root_signature(Some(&root))),
        none,
        "SetGraphicsRootSignature"
    );
    assert_eq!(
        objects_passed(|| list.set_pipeline_state(&state)),
        none,
        "SetPipelineState"
    );
    assert_eq!(
        objects_passed(|| list.copy_buffer_region(&buffer, 4, &buffer, 8, 16)),
        none,
        "CopyBufferRegion"
    );
    assert_eq!(
        objects_passed(|| list.set_descriptor_heaps(&[Some(&heap)])),
        none,
        "SetDescriptorHeaps"
    );
    assert_eq!(
        objects_passed(|| list.begin_query(&queries, occlusion, 1)),
        none,
        "BeginQuery"
    );
    assert_eq!(
        objects_passed(|| list.end_query(&queries, occlusion, 1)),
        none,
        "EndQuery"
    );
    assert_eq!(
        objects_passed(|| list.resolve_query_data(&queries, occlusion, 0, 1, &buffer, 8)),
        none,
        "ResolveQueryData"
    );
    assert_eq!(
        objects_passed(|| assert_eq!(list.reset(&allocator, Some(&state)), refused)),
        none,
        "Reset"
    );
    assert_eq!(
        objects_passed(|| assert_eq!(queue.signal(&fence, 9), refused)),
        none,
        "Signal"
    );
    assert_eq!(
        objects_passed(
            || queue.execute_command_lists(&[Some(CommandListRef::GraphicsCommandList(&list))])
        ),
        none,
        "ExecuteCommandLists"
    );
    let (pipeline_calls, _) = stand_in_pipeline();
    list.resource_barrier(&[barrier('u', 0, Some(&buffer), None)]);
    list.resource_barrier(&[barrier('a', 0, Some(&buffer), Some(&buffer))]);
    list.copy_texture_region(
        &location(Some(&buffer), true),
        1,
        2,
        0,
        &location(Some(&buffer), false),
        None,
    );
    assert_eq!(
        stand_in_pipeline().0,
        pipeline_calls,
        "ResourceBarrier and CopyTextureRegion: the system never called"
    );
}

// ---- The Mapped line (src/api.rs `Exception::Mapped`): Map and Unmap. Each outcome is d3d12.h's documentation's
// (nf-d3d12-id3d12resource-map: "ppData: A pointer to a memory block that receives a pointer to the resource data";
// "Nested Map calls are supported and are ref-counted ... The last call to Unmap deallocates" the range; a buffer's data is
// its Width bytes, its one subresource 0), and the stand-in lends each buffer's memory of exactly its width, so that a view
// past it is an AddressSanitizer report.

#[expect(
    unsafe_code,
    reason = "descriptors.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn standin_map_lie(lie: i32);
    fn standin_map_calls() -> u32;
    fn standin_unmap_calls() -> u32;
    fn standin_map_text() -> *const core::ffi::c_char;
    fn standin_unmap_text() -> *const core::ffi::c_char;
    fn standin_resource_maps(resource: Raw) -> i64;
    fn standin_resource_byte(resource: Raw, at: u64) -> u8;
    fn standin_resource_set(resource: Raw, at: u64, value: u8);
    fn obj_map(resource: Raw, ask: i32, written: *mut Raw) -> i32;
    fn obj_unmap(resource: Raw);
}

/// The stand-in's Map and Unmap so far: how many of each came, and what the last of each was passed.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn map_record() -> (u32, u32, String, String) {
    // SAFETY: the stand-in's record, read on the test's one thread; each text ends at a zero byte.
    unsafe {
        (
            standin_map_calls(),
            standin_unmap_calls(),
            core::ffi::CStr::from_ptr(standin_map_text())
                .to_string_lossy()
                .into_owned(),
            core::ffi::CStr::from_ptr(standin_unmap_text())
                .to_string_lossy()
                .into_owned(),
        )
    }
}

/// The stand-in's count of `resource`'s Maps no Unmap has ended.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn system_maps(resource: &SystemResource<SystemDirect3D12>) -> i64 {
    // SAFETY: a resource the stand-in made, alive while `resource` is.
    unsafe { standin_resource_maps(resource.raw()) }
}

/// Byte `at` of `resource`'s memory, as the GPU reads it.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn system_byte(resource: &SystemResource<SystemDirect3D12>, at: u64) -> u8 {
    // SAFETY: a resource the stand-in made, alive while `resource` is; `at` is within its width.
    unsafe { standin_resource_byte(resource.raw(), at) }
}

/// Writes byte `at` of `resource`'s memory, as the GPU writes it.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn system_writes(resource: &SystemResource<SystemDirect3D12>, at: u64, value: u8) {
    // SAFETY: as `system_byte`.
    unsafe { standin_resource_set(resource.raw(), at, value) }
}

/// The stand-in's next Map: 1 fails (E_FAIL), 2 succeeds lending no address, 3 lends another address than the first.
#[expect(unsafe_code, reason = "descriptors.c's stand-in")]
fn next_map_lies(lie: i32) {
    // SAFETY: the stand-in's next Map, on the test's one thread.
    unsafe { standin_map_lie(lie) }
}

/// What a byte of a buffer holds before a read, which a read past a view's end leaves.
const UNREAD: u8 = 0xee;

/// What a view reads at `at` into one byte that held `UNREAD`.
fn view_byte(view: &impl wcontainers_volatile_bytes::VolatileBytes, at: u64) -> u8 {
    let mut byte = [UNREAD; 1];
    view.read_at(&mut MemoryWriter::new(), at, &mut byte);
    byte[0]
}

#[test]
fn the_calling_glue_lends_a_buffers_own_memory_its_width_long_shared_by_nested_maps_until_the_last_unmap()
 {
    let _serial = serial();
    use wcontainers_direct3d_12::Resource as _;
    use wcontainers_direct3d_12::structures::Range;
    use wcontainers_volatile_bytes::{VolatileBytes as _, VolatileBytesMut as _};
    let api = system();
    let device = system_device(&api);
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's count, read on the test's one thread.
    let live = unsafe { standin_live() };
    let buffer = system_resource(&device, BUFFER, 64);
    let (maps, unmaps, _, _) = map_record();
    let outstanding = wcontainers_direct3d_12_direct::mapped_outstanding();
    let mut first = buffer
        .map(0, Some(&Range { begin: 1, end: 9 }))
        .expect("a buffer's memory lent");
    assert_eq!(
        (map_record().0, map_record().1, map_record().2),
        (maps + 1, unmaps, "map 0 range=1,9 data".to_string()),
        "the system's Map, passed the read range as given"
    );
    assert_eq!(system_maps(&buffer), 1);
    assert_eq!(first.len(), 64, "its width");
    system_writes(&buffer, 63, 0xab);
    assert_eq!(
        view_byte(&first, 63),
        0xab,
        "what the GPU wrote, read in place: the last byte"
    );
    assert_eq!(
        view_byte(&first, 64),
        UNREAD,
        "nothing past the width: the buffer's byte left as it was"
    );
    first.write_at(&mut MemoryWriter::new(), 0, &[7, 8]);
    assert_eq!(
        (system_byte(&buffer, 0), system_byte(&buffer, 1)),
        (7, 8),
        "what the view wrote, the GPU reads in place"
    );
    buffer.unmap(1, None);
    assert_eq!(
        (map_record().1, system_maps(&buffer)),
        (unmaps, 1),
        "an Unmap of another subresource, which no Map lent: refused"
    );
    assert_eq!(view_byte(&first, 0), 7);
    let second = buffer.map(0, None).expect("a nested Map");
    assert_eq!(
        map_record().2,
        "map 0 range=null data",
        "the nested Map is the system's too, a null read range as given"
    );
    assert_eq!(system_maps(&buffer), 2, "the system counts both");
    assert_eq!(view_byte(&second, 0), 7, "the same memory");
    assert_eq!(
        wcontainers_direct3d_12_direct::mapped_outstanding(),
        outstanding + 2
    );
    buffer.unmap(0, Some(&Range { begin: 2, end: 4 }));
    assert_eq!(
        map_record().3,
        "unmap 0 range=2,4",
        "the system's Unmap, passed the written range as given"
    );
    assert_eq!(system_maps(&buffer), 1);
    assert_eq!(
        view_byte(&first, 0),
        7,
        "one Map left: both views still lend the memory"
    );
    assert_eq!(view_byte(&second, 63), 0xab);
    buffer.unmap(0, None);
    assert_eq!(
        (
            map_record().1,
            map_record().3.as_str(),
            system_maps(&buffer)
        ),
        (unmaps + 2, "unmap 0 range=null", 0),
        "the last Unmap is the system's"
    );
    // A revoked view reads zeros and keeps no write (component-object-model's `ForeignLent`): the memory holds 7 still.
    assert_eq!(
        view_byte(&first, 0),
        0,
        "the last Unmap revoked the view first: zeros read, not the memory's 7"
    );
    assert_eq!(view_byte(&second, 0), 0);
    first.write_at(&mut MemoryWriter::new(), 0, &[9]);
    assert_eq!(system_byte(&buffer, 0), 7, "no write reaches the memory");
    assert_eq!(
        wcontainers_direct3d_12_direct::mapped_outstanding(),
        outstanding
    );
    buffer.unmap(0, None);
    assert_eq!(
        map_record().1,
        unmaps + 2,
        "an Unmap with no Map through the glue: refused, the system never called"
    );
    assert_eq!(system_maps(&buffer), 0);
    let again = buffer.map(0, None).expect("mapped again");
    assert_eq!(
        view_byte(&again, 0),
        7,
        "a view of its own after the last Unmap"
    );
    buffer.unmap(0, None);
    assert_eq!(system_maps(&buffer), 0);
    drop((first, second, again, buffer));
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    let after = unsafe { standin_live() };
    assert_eq!(
        after, live,
        "every Map ended and every view dropped: the resource given back, no reference kept"
    );
}

#[test]
fn the_calling_glue_lends_nothing_but_a_recorded_buffers_one_subresource() {
    let _serial = serial();
    use wcontainers_direct3d_12::Resource as _;
    let api = system();
    let device = system_device(&api);
    let buffer = system_resource(&device, BUFFER, 64);
    let texture = system_resource(&device, TEXTURE_2D, 64);
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's next making, on the test's one thread.
    unsafe {
        standin_answer_next(STAND_IN_RESOURCE)
    };
    let Ok(UnknownObject::Resource(unrecorded)) =
        api.create_device(None, FeatureLevel(0xb000), &ids::IID_ID3D12_RESOURCE)
    else {
        panic!("a resource by the export")
    };
    let (maps, unmaps, _, _) = map_record();
    let refused = Some(wcontainers_component_object_model::constants::E_INVALIDARG);
    assert_eq!(
        buffer.map(1, None).err(),
        refused,
        "a buffer has one subresource"
    );
    assert_eq!(buffer.map(u32::MAX, None).err(), refused);
    assert_eq!(
        texture.map(0, None).err(),
        refused,
        "a texture, whose layout the line does not describe"
    );
    assert_eq!(
        unrecorded.map(0, None).err(),
        refused,
        "a resource the glue did not record"
    );
    assert_eq!(
        (map_record().0, map_record().1),
        (maps, unmaps),
        "the system never called"
    );
    assert_eq!((system_maps(&buffer), system_maps(&texture)), (0, 0));
}

#[test]
fn a_map_the_system_fails_lends_no_address_for_or_lends_another_address_for_is_refused_and_ended() {
    let _serial = serial();
    use wcontainers_direct3d_12::Resource as _;
    use wcontainers_volatile_bytes::VolatileBytes as _;
    let api = system();
    let device = system_device(&api);
    let buffer = system_resource(&device, BUFFER, 64);
    let outstanding = wcontainers_direct3d_12_direct::mapped_outstanding();
    let (maps, unmaps, _, _) = map_record();
    let failed = wcontainers_component_object_model::constants::E_FAIL;
    next_map_lies(1);
    assert_eq!(
        buffer.map(0, None).err(),
        Some(failed),
        "the system's failure, as it answered"
    );
    assert_eq!(
        (map_record().0, map_record().1, system_maps(&buffer)),
        (maps + 1, unmaps, 0),
        "a failed Map is not ended"
    );
    next_map_lies(2);
    assert_eq!(
        buffer.map(0, None).err(),
        Some(failed),
        "a success lending no address: refused"
    );
    assert_eq!(
        (map_record().0, map_record().1, system_maps(&buffer)),
        (maps + 2, unmaps + 1, 0),
        "and ended again"
    );
    assert_eq!(
        map_record().3,
        "unmap 0 range=null",
        "ended as the subresource it mapped, no written range"
    );
    let first = buffer.map(0, None).expect("lent");
    next_map_lies(3);
    assert_eq!(
        buffer.map(0, None).err(),
        Some(failed),
        "a nested Map at another address: refused"
    );
    assert_eq!(
        (map_record().1, system_maps(&buffer)),
        (unmaps + 2, 1),
        "and ended again, the first left mapped"
    );
    assert_eq!(
        map_record().3,
        "unmap 0 range=null",
        "ended as the subresource it mapped, no written range"
    );
    system_writes(&buffer, 5, 0x5a);
    assert_eq!(
        view_byte(&first, 5),
        0x5a,
        "the first view still lends the memory"
    );
    assert_eq!(first.len(), 64);
    assert_eq!(
        wcontainers_direct3d_12_direct::mapped_outstanding(),
        outstanding + 1
    );
    buffer.unmap(0, None);
    assert_eq!((map_record().1, system_maps(&buffer)), (unmaps + 3, 0));
    assert_eq!(
        view_byte(&first, 5),
        0,
        "revoked at the last Unmap: zeros, not the memory's 0x5a"
    );
    assert_eq!(
        wcontainers_direct3d_12_direct::mapped_outstanding(),
        outstanding
    );
}

#[test]
fn the_serving_glue_refuses_map_and_unmap_and_asks_nothing_of_the_implementation() {
    let _serial = serial();
    let served = Served::new();
    let device = served.device();
    let buffer = resource(device, BUFFER, 64, FAR + 100);
    let (maps, unmaps) = (
        calls(ID3D12_RESOURCE_MAP).len(),
        calls(ID3D12_RESOURCE_UNMAP).len(),
    );
    let refusals = wcontainers_direct3d_12_direct::refusals_reached();
    let not_implemented = wcontainers_component_object_model::constants::E_NOTIMPL.0;
    let mut written: Raw = null_mut();
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `buffer` is a resource the serving glue served; `written` is ours.
    let status = unsafe { obj_map(buffer, 1, &raw mut written) };
    assert_eq!(
        (status, written),
        (not_implemented, null_mut()),
        "a Map asking for the memory: refused, null written"
    );
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: as above; no address asked.
    let status = unsafe { obj_map(buffer, 0, &raw mut written) };
    assert_eq!(status, not_implemented, "a Map asking for none: refused");
    #[expect(unsafe_code, reason = "descriptors.c's caller of the serving glue")]
    // SAFETY: `buffer` is a resource the serving glue served.
    unsafe {
        obj_unmap(buffer)
    };
    assert_eq!(
        (
            calls(ID3D12_RESOURCE_MAP).len(),
            calls(ID3D12_RESOURCE_UNMAP).len()
        ),
        (maps, unmaps),
        "the implementation never asked"
    );
    assert_eq!(
        wcontainers_direct3d_12_direct::refusals_reached(),
        refusals,
        "not a refusal by form: the calling glue calls these"
    );
    assert_eq!(release(buffer), 0);
    assert_eq!(release(device), 0);
}

#[test]
fn a_view_keeps_its_resource_and_memory_after_the_callers_last_handle_is_dropped() {
    let _serial = serial();
    use wcontainers_direct3d_12::Resource as _;
    let api = system();
    let device = system_device(&api);
    let buffer = system_resource(&device, BUFFER, 64);
    system_writes(&buffer, 3, 0x33);
    let view = buffer.map(0, None).expect("lent");
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's count, read on the test's one thread.
    let live = unsafe { standin_live() };
    drop(buffer);
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    let after = unsafe { standin_live() };
    assert_eq!(
        after, live,
        "the view holds the resource: the system's object is not given back"
    );
    assert_eq!(view_byte(&view, 3), 0x33, "and its memory is still lent");
}
