//! The front through Direct3D 11's generated traits, on the recording back end: `D3D11CreateDevice`'s checks and the
//! device it makes, buffers made, mapped, updated and copied, each answer as Microsoft documents it; every other method
//! refuses; the generated conformance suite drives every method.
//!
//! A refused call is made both ways in: through the traits, and on the front's `Device` directly, as directx/src/com
//! calls it (its COM methods read the program's pointers and call the same `Device` method); each way gives the one
//! answer the API documents.

#[allow(dead_code)]
#[path = "support/record.rs"]
mod record;

use wcontainers_memory_write_logs::memory_writer::MemoryWriter;
use record::Recorder;

use std::cell::Cell;
use std::rc::Rc;

use wcontainers_component_object_model::constants::{E_INVALIDARG, E_NOTIMPL};
use wcontainers_component_object_model::structures::{HResult, Hmodule};
use wcontainers_direct3d_11::constants::D3D11_SDK_VERSION;
use wcontainers_direct3d_11::enumerations::{
    D3D11_RESOURCE_DIMENSION_TEXTURE1D, D3D11_RESOURCE_DIMENSION_TEXTURE2D, D3D11_RESOURCE_DIMENSION_TEXTURE3D,
    D3D11_TEXTURE_LAYOUT_UNDEFINED,
};
use wcontainers_direct3d_11::{Texture1D as _, Texture2D as _, Texture2D1 as _, Texture3D as _, Texture3D1 as _};
use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM;
use wcontainers_direct3d_11::enumerations::{
    CreateDeviceFlag, D3D11_BIND_VERTEX_BUFFER, D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_DEBUG,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_MAP_READ, D3D11_MAP_WRITE,
    D3D11_RESOURCE_DIMENSION_BUFFER, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING, Usage,
};
use wcontainers_direct3d_11::structures::{Box as BoxDesc, BufferDesc, SubresourceData, Texture2DDesc};
use wcontainers_direct3d_11::{Buffer as _, DeviceChild as _, Direct3D11, Resource as _, ResourceRef};
use wcontainers_direct3d_11::{Device as _, DeviceContext as _};
use wcontainers_direct3d_11_served::{Served, ServedBuffer, ServedDevice, ServedDeviceContext, ServedTexture2D};
use wcontainers_direct3d_11_translated::desc::{BufferDesc as FrontDesc, SubresourceData as FrontData, map};
use wcontainers_direct3d_11_translated::object::{Buffer as FrontBuffer, Resource};
use wcontainers_direct3d_11_translated::served::{DeviceAsked, MappedBytes, NO_VIDEO, NOT_HARDWARE, Translated, device_arguments};
use wcontainers_direct3d_11_translated::{Device as Front, Error, warn_once, warned};
use wcontainers_direct3d_common::enumerations::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_SOFTWARE, D3D_DRIVER_TYPE_UNKNOWN, D3D_DRIVER_TYPE_WARP,
    D3D_FEATURE_LEVEL_1_0_CORE, D3D_FEATURE_LEVEL_1_0_GENERIC, D3D_FEATURE_LEVEL_9_1, D3D_FEATURE_LEVEL_9_2,
    D3D_FEATURE_LEVEL_9_3, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0,
    D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_12_0, D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_2, DriverType,
    FeatureLevel,
};
use wcontainers_directx_graphics_infrastructure_interface::structures::SampleDesc;
use wcontainers_directx_graphics_infrastructure_interface::constants::{
    DXGI_ERROR_SDK_COMPONENT_MISSING, DXGI_ERROR_UNSUPPORTED,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_direct3d_11::names::{BUFFER_KIND, D3D11_CREATE_DEVICE, DEPTH_STENCIL_VIEW_KIND, DEVICE_CONTEXT_KIND, DEVICE_KIND, ID3D11_BUFFER_GET_DESC, ID3D11_DEPTH_STENCIL_VIEW_GET_DESC, ID3D11_DEVICE_CHILD_GET_DEVICE, ID3D11_DEVICE_CONTEXT1_SWAP_DEVICE_CONTEXT_STATE, ID3D11_DEVICE_CONTEXT4_SIGNAL, ID3D11_DEVICE_CONTEXT4_WAIT, ID3D11_DEVICE_CONTEXT_BEGIN, ID3D11_DEVICE_CONTEXT_CLEAR_DEPTH_STENCIL_VIEW, ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW, ID3D11_DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT, ID3D11_DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_UINT, ID3D11_DEVICE_CONTEXT_COPY_RESOURCE, ID3D11_DEVICE_CONTEXT_COPY_STRUCTURE_COUNT, ID3D11_DEVICE_CONTEXT_COPY_SUBRESOURCE_REGION, ID3D11_DEVICE_CONTEXT_END, ID3D11_DEVICE_CONTEXT_EXECUTE_COMMAND_LIST, ID3D11_DEVICE_CONTEXT_GENERATE_MIPS, ID3D11_DEVICE_CONTEXT_GET_DATA, ID3D11_DEVICE_CONTEXT_MAP, ID3D11_DEVICE_CONTEXT_OM_GET_BLEND_STATE, ID3D11_DEVICE_CONTEXT_RS_GET_VIEWPORTS, ID3D11_DEVICE_CONTEXT_UNMAP, ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE, ID3D11_DEVICE_CREATE_BUFFER, ID3D11_DEVICE_CREATE_DEPTH_STENCIL_VIEW, ID3D11_DEVICE_CREATE_RENDER_TARGET_VIEW, ID3D11_DEVICE_CREATE_SHADER_RESOURCE_VIEW, ID3D11_DEVICE_CREATE_TEXTURE_1D, ID3D11_DEVICE_CREATE_TEXTURE_2D, ID3D11_DEVICE_CREATE_TEXTURE_3D, ID3D11_DEVICE_CREATE_UNORDERED_ACCESS_VIEW, ID3D11_DEVICE_GET_CREATION_FLAGS, ID3D11_DEVICE_GET_FEATURE_LEVEL, ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT, ID3D11_RENDER_TARGET_VIEW_GET_DESC, ID3D11_RESOURCE_GET_TYPE, ID3D11_SHADER_RESOURCE_VIEW_GET_DESC, ID3D11_TEXTURE_1D_GET_DESC, ID3D11_TEXTURE_2D1_GET_DESC1, ID3D11_TEXTURE_2D_GET_DESC, ID3D11_TEXTURE_3D1_GET_DESC1, ID3D11_TEXTURE_3D_GET_DESC, ID3D11_UNORDERED_ACCESS_VIEW_GET_DESC, ID3D11_VIEW_GET_RESOURCE, RENDER_TARGET_VIEW_KIND, TEXTURE_1D_KIND, TEXTURE_2D_KIND, TEXTURE_3D_KIND};

type Api = Served<Translated<Recorder>>;
type Made = (ServedDevice<Translated<Recorder>>, FeatureLevel, ServedDeviceContext<Translated<Recorder>>);

/// The library over the recording back end.
fn api() -> Api {
    Translated::new(|| Some(Recorder::new(None)))
}

/// A level no Direct3D 11 header names.
const NO_LEVEL: FeatureLevel = FeatureLevel(0x1234);

/// A software rasteriser's module, as a program passes it.
const SOFTWARE: Hmodule = Hmodule(0x1000);

/// The bytes the tests put in a buffer: 0, 1, 2, ...
fn counting(length: u32) -> Vec<u8> {
    (0..length).map(|at| at as u8).collect()
}

/// `D3D11CreateDevice` on the hardware driver, with no adapter.
fn create(api: &Api, flags: CreateDeviceFlag, levels: &[FeatureLevel]) -> Result<Made, HResult> {
    api.create_device(None, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), flags, levels, D3D11_SDK_VERSION)
}

fn at_11_0() -> Made {
    create(&api(), CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device at 11_0")
}

/// A buffer of `length` bytes of `usage`, the CPU's access `access`.
fn desc(length: u32, usage: Usage, access: u32) -> BufferDesc {
    BufferDesc {
        byte_width: length,
        usage,
        bind_flags: if usage == D3D11_USAGE_STAGING { 0 } else { D3D11_BIND_VERTEX_BUFFER.0.cast_unsigned() },
        cpu_access_flags: access,
        misc_flags: 0,
        structure_byte_stride: 0,
    }
}

fn staging(length: u32) -> BufferDesc {
    desc(length, D3D11_USAGE_STAGING, (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned())
}

fn initial(bytes: Vec<u8>) -> SubresourceData {
    SubresourceData { sys_mem: bytes, sys_mem_pitch: 0, sys_mem_slice_pitch: 0 }
}

/// What a buffer holds, read through a Map for reading and its Unmap.
fn read(context: &ServedDeviceContext<Translated<Recorder>>, buffer: &ServedBuffer<Translated<Recorder>>) -> Vec<u8> {
    let mapped = context.map(ResourceRef::Buffer(buffer), 0, D3D11_MAP_READ, 0).expect("a staging buffer maps for reading");
    let held = mapped.data.held();
    context.unmap(ResourceRef::Buffer(buffer), 0);
    held
}

#[test]
fn the_arguments_direct3d_refuses_are_refused_before_anything_is_made() {
    let none = CreateDeviceFlag::default();
    let hardware = D3D_DRIVER_TYPE_HARDWARE;
    let asked = |adapter, driver: DriverType, software, flags, levels: &[FeatureLevel], sdk| {
        device_arguments(adapter, driver, software, flags, levels, sdk)
    };
    // With an adapter the driver is unknown; without one it is named; the module goes with the software driver alone;
    // the SDK version is D3D11_SDK_VERSION (Microsoft's D3D11CreateDevice page).
    assert_eq!(asked(false, D3D_DRIVER_TYPE_UNKNOWN, Hmodule::default(), none, &[], D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(true, hardware, Hmodule::default(), none, &[], D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, SOFTWARE, none, &[], D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(false, D3D_DRIVER_TYPE_SOFTWARE, Hmodule::default(), none, &[], D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, &[], D3D11_SDK_VERSION + 1), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, &[], D3D11_SDK_VERSION - 1), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, &[], 0), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, &[NO_LEVEL], D3D11_SDK_VERSION), Err(E_INVALIDARG));
    // A driver other than the hardware one, the debug layer and video are not served.
    assert_eq!(asked(false, D3D_DRIVER_TYPE_WARP, Hmodule::default(), none, &[], D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    assert_eq!(asked(false, D3D_DRIVER_TYPE_SOFTWARE, SOFTWARE, none, &[], D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    assert_eq!(asked(false, hardware, Hmodule::default(), D3D11_CREATE_DEVICE_DEBUG, &[], D3D11_SDK_VERSION), Err(DXGI_ERROR_SDK_COMPONENT_MISSING));
    assert_eq!(asked(false, hardware, Hmodule::default(), D3D11_CREATE_DEVICE_VIDEO_SUPPORT, &[], D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    // No list, or a list of no levels, is the default list, which the front holds.
    assert_eq!(asked(false, hardware, Hmodule::default(), none, &[], D3D11_SDK_VERSION), Ok(DeviceAsked { levels: vec![], flags: none }));
    // An adapter goes with the unknown driver; the levels asked are passed on in order, the flags as given.
    assert_eq!(
        asked(true, D3D_DRIVER_TYPE_UNKNOWN, Hmodule::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, &[D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_11_0], D3D11_SDK_VERSION),
        Ok(DeviceAsked { levels: vec![0xa000, 0xb000], flags: D3D11_CREATE_DEVICE_BGRA_SUPPORT })
    );
}

#[test]
fn a_device_is_made_at_the_first_level_asked_and_answers_its_flags_and_context() {
    let api = api();
    assert_eq!(create(&api, CreateDeviceFlag::default(), &[NO_LEVEL]).err(), Some(E_INVALIDARG));
    let (device, level, context) = create(&api, D3D11_CREATE_DEVICE_BGRA_SUPPORT, &[D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_11_0]).expect("a device");
    assert_eq!(level, D3D_FEATURE_LEVEL_10_0);
    assert_eq!(device.get_feature_level(), D3D_FEATURE_LEVEL_10_0);
    assert_eq!(device.get_creation_flags(), D3D11_CREATE_DEVICE_BGRA_SUPPORT.0);
    assert!(device.get_immediate_context() == Some(context.clone()));
    assert!(context.get_device() == Some(device.clone()));
    // Without a list, Direct3D's default list: 11_0 first (Microsoft's D3D11CreateDevice page).
    let (other, level, other_context) = create(&api, CreateDeviceFlag::default(), &[]).expect("a device");
    assert_eq!((level, other.get_feature_level(), other.get_creation_flags()), (D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_0, 0));
    assert!(other != device);
    assert!(other_context != context);
    // A library whose back end cannot be made makes no device.
    let none: Served<Translated<Recorder>> = Translated::new(|| None);
    assert_eq!(create(&none, CreateDeviceFlag::default(), &[]).err(), Some(DXGI_ERROR_UNSUPPORTED));
}

#[test]
fn a_buffer_holds_its_initial_data_and_what_a_map_for_writing_wrote() {
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(16), Some(&initial(counting(16)))).expect("a staging buffer");
    assert_eq!(buffer.get_desc(), staging(16));
    assert_eq!(buffer.get_type(), D3D11_RESOURCE_DIMENSION_BUFFER);
    assert!(buffer.get_device() == Some(device.clone()));
    assert_eq!(read(&context, &buffer), counting(16));
    let mut mapped = context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_WRITE, 0).expect("a staging buffer maps for writing");
    assert_eq!(mapped.data.len(), 16);
    mapped.data.write_at(&mut MemoryWriter::new(), 4, &[0xaa, 0xbb]);
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    let mut written = counting(16);
    written[4..6].copy_from_slice(&[0xaa, 0xbb]);
    assert_eq!(read(&context, &buffer), written);
}

#[test]
fn initial_data_shorter_than_the_buffer_is_invalid() {
    let (device, _, _) = at_11_0();
    assert_eq!(device.create_buffer(&staging(16), Some(&initial(counting(15)))).err(), Some(E_INVALIDARG));
    // The front's own checks answer through the traits: a buffer of no bytes is invalid.
    assert_eq!(device.create_buffer(&staging(0), None).err(), Some(E_INVALIDARG));
}

#[test]
fn an_update_and_copies_reach_the_buffer_read_back() {
    let (device, _, context) = at_11_0();
    let target = device.create_buffer(&desc(16, D3D11_USAGE_DEFAULT, 0), None).expect("a buffer");
    context.update_subresource(ResourceRef::Buffer(&target), 0, None, &counting(16), 0, 0);
    // A box takes its width of bytes, at its left.
    let region = BoxDesc { left: 8, top: 0, front: 0, right: 12, bottom: 1, back: 1 };
    context.update_subresource(ResourceRef::Buffer(&target), 0, Some(&region), &[0xf0, 0xf1, 0xf2, 0xf3], 0, 0);
    // Too few bytes for the buffer: the update is not made.
    context.update_subresource(ResourceRef::Buffer(&target), 0, None, &[0xee; 15], 0, 0);
    let whole = device.create_buffer(&staging(16), None).expect("a staging buffer");
    context.copy_resource(ResourceRef::Buffer(&whole), ResourceRef::Buffer(&target));
    let mut expected = counting(16);
    expected[8..12].copy_from_slice(&[0xf0, 0xf1, 0xf2, 0xf3]);
    assert_eq!(read(&context, &whole), expected);
    // A region of 4 bytes from offset 2, to offset 10 of another buffer.
    let part = device.create_buffer(&staging(16), Some(&initial(vec![0; 16]))).expect("a staging buffer");
    let from = BoxDesc { left: 2, top: 0, front: 0, right: 6, bottom: 1, back: 1 };
    context.copy_subresource_region(ResourceRef::Buffer(&part), 0, 10, 0, 0, ResourceRef::Buffer(&target), 0, Some(&from));
    let mut region_expected = vec![0; 16];
    region_expected[10..14].copy_from_slice(&expected[2..6]);
    assert_eq!(read(&context, &part), region_expected);
}

#[test]
fn a_buffer_of_another_device_is_invalid_and_a_buffer_let_go_is_gone() {
    let (device, _, context) = at_11_0();
    let (other, _, _) = at_11_0();
    let foreign = other.create_buffer(&staging(16), None).expect("a buffer");
    assert_eq!(context.map(ResourceRef::Buffer(&foreign), 0, D3D11_MAP_READ, 0).err(), Some(E_INVALIDARG));
    let own = device.create_buffer(&staging(16), None).expect("a buffer");
    let twin = own.clone();
    assert!(twin == own);
    assert!(foreign != own);
    assert_eq!(device.0.resources_held(), Some(1));
    drop(own);
    assert_eq!(device.0.resources_held(), Some(1));
    drop(twin);
    assert_eq!(device.0.resources_held(), Some(0));
}

#[test]
fn a_method_not_served_refuses() {
    let (device, _, _) = at_11_0();
    assert_eq!(device.check_format_support(DXGI_FORMAT_R8G8B8A8_UNORM).err(), Some(E_NOTIMPL));
}

#[test]
fn mapped_bytes_read_and_write_only_inside_their_length() {
    let mut bytes = MappedBytes::new(counting(8));
    assert_eq!(bytes.len(), 8);
    assert_eq!(bytes.read_array_at::<2>(&mut MemoryWriter::new(), 6), [6, 7]);
    assert_eq!(bytes.read_array_at::<2>(&mut MemoryWriter::new(), 7), [7, 0], "past the end, the byte inside and a zero");
    assert_eq!(bytes.read_array_at::<1>(&mut MemoryWriter::new(), u64::MAX), [0]);
    let mut into = [0xee; 4];
    bytes.read_at(&mut MemoryWriter::new(), 6, &mut into);
    assert_eq!(into, [6, 7, 0xee, 0xee], "the bytes inside, the rest of the buffer as it was");
    bytes.read_at(&mut MemoryWriter::new(), 9, &mut into);
    assert_eq!(into, [6, 7, 0xee, 0xee], "nothing past the end");
    // Reads of 4 that end at the end, one past it, three past it and at it: all, all but one, one and none land.
    for (offset, after) in [(4, [4, 5, 6, 7]), (5, [5, 6, 7, 0xee]), (7, [7, 0xee, 0xee, 0xee]), (8, [0xee; 4])] {
        let mut four = [0xee; 4];
        bytes.read_at(&mut MemoryWriter::new(), offset, &mut four);
        assert_eq!(four, after, "read_at({offset}) of 4");
    }
    bytes.write_array_at(&mut MemoryWriter::new(), 6, [0xa6, 0xa7]);
    assert_eq!(bytes.held()[6..], [0xa6, 0xa7]);
    bytes.write_array_at(&mut MemoryWriter::new(), 7, [0xb7, 0xb8]);
    assert_eq!(bytes.held()[6..], [0xa6, 0xb7], "the byte inside kept");
    bytes.write_at(&mut MemoryWriter::new(), 5, &[0xc5, 0xc6, 0xc7, 0xc8]);
    bytes.write_at(&mut MemoryWriter::new(), 8, &[1]);
    bytes.write_at(&mut MemoryWriter::new(), u64::MAX, &[1]);
    assert_eq!(bytes.held(), vec![0, 1, 2, 3, 4, 0xc5, 0xc6, 0xc7]);
    let source = MappedBytes::new(vec![0xd0, 0xd1, 0xd2]);
    bytes.copy_from(&mut MemoryWriter::new(), 1, &source, 1, 4);
    assert_eq!(bytes.held(), vec![0, 0xd1, 0xd2, 3, 4, 0xc5, 0xc6, 0xc7]);
    bytes.copy_from(&mut MemoryWriter::new(), 6, &source, 0, usize::MAX);
    assert_eq!(bytes.held(), vec![0, 0xd1, 0xd2, 3, 4, 0xc5, 0xd0, 0xd1], "as many as both hold, of the most asked");
    bytes.copy_from(&mut MemoryWriter::new(), 0, &source, 3, 2);
    assert_eq!(bytes.held(), vec![0, 0xd1, 0xd2, 3, 4, 0xc5, 0xd0, 0xd1], "none from the source's end");
    bytes.copy_from(&mut MemoryWriter::new(), 3, &source, 0, 1);
    assert_eq!(bytes.held(), vec![0, 0xd1, 0xd2, 0xd0, 4, 0xc5, 0xd0, 0xd1], "exactly the one byte asked, though both hold more");
    // Copies from a source of 3: of 4 from 3, none moves; from 2, one; from 1, two; from 0, all but one of the 4 asked;
    // of 3 from 0, all asked.
    for (source_offset, length, after) in [
        (3, 4, [0xee; 4]),
        (2, 4, [0xd2, 0xee, 0xee, 0xee]),
        (1, 4, [0xd1, 0xd2, 0xee, 0xee]),
        (0, 4, [0xd0, 0xd1, 0xd2, 0xee]),
        (0, 3, [0xd0, 0xd1, 0xd2, 0xee]),
    ] {
        let mut target = MappedBytes::new(vec![0xee; 4]);
        target.copy_from(&mut MemoryWriter::new(), 0, &source, source_offset, length);
        assert_eq!(target.held(), after, "copy_from(0, {source_offset}, {length})");
    }
    // A copy within one memory.
    let mut same = MappedBytes::new(counting(4));
    let alias = same.clone();
    same.copy_from(&mut MemoryWriter::new(), 2, &alias, 0, 2);
    assert_eq!(same.held(), vec![0, 1, 0, 1]);
}

/// The methods this front serves; every other answers as a method left out of the served form answers.
const SERVED: [&str; 34] = [
    D3D11_CREATE_DEVICE,
    ID3D11_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
    ID3D11_SHADER_RESOURCE_VIEW_GET_DESC,
    ID3D11_DEVICE_CREATE_UNORDERED_ACCESS_VIEW,
    ID3D11_UNORDERED_ACCESS_VIEW_GET_DESC,
    ID3D11_DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_UINT,
    ID3D11_DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT,
    ID3D11_DEVICE_CREATE_DEPTH_STENCIL_VIEW,
    ID3D11_DEPTH_STENCIL_VIEW_GET_DESC,
    ID3D11_DEVICE_CONTEXT_CLEAR_DEPTH_STENCIL_VIEW,
    ID3D11_DEVICE_CREATE_RENDER_TARGET_VIEW,
    ID3D11_RENDER_TARGET_VIEW_GET_DESC,
    ID3D11_VIEW_GET_RESOURCE,
    ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW,
    ID3D11_DEVICE_CREATE_BUFFER,
    ID3D11_DEVICE_CREATE_TEXTURE_1D,
    ID3D11_DEVICE_CREATE_TEXTURE_2D,
    ID3D11_DEVICE_CREATE_TEXTURE_3D,
    ID3D11_TEXTURE_1D_GET_DESC,
    ID3D11_TEXTURE_2D_GET_DESC,
    ID3D11_TEXTURE_2D1_GET_DESC1,
    ID3D11_TEXTURE_3D_GET_DESC,
    ID3D11_TEXTURE_3D1_GET_DESC1,
    ID3D11_DEVICE_GET_FEATURE_LEVEL,
    ID3D11_DEVICE_GET_CREATION_FLAGS,
    ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
    ID3D11_DEVICE_CHILD_GET_DEVICE,
    ID3D11_DEVICE_CONTEXT_MAP,
    ID3D11_DEVICE_CONTEXT_UNMAP,
    ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE,
    ID3D11_DEVICE_CONTEXT_COPY_RESOURCE,
    ID3D11_DEVICE_CONTEXT_COPY_SUBRESOURCE_REGION,
    ID3D11_BUFFER_GET_DESC,
    ID3D11_RESOURCE_GET_TYPE,
];

/// The methods of the kinds this front makes that the suite cannot call on it, sorted.
///
/// Each takes an object of a kind this front does not make yet (the metadata's signatures): a fence (Signal, Wait), a
/// context state (SwapDeviceContextState), a query, predicate or counter (Begin, End, GetData), a view other than a
/// render target or depth stencil view (two clears, CopyStructureCount, GenerateMips: the suite's own descriptions of
/// shader resource and unordered access views name no view this front makes) or a command list (ExecuteCommandList).
const UNCALLABLE: [&str; 11] = [
    ID3D11_DEVICE_CONTEXT1_SWAP_DEVICE_CONTEXT_STATE,
    ID3D11_DEVICE_CONTEXT4_SIGNAL,
    ID3D11_DEVICE_CONTEXT4_WAIT,
    ID3D11_DEVICE_CONTEXT_BEGIN,
    ID3D11_DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT,
    ID3D11_DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_UINT,
    ID3D11_DEVICE_CONTEXT_COPY_STRUCTURE_COUNT,
    ID3D11_DEVICE_CONTEXT_END,
    ID3D11_DEVICE_CONTEXT_EXECUTE_COMMAND_LIST,
    ID3D11_DEVICE_CONTEXT_GENERATE_MIPS,
    ID3D11_DEVICE_CONTEXT_GET_DATA,
];

/// The arrays of a length the API fixes among the answers of methods not served, by method.
///
/// An answer holding one holds its elements, each of which must hold nothing; `OMGetBlendState`'s BlendFactor is a
/// FLOAT[4].
const FIXED_ARRAYS: [(&str, usize); 1] = [(ID3D11_DEVICE_CONTEXT_OM_GET_BLEND_STATE, 4)];

/// Whether the answer of `method` holds nothing, as the served crate documents a refusal (its first lines).
///
/// A method of no result answers `nothing`; any other answers no object, no flag set, every number 0 and every list
/// empty (a count of 0), but an array whose length the API fixes (`FIXED_ARRAYS`), each of whose elements holds nothing.
fn holds_nothing(method: &str, answer: &str) -> bool {
    if answer == "nothing" {
        return true;
    }
    let fixed = FIXED_ARRAYS.iter().find(|(fixed, _)| *fixed == method).map(|(_, length)| *length);
    // Every word: a number must be written as 0 (Debug writes a zero as `0` or `0.0`, never with a sign), a flag false; a
    // value is no object, no success and no Some. A word is a number if it starts as one or reads as one, as `inf`,
    // `-inf` and `NaN` (Debug's forms of the floats that are not finite) do.
    let words: Vec<&str> = answer.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')).filter(|word| !word.is_empty()).collect();
    let is_number = |word: &&&str| word.starts_with(|c: char| c.is_ascii_digit() || c == '-') || word.parse::<f64>().is_ok();
    let numbers_zero = words.iter().filter(is_number).all(|word| !word.starts_with('-') && word.parse::<f64>() == Ok(0.0));
    let no_value = !words.iter().any(|word| ["true", "Some", "Ok", "an", "object"].contains(word));
    // Every list: empty, but a fixed array of its length.
    let mut lists_empty = true;
    let mut at = 0;
    while let Some(open) = answer[at..].find('[').map(|open| at + open) {
        let close = open + answer[open..].find(']').unwrap_or(answer.len() - open);
        let inside = answer[open + 1..close].trim();
        let elements: Vec<&str> = inside.split(", ").filter(|element| !element.is_empty()).collect();
        // A fixed array's elements are numbers, each 0.
        let fixed_of_zeros = fixed == Some(elements.len()) && elements.iter().all(|element| element.parse::<f64>() == Ok(0.0));
        lists_empty &= elements.is_empty() || fixed_of_zeros;
        at = close.min(answer.len() - 1) + 1;
    }
    numbers_zero && no_value && lists_empty
}

#[test]
fn a_refusal_holds_nothing_and_any_value_is_seen() {
    // The documented refusals, as the suite writes them, hold nothing; one element, a count of 1, a flag set, an object
    // or a success each hold something.
    for refusal in ["nothing", "[]", "0", "0.0", "false", "None", "([], [], [])", "(None, [])", "(None, Format(0), 0)", "CounterInfo { last_device_dependent_counter: CounterKind(0), num_simultaneous_counters: 0, num_detectable_parallel_units: 0 }"] {
        assert!(holds_nothing(ID3D11_DEVICE_CONTEXT_RS_GET_VIEWPORTS, refusal), "{refusal}");
    }
    assert!(holds_nothing(ID3D11_DEVICE_CONTEXT_OM_GET_BLEND_STATE, "(None, [0.0, 0.0, 0.0, 0.0], 0)"));
    for value in [
        "[Viewport { top_left_x: 0.0, top_left_y: 0.0, width: 0.0, height: 0.0, min_depth: 0.0, max_depth: 0.0 }]",
        "[Rect { left: 0, top: 0, right: 0, bottom: 0 }]",
        "([], [0], [0])",
        "[None]",
        "1",
        "-1",
        "0.5",
        "true",
        "Some(an object)",
        "Ok(())",
        "(None, Format(1), 0)",
        "(None, [0.0, 0.0, 0.0], 0)",
        "(None, [0.0, 0.0, 0.0, 0.0, 0.0], 0)",
        "(None, [0.0, 0.0, 0.0, 0.5], 0)",
        // The floats that are not finite, a negative zero and the least float, as Debug writes them.
        "inf",
        "-inf",
        "NaN",
        "-0.0",
        "1e-45",
        "(None, [0.0, 0.0, NaN, 0.0], 0)",
        "(None, [0.0, 0.0, 0.0, 0.0], -0)",
        "CounterInfo { last_device_dependent_counter: CounterKind(0), num_simultaneous_counters: inf, num_detectable_parallel_units: 0 }",
    ] {
        assert!(!holds_nothing(ID3D11_DEVICE_CONTEXT_OM_GET_BLEND_STATE, value), "{value}");
    }
    assert!(!holds_nothing(ID3D11_DEVICE_CONTEXT_RS_GET_VIEWPORTS, "[0.0, 0.0, 0.0, 0.0]"));
}

#[test]
fn every_method_not_served_refuses_on_every_kind_made() {
    // The suite writes an HRESULT in hexadecimal where the answer holds an object, as its Debug form where not.
    let refused = [format!("Err({:#x})", E_NOTIMPL.0.cast_unsigned()), format!("Err({E_NOTIMPL:?})")];
    let answers = wcontainers_direct3d_11_conformance::drives::every_answer_of(&wcontainers_direct3d_11_conformance::suite(), api());
    // The kinds this front makes (each by its text in the API's `names` module); every method of each is called but one that takes an object of a kind no front of
    // ours makes (its type has no value, so no program can call it either), and none panics.
    let made = [DEVICE_KIND, DEVICE_CONTEXT_KIND, BUFFER_KIND, TEXTURE_1D_KIND, TEXTURE_2D_KIND, TEXTURE_3D_KIND, RENDER_TARGET_VIEW_KIND, DEPTH_STENCIL_VIEW_KIND];
    let mut asked = [0_usize; 8];
    let mut uncallable = Vec::new();
    for line in &answers {
        assert!(!line.ends_with(": panicked"), "{line}");
        if let Some(place) = line.strip_suffix(": not called, for want of an object") {
            if place.split_once(" on ").is_some_and(|(_, kind)| made.contains(&kind)) {
                uncallable.push(place);
            }
            continue;
        }
        let (place, answer) = line.split_once(" -> ").unwrap_or_else(|| panic!("{line}"));
        let (method, kind) = place.split_once(" on ").unwrap_or((place, ""));
        if let Some(at) = made.iter().position(|made| *made == kind) {
            asked[at] += 1;
        }
        if SERVED.contains(&method) {
            continue;
        }
        // A method with a status refuses with E_NOTIMPL; any other answers nothing.
        let refuses = if answer.starts_with("Err(") || answer.starts_with("Ok(") { refused.iter().any(|refused| answer == refused) } else { holds_nothing(method, answer) };
        assert!(refuses, "{line}");
    }
    println!("METHODS CALLED on the device, its context, a buffer, a texture of each dimension and a render target view and a depth stencil view {asked:?}: {}", asked.iter().sum::<usize>());
    println!("METHODS NOT CALLABLE on them, an argument's kind never made: {} {uncallable:?}", uncallable.len());
    uncallable.sort_unstable();
    let wanted: Vec<String> = UNCALLABLE.iter().map(|method| format!("{method} on {DEVICE_CONTEXT_KIND}")).collect();
    assert_eq!(uncallable, wanted);
    assert!(asked.iter().all(|count| *count > 0), "{asked:?}");
    // The suite's own D3D11CreateDevice made the device: it answered.
    assert!(answers.iter().any(|line| line.starts_with("D3D11CreateDevice -> Ok(")), "{answers:?}");
}

wcontainers_direct3d_11_conformance::tests!(api());

#[test]
fn each_front_error_is_the_hresult_the_api_documents() {
    use wcontainers_direct3d_11_translated::Error;
    use wcontainers_directx_graphics_infrastructure_interface::constants::{
        DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_INVALID_CALL, DXGI_ERROR_WAS_STILL_DRAWING,
    };
    // The HRESULT each error's own documentation names (src/error.rs).
    assert_eq!(Error::InvalidArg("why").hresult(), E_INVALIDARG);
    assert_eq!(Error::NotImplemented("what").hresult(), E_NOTIMPL);
    assert_eq!(Error::Unsupported.hresult(), DXGI_ERROR_UNSUPPORTED);
    assert_eq!(Error::StillDrawing.hresult(), DXGI_ERROR_WAS_STILL_DRAWING);
    assert_eq!(Error::OutOfMemory.hresult(), wcontainers_component_object_model::constants::E_OUTOFMEMORY);
    assert_eq!(Error::DeviceRemoved.hresult(), DXGI_ERROR_DEVICE_REMOVED);
    assert_eq!(Error::InvalidCall("why").hresult(), DXGI_ERROR_INVALID_CALL);
}

#[test]
fn a_call_with_no_status_drops_an_invalid_call_and_loses_the_device_on_any_other_failure() {
    use wcontainers_direct3d_11_translated::{Device, Error};
    let mut front = Device::new(Recorder::new(None), &[]).expect("a front");
    assert!(front.end_call("Ok", Ok(())));
    assert!(!front.end_call("Invalid", Err(Error::InvalidArg("why"))));
    assert!(front.poll_removed().is_none());
    assert!(!front.end_call("Unserved", Err(Error::NotImplemented("what"))));
    assert!(front.poll_removed().is_some());
}

#[test]
fn objects_hash_as_they_compare() {
    use std::hash::{BuildHasher, RandomState};
    // Equal objects hash alike (std's Hash contract); a hash that tells unequal ones apart is not part of it.
    let state = RandomState::new();
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(16), None).expect("a buffer");
    assert_eq!(state.hash_one(&device), state.hash_one(device.clone()));
    assert_eq!(state.hash_one(&context), state.hash_one(device.get_immediate_context().expect("the immediate context")));
    assert_eq!(state.hash_one(&buffer), state.hash_one(buffer.clone()));
}

#[test]
fn a_map_takes_only_the_flag_d3d11_map_flag_names() {
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(16), None).expect("a staging buffer");
    let flag = wcontainers_direct3d_11::enumerations::D3D11_MAP_FLAG_DO_NOT_WAIT.0.cast_unsigned();
    assert_eq!(context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_READ, flag + 1).err(), Some(E_INVALIDARG));
    assert_eq!(context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_READ, 1).err(), Some(E_INVALIDARG));
    assert!(context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_READ, flag).is_ok());
    context.unmap(ResourceRef::Buffer(&buffer), 0);
}

