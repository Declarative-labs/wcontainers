//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Exactly sized bytes across both glues, meant to run under AddressSanitizer (C in exact.c, compiled by build.rs
//! under the `c-caller` feature). Every length comes from the reference (lengths_reference.rs), which shares no code
//! with the glue's rules:
//!
//! - the serving glue, called by C with initial data and uploads in heap blocks of exactly the reference's length, and
//!   lending Map's memory that C touches to exactly the reference's length: a rule that reads more than an upload, or
//!   lends less than C may touch, is an AddressSanitizer report;
//! - the calling glue, calling a stand-in system in C that reads exactly the reference's length of every initial
//!   subresource and upload and lends from Map a heap block of exactly the reference's length: a rule that lets fewer
//!   bytes through than the system reads, or views more than it lends, is an AddressSanitizer report; a rule that
//!   refuses the exact bytes, or lets one byte fewer through, fails an assertion.
//!
//! Run with one test thread: the stand-in's expectations are the process's.

use std::cell::Cell;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;

#[path = "../../lengths_reference.rs"]
mod reference;

use reference::{
    Resource, boxes, reference_initial, reference_lent, reference_mapped, reference_upload,
    row_and_rows,
};
use wcontainers_component_object_model::structures::{Guid, Hmodule};
use wcontainers_component_object_model_direct::{IID_IUNKNOWN, Raw};
use wcontainers_direct3d_11 as d3d11;
use wcontainers_direct3d_11::constants as ids;
use wcontainers_direct3d_11::enumerations::{CreateDeviceFlag, Map};
use wcontainers_direct3d_11::names::{
    D3D11_CREATE_DEVICE, D3D11_CREATE_DEVICE_AND_SWAP_CHAIN,
    ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW, ID3D11_DEVICE_CONTEXT_COPY_RESOURCE,
    ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS, ID3D11_DEVICE_CONTEXT_MAP,
    ID3D11_DEVICE_CONTEXT_OM_SET_BLEND_STATE,
    ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS,
    ID3D11_DEVICE_CONTEXT_RS_GET_VIEWPORTS, ID3D11_DEVICE_CONTEXT_RS_SET_VIEWPORTS,
    ID3D11_DEVICE_CONTEXT_UNMAP, ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE,
    ID3D11_DEVICE_CONTEXT_VS_SET_CONSTANT_BUFFERS, ID3D11_DEVICE_CONTEXT1_COPY_SUBRESOURCE_REGION1,
    ID3D11_DEVICE_CONTEXT1_DISCARD_RESOURCE, ID3D11_DEVICE_CONTEXT1_DISCARD_VIEW1,
    ID3D11_DEVICE_CONTEXT1_SWAP_DEVICE_CONTEXT_STATE, ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT,
    ID3D11_DEVICE_CREATE_GEOMETRY_SHADER_WITH_STREAM_OUTPUT, ID3D11_DEVICE_CREATE_INPUT_LAYOUT,
    ID3D11_DEVICE_GET_PRIVATE_DATA, ID3D11_DEVICE_SET_EXCEPTION_MODE,
    ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1, ID3D11_DEVICE1_CREATE_DEVICE_CONTEXT_STATE,
    ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2, ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3,
    ID3D11_INFO_QUEUE_SET_BREAK_ON_CATEGORY, ID3D11_INFO_QUEUE_SET_BREAK_ON_ID,
    ID3D11_INFO_QUEUE_SET_BREAK_ON_SEVERITY, ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED,
    ID3D11_SWITCH_TO_REF_SET_USE_REF, ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER,
};
use wcontainers_direct3d_11::structures::SubresourceData;
use wcontainers_direct3d_11::{Device as _, DeviceContext as _, Direct3D11 as _, ResourceRef};
use wcontainers_direct3d_11_direct::{
    Library, SystemDevice, SystemDeviceContext, SystemDirect3D11, exports,
};
use wcontainers_direct3d_11_recorder::Recorder;
use wcontainers_direct3d_common::enumerations::{DriverType, FeatureLevel};
use wcontainers_directx_graphics_infrastructure::names::{
    IDXGI_DEVICE2_OFFER_RESOURCES, IDXGI_DEVICE2_RECLAIM_RESOURCES, IDXGI_DEVICE4_OFFER_RESOURCES1,
    IDXGI_DEVICE4_RECLAIM_RESOURCES1, IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
    IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY, IDXGI_INFO_QUEUE_SET_BREAK_ON_ID,
    IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY, IDXGI_SURFACE1_GET_DC, IDXGI_SURFACE1_RELEASE_DC,
    IDXGI_SWAP_CHAIN_GET_BUFFER,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

#[expect(
    unsafe_code,
    reason = "exact.c, which build.rs compiles under the c-caller feature"
)]
unsafe extern "C" {
    fn exact_create_device(create: usize, device: *mut usize, context: *mut usize) -> i32;
    fn exact_create(
        device: usize,
        kind: u32,
        desc: *const u8,
        count: u32,
        lengths: *const u64,
        pitches: *const u32,
        slice_pitches: *const u32,
        out: *mut usize,
    ) -> i32;
    fn exact_update(
        context: usize,
        resource: usize,
        subresource: u32,
        region: *const u32,
        length: u64,
        row_pitch: u32,
        depth_pitch: u32,
    );
    fn exact_map(
        context: usize,
        resource: usize,
        subresource: u32,
        map_type: i32,
        touch: extern "C" fn(u32, u32) -> u64,
        touched: *mut u64,
    ) -> i32;
    fn exact_map_read(
        context: usize,
        resource: usize,
        subresource: u32,
        map_type: i32,
        touch: extern "C" fn(u32, u32) -> u64,
        into: *mut u8,
        room: u64,
        read: *mut u64,
    ) -> i32;
    fn exact_release(object: usize) -> u32;
    fn exact_create_device_and_swap_chain(
        create: usize,
        level: *mut i32,
        swap_chain: *mut usize,
        device: *mut usize,
        context: *mut usize,
    ) -> i32;
    fn exact_map_held(
        context: usize,
        resource: usize,
        subresource: u32,
        map_type: i32,
        fill: u8,
        count: u64,
        data: *mut usize,
    ) -> i32;
    fn exact_unmap(context: usize, resource: usize, subresource: u32);
    fn exact_query_as(object: usize, this: usize, iid: *const u8, out: *mut usize) -> i32;
    fn exact_add_ref_as(object: usize, this: usize) -> u32;
    fn exact_release_as(object: usize, this: usize) -> u32;
    fn exact_map_as(
        context: usize,
        this: usize,
        resource: usize,
        subresource: u32,
        map_type: i32,
        data: *mut usize,
    ) -> i32;
    fn exact_set_exception_mode(device: usize, flags: u32) -> i32;
    fn exact_open_shared(device: usize, handle: usize, iid: *const u8, out: *mut usize) -> i32;
    fn exact_set_break(queue: usize, slot: u32, value: i32, enable: i32) -> i32;
    fn exact_create_device_with_module(
        create: usize,
        module: usize,
        device: *mut usize,
        context: *mut usize,
    ) -> i32;
    fn exact_query(object: usize, iid: *const u8, out: *mut usize) -> i32;
    fn exact_create_context_state(device1: usize, emulated: *const u8, out: *mut usize) -> i32;
    fn exact_swap_state(context1: usize, state: usize, previous: *mut usize);
    fn exact_deferred(device: usize, slot: u32, flags: u32, out: *mut usize) -> i32;
    fn exact_dxgi_break(queue: usize, slot: u32, value: i32, enable: i32) -> i32;
    fn exact_offer(device: usize, resource: usize, priority: i32) -> i32;
    fn exact_reclaim(device: usize, resource: usize, discarded: *mut i32) -> i32;
    fn exact_offer1(device: usize, resource: usize, priority: i32, flags: u32) -> i32;
    fn exact_reclaim1(device: usize, resource: usize, results: *mut i32) -> i32;
    fn exact_software_adapter(factory: usize, module: usize, adapter: *mut usize) -> i32;
    fn exact_system_answer(kind: u32, iids: *const u8, count: usize);
    fn exact_system_expect(lengths: *const u64, count: usize);
    fn exact_system_map_with(row_pitch: u32, depth_pitch: u32, length: u64);
    fn exact_system_seen(out: *mut u64);
    fn exact_system_map_null(null: i32);
    fn exact_system_answer_dxgi_device(iid: *const u8);
    fn exact_system_rooms(answer: u32);
    fn exact_system_data_ready(ready: i32);
    fn exact_system_data_null() -> i32;
    fn exact_system_rooms_seen(out: *mut u64);
    fn exact_system_output() -> Raw;
    fn exact_system_surfaces(out: *mut u64);
    fn exact_create_device_levels(
        create: usize,
        count: u32,
        level: *mut i32,
        device: *mut usize,
        context: *mut usize,
    ) -> i32;
    fn exact_clear_render_target_view(context: usize, view: usize);
    fn exact_discard_view(context: usize, view: usize);
    fn exact_set_use_ref(switch_to_ref: usize, use_ref: i32) -> i32;
    fn exact_release_decoder_buffer(video: usize, decoder: usize, kind: i32) -> i32;
    fn exact_get_dc(surface: usize, discard: i32, dc: *mut usize) -> i32;
    fn exact_release_dc(surface: usize, dirty: *const i32) -> i32;
    fn exact_copy_resource(context: usize, destination: usize, source: usize);
    fn exact_copy_region1(context: usize, destination: usize, source: usize, flags: u32);
    fn exact_discard_resource(context: usize, resource: usize);
    fn exact_discard_view1(context: usize, view: usize, rects: *const i32, count: u32);
    fn exact_set_protected(multithread: usize, protect: i32) -> i32;
    fn exact_context_state(device: usize, flags: u32, iid: *const u8, state: *mut usize) -> i32;
    fn exact_input_layout(device: usize, name: *const core::ffi::c_char, out: *mut usize) -> i32;
    fn exact_stream_output(device: usize, name: *const core::ffi::c_char, out: *mut usize) -> i32;
    fn exact_get(object: usize, slot: u32) -> usize;
    fn exact_set_targets_and_views(
        context: usize,
        targets: u32,
        target_views: *const usize,
        depth_view: usize,
        start: u32,
        views: u32,
        access_views: *const usize,
        counts: *const u32,
    );
    fn exact_set_blend(context: usize, state: usize, factor: *const f32, mask: u32);
    fn exact_get_objects(context: usize, slot: u32, start: u32, count: u32, out: *mut usize);
    fn exact_get_viewports(context: usize, count: *mut u32, viewports: *mut u8);
    fn exact_set_viewports(context: usize, count: u32, viewports: *const u8);
    fn exact_set_objects(context: usize, slot: u32, start: u32, count: u32, objects: *const usize);
    fn exact_set_vertex_buffers(
        context: usize,
        start: u32,
        count: u32,
        buffers: *const usize,
        strides: *const u32,
        offsets: *const u32,
    );
    fn exact_get_private_data(device: usize, guid: *const u8, size: *mut u32, data: *mut u8)
    -> i32;
    fn exact_check_counter(
        device: usize,
        desc: *const u32,
        kind: *mut u32,
        active: *mut u32,
    ) -> i32;
    fn exact_get_buffer(swap_chain: usize, index: u32, riid: *const u8, out: *mut usize) -> i32;
    fn exact_class_instance(device: usize, linkage: *mut usize, instance: *mut usize) -> i32;
}

#[expect(
    unsafe_code,
    reason = "exact.c's stand-in d3d11.dll exports, which take what d3d11.h declares"
)]
unsafe extern "system" {
    fn exact_system_create_device(
        adapter: Raw,
        driver_type: i32,
        software: usize,
        flags: u32,
        levels: *const u8,
        level_count: u32,
        sdk_version: u32,
        device: *mut Raw,
        level: *mut u8,
        context: *mut Raw,
    ) -> i32;
    fn exact_system_create_device_and_swap_chain(
        adapter: Raw,
        driver_type: i32,
        software: usize,
        flags: u32,
        levels: *const u8,
        level_count: u32,
        sdk_version: u32,
        desc: *const u8,
        swap_chain: *mut Raw,
        device: *mut Raw,
        level: *mut u8,
        context: *mut Raw,
    ) -> i32;
}

/// D3D11_MAP_READ_WRITE.
const READ_WRITE: i32 = 3;
/// D3D11_CPU_ACCESS_READ | D3D11_CPU_ACCESS_WRITE.
const CPU_READ_WRITE: u32 = 0x30000;
/// D3D11_USAGE_STAGING.
const STAGING: u32 = 3;
/// The level asked for.
const LEVELS: [FeatureLevel; 1] = [FeatureLevel(0xb000)];
/// d3d11.h's D3D11_SDK_VERSION.
const SDK_VERSION: u32 = 7;
/// The HDC the recorder answers GetDC with: the first value of its source of known values (recorder.rs `KnownValues`).
const RECORDER_DC: usize = 1;
/// D3D11_VIDEO_DECODER_BUFFER_TYPE's D3D11_VIDEO_DECODER_BUFFER_BITSTREAM, a type other than the default.
const BITSTREAM: i32 = 6;

