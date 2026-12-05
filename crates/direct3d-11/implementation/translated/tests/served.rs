//! The front through Direct3D 11's generated traits, on the recording back end: `D3D11CreateDevice`'s checks and the
//! device it makes, buffers made, mapped, updated and copied, each answer as Microsoft documents it; every other method
//! refuses; the generated conformance suite drives every method.

#[allow(dead_code)]
#[path = "support/record.rs"]
mod record;

use record::Recorder;

use wcontainers_component_object_model::constants::{E_INVALIDARG, E_NOTIMPL};
use wcontainers_component_object_model::structures::{HResult, Hmodule};
use wcontainers_direct3d_11::constants::D3D11_SDK_VERSION;
use wcontainers_direct3d_11::enumerations::{
    CreateDeviceFlag, D3D11_BIND_VERTEX_BUFFER, D3D11_CPU_ACCESS_READ, D3D11_CPU_ACCESS_WRITE,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_DEBUG,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_MAP_READ, D3D11_MAP_WRITE,
    D3D11_RESOURCE_DIMENSION_BUFFER, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING, Usage,
};
use wcontainers_direct3d_11::structures::{Box as BoxDesc, BufferDesc, SubresourceData, Texture2DDesc};
use wcontainers_direct3d_11::{Buffer as _, DeviceChild as _, Direct3D11, Resource as _, ResourceRef};
use wcontainers_direct3d_11::{Device as _, DeviceContext as _};
use wcontainers_direct3d_11_served::{Served, ServedBuffer, ServedDevice, ServedDeviceContext};
use wcontainers_direct3d_11_translated::served::{MappedBytes, Translated, device_arguments};
use wcontainers_direct3d_common::enumerations::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_SOFTWARE, D3D_DRIVER_TYPE_UNKNOWN,
    D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_11_0, DriverType, FeatureLevel,
};
use wcontainers_directx_graphics_infrastructure_interface::structures::SampleDesc;
use wcontainers_directx_graphics_infrastructure_interface::constants::{
    DXGI_ERROR_SDK_COMPONENT_MISSING, DXGI_ERROR_UNSUPPORTED,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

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
    let asked = |adapter, driver: DriverType, software, flags, levels: Option<&[FeatureLevel]>, sdk| {
        device_arguments(adapter, driver, software, flags, levels, sdk)
    };
    // With an adapter the driver is unknown; without one it is named; the module goes with the software driver alone;
    // the SDK version is D3D11_SDK_VERSION (Microsoft's D3D11CreateDevice page).
    assert_eq!(asked(false, D3D_DRIVER_TYPE_UNKNOWN, Hmodule::default(), none, None, D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(true, hardware, Hmodule::default(), none, None, D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, SOFTWARE, none, None, D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(false, D3D_DRIVER_TYPE_SOFTWARE, Hmodule::default(), none, None, D3D11_SDK_VERSION), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, None, D3D11_SDK_VERSION + 1), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, Some(&[NO_LEVEL]), D3D11_SDK_VERSION), Err(E_INVALIDARG));
    // A driver other than the hardware one, the debug layer and video are not served.
    assert_eq!(asked(false, D3D_DRIVER_TYPE_WARP, Hmodule::default(), none, None, D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    assert_eq!(asked(false, D3D_DRIVER_TYPE_SOFTWARE, SOFTWARE, none, None, D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    assert_eq!(asked(false, hardware, Hmodule::default(), D3D11_CREATE_DEVICE_DEBUG, None, D3D11_SDK_VERSION), Err(DXGI_ERROR_SDK_COMPONENT_MISSING));
    assert_eq!(asked(false, hardware, Hmodule::default(), D3D11_CREATE_DEVICE_VIDEO_SUPPORT, None, D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    // An empty list names no level; no list is the default list, which the front holds.
    assert_eq!(asked(false, hardware, Hmodule::default(), none, Some(&[]), D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, None, D3D11_SDK_VERSION), Ok(vec![]));
    // An adapter goes with the unknown driver; the levels asked are passed on in order.
    assert_eq!(
        asked(true, D3D_DRIVER_TYPE_UNKNOWN, Hmodule::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, Some(&[D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_11_0]), D3D11_SDK_VERSION),
        Ok(vec![0xa000, 0xb000])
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
    assert_eq!(mapped.data.write_at(4, &[0xaa, 0xbb]), 2);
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
    assert_eq!(device.0.buffers_held(), Some(1));
    drop(own);
    assert_eq!(device.0.buffers_held(), Some(1));
    drop(twin);
    assert_eq!(device.0.buffers_held(), Some(0));
}

#[test]
fn a_method_not_served_refuses() {
    let (device, _, _) = at_11_0();
    let texture = Texture2DDesc {
        width: 4,
        height: 4,
        mip_levels: 1,
        array_size: 1,
        format: Default::default(),
        sample_desc: SampleDesc { count: 1, quality: 0 },
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    assert_eq!(device.create_texture_2d(&texture, &[]).err(), Some(E_NOTIMPL));
}

#[test]
fn mapped_bytes_read_and_write_only_inside_their_length() {
    let mut bytes = MappedBytes::new(counting(8));
    assert_eq!(bytes.len(), 8);
    assert_eq!(bytes.read_array_at::<2>(6), Some([6, 7]));
    assert_eq!(bytes.read_array_at::<2>(7), None);
    assert_eq!(bytes.read_array_at::<1>(u64::MAX), None);
    let mut into = [0; 4];
    assert_eq!(bytes.read_at(6, &mut into), 2);
    assert_eq!(into, [6, 7, 0, 0]);
    assert_eq!(bytes.read_at(9, &mut into), 0);
    assert!(bytes.write_array_at(6, [0xa6, 0xa7]));
    assert!(!bytes.write_array_at(7, [0xb7, 0xb8]));
    assert_eq!(bytes.write_at(5, &[0xc5, 0xc6, 0xc7, 0xc8]), 3);
    assert_eq!(bytes.write_at(8, &[1]), 0);
    assert_eq!(bytes.write_at(u64::MAX, &[1]), 0);
    assert_eq!(bytes.held(), vec![0, 1, 2, 3, 4, 0xc5, 0xc6, 0xc7]);
    let source = MappedBytes::new(vec![0xd0, 0xd1, 0xd2]);
    assert_eq!(bytes.copy_from(1, &source, 1, 4), 2);
    assert_eq!(bytes.held(), vec![0, 0xd1, 0xd2, 3, 4, 0xc5, 0xc6, 0xc7]);
    // A copy within one memory.
    let mut same = MappedBytes::new(counting(4));
    let alias = same.clone();
    assert_eq!(same.copy_from(2, &alias, 0, 2), 2);
    assert_eq!(same.held(), vec![0, 1, 0, 1]);
}

/// The methods this front serves; every other answers as a method left out of the served form answers.
const SERVED: [&str; 13] = [
    "D3D11CreateDevice",
    "ID3D11Device::CreateBuffer",
    "ID3D11Device::GetFeatureLevel",
    "ID3D11Device::GetCreationFlags",
    "ID3D11Device::GetImmediateContext",
    "ID3D11DeviceChild::GetDevice",
    "ID3D11DeviceContext::Map",
    "ID3D11DeviceContext::Unmap",
    "ID3D11DeviceContext::UpdateSubresource",
    "ID3D11DeviceContext::CopyResource",
    "ID3D11DeviceContext::CopySubresourceRegion",
    "ID3D11Buffer::GetDesc",
    "ID3D11Resource::GetType",
];

/// Whether an answer holds nothing: no result, no object, false, empty, or zeros only.
fn holds_nothing(answer: &str) -> bool {
    answer == "()"
        || answer == "None"
        || answer == "false"
        || !answer.chars().any(|c| c.is_ascii_digit() && c != '0') && !answer.contains("true") && !answer.starts_with("Ok(") && !answer.starts_with("Some(")
}

#[test]
fn every_method_not_served_refuses_on_every_object_made() {
    // The suite writes an HRESULT in hexadecimal.
    let refused = format!("Err({:#x})", E_NOTIMPL.0.cast_unsigned());
    let answers = wcontainers_direct3d_11_conformance::answers_of(api());
    for line in &answers {
        // A method of a kind never made is not called (every_method_answers counts that none panicked).
        let Some((place, answer)) = line.split_once(" -> ") else {
            assert!(line.ends_with(": not called, or panicked"), "{line}");
            continue;
        };
        if SERVED.contains(&place) {
            continue;
        }
        // A method with a status refuses with E_NOTIMPL; any other answers nothing.
        let refuses = if answer.starts_with("Err(") { answer == refused } else { holds_nothing(answer) };
        assert!(refuses, "{line}");
    }
    // The suite's own arguments to D3D11CreateDevice are ones Direct3D refuses, so it makes no device of ours: it reaches
    // the exports alone.
    assert!(answers.iter().any(|line| line.starts_with("D3D11CreateDeviceAndSwapChain -> ")), "{answers:?}");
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