#[test]
fn a_map_for_reading_needs_the_cpus_read_access() {
    use wcontainers_direct3d_11::enumerations::D3D11_USAGE_DYNAMIC;
    let (device, _, context) = at_11_0();
    let written_only = device.create_buffer(&desc(16, D3D11_USAGE_DYNAMIC, D3D11_CPU_ACCESS_WRITE.0.cast_unsigned()), None).expect("a dynamic buffer");
    assert_eq!(context.map(ResourceRef::Buffer(&written_only), 0, D3D11_MAP_READ, 0).err(), Some(E_INVALIDARG));
    // A buffer the CPU reads alone maps for reading, and only for reading.
    let read_only = desc(16, D3D11_USAGE_STAGING, D3D11_CPU_ACCESS_READ.0.cast_unsigned());
    let readable = device.create_buffer(&read_only, Some(&initial(counting(16)))).expect("a staging buffer");
    assert_eq!(read(&context, &readable), counting(16));
    assert_eq!(context.map(ResourceRef::Buffer(&readable), 0, D3D11_MAP_WRITE, 0).err(), Some(E_INVALIDARG));
}

#[test]
fn a_buffers_one_subresource_and_first_row_alone_are_updated_and_copied() {
    let (device, _, context) = at_11_0();
    let source = device.create_buffer(&staging(16), Some(&initial(counting(16)))).expect("a staging buffer");
    let target = device.create_buffer(&staging(16), Some(&initial(vec![0; 16]))).expect("a staging buffer");
    // Subresource 1 of a buffer is no subresource: the update is dropped.
    context.update_subresource(ResourceRef::Buffer(&target), 1, None, &[0xee; 16], 0, 0);
    let whole = BoxDesc { left: 0, top: 0, front: 0, right: 16, bottom: 1, back: 1 };
    let copy = |dst_subresource, dst_y, dst_z, src_subresource| {
        context.copy_subresource_region(ResourceRef::Buffer(&target), dst_subresource, 0, dst_y, dst_z, ResourceRef::Buffer(&source), src_subresource, Some(&whole));
    };
    copy(1, 0, 0, 0);
    copy(0, 1, 0, 0);
    copy(0, 0, 1, 0);
    copy(0, 0, 0, 1);
    assert_eq!(read(&context, &target), vec![0; 16]);
    copy(0, 0, 0, 0);
    assert_eq!(read(&context, &target), counting(16));
}

/// The front alone, at 11_0, as directx/src/com makes it.
fn front() -> Front<Recorder> {
    Front::new(Recorder::new(None), &[D3D_FEATURE_LEVEL_11_0.0.cast_unsigned()]).expect("a front at 11_0")
}

/// A description in the front's terms, field by field (D3D11_BUFFER_DESC's own numbers).
fn front_desc(desc: &BufferDesc) -> FrontDesc {
    FrontDesc {
        byte_width: desc.byte_width,
        usage: desc.usage.0.cast_unsigned(),
        bind_flags: desc.bind_flags,
        cpu_access_flags: desc.cpu_access_flags,
        misc_flags: desc.misc_flags,
        structure_byte_stride: desc.structure_byte_stride,
    }
}

/// What a buffer of the front holds: copied into a staging buffer, mapped for reading.
fn front_read(front: &mut Front<Recorder>, buffer: &Rc<FrontBuffer<Recorder>>) -> Vec<u8> {
    let staging = Resource::Buffer(front.create_buffer(&front_desc(&staging(buffer.desc.byte_width)), None).expect("a staging buffer"));
    front.copy_resource(&staging, &Resource::Buffer(Rc::clone(buffer))).expect("a copy of one size");
    let mapped = front.map(&staging, 0, map::READ, 0).expect("a staging buffer maps for reading");
    let held = mapped.data.iter().map(Cell::get).collect();
    front.unmap(&staging, 0);
    held
}

/// What a buffer made through the traits holds: copied into a staging buffer, mapped for reading.
fn read_copy(device: &ServedDevice<Translated<Recorder>>, context: &ServedDeviceContext<Translated<Recorder>>, buffer: &ServedBuffer<Translated<Recorder>>) -> Vec<u8> {
    let staging = device.create_buffer(&staging(buffer.get_desc().byte_width), None).expect("a staging buffer");
    context.copy_resource(ResourceRef::Buffer(&staging), ResourceRef::Buffer(buffer));
    read(context, &staging)
}

/// Whether a front call answered `E_INVALIDARG`.
fn invalid<T>(answer: Result<T, Error>) -> bool {
    matches!(answer, Err(Error::InvalidArg(_)))
}

#[test]
fn an_update_of_a_buffers_subresource_1_leaves_it_as_it_was() {
    // A buffer is a single subresource (Microsoft's Subresources page): UpdateSubresource of subresource 1 names none, and
    // the buffer keeps its bytes; of subresource 0, the bytes are written.
    let default = desc(16, D3D11_USAGE_DEFAULT, 0);
    let (device, _, context) = at_11_0();
    let target = device.create_buffer(&default, Some(&initial(counting(16)))).expect("a buffer");
    context.update_subresource(ResourceRef::Buffer(&target), 1, None, &[0xee; 16], 0, 0);
    assert_eq!(read_copy(&device, &context, &target), counting(16));
    context.update_subresource(ResourceRef::Buffer(&target), 0, None, &[0xee; 16], 0, 0);
    assert_eq!(read_copy(&device, &context, &target), vec![0xee; 16]);
    let mut front = front();
    let made = front.create_buffer(&front_desc(&default), Some(&counting(16))).expect("a buffer");
    let resource = Resource::Buffer(Rc::clone(&made));
    assert!(invalid(front.update_subresource(&resource, 1, None, &[0xee; 16], 0, 0)));
    assert_eq!(front_read(&mut front, &made), counting(16));
    assert_eq!(front.update_subresource(&resource, 0, None, &[0xee; 16], 0, 0), Ok(()));
    assert_eq!(front_read(&mut front, &made), vec![0xee; 16]);
}

#[test]
fn an_update_given_fewer_bytes_than_its_region_writes_nothing() {
    // UpdateSubresource reads the region's bytes of the program's data (its page); fewer is no update.
    let default = desc(16, D3D11_USAGE_DEFAULT, 0);
    let (device, _, context) = at_11_0();
    let target = device.create_buffer(&default, Some(&initial(counting(16)))).expect("a buffer");
    let region = BoxDesc { left: 4, top: 0, front: 0, right: 8, bottom: 1, back: 1 };
    context.update_subresource(ResourceRef::Buffer(&target), 0, Some(&region), &[0xee; 3], 0, 0);
    assert_eq!(read_copy(&device, &context, &target), counting(16));
    let mut front = front();
    let made = front.create_buffer(&front_desc(&default), Some(&counting(16))).expect("a buffer");
    let resource = Resource::Buffer(Rc::clone(&made));
    let front_region = wcontainers_direct3d_11_translated::desc::Box3 { left: 4, top: 0, front: 0, right: 8, bottom: 1, back: 1 };
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&resource, 0, Some(&front_region), 0, 0), Some(4));
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&resource, 0, None, 0, 0), Some(16));
    assert!(invalid(front.update_subresource(&resource, 0, Some(&front_region), &[0xee; 3], 0, 0)));
    assert_eq!(front_read(&mut front, &made), counting(16));
}

#[test]
fn every_feature_level_d3d11createdevice_names_is_taken_and_no_other() {
    // D3D_FEATURE_LEVEL's page: D3D11CreateDevice takes each of these levels in its list (1_0_CORE for compute alone);
    // 1_0_GENERIC is for Direct3D 12's compute-only devices, and a number no header names is no level.
    let rows = [
        (D3D_FEATURE_LEVEL_1_0_CORE, true),
        (D3D_FEATURE_LEVEL_9_1, true),
        (D3D_FEATURE_LEVEL_9_2, true),
        (D3D_FEATURE_LEVEL_9_3, true),
        (D3D_FEATURE_LEVEL_10_0, true),
        (D3D_FEATURE_LEVEL_10_1, true),
        (D3D_FEATURE_LEVEL_11_0, true),
        (D3D_FEATURE_LEVEL_11_1, true),
        (D3D_FEATURE_LEVEL_12_0, true),
        (D3D_FEATURE_LEVEL_12_1, true),
        (D3D_FEATURE_LEVEL_12_2, true),
        (D3D_FEATURE_LEVEL_1_0_GENERIC, false),
        (NO_LEVEL, false),
    ];
    for (level, named) in rows {
        let answer = device_arguments(false, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), CreateDeviceFlag::default(), &[level], D3D11_SDK_VERSION);
        let wanted = if named { Ok(DeviceAsked { levels: vec![level.0.cast_unsigned()], flags: CreateDeviceFlag::default() }) } else { Err(E_INVALIDARG) };
        assert_eq!(answer, wanted, "{level:?}");
    }
}

#[test]
fn an_sdk_version_other_than_the_headers_makes_no_device() {
    // D3D11CreateDevice's page: SDKVersion is D3D11_SDK_VERSION.
    let api = api();
    for version in [0, D3D11_SDK_VERSION - 1, D3D11_SDK_VERSION + 1] {
        let answer = api.create_device(None, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0], version);
        assert_eq!(answer.err(), Some(E_INVALIDARG), "{version}");
    }
}

#[test]
fn a_map_of_a_buffer_answers_its_width_as_both_pitches() {
    // D3D11_MAPPED_SUBRESOURCE's page: RowPitch and DepthPitch are the width, or physical size, of the data: of a buffer,
    // its byte width.
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(24), None).expect("a staging buffer");
    let mapped = context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_READ, 0).expect("a staging buffer maps for reading");
    assert_eq!((mapped.row_pitch, mapped.depth_pitch, mapped.data.len()), (24, 24, 24));
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    let mut front = front();
    let made = Resource::Buffer(front.create_buffer(&front_desc(&staging(24)), None).expect("a staging buffer"));
    let mapped = front.map(&made, 0, map::READ, 0).expect("a staging buffer maps for reading");
    assert_eq!((mapped.row_pitch, mapped.depth_pitch, mapped.data.len()), (24, 24, 24));
    front.unmap(&made, 0);
}

#[test]
fn a_structured_buffers_width_is_a_whole_number_of_its_stride() {
    // D3D11_BUFFER_DESC's page: StructureByteStride is the size of each element of a structured buffer, so its ByteWidth is
    // a whole number of elements; CreateBuffer refuses another with E_INVALIDARG.
    let structured = |byte_width, structure_byte_stride| BufferDesc {
        byte_width,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: wcontainers_direct3d_11::enumerations::D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned(),
        cpu_access_flags: 0,
        misc_flags: wcontainers_direct3d_11::enumerations::D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0.cast_unsigned(),
        structure_byte_stride,
    };
    let (right, wrong) = (structured(16, 4), structured(12, 8));
    let (device, _, _) = at_11_0();
    let made = device.create_buffer(&right, None).expect("a structured buffer of four elements");
    assert_eq!(made.get_desc(), right);
    assert_eq!(device.create_buffer(&wrong, None).err(), Some(E_INVALIDARG));
    let mut front = front();
    assert!(front.create_buffer(&front_desc(&right), None).is_ok());
    assert!(invalid(front.create_buffer(&front_desc(&wrong), None)));
}

#[test]
fn a_map_and_an_unmap_of_a_buffers_subresource_1_name_no_subresource() {
    // Map's page: a subresource the resource lacks is E_INVALIDARG. Unmap's: it ends the Map of the subresource it names,
    // so an Unmap of subresource 1 leaves the Map of subresource 0 open, and the bytes written after it still go in.
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(16), Some(&initial(vec![0; 16]))).expect("a staging buffer");
    assert_eq!(context.map(ResourceRef::Buffer(&buffer), 1, D3D11_MAP_WRITE, 0).err(), Some(E_INVALIDARG));
    let mut mapped = context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_WRITE, 0).expect("a staging buffer maps for writing");
    mapped.data.write_at(&mut MemoryWriter::new(), 0, &[0xa1]);
    context.unmap(ResourceRef::Buffer(&buffer), 1);
    mapped.data.write_at(&mut MemoryWriter::new(), 1, &[0xa2]);
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    let mut wanted = vec![0; 16];
    wanted[..2].copy_from_slice(&[0xa1, 0xa2]);
    assert_eq!(read(&context, &buffer), wanted);
    let mut front = front();
    let made = front.create_buffer(&front_desc(&staging(16)), Some(&[0; 16])).expect("a staging buffer");
    let resource = Resource::Buffer(Rc::clone(&made));
    assert!(invalid(front.map(&resource, 1, map::WRITE, 0)));
    let mapped = front.map(&resource, 0, map::WRITE, 0).expect("a staging buffer maps for writing");
    mapped.data[0].set(0xa1);
    front.unmap(&resource, 1);
    mapped.data[1].set(0xa2);
    front.unmap(&resource, 0);
    assert_eq!(front_read(&mut front, &made), wanted);
}

#[test]
fn a_map_names_a_kind_and_flags_d3d11_map_and_d3d11_map_flag_name() {
    // Map's page: MapType is a D3D11_MAP (1 to 5) and MapFlags holds D3D11_MAP_FLAG_DO_NOT_WAIT alone; another is
    // E_INVALIDARG.
    let flag = wcontainers_direct3d_11::enumerations::D3D11_MAP_FLAG_DO_NOT_WAIT.0.cast_unsigned();
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(16), None).expect("a staging buffer");
    let mut front = front();
    let made = Resource::Buffer(front.create_buffer(&front_desc(&staging(16)), None).expect("a staging buffer"));
    for (kind, flags) in [(0, 0), (6, 0), (map::READ, 1), (map::READ, flag + 1), (map::READ, flag << 1)] {
        let served = context.map(ResourceRef::Buffer(&buffer), 0, wcontainers_direct3d_11::enumerations::Map(kind.cast_signed()), flags);
        assert_eq!(served.err(), Some(E_INVALIDARG), "{kind} {flags:#x}");
        assert!(invalid(front.map(&made, 0, kind, flags)), "{kind} {flags:#x}");
    }
    assert!(front.map(&made, 0, map::READ, flag).is_ok());
    front.unmap(&made, 0);
}