/// A C program swaps a context state in through the serving glue over the recorder, once asking for the state swapped
/// out and once passing a null ppPreviousState, which d3d11_1.h's `_Outptr_opt_` lets it pass. Each swap reaches the
/// implementation exactly once with the state C passed: a null ppPreviousState drops only the answer, never the swap.
/// The reference for "the state C passed" is the swap of the same state with an out-pointer, whose argument line the one
/// with a null out-pointer must equal.
#[test]
fn a_swap_with_a_null_previous_state_still_swaps_in_the_state_passed() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0 && device != 0 && context != 0,
        "a device through the serving glue: {status:#x}"
    );
    let device1 = queried(device, &ids::IID_ID3D11_DEVICE1);
    let context1 = queried(context, &ids::IID_ID3D11_DEVICE_CONTEXT1);
    let emulated = id_bytes(&[ids::IID_ID3D11_DEVICE]);
    let state = || {
        let mut made = 0_usize;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `device1` is the serving glue's ID3D11Device1; `emulated` holds 16 bytes; the out is ours.
        let status = unsafe { exact_create_context_state(device1, emulated.as_ptr(), &mut made) };
        assert!(
            status >= 0 && made != 0,
            "a context state through the serving glue: {status:#x}"
        );
        made
    };
    let (one, two) = (state(), state());
    let swap = |state: usize, previous: bool| {
        let mut out = 0_usize;
        let at: *mut usize = if previous {
            &mut out
        } else {
            core::ptr::null_mut()
        };
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context1` and `state` are the serving glue's; the out is ours or null, which the header allows.
        unsafe {
            exact_swap_state(context1, state, at)
        };
        if out != 0 {
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: the reference the serving glue wrote through our out, released once.
            let _ = unsafe { exact_release(out) };
        }
    };
    const PLACE: &str = ID3D11_DEVICE_CONTEXT1_SWAP_DEVICE_CONTEXT_STATE;
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    swap(one, true);
    swap(one, false);
    swap(two, true);
    swap(two, false);
    let swaps = received_since(from, PLACE);
    let [with_one, with_two] = [0, 2].map(|at| swaps.get(at).cloned().unwrap_or_default());
    assert!(
        with_one.starts_with(&format!("{PLACE}(state=")) && with_one != with_two,
        "two states told apart: {swaps:?}"
    );
    assert_eq!(
        swaps,
        [with_one.clone(), with_one, with_two.clone(), with_two],
        "four swaps, each reaching the implementation once with the state passed"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe {
        (
            exact_release(one),
            exact_release(two),
            exact_release(context1),
            exact_release(device1),
            exact_release(context),
            exact_release(device),
        )
    };
}

/// The stand-in's expectations and the recorders' logs are the process's: each test holds this while it runs.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The resources of every test: each class of format (plain, 96-bit texels, packed pairs, block-compressed of 8 and of
/// 16 bytes a block, depth, refused planar) in each dimension it is allowed in, with arrays and mip chains.
fn resources() -> Vec<Resource> {
    vec![
        Resource::Buffer(256),
        Resource::Buffer(1000),
        Resource::Texture1D {
            width: 300,
            mips: 0,
            array: 2,
            format: 28,
        },
        Resource::Texture1D {
            width: 17,
            mips: 3,
            array: 1,
            format: 2,
        },
        Resource::Texture2D {
            width: 37,
            height: 23,
            mips: 0,
            array: 2,
            format: 28,
        },
        Resource::Texture2D {
            width: 64,
            height: 64,
            mips: 0,
            array: 1,
            format: 71,
        },
        Resource::Texture2D {
            width: 13,
            height: 9,
            mips: 1,
            array: 1,
            format: 98,
        },
        Resource::Texture2D {
            width: 10,
            height: 4,
            mips: 1,
            array: 1,
            format: 45,
        },
        Resource::Texture2D {
            width: 9,
            height: 5,
            mips: 2,
            array: 2,
            format: 20,
        },
        Resource::Texture2D {
            width: 6,
            height: 3,
            mips: 1,
            array: 1,
            format: 68,
        },
        Resource::Texture2D {
            width: 5,
            height: 5,
            mips: 0,
            array: 1,
            format: 55,
        },
        Resource::Texture3D {
            width: 19,
            height: 13,
            depth: 7,
            mips: 0,
            format: 28,
        },
        Resource::Texture3D {
            width: 8,
            height: 8,
            depth: 4,
            mips: 0,
            format: 71,
        },
        Resource::Texture3D {
            width: 2,
            height: 3,
            depth: 4,
            mips: 1,
            format: 2,
        },
        Resource::Texture2D {
            width: 64,
            height: 64,
            mips: 1,
            array: 1,
            format: 103,
        },
        // R32G32B32_FLOAT, _UINT, _SINT and _TYPELESS: 12-byte texels.
        Resource::Texture1D {
            width: 33,
            mips: 0,
            array: 2,
            format: 6,
        },
        Resource::Texture2D {
            width: 7,
            height: 5,
            mips: 0,
            array: 1,
            format: 7,
        },
        Resource::Texture3D {
            width: 5,
            height: 3,
            depth: 2,
            mips: 0,
            format: 8,
        },
        Resource::Texture2D {
            width: 3,
            height: 3,
            mips: 1,
            array: 1,
            format: 5,
        },
        // BC2_UNORM and BC3_UNORM: 16 bytes a 4 x 4 block, off the block grid and with a full chain.
        Resource::Texture2D {
            width: 37,
            height: 23,
            mips: 0,
            array: 2,
            format: 74,
        },
        Resource::Texture3D {
            width: 13,
            height: 9,
            depth: 3,
            mips: 0,
            format: 77,
        },
        Resource::Texture2D {
            width: 64,
            height: 64,
            mips: 0,
            array: 1,
            format: 77,
        },
    ]
}

fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// The resource's kind for exact.c (0 buffer, 1 to 3 the texture's dimensions) and its description's bytes as d3d11.h
/// lays them out, staging, mappable for reading and writing.
fn described(resource: Resource) -> (u32, Vec<u8>) {
    match resource {
        Resource::Buffer(width) => (0, words(&[width, STAGING, 0, CPU_READ_WRITE, 0, 0])),
        Resource::Texture1D {
            width,
            mips,
            array,
            format,
        } => (
            1,
            words(&[
                width,
                mips,
                array,
                format as u32,
                STAGING,
                0,
                CPU_READ_WRITE,
                0,
            ]),
        ),
        Resource::Texture2D {
            width,
            height,
            mips,
            array,
            format,
        } => (
            2,
            words(&[
                width,
                height,
                mips,
                array,
                format as u32,
                1,
                0,
                STAGING,
                0,
                CPU_READ_WRITE,
                0,
            ]),
        ),
        Resource::Texture3D {
            width,
            height,
            depth,
            mips,
            format,
        } => (
            3,
            words(&[
                width,
                height,
                depth,
                mips,
                format as u32,
                STAGING,
                0,
                CPU_READ_WRITE,
                0,
            ]),
        ),
    }
}

/// A subresource's packed row and rows of elements, if its format is covered.
fn packed(resource: Resource, index: u32) -> Option<(u64, u64)> {
    let (sides, element) = resource.subresource(index)?;
    row_and_rows(element, (0, sides.0), (0, sides.1))
}

/// The pitches each subresource's initial data is laid out at: the packed row padded by 13 bytes, the slices by 7.
fn initial_pitches(resource: Resource, index: u32) -> (u32, u32) {
    let (row, rows) = packed(resource, index).unwrap_or((1, 1));
    let row_pitch = u32::try_from(row).unwrap_or(0) + 13;
    (row_pitch, row_pitch * u32::try_from(rows).unwrap_or(0) + 7)
}

/// Each subresource's initial data: its pitches and the reference's length; none when the reference refuses one.
fn initial_layout(resource: Resource) -> Option<Vec<(u32, u32, u64)>> {
    (0..resource.subresources())
        .map(|index| {
            let (row_pitch, slice_pitch) = initial_pitches(resource, index);
            let length = reference_initial(resource, index, row_pitch, slice_pitch)?;
            Some((row_pitch, slice_pitch, u64::try_from(length).ok()?))
        })
        .collect()
}

fn box_words(region: &d3d11::structures::Box) -> [u32; 6] {
    [
        region.left,
        region.top,
        region.front,
        region.right,
        region.bottom,
        region.back,
    ]
}

/// How many uploads reached the recorder behind the serving glue so far.
fn updates_reaching_the_implementation() -> usize {
    wcontainers_direct3d_11_recorder::calls(ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE).len()
}

thread_local! {
    /// The resource and subresource whose mapped bytes C touches now.
    static TOUCHING: Cell<(Resource, u32)> = const { Cell::new((Resource::Buffer(0), 0)) };
}

/// How many bytes C touches of the memory the serving glue lent: what the reference says the glue lends.
extern "C" fn lent_by_reference(row_pitch: u32, depth_pitch: u32) -> u64 {
    let (resource, index) = TOUCHING.with(Cell::get);
    reference_lent(resource, index, row_pitch, depth_pitch)
        .map_or(0, |length| u64::try_from(length).unwrap_or(0))
}

/// C calls the serving glue (over the recorder) with exactly sized initial data and uploads, and touches exactly what
/// the reference says it lends.
#[test]
fn the_serving_glue_reads_and_lends_exactly_the_documented_bytes() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0 && device != 0 && context != 0,
        "a device through the serving glue: {status:#x}"
    );
    let (mut created, mut uploads, mut maps, mut touched_bytes, mut refused_boxes) =
        (0, 0, 0, 0_u64, 0);
    for resource in resources() {
        let (kind, desc) = described(resource);
        let Some(layout) = initial_layout(resource) else {
            // A format the glue refuses: no initial bytes, and the serving glue refuses the description.
            let mut made = 0_usize;
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: `device` is the serving glue's device; `desc` holds the description's bytes; no initial data.
            let status = unsafe {
                exact_create(
                    device,
                    kind,
                    desc.as_ptr(),
                    0,
                    core::ptr::null(),
                    core::ptr::null(),
                    core::ptr::null(),
                    &mut made,
                )
            };
            assert!(
                status < 0,
                "{resource:?}: a format the reference refuses is refused"
            );
            continue;
        };
        let lengths: Vec<u64> = layout.iter().map(|(_, _, length)| *length).collect();
        let pitches: Vec<u32> = layout.iter().map(|(pitch, _, _)| *pitch).collect();
        let slice_pitches: Vec<u32> = layout.iter().map(|(_, slice, _)| *slice).collect();
        let mut made = 0_usize;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `device` is the serving glue's device; `desc` holds the description's bytes; the three arrays hold one
        // entry per subresource, `count` of them.
        let status = unsafe {
            exact_create(
                device,
                kind,
                desc.as_ptr(),
                u32::try_from(lengths.len()).unwrap_or(0),
                lengths.as_ptr(),
                pitches.as_ptr(),
                slice_pitches.as_ptr(),
                &mut made,
            )
        };
        assert!(
            status >= 0 && made != 0,
            "{resource:?}: created from exactly the reference's initial bytes: {status:#x}"
        );
        created += 1;
        for index in 0..resource.subresources() {
            let sides = resource
                .subresource(index)
                .map_or((1, 1, 1), |(sides, _)| sides);
            let (row, rows) = packed(resource, index).unwrap_or((1, 1));
            let row_pitch = u32::try_from(row).unwrap_or(0) + 5;
            let depth_pitch = row_pitch * u32::try_from(rows).unwrap_or(0) + 3;
            for region in boxes(sides) {
                // A box the reference refuses (past an edge) is handed one byte: the glue must refuse it, never read on.
                let reference =
                    reference_upload(resource, index, region.as_ref(), row_pitch, depth_pitch);
                let length = reference.unwrap_or(1);
                let region_words = region.as_ref().map(box_words);
                let region_pointer = region_words
                    .as_ref()
                    .map_or(core::ptr::null(), |words| words.as_ptr());
                let before = updates_reaching_the_implementation();
                let from = wcontainers_direct3d_11_recorder::arguments_logged();
                #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
                // SAFETY: `context` and `made` are the serving glue's; `region_pointer` is six words or null.
                unsafe {
                    exact_update(
                        context,
                        made,
                        index,
                        region_pointer,
                        u64::try_from(length).unwrap_or(0),
                        row_pitch,
                        depth_pitch,
                    )
                };
                if reference.is_some() {
                    uploads += 1;
                    // The implementation got exactly the bytes C passed, as many as the reference says (exact.c's
                    // `exact_block`: byte `at` is the low byte of at * 31 + the subresource), read at both pitches.
                    let seed = usize::try_from(index).unwrap_or(0);
                    let sent: Vec<u8> = (0..length)
                        .map(|at| u8::try_from((at * 31 + seed) % 256).unwrap_or(0))
                        .collect();
                    let received = received_since(from, "ID3D11DeviceContext::UpdateSubresource(");
                    assert!(
                        received.len() == 1 && received[0].contains(&format!("src_data={sent:?},")),
                        "{resource:?} {index} {region:?}: the implementation got other than the {length} bytes C passed"
                    );
                } else {
                    assert_eq!(
                        updates_reaching_the_implementation(),
                        before,
                        "{resource:?} {index} {region:?}: a box the reference refuses never reaches the implementation"
                    );
                    refused_boxes += 1;
                }
            }
            TOUCHING.with(|touching| touching.set((resource, index)));
            let mut touched = 0_u64;
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: `context` and `made` are the serving glue's; `lent_by_reference` takes two words and returns one.
            let status = unsafe {
                exact_map(
                    context,
                    made,
                    index,
                    READ_WRITE,
                    lent_by_reference,
                    &mut touched,
                )
            };
            if status >= 0 {
                maps += 1;
                touched_bytes += touched;
            }
        }
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `made` is a reference the serving glue handed out, released once.
        let _ = unsafe { exact_release(made) };
    }
    println!(
        "EXACT SERVING: {created} resources created, {uploads} uploads, {refused_boxes} boxes past an edge refused, {maps} maps touching {touched_bytes} bytes"
    );
    assert!(created >= 21 && uploads > 0 && maps > 0 && refused_boxes > 0);
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe { (exact_release(context), exact_release(device)) };
}

/// The interface ids as 16 bytes each, as GUID lays them out.
fn id_bytes(ids: &[Guid]) -> Vec<u8> {
    ids.iter()
        .flat_map(|id| {
            id.data1
                .to_le_bytes()
                .into_iter()
                .chain(id.data2.to_le_bytes())
                .chain(id.data3.to_le_bytes())
                .chain(id.data4)
        })
        .collect()
}

/// The stand-in's answers, kind by kind as exact.c numbers them, and the calling glue over it.
fn stand_in() -> (
    SystemDevice<SystemDirect3D11>,
    SystemDeviceContext<SystemDirect3D11>,
) {
    let child = [
        IID_IUNKNOWN,
        ids::IID_ID3D11_DEVICE_CHILD,
        ids::IID_ID3D11_RESOURCE,
    ];
    let answers: [Vec<Guid>; 7] = [
        vec![
            IID_IUNKNOWN,
            ids::IID_ID3D11_DEVICE,
            ids::IID_ID3D11_DEVICE1,
            ids::IID_ID3D11_DEVICE2,
            ids::IID_ID3D11_DEVICE3,
            ids::IID_ID3D11_DEVICE4,
            ids::IID_ID3D11_DEVICE5,
        ],
        vec![
            IID_IUNKNOWN,
            ids::IID_ID3D11_DEVICE_CHILD,
            ids::IID_ID3D11_DEVICE_CONTEXT,
            ids::IID_ID3D11_DEVICE_CONTEXT1,
            ids::IID_ID3D11_DEVICE_CONTEXT2,
            ids::IID_ID3D11_DEVICE_CONTEXT3,
            ids::IID_ID3D11_DEVICE_CONTEXT4,
        ],
        vec![ids::IID_ID3D11_MULTITHREAD],
        [child.as_slice(), &[ids::IID_ID3D11_BUFFER]].concat(),
        [child.as_slice(), &[ids::IID_ID3D11_TEXTURE_1D]].concat(),
        [
            child.as_slice(),
            &[ids::IID_ID3D11_TEXTURE_2D, ids::IID_ID3D11_TEXTURE_2D1],
        ]
        .concat(),
        [
            child.as_slice(),
            &[ids::IID_ID3D11_TEXTURE_3D, ids::IID_ID3D11_TEXTURE_3D1],
        ]
        .concat(),
    ];
    for (kind, answered) in answers.iter().enumerate() {
        let bytes = id_bytes(answered);
        #[expect(
            unsafe_code,
            reason = "exact.c's stand-in, told what each kind answers"
        )]
        // SAFETY: `bytes` holds `answered.len()` ids of 16 bytes.
        unsafe {
            exact_system_answer(
                u32::try_from(kind).unwrap_or(u32::MAX),
                bytes.as_ptr(),
                answered.len(),
            )
        };
    }
    let library = Library {
        d_3d11_create_device: exact_system_create_device,
        d_3d11_create_device_and_swap_chain: exact_system_create_device_and_swap_chain,
    };
    #[expect(
        unsafe_code,
        reason = "the calling glue over exact.c's stand-in d3d11.dll"
    )]
    // SAFETY: each entry is the stand-in's export of that name, taking what d3d11.h declares.
    let system = unsafe { SystemDirect3D11::new(library) };
    let (device, _, context) = system
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
        )
        .expect("the stand-in's device");
    (device, context)
}

fn expect_lengths(lengths: &[u64]) {
    #[expect(unsafe_code, reason = "exact.c's stand-in, told what to read next")]
    // SAFETY: `lengths` holds its length of words.
    unsafe {
        exact_system_expect(lengths.as_ptr(), lengths.len())
    };
}

/// What the stand-in saw: creations, uploads, maps, unmaps, calls of a slot it does not serve, unmaps of another
/// resource or subresource than the one mapped, devices made.
fn seen() -> [u64; 7] {
    let mut seen = [0_u64; 7];
    #[expect(unsafe_code, reason = "exact.c's stand-in's counts")]
    // SAFETY: seven words.
    unsafe {
        exact_system_seen(seen.as_mut_ptr())
    };
    seen
}

/// A resource made through the calling glue, of any dimension.
enum Made {
    Buffer(<SystemDirect3D11 as d3d11::Direct3D11>::Buffer),
    Texture1D(<SystemDirect3D11 as d3d11::Direct3D11>::Texture1D),
    Texture2D(<SystemDirect3D11 as d3d11::Direct3D11>::Texture2D),
    Texture3D(<SystemDirect3D11 as d3d11::Direct3D11>::Texture3D),
}

impl Made {
    fn as_ref(&self) -> ResourceRef<'_, SystemDirect3D11> {
        match self {
            Made::Buffer(made) => ResourceRef::Buffer(made),
            Made::Texture1D(made) => ResourceRef::Texture1D(made),
            Made::Texture2D(made) => ResourceRef::Texture2D(made),
            Made::Texture3D(made) => ResourceRef::Texture3D(made),
        }
    }
}

fn make(
    device: &SystemDevice<SystemDirect3D11>,
    resource: Resource,
    initial: &[SubresourceData],
) -> Option<Made> {
    match resource {
        Resource::Buffer(width) => device
            .create_buffer(&reference::buffer_desc(width), initial.first())
            .ok()
            .map(Made::Buffer),
        Resource::Texture1D {
            width,
            mips,
            array,
            format,
        } => device
            .create_texture_1d(
                &reference::texture_1d_desc(width, mips, array, format),
                initial,
            )
            .ok()
            .map(Made::Texture1D),
        Resource::Texture2D {
            width,
            height,
            mips,
            array,
            format,
        } => device
            .create_texture_2d(
                &reference::texture_2d_desc(width, height, mips, array, format),
                initial,
            )
            .ok()
            .map(Made::Texture2D),
        Resource::Texture3D {
            width,
            height,
            depth,
            mips,
            format,
        } => device
            .create_texture_3d(
                &reference::texture_3d_desc(width, height, depth, mips, format),
                initial,
            )
            .ok()
            .map(Made::Texture3D),
    }
}

/// The calling glue over a stand-in system that reads exactly the reference's lengths and lends exactly the reference's
/// view: exact bytes pass, one byte fewer is refused, and the view is exactly the reference's.
#[test]
fn the_calling_glue_passes_and_views_exactly_the_documented_bytes() {
    let _serial = serial();
    let (device, context) = stand_in();
    // The stand-in's counts are the process's: other tests' calls are counted before this one's.
    let at_start = seen();
    let (mut short_refused, mut uploads, mut maps, mut viewed_bytes, mut refused_boxes) =
        (0, 0, 0, 0_u64, 0);
    for resource in resources() {
        let Some(layout) = initial_layout(resource) else {
            let before = seen()[0];
            assert!(
                make(&device, resource, &[]).is_none(),
                "{resource:?}: a format the reference refuses is refused"
            );
            assert_eq!(
                seen()[0],
                before,
                "{resource:?}: the refused description never reached the system"
            );
            continue;
        };
        let initial = |shorten: Option<usize>| -> Vec<SubresourceData> {
            layout
                .iter()
                .enumerate()
                .map(|(at, (pitch, slice, length))| {
                    let length =
                        usize::try_from(*length).unwrap_or(0) - usize::from(shorten == Some(at));
                    SubresourceData {
                        sys_mem: vec![0x3c; length],
                        sys_mem_pitch: *pitch,
                        sys_mem_slice_pitch: *slice,
                    }
                })
                .collect()
        };
        let lengths: Vec<u64> = layout.iter().map(|(_, _, length)| *length).collect();
        expect_lengths(&lengths);
        // One byte fewer in any one subresource is refused before the system reads it.
        for shorten in [0, layout.len() - 1] {
            let before = seen()[0];
            assert!(
                make(&device, resource, &initial(Some(shorten))).is_none(),
                "{resource:?}: subresource {shorten} one byte short is refused"
            );
            assert_eq!(seen()[0], before);
            short_refused += 1;
        }
        let made = make(&device, resource, &initial(None))
            .unwrap_or_else(|| panic!("{resource:?}: exactly the reference's initial bytes pass"));
        for index in 0..resource.subresources() {
            let sides = resource
                .subresource(index)
                .map_or((1, 1, 1), |(sides, _)| sides);
            let (row, rows) = packed(resource, index).unwrap_or((1, 1));
            let row_pitch = u32::try_from(row).unwrap_or(0) + 9;
            let depth_pitch = row_pitch * u32::try_from(rows).unwrap_or(0) + 11;
            for region in boxes(sides) {
                let Some(length) =
                    reference_upload(resource, index, region.as_ref(), row_pitch, depth_pitch)
                else {
                    // A box the reference refuses (past an edge) is refused before the system, however many bytes come.
                    let whole = reference_upload(resource, index, None, row_pitch, depth_pitch)
                        .unwrap_or(0);
                    let before = seen()[1];
                    context.update_subresource(
                        made.as_ref(),
                        index,
                        region.as_ref(),
                        &vec![3; whole + (1 << 16)],
                        row_pitch,
                        depth_pitch,
                    );
                    assert_eq!(
                        seen()[1],
                        before,
                        "{resource:?} {index} {region:?}: a box the reference refuses is refused"
                    );
                    refused_boxes += 1;
                    continue;
                };
                expect_lengths(&[u64::try_from(length).unwrap_or(0)]);
                if length > 0 {
                    let before = seen()[1];
                    context.update_subresource(
                        made.as_ref(),
                        index,
                        region.as_ref(),
                        &vec![1; length - 1],
                        row_pitch,
                        depth_pitch,
                    );
                    assert_eq!(
                        seen()[1],
                        before,
                        "{resource:?} {index} {region:?}: an upload one byte short is refused"
                    );
                    short_refused += 1;
                }
                let before = seen()[1];
                context.update_subresource(
                    made.as_ref(),
                    index,
                    region.as_ref(),
                    &vec![2; length],
                    row_pitch,
                    depth_pitch,
                );
                assert_eq!(
                    seen()[1],
                    before + 1,
                    "{resource:?} {index} {region:?}: exactly the reference's upload passes"
                );
                uploads += 1;
            }
            // Map at packed pitches, padded ones, a depth pitch far past the rows, and pitches past the largest resource.
            let row = u32::try_from(row).unwrap_or(0);
            let rows = u32::try_from(rows).unwrap_or(0);
            let padded = row.next_multiple_of(256);
            for (row_pitch, depth_pitch) in [
                (row, row * rows),
                (padded, padded * rows + 4096),
                (padded, u32::MAX / 2),
                (1 << 27, 1 << 27),
            ] {
                let view = reference_mapped(resource, index, row_pitch, depth_pitch);
                #[expect(unsafe_code, reason = "exact.c's stand-in, told what Map lends next")]
                // SAFETY: plain numbers.
                unsafe {
                    exact_system_map_with(
                        row_pitch,
                        depth_pitch,
                        view.map_or(0, |view| u64::try_from(view).unwrap_or(0)),
                    )
                };
                let mapped = context.map(made.as_ref(), index, Map(READ_WRITE), 0);
                match (view, mapped) {
                    (Some(view), Ok(mut mapped)) => {
                        // Every byte the glue views is read and written first, so that a view past the stand-in's block is
                        // an AddressSanitizer report; then its length is the reference's.
                        let viewed = usize::try_from(mapped.data.len()).unwrap_or(0);
                        let mut bytes = vec![0_u8; viewed];
                        mapped.data.read(&mut MemoryWriter::new(), &mut bytes);
                        mapped.data.write(&mut MemoryWriter::new(), &bytes);
                        assert_eq!(
                            viewed, view,
                            "{resource:?} {index} pitches {row_pitch} {depth_pitch}: the view is the reference's"
                        );
                        maps += 1;
                        viewed_bytes += u64::try_from(view).unwrap_or(0);
                        drop(mapped);
                        context.unmap(made.as_ref(), index);
                    }
                    (None, Err(_)) => {}
                    (view, mapped) => panic!(
                        "{resource:?} {index} pitches {row_pitch} {depth_pitch}: reference {view:?}, glue {:?}",
                        mapped.map(|mapped| mapped.data.len())
                    ),
                }
            }
        }
    }
    let seen = seen();
    println!(
        "EXACT CALLING: {short_refused} short bytes refused, {uploads} exact uploads, {refused_boxes} boxes past an edge refused, {maps} maps viewing {viewed_bytes} bytes; the stand-in saw {seen:?}"
    );
    assert_eq!(
        seen[2] - at_start[2],
        seen[3] - at_start[3],
        "every map unmapped"
    );
    assert_eq!(
        seen[5], at_start[5],
        "every Unmap, the glue's own after a mapping it refuses too, names the resource and subresource mapped"
    );
    assert_eq!(
        seen[4], at_start[4],
        "the calling glue called no slot the stand-in does not serve"
    );
    assert!(uploads > 0 && maps > 0 && refused_boxes > 0);
}

fn answer(kind: u32, answered: &[Guid]) {
    let bytes = id_bytes(answered);
    #[expect(unsafe_code, reason = "exact.c's stand-in, told what a kind answers")]
    // SAFETY: `bytes` holds `answered.len()` ids of 16 bytes.
    unsafe {
        exact_system_answer(kind, bytes.as_ptr(), answered.len())
    };
}

/// exact.c's kinds of query object.
const KIND_QUERY: u32 = 7;
const KIND_PREDICATE: u32 = 8;

/// CreateQuery's object crosses as the kind it answers: a predicate (which, like the runtime's, also answers the newest
/// query interface) as a predicate, any other query as a query. The calling glue asks for the predicate first; asking
/// for the query kind first would hand a predicate out as a query. A query answering only ID3D11Query (the 11.0
/// runtime's) is refused: the query kind is held by its newest interface, ID3D11Query1, whose table it does not have.
#[test]
fn create_query_hands_out_the_kind_the_object_answers() {
    let _serial = serial();
    let (device, _context) = stand_in();
    let query = [
        IID_IUNKNOWN,
        ids::IID_ID3D11_DEVICE_CHILD,
        ids::IID_ID3D11_ASYNCHRONOUS,
        ids::IID_ID3D11_QUERY,
        ids::IID_ID3D11_QUERY1,
    ];
    answer(KIND_QUERY, &query);
    answer(
        KIND_PREDICATE,
        &[query.as_slice(), &[ids::IID_ID3D11_PREDICATE]].concat(),
    );
    let made = |kind: i32| {
        device.create_query(&d3d11::structures::QueryDesc {
            query: d3d11::enumerations::QueryKind(kind),
            misc_flags: 0,
        })
    };
    // D3D11_QUERY_OCCLUSION_PREDICATE, D3D11_QUERY_SO_OVERFLOW_PREDICATE and its four streams.
    for kind in [5, 7, 12, 13, 14, 15] {
        assert!(
            matches!(made(kind), Ok(d3d11::QueryObject::Predicate(_))),
            "a predicate's object ({kind}) comes back as a predicate"
        );
    }
    for kind in [0, 1, 2, 3, 4, 6, 8, 9, 10, 11] {
        assert!(
            matches!(made(kind), Ok(d3d11::QueryObject::Query(_))),
            "a query's object ({kind}) comes back as a query"
        );
    }
    answer(KIND_QUERY, &query[..4]);
    assert!(
        made(1).is_err(),
        "a query of the 11.0 runtime, answering no ID3D11Query1, is refused"
    );
    println!(
        "CREATE QUERY: 6 predicates as predicates, 10 queries as queries, a query without ID3D11Query1 refused"
    );
}

/// GetData's page: S_FALSE when the data is not yet available, S_OK once it is. The calling glue answers the first as
/// not ready (false), writing nothing to the caller's bytes (the exception line of src/api.rs: the system wrote nothing),
/// and the second as ready (true), the caller's bytes then the system's (exact.c's stand-in: every byte DATA_BYTE).
#[test]
fn data_not_yet_available_answers_not_ready_and_leaves_the_callers_bytes_as_they_were() {
    let _serial = serial();
    /// What the caller's bytes hold before each call.
    const BEFORE: u8 = 0xa5;
    /// What exact.c's stand-in writes in every byte of data that is ready (exact.c `DATA_BYTE`).
    const DATA_BYTE: u8 = 0x3c;
    /// D3D11_QUERY_EVENT.
    const EVENT: i32 = 0;
    let (device, context) = stand_in();
    answer(
        KIND_QUERY,
        &[
            IID_IUNKNOWN,
            ids::IID_ID3D11_DEVICE_CHILD,
            ids::IID_ID3D11_ASYNCHRONOUS,
            ids::IID_ID3D11_QUERY,
            ids::IID_ID3D11_QUERY1,
        ],
    );
    let Ok(d3d11::QueryObject::Query(query)) = device.create_query(&d3d11::structures::QueryDesc {
        query: d3d11::enumerations::QueryKind(EVENT),
        misc_flags: 0,
    }) else {
        panic!("an event query of the stand-in")
    };
    let mut answers = Vec::new();
    for ready in [false, true] {
        let mut bytes = wcontainers_direct3d_11_recorder::RecordedBytes::new();
        let length = usize::try_from(bytes.len()).expect("the bytes' length");
        bytes.write(&mut MemoryWriter::new(), &vec![BEFORE; length]);
        #[expect(
            unsafe_code,
            reason = "exact.c's stand-in, told whether its data is ready"
        )]
        // SAFETY: a plain store of the stand-in's.
        unsafe {
            exact_system_data_ready(i32::from(ready))
        };
        let answer = context.get_data(
            d3d11::AsynchronousRef::Query(&query),
            Some(
                wcontainers_component_object_model::structures::HeldBytesMut {
                    bytes: &mut bytes,
                    memory_writer: &mut MemoryWriter::new(),
                },
            ),
            0,
        );
        let mut held = vec![0_u8; length];
        bytes.read(&mut MemoryWriter::new(), &mut held);
        answers.push((
            answer,
            held.iter().all(|byte| *byte == BEFORE),
            held.iter().all(|byte| *byte == DATA_BYTE),
        ));
    }
    // No bytes (the page: "If NULL, GetData will be used only to check status"): the system is given a null pData.
    let status_only = context.get_data(
        d3d11::AsynchronousRef::Query(&query),
        None::<
            wcontainers_component_object_model::structures::HeldBytesMut<
                '_,
                wcontainers_direct3d_11_recorder::RecordedBytes,
            >,
        >,
        0,
    );
    #[expect(
        unsafe_code,
        reason = "exact.c's stand-in, asked what it saw and told its data is not ready"
    )]
    // SAFETY: plain loads and a store of the stand-in's.
    let null_given = unsafe { exact_system_data_null() };
    #[expect(unsafe_code, reason = "exact.c's stand-in, told its data is not ready")]
    // SAFETY: as above.
    unsafe {
        exact_system_data_ready(0)
    };
    assert_eq!(
        answers,
        [(Ok(false), true, false), (Ok(true), false, true)],
        "not yet: false, the bytes kept; ready: true, the system's bytes"
    );
    assert_eq!(
        (status_only, null_given),
        (Ok(true), 1),
        "no bytes: the status asked with a null pData"
    );
}

/// One byte more than the reference says the serving glue lends: C touches it, and AddressSanitizer must stop it.
extern "C" fn one_past_the_lent_memory(row_pitch: u32, depth_pitch: u32) -> u64 {
    lent_by_reference(row_pitch, depth_pitch) + 1
}

/// The shapes `touch_one_past_the_lent_memory` is run for, each as `EXACT_SHAPE` names it, with a resource of each whose
/// lent memory at the recorder's pitches (rows of 4096 bytes, slices of 65536) is within what the serving glue lends.
const SHAPES: [(&str, Resource); 4] = [
    ("buffer", Resource::Buffer(256)),
    (
        "texture_1d",
        Resource::Texture1D {
            width: 300,
            mips: 0,
            array: 2,
            format: 28,
        },
    ),
    (
        "texture_2d",
        Resource::Texture2D {
            width: 37,
            height: 23,
            mips: 0,
            array: 2,
            format: 28,
        },
    ),
    (
        "texture_3d",
        Resource::Texture3D {
            width: 19,
            height: 16,
            depth: 7,
            mips: 0,
            format: 28,
        },
    ),
];

/// What a C program reads of Map's memory through the serving glue, at exactly the length the reference says it lends,
/// from a block of the pool an earlier lending left holding 0x5a in every byte (C wrote it through a Map of the
/// implementation's zero bytes): implementation's bytes one short of the length lent read as they are, then one zero; a
/// discarding Map (D3D11_MAP_WRITE_DISCARD) over implementation's bytes longer than the length lent reads zero in
/// every byte. (Through both glues the calling glue's view is shorter than the serving glue's block, which hides both.)
#[test]
fn the_serving_glue_lends_zeros_past_the_implementations_bytes_and_for_a_discarding_map() {
    const WRITE: i32 = 2;
    const WRITE_DISCARD: i32 = 4;
    const OWN: u8 = 0x3c;
    const LONGER: usize = 1 << 22;
    let _serial = serial();
    let (_, resource) = SHAPES[0];
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    let (kind, desc) = described(resource);
    let layout = initial_layout(resource).expect("a format the reference covers");
    let lengths: Vec<u64> = layout.iter().map(|(_, _, length)| *length).collect();
    let pitches: Vec<u32> = layout.iter().map(|(pitch, _, _)| *pitch).collect();
    let slice_pitches: Vec<u32> = layout.iter().map(|(_, slice, _)| *slice).collect();
    let mut made = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; `desc` holds the description's bytes; the three arrays hold one
    // entry per subresource, `count` of them.
    let status = unsafe {
        exact_create(
            device,
            kind,
            desc.as_ptr(),
            u32::try_from(lengths.len()).unwrap_or(0),
            lengths.as_ptr(),
            pitches.as_ptr(),
            slice_pitches.as_ptr(),
            &mut made,
        )
    };
    assert!(
        status >= 0 && made != 0,
        "{resource:?}: created: {status:#x}"
    );
    TOUCHING.with(|touching| touching.set((resource, 0)));
    let leave_earlier_bytes = || {
        wcontainers_direct3d_11_recorder::RecordedBytes::lend_next(vec![0; LONGER]);
        let mut touched = 0_u64;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` and `made` are the serving glue's; `lent_by_reference` takes two words and returns one.
        let status = unsafe { exact_map(context, made, 0, WRITE, lent_by_reference, &mut touched) };
        assert!(
            status >= 0 && touched > 0,
            "{resource:?}: mapped: {status:#x}"
        );
        usize::try_from(touched).unwrap_or(0)
    };
    let read = |map_type: i32, own: Vec<u8>, lent: usize| {
        wcontainers_direct3d_11_recorder::RecordedBytes::lend_next(own);
        let mut bytes = vec![0x77_u8; lent];
        let mut read = 0_u64;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` and `made` are the serving glue's; `bytes` holds `lent` bytes, the room passed.
        let status = unsafe {
            exact_map_read(
                context,
                made,
                0,
                map_type,
                lent_by_reference,
                bytes.as_mut_ptr(),
                u64::try_from(lent).unwrap_or(0),
                &mut read,
            )
        };
        assert!(
            status >= 0 && read == u64::try_from(lent).unwrap_or(0),
            "{resource:?}: mapped {map_type}: {status:#x}, {read} bytes"
        );
        bytes
    };
    let lent = leave_earlier_bytes();
    let mut wanted = vec![OWN; lent - 1];
    wanted.push(0);
    assert_eq!(
        read(WRITE, vec![OWN; lent - 1], lent),
        wanted,
        "implementation's bytes one short of the length lent, then a zero"
    );
    let lent = leave_earlier_bytes();
    assert_eq!(
        read(WRITE_DISCARD, vec![OWN; LONGER], lent),
        vec![0; lent],
        "every byte of a discarding Map reads zero"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe {
        (
            exact_release(made),
            exact_release(context),
            exact_release(device),
        )
    };
}

/// Under AddressSanitizer (`EXACT_ASAN` set, as the plant runner's exact-under-asan.sh sets it): the memory the serving glue lends
/// for a mapped subresource ends exactly where the reference says, for a buffer and each texture shape: C touching one
/// byte past it is stopped with a heap-buffer-overflow, each shape in a process of its own (this test binary again).
/// Without AddressSanitizer nothing would stop the touch, so the test checks nothing there.
#[test]
fn one_byte_past_the_lent_memory_is_stopped() {
    let _serial = serial();
    if std::env::var_os("EXACT_ASAN").is_none() {
        return;
    }
    let program = std::env::current_exe().expect("this test binary");
    for (shape, _) in SHAPES {
        let run = std::process::Command::new(&program)
            .args([
                "--exact",
                "touch_one_past_the_lent_memory",
                "--ignored",
                "--test-threads=1",
            ])
            .env("EXACT_SHAPE", shape)
            .output()
            .expect("this test binary, run again");
        let errors = String::from_utf8_lossy(&run.stderr);
        assert!(
            !run.status.success() && errors.contains("heap-buffer-overflow"),
            "{shape}: C touched one byte past the memory lent and was not stopped"
        );
    }
}

/// Maps the first subresource of the `EXACT_SHAPE` resource through the serving glue and touches one byte more than
/// the reference says it lends (run by `one_byte_past_the_lent_memory_is_stopped`, where AddressSanitizer stops it).
#[test]
#[ignore = "run by one_byte_past_the_lent_memory_is_stopped in a process of its own"]
fn touch_one_past_the_lent_memory() {
    let wanted = std::env::var("EXACT_SHAPE").unwrap_or_default();
    let (_, resource) = SHAPES
        .into_iter()
        .find(|(shape, _)| *shape == wanted)
        .expect("a shape EXACT_SHAPE names");
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    let (kind, desc) = described(resource);
    let layout = initial_layout(resource).expect("a format the reference covers");
    let lengths: Vec<u64> = layout.iter().map(|(_, _, length)| *length).collect();
    let pitches: Vec<u32> = layout.iter().map(|(pitch, _, _)| *pitch).collect();
    let slice_pitches: Vec<u32> = layout.iter().map(|(_, slice, _)| *slice).collect();
    let mut made = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; `desc` holds the description's bytes; the three arrays hold one
    // entry per subresource, `count` of them.
    let status = unsafe {
        exact_create(
            device,
            kind,
            desc.as_ptr(),
            u32::try_from(lengths.len()).unwrap_or(0),
            lengths.as_ptr(),
            pitches.as_ptr(),
            slice_pitches.as_ptr(),
            &mut made,
        )
    };
    assert!(
        status >= 0 && made != 0,
        "{resource:?}: created: {status:#x}"
    );
    TOUCHING.with(|touching| touching.set((resource, 0)));
    let mut touched = 0_u64;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `made` are the serving glue's; `one_past_the_lent_memory` takes two words and returns one.
    let status = unsafe {
        exact_map(
            context,
            made,
            0,
            READ_WRITE,
            one_past_the_lent_memory,
            &mut touched,
        )
    };
    assert!(status >= 0, "{resource:?}: mapped: {status:#x}");
}

/// The last call of `place` the recorder behind the serving glue received.
fn last_call(place: &str) -> String {
    wcontainers_direct3d_11_recorder::calls(place)
        .pop()
        .unwrap_or_default()
}

/// The two input elements exact.c's `exact_input_layout` lays out, the second's semantic name `name`.
fn named_elements(name: &core::ffi::CStr) -> Vec<d3d11::structures::InputElementDesc> {
    use wcontainers_directx_graphics_infrastructure::enumerations::Format;
    let element = |name: &core::ffi::CStr,
                   index: u32,
                   format: i32,
                   slot: u32,
                   offset: u32,
                   class: i32,
                   rate: u32| d3d11::structures::InputElementDesc {
        semantic_name: name.into(),
        semantic_index: index,
        format: Format(format),
        input_slot: slot,
        aligned_byte_offset: offset,
        input_slot_class: d3d11::enumerations::InputClassification(class),
        instance_data_step_rate: rate,
    };
    vec![
        element(c"POSITION", 0, 6, 0, 0, 0, 0),
        element(name, 1, 28, 1, 12, 1, 2),
    ]
}

/// The two stream output entries exact.c's `exact_stream_output` lays out, the second's semantic name `name` (none: a gap).
fn named_entries(name: Option<&core::ffi::CStr>) -> Vec<d3d11::structures::SoDeclarationEntry> {
    vec![
        d3d11::structures::SoDeclarationEntry {
            stream: 0,
            semantic_name: Some(c"SV_Position".into()),
            semantic_index: 0,
            start_component: 0,
            component_count: 4,
            output_slot: 0,
        },
        d3d11::structures::SoDeclarationEntry {
            stream: 0,
            semantic_name: name.map(Into::into),
            semantic_index: 1,
            start_component: 0,
            component_count: 8,
            output_slot: 0,
        },
    ]
}

/// The serving glue's documented limit on a text (pointers.rs `read_text`): a text with no zero unit within 1 << 16 units is
/// refused, so the longest it copies is one unit shorter.
const TEXT_UNITS: usize = 1 << 16;

/// d3d11.h's D3D11_SO_DECLARATION_ENTRY: "If SemanticName is NULL then ComponentCount can be greater than 4 and the
/// described entry will be a gap in the stream out where no data will be written". C passes a gap of 8 components through
/// the serving glue: it reaches the implementation as none. Every other semantic name, of an entry or of an input element,
/// is copied whole, empty or up to the glue's limit, and refused one unit past it; an input element's null name (to which
/// d3d11.h gives no meaning) is refused.
#[test]
fn a_stream_output_gap_reaches_the_implementation_as_none_and_every_other_text_is_copied_up_to_the_limit()
 {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    const STREAM: &str = ID3D11_DEVICE_CREATE_GEOMETRY_SHADER_WITH_STREAM_OUTPUT;
    const LAYOUT: &str = ID3D11_DEVICE_CREATE_INPUT_LAYOUT;
    // Through the serving glue: its status, and what the recorder received of the call's place.
    let call = |place: &str, name: Option<&core::ffi::CStr>| {
        let from = wcontainers_direct3d_11_recorder::arguments_logged();
        let mut made = 0_usize;
        let name = name.map_or(core::ptr::null(), core::ffi::CStr::as_ptr);
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `device` is the serving glue's device; the name is null or a text that lives for the call; the out is ours.
        let status = unsafe {
            if place == STREAM {
                exact_stream_output(device, name, &mut made)
            } else {
                exact_input_layout(device, name, &mut made)
            }
        };
        if made != 0 {
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: the reference the serving glue handed out, released once.
            let _ = unsafe { exact_release(made) };
        }
        (status, received_since(from, place))
    };
    let refused = wcontainers_component_object_model::constants::E_INVALIDARG.0;
    let (status, received) = call(STREAM, None);
    assert_eq!(status, 0, "a gap: accepted");
    assert_eq!(
        received,
        [format!(
            "{STREAM}(shader_bytecode=[85], so_declaration={:?}, buffer_strides=[48], rasterized_stream=0, class_linkage=\"none\")",
            named_entries(None)
        )],
        "a gap: its name none"
    );
    let text = |units: usize| std::ffi::CString::new(vec![b'a'; units]).unwrap_or_default();
    for (units, what) in [
        (0, "empty"),
        (1, "one unit"),
        (TEXT_UNITS - 1, "at the glue's limit"),
    ] {
        let name = text(units);
        let (status, received) = call(STREAM, Some(&name));
        assert_eq!(
            (status, received),
            (
                0,
                vec![format!(
                    "{STREAM}(shader_bytecode=[85], so_declaration={:?}, buffer_strides=[48], rasterized_stream=0, class_linkage=\"none\")",
                    named_entries(Some(&name))
                )]
            ),
            "an entry's name, {what}"
        );
        let (status, received) = call(LAYOUT, Some(&name));
        assert_eq!(
            (status, received),
            (
                0,
                vec![format!(
                    "{LAYOUT}(input_element_descs={:?}, shader_bytecode_with_input_signature=[68])",
                    named_elements(&name)
                )]
            ),
            "an element's name, {what}"
        );
    }
    let past = text(TEXT_UNITS);
    assert_eq!(
        call(STREAM, Some(&past)),
        (refused, Vec::new()),
        "an entry's name one unit past the glue's limit: refused"
    );
    assert_eq!(
        call(LAYOUT, Some(&past)),
        (refused, Vec::new()),
        "an element's name one unit past the glue's limit: refused"
    );
    assert_eq!(
        call(LAYOUT, None),
        (refused, Vec::new()),
        "an element's name null: refused"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe { (exact_release(context), exact_release(device)) };
}

/// The same gap through both glues: the calling glue passes a null name for none, and the serving glue reads it as none.
#[test]
fn a_stream_output_gap_crosses_both_glues_as_none() {
    let _serial = serial();
    let api = wcontainers_direct3d_11_direct::served(Recorder);
    let (device, _, _) = api
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
        )
        .expect("a device through both glues");
    const STREAM: &str = ID3D11_DEVICE_CREATE_GEOMETRY_SHADER_WITH_STREAM_OUTPUT;
    for name in [None, Some(c""), Some(c"TEXCOORD")] {
        let from = wcontainers_direct3d_11_recorder::arguments_logged();
        assert!(
            device
                .create_geometry_shader_with_stream_output(
                    &[0x55],
                    &named_entries(name),
                    &[48],
                    0,
                    None
                )
                .is_ok(),
            "{name:?}"
        );
        assert_eq!(
            received_since(from, STREAM),
            [format!(
                "{STREAM}(shader_bytecode=[85], so_declaration={:?}, buffer_strides=[48], rasterized_stream=0, class_linkage=\"none\")",
                named_entries(name)
            )],
            "{name:?}: as passed"
        );
    }
}

/// The calling glue's pins hold for the system only: the serving glue passes on what a C caller gives, so that our own
/// implementation sees the program's values. D3D11_RAISE_FLAG_DRIVER_INTERNAL_ERROR (1), a break turned on (TRUE) for
/// a category, a severity and a message, and a software module (0x1000) each reach the recorder as given.
#[test]
fn the_serving_glue_passes_what_the_calling_glue_pins() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device.
    let status = unsafe { exact_set_exception_mode(device, 1) };
    assert!(status >= 0, "SetExceptionMode: {status:#x}");
    assert_eq!(
        last_call(ID3D11_DEVICE_SET_EXCEPTION_MODE),
        "ID3D11Device::SetExceptionMode(raise_flags=1)"
    );
    let iid = id_bytes(&[ids::IID_ID3D11_INFO_QUEUE]);
    let mut queue = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; the handle is a number it passes on; `iid` holds 16 bytes; the out
    // is ours.
    let status = unsafe { exact_open_shared(device, 68, iid.as_ptr(), &mut queue) };
    assert!(
        status >= 0 && queue != 0,
        "the device's info queue: {status:#x}"
    );
    for (slot, place, value, shown) in [
        (
            30,
            ID3D11_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
            3,
            "category=MessageCategory(3), b_enable=true",
        ),
        (
            31,
            ID3D11_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
            1,
            "severity=MessageSeverity(1), b_enable=true",
        ),
        (
            32,
            ID3D11_INFO_QUEUE_SET_BREAK_ON_ID,
            7,
            "id=MessageId(7), b_enable=true",
        ),
    ] {
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `queue` is the serving glue's info queue; the slot is that method's in d3d11sdklayers.h's table.
        let status = unsafe { exact_set_break(queue, slot, value, 1) };
        assert!(status >= 0, "{place}: {status:#x}");
        assert_eq!(last_call(place), format!("{place}({shown})"));
    }
    let (mut soft_device, mut soft_context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: as above; the module is a number the serving glue passes on, never loads.
    let status = unsafe {
        exact_create_device_with_module(
            library.d_3d11_create_device as usize,
            0x1000,
            &mut soft_device,
            &mut soft_context,
        )
    };
    assert!(
        status >= 0,
        "a device of a software module through the serving glue: {status:#x}"
    );
    assert!(
        last_call(D3D11_CREATE_DEVICE).contains("software=Hmodule(4096)"),
        "{}",
        last_call(D3D11_CREATE_DEVICE)
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe {
        (
            exact_release(queue),
            exact_release(soft_context),
            exact_release(soft_device),
            exact_release(context),
            exact_release(device),
        )
    };
}

/// The calling glue refuses a list of more feature levels than d3dcommon.h declares (src/api.rs: at most 16) before the
/// system reads it, and passes a list of 16.
#[test]
fn seventeen_feature_levels_never_reach_the_system() {
    let _serial = serial();
    let _ = stand_in();
    let library = Library {
        d_3d11_create_device: exact_system_create_device,
        d_3d11_create_device_and_swap_chain: exact_system_create_device_and_swap_chain,
    };
    #[expect(
        unsafe_code,
        reason = "the calling glue over exact.c's stand-in d3d11.dll"
    )]
    // SAFETY: each entry is the stand-in's export of that name, taking what d3d11.h declares.
    let system = unsafe { SystemDirect3D11::new(library) };
    let made = seen()[6];
    let refused = system.create_device(
        None,
        DriverType(1),
        Hmodule(0),
        CreateDeviceFlag(0),
        &[LEVELS[0]; 17],
        SDK_VERSION,
    );
    assert_eq!(
        refused.err(),
        Some(wcontainers_component_object_model::constants::E_INVALIDARG)
    );
    assert_eq!(seen()[6], made, "seventeen levels never reach the system");
    let passed = system.create_device(
        None,
        DriverType(1),
        Hmodule(0),
        CreateDeviceFlag(0),
        &[LEVELS[0]; 16],
        SDK_VERSION,
    );
    assert!(passed.is_ok(), "sixteen levels pass");
    assert_eq!(seen()[6], made + 1, "and reach the system");
}

/// OMSetRenderTargetsAndUnorderedAccessViews' page: NumRTVs is at most D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT (8),
/// UAVStartSlot + NumUAVs at most D3D11_1_UAV_SLOT_COUNT (64), and pUAVInitialCounts, when given, holds NumUAVs counts.
/// The calling glue passes a call within each to the system and refuses one past it before the system sees it (exact.c's
/// stand-in counts the call as a slot it does not serve, `seen()[4]`).
#[test]
fn targets_and_views_past_their_ranges_never_reach_the_system() {
    let _serial = serial();
    let (_device, context) = stand_in();
    let reached = || seen()[4];
    // (render targets, start slot, unordered access views, initial counts, reaches the system)
    let cases: [(usize, u32, usize, Option<usize>, bool); 8] = [
        (8, 0, 0, None, true),
        (9, 0, 0, None, false),
        (0, 60, 4, None, true),
        (0, 60, 5, None, false),
        (0, 0, 64, None, true),
        (0, 1, 64, None, false),
        (0, 0, 2, Some(2), true),
        (0, 0, 2, Some(1), false),
    ];
    for (targets, start, views, counts, reaches) in cases {
        let target_views = vec![None; targets];
        let access_views = vec![None; views];
        let initial = counts.map(|length| vec![u32::MAX; length]);
        let before = reached();
        context.om_set_render_targets_and_unordered_access_views(
            Some(&target_views),
            None,
            start,
            Some(&access_views),
            initial.as_deref(),
        );
        assert_eq!(
            reached(),
            before + u64::from(reaches),
            "{targets} targets, {views} views from {start}, {counts:?} counts"
        );
    }
}

/// The calling glue refuses a resource description past d3d11.h's ranges (lengths.rs `checked_buffer` and
/// `checked_texture_*`: a buffer of no byte, a texture of no texel across) with E_INVALIDARG before the system reads it,
/// and passes the same description one wide.
#[test]
fn a_resource_description_past_the_ranges_never_reaches_the_system() {
    let _serial = serial();
    let (device, _context) = stand_in();
    let invalid = wcontainers_component_object_model::constants::E_INVALIDARG;
    for width in [0, 1] {
        let before = seen()[0];
        let answers = [
            device
                .create_buffer(&reference::buffer_desc(width), None)
                .err(),
            device
                .create_texture_1d(&reference::texture_1d_desc(width, 1, 1, 28), &[])
                .err(),
            device
                .create_texture_2d(&reference::texture_2d_desc(width, 1, 1, 1, 28), &[])
                .err(),
            device
                .create_texture_3d(&reference::texture_3d_desc(width, 1, 1, 1, 28), &[])
                .err(),
        ];
        if width == 0 {
            assert_eq!(
                answers,
                [Some(invalid); 4],
                "a buffer, then textures of each dimension, of no width"
            );
            assert_eq!(seen()[0], before, "none reached the system");
        } else {
            assert_eq!(answers, [None; 4], "one wide, each is made");
            assert_eq!(seen()[0], before + 4, "each reached the system");
        }
    }
}

/// CreateTexture1D, CreateTexture2D and CreateTexture3D's pInitialData: one D3D11_SUBRESOURCE_DATA for each subresource
/// (MipLevels x ArraySize). The calling glue refuses a list of another length, longer or shorter, with E_INVALIDARG
/// before the system reads it, and passes one of the length (texels of DXGI_FORMAT_R8G8B8A8_UNORM: one subresource of
/// one texel, or two mip levels of a texture two texels wide, two subresources).
#[test]
fn initial_data_of_another_count_than_the_subresources_never_reaches_the_system() {
    let _serial = serial();
    let (device, _context) = stand_in();
    let invalid = wcontainers_component_object_model::constants::E_INVALIDARG;
    let texels = SubresourceData {
        sys_mem: vec![0_u8; 64],
        sys_mem_pitch: 8,
        sys_mem_slice_pitch: 16,
    };
    // The stand-in reads nothing of the records (no lengths named): only whether a call reaches it is judged here.
    expect_lengths(&[]);
    // (mip levels, records given, whether the records match the subresources)
    for (mips, count, reaches) in [(1, 2, false), (1, 1, true), (2, 1, false), (2, 2, true)] {
        let initial = vec![texels.clone(); count];
        let before = seen()[0];
        let answers = [
            device
                .create_texture_1d(&reference::texture_1d_desc(2, mips, 1, 28), &initial)
                .err(),
            device
                .create_texture_2d(&reference::texture_2d_desc(2, 2, mips, 1, 28), &initial)
                .err(),
            device
                .create_texture_3d(&reference::texture_3d_desc(2, 2, 2, mips, 28), &initial)
                .err(),
        ];
        if reaches {
            assert_eq!(
                answers, [None; 3],
                "{mips} subresources' data for {mips}: each is made"
            );
            assert_eq!(seen()[0], before + 3, "each reached the system");
        } else {
            assert_eq!(
                answers,
                [Some(invalid); 3],
                "{count} subresources' data for {mips}"
            );
            assert_eq!(seen()[0], before, "none reached the system");
        }
    }
}

/// The calling glue refuses a swap chain description past d3d11.h's and dxgi.h's ranges (lengths.rs `checked_swap_chain`:
/// no buffer) with E_INVALIDARG before the system reads it, and passes one within them (two 64 by 32 buffers of
/// DXGI_FORMAT_R8G8B8A8_UNORM, one sample).
#[test]
fn a_swap_chain_description_past_the_ranges_never_reaches_the_system() {
    use wcontainers_directx_graphics_infrastructure::enumerations::{
        Format, ModeScaling, ModeScanlineOrder, SwapEffect, Usage,
    };
    use wcontainers_directx_graphics_infrastructure::structures::{
        ModeDesc, Rational, SampleDesc, SwapChainDesc,
    };
    let _serial = serial();
    let _ = stand_in();
    let library = Library {
        d_3d11_create_device: exact_system_create_device,
        d_3d11_create_device_and_swap_chain: exact_system_create_device_and_swap_chain,
    };
    #[expect(
        unsafe_code,
        reason = "the calling glue over exact.c's stand-in d3d11.dll"
    )]
    // SAFETY: each entry is the stand-in's export of that name, taking what d3d11.h declares.
    let system = unsafe { SystemDirect3D11::new(library) };
    let desc = |buffer_count: u32| SwapChainDesc {
        buffer_desc: ModeDesc {
            width: 64,
            height: 32,
            refresh_rate: Rational {
                numerator: 60,
                denominator: 1,
            },
            format: Format(28),
            scanline_ordering: ModeScanlineOrder(1),
            scaling: ModeScaling(1),
        },
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        buffer_usage: Usage(32),
        buffer_count,
        output_window: wcontainers_component_object_model::structures::Hwnd(29),
        windowed: true,
        swap_effect: SwapEffect(3),
        flags: 0,
    };
    let asked = seen()[6];
    let refused = system.create_device_and_swap_chain(
        None,
        DriverType(1),
        Hmodule(0),
        CreateDeviceFlag(0),
        &LEVELS,
        SDK_VERSION,
        Some(&desc(0)),
    );
    assert_eq!(
        refused.err(),
        Some(wcontainers_component_object_model::constants::E_INVALIDARG)
    );
    assert_eq!(
        seen()[6],
        asked,
        "a swap chain of no buffer never reaches the system"
    );
    let passed = system.create_device_and_swap_chain(
        None,
        DriverType(1),
        Hmodule(0),
        CreateDeviceFlag(0),
        &LEVELS,
        SDK_VERSION,
        Some(&desc(2)),
    );
    assert_eq!(
        passed.err(),
        Some(wcontainers_component_object_model::constants::E_NOTIMPL),
        "the stand-in's answer"
    );
    assert_eq!(
        seen()[6],
        asked + 1,
        "two buffers pass and reach the system"
    );
}

/// The recorder answering none wherever it may (`answer_none`) while held: as the test that holds it fails or not, it
/// answers as before once dropped.
struct AnsweringNone;

impl AnsweringNone {
    fn on() -> AnsweringNone {
        wcontainers_direct3d_11_recorder::answer_none(true);
        AnsweringNone
    }

    fn off() {
        wcontainers_direct3d_11_recorder::answer_none(false);
    }
}

impl Drop for AnsweringNone {
    fn drop(&mut self) {
        AnsweringNone::off();
    }
}

/// What the getter at `slot` of `object`'s table (exact.c `exact_get`, the slots d3d11.h orders) wrote through its out,
/// which held 0xa5 bytes before.
fn got(object: usize, slot: u32) -> usize {
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `object` is a reference the serving glue handed out, whose table holds at `slot` a getter of one interface
    // pointer (`exact_get`'s list); the out is exact.c's own.
    unsafe {
        exact_get(object, slot)
    }
}

/// Releases one reference of `object`: the count left.
fn released(object: usize) -> u32 {
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `object` is a reference the serving glue handed out, given back once.
    unsafe {
        exact_release(object)
    }
}

/// A getter whose implementation answers no object writes null through the serving glue (COM: an out interface pointer
/// is null where there is no object), and one whose implementation answers an object writes that object, the same one
/// when asked again (d3d11.h: ppImmediateContext "returns" the device's immediate context). The glue asks the
/// implementation only where it recorded no object of that relation: a device made with ppImmediateContext null (which
/// d3d11.h's `_COM_Outptr_opt_` lets C pass), a buffer whose device was released, and a class instance whose linkage was.
#[test]
fn a_getter_answered_none_writes_null_and_one_answered_an_object_writes_that_object() {
    let _serial = serial();
    let library = exports(Recorder);
    let create = library.d_3d11_create_device as usize;
    let mut device = 0_usize;
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the device's out is ours and the
    // context's is null, which d3d11.h lets C pass.
    let status = unsafe { exact_create_device(create, &mut device, core::ptr::null_mut()) };
    assert!(
        status >= 0 && device != 0,
        "a device with no context asked for: {status:#x}"
    );
    let _answering = AnsweringNone::on();
    assert_eq!(got(device, 40), 0, "GetImmediateContext answered none");
    for (iid, slot) in [
        (ids::IID_ID3D11_DEVICE1, 43),
        (ids::IID_ID3D11_DEVICE2, 50),
        (ids::IID_ID3D11_DEVICE3, 61),
    ] {
        let version = queried(device, &iid);
        let answered = got(version, slot);
        assert_eq!(
            answered, 0,
            "GetImmediateContext at slot {slot} answered none, not {answered:#x}"
        );
        released(version);
    }
    AnsweringNone::off();
    let first = got(device, 40);
    assert!(
        first != 0 && first != usize::from_ne_bytes([0xa5; size_of::<usize>()]),
        "GetImmediateContext answered an object"
    );
    assert_eq!(
        got(device, 40),
        first,
        "GetImmediateContext answered the same context again"
    );
    released(first);
    released(first);
    // A buffer (D3D11_BUFFER_DESC: 256 bytes, D3D11_USAGE_DEFAULT, D3D11_BIND_VERTEX_BUFFER) whose device is released.
    let desc: Vec<u8> = [256_u32, 0, 1, 0, 0, 0]
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect();
    let mut buffer = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; `desc` holds D3D11_BUFFER_DESC's 24 bytes; no initial data.
    let status = unsafe {
        exact_create(
            device,
            0,
            desc.as_ptr(),
            0,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            &mut buffer,
        )
    };
    assert!(status >= 0 && buffer != 0, "a buffer: {status:#x}");
    let mut linkage = 0_usize;
    let mut instance = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; both outs are ours.
    let status = unsafe { exact_class_instance(device, &mut linkage, &mut instance) };
    assert!(
        status >= 0 && linkage != 0 && instance != 0,
        "a class instance: {status:#x}"
    );
    assert_eq!(released(linkage), 0, "the linkage released");
    assert_eq!(released(device), 0, "the device released");
    let _answering = AnsweringNone::on();
    assert_eq!(
        got(buffer, 3),
        0,
        "GetDevice of a buffer whose device was released answered none"
    );
    assert_eq!(
        got(instance, 7),
        0,
        "GetClassLinkage of an instance whose linkage was released answered none"
    );
    AnsweringNone::off();
    let answered = got(buffer, 3);
    assert!(
        answered != 0 && answered != usize::from_ne_bytes([0xa5; size_of::<usize>()]),
        "GetDevice answered a device"
    );
    released(answered);
    released(buffer);
    released(instance);
}

/// The interface `iid` of `object`, asked through C.
fn queried(object: usize, iid: &Guid) -> usize {
    let bytes = id_bytes(&[*iid]);
    let mut out = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `object` is a reference the serving glue handed out; `bytes` holds 16 bytes; the out is ours.
    let status = unsafe { exact_query(object, bytes.as_ptr(), &mut out) };
    assert!(status >= 0 && out != 0, "QueryInterface: {status:#x}");
    out
}

/// What the recorder received in the calls of `place` after the first `from` arguments it logged.
fn received_since(from: usize, place: &str) -> Vec<String> {
    wcontainers_direct3d_11_recorder::arguments_since(from)
        .into_iter()
        .filter(|call| call.starts_with(place))
        .collect()
}

/// DXGI's calls the calling glue never makes of the system (OfferResources and ReclaimResources, never called; a software
/// adapter's module, pinned), made by C on our implementation through the serving glue: each reaches the recorder with
/// its list of one resource (null: an element left empty, which the header lets a caller pass and the trait passes as
/// none), the priority (DXGI_OFFER_RESOURCE_PRIORITY_NORMAL, 2), the flags (DXGI_OFFER_RESOURCE_FLAG_ALLOW_DECOMMIT, 1)
/// and the module (0x2000) as given.
#[test]
fn the_serving_glue_passes_dxgis_calls_the_calling_glue_never_makes() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    let device2 = queried(
        device,
        &wcontainers_directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
    );
    let device4 = queried(
        device,
        &wcontainers_directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
    );
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    let mut answered = [0_i32; 1];
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: the two devices are references the serving glue handed out; each list holds one null element; `answered`
    // holds one word.
    let statuses = unsafe {
        [
            exact_offer(device2, 0, 2),
            exact_reclaim(device2, 0, answered.as_mut_ptr()),
            exact_offer1(device4, 0, 2, 1),
            exact_reclaim1(device4, 0, answered.as_mut_ptr()),
        ]
    };
    assert!(statuses.iter().all(|status| *status >= 0), "{statuses:x?}");
    assert_eq!(
        received_since(from, IDXGI_DEVICE2_OFFER_RESOURCES),
        ["IDXGIDevice2::OfferResources(resources=[\"none\"], priority=OfferResourcePriority(2))"]
    );
    assert_eq!(
        received_since(from, IDXGI_DEVICE2_RECLAIM_RESOURCES),
        ["IDXGIDevice2::ReclaimResources(resources=[\"none\"])"]
    );
    assert_eq!(
        received_since(from, IDXGI_DEVICE4_OFFER_RESOURCES1),
        [
            "IDXGIDevice4::OfferResources1(resources=[\"none\"], priority=OfferResourcePriority(2), flags=1)"
        ]
    );
    assert_eq!(
        received_since(from, IDXGI_DEVICE4_RECLAIM_RESOURCES1),
        ["IDXGIDevice4::ReclaimResources1(resources=[\"none\"])"]
    );
    let factories = wcontainers_directx_graphics_infrastructure_direct::exports(Recorder);
    let iid =
        id_bytes(&[wcontainers_directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY]);
    let mut factory: Raw = core::ptr::null_mut();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: the serving glue's export, which takes what dxgi.h declares: 16 bytes of an id and an out of ours.
    let status = unsafe { (factories.create_dxgi_factory)(iid.as_ptr(), &mut factory) };
    assert!(status >= 0 && !factory.is_null(), "a factory: {status:#x}");
    let mut adapter = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `factory` is the serving glue's factory; the module is a number it passes on, never loads; the out is ours.
    let status = unsafe { exact_software_adapter(factory.addr(), 0x2000, &mut adapter) };
    let calls = wcontainers_directx_graphics_infrastructure_recorder::calls(
        IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
    );
    assert!(
        calls
            .last()
            .is_some_and(|call| call.contains("module=Hmodule(8192)")),
        "{status:#x} {calls:?}"
    );
}

/// CreateDeferredContext of each device version, which the calling glue never calls of the system (a deferred context is
/// not free threaded), made by C on our implementation through the serving glue: the flags (1, which d3d11.h reserves;
/// the implementation judges them) reach the recorder as given.
#[test]
fn the_serving_glue_passes_a_deferred_contexts_flags() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    for (slot, place) in [
        (27, ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT),
        (44, ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1),
        (51, ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2),
        (62, ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3),
    ] {
        let mut deferred = 0_usize;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `device` is the serving glue's device, whose table holds every device version's slots; the out is ours.
        let _ = unsafe { exact_deferred(device, slot, 1, &mut deferred) };
        assert_eq!(last_call(place), format!("{place}(context_flags=1)"));
    }
}

/// DXGI's info queue breaks, which the calling glue never turns on (a break raises an exception through our frames),
/// turned on by C on our implementation through the serving glue: each reaches the recorder turned on, with the
/// category, severity or message it names.
#[test]
fn the_serving_glue_passes_dxgis_breaks_turned_on() {
    let _serial = serial();
    let exported = wcontainers_directx_graphics_infrastructure_direct::exports(Recorder);
    let iid =
        id_bytes(&[wcontainers_directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]);
    let mut queue: Raw = core::ptr::null_mut();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: the serving glue's export, which takes what dxgi1_3.h declares: flags, 16 bytes of an id and an out of ours.
    let status = unsafe { (exported.dxgi_get_debug_interface1)(0, iid.as_ptr(), &mut queue) };
    assert!(
        status >= 0 && !queue.is_null(),
        "DXGI's info queue: {status:#x}"
    );
    for (slot, place, shown) in [
        (
            32,
            IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
            "category=InfoQueueMessageCategory(3), b_enable=true",
        ),
        (
            33,
            IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
            "severity=InfoQueueMessageSeverity(3), b_enable=true",
        ),
        (34, IDXGI_INFO_QUEUE_SET_BREAK_ON_ID, "id=3, b_enable=true"),
    ] {
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `queue` is the serving glue's info queue; the slot is that method's in dxgidebug.h's table.
        let status = unsafe { exact_dxgi_break(queue.addr(), slot, 3, 1) };
        assert!(status >= 0, "{place}: {status:#x}");
        let calls = wcontainers_directx_graphics_infrastructure_recorder::calls(place);
        assert!(
            calls
                .last()
                .is_some_and(|call| call.ends_with(&format!("{shown})"))),
            "{place}: {calls:?}"
        );
    }
}

/// The serving glue's object of the kind `iid` names, which the recorder makes for any interface id: OpenSharedResource
/// of the handle `handle`, made by C.
fn opened(device: usize, handle: usize, iid: &Guid) -> usize {
    let bytes = id_bytes(&[*iid]);
    let mut out = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; the handle is a number it passes on; `bytes` holds 16 bytes; the out
    // is ours.
    let status = unsafe { exact_open_shared(device, handle, bytes.as_ptr(), &mut out) };
    assert!(status >= 0 && out != 0, "OpenSharedResource: {status:#x}");
    out
}

/// The text of `line` between `before` and the first `after` past it.
fn between<'a>(line: &'a str, before: &str, after: &str) -> &'a str {
    line.split_once(before)
        .and_then(|(_, rest)| rest.split_once(after))
        .map_or("", |(inside, _)| inside)
}

/// The calls the calling glue never makes of the system (src/api.rs pins: DiscardView, SetUseRef, ReleaseDecoderBuffer,
/// and DXGI's GetDC and ReleaseDC of a texture's surface), made by C on our implementation through the serving glue: each
/// reaches the recorder with what C passed. Each of two views is named in DiscardView as ClearRenderTargetView of the same
/// view names it; SetUseRef passes TRUE and FALSE; ReleaseDecoderBuffer passes its decoder and the bitstream type; GetDC
/// passes TRUE and FALSE and answers the recorder's HDC; ReleaseDC passes its dirty rectangle, and none for null.
#[test]
fn the_serving_glue_passes_the_calls_the_calling_glue_never_makes() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    let context1 = queried(context, &ids::IID_ID3D11_DEVICE_CONTEXT1);
    let mut names = Vec::new();
    for handle in [81, 82] {
        let view = opened(device, handle, &ids::IID_ID3D11_RENDER_TARGET_VIEW);
        let from = wcontainers_direct3d_11_recorder::arguments_logged();
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context1` and `view` are references the serving glue handed out.
        unsafe {
            exact_clear_render_target_view(context1, view)
        };
        let cleared = received_since(from, ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW);
        let name = cleared
            .first()
            .map(|line| between(line, "render_target_view=", ", color_rgba=").to_string())
            .unwrap_or_default();
        assert!(
            name.starts_with("\"#direct3d_11::RenderTargetView@"),
            "{cleared:?}"
        );
        assert_eq!(
            cleared,
            [format!(
                "ID3D11DeviceContext::ClearRenderTargetView(render_target_view={name}, color_rgba=[0.25, 0.5, 0.75, 1.0])"
            )]
        );
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: as above.
        unsafe {
            exact_discard_view(context1, view)
        };
        assert_eq!(
            received_since(from, "ID3D11DeviceContext1::DiscardView("),
            [format!(
                "ID3D11DeviceContext1::DiscardView(resource_view={name})"
            )]
        );
        names.push(name);
    }
    assert_ne!(names[0], names[1], "two views, each named as itself");
    let switch = opened(device, 83, &ids::IID_ID3D11_SWITCH_TO_REF);
    for (use_ref, shown) in [(1, "true"), (0, "false")] {
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `switch` is a reference the serving glue handed out.
        let answered = unsafe { exact_set_use_ref(switch, use_ref) };
        assert_eq!(answered, 1, "the recorder's answer, TRUE");
        assert_eq!(
            last_call(ID3D11_SWITCH_TO_REF_SET_USE_REF),
            format!("ID3D11SwitchToRef::SetUseRef(use_ref={shown})")
        );
    }
    let video = opened(device, 84, &ids::IID_ID3D11_VIDEO_CONTEXT);
    let mut decoders = Vec::new();
    for handle in [85, 86] {
        let decoder = opened(device, handle, &ids::IID_ID3D11_VIDEO_DECODER);
        let from = wcontainers_direct3d_11_recorder::arguments_logged();
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `video` and `decoder` are references the serving glue handed out.
        let status = unsafe { exact_release_decoder_buffer(video, decoder, BITSTREAM) };
        assert!(status >= 0, "ReleaseDecoderBuffer: {status:#x}");
        let released = received_since(from, ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER);
        let name = released
            .first()
            .map(|line| between(line, "decoder=", ", type_=").to_string())
            .unwrap_or_default();
        assert!(
            name.starts_with("\"#direct3d_11::VideoDecoder@"),
            "{released:?}"
        );
        assert_eq!(
            released,
            [format!(
                "ID3D11VideoContext::ReleaseDecoderBuffer(decoder={name}, type_=VideoDecoderBufferType({BITSTREAM}))"
            )]
        );
        decoders.push(name);
    }
    assert_ne!(
        decoders[0], decoders[1],
        "two decoders, each named as itself"
    );
    let texture = opened(device, 87, &ids::IID_ID3D11_TEXTURE_2D);
    let surface = queried(
        texture,
        &wcontainers_directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
    );
    for (discard, shown) in [(1, "true"), (0, "false")] {
        let mut dc = 0_usize;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `surface` is a reference the serving glue handed out; the out is ours.
        let status = unsafe { exact_get_dc(surface, discard, &mut dc) };
        assert!(status >= 0, "GetDC: {status:#x}");
        assert_eq!(dc, RECORDER_DC);
        assert_eq!(
            last_call(IDXGI_SURFACE1_GET_DC),
            format!("IDXGISurface1::GetDC(discard={shown})")
        );
    }
    let dirty = [1_i32, 2, 3, 4];
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `surface` is a reference the serving glue handed out; `dirty` holds a RECT's four LONGs, or null.
    let statuses = unsafe {
        [
            exact_release_dc(surface, dirty.as_ptr()),
            exact_release_dc(surface, core::ptr::null()),
        ]
    };
    assert!(statuses.iter().all(|status| *status >= 0), "{statuses:x?}");
    assert_eq!(
        received_since(from, IDXGI_SURFACE1_RELEASE_DC),
        [
            "IDXGISurface1::ReleaseDC(dirty_rect=Some(Rect { left: 1, top: 2, right: 3, bottom: 4 }))",
            "IDXGISurface1::ReleaseDC(dirty_rect=None)"
        ]
    );
}

