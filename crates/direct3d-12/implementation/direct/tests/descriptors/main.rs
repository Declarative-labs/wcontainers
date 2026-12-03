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
//! Run with one test thread: the recorder's log and the stand-in's record are the process's.

use core::ptr::null_mut;

use wcontainers_component_object_model::structures::Guid;
use wcontainers_component_object_model_direct::{Raw, guid_bytes};
use wcontainers_direct3d_12::constants as ids;
use wcontainers_direct3d_12::enumerations::{
    CommandListType, DescriptorHeapFlags, DescriptorHeapType,
};
use wcontainers_direct3d_12::structures::DescriptorHeapDesc;
use wcontainers_direct3d_12::{
    Descriptor, Device as _, Direct3D12 as _, GraphicsCommandList as _, UnknownObject,
};
use wcontainers_direct3d_12_direct::{
    Library, SystemDescriptorHeap, SystemDevice, SystemDirect3D12, SystemGraphicsCommandList,
    exports, heaps_numbered,
};
use wcontainers_direct3d_12_recorder::{
    Recorder, answer_next, arguments_logged, arguments_since, calls, live,
};
use wcontainers_direct3d_common::enumerations::FeatureLevel;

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
    fn desc_create_list(
        device: Raw,
        allocator_riid: *const u8,
        list_riid: *const u8,
        allocator: *mut Raw,
        list: *mut Raw,
    ) -> i32;
    fn desc_create_by_allocator(device: Raw, riid: *const u8, out: *mut Raw) -> i32;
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
    let asked = calls("ID3D12Device::CreateDescriptorHeap").len();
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
        calls("ID3D12Device::CreateDescriptorHeap").len(),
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
    // D3D12CreateDevice's riid is "the GUID for the device interface" (d3d12.h); a list answered for it would have no device
    // to judge its descriptors by: refused, the out-pointer written null, the implementation's list given back.
    let served = Served::new();
    let asked = calls("D3D12CreateDevice").len();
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
        calls("D3D12CreateDevice").len(),
        asked + 1,
        "the implementation was asked, and answered a list"
    );
    assert_eq!(status, E_NOINTERFACE);
    assert!(list.is_null(), "nothing served");
    assert_eq!(live(), before, "the implementation's list given back");
    let device = served.device();
    assert!(!device.is_null(), "a device is still served");
    assert_eq!(release(device), 0);
}

#[test]
fn a_list_whose_device_is_gone_has_no_owner_and_refuses_every_descriptor() {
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

#[test]
fn the_system_is_passed_the_heaps_start_plus_the_index_times_its_own_increment() {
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
fn the_system_is_passed_a_shader_visible_heaps_gpu_start_plus_the_index_times_its_increment() {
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
}

#[test]
fn every_stand_in_object_is_given_back() {
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: the stand-in's count, read on the test's one thread.
    let before = unsafe { standin_live() };
    {
        let api = system();
        let device = system_device(&api);
        let list = system_list(&device);
        let rtv = system_heap(&device, RTV, 3);
        list.clear_render_target_view(d(&rtv, 1), &[0.0; 4], &[]);
    }
    #[expect(unsafe_code, reason = "descriptors.c's stand-in")]
    // SAFETY: as above.
    let after = unsafe { standin_live() };
    assert_eq!(
        after, before,
        "every object the calling glue held, and the device each recorded, given back"
    );
}
