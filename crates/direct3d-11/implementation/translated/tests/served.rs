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

use record::Recorder;

use std::cell::Cell;
use std::rc::Rc;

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
use wcontainers_direct3d_11_translated::desc::{BufferDesc as FrontDesc, map};
use wcontainers_direct3d_11_translated::object::{Buffer as FrontBuffer, Resource};
use wcontainers_direct3d_11_translated::served::{MappedBytes, NO_VIDEO, NOT_HARDWARE, Translated, device_arguments};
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
    assert_eq!(asked(false, hardware, Hmodule::default(), none, None, D3D11_SDK_VERSION - 1), Err(E_INVALIDARG));
    assert_eq!(asked(false, hardware, Hmodule::default(), none, None, 0), Err(E_INVALIDARG));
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

/// The methods of the device, context and buffer the suite cannot call on this front, sorted.
const UNCALLABLE: [&str; 20] = [
    "ID3D11DeviceContext1::ClearView on DeviceContext",
    "ID3D11DeviceContext1::DiscardView on DeviceContext",
    "ID3D11DeviceContext1::DiscardView1 on DeviceContext",
    "ID3D11DeviceContext1::SwapDeviceContextState on DeviceContext",
    "ID3D11DeviceContext1::UpdateSubresource1 on DeviceContext",
    "ID3D11DeviceContext4::Signal on DeviceContext",
    "ID3D11DeviceContext4::Wait on DeviceContext",
    "ID3D11DeviceContext::Begin on DeviceContext",
    "ID3D11DeviceContext::ClearDepthStencilView on DeviceContext",
    "ID3D11DeviceContext::ClearRenderTargetView on DeviceContext",
    "ID3D11DeviceContext::ClearUnorderedAccessViewFloat on DeviceContext",
    "ID3D11DeviceContext::ClearUnorderedAccessViewUint on DeviceContext",
    "ID3D11DeviceContext::CopyStructureCount on DeviceContext",
    "ID3D11DeviceContext::End on DeviceContext",
    "ID3D11DeviceContext::ExecuteCommandList on DeviceContext",
    "ID3D11DeviceContext::GenerateMips on DeviceContext",
    "ID3D11DeviceContext::GetData on DeviceContext",
    "ID3D11DeviceContext::Map on DeviceContext",
    "ID3D11DeviceContext::Unmap on DeviceContext",
    "ID3D11DeviceContext::UpdateSubresource on DeviceContext",
];

/// Whether an answer holds nothing, as the served crate's refusals answer: nothing, no result, no object, false, zeros
/// only, and no list of objects but an empty one (a list of none is one element or more).
fn holds_nothing(answer: &str) -> bool {
    let no_value = !answer.chars().any(|c| c.is_ascii_digit() && c != '0');
    let no_object = !answer.contains("Some(") && !answer.contains("an object") && !answer.starts_with("Ok(");
    let no_list_of_none = !answer.contains("[None");
    answer == "nothing" || no_value && !answer.contains("true") && no_object && no_list_of_none
}

#[test]
fn every_method_not_served_refuses_on_the_device_context_and_buffer_made() {
    // The suite writes an HRESULT in hexadecimal where the answer holds an object, as its Debug form where not.
    let refused = [format!("Err({:#x})", E_NOTIMPL.0.cast_unsigned()), format!("Err({E_NOTIMPL:?})")];
    let answers = wcontainers_direct3d_11_conformance::every_answer_of(api());
    // The kinds this front makes; every method of each is called but one that takes an object of a kind no front of
    // ours makes (its type has no value, so no program can call it either), and none panics.
    let made = ["Device", "DeviceContext", "Buffer"];
    let mut asked = [0_usize; 3];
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
        let refuses = if answer.starts_with("Err(") || answer.starts_with("Ok(") { refused.iter().any(|refused| answer == refused) } else { holds_nothing(answer) };
        assert!(refuses, "{line}");
    }
    println!("METHODS CALLED on the device {}, its context {}, a buffer {}: {}", asked[0], asked[1], asked[2], asked.iter().sum::<usize>());
    println!("METHODS NOT CALLABLE on them, an argument's kind never made: {} {uncallable:?}", uncallable.len());
    // The methods of these kinds that take an object of a kind this front does not make yet (the metadata's signatures: a
    // fence, a context state, a query, a view, a command list), or that the suite calls on a texture (its arguments name
    // the 2D texture it makes, src/api.rs SUITE_ARGUMENTS).
    uncallable.sort_unstable();
    assert_eq!(uncallable, UNCALLABLE);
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
        let answer = device_arguments(false, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), CreateDeviceFlag::default(), Some(&[level]), D3D11_SDK_VERSION);
        let wanted = if named { Ok(vec![level.0.cast_unsigned()]) } else { Err(E_INVALIDARG) };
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
    assert_eq!(mapped.data.write_at(0, &[0xa1]), 1);
    context.unmap(ResourceRef::Buffer(&buffer), 1);
    assert_eq!(mapped.data.write_at(1, &[0xa2]), 1);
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
    let mut wanted = vec![0; 16];
    wanted[12..].copy_from_slice(&counting(4));
    let (device, _, context) = at_11_0();
    let source = device.create_buffer(&staging(16), Some(&initial(counting(16)))).expect("a staging buffer");
    let target = device.create_buffer(&staging(16), Some(&initial(vec![0; 16]))).expect("a staging buffer");
    for x in past {
        context.copy_subresource_region(ResourceRef::Buffer(&target), 0, x, 0, 0, ResourceRef::Buffer(&source), 0, Some(&four));
    }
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
    assert_eq!(front_read(&mut front, &made), vec![0; 16]);
    assert_eq!(front.copy_subresource_region(&to, 0, [12, 0, 0], &from, 0, Some(&front_four)), Ok(()));
    assert_eq!(front_read(&mut front, &made), wanted);
}

#[test]
fn a_driver_or_video_not_served_is_warned_of_once() {
    // Each is answered every time, and warned of on standard error the first time only.
    let none = CreateDeviceFlag::default();
    for _ in 0..2 {
        assert_eq!(device_arguments(false, D3D_DRIVER_TYPE_WARP, Hmodule::default(), none, None, D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
        assert_eq!(device_arguments(false, D3D_DRIVER_TYPE_HARDWARE, Hmodule::default(), D3D11_CREATE_DEVICE_VIDEO_SUPPORT, None, D3D11_SDK_VERSION), Err(DXGI_ERROR_UNSUPPORTED));
    }
    assert!(warned(NOT_HARDWARE) && warned(NO_VIDEO));
    assert!(!warn_once(NOT_HARDWARE) && !warn_once(NO_VIDEO));
    let own = "a warning of this test's own";
    assert!(!warned(own));
    assert!(warn_once(own));
    assert!(warned(own));
    assert!(!warn_once(own));
}