/// A device and its immediate context made through the serving glue over the recorder: the library, the device and the
/// context.
fn device_and_context() -> (Library, usize, usize) {
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0 && device != 0 && context != 0,
        "a device and its context: {status:#x}"
    );
    (library, device, context)
}

/// OMSetRenderTargetsAndUnorderedAccessViews' page: NumRTVs D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL keeps the render
/// targets and the depth stencil view, ppRenderTargetViews and pDepthStencilView then ignored; NumUAVs
/// D3D11_KEEP_UNORDERED_ACCESS_VIEWS keeps the unordered access views, ppUnorderedAccessViews and pUAVInitialCounts then
/// ignored. Given both, with a depth stencil view and initial counts that are no object and no memory, the call reaches
/// the implementation with every list kept (none, not an empty list, which would unbind); given no render target and a
/// null depth stencil view (pDepthStencilView may be NULL), it does too, with the empty lists that unbind.
#[test]
fn what_a_kept_count_ignores_is_never_read_and_a_null_depth_view_is_none() {
    let _serial = serial();
    const KEEP: u32 = u32::MAX;
    /// An address that is no object of ours and no memory the call may read.
    const NOWHERE: usize = 1 << 6;
    let (_library, device, context) = device_and_context();
    let place = ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS;
    let reached = || wcontainers_direct3d_11_recorder::calls(place).len();
    let before = reached();
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; both counts keep, so the header has the call read no pointer given.
    unsafe {
        exact_set_targets_and_views(
            context,
            KEEP,
            core::ptr::null(),
            NOWHERE,
            0,
            KEEP,
            core::ptr::null(),
            NOWHERE as *const u32,
        )
    };
    assert_eq!(
        reached(),
        before + 1,
        "both counts kept: the call reached the implementation"
    );
    let kept = received_since(from, place);
    assert!(
        kept.len() == 1
            && kept[0].contains("render_target_views=None")
            && kept[0].contains("unordered_access_views=None"),
        "both lists kept, not emptied: {kept:?}"
    );
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; no render target, no depth stencil view, no unordered access view.
    unsafe {
        exact_set_targets_and_views(
            context,
            0,
            core::ptr::null(),
            0,
            0,
            0,
            core::ptr::null(),
            core::ptr::null(),
        )
    };
    assert_eq!(
        reached(),
        before + 2,
        "a null depth stencil view: the call reached the implementation"
    );
    let emptied = received_since(from, place);
    assert!(
        emptied.len() == 1
            && emptied[0].contains("render_target_views=Some([])")
            && emptied[0].contains("unordered_access_views=Some([])"),
        "both lists empty, which unbinds: {emptied:?}"
    );
    released(context);
    released(device);
}