#[test]
fn a_buffer_the_cpu_only_reads_is_not_mapped_for_writing_either_way() {
    // Map's page: a map for writing needs D3D11_CPU_ACCESS_WRITE.
    let read_only = desc(16, D3D11_USAGE_STAGING, D3D11_CPU_ACCESS_READ.0.cast_unsigned());
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&read_only, None).expect("a staging buffer");
    assert_eq!(context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_WRITE, 0).err(), Some(E_INVALIDARG));
    let mut front = front();
    let made = Resource::Buffer(front.create_buffer(&front_desc(&read_only), None).expect("a staging buffer"));
    assert!(invalid(front.map(&made, 0, map::WRITE, 0)));
}

#[test]
fn initial_data_shorter_than_the_buffer_is_invalid_either_way() {
    // CreateBuffer's page: the initial data holds the buffer's bytes.
    let mut front = front();
    assert!(invalid(front.create_buffer(&front_desc(&staging(16)), Some(&counting(15)))));
    let (device, _, _) = at_11_0();
    assert_eq!(device.create_buffer(&staging(16), Some(&initial(counting(15)))).err(), Some(E_INVALIDARG));
}

#[test]
fn a_copy_names_a_buffers_one_subresource_and_first_row_either_way() {
    // A buffer is one subresource, one row and one slice (Subresources; CopySubresourceRegion's page: DstY and DstZ are
    // zero for one dimension); another is no copy.
    let mut front = front();
    let source = Resource::Buffer(front.create_buffer(&front_desc(&staging(16)), Some(&counting(16))).expect("a staging buffer"));
    let made = front.create_buffer(&front_desc(&staging(16)), Some(&[0; 16])).expect("a staging buffer");
    let target = Resource::Buffer(Rc::clone(&made));
    let whole = wcontainers_direct3d_11_translated::desc::Box3 { left: 0, top: 0, front: 0, right: 16, bottom: 1, back: 1 };
    for (dst_subresource, at, src_subresource) in [(1, [0, 0, 0], 0), (0, [0, 1, 0], 0), (0, [0, 0, 1], 0), (0, [0, 0, 0], 1)] {
        assert!(invalid(front.copy_subresource_region(&target, dst_subresource, at, &source, src_subresource, Some(&whole))));
    }
    assert_eq!(front_read(&mut front, &made), vec![0; 16]);
    assert_eq!(front.copy_subresource_region(&target, 0, [0; 3], &source, 0, Some(&whole)), Ok(()));
    assert_eq!(front_read(&mut front, &made), counting(16));
}

#[test]
fn a_copy_past_a_buffers_end_is_dropped_up_to_the_edge_of_u32() {
    // CopySubresourceRegion's page: the region at DstX lies in the destination, or the copy is dropped; DstX plus the
    // region's width past what a u32 holds is past it too. 12 is the last place 4 bytes fit in 16.
    let four = BoxDesc { left: 0, top: 0, front: 0, right: 4, bottom: 1, back: 1 };
    let past = [13, u32::MAX - 3, u32::MAX - 2, u32::MAX];
    // A source box past the source's end is no copy either.
    let beyond = BoxDesc { left: 12, top: 0, front: 0, right: 20, bottom: 1, back: 1 };
    let mut wanted = vec![0; 16];
    wanted[12..].copy_from_slice(&counting(4));
    let (device, _, context) = at_11_0();
    let source = device.create_buffer(&staging(16), Some(&initial(counting(16)))).expect("a staging buffer");
    let target = device.create_buffer(&staging(16), Some(&initial(vec![0; 16]))).expect("a staging buffer");
    for x in past {
        context.copy_subresource_region(ResourceRef::Buffer(&target), 0, x, 0, 0, ResourceRef::Buffer(&source), 0, Some(&four));
    }
    context.copy_subresource_region(ResourceRef::Buffer(&target), 0, 0, 0, 0, ResourceRef::Buffer(&source), 0, Some(&beyond));
    assert_eq!(read(&context, &target), vec![0; 16]);
    context.copy_subresource_region(ResourceRef::Buffer(&target), 0, 12, 0, 0, ResourceRef::Buffer(&source), 0, Some(&four));
    assert_eq!(read(&context, &target), wanted);
    let mut front = front();
    let from = Resource::Buffer(front.create_buffer(&front_desc(&staging(16)), Some(&counting(16))).expect("a staging buffer"));
    let made = front.create_buffer(&front_desc(&staging(16)), Some(&[0; 16])).expect("a staging buffer");
    let to = Resource::Buffer(Rc::clone(&made));
    let front_four = wcontainers_direct3d_11_translated::desc::Box3 { left: 0, top: 0, front: 0, right: 4, bottom: 1, back: 1 };
    for x in past {
        assert_eq!(front.copy_subresource_region(&to, 0, [x, 0, 0], &from, 0, Some(&front_four)), Ok(()), "{x}");
    }
    let front_beyond = wcontainers_direct3d_11_translated::desc::Box3 { left: 12, top: 0, front: 0, right: 20, bottom: 1, back: 1 };
    assert_eq!(front.copy_subresource_region(&to, 0, [0; 3], &from, 0, Some(&front_beyond)), Ok(()));
    assert_eq!(front_read(&mut front, &made), vec![0; 16]);
    assert_eq!(front.copy_subresource_region(&to, 0, [12, 0, 0], &from, 0, Some(&front_four)), Ok(()));
    assert_eq!(front_read(&mut front, &made), wanted);
}

#[test]
fn a_driver_or_video_not_served_is_warned_of_once() {
    // Each is answered every time, and warned of on standard error the first time only.
    let none = CreateDeviceFlag::default();
    for _ in 0..2 {
        assert_eq!(device_arguments(false, D3D_DRIVER_TYPE_WARP, Hmodule::default(), none, &[], D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
        assert_eq!(device_arguments(false, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), D3D11_CREATE_DEVICE_VIDEO_SUPPORT, &[], D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    }
    assert!(warned(NOT_HARDWARE) && warned(NO_VIDEO));
    assert!(!warn_once(NOT_HARDWARE) && !warn_once(NO_VIDEO));
    let own = "a warning of this test's own";
    assert!(!warned(own));
    assert!(warn_once(own));
    assert!(warned(own));
    assert!(!warn_once(own));
}

/// R8G8B8A8_UNORM's texels are 4 bytes.
const TEXEL: u32 = 4;

/// A staging texture of R8G8B8A8_UNORM the CPU reads and writes, of one level: `width` x `height`, `layers` of them.
fn staging_2d(width: u32, height: u32, layers: u32) -> Texture2DDesc {
    Texture2DDesc {
        width,
        height,
        mip_levels: 1,
        array_size: layers,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        sample_desc: SampleDesc { count: 1, quality: 0 },
        usage: D3D11_USAGE_STAGING,
        bind_flags: 0,
        cpu_access_flags: (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned(),
        misc_flags: 0,
    }
}

/// A 2D description in the front's terms, field by field (D3D11_TEXTURE2D_DESC's own numbers).
fn front_2d(d: &Texture2DDesc) -> wcontainers_direct3d_11_translated::desc::TextureDesc {
    wcontainers_direct3d_11_translated::desc::TextureDesc {
        dimension: wcontainers_direct3d_11_translated::desc::TexDim::D2,
        width: d.width,
        height: d.height,
        depth: 1,
        mip_levels: d.mip_levels,
        array_size: d.array_size,
        format: d.format.0.cast_unsigned(),
        sample_count: d.sample_desc.count,
        sample_quality: d.sample_desc.quality,
        usage: d.usage.0.cast_unsigned(),
        bind_flags: d.bind_flags,
        cpu_access_flags: d.cpu_access_flags,
        misc_flags: d.misc_flags,
    }
}

/// The rows a Map lent, each `row` bytes long, at its row pitch.
fn rows_of(mapped: &wcontainers_direct3d_11::structures::MappedSubresource<MappedBytes>, rows: u32, row: u32) -> Vec<u8> {
    let held = mapped.data.held();
    (0..rows).flat_map(|y| held[(y * mapped.row_pitch) as usize..][..row as usize].to_vec()).collect()
}

/// The rows of subresource 0 of a staging texture of the front, mapped for reading.
fn front_rows(front: &mut Front<Recorder>, texture: &Resource<Recorder>, rows: u32, row: u32) -> Vec<u8> {
    let mapped = front.map(texture, 0, map::READ, 0).expect("a staging texture maps for reading");
    let held: Vec<u8> = mapped.data.iter().map(Cell::get).collect();
    front.unmap(texture, 0);
    (0..rows).flat_map(|y| held[(y * mapped.row_pitch) as usize..][..row as usize].to_vec()).collect()
}

#[test]
fn a_2d_texture_holds_its_initial_data_and_answers_its_description() {
    // CreateTexture2D's page: each subresource's data at its row pitch. GetDesc answers the description, GetType
    // D3D11_RESOURCE_DIMENSION_TEXTURE2D, GetDesc1 the undefined layout. Map's page: a staging texture maps for reading,
    // each row at the pitch answered, no shorter than a row.
    let desc = staging_2d(4, 2, 1);
    let row = 4 * TEXEL;
    let (device, _, context) = at_11_0();
    let texture = device.create_texture_2d(&desc, &[SubresourceData { sys_mem: counting(2 * row), sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row }]).expect("a staging texture");
    assert_eq!(texture.get_desc(), desc);
    assert_eq!(texture.get_type(), D3D11_RESOURCE_DIMENSION_TEXTURE2D);
    assert!(texture.get_device() == Some(device.clone()));
    let mapped = context.map(ResourceRef::Texture2D(&texture), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    assert!(mapped.row_pitch >= row && mapped.depth_pitch >= 2 * mapped.row_pitch, "{} {}", mapped.row_pitch, mapped.depth_pitch);
    assert_eq!(rows_of(&mapped, 2, row), counting(2 * row));
    context.unmap(ResourceRef::Texture2D(&texture), 0);
    let mut front = front();
    let bytes = counting(2 * row);
    let made = Resource::Texture(front.create_texture(&front_2d(&desc), &[wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch: row, slice_pitch: 2 * row }]).expect("a staging texture"));
    assert_eq!(front_rows(&mut front, &made, 2, row), counting(2 * row));
}

#[test]
fn initial_data_shorter_than_a_subresource_is_invalid_either_way() {
    // D3D11_SUBRESOURCE_DATA's page: the data holds the subresource's rows at SysMemPitch, its last row whole.
    let desc = staging_2d(4, 2, 1);
    let row = 4 * TEXEL;
    let (device, _, _) = at_11_0();
    let short = SubresourceData { sys_mem: counting(2 * row - 1), sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row };
    assert_eq!(device.create_texture_2d(&desc, &[short]).err(), Some(E_INVALIDARG));
    // A pitch past the row: the last row starts a pitch on.
    let wide = SubresourceData { sys_mem: counting(row + 2 * row - 1), sys_mem_pitch: 2 * row, sys_mem_slice_pitch: 4 * row };
    assert_eq!(device.create_texture_2d(&desc, &[wide]).err(), Some(E_INVALIDARG));
    let mut front = front();
    let bytes = counting(2 * row - 1);
    let data = wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch: row, slice_pitch: 2 * row };
    assert!(invalid(front.create_texture(&front_2d(&desc), &[data])));
    let bytes = counting(row + 2 * row - 1);
    let data = wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch: 2 * row, slice_pitch: 4 * row };
    assert!(invalid(front.create_texture(&front_2d(&desc), &[data])));
    // Exactly the subresource's bytes are enough.
    let bytes = counting(row + 2 * row);
    let data = wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch: 2 * row, slice_pitch: 4 * row };
    assert!(front.create_texture(&front_2d(&desc), &[data]).is_ok());
}

#[test]
fn an_update_and_copies_reach_a_texture_read_back() {
    // UpdateSubresource's page: the box's texels from the data at its row pitch. CopyResource copies the whole texture;
    // CopySubresourceRegion the source box to DstX, DstY.
    let row = 4 * TEXEL;
    let target_desc = Texture2DDesc { usage: D3D11_USAGE_DEFAULT, cpu_access_flags: 0, ..staging_2d(4, 2, 1) };
    let (device, _, context) = at_11_0();
    let target = device.create_texture_2d(&target_desc, &[SubresourceData { sys_mem: vec![0; (2 * row) as usize], sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row }]).expect("a texture");
    // Texels 1 and 2 of row 1.
    let region = BoxDesc { left: 1, top: 1, front: 0, right: 3, bottom: 2, back: 1 };
    context.update_subresource(ResourceRef::Texture2D(&target), 0, Some(&region), &[0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7], 2 * TEXEL, 0);
    let mut wanted = vec![0; (2 * row) as usize];
    wanted[(row + TEXEL) as usize..(row + 3 * TEXEL) as usize].copy_from_slice(&[0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7]);
    let whole = device.create_texture_2d(&staging_2d(4, 2, 1), &[]).expect("a staging texture");
    context.copy_resource(ResourceRef::Texture2D(&whole), ResourceRef::Texture2D(&target));
    let mapped = context.map(ResourceRef::Texture2D(&whole), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    assert_eq!(rows_of(&mapped, 2, row), wanted);
    context.unmap(ResourceRef::Texture2D(&whole), 0);
    // Row 1's texels 1 and 2 to texels 0 and 1 of row 0 of a texture of zeros.
    let part = device.create_texture_2d(&staging_2d(4, 2, 1), &[SubresourceData { sys_mem: vec![0; (2 * row) as usize], sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row }]).expect("a staging texture");
    context.copy_subresource_region(ResourceRef::Texture2D(&part), 0, 0, 0, 0, ResourceRef::Texture2D(&target), 0, Some(&region));
    let mapped = context.map(ResourceRef::Texture2D(&part), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    let mut moved = vec![0; (2 * row) as usize];
    moved[..(2 * TEXEL) as usize].copy_from_slice(&[0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7]);
    assert_eq!(rows_of(&mapped, 2, row), moved);
    context.unmap(ResourceRef::Texture2D(&part), 0);
}

#[test]
fn a_1d_and_a_3d_texture_hold_their_data_and_answer_their_descriptions() {
    // CreateTexture1D's and CreateTexture3D's pages: a 1D texture's data is one row; a 3D texture's, its rows at
    // SysMemPitch and slices at SysMemSlicePitch. GetType answers each dimension.
    use wcontainers_direct3d_11::structures::Texture1DDesc;
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    // Each of width, levels and layers its own number.
    let line = Texture1DDesc { width: 8, mip_levels: 1, array_size: 2, format: DXGI_FORMAT_R8G8B8A8_UNORM, usage: D3D11_USAGE_STAGING, bind_flags: 0, cpu_access_flags: access, misc_flags: 0 };
    let volume = volume_4x2x3(D3D11_USAGE_STAGING, access);
    let (device, _, context) = at_11_0();
    let layer = SubresourceData { sys_mem: counting(8 * TEXEL), sys_mem_pitch: 8 * TEXEL, sys_mem_slice_pitch: 0 };
    let one = device.create_texture_1d(&line, &[layer.clone(), layer]).expect("a 1D texture");
    assert_eq!(one.get_desc(), line);
    assert_eq!(one.get_type(), D3D11_RESOURCE_DIMENSION_TEXTURE1D);
    assert!(one.get_device() == Some(device.clone()));
    let mapped = context.map(ResourceRef::Texture1D(&one), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    assert_eq!(rows_of(&mapped, 1, 8 * TEXEL), counting(8 * TEXEL));
    context.unmap(ResourceRef::Texture1D(&one), 0);
    let row = 4 * TEXEL;
    let three = device.create_texture_3d(&volume, &[SubresourceData { sys_mem: counting(6 * row), sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row }]).expect("a 3D texture");
    assert_eq!(three.get_desc(), volume);
    let layout = three.get_desc1();
    assert_eq!((layout.width, layout.height, layout.depth, layout.texture_layout), (4, 2, 3, D3D11_TEXTURE_LAYOUT_UNDEFINED));
    assert_eq!(three.get_type(), D3D11_RESOURCE_DIMENSION_TEXTURE3D);
    assert!(three.get_device() == Some(device.clone()));
    assert_eq!(slices_of(&context, &three, [4, 2, 3]), counting(6 * row));
}

#[test]
fn a_map_of_a_textures_subresource_past_its_last_is_invalid_either_way() {
    // Map's page: a subresource the resource lacks is E_INVALIDARG; a 2D array of three layers of one level has three
    // (each field of the description its own number: 4 x 2, one level, three layers).
    let desc = staging_2d(4, 2, 3);
    let (device, _, context) = at_11_0();
    let texture = device.create_texture_2d(&desc, &[]).expect("a staging texture");
    assert_eq!(context.map(ResourceRef::Texture2D(&texture), 3, D3D11_MAP_READ, 0).err(), Some(E_INVALIDARG));
    assert!(context.map(ResourceRef::Texture2D(&texture), 2, D3D11_MAP_READ, 0).is_ok());
    context.unmap(ResourceRef::Texture2D(&texture), 2);
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&desc), &[]).expect("a staging texture"));
    assert!(invalid(front.map(&made, 3, map::READ, 0)));
    assert!(front.map(&made, 2, map::READ, 0).is_ok());
    front.unmap(&made, 2);
}

#[test]
fn every_field_of_a_textures_description_is_answered_as_given() {
    // GetDesc's and GetDesc1's pages: the description the texture was made with (its layout the undefined one, the only
    // one CreateTexture2D and CreateTexture3D make). Bound for shader resources and render targets, clamped to a level
    // (D3D11_RESOURCE_MISC_RESOURCE_CLAMP), two levels and three layers, so that no field is its type's default, and each
    // number of a size its own (one field answered for another is seen).
    use wcontainers_direct3d_11::enumerations::{D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_RESOURCE_MISC_RESOURCE_CLAMP};
    use wcontainers_direct3d_11::structures::{Texture1DDesc, Texture2DDesc1, Texture3DDesc, Texture3DDesc1};
    let bind = (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0).cast_unsigned();
    let misc = D3D11_RESOURCE_MISC_RESOURCE_CLAMP.0.cast_unsigned();
    let (device, _, _) = at_11_0();
    let line = Texture1DDesc { width: 8, mip_levels: 2, array_size: 3, format: DXGI_FORMAT_R8G8B8A8_UNORM, usage: D3D11_USAGE_DEFAULT, bind_flags: bind, cpu_access_flags: 0, misc_flags: misc };
    assert_eq!(device.create_texture_1d(&line, &[]).expect("a 1D texture").get_desc(), line);
    let plane = Texture2DDesc { bind_flags: bind, misc_flags: misc, ..array_8x4(D3D11_USAGE_DEFAULT, 0) };
    let made = device.create_texture_2d(&plane, &[]).expect("a 2D texture");
    assert_eq!(made.get_desc(), plane);
    let wanted = Texture2DDesc1 {
        width: plane.width,
        height: plane.height,
        mip_levels: plane.mip_levels,
        array_size: plane.array_size,
        format: plane.format,
        sample_desc: plane.sample_desc,
        usage: plane.usage,
        bind_flags: plane.bind_flags,
        cpu_access_flags: plane.cpu_access_flags,
        misc_flags: plane.misc_flags,
        texture_layout: D3D11_TEXTURE_LAYOUT_UNDEFINED,
    };
    assert_eq!(made.get_desc1(), wanted);
    let read = array_8x4(D3D11_USAGE_STAGING, (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned());
    let made = device.create_texture_2d(&read, &[]).expect("a staging texture");
    assert_eq!(made.get_desc(), read);
    let wanted_read = Texture2DDesc1 {
        width: read.width,
        height: read.height,
        mip_levels: read.mip_levels,
        array_size: read.array_size,
        format: read.format,
        sample_desc: read.sample_desc,
        usage: read.usage,
        bind_flags: read.bind_flags,
        cpu_access_flags: read.cpu_access_flags,
        misc_flags: read.misc_flags,
        texture_layout: D3D11_TEXTURE_LAYOUT_UNDEFINED,
    };
    assert_eq!(made.get_desc1(), wanted_read);
    let volume = Texture3DDesc { width: 8, height: 4, depth: 3, mip_levels: 2, format: DXGI_FORMAT_R8G8B8A8_UNORM, usage: D3D11_USAGE_DEFAULT, bind_flags: bind, cpu_access_flags: 0, misc_flags: misc };
    let made = device.create_texture_3d(&volume, &[]).expect("a 3D texture");
    assert_eq!(made.get_desc(), volume);
    let wanted = Texture3DDesc1 {
        width: volume.width,
        height: volume.height,
        depth: volume.depth,
        mip_levels: volume.mip_levels,
        format: volume.format,
        usage: volume.usage,
        bind_flags: volume.bind_flags,
        cpu_access_flags: volume.cpu_access_flags,
        misc_flags: volume.misc_flags,
        texture_layout: D3D11_TEXTURE_LAYOUT_UNDEFINED,
    };
    assert_eq!(made.get_desc1(), wanted);
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let staged = Texture3DDesc { usage: D3D11_USAGE_STAGING, bind_flags: 0, cpu_access_flags: access, misc_flags: 0, ..volume };
    let made = device.create_texture_3d(&staged, &[]).expect("a staging 3D texture");
    let wanted_staged = Texture3DDesc1 {
        width: staged.width,
        height: staged.height,
        depth: staged.depth,
        mip_levels: staged.mip_levels,
        format: staged.format,
        usage: staged.usage,
        bind_flags: staged.bind_flags,
        cpu_access_flags: staged.cpu_access_flags,
        misc_flags: staged.misc_flags,
        texture_layout: D3D11_TEXTURE_LAYOUT_UNDEFINED,
    };
    assert_eq!(made.get_desc1(), wanted_staged);
    let staged_line = Texture1DDesc { usage: D3D11_USAGE_STAGING, bind_flags: 0, cpu_access_flags: access, misc_flags: 0, ..line };
    assert_eq!(device.create_texture_1d(&staged_line, &[]).expect("a staging 1D texture").get_desc(), staged_line);
}

#[test]
fn an_update_of_a_3d_texture_takes_its_box_of_slices() {
    // UpdateSubresource's page: the box's front and back are its slices, read at the depth pitch.
    use wcontainers_direct3d_11::structures::Texture3DDesc;
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let volume = volume_4x2x3(D3D11_USAGE_DEFAULT, 0);
    let (device, _, context) = at_11_0();
    let target = device.create_texture_3d(&volume, &[]).expect("a 3D texture");
    let row = 4 * TEXEL;
    context.update_subresource(ResourceRef::Texture3D(&target), 0, None, &vec![0; (6 * row) as usize], row, 2 * row);
    // Texel (1, 1) of slice 1.
    let region = BoxDesc { left: 1, top: 1, front: 1, right: 2, bottom: 2, back: 2 };
    context.update_subresource(ResourceRef::Texture3D(&target), 0, Some(&region), &[0xb0, 0xb1, 0xb2, 0xb3], TEXEL, TEXEL);
    let staged = device.create_texture_3d(&Texture3DDesc { usage: D3D11_USAGE_STAGING, cpu_access_flags: access, ..volume }, &[]).expect("a staging 3D texture");
    context.copy_resource(ResourceRef::Texture3D(&staged), ResourceRef::Texture3D(&target));
    let mapped = context.map(ResourceRef::Texture3D(&staged), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    let held = mapped.data.held();
    let texel = |x: u32, y: u32, z: u32| held[(z * mapped.depth_pitch + y * mapped.row_pitch + x * TEXEL) as usize..][..TEXEL as usize].to_vec();
    assert_eq!(texel(1, 1, 1), vec![0xb0, 0xb1, 0xb2, 0xb3]);
    assert_eq!(texel(1, 1, 0), vec![0; 4]);
    assert_eq!(texel(0, 1, 1), vec![0; 4]);
    assert_eq!(texel(1, 1, 2), vec![0; 4]);
    context.unmap(ResourceRef::Texture3D(&staged), 0);
}

#[test]
fn a_yuy2_textures_initial_data_is_read_as_pixel_pairs() {
    // DXGI_FORMAT_YUY2's page: a pixel pair in four bytes, so a row of 4 pixels is 8 bytes.
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_YUY2;
    let desc = Texture2DDesc { format: DXGI_FORMAT_YUY2, ..staging_2d(4, 2, 1) };
    let (device, _, _) = at_11_0();
    assert!(device.create_texture_2d(&desc, &[SubresourceData { sys_mem: counting(16), sys_mem_pitch: 8, sys_mem_slice_pitch: 16 }]).is_ok());
    assert_eq!(device.create_texture_2d(&desc, &[SubresourceData { sys_mem: counting(15), sys_mem_pitch: 8, sys_mem_slice_pitch: 16 }]).err(), Some(E_INVALIDARG));
    let mut front = front();
    let bytes = counting(16);
    let data = wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch: 8, slice_pitch: 16 };
    assert!(front.create_texture(&front_2d(&desc), &[data]).is_ok());
}

#[test]
fn textures_compare_and_hash_as_their_objects_and_one_let_go_is_gone() {
    // COM's identity: an object equals itself and its clones and no other; equal objects hash alike (std's Hash).
    use std::hash::{BuildHasher, RandomState};
    let state = RandomState::new();
    let (device, _, _) = at_11_0();
    let one = device.create_texture_2d(&staging_2d(4, 2, 1), &[]).expect("a staging texture");
    let other = device.create_texture_2d(&staging_2d(4, 2, 1), &[]).expect("a staging texture");
    let twin = one.clone();
    assert!(twin == one);
    assert!(other != one);
    assert_eq!(state.hash_one(&one), state.hash_one(&twin));
    assert_eq!(device.0.resources_held(), Some(2));
    drop(one);
    assert_eq!(device.0.resources_held(), Some(2));
    drop(twin);
    assert_eq!(device.0.resources_held(), Some(1));
    drop(other);
    assert_eq!(device.0.resources_held(), Some(0));
}

#[test]
fn a_multisampled_textures_count_and_standard_pattern_are_answered() {
    // DXGI_SAMPLE_DESC's page: a count of 4 and the quality D3D11_STANDARD_MULTISAMPLE_PATTERN, which a multisampled
    // render target of one level may take; GetDesc and GetDesc1 answer both.
    use wcontainers_direct3d_11::enumerations::{D3D11_BIND_RENDER_TARGET, D3D11_STANDARD_MULTISAMPLE_PATTERN};
    let desc = Texture2DDesc {
        sample_desc: SampleDesc { count: 4, quality: D3D11_STANDARD_MULTISAMPLE_PATTERN.0.cast_unsigned() },
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_RENDER_TARGET.0.cast_unsigned(),
        cpu_access_flags: 0,
        // 8 x 2 and 4 samples, each its own number; one level and one layer, as a multisampled texture of this front is.
        ..staging_2d(8, 2, 1)
    };
    let (device, _, _) = at_11_0();
    let made = device.create_texture_2d(&desc, &[]).expect("a multisampled render target");
    assert_eq!(made.get_desc(), desc);
    assert_eq!(made.get_desc1().sample_desc, desc.sample_desc);
}

#[test]
fn initial_data_longer_than_the_buffer_is_cut_to_it_either_way() {
    // CreateBuffer's page: the buffer takes ByteWidth bytes of the initial data.
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&staging(16), Some(&initial(counting(20)))).expect("a staging buffer");
    assert_eq!(read(&context, &buffer), counting(16));
    let mut front = front();
    let made = Resource::Buffer(front.create_buffer(&front_desc(&staging(16)), Some(&counting(20))).expect("a staging buffer"));
    let mapped = front.map(&made, 0, map::READ, 0).expect("a staging buffer maps for reading");
    assert_eq!(mapped.data.iter().map(Cell::get).collect::<Vec<_>>(), counting(16));
    front.unmap(&made, 0);
}

#[test]
fn an_update_reads_its_rows_and_slices_at_the_pitches_given() {
    // UpdateSubresource's page: row r of slice s of the box starts at s * SrcDepthPitch + r * SrcRowPitch of the data.
    use wcontainers_direct3d_11::structures::Texture3DDesc;
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let volume = volume_4x2x3(D3D11_USAGE_DEFAULT, 0);
    let (device, _, context) = at_11_0();
    let target = device.create_texture_3d(&volume, &[]).expect("a 3D texture");
    let row = 4 * TEXEL;
    // Rows padded by 4 bytes, slices by 4 more: row pitch 20, depth pitch 44.
    let (row_pitch, depth_pitch) = (row + 4, 2 * (row + 4) + 4);
    let data = counting(3 * depth_pitch);
    context.update_subresource(ResourceRef::Texture3D(&target), 0, None, &data, row_pitch, depth_pitch);
    let staged = device.create_texture_3d(&Texture3DDesc { usage: D3D11_USAGE_STAGING, cpu_access_flags: access, ..volume }, &[]).expect("a staging 3D texture");
    context.copy_resource(ResourceRef::Texture3D(&staged), ResourceRef::Texture3D(&target));
    let mapped = context.map(ResourceRef::Texture3D(&staged), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    let held = mapped.data.held();
    for (z, y) in (0..3).flat_map(|z| (0..2).map(move |y| (z, y))) {
        let got = &held[(z * mapped.depth_pitch + y * mapped.row_pitch) as usize..][..row as usize];
        let wanted = &data[(z * depth_pitch + y * row_pitch) as usize..][..row as usize];
        assert_eq!(got, wanted, "row {y} of slice {z}");
    }
    context.unmap(ResourceRef::Texture3D(&staged), 0);
}

#[test]
fn every_dxgi_export_refuses_and_no_dxgi_object_is_made() {
    // This front serves none of DXGI: each of dxgi.dll's six exports the metadata names (the generated DXGI suite calls
    // each) refuses, and no object of DXGI's own kinds is made, so no method of one is called.
    let refused = [format!("Err({:#x})", E_NOTIMPL.0.cast_unsigned()), format!("Err({E_NOTIMPL:?})")];
    let answers = wcontainers_directx_graphics_infrastructure_conformance::drives::every_answer_of(&wcontainers_directx_graphics_infrastructure_conformance::suite(), api());
    let mut exports = 0;
    for line in &answers {
        assert!(!line.ends_with(": panicked"), "{line}");
        let Some((place, answer)) = line.split_once(" -> ") else {
            assert!(line.ends_with(": not called, for want of an object"), "{line}");
            continue;
        };
        assert!(!place.contains(" on "), "{line}");
        exports += 1;
        let refuses = if answer.starts_with("Err(") || answer.starts_with("Ok(") { refused.iter().any(|refused| answer == refused) } else { holds_nothing(place, answer) };
        assert!(refuses, "{line}");
    }
    assert_eq!(exports, 6, "{answers:?}");
}

#[test]
fn a_texture_update_given_fewer_bytes_than_its_box_writes_nothing() {
    // UpdateSubresource's page: the box's rows at SrcRowPitch, its last row whole; fewer bytes are no update.
    let row = 4 * TEXEL;
    let target_desc = Texture2DDesc { usage: D3D11_USAGE_DEFAULT, cpu_access_flags: 0, ..staging_2d(4, 2, 1) };
    let (device, _, context) = at_11_0();
    let target = device.create_texture_2d(&target_desc, &[SubresourceData { sys_mem: vec![0; (2 * row) as usize], sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row }]).expect("a texture");
    // Two rows of two texels at a pitch of 12: 12 + 8 bytes.
    let region = BoxDesc { left: 0, top: 0, front: 0, right: 2, bottom: 2, back: 1 };
    context.update_subresource(ResourceRef::Texture2D(&target), 0, Some(&region), &counting(19), 12, 0);
    let read_back = |target: &ServedTexture2D<Translated<Recorder>>| {
        let whole = device.create_texture_2d(&staging_2d(4, 2, 1), &[]).expect("a staging texture");
        context.copy_resource(ResourceRef::Texture2D(&whole), ResourceRef::Texture2D(target));
        let mapped = context.map(ResourceRef::Texture2D(&whole), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
        let rows = rows_of(&mapped, 2, row);
        context.unmap(ResourceRef::Texture2D(&whole), 0);
        rows
    };
    assert_eq!(read_back(&target), vec![0; (2 * row) as usize]);
    context.update_subresource(ResourceRef::Texture2D(&target), 0, Some(&region), &counting(20), 12, 0);
    let mut wanted = vec![0; (2 * row) as usize];
    wanted[..8].copy_from_slice(&counting(20)[..8]);
    wanted[row as usize..row as usize + 8].copy_from_slice(&counting(20)[12..20]);
    assert_eq!(read_back(&target), wanted);
    let mut front = front();
    let bytes = vec![0; (2 * row) as usize];
    let made = Resource::Texture(front.create_texture(&front_2d(&target_desc), &[wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch: row, slice_pitch: 2 * row }]).expect("a texture"));
    let front_region = wcontainers_direct3d_11_translated::desc::Box3 { left: 0, top: 0, front: 0, right: 2, bottom: 2, back: 1 };
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&made, 0, Some(&front_region), 12, 0), Some(20));
    assert!(invalid(front.update_subresource(&made, 0, Some(&front_region), &counting(19), 12, 0)));
}