/// IASetVertexBuffers' page: StartSlot plus NumBuffers is at most D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT (32);
/// OMSetRenderTargetsAndUnorderedAccessViews': UAVStartSlot plus NumUAVs at most D3D11_1_UAV_SLOT_COUNT (64). C's calls
/// over the serving glue: a list ending at the last slot reaches the implementation; one starting there, or ending one
/// past it, never does.
#[test]
fn the_serving_glue_passes_lists_to_the_last_slot_and_none_past_it() {
    let _serial = serial();
    let (_library, device, context) = device_and_context();
    let reached = |place: &str| wcontainers_direct3d_11_recorder::calls(place).len();
    let vertex = ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS;
    let (buffers, strides, offsets) = ([0_usize; 2], [16_u32; 2], [0_u32; 2]);
    let before = reached(vertex);
    for (start, count) in [(31, 1), (30, 2), (32, 1), (31, 2)] {
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` is the serving glue's; each array holds two elements, at least `count`; a null buffer unbinds.
        unsafe {
            exact_set_vertex_buffers(
                context,
                start,
                count,
                buffers.as_ptr(),
                strides.as_ptr(),
                offsets.as_ptr(),
            )
        };
    }
    assert_eq!(
        reached(vertex),
        before + 2,
        "slots to 31 reach the implementation, slot 32 and past never"
    );
    let targets = ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS;
    let (views, counts) = ([0_usize; 2], [u32::MAX; 2]);
    let before = reached(targets);
    for (start, count) in [(63, 1), (62, 2), (64, 1), (63, 2)] {
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` is the serving glue's; no render target and no depth view; `views` and `counts` hold two
        // elements, at least `count`; a null view unbinds.
        unsafe {
            exact_set_targets_and_views(
                context,
                0,
                core::ptr::null(),
                0,
                start,
                count,
                views.as_ptr(),
                counts.as_ptr(),
            )
        };
    }
    assert_eq!(
        reached(targets),
        before + 2,
        "unordered access slots to 63 reach the implementation, slot 64 and past never"
    );
    released(context);
    released(device);
}

/// ID3D11Device::GetPrivateData and CheckCounter, which the serving glue refuses by its form (their trait methods are not
/// glued): each C call answers E_NOTIMPL, never reaches the implementation, writes zeros through the outs it has, and is
/// counted once (`refusals_reached`, which the conformance suite reads to show that the calling glue refuses every such
/// call itself).
#[test]
fn a_call_the_serving_glue_refuses_by_its_form_is_counted_once() {
    let _serial = serial();
    let (_library, device, context) = device_and_context();
    let before = wcontainers_direct3d_11_direct::refusals_reached();
    let reached = wcontainers_direct3d_11_recorder::calls(ID3D11_DEVICE_GET_PRIVATE_DATA).len();
    let (guid, mut size, mut data) = ([0x5a_u8; 16], 4_u32, [0_u8; 4]);
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's; `guid` holds 16 bytes, `size` one word, `data` its four bytes.
    let status =
        unsafe { exact_get_private_data(device, guid.as_ptr(), &mut size, data.as_mut_ptr()) };
    assert_eq!(
        (status, wcontainers_direct3d_11_direct::refusals_reached()),
        (
            wcontainers_component_object_model::constants::E_NOTIMPL.0,
            before + 1
        ),
        "refused and counted once"
    );
    assert_eq!(
        wcontainers_direct3d_11_recorder::calls(ID3D11_DEVICE_GET_PRIVATE_DATA).len(),
        reached,
        "never reached the implementation"
    );
    let (desc, mut kind, mut active) = ([0_u32, 0], 0xa5a5_a5a5_u32, 0xa5a5_a5a5_u32);
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's; `desc` holds the description's two words; `kind` and `active` one each.
    let status = unsafe { exact_check_counter(device, desc.as_ptr(), &mut kind, &mut active) };
    assert_eq!(
        (
            status,
            kind,
            active,
            wcontainers_direct3d_11_direct::refusals_reached()
        ),
        (
            wcontainers_component_object_model::constants::E_NOTIMPL.0,
            0,
            0,
            before + 2
        ),
        "refused, its outs zeros, and counted once more"
    );
    released(context);
    released(device);
}