#[test]
fn each_levels_initial_data_is_as_long_as_that_level() {
    // D3D11_SUBRESOURCE_DATA's page: subresource 1 of a texture of two levels is level 1, half as wide and high: of an
    // 8 x 4 texture, 4 x 2 texels, two rows of 16 bytes.
    let desc = Texture2DDesc { width: 8, height: 4, mip_levels: 2, ..staging_2d(8, 4, 1) };
    let row = 8 * TEXEL;
    let level_0 = SubresourceData { sys_mem: counting(4 * row), sys_mem_pitch: row, sys_mem_slice_pitch: 4 * row };
    let level_1 = |length: u32, pitch: u32| SubresourceData { sys_mem: counting(length), sys_mem_pitch: pitch, sys_mem_slice_pitch: length };
    let (device, _, _) = at_11_0();
    assert!(device.create_texture_2d(&desc, &[level_0.clone(), level_1(8 * TEXEL, 4 * TEXEL)]).is_ok());
    assert_eq!(device.create_texture_2d(&desc, &[level_0, level_1(8 * TEXEL - 1, 4 * TEXEL)]).err(), Some(E_INVALIDARG));
    // A 3D texture's level 1 of a 4 x 2 x 3 one is 2 x 1 x 1.
    use wcontainers_direct3d_11::structures::Texture3DDesc;
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let volume = Texture3DDesc { mip_levels: 2, ..volume_4x2x3(D3D11_USAGE_STAGING, access) };
    let row = 4 * TEXEL;
    let slices = SubresourceData { sys_mem: counting(6 * row), sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row };
    assert!(device.create_texture_3d(&volume, &[slices.clone(), level_1(2 * TEXEL, 2 * TEXEL)]).is_ok());
    assert_eq!(device.create_texture_3d(&volume, &[slices, level_1(2 * TEXEL - 1, 2 * TEXEL)]).err(), Some(E_INVALIDARG));
}

/// A 3D description in the front's terms, field by field (D3D11_TEXTURE3D_DESC's own numbers).
fn front_3d(d: &wcontainers_direct3d_11::structures::Texture3DDesc) -> wcontainers_direct3d_11_translated::desc::TextureDesc {
    wcontainers_direct3d_11_translated::desc::TextureDesc {
        dimension: wcontainers_direct3d_11_translated::desc::TexDim::D3,
        width: d.width,
        height: d.height,
        depth: d.depth,
        mip_levels: d.mip_levels,
        array_size: 1,
        format: d.format.0.cast_unsigned(),
        sample_count: 1,
        sample_quality: 0,
        usage: d.usage.0.cast_unsigned(),
        bind_flags: d.bind_flags,
        cpu_access_flags: d.cpu_access_flags,
        misc_flags: d.misc_flags,
    }
}

/// A 3D texture of R8G8B8A8_UNORM, 4 x 2 x 3 texels of one level, of `usage` and the CPU's access `access`.
///
/// Each of width, height and depth is its own number, so that one read for another is seen.
fn volume_4x2x3(usage: Usage, access: u32) -> wcontainers_direct3d_11::structures::Texture3DDesc {
    wcontainers_direct3d_11::structures::Texture3DDesc {
        width: 4,
        height: 2,
        depth: 3,
        mip_levels: 1,
        format: DXGI_FORMAT_R8G8B8A8_UNORM,
        usage,
        bind_flags: 0,
        cpu_access_flags: access,
        misc_flags: 0,
    }
}

/// Every texel of subresource 0 of a staging 3D texture of `width` x `height` x `depth`, read through a Map for reading.
///
/// Slice by slice and row by row, at the pitches the Map answers.
fn slices_of(context: &ServedDeviceContext<Translated<Recorder>>, texture: &wcontainers_direct3d_11_served::ServedTexture3D<Translated<Recorder>>, [width, height, depth]: [u32; 3]) -> Vec<u8> {
    let mapped = context.map(ResourceRef::Texture3D(texture), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
    let held = mapped.data.held();
    context.unmap(ResourceRef::Texture3D(texture), 0);
    let row = width * TEXEL;
    (0..depth).flat_map(|z| (0..height).map(move |y| z * mapped.depth_pitch + y * mapped.row_pitch)).flat_map(|at| held[at as usize..][..row as usize].to_vec()).collect()
}

#[test]
fn a_3d_update_and_3d_initial_data_short_in_a_later_slice_are_invalid_either_way() {
    // UpdateSubresource's and D3D11_SUBRESOURCE_DATA's pages: a 3D subresource's data is its slices at the depth (slice)
    // pitch, each slice its rows at the row pitch, the last row of the last slice whole. Of a 4 x 2 x 3 texture at a row
    // pitch of 16 and a depth pitch of 32: 2 * 32 + 16 + 16 = 96 bytes; 95 are too few, short in slice 2 alone.
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let row = 4 * TEXEL;
    let (row_pitch, depth_pitch) = (row, 2 * row);
    let whole = 2 * depth_pitch + row_pitch + row;
    assert_eq!(whole, 96);
    let (device, _, context) = at_11_0();
    // Initial data.
    let staged = volume_4x2x3(D3D11_USAGE_STAGING, access);
    let short = SubresourceData { sys_mem: counting(whole - 1), sys_mem_pitch: row_pitch, sys_mem_slice_pitch: depth_pitch };
    assert_eq!(device.create_texture_3d(&staged, &[short]).err(), Some(E_INVALIDARG));
    let enough = SubresourceData { sys_mem: counting(whole), sys_mem_pitch: row_pitch, sys_mem_slice_pitch: depth_pitch };
    let made = device.create_texture_3d(&staged, &[enough]).expect("a staging 3D texture");
    assert_eq!(slices_of(&context, &made, [4, 2, 3]), counting(whole));
    // An update of the whole subresource.
    let target = device.create_texture_3d(&volume_4x2x3(D3D11_USAGE_DEFAULT, 0), &[SubresourceData { sys_mem: vec![0; whole as usize], sys_mem_pitch: row_pitch, sys_mem_slice_pitch: depth_pitch }]).expect("a 3D texture");
    let read_back = |target| {
        let copy = device.create_texture_3d(&staged, &[]).expect("a staging 3D texture");
        context.copy_resource(ResourceRef::Texture3D(&copy), ResourceRef::Texture3D(target));
        slices_of(&context, &copy, [4, 2, 3])
    };
    context.update_subresource(ResourceRef::Texture3D(&target), 0, None, &counting(whole - 1), row_pitch, depth_pitch);
    assert_eq!(read_back(&target), vec![0; whole as usize]);
    context.update_subresource(ResourceRef::Texture3D(&target), 0, None, &counting(whole), row_pitch, depth_pitch);
    assert_eq!(read_back(&target), counting(whole));
    // A box of all three slices, one texel wide and one row high: 2 * 32 + 4 bytes.
    let column = BoxDesc { left: 3, top: 1, front: 0, right: 4, bottom: 2, back: 3 };
    context.update_subresource(ResourceRef::Texture3D(&target), 0, Some(&column), &[0xc0; 67], TEXEL, depth_pitch);
    assert_eq!(read_back(&target), counting(whole));
    // The front's way in.
    let mut front = front();
    let bytes = counting(whole - 1);
    let data = wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &bytes, row_pitch, slice_pitch: depth_pitch };
    assert!(invalid(front.create_texture(&front_3d(&staged), &[data])));
    let made = Resource::Texture(front.create_texture(&front_3d(&volume_4x2x3(D3D11_USAGE_DEFAULT, 0)), &[]).expect("a 3D texture"));
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&made, 0, None, row_pitch, depth_pitch), Some(whole as usize));
    let front_column = wcontainers_direct3d_11_translated::desc::Box3 { left: 3, top: 1, front: 0, right: 4, bottom: 2, back: 3 };
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&made, 0, Some(&front_column), TEXEL, depth_pitch), Some(68));
    assert!(invalid(front.update_subresource(&made, 0, None, &counting(whole - 1), row_pitch, depth_pitch)));
    assert!(invalid(front.update_subresource(&made, 0, Some(&front_column), &[0xc0; 67], TEXEL, depth_pitch)));
}

/// A 2D array of R8G8B8A8_UNORM, 8 x 4 texels, two levels, three layers, of `usage` and the CPU's access `access`.
///
/// Each of width, height, levels and layers is its own number.
fn array_8x4(usage: Usage, access: u32) -> Texture2DDesc {
    Texture2DDesc { width: 8, height: 4, mip_levels: 2, array_size: 3, usage, cpu_access_flags: access, ..staging_2d(8, 4, 3) }
}

#[test]
fn an_array_short_in_a_later_layer_is_invalid_either_way() {
    // D3D11_SUBRESOURCE_DATA's and D3D11CalcSubresource's pages: subresource MipSlice + ArraySlice * MipLevels, so of an
    // array of two levels subresource 2 is layer 1's level 0, 8 x 4 texels: 3 * 32 + 32 = 128 bytes at a pitch of 32, and
    // subresource 3 its level 1, 4 x 2 texels: 16 + 16 = 32 bytes at a pitch of 16.
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let desc = array_8x4(D3D11_USAGE_STAGING, access);
    let (level_0, level_1) = (8 * TEXEL, 4 * TEXEL);
    let data = |length: u32, pitch: u32| SubresourceData { sys_mem: counting(length), sys_mem_pitch: pitch, sys_mem_slice_pitch: 4 * pitch };
    let every = |short_at: usize| -> Vec<SubresourceData> {
        (0..6_usize).map(|sub| {
            let (length, pitch) = if sub.is_multiple_of(2) { (4 * level_0, level_0) } else { (2 * level_1, level_1) };
            data(length - u32::from(sub == short_at), pitch)
        }).collect()
    };
    let (device, _, context) = at_11_0();
    for short_at in 0..6 {
        assert_eq!(device.create_texture_2d(&desc, &every(short_at)).err(), Some(E_INVALIDARG), "subresource {short_at} short");
    }
    let made = device.create_texture_2d(&desc, &every(usize::MAX)).expect("a staging array");
    let mapped = context.map(ResourceRef::Texture2D(&made), 2, D3D11_MAP_READ, 0).expect("layer 1 maps for reading");
    assert_eq!(rows_of(&mapped, 4, level_0), counting(4 * level_0));
    context.unmap(ResourceRef::Texture2D(&made), 2);
    // An update of layer 1's level 0, whole: 128 bytes.
    let target = device.create_texture_2d(&array_8x4(D3D11_USAGE_DEFAULT, 0), &[]).expect("an array");
    let zeros = |sub: u32| {
        let (length, pitch) = if sub.is_multiple_of(2) { (4 * level_0, level_0) } else { (2 * level_1, level_1) };
        (vec![0; length as usize], pitch)
    };
    for sub in 0..6 {
        let (bytes, pitch) = zeros(sub);
        context.update_subresource(ResourceRef::Texture2D(&target), sub, None, &bytes, pitch, 0);
    }
    let layer_1 = |target| {
        let copy = device.create_texture_2d(&desc, &[]).expect("a staging array");
        context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(target));
        let mapped = context.map(ResourceRef::Texture2D(&copy), 2, D3D11_MAP_READ, 0).expect("layer 1 maps for reading");
        let rows = rows_of(&mapped, 4, level_0);
        context.unmap(ResourceRef::Texture2D(&copy), 2);
        rows
    };
    context.update_subresource(ResourceRef::Texture2D(&target), 2, None, &counting(4 * level_0 - 1), level_0, 0);
    assert_eq!(layer_1(&target), vec![0; (4 * level_0) as usize]);
    context.update_subresource(ResourceRef::Texture2D(&target), 2, None, &counting(4 * level_0), level_0, 0);
    assert_eq!(layer_1(&target), counting(4 * level_0));
    // The front's way in.
    let mut front = front();
    let short = counting(4 * level_0 - 1);
    let enough = counting(4 * level_0);
    let small = counting(2 * level_1);
    let layers = [
        wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &enough, row_pitch: level_0, slice_pitch: 4 * level_0 },
        wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &small, row_pitch: level_1, slice_pitch: 2 * level_1 },
        wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &short, row_pitch: level_0, slice_pitch: 4 * level_0 },
        wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &small, row_pitch: level_1, slice_pitch: 2 * level_1 },
        wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &enough, row_pitch: level_0, slice_pitch: 4 * level_0 },
        wcontainers_direct3d_11_translated::desc::SubresourceData { bytes: &small, row_pitch: level_1, slice_pitch: 2 * level_1 },
    ];
    assert!(invalid(front.create_texture(&front_2d(&desc), &layers)));
    let made = Resource::Texture(front.create_texture(&front_2d(&array_8x4(D3D11_USAGE_DEFAULT, 0)), &[]).expect("an array"));
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&made, 2, None, level_0, 0), Some((4 * level_0) as usize));
    assert_eq!(wcontainers_direct3d_11_translated::update_length(&made, 3, None, level_1, 0), Some((2 * level_1) as usize));
    assert!(invalid(front.update_subresource(&made, 2, None, &short, level_0, 0)));
    assert!(invalid(front.update_subresource(&made, 4, None, &short, level_0, 0)));
}

#[test]
fn a_map_for_writing_with_no_overwrite_keeps_the_rest_either_way() {
    // D3D11_MAP's page: D3D11_MAP_WRITE_NO_OVERWRITE maps a dynamic buffer for writing, its contents kept (the program
    // promises not to overwrite what the GPU uses), so the bytes not written keep what the buffer held.
    use wcontainers_direct3d_11::enumerations::{D3D11_MAP_WRITE_NO_OVERWRITE, D3D11_USAGE_DYNAMIC};
    let dynamic = desc(16, D3D11_USAGE_DYNAMIC, D3D11_CPU_ACCESS_WRITE.0.cast_unsigned());
    let (device, _, context) = at_11_0();
    let buffer = device.create_buffer(&dynamic, Some(&initial(counting(16)))).expect("a dynamic buffer");
    let mut mapped = context.map(ResourceRef::Buffer(&buffer), 0, D3D11_MAP_WRITE_NO_OVERWRITE, 0).expect("a dynamic buffer maps with no overwrite");
    mapped.data.write_at(&mut MemoryWriter::new(), 4, &[0xaa, 0xbb]);
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    let mut wanted = counting(16);
    wanted[4..6].copy_from_slice(&[0xaa, 0xbb]);
    assert_eq!(read_copy(&device, &context, &buffer), wanted);
    let mut front = front();
    let made = front.create_buffer(&front_desc(&dynamic), Some(&counting(16))).expect("a dynamic buffer");
    let resource = Resource::Buffer(Rc::clone(&made));
    let mapped = front.map(&resource, 0, map::WRITE_NO_OVERWRITE, 0).expect("a dynamic buffer maps with no overwrite");
    mapped.data[4].set(0xaa);
    mapped.data[5].set(0xbb);
    front.unmap(&resource, 0);
    assert_eq!(front_read(&mut front, &made), wanted);
}