/// OMSetBlendState's page: BlendFactor may be NULL ("the runtime uses ... { 1, 1, 1, 1 }"); the call reaches the
/// implementation with no blend factor, and with one given, that one.
#[test]
fn a_null_blend_factor_reaches_the_implementation_as_none() {
    let _serial = serial();
    let (_library, device, context) = device_and_context();
    let place = ID3D11_DEVICE_CONTEXT_OM_SET_BLEND_STATE;
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; no blend state and no blend factor, which the header lets C pass.
    unsafe {
        exact_set_blend(context, 0, core::ptr::null(), u32::MAX)
    };
    let factor = [0.25_f32, 0.5, 0.75, 1.0];
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above, the blend factor four floats of ours.
    unsafe {
        exact_set_blend(context, 0, factor.as_ptr(), u32::MAX)
    };
    let received = received_since(from, place);
    assert_eq!(
        received.len(),
        2,
        "both calls reached the implementation: {received:?}"
    );
    assert!(received[0].contains("blend_factor=None"), "{received:?}");
    assert!(
        received[1].contains("blend_factor=Some([0.25, 0.5, 0.75, 1.0])"),
        "{received:?}"
    );
    released(context);
    released(device);
}

/// A getter of objects writes, for each element the implementation answers none, null (COM: no object), for each slot
/// past a shorter list it answers, null (src/glue_write.rs: exactly the room C gave, the rest null), and through a null
/// array nothing, the implementation's objects given back (ID3D11DeviceContext::VSGetConstantBuffers, slot 72).
#[test]
fn a_getter_of_objects_writes_null_for_none_and_nothing_through_null() {
    let _serial = serial();
    const VS_GET_CONSTANT_BUFFERS: u32 = 72;
    let (_library, device, context) = device_and_context();
    let mut out = [usize::from_ne_bytes([0xa5; size_of::<usize>()]); 2];
    let answering = AnsweringNone::on();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; `out` holds the two pointers asked for.
    unsafe {
        exact_get_objects(context, VS_GET_CONSTANT_BUFFERS, 0, 2, out.as_mut_ptr())
    };
    drop(answering);
    assert_eq!(out, [0, 0], "both answered none");
    let mut short = [usize::from_ne_bytes([0xa5; size_of::<usize>()]); 2];
    wcontainers_direct3d_11_recorder::answer_one_short(true);
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above, `short` holding the two pointers asked for.
    unsafe {
        exact_get_objects(context, VS_GET_CONSTANT_BUFFERS, 0, 2, short.as_mut_ptr())
    };
    wcontainers_direct3d_11_recorder::answer_one_short(false);
    assert!(
        short[0] != 0 && short[0] != usize::from_ne_bytes([0xa5; size_of::<usize>()]),
        "the one answered: {short:?}"
    );
    assert_eq!(short[1], 0, "the slot past the list answered is null");
    released(short[0]);
    let live = wcontainers_direct3d_11_recorder::live();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above, now through a null array, which the header lets C pass.
    unsafe {
        exact_get_objects(
            context,
            VS_GET_CONSTANT_BUFFERS,
            0,
            2,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(
        wcontainers_direct3d_11_recorder::live(),
        live,
        "through a null array every object the implementation answered is given back"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above.
    unsafe {
        exact_get_objects(context, VS_GET_CONSTANT_BUFFERS, 0, 2, out.as_mut_ptr())
    };
    assert!(
        out.iter()
            .all(|object| *object != 0
                && *object != usize::from_ne_bytes([0xa5; size_of::<usize>()])),
        "both answered an object: {out:?}"
    );
    for object in out {
        released(object);
    }
    released(context);
    released(device);
}

/// RSGetViewports' page: with pViewports NULL, *pNumViewports is set to the number of viewports bound, whatever it held
/// (here all ones, past the glue's limit on a room, which a null array never asks); with an array of *pNumViewports, that
/// many are written and *pNumViewports is the number written (here the implementation's five cut to the room of two, and
/// its five whole in a room of eight, whose three elements past them read zero: src/glue_write.rs's rule for a list out,
/// exactly the room C gave, a shorter list ending in zeros).
#[test]
fn a_list_asked_how_many_of_answers_its_length_through_null_and_the_number_written_otherwise() {
    let _serial = serial();
    /// D3D11_VIEWPORT's bytes: six floats.
    const VIEWPORT: usize = 6 * size_of::<f32>();
    let (_library, device, context) = device_and_context();
    // pNumViewports is `_Inout_` (d3d11.h): a null one is refused before the implementation sees the call.
    let before =
        wcontainers_direct3d_11_recorder::calls(ID3D11_DEVICE_CONTEXT_RS_GET_VIEWPORTS).len();
    let mut ignored = [0xa5_u8; VIEWPORT];
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; a null count, which the glue must refuse, and an array of one viewport.
    unsafe {
        exact_get_viewports(context, core::ptr::null_mut(), ignored.as_mut_ptr())
    };
    assert_eq!(
        wcontainers_direct3d_11_recorder::calls(ID3D11_DEVICE_CONTEXT_RS_GET_VIEWPORTS).len(),
        before,
        "a null count never reached the implementation"
    );
    assert_eq!(
        ignored, [0xa5_u8; VIEWPORT],
        "nothing written through the array"
    );
    wcontainers_direct3d_11_recorder::answer_lists_of(Some(5));
    let mut asked = u32::MAX;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; no array, which the header lets C pass.
    unsafe {
        exact_get_viewports(context, &mut asked, core::ptr::null_mut())
    };
    let through_null = asked;
    let mut room = [0xa5_u8; 2 * VIEWPORT];
    asked = 2;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above, `room` holding two viewports.
    unsafe {
        exact_get_viewports(context, &mut asked, room.as_mut_ptr())
    };
    let cut = asked;
    let mut wide = [0xa5_u8; 8 * VIEWPORT];
    asked = 8;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above, `wide` holding eight viewports.
    unsafe {
        exact_get_viewports(context, &mut asked, wide.as_mut_ptr())
    };
    wcontainers_direct3d_11_recorder::answer_lists_of(None);
    assert_eq!(
        (through_null, cut, asked),
        (5, 2, 5),
        "through null, in a room of two, in a room of eight"
    );
    assert!(
        wide[5 * VIEWPORT..].iter().all(|byte| *byte == 0),
        "the room past the five answered reads zero: {:?}",
        &wide[5 * VIEWPORT..]
    );
    released(context);
    released(device);
}

/// RSSetViewports' pViewports is `_In_reads_opt_(NumViewports)` (d3d11.h): an optional array, which C may pass as null.
/// A null array is no viewport, whatever the count: the call reaches the implementation with an empty list, never
/// reading the null; an array of two reaches it with those two.
#[test]
fn a_null_optional_array_reaches_the_implementation_as_no_element_whatever_its_count() {
    let _serial = serial();
    /// D3D11_VIEWPORT's bytes: six floats.
    const VIEWPORT: usize = 6 * size_of::<f32>();
    let (_library, device, context) = device_and_context();
    let place = ID3D11_DEVICE_CONTEXT_RS_SET_VIEWPORTS;
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; a null array, which the header lets C pass.
    unsafe {
        exact_set_viewports(context, 3, core::ptr::null())
    };
    let viewports: Vec<u8> = [
        1.0_f32, 2.0, 3.0, 4.0, 0.0, 1.0, 5.0, 6.0, 7.0, 8.0, 0.25, 0.75,
    ]
    .iter()
    .flat_map(|value| value.to_le_bytes())
    .collect();
    assert_eq!(viewports.len(), 2 * VIEWPORT, "two viewports");
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above, `viewports` holding two D3D11_VIEWPORTs.
    unsafe {
        exact_set_viewports(context, 2, viewports.as_ptr())
    };
    let received = received_since(from, place);
    assert_eq!(
        received,
        [
            format!("{place}(viewports=[])"),
            format!(
                "{place}(viewports=[Viewport {{ top_left_x: 1.0, top_left_y: 2.0, width: 3.0, height: 4.0, min_depth: 0.0, max_depth: 1.0 }}, Viewport {{ top_left_x: 5.0, top_left_y: 6.0, width: 7.0, height: 8.0, min_depth: 0.25, max_depth: 0.75 }}])"
            ),
        ],
        "a null array of three, then two viewports"
    );
    released(context);
    released(device);
}

/// VSSetConstantBuffers' ppConstantBuffers is `_In_reads_opt_(NumBuffers)` (d3d11.h): a null array is that many null
/// buffers, each slot unbound. The call reaches the implementation with every element none.
#[test]
fn a_null_optional_array_of_objects_reaches_the_implementation_as_that_many_nones() {
    let _serial = serial();
    const VS_SET_CONSTANT_BUFFERS: u32 = 7;
    let (_library, device, context) = device_and_context();
    let place = ID3D11_DEVICE_CONTEXT_VS_SET_CONSTANT_BUFFERS;
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` is the serving glue's; a null array, which the header lets C pass.
    unsafe {
        exact_set_objects(context, VS_SET_CONSTANT_BUFFERS, 1, 2, core::ptr::null())
    };
    assert_eq!(
        received_since(from, place),
        [format!(
            "{place}(start_slot=1, constant_buffers=[\"none\", \"none\"])"
        )],
        "two slots unbound"
    );
    released(context);
    released(device);
}

/// IDXGISwapChain::GetBuffer's riid names the interface the buffer is answered as; asked with none (a null riid) the call
/// is refused with E_INVALIDARG before the implementation sees it, and null is written through ppSurface.
#[test]
fn a_swap_chains_buffer_asked_as_no_interface_is_refused() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut level, mut swap_chain, mut device, mut context) = (0_i32, 0_usize, 0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDeviceAndSwapChain"
    )]
    // SAFETY: the serving glue's export, which takes what d3d11.h declares; the outs are ours.
    let status = unsafe {
        exact_create_device_and_swap_chain(
            library.d_3d11_create_device_and_swap_chain as usize,
            &mut level,
            &mut swap_chain,
            &mut device,
            &mut context,
        )
    };
    assert!(status >= 0 && swap_chain != 0, "a swap chain: {status:#x}");
    let asked = || {
        wcontainers_directx_graphics_infrastructure_recorder::calls(IDXGI_SWAP_CHAIN_GET_BUFFER)
            .len()
            + wcontainers_direct3d_11_recorder::calls(IDXGI_SWAP_CHAIN_GET_BUFFER).len()
    };
    let before = asked();
    let mut out = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `swap_chain` is the serving glue's; a null riid, which the glue must refuse; the out is ours.
    let refused = unsafe { exact_get_buffer(swap_chain, 0, core::ptr::null(), &mut out) };
    assert_eq!(
        (refused, out, asked()),
        (
            wcontainers_component_object_model::constants::E_INVALIDARG.0,
            0,
            before
        ),
        "refused, null written, the implementation never asked"
    );
    for object in [swap_chain, context, device] {
        released(object);
    }
}

/// D3D11CreateDevice and D3D11CreateDeviceAndSwapChain given no levels take "the default array" of D3D11CreateDevice's
/// page (https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-d3d11createdevice): 11_0, 10_1, 10_0, 9_3, 9_2
/// and 9_1. A device the implementation made at one of these crosses, answering that level; one made at any other level
/// d3dcommon.h declares is refused (E_FAIL) and nothing crosses.
#[test]
fn a_device_made_at_a_level_the_defaults_name_crosses_and_one_at_any_other_is_refused() {
    let _serial = serial();
    use wcontainers_direct3d_common::enumerations as levels;
    let defaults = [
        levels::D3D_FEATURE_LEVEL_11_0,
        levels::D3D_FEATURE_LEVEL_10_1,
        levels::D3D_FEATURE_LEVEL_10_0,
        levels::D3D_FEATURE_LEVEL_9_3,
        levels::D3D_FEATURE_LEVEL_9_2,
        levels::D3D_FEATURE_LEVEL_9_1,
    ];
    let others = [
        levels::D3D_FEATURE_LEVEL_1_0_GENERIC,
        levels::D3D_FEATURE_LEVEL_1_0_CORE,
        levels::D3D_FEATURE_LEVEL_11_1,
        levels::D3D_FEATURE_LEVEL_12_0,
        levels::D3D_FEATURE_LEVEL_12_1,
        levels::D3D_FEATURE_LEVEL_12_2,
    ];
    let library = exports(Recorder);
    let made = || {
        wcontainers_direct3d_11_recorder::calls(D3D11_CREATE_DEVICE).len()
            + wcontainers_direct3d_11_recorder::calls(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN).len()
    };
    let devices = || wcontainers_direct3d_11_recorder::calls(D3D11_CREATE_DEVICE).len();
    for (level, crosses) in defaults
        .iter()
        .map(|level| (level, true))
        .chain(others.iter().map(|level| (level, false)))
    {
        wcontainers_direct3d_11_recorder::answer_one_of(Some(level.0));
        let before = devices();
        let (mut answered, mut device, mut context) = (0_i32, 0_usize, 0_usize);
        #[expect(
            unsafe_code,
            reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
        )]
        // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; no levels; the outs are ours.
        let status = unsafe {
            exact_create_device_levels(
                library.d_3d11_create_device as usize,
                0,
                &mut answered,
                &mut device,
                &mut context,
            )
        };
        assert!(
            devices() > before,
            "D3D11CreateDevice reached the implementation at {level:?}"
        );
        let before = made();
        let (mut chain_answered, mut swap_chain, mut chain_device, mut chain_context) =
            (0_i32, 0_usize, 0_usize, 0_usize);
        #[expect(
            unsafe_code,
            reason = "exact.c's caller, given the serving glue's own D3D11CreateDeviceAndSwapChain"
        )]
        // SAFETY: as above, no levels and no swap chain description.
        let chain_status = unsafe {
            exact_create_device_and_swap_chain(
                library.d_3d11_create_device_and_swap_chain as usize,
                &mut chain_answered,
                &mut swap_chain,
                &mut chain_device,
                &mut chain_context,
            )
        };
        wcontainers_direct3d_11_recorder::answer_one_of(None);
        assert!(
            made() > before,
            "D3D11CreateDeviceAndSwapChain reached the implementation at {level:?}"
        );
        if crosses {
            assert_eq!(
                (status, answered),
                (0, level.0),
                "D3D11CreateDevice made at {level:?}"
            );
            assert_eq!(
                (chain_status, chain_answered),
                (0, level.0),
                "D3D11CreateDeviceAndSwapChain made at {level:?}"
            );
            assert!(
                device != 0 && context != 0 && chain_device != 0 && chain_context != 0,
                "the objects crossed at {level:?}"
            );
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: references the serving glue handed out, each released once.
            let _ = unsafe {
                (
                    exact_release(context),
                    exact_release(device),
                    exact_release(chain_context),
                    exact_release(chain_device),
                )
            };
            if swap_chain != 0 {
                released(swap_chain);
            }
        } else {
            let refused = wcontainers_component_object_model::constants::E_FAIL.0;
            assert_eq!(
                (status, chain_status),
                (refused, refused),
                "both made at {level:?} refused"
            );
            assert_eq!(
                (device, context, chain_device, chain_context, swap_chain),
                (0, 0, 0, 0, 0),
                "nothing crossed at {level:?}"
            );
        }
    }
}

/// The serving glue's D3D11CreateDevice refuses a list of 17 levels as E_INVALIDARG before the implementation sees it,
/// and passes 16 (d3dcommon.h declares 16 levels at most: src/api.rs); asked none, it refuses a level the defaults leave
/// out (d3d11.h's defaults are 11_0 to 9_1; the hostile implementation answers 11_1 to an empty list) as E_FAIL, and
/// nothing crosses.
#[test]
fn the_serving_glue_bounds_the_levels_and_checks_the_level_made_against_the_defaults() {
    let _serial = serial();
    let library = exports(Recorder);
    let made = || wcontainers_direct3d_11_recorder::calls(D3D11_CREATE_DEVICE).len();
    let before = made();
    for (count, wanted, reached) in [
        (
            17,
            wcontainers_component_object_model::constants::E_INVALIDARG.0,
            before,
        ),
        (16, 0, before + 1),
    ] {
        let (mut level, mut device, mut context) = (0_i32, 0_usize, 0_usize);
        #[expect(
            unsafe_code,
            reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
        )]
        // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the outs are ours.
        let status = unsafe {
            exact_create_device_levels(
                library.d_3d11_create_device as usize,
                count,
                &mut level,
                &mut device,
                &mut context,
            )
        };
        assert_eq!((status, made()), (wanted, reached), "{count} levels");
        if status >= 0 {
            assert_eq!(level, LEVELS[0].0, "the level asked");
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: references the serving glue handed out, each released once.
            let _ = unsafe { (exact_release(context), exact_release(device)) };
        }
    }
    wcontainers_direct3d_11_hostile::plan(None);
    let hostile = exports(wcontainers_direct3d_11_hostile::HostileLibrary);
    let mut answered = Vec::new();
    for _ in 0..2 {
        let (mut level, mut device, mut context) = (0_i32, 0_usize, 0_usize);
        #[expect(
            unsafe_code,
            reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
        )]
        // SAFETY: as above, over the hostile implementation.
        let status = unsafe {
            exact_create_device_levels(
                hostile.d_3d11_create_device as usize,
                0,
                &mut level,
                &mut device,
                &mut context,
            )
        };
        answered.push((
            status,
            if status >= 0 { level } else { 0 },
            device != 0 && context != 0,
        ));
        if status >= 0 {
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: references the serving glue handed out, each released once.
            let _ = unsafe { (exact_release(context), exact_release(device)) };
        }
    }
    answered.sort_unstable();
    // The hostile implementation answers 11_0 and 11_1 in turn: 11_1 is refused and nothing crosses; 11_0 crosses.
    assert_eq!(
        answered,
        [
            (
                wcontainers_component_object_model::constants::E_FAIL.0,
                0,
                false
            ),
            (0, LEVELS[0].0, true)
        ]
    );
    // Every `Drop` of the hostile implementation's objects panics: the device and the immediate context of the refused
    // 11_1 drop one at a time, each caught (were the second dropped while the first one's panic unwinds, the process
    // would abort), the call answers E_FAIL, and every object made dies.
    let live = wcontainers_direct3d_11_hostile::live();
    wcontainers_direct3d_11_hostile::plan(Some(wcontainers_direct3d_11_hostile::Lie {
        site: wcontainers_direct3d_11_hostile::Site::Drop,
        way: wcontainers_direct3d_11_hostile::Way::Panic,
        when: wcontainers_direct3d_11_hostile::When::Every(1),
    }));
    let mut statuses = Vec::new();
    for _ in 0..2 {
        let (mut level, mut device, mut context) = (0_i32, 0_usize, 0_usize);
        #[expect(
            unsafe_code,
            reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
        )]
        // SAFETY: as above, over the hostile implementation.
        let status = unsafe {
            exact_create_device_levels(
                hostile.d_3d11_create_device as usize,
                0,
                &mut level,
                &mut device,
                &mut context,
            )
        };
        statuses.push(status);
        if status >= 0 {
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: references the serving glue handed out, each released once.
            let _ = unsafe { (exact_release(context), exact_release(device)) };
        }
    }
    let mut with_swap_chain = Vec::new();
    for _ in 0..2 {
        let (mut level, mut swap_chain, mut device, mut context) =
            (0_i32, 0_usize, 0_usize, 0_usize);
        #[expect(
            unsafe_code,
            reason = "exact.c's caller, given the serving glue's own D3D11CreateDeviceAndSwapChain"
        )]
        // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the outs are ours.
        let status = unsafe {
            exact_create_device_and_swap_chain(
                hostile.d_3d11_create_device_and_swap_chain as usize,
                &mut level,
                &mut swap_chain,
                &mut device,
                &mut context,
            )
        };
        with_swap_chain.push(status);
        if status >= 0 {
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: references the serving glue handed out, each released once (none through a null pointer).
            let _ = unsafe { (exact_release(context), exact_release(device)) };
            if swap_chain != 0 {
                #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
                // SAFETY: as above.
                let _ = unsafe { exact_release(swap_chain) };
            }
        }
    }
    wcontainers_direct3d_11_hostile::plan(None);
    statuses.sort_unstable();
    with_swap_chain.sort_unstable();
    assert_eq!(
        statuses,
        [wcontainers_component_object_model::constants::E_FAIL.0, 0],
        "11_1 refused, 11_0 made, with every drop panicking"
    );
    assert_eq!(
        with_swap_chain,
        [wcontainers_component_object_model::constants::E_FAIL.0, 0],
        "and with a swap chain"
    );
    assert_eq!(
        wcontainers_direct3d_11_hostile::live(),
        live,
        "every object made died"
    );
}

/// A system that answers S_OK to Map with a null pData lends nothing (d3d11.h: pData is the memory lent): the calling
/// glue answers E_FAIL, views nothing, and gives the mapping back by its own Unmap.
#[test]
fn a_null_mapping_the_system_answers_is_refused() {
    let _serial = serial();
    let (device, context) = stand_in();
    expect_lengths(&[]);
    let made = make(&device, Resource::Buffer(256), &[]).expect("a buffer");
    #[expect(unsafe_code, reason = "exact.c's stand-in, told what Map lends next")]
    // SAFETY: plain numbers.
    unsafe {
        (
            exact_system_map_with(256, 256, 256),
            exact_system_map_null(1),
        )
    };
    let before = seen();
    let mapped = context.map(made.as_ref(), 0, Map(READ_WRITE), 0);
    #[expect(unsafe_code, reason = "exact.c's stand-in, told what Map lends next")]
    // SAFETY: a plain number.
    unsafe {
        exact_system_map_null(0)
    };
    let after = seen();
    assert_eq!(
        mapped.err(),
        Some(wcontainers_component_object_model::constants::E_FAIL)
    );
    assert_eq!(
        (after[2], after[3]),
        (before[2] + 1, before[3] + 1),
        "mapped once, and unmapped by the glue"
    );
}

/// More of the calls the calling glue never makes or pins (src/api.rs), made by C on our implementation through the
/// serving glue, each reaching the recorder as C passed it: DiscardResource names the buffer CopyResource names;
/// DiscardView1 names the view ClearRenderTargetView names and passes its rectangle; CopySubresourceRegion1 passes
/// D3D11_COPY_DISCARD (2), which the calling glue pins; SetMultithreadProtected passes FALSE and TRUE, which the calling
/// glue answers itself; CreateDeviceContextState passes D3D11_1_CREATE_DEVICE_CONTEXT_STATE_SINGLETHREADED (1), which the
/// calling glue pins.
#[test]
fn the_serving_glue_passes_what_the_calling_glue_never_asks_or_pins() {
    let _serial = serial();
    let library = exports(Recorder);
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0,
        "a device through the serving glue: {status:#x}"
    );
    let context1 = queried(context, &ids::IID_ID3D11_DEVICE_CONTEXT1);
    let buffers = [
        opened(device, 91, &ids::IID_ID3D11_BUFFER),
        opened(device, 92, &ids::IID_ID3D11_BUFFER),
    ];
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context1` and both buffers are references the serving glue handed out.
    unsafe {
        exact_copy_resource(context1, buffers[0], buffers[1])
    };
    let copied = received_since(from, ID3D11_DEVICE_CONTEXT_COPY_RESOURCE);
    let first = copied
        .first()
        .map(|line| between(line, "dst_resource=", ", src_resource=").to_string())
        .unwrap_or_default();
    let second = copied
        .first()
        .map(|line| between(line, ", src_resource=", ")").to_string())
        .unwrap_or_default();
    assert!(
        first.contains("Buffer@") && second.contains("Buffer@") && first != second,
        "{copied:?}"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above.
    unsafe {
        (
            exact_discard_resource(context1, buffers[0]),
            exact_discard_resource(context1, buffers[1]),
        )
    };
    assert_eq!(
        received_since(from, ID3D11_DEVICE_CONTEXT1_DISCARD_RESOURCE),
        [
            format!("ID3D11DeviceContext1::DiscardResource(resource={first})"),
            format!("ID3D11DeviceContext1::DiscardResource(resource={second})")
        ]
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: as above.
    unsafe {
        exact_copy_region1(context1, buffers[0], buffers[1], 2)
    };
    let regions = received_since(from, ID3D11_DEVICE_CONTEXT1_COPY_SUBRESOURCE_REGION1);
    assert!(
        regions.len() == 1
            && regions[0].starts_with(&format!(
                "ID3D11DeviceContext1::CopySubresourceRegion1(dst_resource={first}, "
            ))
            && regions[0].ends_with(", copy_flags=2)"),
        "{regions:?}"
    );
    let view = opened(device, 93, &ids::IID_ID3D11_RENDER_TARGET_VIEW);
    let rect = [5_i32, 6, 7, 8];
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context1` and `view` are references the serving glue handed out; `rect` holds one RECT's four LONGs.
    unsafe {
        (
            exact_clear_render_target_view(context1, view),
            exact_discard_view1(context1, view, rect.as_ptr(), 1),
        )
    };
    let cleared = received_since(from, ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW);
    let name = cleared
        .first()
        .map(|line| between(line, "render_target_view=", ", color_rgba=").to_string())
        .unwrap_or_default();
    assert!(name.contains("RenderTargetView@"), "{cleared:?}");
    assert_eq!(
        received_since(from, ID3D11_DEVICE_CONTEXT1_DISCARD_VIEW1),
        [format!(
            "ID3D11DeviceContext1::DiscardView1(resource_view={name}, rects=[Rect {{ left: 5, top: 6, right: 7, bottom: 8 }}])"
        )]
    );
    let multithread = queried(context, &ids::IID_ID3D11_MULTITHREAD);
    for (protect, shown) in [(0, "false"), (1, "true")] {
        let from = wcontainers_direct3d_11_recorder::arguments_logged();
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `multithread` is a reference the serving glue handed out.
        let _ = unsafe { exact_set_protected(multithread, protect) };
        assert_eq!(
            received_since(from, ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED),
            [format!(
                "ID3D11Multithread::SetMultithreadProtected(b_mt_protect={shown})"
            )]
        );
    }
    let device1 = queried(device, &ids::IID_ID3D11_DEVICE1);
    let iid = id_bytes(&[ids::IID_ID3D11_DEVICE]);
    let mut state = 0_usize;
    let from = wcontainers_direct3d_11_recorder::arguments_logged();
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device1` is a reference the serving glue handed out; `iid` holds 16 bytes; the out is ours.
    let status = unsafe { exact_context_state(device1, 1, iid.as_ptr(), &mut state) };
    let states = received_since(from, ID3D11_DEVICE1_CREATE_DEVICE_CONTEXT_STATE);
    assert!(states.len() == 1 && states[0].starts_with("ID3D11Device1::CreateDeviceContextState(flags=1, feature_levels=[FeatureLevel(45056)], sdk_version=7, "), "{status:#x} {states:?}");
}

/// IASetVertexBuffers's slots end at 32 (d3d11.h: D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT): over the stand-in system
/// (which counts each call of a slot it does not serve), the calling glue passes one buffer at slot 31 to the system and
/// refuses one at slot 32 before the system sees it. (Through both glues the serving glue's own bound would hide the
/// calling glue's.)
#[test]
fn a_vertex_buffer_past_the_last_slot_never_reaches_the_system() {
    let _serial = serial();
    let (device, context) = stand_in();
    expect_lengths(&[]);
    let Some(Made::Buffer(buffer)) = make(&device, Resource::Buffer(256), &[]) else {
        panic!("a buffer")
    };
    let before = seen()[4];
    context.ia_set_vertex_buffers(31, &[Some(&buffer)], &[16], &[0]);
    assert_eq!(
        seen()[4],
        before + 1,
        "slot 31, the last, reaches the system"
    );
    context.ia_set_vertex_buffers(32, &[Some(&buffer)], &[16], &[0]);
    assert_eq!(seen()[4], before + 1, "slot 32 is past the last");
}

/// A subresource the system lent stays lent until its Unmap: over the stand-in (which, mapped again before the Unmap,
/// lends a new block and frees the first, so that a view of the first would cover freed memory), the calling glue
/// refuses a second Map of the buffer's subresource 0 before the system sees it, and the first view still holds what was
/// written through it; after the Unmap the subresource maps again. (Through both glues the serving glue's own guard would
/// hide the calling glue's.)
#[test]
fn a_subresource_mapped_twice_never_reaches_the_system() {
    let _serial = serial();
    let (device, context) = stand_in();
    expect_lengths(&[]);
    let made = make(&device, Resource::Buffer(256), &[]).expect("a buffer");
    let view = reference_mapped(Resource::Buffer(256), 0, 256, 256).expect("a buffer's view");
    #[expect(unsafe_code, reason = "exact.c's stand-in, told what Map lends next")]
    // SAFETY: plain numbers.
    unsafe {
        exact_system_map_with(256, 256, u64::try_from(view).unwrap_or(0))
    };
    let before = seen();
    let mut first = context
        .map(made.as_ref(), 0, Map(READ_WRITE), 0)
        .expect("the first Map");
    first.data.write(&mut MemoryWriter::new(), &vec![7; view]);
    let second = context.map(made.as_ref(), 0, Map(READ_WRITE), 0);
    assert_eq!(
        second.err(),
        Some(wcontainers_component_object_model::constants::E_INVALIDARG),
        "a second Map is refused"
    );
    assert_eq!(
        seen()[2],
        before[2] + 1,
        "the second Map never reached the system"
    );
    let mut read = vec![0_u8; view];
    first.data.read(&mut MemoryWriter::new(), &mut read);
    assert_eq!(
        read,
        vec![7; view],
        "the first view still holds what was written through it"
    );
    drop(first);
    context.unmap(made.as_ref(), 0);
    let again = context
        .map(made.as_ref(), 0, Map(READ_WRITE), 0)
        .expect("mapped again after the Unmap");
    drop(again);
    context.unmap(made.as_ref(), 0);
    let after = seen();
    assert_eq!(
        (after[2], after[3]),
        (before[2] + 2, before[3] + 2),
        "two Maps, each unmapped"
    );
}

/// The serving glue's own device, immediate context and a staging buffer of 256 bytes (no initial data), made by C.
fn served_buffer(library: &Library) -> (usize, usize, usize) {
    let (mut device, mut context) = (0_usize, 0_usize);
    #[expect(
        unsafe_code,
        reason = "exact.c's caller, given the serving glue's own D3D11CreateDevice"
    )]
    // SAFETY: `create` is the serving glue's export, which takes what d3d11.h declares; the two outs are ours.
    let status = unsafe {
        exact_create_device(
            library.d_3d11_create_device as usize,
            &mut device,
            &mut context,
        )
    };
    assert!(
        status >= 0 && device != 0 && context != 0,
        "a device through the serving glue: {status:#x}"
    );
    let (kind, desc) = described(Resource::Buffer(256));
    let mut buffer = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; `desc` holds the description's bytes; no initial data (`count` 0).
    let status = unsafe {
        exact_create(
            device,
            kind,
            desc.as_ptr(),
            0,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            &mut buffer,
        )
    };
    assert!(
        status >= 0 && buffer != 0,
        "a buffer through the serving glue: {status:#x}"
    );
    (device, context, buffer)
}

/// How many calls of `place` the recorder behind the serving glue received.
fn received(place: &str) -> usize {
    wcontainers_direct3d_11_recorder::calls(place).len()
}

/// E_INVALIDARG as C reads an HRESULT.
const E_INVALIDARG: i32 = wcontainers_component_object_model::constants::E_INVALIDARG.0;

/// A C program maps a subresource twice, and unmaps one never mapped and one already unmapped, through the serving glue
/// over the recorder. The second Map is refused with E_INVALIDARG, writes a null pointer and never reaches the
/// implementation; the first lending stays: what C wrote through it is written back at the one Unmap, which reaches the
/// implementation once. An Unmap with nothing lent (before any Map, and again after the Unmap) never reaches it. After
/// its Unmap the subresource maps again.
#[test]
fn the_serving_glue_lends_a_subresource_once_and_ends_only_what_it_lent() {
    const WRITE: i32 = 2;
    const FIRST: u8 = 0x6b;
    const WRITTEN: usize = 64;
    let _serial = serial();
    let library = exports(Recorder);
    let (device, context, buffer) = served_buffer(&library);
    let (maps, unmaps) = (
        received(ID3D11_DEVICE_CONTEXT_MAP),
        received(ID3D11_DEVICE_CONTEXT_UNMAP),
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's.
    unsafe {
        exact_unmap(context, buffer, 0)
    };
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_UNMAP),
        unmaps,
        "an Unmap of a subresource never mapped never reaches the implementation"
    );
    let mut first = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's; C writes 64 bytes of the 256 or more the glue lends.
    let status = unsafe {
        exact_map_held(
            context,
            buffer,
            0,
            WRITE,
            FIRST,
            u64::try_from(WRITTEN).unwrap_or(0),
            &mut first,
        )
    };
    assert!(status == 0 && first != 0, "the first Map: {status:#x}");
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_MAP),
        maps + 1,
        "the first Map reaches the implementation"
    );
    let mut second = 1_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's; C writes nothing through a refused Map.
    let status = unsafe { exact_map_held(context, buffer, 0, WRITE, 0, 0, &mut second) };
    assert_eq!(
        (status, second),
        (E_INVALIDARG, 0),
        "a second Map of a mapped subresource is refused with a null pointer"
    );
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_MAP),
        maps + 1,
        "the second Map never reaches the implementation"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's.
    unsafe {
        exact_unmap(context, buffer, 0)
    };
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_UNMAP),
        unmaps + 1,
        "the Unmap of the lending reaches the implementation once"
    );
    let lent = wcontainers_direct3d_11_recorder::RecordedBytes::last_lent()
        .expect("the bytes the first Map lent");
    assert_eq!(
        lent.get(..WRITTEN),
        Some(&[FIRST; WRITTEN][..]),
        "what C wrote through the first lending is written back at its Unmap"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's.
    unsafe {
        exact_unmap(context, buffer, 0)
    };
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_UNMAP),
        unmaps + 1,
        "a second Unmap never reaches the implementation"
    );
    let mut again = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's; C writes nothing.
    let status = unsafe { exact_map_held(context, buffer, 0, WRITE, 0, 0, &mut again) };
    assert!(
        status == 0 && again != 0,
        "mapped again after its Unmap: {status:#x}"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `context` and `buffer` are the serving glue's.
    unsafe {
        exact_unmap(context, buffer, 0)
    };
    assert_eq!(
        (
            received(ID3D11_DEVICE_CONTEXT_MAP),
            received(ID3D11_DEVICE_CONTEXT_UNMAP)
        ),
        (maps + 2, unmaps + 2),
        "two Maps, each unmapped once"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe {
        (
            exact_release(buffer),
            exact_release(context),
            exact_release(device),
        )
    };
}

/// What AddRef and then Release answer of `object`, called through its own table as itself.
#[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
fn counts_of(object: usize) -> (u32, u32) {
    // SAFETY: `object` is a reference the serving glue handed out: one reference added, then given back.
    unsafe {
        (
            exact_add_ref_as(object, object),
            exact_release_as(object, object),
        )
    }
}

/// A C program passes an address 1 to 7 bytes inside one of our objects, in place of the object, to the serving glue:
/// as `this` of IUnknown's three entries and of Map (through the object's own table), and as Map's resource. Each is
/// refused as no object of ours: QueryInterface answers a failure and a null pointer, AddRef and Release 0, Map a failure,
/// a null pointer and no call of the implementation; the objects' counts are unchanged.
#[test]
fn an_address_inside_one_of_our_objects_is_refused_at_every_entry() {
    const WRITE: i32 = 2;
    let _serial = serial();
    let library = exports(Recorder);
    let (device, context, buffer) = served_buffer(&library);
    let iid = id_bytes(&[IID_IUNKNOWN]);
    let maps = received(ID3D11_DEVICE_CONTEXT_MAP);
    let counts = || [device, context, buffer].map(counts_of);
    let before = counts();
    assert!(
        before
            .iter()
            .all(|(added, left)| *added == left + 1 && *left > 0),
        "AddRef and Release at the objects' own addresses: {before:?}"
    );
    for inside in 1..size_of::<usize>() {
        for object in [device, context, buffer] {
            let mut out = 1_usize;
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: `object` is the serving glue's, whose table C calls with another address as `this`; `iid` holds 16 bytes.
            let status = unsafe { exact_query_as(object, object + inside, iid.as_ptr(), &mut out) };
            assert!(
                status < 0 && out == 0,
                "QueryInterface of {inside} bytes inside an object: {status:#x}, {out:#x}"
            );
            #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
            // SAFETY: as above.
            let counts = unsafe {
                (
                    exact_add_ref_as(object, object + inside),
                    exact_release_as(object, object + inside),
                )
            };
            assert_eq!(
                counts,
                (0, 0),
                "AddRef and Release of {inside} bytes inside an object"
            );
        }
        let mut data = 1_usize;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` is the serving glue's, whose table C calls with another address as `this`.
        let status =
            unsafe { exact_map_as(context, context + inside, buffer, 0, WRITE, &mut data) };
        assert!(
            status < 0 && data == 0,
            "Map with `this` {inside} bytes inside the context: {status:#x}"
        );
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: as above, with the context itself as `this` and an address inside the buffer as the resource.
        let status =
            unsafe { exact_map_as(context, context, buffer + inside, 0, WRITE, &mut data) };
        assert_eq!(
            (status, data),
            (E_INVALIDARG, 0),
            "Map of {inside} bytes inside the buffer"
        );
    }
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_MAP),
        maps,
        "no Map reached the implementation"
    );
    assert_eq!(
        counts(),
        before,
        "the objects' counts are unchanged by the refused calls"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe {
        (
            exact_release(buffer),
            exact_release(context),
            exact_release(device),
        )
    };
}

/// Each subresource is lent on its own: over a staging 2D texture of two mip levels made by C through the serving glue,
/// with subresource 0 mapped, an Unmap of subresource 1 never reaches the implementation and leaves subresource 0 lent
/// (a second Map of it is refused); subresource 1 maps (it is not busy) and unmaps; then subresource 0's one Unmap
/// reaches the implementation.
#[test]
fn each_subresource_is_lent_and_ended_on_its_own() {
    const WRITE: i32 = 2;
    let _serial = serial();
    let library = exports(Recorder);
    let (device, context, buffer) = served_buffer(&library);
    let (kind, desc) = described(Resource::Texture2D {
        width: 9,
        height: 5,
        mips: 2,
        array: 1,
        format: 28,
    });
    let mut texture = 0_usize;
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: `device` is the serving glue's device; `desc` holds the description's bytes; no initial data (`count` 0).
    let status = unsafe {
        exact_create(
            device,
            kind,
            desc.as_ptr(),
            0,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            &mut texture,
        )
    };
    assert!(
        status >= 0 && texture != 0,
        "a texture through the serving glue: {status:#x}"
    );
    let map = |subresource: u32| {
        let mut data = 1_usize;
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` and `texture` are the serving glue's; C writes nothing.
        let status =
            unsafe { exact_map_held(context, texture, subresource, WRITE, 0, 0, &mut data) };
        (status, data != 0)
    };
    let unmap = |subresource: u32| {
        #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
        // SAFETY: `context` and `texture` are the serving glue's.
        unsafe {
            exact_unmap(context, texture, subresource)
        };
    };
    let (maps, unmaps) = (
        received(ID3D11_DEVICE_CONTEXT_MAP),
        received(ID3D11_DEVICE_CONTEXT_UNMAP),
    );
    assert_eq!(map(0), (0, true), "subresource 0 maps");
    unmap(1);
    assert_eq!(
        received(ID3D11_DEVICE_CONTEXT_UNMAP),
        unmaps,
        "an Unmap of subresource 1, never mapped, never reaches the implementation"
    );
    assert_eq!(map(0), (E_INVALIDARG, false), "subresource 0 is still lent");
    assert_eq!(map(1), (0, true), "subresource 1 is not busy");
    unmap(1);
    unmap(0);
    assert_eq!(
        (
            received(ID3D11_DEVICE_CONTEXT_MAP),
            received(ID3D11_DEVICE_CONTEXT_UNMAP)
        ),
        (maps + 2, unmaps + 2),
        "two Maps, each unmapped once"
    );
    #[expect(unsafe_code, reason = "exact.c's caller over the serving glue")]
    // SAFETY: references the serving glue handed out, each released once.
    let _ = unsafe {
        (
            exact_release(texture),
            exact_release(buffer),
            exact_release(context),
            exact_release(device),
        )
    };
}

/// IDXGIDevice::CreateSurface through each calling glue that carries it (Direct3D 11's device's face, and DXGI's own device;
/// an array of surfaces out, counted by NumSurfaces): a count at the glue's limit (1 << 16 elements) reaches the system as
/// given; one past it is refused (E_INVALIDARG) before the system is called, which the serving glue's own refusal of it
/// could not show.
#[test]
fn the_calling_glue_passes_a_surface_count_at_its_limit_and_refuses_one_past_it() {
    let _serial = serial();
    let (device, _context) = stand_in();
    let iid =
        id_bytes(&[wcontainers_directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4]);
    #[expect(
        unsafe_code,
        reason = "exact.c's stand-in, told the interface id its IDXGIDevice face answers"
    )]
    // SAFETY: `iid` holds 16 bytes.
    unsafe {
        exact_system_answer_dxgi_device(iid.as_ptr())
    };
    let asked = || {
        let mut out = [0_u64; 2];
        #[expect(unsafe_code, reason = "exact.c's stand-in's count of CreateSurface")]
        // SAFETY: two words.
        unsafe {
            exact_system_surfaces(out.as_mut_ptr())
        };
        out
    };
    let desc = wcontainers_directx_graphics_infrastructure::structures::SurfaceDesc {
        width: 64,
        height: 32,
        format: wcontainers_directx_graphics_infrastructure::enumerations::Format(28),
        sample_desc: wcontainers_directx_graphics_infrastructure::structures::SampleDesc {
            count: 1,
            quality: 0,
        },
    };
    let usage = wcontainers_directx_graphics_infrastructure::enumerations::Usage(0);
    let (not_implemented, refused) = (
        wcontainers_component_object_model::constants::E_NOTIMPL,
        wcontainers_component_object_model::constants::E_INVALIDARG,
    );
    let before = asked();
    let at = wcontainers_directx_graphics_infrastructure::Device::create_surface(
        &device,
        &desc,
        1 << 16,
        usage,
        None,
    );
    assert_eq!(
        at.err(),
        Some(not_implemented),
        "at the limit: the system's own answer"
    );
    assert_eq!(
        asked(),
        [before[0] + 1, 1 << 16],
        "at the limit: the system asked for every surface"
    );
    let past = wcontainers_directx_graphics_infrastructure::Device::create_surface(
        &device,
        &desc,
        (1 << 16) + 1,
        usage,
        None,
    );
    assert_eq!(past.err(), Some(refused), "one past the limit: refused");
    assert_eq!(
        asked(),
        [before[0] + 1, 1 << 16],
        "one past the limit: the system never asked"
    );
    // DXGI's own calling glue, over the stand-in device's IDXGIDevice face.
    let mut face = 0_usize;
    #[expect(
        unsafe_code,
        reason = "exact.c's QueryInterface of the stand-in device"
    )]
    // SAFETY: the stand-in device lives while `device` does; `iid` holds 16 bytes; the out is ours.
    let status = unsafe { exact_query(device.raw().addr(), iid.as_ptr(), &mut face) };
    assert_eq!(status, 0, "the stand-in device answers IDXGIDevice4");
    #[expect(
        unsafe_code,
        reason = "DXGI's calling glue over exact.c's stand-in device's IDXGIDevice face"
    )]
    // SAFETY: `face` is the reference QueryInterface handed out, to an object whose table is laid out as IDXGIDevice's (the
    // stand-in serves CreateSurface at its slot), given up here.
    let dxgi = unsafe {
        wcontainers_directx_graphics_infrastructure_direct::SystemDevice::<
            wcontainers_directx_graphics_infrastructure_direct::SystemDirectXGraphicsInfrastructure,
        >::from_owned(core::ptr::with_exposed_provenance_mut(face))
    }
    .expect("DXGI's device");
    let before = asked();
    let at = wcontainers_directx_graphics_infrastructure::Device::create_surface(
        &dxgi,
        &desc,
        1 << 16,
        usage,
        None,
    );
    assert_eq!(
        at.err(),
        Some(not_implemented),
        "DXGI's glue at the limit: the system's own answer"
    );
    assert_eq!(
        asked(),
        [before[0] + 1, 1 << 16],
        "DXGI's glue at the limit: the system asked for every surface"
    );
    let past = wcontainers_directx_graphics_infrastructure::Device::create_surface(
        &dxgi,
        &desc,
        (1 << 16) + 1,
        usage,
        None,
    );
    assert_eq!(
        past.err(),
        Some(refused),
        "DXGI's glue one past the limit: refused"
    );
    assert_eq!(
        asked(),
        [before[0] + 1, 1 << 16],
        "DXGI's glue one past the limit: the system never asked"
    );
}

/// The lists the system answers how many of first, through the calling glues (Direct3D 11's RSGetViewports and
/// RSGetScissorRects; DXGI's GetDisplayModeList and GetDisplayModeList1): a count at the glue's limit (1 << 16 elements)
/// is given back to the system as the room of the second call, every element of it; one past it, the call ends after the
/// first, the system never asked for the list (which the serving glue's own refusal of that room could not show).
#[test]
fn the_calling_glue_takes_a_list_the_system_counts_up_to_its_limit_and_refuses_one_past_it() {
    let _serial = serial();
    let (_device, context) = stand_in();
    #[expect(
        unsafe_code,
        reason = "DXGI's calling glue over exact.c's stand-in output"
    )]
    // SAFETY: the stand-in's output, one reference handed out and given up here; its table is laid out as IDXGIOutput6's,
    // its two lists served at their slots.
    let output = unsafe {
        wcontainers_directx_graphics_infrastructure_direct::SystemOutput::<
            wcontainers_directx_graphics_infrastructure_direct::SystemDirectXGraphicsInfrastructure,
        >::from_owned(exact_system_output())
    }
    .expect("the stand-in's output");
    let seen = || {
        let mut out = [0_u64; 3];
        #[expect(
            unsafe_code,
            reason = "exact.c's stand-in's count of the lists it was asked"
        )]
        // SAFETY: three words.
        unsafe {
            exact_system_rooms_seen(out.as_mut_ptr())
        };
        out
    };
    let answer = |count: u32| {
        #[expect(
            unsafe_code,
            reason = "exact.c's stand-in, told how many elements each list holds"
        )]
        // SAFETY: a number.
        unsafe {
            exact_system_rooms(count)
        };
    };
    use wcontainers_directx_graphics_infrastructure::{Output as _, Output1 as _};
    let format = wcontainers_directx_graphics_infrastructure::enumerations::Format(28);
    let flags = wcontainers_directx_graphics_infrastructure::enumerations::EnumModes(0);
    let lists: [(&str, &dyn Fn() -> usize); 4] = [
        ("RSGetViewports", &|| context.rs_get_viewports().len()),
        ("RSGetScissorRects", &|| {
            context.rs_get_scissor_rects().len()
        }),
        ("GetDisplayModeList", &|| {
            output
                .get_display_mode_list(format, flags)
                .map_or(usize::MAX, |modes| modes.len())
        }),
        ("GetDisplayModeList1", &|| {
            output
                .get_display_mode_list1(format, flags)
                .map_or(usize::MAX, |modes| modes.len())
        }),
    ];
    for (name, list) in lists {
        answer(1 << 16);
        let before = seen();
        assert_eq!(
            list(),
            0,
            "{name} at the limit: the system's answer of no element"
        );
        assert_eq!(
            seen(),
            [before[0] + 2, before[1] + 1, 1 << 16],
            "{name} at the limit: the room given is every element counted"
        );
        answer((1 << 16) + 1);
        let before = seen();
        let _ = list();
        assert_eq!(
            seen(),
            [before[0] + 1, before[1], before[2]],
            "{name} one past the limit: the list never asked for"
        );
    }
    answer(0);
}