#[test]
fn a_later_subresource_mapped_for_writing_holds_what_was_written_either_way() {
    // Map's and Unmap's pages: a Map of subresource 2 lends that subresource's memory, and its Unmap keeps what the
    // program wrote there; subresource 0 keeps its own bytes.
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let desc = array_8x4(D3D11_USAGE_STAGING, access);
    let (level_0, level_1) = (8 * TEXEL, 4 * TEXEL);
    let data: Vec<SubresourceData> = (0..6_u32).map(|sub| {
        let (length, pitch) = if sub.is_multiple_of(2) { (4 * level_0, level_0) } else { (2 * level_1, level_1) };
        SubresourceData { sys_mem: vec![0; length as usize], sys_mem_pitch: pitch, sys_mem_slice_pitch: 4 * pitch }
    }).collect();
    let (device, _, context) = at_11_0();
    let made = device.create_texture_2d(&desc, &data).expect("a staging array");
    let mut mapped = context.map(ResourceRef::Texture2D(&made), 2, D3D11_MAP_WRITE, 0).expect("layer 1 maps for writing");
    mapped.data.write_at(&mut MemoryWriter::new(), u64::from(mapped.row_pitch), &[0xd0, 0xd1, 0xd2, 0xd3]);
    context.unmap(ResourceRef::Texture2D(&made), 2);
    let rows = |sub| {
        let mapped = context.map(ResourceRef::Texture2D(&made), sub, D3D11_MAP_READ, 0).expect("maps for reading");
        let rows = rows_of(&mapped, 4, level_0);
        context.unmap(ResourceRef::Texture2D(&made), sub);
        rows
    };
    let mut wanted = vec![0; (4 * level_0) as usize];
    wanted[level_0 as usize..][..4].copy_from_slice(&[0xd0, 0xd1, 0xd2, 0xd3]);
    assert_eq!(rows(2), wanted);
    assert_eq!(rows(0), vec![0; (4 * level_0) as usize]);
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&desc), &[]).expect("a staging array"));
    let mapped = front.map(&made, 2, map::WRITE, 0).expect("layer 1 maps for writing");
    let at = mapped.row_pitch as usize;
    for (offset, byte) in [0xd0, 0xd1, 0xd2, 0xd3].into_iter().enumerate() {
        mapped.data[at + offset].set(byte);
    }
    front.unmap(&made, 2);
    let mapped = front.map(&made, 2, map::READ, 0).expect("layer 1 maps for reading");
    assert_eq!(mapped.data[at..at + 4].iter().map(Cell::get).collect::<Vec<_>>(), vec![0xd0, 0xd1, 0xd2, 0xd3]);
    front.unmap(&made, 2);
}

#[test]
fn a_list_of_no_feature_levels_is_the_default_list_either_way() {
    // D3D11CreateDevice's page: with no list, Direct3D's default list, 11_0 first. A list of no levels is the same answer
    // both ways in: the generated traits carry no list as a list of none, and directx passes the program's list of none
    // as it is.
    let (device, level, _) = create(&api(), CreateDeviceFlag::default(), &[]).expect("a device at the default list");
    assert_eq!((level, device.get_feature_level()), (D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_0));
    let asked = device_arguments(false, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), CreateDeviceFlag::default(), &[], D3D11_SDK_VERSION).expect("the default list");
    assert_eq!(asked.levels, Vec::<u32>::new());
    let front = Front::new(Recorder::new(None), &asked.levels).expect("a front at the default list");
    assert_eq!(front.feature_level(), D3D_FEATURE_LEVEL_11_0.0.cast_unsigned());
}

#[test]
fn an_update_and_a_copy_take_each_edge_of_their_box() {
    // D3D11_BOX's page: left, top and front are the first texel, column and slice in; right, bottom and back the first
    // past. Each edge its own number (left 5, top 2, front 0, right 7, bottom 3, back 1), so that one edge read for
    // another is seen: of an 8 x 4 texture, texels 5 and 6 of row 2.
    let row = 8 * TEXEL;
    let access = (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned();
    let plane = |usage, access| Texture2DDesc { mip_levels: 1, array_size: 1, usage, cpu_access_flags: access, ..staging_2d(8, 4, 1) };
    let zeros = || [SubresourceData { sys_mem: vec![0; (4 * row) as usize], sys_mem_pitch: row, sys_mem_slice_pitch: 4 * row }];
    let (device, _, context) = at_11_0();
    let target = device.create_texture_2d(&plane(D3D11_USAGE_DEFAULT, 0), &zeros()).expect("a texture");
    let region = BoxDesc { left: 5, top: 2, front: 0, right: 7, bottom: 3, back: 1 };
    let texels = [0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7];
    context.update_subresource(ResourceRef::Texture2D(&target), 0, Some(&region), &texels, 2 * TEXEL, 0);
    let rows = |texture: &ServedTexture2D<Translated<Recorder>>| {
        let copy = device.create_texture_2d(&plane(D3D11_USAGE_STAGING, access), &[]).expect("a staging texture");
        context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(texture));
        let mapped = context.map(ResourceRef::Texture2D(&copy), 0, D3D11_MAP_READ, 0).expect("a staging texture maps for reading");
        let rows = rows_of(&mapped, 4, row);
        context.unmap(ResourceRef::Texture2D(&copy), 0);
        rows
    };
    let mut wanted = vec![0; (4 * row) as usize];
    wanted[(2 * row + 5 * TEXEL) as usize..][..texels.len()].copy_from_slice(&texels);
    assert_eq!(rows(&target), wanted);
    // The same box copied to texel 1 of row 3 of a texture of zeros.
    let part = device.create_texture_2d(&plane(D3D11_USAGE_DEFAULT, 0), &zeros()).expect("a texture");
    context.copy_subresource_region(ResourceRef::Texture2D(&part), 0, 1, 3, 0, ResourceRef::Texture2D(&target), 0, Some(&region));
    let mut moved = vec![0; (4 * row) as usize];
    moved[(3 * row + TEXEL) as usize..][..texels.len()].copy_from_slice(&texels);
    assert_eq!(rows(&part), moved);
}

/// A render target view's description of `dimension` and union words `[first, second, third]`.
///
/// Every member is read from the same words, as D3D11_RENDER_TARGET_VIEW_DESC's union holds them (each member's fields
/// in order from word 0).
fn target_view(format: wcontainers_directx_graphics_infrastructure_interface::enumerations::Format, dimension: wcontainers_direct3d_11::enumerations::RtvDimension, [first, second, third]: [u32; 3]) -> wcontainers_direct3d_11::structures::RenderTargetViewDesc {
    use wcontainers_direct3d_11::structures::*;
    RenderTargetViewDesc {
        format,
        view_dimension: dimension,
        anonymous: RenderTargetViewDescAnonymous {
            buffer: BufferRtv { anonymous1: BufferRtvAnonymous1 { first_element: first, element_offset: first }, anonymous2: BufferRtvAnonymous2 { num_elements: second, element_width: second } },
            texture_1d: Tex1DRtv { mip_slice: first },
            texture_1d_array: Tex1DArrayRtv { mip_slice: first, first_array_slice: second, array_size: third },
            texture_2d: Tex2DRtv { mip_slice: first },
            texture_2d_array: Tex2DArrayRtv { mip_slice: first, first_array_slice: second, array_size: third },
            texture_2dms: Tex2DmsRtv { unused_field_nothing_to_define: first },
            texture_2dms_array: Tex2DmsArrayRtv { first_array_slice: first, array_size: second },
            texture_3d: Tex3DRtv { mip_slice: first, first_w_slice: second, w_size: third },
        },
    }
}

/// A render target of R8G8B8A8_UNORM a shader reads too: 8 x 4 texels, three levels, five layers (each field its own
/// number).
fn target_8x4() -> Texture2DDesc {
    use wcontainers_direct3d_11::enumerations::{D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE};
    Texture2DDesc {
        mip_levels: 3,
        array_size: 5,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0).cast_unsigned(),
        cpu_access_flags: 0,
        ..staging_2d(8, 4, 5)
    }
}

#[test]
fn a_render_target_view_answers_its_description_resource_and_device_either_way() {
    // D3D11_RENDER_TARGET_VIEW_DESC's page: a 2D array's view names MipSlice, FirstArraySlice and ArraySize, the first
    // three words of the union; a 3D texture's MipSlice, FirstWSlice and WSize; a buffer's FirstElement and
    // NumElements. GetDesc answers the description, GetResource the resource viewed, GetDevice the device. Each number
    // its own: level 2, layers 1 to 3.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11::{RenderTargetView as _, ResourceObject, View as _};
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_R32_FLOAT;
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&target_8x4(), &[]).expect("a render target");
    let asked = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [2, 1, 3]);
    let view = device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&asked)).expect("a render target view");
    assert_eq!(view.get_desc(), asked);
    assert!(matches!(view.get_resource(), Some(ResourceObject::Texture2D(viewed)) if viewed == texture));
    assert!(view.get_device() == Some(device.clone()));
    // With no description: the whole of the first level, every layer, as a 2D array.
    let whole = device.create_render_target_view(ResourceRef::Texture2D(&texture), None).expect("a render target view");
    assert_eq!(whole.get_desc(), target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, 0, 5]));
    // A 3D texture's slices 1 and 2 of level 0.
    let volume = device.create_texture_3d(&wcontainers_direct3d_11::structures::Texture3DDesc { bind_flags: D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), ..volume_4x2x3(D3D11_USAGE_DEFAULT, 0) }, &[]).expect("a 3D render target");
    let slices = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE3D, [0, 1, 2]);
    let view = device.create_render_target_view(ResourceRef::Texture3D(&volume), Some(&slices)).expect("a view of slices");
    assert_eq!(view.get_desc(), slices);
    // A buffer's elements 1 and 2 of R32_FLOAT, answered as given.
    let elements = BufferDesc { bind_flags: D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), ..desc(16, D3D11_USAGE_DEFAULT, 0) };
    let buffer = device.create_buffer(&elements, None).expect("a buffer drawn into");
    let span = target_view(DXGI_FORMAT_R32_FLOAT, D3D11_RTV_DIMENSION_BUFFER, [1, 2, 0]);
    let view = device.create_render_target_view(ResourceRef::Buffer(&buffer), Some(&span)).expect("a view of elements");
    assert_eq!(view.get_desc(), span);
    assert!(matches!(view.get_resource(), Some(ResourceObject::Buffer(viewed)) if viewed == buffer));
    // The front's way in, as directx/src/com reads the same words.
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim};
    use wcontainers_direct3d_11_translated::views::{Target, render_target, render_target_back};
    let format = DXGI_FORMAT_R8G8B8A8_UNORM.0.cast_unsigned();
    let named = render_target(format, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [2, 1, 3]).expect("a 2D array's description");
    let wanted = ViewDesc { format, dimension: ViewDim::Texture2DArray, first_mip: 2, mip_count: 1, first_layer: 1, layer_count: 3, read_only: 0 };
    assert_eq!(named, Target::Texture(wanted));
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&target_8x4()), &[]).expect("a render target"));
    let view = front.create_render_target_view(&made, Some(named)).expect("a render target view");
    assert_eq!(view.desc, wanted);
    assert_eq!(render_target_back(&view.desc), (D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [2, 1, 3]));
    assert_eq!(render_target(format, D3D11_RTV_DIMENSION_TEXTURE3D, [0, 1, 2]), Ok(Target::Texture(ViewDesc { dimension: ViewDim::Texture3D, first_mip: 0, first_layer: 1, layer_count: 2, ..wanted })));
    assert_eq!(render_target(DXGI_FORMAT_R32_FLOAT.0.cast_unsigned(), D3D11_RTV_DIMENSION_BUFFER, [1, 2, 0]), Ok(Target::Buffer { format: DXGI_FORMAT_R32_FLOAT.0.cast_unsigned(), first: 1, count: 2 }));
}

#[test]
fn each_render_target_view_dimension_reads_its_member_either_way() {
    // D3D11_RENDER_TARGET_VIEW_DESC's page, member by member: TEXTURE1D and TEXTURE2D a MipSlice; their arrays MipSlice,
    // FirstArraySlice, ArraySize; TEXTURE2DMS none; TEXTURE2DMSARRAY FirstArraySlice and ArraySize; TEXTURE3D MipSlice,
    // FirstWSlice, WSize. GetDesc answers each dimension's own member, the other words zero.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim};
    use wcontainers_direct3d_11_translated::views::{Target, render_target, render_target_back};
    let format = 28;
    let view = |dimension, first_mip, first_layer, layer_count| ViewDesc { format, dimension, first_mip, mip_count: 1, first_layer, layer_count, read_only: 0 };
    let rows = [
        (D3D11_RTV_DIMENSION_TEXTURE1D, [5, 6, 7], view(ViewDim::Texture1D, 5, 0, 1), [5, 0, 0]),
        (D3D11_RTV_DIMENSION_TEXTURE1DARRAY, [5, 6, 7], view(ViewDim::Texture1DArray, 5, 6, 7), [5, 6, 7]),
        (D3D11_RTV_DIMENSION_TEXTURE2D, [5, 6, 7], view(ViewDim::Texture2D, 5, 0, 1), [5, 0, 0]),
        (D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [5, 6, 7], view(ViewDim::Texture2DArray, 5, 6, 7), [5, 6, 7]),
        (D3D11_RTV_DIMENSION_TEXTURE2DMS, [5, 6, 7], view(ViewDim::Texture2DMS, 0, 0, 1), [0, 0, 0]),
        (D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY, [5, 6, 7], view(ViewDim::Texture2DMSArray, 0, 5, 6), [5, 6, 0]),
        (D3D11_RTV_DIMENSION_TEXTURE3D, [5, 6, 7], view(ViewDim::Texture3D, 5, 6, 7), [5, 6, 7]),
    ];
    for (dimension, words, wanted, back) in rows {
        assert_eq!(render_target(format, dimension, words), Ok(Target::Texture(wanted)), "{dimension:?}");
        assert_eq!(render_target_back(&wanted), (dimension, back), "{dimension:?}");
    }
    // A cube, drawn as a 2D array, is answered as one.
    assert_eq!(render_target_back(&view(ViewDim::TextureCube, 5, 6, 7)), (D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [5, 6, 7]));
    assert_eq!(render_target_back(&view(ViewDim::TextureCubeArray, 5, 6, 7)), (D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [5, 6, 7]));
    // No dimension, or one past D3D11_RTV_DIMENSION's last, is invalid.
    for dimension in [D3D11_RTV_DIMENSION_UNKNOWN, RtvDimension(9), RtvDimension(-1)] {
        assert!(invalid(render_target(format, dimension, [5, 6, 7])), "{dimension:?}");
    }
}

#[test]
fn a_render_target_view_the_resource_cannot_have_is_invalid_either_way() {
    // CreateRenderTargetView's page: E_INVALIDARG for a description of no dimension, a dimension of another kind of
    // resource than the one given, or a resource not bound as a render target.
    use wcontainers_direct3d_11::enumerations::*;
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&target_8x4(), &[]).expect("a render target");
    for dimension in [D3D11_RTV_DIMENSION_UNKNOWN, RtvDimension(9), D3D11_RTV_DIMENSION_BUFFER] {
        let asked = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, dimension, [0, 0, 1]);
        assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&asked)).err(), Some(E_INVALIDARG), "{dimension:?}");
    }
    let unbound = device.create_texture_2d(&staging_2d(8, 4, 1), &[]).expect("a staging texture");
    assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&unbound), None).err(), Some(E_INVALIDARG));
    let buffer = device.create_buffer(&desc(16, D3D11_USAGE_DEFAULT, 0), None).expect("a buffer");
    let asked = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2D, [0, 0, 0]);
    assert_eq!(device.create_render_target_view(ResourceRef::Buffer(&buffer), Some(&asked)).err(), Some(E_INVALIDARG));
    assert_eq!(device.create_render_target_view(ResourceRef::Buffer(&buffer), None).err(), Some(E_INVALIDARG));
    let (other, _, _) = at_11_0();
    let foreign = other.create_texture_2d(&target_8x4(), &[]).expect("a render target");
    assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&foreign), None).err(), Some(E_INVALIDARG));
    let mut front = front();
    use wcontainers_direct3d_11_translated::views::Target;
    let made = Resource::Texture(front.create_texture(&front_2d(&target_8x4()), &[]).expect("a render target"));
    let span = Target::Buffer { format: 41, first: 0, count: 1 };
    assert!(invalid(front.create_render_target_view(&made, Some(span))));
    let staged = Resource::Texture(front.create_texture(&front_2d(&staging_2d(8, 4, 1)), &[]).expect("a staging texture"));
    assert!(invalid(front.create_render_target_view(&staged, None)));
    let plain = Resource::Buffer(front.create_buffer(&front_desc(&desc(16, D3D11_USAGE_DEFAULT, 0)), None).expect("a buffer"));
    assert!(invalid(front.create_render_target_view(&plain, None)));
}

#[test]
fn a_render_target_view_of_a_resource_bound_for_something_else_is_invalid_either_way() {
    // CreateRenderTargetView's page: the resource must have been made with D3D11_BIND_RENDER_TARGET. A texture bound
    // for shader resources or unordered access alone, and a buffer bound as a vertex buffer or for shader resources
    // alone, are each E_INVALIDARG, with a description or without; the same resources bound as render targets too are
    // taken.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_R32_FLOAT;
    use wcontainers_direct3d_11_translated::views::{Target, render_target};
    let target = D3D11_BIND_RENDER_TARGET.0.cast_unsigned();
    let layer_1 = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, 1, 1]);
    let elements = target_view(DXGI_FORMAT_R32_FLOAT, D3D11_RTV_DIMENSION_BUFFER, [1, 2, 0]);
    let (device, _, _) = at_11_0();
    let mut front = front();
    for other in [D3D11_BIND_SHADER_RESOURCE, D3D11_BIND_UNORDERED_ACCESS] {
        for (bind, taken) in [(other.0.cast_unsigned(), false), (other.0.cast_unsigned() | target, true)] {
            let desc = Texture2DDesc { bind_flags: bind, ..target_8x4() };
            let texture = device.create_texture_2d(&desc, &[]).expect("a texture");
            let refused = if taken { None } else { Some(E_INVALIDARG) };
            assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&texture), None).err(), refused, "{other:?} {taken}");
            assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&layer_1)).err(), refused, "{other:?} {taken}");
            let made = Resource::Texture(front.create_texture(&front_2d(&desc), &[]).expect("a texture"));
            assert_eq!(invalid(front.create_render_target_view(&made, None)), !taken, "{other:?} {taken}");
            let named = render_target(DXGI_FORMAT_R8G8B8A8_UNORM.0.cast_unsigned(), D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, 1, 1]).expect("layer 1");
            assert_eq!(invalid(front.create_render_target_view(&made, Some(named))), !taken, "{other:?} {taken}");
        }
    }
    for other in [D3D11_BIND_VERTEX_BUFFER, D3D11_BIND_SHADER_RESOURCE] {
        for (bind, taken) in [(other.0.cast_unsigned(), false), (other.0.cast_unsigned() | target, true)] {
            let desc = BufferDesc { bind_flags: bind, ..desc(16, D3D11_USAGE_DEFAULT, 0) };
            let buffer = device.create_buffer(&desc, None).expect("a buffer");
            let refused = if taken { None } else { Some(E_INVALIDARG) };
            assert_eq!(device.create_render_target_view(ResourceRef::Buffer(&buffer), Some(&elements)).err(), refused, "{other:?} {taken}");
            let made = Resource::Buffer(front.create_buffer(&front_desc(&desc), None).expect("a buffer"));
            let span = Target::Buffer { format: DXGI_FORMAT_R32_FLOAT.0.cast_unsigned(), first: 1, count: 2 };
            assert_eq!(invalid(front.create_render_target_view(&made, Some(span))), !taken, "{other:?} {taken}");
        }
    }
}

#[test]
fn a_render_target_view_past_the_textures_levels_or_layers_is_invalid_either_way() {
    // CreateRenderTargetView's page: E_INVALIDARG for a view the resource cannot have. Of 3 levels and 5 layers: level 2
    // and layers 3 and 4 are the last there are (taken); level 3, layers 3 to 5 and layer 5 alone are past them. Of a
    // volume 3 slices deep: slices 1 and 2 taken, slices 1 to 3 past.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11_translated::views::render_target;
    let format = DXGI_FORMAT_R8G8B8A8_UNORM;
    let (device, _, _) = at_11_0();
    let mut front = front();
    let texture = device.create_texture_2d(&target_8x4(), &[]).expect("a render target");
    let made = Resource::Texture(front.create_texture(&front_2d(&target_8x4()), &[]).expect("a render target"));
    for (words, taken) in [([2, 3, 2], true), ([3, 0, 1], false), ([0, 3, 3], false), ([0, 5, 1], false), ([0, 4, 1], true)] {
        let asked = target_view(format, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, words);
        let refused = if taken { None } else { Some(E_INVALIDARG) };
        assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&asked)).err(), refused, "{words:?}");
        let named = render_target(format.0.cast_unsigned(), D3D11_RTV_DIMENSION_TEXTURE2DARRAY, words).expect("a 2D array's description");
        assert_eq!(invalid(front.create_render_target_view(&made, Some(named))), !taken, "{words:?}");
    }
    let volume_desc = wcontainers_direct3d_11::structures::Texture3DDesc { bind_flags: D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), ..volume_4x2x3(D3D11_USAGE_DEFAULT, 0) };
    let volume = device.create_texture_3d(&volume_desc, &[]).expect("a 3D render target");
    let deep = Resource::Texture(front.create_texture(&front_3d(&volume_desc), &[]).expect("a 3D render target"));
    for (words, taken) in [([0, 1, 2], true), ([0, 1, 3], false)] {
        let asked = target_view(format, D3D11_RTV_DIMENSION_TEXTURE3D, words);
        let refused = if taken { None } else { Some(E_INVALIDARG) };
        assert_eq!(device.create_render_target_view(ResourceRef::Texture3D(&volume), Some(&asked)).err(), refused, "{words:?}");
        let named = render_target(format.0.cast_unsigned(), D3D11_RTV_DIMENSION_TEXTURE3D, words).expect("a volume's description");
        assert_eq!(invalid(front.create_render_target_view(&deep, Some(named))), !taken, "{words:?}");
    }
}

/// Every line the recording back end of `a_clear_of_one_render_target_view_leaves_the_other_either_way` wrote.
static TWO_CLEARS_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_two_clears_log(line: &str) {
    TWO_CLEARS_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line.to_owned());
}

#[test]
fn a_clear_of_one_render_target_view_leaves_the_other_either_way() {
    // ClearRenderTargetView's page: the view NAMED is cleared. Two views of one texture, of layers 0 and 1, each cleared
    // to a color of its own: each color's pass clears its own view's layer, whichever view was made first.
    use wcontainers_direct3d_11::enumerations::D3D11_RTV_DIMENSION_TEXTURE2DARRAY;
    let (first, second) = ([0.2, 0.6, 1.0, 0.0], [0.8, 0.4, 0.0, 1.0]);
    let target = Texture2DDesc { mip_levels: 1, array_size: 2, ..target_8x4() };
    let staged = Texture2DDesc { usage: D3D11_USAGE_STAGING, bind_flags: 0, cpu_access_flags: (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned(), ..target };
    let api: Api = Translated::new(|| Some(Recorder::new(Some(note_two_clears_log))));
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let texture = device.create_texture_2d(&target, &[]).expect("a render target");
    let layer = |at| target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, at, 1]);
    let layer_0 = device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&layer(0))).expect("a render target view");
    let layer_1 = device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&layer(1))).expect("a render target view");
    context.clear_render_target_view(&layer_1, &first);
    context.clear_render_target_view(&layer_0, &second);
    let copy = device.create_texture_2d(&staged, &[]).expect("a staging texture");
    context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(&texture));
    let log = TWO_CLEARS_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    assert_eq!(cleared_view(&log, first), "0+1 layers 1+1");
    assert_eq!(cleared_view(&log, second), "0+1 layers 0+1");
    // The front's way in: each view is the one cleared.
    use wcontainers_direct3d_11_translated::views::render_target;
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&target), &[]).expect("a render target"));
    let view = |front: &mut Front<Recorder>, at| {
        let named = render_target(DXGI_FORMAT_R8G8B8A8_UNORM.0.cast_unsigned(), D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, at, 1]).expect("a layer");
        front.create_render_target_view(&made, Some(named)).expect("a render target view")
    };
    let (zero, one) = (view(&mut front, 0), view(&mut front, 1));
    front.clear_render_target_view(&one, first);
    front.clear_render_target_view(&zero, second);
    let copied = Resource::Texture(front.create_texture(&front_2d(&staged), &[]).expect("a staging texture"));
    front.copy_resource(&copied, &made).expect("a copy of one shape");
    assert_eq!(cleared_view(&front.backend.log, first), "0+1 layers 1+1");
    assert_eq!(cleared_view(&front.backend.log, second), "0+1 layers 0+1");
}

#[test]
fn two_mappings_open_at_once_each_keep_what_was_written_either_way() {
    // Map's page: each subresource is mapped and unmapped on its own. Layers 0 and 2 of a staging array of zeros mapped
    // at once, each written with its own bytes, then unmapped, the later layer first: each holds its own bytes, layer 1
    // its zeros.
    let desc = staging_2d(4, 2, 3);
    let row = 4 * TEXEL;
    let zeros: Vec<SubresourceData> = (0..3).map(|_| SubresourceData { sys_mem: vec![0; (2 * row) as usize], sys_mem_pitch: row, sys_mem_slice_pitch: 2 * row }).collect();
    let layer = |at: u32| -> Vec<u8> { (0..2 * row).map(|byte| (at * 64 + byte) as u8).collect() };
    let (device, _, context) = at_11_0();
    let texture = device.create_texture_2d(&desc, &zeros).expect("a staging texture");
    let mut lent = Vec::new();
    for at in [0, 2] {
        let mut mapped = context.map(ResourceRef::Texture2D(&texture), at, D3D11_MAP_WRITE, 0).expect("a layer maps for writing");
        for y in 0..2 {
            let written = &layer(at)[(y * row) as usize..][..row as usize];
            mapped.data.write_at(&mut MemoryWriter::new(), u64::from(y * mapped.row_pitch), written);
        }
        lent.push(mapped);
    }
    context.unmap(ResourceRef::Texture2D(&texture), 2);
    context.unmap(ResourceRef::Texture2D(&texture), 0);
    for (at, wanted) in [(0, layer(0)), (1, vec![0; (2 * row) as usize]), (2, layer(2))] {
        let mapped = context.map(ResourceRef::Texture2D(&texture), at, D3D11_MAP_READ, 0).expect("a layer maps for reading");
        assert_eq!(rows_of(&mapped, 2, row), wanted, "layer {at}");
        context.unmap(ResourceRef::Texture2D(&texture), at);
    }
    // The front's way in: its own Map of each layer.
    let mut front = front();
    let data: Vec<FrontData<'_>> = zeros.iter().map(|data| FrontData { bytes: &data.sys_mem, row_pitch: row, slice_pitch: 2 * row }).collect();
    let made = Resource::Texture(front.create_texture(&front_2d(&desc), &data).expect("a staging texture"));
    let mut open = Vec::new();
    for at in [0, 2] {
        let mapped = front.map(&made, at, map::WRITE, 0).expect("a layer maps for writing");
        for y in 0..2 {
            for (x, byte) in layer(at)[(y * row) as usize..][..row as usize].iter().enumerate() {
                mapped.data[(y * mapped.row_pitch) as usize + x].set(*byte);
            }
        }
        open.push(mapped);
    }
    front.unmap(&made, 2);
    front.unmap(&made, 0);
    for (at, wanted) in [(0, layer(0)), (1, vec![0; (2 * row) as usize]), (2, layer(2))] {
        let mapped = front.map(&made, at, map::READ, 0).expect("a layer maps for reading");
        let held: Vec<u8> = (0..2).flat_map(|y| mapped.data[(y * mapped.row_pitch) as usize..][..row as usize].iter().map(Cell::get).collect::<Vec<_>>()).collect();
        assert_eq!(held, wanted, "layer {at}");
        front.unmap(&made, at);
    }
}

/// Every line the recording back ends of `a_render_target_view_is_cleared_to_its_color_either_way` wrote.
static CLEAR_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_clear_log(line: &str) {
    CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line.to_owned());
}

/// The level and layers of the view a pass of `log` clears to `color`: the pass's view as the back end made it.
fn cleared_view(log: &[String], color: [f32; 4]) -> String {
    let bits = color.map(f32::to_bits);
    let pass = log.iter().find(|line| line.starts_with("begin_pass") && line.contains(&format!("Clear({bits:?})"))).unwrap_or_else(|| panic!("no pass clears to {color:?}: {log:#?}"));
    let view = pass.split(" view ").nth(1).and_then(|rest| rest.split(' ').next()).expect("a pass's view");
    let made = log.iter().find(|line| line.starts_with(&format!("create_view {view} of "))).expect("the view made");
    made.split(" mips ").nth(1).expect("the view's levels and layers").to_owned()
}

#[test]
fn a_render_target_view_is_cleared_to_its_color_either_way() {
    // ClearRenderTargetView's page: every texel of the view set to the color, and only the view's level and layers:
    // here level 0's layer 1 alone. The recording back end changes no bytes for a clear; the pass the front begins
    // clears that layer of that level to the color, which a read back of the texture makes it begin.
    use wcontainers_direct3d_11::enumerations::D3D11_RTV_DIMENSION_TEXTURE2DARRAY;
    let color = [0.2, 0.6, 1.0, 0.0];
    let target = Texture2DDesc { mip_levels: 1, array_size: 2, ..target_8x4() };
    let staged = Texture2DDesc { usage: D3D11_USAGE_STAGING, bind_flags: 0, cpu_access_flags: (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned(), ..target };
    let api: Api = Translated::new(|| Some(Recorder::new(Some(note_clear_log))));
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let texture = device.create_texture_2d(&target, &[]).expect("a render target");
    let layer_1 = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, 1, 1]);
    let view = device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&layer_1)).expect("a render target view");
    context.clear_render_target_view(&view, &color);
    let copy = device.create_texture_2d(&staged, &[]).expect("a staging texture");
    context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(&texture));
    let log = CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    assert_eq!(cleared_view(&log, color), "0+1 layers 1+1");
    // The front's way in, as directx/src/com clears.
    use wcontainers_direct3d_11_translated::views::render_target;
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&target), &[]).expect("a render target"));
    let named = render_target(DXGI_FORMAT_R8G8B8A8_UNORM.0.cast_unsigned(), D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, 1, 1]).expect("layer 1");
    let view = front.create_render_target_view(&made, Some(named)).expect("a render target view");
    front.clear_render_target_view(&view, color);
    let copied = Resource::Texture(front.create_texture(&front_2d(&staged), &[]).expect("a staging texture"));
    front.copy_resource(&copied, &made).expect("a copy of one shape");
    assert_eq!(cleared_view(&front.backend.log, color), "0+1 layers 1+1");
}

#[test]
fn render_target_views_compare_as_their_objects_and_one_let_go_is_gone() {
    // COM's identity: a view equals itself and its clones and no other, even of the same resource and description; equal
    // views hash alike (std's Hash). A view's last holder let go, the front holds it no more.
    use std::hash::{BuildHasher, RandomState};
    let state = RandomState::new();
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&target_8x4(), &[]).expect("a render target");
    let one = device.create_render_target_view(ResourceRef::Texture2D(&texture), None).expect("a render target view");
    let other = device.create_render_target_view(ResourceRef::Texture2D(&texture), None).expect("a render target view");
    let twin = one.clone();
    assert!(twin == one);
    assert!(other != one);
    assert_eq!(state.hash_one(&one), state.hash_one(&twin));
    assert_eq!(device.0.views_held(), Some(2));
    drop(one);
    assert_eq!(device.0.views_held(), Some(2));
    drop(twin);
    assert_eq!(device.0.views_held(), Some(1));
    drop(other);
    assert_eq!(device.0.views_held(), Some(0));
    // The view held its texture: with the views gone, the texture alone is left.
    assert_eq!(device.0.resources_held(), Some(1));
}

#[test]
fn a_view_of_no_layers_or_levels_or_a_buffer_view_of_no_element_format_is_invalid_either_way() {
    // CreateRenderTargetView's page and D3D11_BUFFER_RTV's: E_INVALIDARG for a view of no layers, and for a buffer's view
    // of no elements or of a format no element has (a typeless one, or one of blocks of texels: BC1, R8G8_B8G8), and a
    // call refused makes nothing (no texture on the back end), each within the buffer's 64 bytes. A view
    // of a texture sees at least one level (a shader resource view of none is invalid), and a view drawn into exactly
    // one: the front's own rule, as D3D11_TEX2D_SRV's and D3D11_TEX2D_RTV's pages give each a MipSlice or MipLevels.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::{DXGI_FORMAT_BC1_UNORM, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R8G8_B8G8_UNORM};
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim, bind};
    use wcontainers_direct3d_11_translated::views::Target;
    let (device, _, _) = at_11_0();
    let mut front = front();
    let texture = device.create_texture_2d(&target_8x4(), &[]).expect("a render target");
    let none = target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, 1, 0]);
    assert_eq!(device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&none)).err(), Some(E_INVALIDARG));
    let bound = BufferDesc { bind_flags: D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), ..desc(64, D3D11_USAGE_DEFAULT, 0) };
    let buffer = device.create_buffer(&bound, None).expect("a buffer drawn into");
    let made = Resource::Buffer(front.create_buffer(&front_desc(&bound), None).expect("a buffer drawn into"));
    let textures_made = |front: &Front<Recorder>| front.backend.log.iter().filter(|line| line.starts_with("create_texture ")).count();
    for (format, words) in [(DXGI_FORMAT_R32_FLOAT, [1, 0, 0]), (DXGI_FORMAT_R32_TYPELESS, [1, 2, 0]), (DXGI_FORMAT_BC1_UNORM, [0, 4, 0]), (DXGI_FORMAT_R8G8_B8G8_UNORM, [0, 2, 0])] {
        let asked = target_view(format, D3D11_RTV_DIMENSION_BUFFER, words);
        assert_eq!(device.create_render_target_view(ResourceRef::Buffer(&buffer), Some(&asked)).err(), Some(E_INVALIDARG), "{format:?} {words:?}");
        let span = Target::Buffer { format: format.0.cast_unsigned(), first: words[0], count: words[1] };
        let before = textures_made(&front);
        assert!(invalid(front.create_render_target_view(&made, Some(span))), "{format:?} {words:?}");
        assert_eq!(textures_made(&front), before, "{format:?} {words:?}");
    }
    // A view of elements in the buffer makes its texture.
    let before = textures_made(&front);
    let span = Target::Buffer { format: DXGI_FORMAT_R32_FLOAT.0.cast_unsigned(), first: 1, count: 2 };
    assert!(front.create_render_target_view(&made, Some(span)).is_ok());
    assert_eq!(textures_made(&front), before + 1);
    let texture = match Resource::Texture(front.create_texture(&front_2d(&target_8x4()), &[]).expect("a render target")) {
        Resource::Texture(texture) => texture,
        Resource::Buffer(_) => unreachable!("a texture was made"),
    };
    let format = DXGI_FORMAT_R8G8B8A8_UNORM.0.cast_unsigned();
    let levels = |mip_count| ViewDesc { format, dimension: ViewDim::Texture2DArray, first_mip: 0, mip_count, first_layer: 1, layer_count: 2, read_only: 0 };
    assert!(invalid(front.create_view(&texture, Some(&levels(0)), bind::SHADER_RESOURCE)));
    assert!(front.create_view(&texture, Some(&levels(2)), bind::SHADER_RESOURCE).is_ok());
    assert!(invalid(front.create_view(&texture, Some(&levels(2)), bind::RENDER_TARGET)));
    assert!(front.create_view(&texture, Some(&levels(1)), bind::RENDER_TARGET).is_ok());
}

/// Every line the recording back end of `a_view_let_go_leaves_the_others_held` wrote.
static LET_GO_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_let_go_log(line: &str) {
    LET_GO_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line.to_owned());
}

#[test]
fn a_view_let_go_leaves_the_others_held() {
    // COM's Release: a view whose last holder lets go is gone, and only it. Of two views made, the later let go: the
    // earlier is still cleared (its pass begins), and the front holds one view.
    use wcontainers_direct3d_11::enumerations::D3D11_RTV_DIMENSION_TEXTURE2DARRAY;
    let color = [0.4, 0.2, 0.8, 1.0];
    let target = Texture2DDesc { mip_levels: 1, array_size: 2, ..target_8x4() };
    let staged = Texture2DDesc { usage: D3D11_USAGE_STAGING, bind_flags: 0, cpu_access_flags: (D3D11_CPU_ACCESS_READ.0 | D3D11_CPU_ACCESS_WRITE.0).cast_unsigned(), ..target };
    let api: Api = Translated::new(|| Some(Recorder::new(Some(note_let_go_log))));
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let texture = device.create_texture_2d(&target, &[]).expect("a render target");
    let layer = |at| target_view(DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_RTV_DIMENSION_TEXTURE2DARRAY, [0, at, 1]);
    let earlier = device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&layer(1))).expect("a render target view");
    let later = device.create_render_target_view(ResourceRef::Texture2D(&texture), Some(&layer(0))).expect("a render target view");
    drop(later);
    assert_eq!(device.0.views_held(), Some(1));
    context.clear_render_target_view(&earlier, &color);
    let copy = device.create_texture_2d(&staged, &[]).expect("a staging texture");
    context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(&texture));
    let log = LET_GO_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    assert_eq!(cleared_view(&log, color), "0+1 layers 1+1");
}

/// A depth stencil view's description of `dimension`, read-only `flags` and union words `[first, second, third]`.
///
/// Every member is read from the same words, as D3D11_DEPTH_STENCIL_VIEW_DESC's union holds them.
fn stencil_view(format: wcontainers_directx_graphics_infrastructure_interface::enumerations::Format, dimension: wcontainers_direct3d_11::enumerations::DsvDimension, flags: u32, [first, second, third]: [u32; 3]) -> wcontainers_direct3d_11::structures::DepthStencilViewDesc {
    use wcontainers_direct3d_11::structures::*;
    DepthStencilViewDesc {
        format,
        view_dimension: dimension,
        flags,
        anonymous: DepthStencilViewDescAnonymous {
            texture_1d: Tex1DDsv { mip_slice: first },
            texture_1d_array: Tex1DArrayDsv { mip_slice: first, first_array_slice: second, array_size: third },
            texture_2d: Tex2DDsv { mip_slice: first },
            texture_2d_array: Tex2DArrayDsv { mip_slice: first, first_array_slice: second, array_size: third },
            texture_2dms: Tex2DmsDsv { unused_field_nothing_to_define: first },
            texture_2dms_array: Tex2DmsArrayDsv { first_array_slice: first, array_size: second },
        },
    }
}

/// A depth texture of D24_UNORM_S8_UINT: 8 x 4 texels, three levels, five layers, bound for depth stencil and `also`.
fn depth_8x4(also: u32) -> Texture2DDesc {
    use wcontainers_direct3d_11::enumerations::D3D11_BIND_DEPTH_STENCIL;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_D24_UNORM_S8_UINT;
    Texture2DDesc {
        format: DXGI_FORMAT_D24_UNORM_S8_UINT,
        mip_levels: 3,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_DEPTH_STENCIL.0.cast_unsigned() | also,
        cpu_access_flags: 0,
        ..staging_2d(8, 4, 5)
    }
}

#[test]
fn a_depth_stencil_view_answers_its_description_resource_and_device_either_way() {
    // D3D11_DEPTH_STENCIL_VIEW_DESC's page: a 2D array's view names MipSlice, FirstArraySlice and ArraySize, the union's
    // first three words, and Flags its read-only aspects. GetDesc answers the description, GetResource the resource,
    // GetDevice the device. Each number its own: level 2, layers 1 to 3, the depth read only (D3D11_DSV_READ_ONLY_DEPTH).
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11::{DepthStencilView as _, ResourceObject, View as _};
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_D24_UNORM_S8_UINT;
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim};
    use wcontainers_direct3d_11_translated::views::{depth_stencil, depth_stencil_back};
    let format = DXGI_FORMAT_D24_UNORM_S8_UINT;
    let depth_only = D3D11_DSV_READ_ONLY_DEPTH.0.cast_unsigned();
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&depth_8x4(0), &[]).expect("a depth texture");
    let asked = stencil_view(format, D3D11_DSV_DIMENSION_TEXTURE2DARRAY, depth_only, [2, 1, 3]);
    let view = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), Some(&asked)).expect("a depth stencil view");
    assert_eq!(view.get_desc(), asked);
    assert!(matches!(view.get_resource(), Some(ResourceObject::Texture2D(viewed)) if viewed == texture));
    assert!(view.get_device() == Some(device.clone()));
    // With no description: the whole of the first level, every layer, as a 2D array, no aspect read only.
    let whole = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), None).expect("a depth stencil view");
    assert_eq!(whole.get_desc(), stencil_view(format, D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, 0, 5]));
    // The front's way in, as directx/src/com reads the same words.
    let named = depth_stencil(format.0.cast_unsigned(), D3D11_DSV_DIMENSION_TEXTURE2DARRAY, depth_only, [2, 1, 3]).expect("a 2D array's description");
    let wanted = ViewDesc { format: format.0.cast_unsigned(), dimension: ViewDim::Texture2DArray, first_mip: 2, mip_count: 1, first_layer: 1, layer_count: 3, read_only: depth_only };
    assert_eq!(named, wanted);
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&depth_8x4(0)), &[]).expect("a depth texture"));
    let view = front.create_depth_stencil_view(&made, Some(named)).expect("a depth stencil view");
    assert_eq!(view.desc, wanted);
    assert_eq!(depth_stencil_back(&view.desc), (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, depth_only, [2, 1, 3]));
}

#[test]
fn each_depth_stencil_view_dimension_reads_its_member_either_way() {
    // D3D11_DEPTH_STENCIL_VIEW_DESC's page, member by member: TEXTURE1D and TEXTURE2D a MipSlice; their arrays MipSlice,
    // FirstArraySlice, ArraySize; TEXTURE2DMS none; TEXTURE2DMSARRAY FirstArraySlice and ArraySize. GetDesc answers each
    // dimension's own member, the other words zero, and the flags as given (here both aspects read only, 3).
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim};
    use wcontainers_direct3d_11_translated::views::{depth_stencil, depth_stencil_back};
    let format = 45;
    let flags = (D3D11_DSV_READ_ONLY_DEPTH.0 | D3D11_DSV_READ_ONLY_STENCIL.0).cast_unsigned();
    let view = |dimension, first_mip, first_layer, layer_count| ViewDesc { format, dimension, first_mip, mip_count: 1, first_layer, layer_count, read_only: flags };
    let rows = [
        (D3D11_DSV_DIMENSION_TEXTURE1D, view(ViewDim::Texture1D, 5, 0, 1), [5, 0, 0]),
        (D3D11_DSV_DIMENSION_TEXTURE1DARRAY, view(ViewDim::Texture1DArray, 5, 6, 7), [5, 6, 7]),
        (D3D11_DSV_DIMENSION_TEXTURE2D, view(ViewDim::Texture2D, 5, 0, 1), [5, 0, 0]),
        (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, view(ViewDim::Texture2DArray, 5, 6, 7), [5, 6, 7]),
        (D3D11_DSV_DIMENSION_TEXTURE2DMS, view(ViewDim::Texture2DMS, 0, 0, 1), [0, 0, 0]),
        (D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY, view(ViewDim::Texture2DMSArray, 0, 5, 6), [5, 6, 0]),
    ];
    for (dimension, wanted, back) in rows {
        assert_eq!(depth_stencil(format, dimension, flags, [5, 6, 7]), Ok(wanted), "{dimension:?}");
        assert_eq!(depth_stencil_back(&wanted), (dimension, flags, back), "{dimension:?}");
    }
    // A cube, drawn as a 2D array, is answered as one.
    assert_eq!(depth_stencil_back(&view(ViewDim::TextureCube, 5, 6, 7)), (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, flags, [5, 6, 7]));
    assert_eq!(depth_stencil_back(&view(ViewDim::TextureCubeArray, 5, 6, 7)), (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, flags, [5, 6, 7]));
    // No dimension, or one past D3D11_DSV_DIMENSION's last, is invalid.
    for dimension in [D3D11_DSV_DIMENSION_UNKNOWN, DsvDimension(7), DsvDimension(-1)] {
        assert!(invalid(depth_stencil(format, dimension, flags, [5, 6, 7])), "{dimension:?}");
    }
}

#[test]
fn a_depth_stencil_view_the_resource_cannot_have_is_invalid_either_way() {
    // CreateDepthStencilView's page: E_INVALIDARG for a description of no dimension, a buffer, a resource not bound for
    // depth stencil (bound for shader resources alone; bound for both is taken), a flag D3D11_DSV_FLAG does not name
    // (4), and levels or layers past the texture's (level 3 of 3, layers 3 to 5 of 5; level 2 and layers 3 and 4 taken).
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::{DXGI_FORMAT_D24_UNORM_S8_UINT, DXGI_FORMAT_R24G8_TYPELESS};
    use wcontainers_direct3d_11_translated::views::depth_stencil;
    let format = DXGI_FORMAT_D24_UNORM_S8_UINT;
    let (device, _, _) = at_11_0();
    let mut front = front();
    let texture = device.create_texture_2d(&depth_8x4(0), &[]).expect("a depth texture");
    let made = Resource::Texture(front.create_texture(&front_2d(&depth_8x4(0)), &[]).expect("a depth texture"));
    for (dimension, flags, words, taken) in [
        (D3D11_DSV_DIMENSION_UNKNOWN, 0, [0, 0, 1], false),
        (DsvDimension(7), 0, [0, 0, 1], false),
        (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 4, [0, 0, 1], false),
        (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [3, 0, 1], false),
        (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, 3, 3], false),
        (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, 1, 0], false),
        (D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 2, [2, 3, 2], true),
    ] {
        let asked = stencil_view(format, dimension, flags, words);
        let refused = if taken { None } else { Some(E_INVALIDARG) };
        assert_eq!(device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), Some(&asked)).err(), refused, "{dimension:?} {flags} {words:?}");
        let named = depth_stencil(format.0.cast_unsigned(), dimension, flags, words);
        assert_eq!(named.and_then(|named| front.create_depth_stencil_view(&made, Some(named))).is_err(), !taken, "{dimension:?} {flags} {words:?}");
    }
    let buffer = device.create_buffer(&desc(16, D3D11_USAGE_DEFAULT, 0), None).expect("a buffer");
    assert_eq!(device.create_depth_stencil_view(ResourceRef::Buffer(&buffer), None).err(), Some(E_INVALIDARG));
    let plain = Resource::Buffer(front.create_buffer(&front_desc(&desc(16, D3D11_USAGE_DEFAULT, 0)), None).expect("a buffer"));
    assert!(invalid(front.create_depth_stencil_view(&plain, None)));
    // A typeless texture shaders read, viewed through D24_UNORM_S8_UINT: bound for shader resources alone it is refused.
    let shader = D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned();
    for (bind, taken) in [(shader, false), (shader | D3D11_BIND_DEPTH_STENCIL.0.cast_unsigned(), true)] {
        let desc = Texture2DDesc { format: DXGI_FORMAT_R24G8_TYPELESS, bind_flags: bind, ..depth_8x4(0) };
        let typeless = device.create_texture_2d(&desc, &[]).expect("a typeless texture");
        let asked = stencil_view(format, D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, 1, 1]);
        let refused = if taken { None } else { Some(E_INVALIDARG) };
        assert_eq!(device.create_depth_stencil_view(ResourceRef::Texture2D(&typeless), Some(&asked)).err(), refused, "{bind}");
        let made = Resource::Texture(front.create_texture(&front_2d(&desc), &[]).expect("a typeless texture"));
        let named = depth_stencil(format.0.cast_unsigned(), D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, 1, 1]).expect("layer 1");
        assert_eq!(invalid(front.create_depth_stencil_view(&made, Some(named))), !taken, "{bind}");
    }
    let (other, _, _) = at_11_0();
    let foreign = other.create_texture_2d(&depth_8x4(0), &[]).expect("a depth texture");
    assert_eq!(device.create_depth_stencil_view(ResourceRef::Texture2D(&foreign), None).err(), Some(E_INVALIDARG));
}

/// Every line the recording back end of `a_depth_stencil_view_is_cleared_to_its_depth_and_stencil_either_way` wrote.
static DEPTH_CLEAR_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_depth_clear_log(line: &str) {
    DEPTH_CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line.to_owned());
}

/// The level and layers of the view a pass of `log` clears to `depth` and `stencil`: the pass's view as the back end made
/// it.
fn cleared_depth_view(log: &[String], depth: f32, stencil: u8) -> String {
    let cleared = format!("Some(Clear({})) stencil Some(Clear({stencil}))", depth.to_bits());
    let pass = log.iter().find(|line| line.starts_with("begin_pass") && line.contains(&cleared)).unwrap_or_else(|| panic!("no pass clears to {depth} and {stencil}: {log:#?}"));
    let view = pass.split(" depth view ").nth(1).and_then(|rest| rest.split(' ').next()).expect("a pass's depth view");
    let made = log.iter().find(|line| line.starts_with(&format!("create_view {view} of "))).expect("the view made");
    made.split(" mips ").nth(1).expect("the view's levels and layers").to_owned()
}

#[test]
fn a_depth_stencil_view_is_cleared_to_its_depth_and_stencil_either_way() {
    // ClearDepthStencilView's page: the depth and the stencil of the view NAMED set to the values given, for the
    // aspects D3D11_CLEAR_DEPTH (1) and D3D11_CLEAR_STENCIL (2) name. Two views of one depth texture, of layers 0 and 1,
    // each cleared to its own depth and stencil: each pass clears its own view's layer of level 0.
    use wcontainers_direct3d_11::enumerations::{D3D11_CLEAR_DEPTH, D3D11_CLEAR_STENCIL, D3D11_DSV_DIMENSION_TEXTURE2DARRAY};
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_D24_UNORM_S8_UINT;
    let both = D3D11_CLEAR_DEPTH.0 | D3D11_CLEAR_STENCIL.0;
    let target = Texture2DDesc { mip_levels: 1, array_size: 2, ..depth_8x4(0) };
    let api: Api = Translated::new(|| Some(Recorder::new(Some(note_depth_clear_log))));
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let texture = device.create_texture_2d(&target, &[]).expect("a depth texture");
    let layer = |at| stencil_view(DXGI_FORMAT_D24_UNORM_S8_UINT, D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, at, 1]);
    let layer_0 = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), Some(&layer(0))).expect("a depth stencil view");
    let layer_1 = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), Some(&layer(1))).expect("a depth stencil view");
    context.clear_depth_stencil_view(&layer_1, both, 0.25, 7);
    context.clear_depth_stencil_view(&layer_0, both, 0.75, 9);
    // A draw-free read: a copy of the texture into another ends the pending clears' passes.
    let copy = device.create_texture_2d(&target, &[]).expect("a depth texture");
    context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(&texture));
    let log = DEPTH_CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    assert_eq!(cleared_depth_view(&log, 0.25, 7), "0+1 layers 1+1");
    assert_eq!(cleared_depth_view(&log, 0.75, 9), "0+1 layers 0+1");
    // The front's way in.
    use wcontainers_direct3d_11_translated::views::depth_stencil;
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&target), &[]).expect("a depth texture"));
    let view = |front: &mut Front<Recorder>, at| {
        let named = depth_stencil(DXGI_FORMAT_D24_UNORM_S8_UINT.0.cast_unsigned(), D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, [0, at, 1]).expect("a layer");
        front.create_depth_stencil_view(&made, Some(named)).expect("a depth stencil view")
    };
    let (zero, one) = (view(&mut front, 0), view(&mut front, 1));
    front.clear_depth_stencil_view(&one, both, 0.25, 7);
    front.clear_depth_stencil_view(&zero, both, 0.75, 9);
    let copied = Resource::Texture(front.create_texture(&front_2d(&target), &[]).expect("a depth texture"));
    front.copy_resource(&copied, &made).expect("a copy of one shape");
    assert_eq!(cleared_depth_view(&front.backend.log, 0.25, 7), "0+1 layers 1+1");
    assert_eq!(cleared_depth_view(&front.backend.log, 0.75, 9), "0+1 layers 0+1");
}

#[test]
fn depth_stencil_views_compare_as_their_objects_and_one_let_go_is_gone() {
    // COM's identity: a view equals itself and its clones and no other, even of the same resource and description; equal
    // views hash alike. A view's last holder let go, the front holds it no more; the view held its texture.
    use std::hash::{BuildHasher, RandomState};
    let state = RandomState::new();
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&depth_8x4(0), &[]).expect("a depth texture");
    let one = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), None).expect("a depth stencil view");
    let other = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), None).expect("a depth stencil view");
    let twin = one.clone();
    assert!(twin == one);
    assert!(other != one);
    assert_eq!(state.hash_one(&one), state.hash_one(&twin));
    drop(texture);
    assert_eq!(device.0.views_held(), Some(2));
    drop(one);
    assert_eq!(device.0.views_held(), Some(2));
    drop(twin);
    assert_eq!(device.0.views_held(), Some(1));
    assert_eq!(device.0.resources_held(), Some(1));
    drop(other);
    assert_eq!(device.0.views_held(), Some(0));
    assert_eq!(device.0.resources_held(), Some(0));
}

/// What each pass of `log` over a depth view of layer `layer` loads: its depth's load and its stencil's, as the back end
/// was told them, one entry per pass.
fn depth_pass_loads(log: &[String], layer: u32) -> Vec<String> {
    let layers = format!(" layers {layer}+1");
    log.iter()
        .filter(|line| line.starts_with("begin_pass"))
        .filter_map(|line| line.split(" depth view ").nth(1))
        .filter_map(|rest| rest.split_once(' '))
        .filter(|(view, _)| log.iter().any(|made| made.starts_with(&format!("create_view {view} of ")) && made.ends_with(&layers)))
        .map(|(_, loads)| loads.to_owned())
        .collect()
}

/// The load of a pass that clears an aspect to `value`, as the back end's pass names it.
fn cleared<T: std::fmt::Display>(value: T) -> String {
    format!("Some(Clear({value}))")
}

/// Every line the recording back end of `a_depth_stencil_clear_sets_only_the_aspects_its_flags_name_either_way` wrote.
static ASPECT_CLEAR_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_aspect_clear_log(line: &str) {
    ASPECT_CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line.to_owned());
}

#[test]
fn a_depth_stencil_clear_sets_only_the_aspects_its_flags_name_either_way() {
    // ClearDepthStencilView's page: ClearFlags names the aspects cleared, D3D11_CLEAR_DEPTH (1) the depth and
    // D3D11_CLEAR_STENCIL (2) the stencil; an aspect not named keeps what it holds. Four views of one depth texture, of
    // layers 0 to 3: layer 0 cleared for depth alone, layer 1 for stencil alone, layers 2 and 3 for both and then for
    // depth alone or stencil alone. Each layer's one pass clears the aspects named and loads (keeps) the others; the
    // second clear of layers 2 and 3 keeps the first clear's value of the aspect it does not name.
    use wcontainers_direct3d_11::enumerations::{D3D11_CLEAR_DEPTH, D3D11_CLEAR_STENCIL, D3D11_DSV_DIMENSION_TEXTURE2DARRAY};
    use wcontainers_direct3d_11_translated::views::depth_stencil;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_D24_UNORM_S8_UINT;
    let (depth_flag, stencil_flag) = (D3D11_CLEAR_DEPTH.0, D3D11_CLEAR_STENCIL.0);
    let both = depth_flag | stencil_flag;
    let load = String::from("Some(Load)");
    // (layer, the clears in order as (flags, depth, stencil), the pass's depth load and stencil load)
    let rows = [
        (0, vec![(depth_flag, 0.5_f32, 5_u8)], (cleared(0.5_f32.to_bits()), load.clone())),
        (1, vec![(stencil_flag, 0.25, 6)], (load.clone(), cleared(6))),
        (2, vec![(both, 0.75, 9), (depth_flag, 0.125, 3)], (cleared(0.125_f32.to_bits()), cleared(9))),
        (3, vec![(both, 0.625, 8), (stencil_flag, 0.375, 4)], (cleared(0.625_f32.to_bits()), cleared(4))),
    ];
    let target = Texture2DDesc { mip_levels: 1, array_size: 4, ..depth_8x4(0) };
    let words = |layer| [0, layer, 1];
    // Through the traits.
    let api: Api = Translated::new(|| Some(Recorder::new(Some(note_aspect_clear_log))));
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let texture = device.create_texture_2d(&target, &[]).expect("a depth texture");
    for (layer, clears, _) in &rows {
        let asked = stencil_view(DXGI_FORMAT_D24_UNORM_S8_UINT, D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, words(*layer));
        let view = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), Some(&asked)).expect("a depth stencil view");
        for &(flags, depth, stencil) in clears {
            context.clear_depth_stencil_view(&view, flags, depth, stencil);
        }
    }
    // A draw-free read: a copy of the texture into another ends the pending clears' passes.
    let copy = device.create_texture_2d(&target, &[]).expect("a depth texture");
    context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(&texture));
    let log = ASPECT_CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    for (layer, _, (depth, stencil)) in &rows {
        assert_eq!(depth_pass_loads(&log, *layer), vec![format!("{depth} stencil {stencil}")], "layer {layer}: {log:#?}");
    }
    // The front's way in.
    let mut front = front();
    let made = Resource::Texture(front.create_texture(&front_2d(&target), &[]).expect("a depth texture"));
    for (layer, clears, _) in &rows {
        let named = depth_stencil(DXGI_FORMAT_D24_UNORM_S8_UINT.0.cast_unsigned(), D3D11_DSV_DIMENSION_TEXTURE2DARRAY, 0, words(*layer)).expect("a layer");
        let view = front.create_depth_stencil_view(&made, Some(named)).expect("a depth stencil view");
        for &(flags, depth, stencil) in clears {
            front.clear_depth_stencil_view(&view, flags, depth, stencil);
        }
    }
    let copied = Resource::Texture(front.create_texture(&front_2d(&target), &[]).expect("a depth texture"));
    front.copy_resource(&copied, &made).expect("a copy of one shape");
    for (layer, _, (depth, stencil)) in &rows {
        assert_eq!(depth_pass_loads(&front.backend.log, *layer), vec![format!("{depth} stencil {stencil}")], "layer {layer}");
    }
}

#[test]
fn a_read_only_depth_stencil_view_needs_level_11_0_and_answers_its_flags_either_way() {
    // D3D11_DSV_FLAG's page: a read-only depth stencil view (D3D11_DSV_READ_ONLY_DEPTH 1, D3D11_DSV_READ_ONLY_STENCIL 2,
    // alone or together) is for feature level 11_0 and above; below it CreateDepthStencilView is E_INVALIDARG. A view
    // with no read-only flag is made at every level. GetDesc answers the flags as given.
    use wcontainers_direct3d_11::DepthStencilView as _;
    use wcontainers_direct3d_11::enumerations::{D3D11_DSV_DIMENSION_TEXTURE2D, D3D11_DSV_READ_ONLY_DEPTH, D3D11_DSV_READ_ONLY_STENCIL};
    use wcontainers_direct3d_11_translated::views::depth_stencil;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_D24_UNORM_S8_UINT;
    let (depth, stencil) = (D3D11_DSV_READ_ONLY_DEPTH.0.cast_unsigned(), D3D11_DSV_READ_ONLY_STENCIL.0.cast_unsigned());
    let format = DXGI_FORMAT_D24_UNORM_S8_UINT;
    let api = api();
    for level in [D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0] {
        let (device, _, _) = create(&api, CreateDeviceFlag::default(), &[level]).expect("a device");
        let texture = device.create_texture_2d(&depth_8x4(0), &[]).expect("a depth texture");
        let mut front = Front::new(Recorder::new(None), &[level.0.cast_unsigned()]).expect("a front");
        let made = Resource::Texture(front.create_texture(&front_2d(&depth_8x4(0)), &[]).expect("a depth texture"));
        for flags in [0, depth, stencil, depth | stencil] {
            let taken = flags == 0 || level.0 >= D3D_FEATURE_LEVEL_11_0.0;
            let asked = stencil_view(format, D3D11_DSV_DIMENSION_TEXTURE2D, flags, [1, 0, 0]);
            let view = device.create_depth_stencil_view(ResourceRef::Texture2D(&texture), Some(&asked));
            assert_eq!(view.as_ref().err(), if taken { None } else { Some(&E_INVALIDARG) }, "{level:?} {flags}");
            if let Ok(view) = view {
                assert_eq!(view.get_desc().flags, flags, "{level:?}");
            }
            let named = depth_stencil(format.0.cast_unsigned(), D3D11_DSV_DIMENSION_TEXTURE2D, flags, [1, 0, 0]).expect("level 1");
            match front.create_depth_stencil_view(&made, Some(named)) {
                Ok(view) => assert_eq!((taken, view.desc.read_only), (true, flags), "{level:?} {flags}"),
                Err(refused) => assert!(!taken && matches!(refused, Error::InvalidArg(_)), "{level:?} {flags}: {refused:?}"),
            }
        }
    }
}

#[test]
fn a_device_is_made_with_each_creation_flag_alone_and_in_pairs_and_answers_them_as_given() {
    // D3D11CreateDevice's page and D3D11_CREATE_DEVICE_FLAG's: the debug layer is an SDK component this library has not,
    // so a device asked with D3D11_CREATE_DEVICE_DEBUG is DXGI_ERROR_SDK_COMPONENT_MISSING; a device that must have
    // video is refused as an adapter without video refuses it, DXGI_ERROR_UNSUPPORTED (which of the two a request of
    // both answers no page names: either); every other flag, alone or with another, makes a device whose
    // GetCreationFlags answers the flags as given (ID3D11Device::GetCreationFlags's page).
    use wcontainers_direct3d_11::enumerations::*;
    let every = [
        D3D11_CREATE_DEVICE_SINGLETHREADED, D3D11_CREATE_DEVICE_DEBUG, D3D11_CREATE_DEVICE_SWITCH_TO_REF,
        D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
        D3D11_CREATE_DEVICE_DEBUGGABLE, D3D11_CREATE_DEVICE_PREVENT_ALTERING_LAYER_SETTINGS_FROM_REGISTRY,
        D3D11_CREATE_DEVICE_DISABLE_GPU_TIMEOUT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
    ];
    let mut asked: Vec<Vec<CreateDeviceFlag>> = every.iter().map(|flag| vec![*flag]).collect();
    for (at, first) in every.iter().enumerate() {
        asked.extend(every[at + 1..].iter().map(|second| vec![*first, *second]));
    }
    assert_eq!(asked.len(), 9 + 36);
    let api = api();
    for flags in asked {
        let given = CreateDeviceFlag(flags.iter().map(|flag| flag.0).sum());
        let mut answers = vec![];
        if flags.contains(&D3D11_CREATE_DEVICE_DEBUG) {
            answers.push(Err(DXGI_ERROR_SDK_COMPONENT_MISSING));
        }
        if flags.contains(&D3D11_CREATE_DEVICE_VIDEO_SUPPORT) {
            answers.push(Err(DXGI_ERROR_UNSUPPORTED));
        }
        if answers.is_empty() {
            answers.push(Ok(given.0));
        }
        let made = create(&api, given, &[D3D_FEATURE_LEVEL_11_0]).map(|(device, _, _)| device.get_creation_flags());
        assert!(answers.contains(&made), "{flags:?}: {made:?}, not one of {answers:?}");
    }
}

#[test]
fn a_map_that_may_not_wait_is_told_the_copy_is_still_drawing_and_one_that_waits_is_not() {
    // Map's page: with D3D11_MAP_FLAG_DO_NOT_WAIT a map of a resource the GPU still works on answers
    // DXGI_ERROR_WAS_STILL_DRAWING; without it the map waits for that work. A back end whose read backs end only at a
    // submit: a copy into a staging buffer is not done until then.
    use wcontainers_direct3d_11::enumerations::D3D11_MAP_FLAG_DO_NOT_WAIT;
    use wcontainers_directx_graphics_infrastructure_interface::constants::DXGI_ERROR_WAS_STILL_DRAWING;
    let api: Api = Translated::new(|| {
        let mut backend = Recorder::new(None);
        backend.reads_need_submit = true;
        Some(backend)
    });
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let source = device.create_buffer(&desc(16, D3D11_USAGE_DEFAULT, 0), Some(&initial(counting(16)))).expect("a buffer");
    let flag = D3D11_MAP_FLAG_DO_NOT_WAIT.0.cast_unsigned();
    let early = device.create_buffer(&staging(16), None).expect("a staging buffer");
    context.copy_resource(ResourceRef::Buffer(&early), ResourceRef::Buffer(&source));
    assert_eq!(context.map(ResourceRef::Buffer(&early), 0, D3D11_MAP_READ, flag).err(), Some(DXGI_ERROR_WAS_STILL_DRAWING));
    // That answer submitted the work: the same map again is answered, with the bytes copied.
    let mapped = context.map(ResourceRef::Buffer(&early), 0, D3D11_MAP_READ, flag).expect("the copy is done");
    assert_eq!(mapped.data.held(), counting(16));
    context.unmap(ResourceRef::Buffer(&early), 0);
    // A map that waits is answered at once, with the bytes copied.
    let waited = device.create_buffer(&staging(16), None).expect("a staging buffer");
    context.copy_resource(ResourceRef::Buffer(&waited), ResourceRef::Buffer(&source));
    assert_eq!(read(&context, &waited), counting(16));
}

/// Every member is read from the same words, as D3D11_SHADER_RESOURCE_VIEW_DESC's union holds them (each member's fields
/// in order from word 0).
fn shader_view(format: wcontainers_directx_graphics_infrastructure_interface::enumerations::Format, dimension: wcontainers_direct3d_common::enumerations::SrvDimension, [first, second, third, fourth]: [u32; 4]) -> wcontainers_direct3d_11::structures::ShaderResourceViewDesc {
    use wcontainers_direct3d_11::structures::*;
    ShaderResourceViewDesc {
        format,
        view_dimension: dimension,
        anonymous: ShaderResourceViewDescAnonymous {
            buffer: BufferSrv { anonymous1: BufferSrvAnonymous1 { first_element: first, element_offset: first }, anonymous2: BufferSrvAnonymous2 { num_elements: second, element_width: second } },
            texture_1d: Tex1DSrv { most_detailed_mip: first, mip_levels: second },
            texture_1d_array: Tex1DArraySrv { most_detailed_mip: first, mip_levels: second, first_array_slice: third, array_size: fourth },
            texture_2d: Tex2DSrv { most_detailed_mip: first, mip_levels: second },
            texture_2d_array: Tex2DArraySrv { most_detailed_mip: first, mip_levels: second, first_array_slice: third, array_size: fourth },
            texture_2dms: Tex2DmsSrv { unused_field_nothing_to_define: first },
            texture_2dms_array: Tex2DmsArraySrv { first_array_slice: first, array_size: second },
            texture_3d: Tex3DSrv { most_detailed_mip: first, mip_levels: second },
            texture_cube: TexcubeSrv { most_detailed_mip: first, mip_levels: second },
            texture_cube_array: TexcubeArraySrv { most_detailed_mip: first, mip_levels: second, first_2d_array_face: third, num_cubes: fourth },
            buffer_ex: BufferexSrv { first_element: first, num_elements: second, flags: third },
        },
    }
}

/// Every member is read from the same words, as D3D11_UNORDERED_ACCESS_VIEW_DESC's union holds them (each member's
/// fields in order from word 0).
fn access_view(format: wcontainers_directx_graphics_infrastructure_interface::enumerations::Format, dimension: wcontainers_direct3d_11::enumerations::UavDimension, [first, second, third]: [u32; 3]) -> wcontainers_direct3d_11::structures::UnorderedAccessViewDesc {
    use wcontainers_direct3d_11::structures::*;
    UnorderedAccessViewDesc {
        format,
        view_dimension: dimension,
        anonymous: UnorderedAccessViewDescAnonymous {
            buffer: BufferUav { first_element: first, num_elements: second, flags: third },
            texture_1d: Tex1DUav { mip_slice: first },
            texture_1d_array: Tex1DArrayUav { mip_slice: first, first_array_slice: second, array_size: third },
            texture_2d: Tex2DUav { mip_slice: first },
            texture_2d_array: Tex2DArrayUav { mip_slice: first, first_array_slice: second, array_size: third },
            texture_3d: Tex3DUav { mip_slice: first, first_w_slice: second, w_size: third },
        },
    }
}

/// A texture of R8G8B8A8_UNORM shaders read, `bind` added: 8 x 8 texels, three levels, twelve layers, two cubes where
/// `misc` says it is one.
fn shaded_8x8(bind: u32, misc: u32) -> Texture2DDesc {
    use wcontainers_direct3d_11::enumerations::D3D11_BIND_SHADER_RESOURCE;
    Texture2DDesc {
        mip_levels: 3,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned() | bind,
        cpu_access_flags: 0,
        misc_flags: misc,
        ..staging_2d(8, 8, 12)
    }
}

/// A buffer of 16 bytes bound as `bind`, of `misc` and `stride`.
fn bound_16(bind: u32, misc: u32, stride: u32) -> BufferDesc {
    BufferDesc { bind_flags: bind, misc_flags: misc, structure_byte_stride: stride, ..desc(16, D3D11_USAGE_DEFAULT, 0) }
}

#[test]
fn each_shader_resource_view_dimension_reads_its_member_and_answers_it_either_way() {
    // D3D11_SHADER_RESOURCE_VIEW_DESC's page: each dimension reads its own member of the union, D3D11_TEX2D_SRV
    // (MostDetailedMip, MipLevels), D3D11_TEX2D_ARRAY_SRV (with FirstArraySlice, ArraySize), D3D11_TEXCUBE_SRV,
    // D3D11_TEXCUBE_ARRAY_SRV (with First2DArrayFace, NumCubes: six faces each), D3D11_TEX1D(_ARRAY)_SRV, D3D11_TEX3D_SRV,
    // D3D11_TEX2DMS(_ARRAY)_SRV, D3D11_BUFFER_SRV (FirstElement, NumElements) and D3D11_BUFFEREX_SRV (with Flags). GetDesc
    // answers the description, GetResource the resource viewed, GetDevice the device. Every number its own.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11::{ResourceObject, ShaderResourceView as _, View as _};
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim};
    use wcontainers_direct3d_11_translated::views::{Shader, shader_resource, shader_resource_back};
    use wcontainers_direct3d_common::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::{DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_UNKNOWN};
    let rgba = DXGI_FORMAT_R8G8B8A8_UNORM;
    let format = rgba.0.cast_unsigned();
    let cube = D3D11_RESOURCE_MISC_TEXTURECUBE.0.cast_unsigned();
    let (device, _, _) = at_11_0();
    let mut front = front();
    // (texture, dimension, words, the view the front makes of it: dimension, first level, levels, first layer, layers)
    let flat = shaded_8x8(0, 0);
    let cubes = shaded_8x8(0, cube);
    let line = wcontainers_direct3d_11::structures::Texture1DDesc { width: 8, mip_levels: 3, array_size: 4, format: rgba, usage: D3D11_USAGE_DEFAULT, bind_flags: D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned(), cpu_access_flags: 0, misc_flags: 0 };
    let volume = wcontainers_direct3d_11::structures::Texture3DDesc { mip_levels: 2, bind_flags: D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned(), ..volume_4x2x3(D3D11_USAGE_DEFAULT, 0) };
    // A multisampled texture of this front is one level and one layer, drawn into.
    let sampled = Texture2DDesc { mip_levels: 1, array_size: 1, sample_desc: SampleDesc { count: 4, quality: 0 }, ..shaded_8x8(D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), 0) };
    let texture_2d = device.create_texture_2d(&flat, &[]).expect("a texture");
    let texture_cube = device.create_texture_2d(&cubes, &[]).expect("a cube texture");
    let texture_1d = device.create_texture_1d(&line, &[]).expect("a 1D texture");
    let texture_3d = device.create_texture_3d(&volume, &[]).expect("a 3D texture");
    let texture_ms = device.create_texture_2d(&sampled, &[]).expect("a multisampled texture");
    let front_1d = wcontainers_direct3d_11_translated::desc::TextureDesc { dimension: wcontainers_direct3d_11_translated::desc::TexDim::D1, height: 1, array_size: 4, ..front_2d(&flat) };
    let front_3d = wcontainers_direct3d_11_translated::desc::TextureDesc { dimension: wcontainers_direct3d_11_translated::desc::TexDim::D3, width: 4, height: 2, depth: 3, mip_levels: 2, array_size: 1, ..front_2d(&flat) };
    let made = [
        Resource::Texture(front.create_texture(&front_2d(&flat), &[]).expect("a texture")),
        Resource::Texture(front.create_texture(&front_2d(&cubes), &[]).expect("a cube texture")),
        Resource::Texture(front.create_texture(&front_1d, &[]).expect("a 1D texture")),
        Resource::Texture(front.create_texture(&front_3d, &[]).expect("a 3D texture")),
        Resource::Texture(front.create_texture(&front_2d(&sampled), &[]).expect("a multisampled texture")),
    ];
    let rows = [
        (0, D3D_SRV_DIMENSION_TEXTURE2D, [1, 2, 0, 0], (ViewDim::Texture2D, 1, 2, 0, 1)),
        (0, D3D_SRV_DIMENSION_TEXTURE2DARRAY, [0, 3, 2, 5], (ViewDim::Texture2DArray, 0, 3, 2, 5)),
        (1, D3D_SRV_DIMENSION_TEXTURECUBE, [1, 1, 0, 0], (ViewDim::TextureCube, 1, 1, 0, 6)),
        (1, D3D_SRV_DIMENSION_TEXTURECUBEARRAY, [0, 2, 6, 1], (ViewDim::TextureCubeArray, 0, 2, 6, 6)),
        (2, D3D_SRV_DIMENSION_TEXTURE1D, [2, 1, 0, 0], (ViewDim::Texture1D, 2, 1, 0, 1)),
        (2, D3D_SRV_DIMENSION_TEXTURE1DARRAY, [1, 2, 1, 3], (ViewDim::Texture1DArray, 1, 2, 1, 3)),
        (3, D3D_SRV_DIMENSION_TEXTURE3D, [1, 1, 0, 0], (ViewDim::Texture3D, 1, 1, 0, 1)),
        (4, D3D_SRV_DIMENSION_TEXTURE2DMS, [0, 0, 0, 0], (ViewDim::Texture2DMS, 0, 1, 0, 1)),
        (4, D3D_SRV_DIMENSION_TEXTURE2DMSARRAY, [0, 1, 0, 0], (ViewDim::Texture2DMSArray, 0, 1, 0, 1)),
    ];
    for (texture, dimension, words, (view_dimension, first_mip, mip_count, first_layer, layer_count)) in rows {
        let wanted = ViewDesc { format, dimension: view_dimension, first_mip, mip_count, first_layer, layer_count, read_only: 0 };
        let named = shader_resource(format, dimension, words).expect("a texture's description");
        assert_eq!(named, Shader::Texture(wanted), "{dimension:?}");
        let made_view = front.create_shader_resource_view(&made[texture], Some(named)).expect("a shader resource view");
        let seen = match &*made_view {
            wcontainers_direct3d_11_translated::object::ShaderView::Texture(view) => view.desc,
            wcontainers_direct3d_11_translated::object::ShaderView::Buffer(_) => panic!("{dimension:?}: a texture's view"),
        };
        // (Level 1 of the 3D texture is one slice deep.)
        assert_eq!(seen, wanted, "{dimension:?}");
        assert_eq!(shader_resource_back(&seen), (dimension, words), "{dimension:?}");
        let asked = shader_view(rgba, dimension, words);
        let resource = match texture {
            0 => ResourceRef::Texture2D(&texture_2d),
            1 => ResourceRef::Texture2D(&texture_cube),
            2 => ResourceRef::Texture1D(&texture_1d),
            3 => ResourceRef::Texture3D(&texture_3d),
            _ => ResourceRef::Texture2D(&texture_ms),
        };
        let view = device.create_shader_resource_view(resource, Some(&asked)).expect("a shader resource view");
        assert_eq!(view.get_desc(), asked, "{dimension:?}");
        assert!(view.get_device() == Some(device.clone()));
    }
    let view = device.create_shader_resource_view(ResourceRef::Texture2D(&texture_2d), None).expect("a view of the whole");
    // With no description: every level and every layer, as a 2D array (CreateShaderResourceView's page: NULL views the
    // entire resource).
    assert_eq!(view.get_desc(), shader_view(rgba, D3D_SRV_DIMENSION_TEXTURE2DARRAY, [0, 3, 0, 12]));
    assert!(matches!(view.get_resource(), Some(ResourceObject::Texture2D(viewed)) if viewed == texture_2d));
    // Buffers: a raw view's words 0 to 2 and a structured view's elements 0 to 3 of 4 bytes, each answered as given (a
    // typed buffer view is served only where the back end claims typed buffers).
    let shader = D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned();
    let raw_flag = D3D11_BUFFEREX_SRV_FLAG_RAW.0.cast_unsigned();
    let cases = [
        (bound_16(shader, D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS.0.cast_unsigned(), 0), shader_view(DXGI_FORMAT_R32_TYPELESS, D3D_SRV_DIMENSION_BUFFEREX, [0, 3, raw_flag, 0]), (39, 0, 3, raw_flag)),
        (bound_16(shader, D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0.cast_unsigned(), 4), shader_view(DXGI_FORMAT_UNKNOWN, D3D_SRV_DIMENSION_BUFFEREX, [0, 4, 0, 0]), (0, 0, 4, 0)),
    ];
    for (buffer_desc, asked, (format, first, count, flags)) in cases {
        let buffer = device.create_buffer(&buffer_desc, None).expect("a buffer");
        let view = device.create_shader_resource_view(ResourceRef::Buffer(&buffer), Some(&asked)).expect("a view of elements");
        assert_eq!(view.get_desc(), asked);
        assert!(matches!(view.get_resource(), Some(ResourceObject::Buffer(viewed)) if viewed == buffer));
        let named = shader_resource(asked.format.0.cast_unsigned(), asked.view_dimension, [asked.anonymous.buffer_ex.first_element, asked.anonymous.buffer_ex.num_elements, asked.anonymous.buffer_ex.flags, 0]).expect("a buffer's description");
        assert_eq!(named, Shader::Buffer { format, first, count, flags });
        let held = Resource::Buffer(front.create_buffer(&front_desc(&buffer_desc), None).expect("a buffer"));
        assert!(front.create_shader_resource_view(&held, Some(named)).is_ok(), "{asked:?}");
    }
    // A BUFFER view (D3D11_BUFFER_SRV) has no flags: its third word belongs to no member it reads.
    let float = DXGI_FORMAT_R32_FLOAT.0.cast_unsigned();
    assert_eq!(shader_resource(float, D3D_SRV_DIMENSION_BUFFER, [1, 2, raw_flag, 0]), Ok(Shader::Buffer { format: float, first: 1, count: 2, flags: 0 }));
}

#[test]
fn a_shader_resource_view_direct3d_refuses_is_invalid_either_way() {
    // CreateShaderResourceView is E_INVALIDARG for a resource not made with D3D11_BIND_SHADER_RESOURCE, a dimension
    // D3D_SRV_DIMENSION does not name (UNKNOWN or past BUFFEREX), a dimension of another kind of resource, levels past the
    // texture's, and a buffer with no description (a buffer has no format to view it as). Nothing is made.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11_translated::views::shader_resource;
    use wcontainers_direct3d_common::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_R32_FLOAT;
    let rgba = DXGI_FORMAT_R8G8B8A8_UNORM;
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&shaded_8x8(0, 0), &[]).expect("a texture");
    let unbound = device.create_texture_2d(&Texture2DDesc { bind_flags: D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), ..shaded_8x8(0, 0) }, &[]).expect("a render target");
    let buffer = device.create_buffer(&bound_16(D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned(), 0, 0), None).expect("a buffer");
    let refusals = [
        (ResourceRef::Texture2D(&unbound), Some(shader_view(rgba, D3D_SRV_DIMENSION_TEXTURE2D, [0, 1, 0, 0]))),
        (ResourceRef::Texture2D(&texture), Some(shader_view(rgba, D3D_SRV_DIMENSION_UNKNOWN, [0, 1, 0, 0]))),
        (ResourceRef::Texture2D(&texture), Some(shader_view(rgba, SrvDimension(D3D_SRV_DIMENSION_BUFFEREX.0 + 1), [0, 1, 0, 0]))),
        (ResourceRef::Texture2D(&texture), Some(shader_view(DXGI_FORMAT_R32_FLOAT, D3D_SRV_DIMENSION_BUFFER, [0, 1, 0, 0]))),
        (ResourceRef::Buffer(&buffer), Some(shader_view(DXGI_FORMAT_R32_FLOAT, D3D_SRV_DIMENSION_TEXTURE2D, [0, 1, 0, 0]))),
        (ResourceRef::Texture2D(&texture), Some(shader_view(rgba, D3D_SRV_DIMENSION_TEXTURE2D, [2, 2, 0, 0]))),
        (ResourceRef::Buffer(&buffer), None),
    ];
    for (resource, asked) in refusals {
        assert_eq!(device.create_shader_resource_view(resource, asked.as_ref()).err(), Some(E_INVALIDARG), "{asked:?}");
    }
    // The front's way in: the dimension no description names, and a buffer with no description.
    assert!(invalid(shader_resource(rgba.0.cast_unsigned(), D3D_SRV_DIMENSION_UNKNOWN, [0, 1, 0, 0])));
    assert!(invalid(shader_resource(rgba.0.cast_unsigned(), SrvDimension(D3D_SRV_DIMENSION_BUFFEREX.0 + 1), [0, 1, 0, 0])));
    let mut front = front();
    let held = Resource::Buffer(front.create_buffer(&front_desc(&bound_16(D3D11_BIND_SHADER_RESOURCE.0.cast_unsigned(), 0, 0)), None).expect("a buffer"));
    assert!(invalid(front.create_shader_resource_view(&held, None)));
}

#[test]
fn each_unordered_access_view_dimension_reads_its_member_and_answers_it_either_way() {
    // D3D11_UNORDERED_ACCESS_VIEW_DESC's page: each dimension reads its own member, D3D11_TEX2D_UAV (MipSlice),
    // D3D11_TEX2D_ARRAY_UAV (MipSlice, FirstArraySlice, ArraySize), D3D11_TEX1D(_ARRAY)_UAV, D3D11_TEX3D_UAV (MipSlice,
    // FirstWSlice, WSize) and D3D11_BUFFER_UAV (FirstElement, NumElements, Flags). An unordered access view sees one level.
    // GetDesc answers the description, GetResource the resource viewed, GetDevice the device.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11::{ResourceObject, UnorderedAccessView as _, View as _};
    use wcontainers_direct3d_11_translated::desc::{ViewDesc, ViewDim};
    use wcontainers_direct3d_11_translated::views::{Shader, unordered_access, unordered_access_back};
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::{DXGI_FORMAT_R32_UINT, DXGI_FORMAT_R32_TYPELESS};
    let uint = DXGI_FORMAT_R32_UINT;
    let format = uint.0.cast_unsigned();
    let access = D3D11_BIND_UNORDERED_ACCESS.0.cast_unsigned();
    let flat = Texture2DDesc { format: uint, bind_flags: access, array_size: 5, ..shaded_8x8(0, 0) };
    let line = wcontainers_direct3d_11::structures::Texture1DDesc { width: 8, mip_levels: 3, array_size: 4, format: uint, usage: D3D11_USAGE_DEFAULT, bind_flags: access, cpu_access_flags: 0, misc_flags: 0 };
    let volume = wcontainers_direct3d_11::structures::Texture3DDesc { format: uint, depth: 4, bind_flags: access, ..volume_4x2x3(D3D11_USAGE_DEFAULT, 0) };
    let (device, _, _) = at_11_0();
    let texture_2d = device.create_texture_2d(&flat, &[]).expect("a texture");
    let texture_1d = device.create_texture_1d(&line, &[]).expect("a 1D texture");
    let texture_3d = device.create_texture_3d(&volume, &[]).expect("a 3D texture");
    let mut front = front();
    let front_1d = wcontainers_direct3d_11_translated::desc::TextureDesc { dimension: wcontainers_direct3d_11_translated::desc::TexDim::D1, height: 1, array_size: 4, ..front_2d(&flat) };
    let front_3d = wcontainers_direct3d_11_translated::desc::TextureDesc { dimension: wcontainers_direct3d_11_translated::desc::TexDim::D3, width: 4, height: 2, depth: 4, mip_levels: 1, array_size: 1, ..front_2d(&flat) };
    let made = [
        Resource::Texture(front.create_texture(&front_2d(&flat), &[]).expect("a texture")),
        Resource::Texture(front.create_texture(&front_1d, &[]).expect("a 1D texture")),
        Resource::Texture(front.create_texture(&front_3d, &[]).expect("a 3D texture")),
    ];
    let rows = [
        (0, D3D11_UAV_DIMENSION_TEXTURE2D, [1, 0, 0], (ViewDim::Texture2D, 1, 0, 1)),
        (0, D3D11_UAV_DIMENSION_TEXTURE2DARRAY, [2, 1, 3], (ViewDim::Texture2DArray, 2, 1, 3)),
        (1, D3D11_UAV_DIMENSION_TEXTURE1D, [2, 0, 0], (ViewDim::Texture1D, 2, 0, 1)),
        (1, D3D11_UAV_DIMENSION_TEXTURE1DARRAY, [1, 1, 2], (ViewDim::Texture1DArray, 1, 1, 2)),
        (2, D3D11_UAV_DIMENSION_TEXTURE3D, [0, 1, 2], (ViewDim::Texture3D, 0, 1, 2)),
    ];
    for (texture, dimension, words, (view_dimension, first_mip, first_layer, layer_count)) in rows {
        let wanted = ViewDesc { format, dimension: view_dimension, first_mip, mip_count: 1, first_layer, layer_count, read_only: 0 };
        let named = unordered_access(format, dimension, words).expect("a texture's description");
        assert_eq!(named, Shader::Texture(wanted), "{dimension:?}");
        let made_view = front.create_unordered_access_view(&made[texture], Some(named)).expect("an unordered access view");
        let seen = match &*made_view {
            wcontainers_direct3d_11_translated::object::ShaderView::Texture(view) => view.desc,
            wcontainers_direct3d_11_translated::object::ShaderView::Buffer(_) => panic!("{dimension:?}: a texture's view"),
        };
        assert_eq!(seen, wanted, "{dimension:?}");
        assert_eq!(unordered_access_back(&seen), (dimension, words), "{dimension:?}");
        let asked = access_view(uint, dimension, words);
        let resource = match texture {
            0 => ResourceRef::Texture2D(&texture_2d),
            1 => ResourceRef::Texture1D(&texture_1d),
            _ => ResourceRef::Texture3D(&texture_3d),
        };
        let view = device.create_unordered_access_view(resource, Some(&asked)).expect("an unordered access view");
        assert_eq!(view.get_desc(), asked, "{dimension:?}");
        assert!(view.get_device() == Some(device.clone()));
    }
    // With no description: the first level and every layer, as a 2D array.
    let whole = device.create_unordered_access_view(ResourceRef::Texture2D(&texture_2d), None).expect("a view of the whole");
    assert_eq!(whole.get_desc(), access_view(uint, D3D11_UAV_DIMENSION_TEXTURE2DARRAY, [0, 0, 5]));
    assert!(matches!(whole.get_resource(), Some(ResourceObject::Texture2D(viewed)) if viewed == texture_2d));
    // Buffers: typed elements 1 and 2 of R32_UINT, and a raw view's words 0 to 3, each answered as given.
    let raw = D3D11_BUFFER_UAV_FLAG_RAW.0.cast_unsigned();
    let cases = [
        (bound_16(access, 0, 0), access_view(uint, D3D11_UAV_DIMENSION_BUFFER, [1, 2, 0])),
        (bound_16(access, D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS.0.cast_unsigned(), 0), access_view(DXGI_FORMAT_R32_TYPELESS, D3D11_UAV_DIMENSION_BUFFER, [0, 4, raw])),
    ];
    for (buffer_desc, asked) in cases {
        let buffer = device.create_buffer(&buffer_desc, None).expect("a buffer");
        let view = device.create_unordered_access_view(ResourceRef::Buffer(&buffer), Some(&asked)).expect("a view of elements");
        assert_eq!(view.get_desc(), asked);
        assert!(matches!(view.get_resource(), Some(ResourceObject::Buffer(viewed)) if viewed == buffer));
        let words = [asked.anonymous.buffer.first_element, asked.anonymous.buffer.num_elements, asked.anonymous.buffer.flags];
        let named = unordered_access(asked.format.0.cast_unsigned(), D3D11_UAV_DIMENSION_BUFFER, words).expect("a buffer's description");
        assert_eq!(named, Shader::Buffer { format: asked.format.0.cast_unsigned(), first: words[0], count: words[1], flags: words[2] });
        let held = Resource::Buffer(front.create_buffer(&front_desc(&buffer_desc), None).expect("a buffer"));
        assert!(front.create_unordered_access_view(&held, Some(named)).is_ok(), "{asked:?}");
    }
}

#[test]
fn an_unordered_access_view_direct3d_refuses_is_invalid_either_way() {
    // CreateUnorderedAccessView is E_INVALIDARG for a resource not made with D3D11_BIND_UNORDERED_ACCESS, a dimension
    // D3D11_UAV_DIMENSION does not name (UNKNOWN, the multisampled 6 and 7 it leaves out, past TEXTURE3D), a dimension of
    // another kind of resource, a level past the texture's, and a buffer with no description. Nothing is made.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_direct3d_11_translated::views::unordered_access;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::DXGI_FORMAT_R32_UINT;
    let uint = DXGI_FORMAT_R32_UINT;
    let access = D3D11_BIND_UNORDERED_ACCESS.0.cast_unsigned();
    let (device, _, _) = at_11_0();
    let texture = device.create_texture_2d(&Texture2DDesc { format: uint, bind_flags: access, ..shaded_8x8(0, 0) }, &[]).expect("a texture");
    let unbound = device.create_texture_2d(&Texture2DDesc { format: uint, ..shaded_8x8(0, 0) }, &[]).expect("a texture shaders read");
    let buffer = device.create_buffer(&bound_16(access, 0, 0), None).expect("a buffer");
    let unnamed = [D3D11_UAV_DIMENSION_UNKNOWN, UavDimension(6), UavDimension(7), UavDimension(D3D11_UAV_DIMENSION_TEXTURE3D.0 + 1)];
    let mut refusals: Vec<_> = unnamed.iter().map(|dimension| (ResourceRef::Texture2D(&texture), Some(access_view(uint, *dimension, [0, 0, 1])))).collect();
    refusals.extend([
        (ResourceRef::Texture2D(&unbound), Some(access_view(uint, D3D11_UAV_DIMENSION_TEXTURE2D, [0, 0, 0]))),
        (ResourceRef::Texture2D(&texture), Some(access_view(uint, D3D11_UAV_DIMENSION_BUFFER, [0, 1, 0]))),
        (ResourceRef::Buffer(&buffer), Some(access_view(uint, D3D11_UAV_DIMENSION_TEXTURE2D, [0, 0, 0]))),
        (ResourceRef::Texture2D(&texture), Some(access_view(uint, D3D11_UAV_DIMENSION_TEXTURE2D, [3, 0, 0]))),
        (ResourceRef::Buffer(&buffer), None),
    ]);
    for (resource, asked) in refusals {
        assert_eq!(device.create_unordered_access_view(resource, asked.as_ref()).err(), Some(E_INVALIDARG), "{asked:?}");
    }
    for dimension in unnamed {
        assert!(invalid(unordered_access(uint.0.cast_unsigned(), dimension, [0, 0, 1])), "{dimension:?}");
    }
    let mut front = front();
    let held = Resource::Buffer(front.create_buffer(&front_desc(&bound_16(access, 0, 0)), None).expect("a buffer"));
    assert!(invalid(front.create_unordered_access_view(&held, None)));
}

#[test]
fn append_and_counter_views_are_of_structured_buffers_and_one_or_the_other() {
    // D3D11_BUFFER_UAV_FLAG's page: APPEND and COUNTER are for a structured buffer's view (a RWStructuredBuffer), and the
    // front's rule (device.rs `create_buffer_uav`) takes one or the other, never both, and neither with RAW. A structured
    // buffer's view with one is made; with both, or on a typed or raw view, it is E_INVALIDARG.
    use wcontainers_direct3d_11::UnorderedAccessView as _;
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::{DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32_UINT, DXGI_FORMAT_UNKNOWN};
    let access = D3D11_BIND_UNORDERED_ACCESS.0.cast_unsigned();
    let (raw, append, counter) = (D3D11_BUFFER_UAV_FLAG_RAW.0.cast_unsigned(), D3D11_BUFFER_UAV_FLAG_APPEND.0.cast_unsigned(), D3D11_BUFFER_UAV_FLAG_COUNTER.0.cast_unsigned());
    let (device, _, _) = at_11_0();
    let structured = device.create_buffer(&bound_16(access, D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0.cast_unsigned(), 4), None).expect("a structured buffer");
    let typed = device.create_buffer(&bound_16(access, 0, 0), None).expect("a typed buffer");
    let words = device.create_buffer(&bound_16(access, D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS.0.cast_unsigned(), 0), None).expect("a buffer raw views read");
    for flags in [append, counter] {
        let asked = access_view(DXGI_FORMAT_UNKNOWN, D3D11_UAV_DIMENSION_BUFFER, [0, 4, flags]);
        let view = device.create_unordered_access_view(ResourceRef::Buffer(&structured), Some(&asked)).expect("an append or counter view");
        assert_eq!(view.get_desc(), asked);
    }
    let refused = [
        (&structured, access_view(DXGI_FORMAT_UNKNOWN, D3D11_UAV_DIMENSION_BUFFER, [0, 4, append | counter])),
        (&typed, access_view(DXGI_FORMAT_R32_UINT, D3D11_UAV_DIMENSION_BUFFER, [0, 4, append])),
        (&typed, access_view(DXGI_FORMAT_R32_UINT, D3D11_UAV_DIMENSION_BUFFER, [0, 4, counter])),
        (&words, access_view(DXGI_FORMAT_R32_TYPELESS, D3D11_UAV_DIMENSION_BUFFER, [0, 4, raw | counter])),
    ];
    for (buffer, asked) in refused {
        assert_eq!(device.create_unordered_access_view(ResourceRef::Buffer(buffer), Some(&asked)).err(), Some(E_INVALIDARG), "{asked:?}");
    }
}

static UAV_CLEAR_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn note_uav_clear_log(line: &str) {
    UAV_CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line.to_owned());
}

#[test]
fn an_unordered_access_view_is_cleared_to_its_values_either_way() {
    // ClearUnorderedAccessViewUint's page: each element the view sees takes the values' low bits, channel by channel (an
    // R32_UINT element its first value); ClearUnorderedAccessViewFloat's: a view of floats takes the values as floats.
    // Elements 1 and 2 of a 16-byte buffer of R32_UINT are bytes 4 to 11; a texture's view clears its own level and
    // layers alone.
    use wcontainers_direct3d_11::enumerations::*;
    use wcontainers_directx_graphics_infrastructure_interface::enumerations::{DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_UINT};
    let access = D3D11_BIND_UNORDERED_ACCESS.0.cast_unsigned();
    let api: Api = Translated::new(|| Some(Recorder::new(Some(note_uav_clear_log))));
    let (device, _, context) = create(&api, CreateDeviceFlag::default(), &[D3D_FEATURE_LEVEL_11_0]).expect("a device");
    let buffer = device.create_buffer(&bound_16(access, 0, 0), None).expect("a buffer");
    let elements = device.create_unordered_access_view(ResourceRef::Buffer(&buffer), Some(&access_view(DXGI_FORMAT_R32_UINT, D3D11_UAV_DIMENSION_BUFFER, [1, 2, 0]))).expect("a view of elements");
    context.clear_unordered_access_view_uint(&elements, &[7, 8, 9, 10]);
    let floats = Texture2DDesc { format: DXGI_FORMAT_R32_FLOAT, bind_flags: access | D3D11_BIND_RENDER_TARGET.0.cast_unsigned(), ..shaded_8x8(0, 0) };
    let texture = device.create_texture_2d(&floats, &[]).expect("a texture");
    let layers = device.create_unordered_access_view(ResourceRef::Texture2D(&texture), Some(&access_view(DXGI_FORMAT_R32_FLOAT, D3D11_UAV_DIMENSION_TEXTURE2DARRAY, [1, 2, 3]))).expect("a view of layers");
    context.clear_unordered_access_view_float(&layers, &[0.5, 0.25, 0.125, 1.0]);
    let copy = device.create_texture_2d(&floats, &[]).expect("a texture");
    context.copy_resource(ResourceRef::Texture2D(&copy), ResourceRef::Texture2D(&texture));
    let log = UAV_CLEAR_LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let seven = 7_u32.to_le_bytes();
    let buffer_clears: Vec<&String> = log.iter().filter(|line| line.starts_with("clear_buffer ")).collect();
    assert_eq!(buffer_clears.len(), 1, "{log:#?}");
    assert!(buffer_clears[0].ends_with(&format!(" at 4 8 bytes pattern {seven:?}")), "{log:#?}");
    // One pass for each layer the view sees, each clearing level 1 of that layer to the values' bits.
    let bits = [0.5_f32, 0.25, 0.125, 1.0].map(f32::to_bits);
    let cleared: Vec<String> = log
        .iter()
        .filter(|line| line.starts_with("begin_pass") && line.contains(&format!("Clear({bits:?})")))
        .map(|pass| {
            let view = pass.split(" view ").nth(1).and_then(|rest| rest.split(' ').next()).expect("a pass's view");
            let made = log.iter().find(|line| line.starts_with(&format!("create_view {view} of "))).expect("the view made");
            made.split(" mips ").nth(1).expect("the view's levels and layers").to_owned()
        })
        .collect();
    assert_eq!(cleared, ["1+1 layers 2+1", "1+1 layers 3+1", "1+1 layers 4+1"], "{log:#?}");
}
