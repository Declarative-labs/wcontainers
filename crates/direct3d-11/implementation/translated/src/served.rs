//! This front through Direct3D 11's generated traits: `Translated` serves the device, its immediate context, buffers,
//! textures, render target views and depth stencil views (crate `wcontainers-direct3d-11-served`), and every other method refuses as the served crate writes it (Flush among
//! them: a Map for reading waits for the GPU itself, so a Flush that does nothing is one Direct3D allows).
//!
//! The front shares its objects by `Rc` and is used from one thread, while the traits' objects are sent between threads:
//! each device's front lives on a thread of its own, and every call is a job that thread runs, answered before the call
//! returns. The traits' objects hold only the way to that thread and numbers the front's tables know.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::convert::Infallible;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use wcontainers_component_object_model::constants::{E_INVALIDARG, E_NOTIMPL, E_OUTOFMEMORY};
use wcontainers_component_object_model::structures::{HResult, Hmodule};
use wcontainers_direct3d_11::{ResourceObject, ResourceRef};
use wcontainers_direct3d_11::constants::D3D11_SDK_VERSION;
use wcontainers_direct3d_11::enumerations::{
    CreateDeviceFlag, D3D11_CREATE_DEVICE_DEBUG, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
    D3D11_RESOURCE_DIMENSION_BUFFER, D3D11_RESOURCE_DIMENSION_TEXTURE1D,
    D3D11_RESOURCE_DIMENSION_TEXTURE2D, D3D11_RESOURCE_DIMENSION_TEXTURE3D,
    D3D11_RTV_DIMENSION_BUFFER, D3D11_TEXTURE_LAYOUT_UNDEFINED, DsvDimension, Map, ResourceDimension, RtvDimension, UavDimension,
    Usage,
};
use wcontainers_direct3d_11::structures::{
    Box as BoxDesc, BufferDesc as BufferDescription, BufferRtv, BufferRtvAnonymous1, BufferRtvAnonymous2,
    DepthStencilViewDesc, DepthStencilViewDescAnonymous, MappedSubresource, Tex1DArrayDsv, Tex1DDsv, Tex2DArrayDsv,
    Tex2DDsv, Tex2DmsArrayDsv, Tex2DmsDsv, RenderTargetViewDesc, RenderTargetViewDescAnonymous, SubresourceData, Tex1DArrayRtv, Tex1DRtv,
    Tex2DArrayRtv, Tex2DRtv, Tex2DmsArrayRtv, Tex2DmsRtv, Tex3DRtv, Texture1DDesc, Texture2DDesc, Texture2DDesc1,
    Texture3DDesc, Texture3DDesc1, BufferSrv, BufferSrvAnonymous1, BufferSrvAnonymous2, BufferexSrv, BufferUav,
    ShaderResourceViewDesc, ShaderResourceViewDescAnonymous, Tex1DArraySrv, Tex1DArrayUav, Tex1DSrv, Tex1DUav,
    Tex2DArraySrv, Tex2DArrayUav, Tex2DSrv, Tex2DUav, Tex2DmsArraySrv, Tex2DmsSrv, Tex3DSrv, Tex3DUav, TexcubeArraySrv,
    TexcubeSrv, UnorderedAccessViewDesc, UnorderedAccessViewDescAnonymous,
};
use wcontainers_direct3d_11_served::{
    Serve, Served, ServedBuffer, ServedDepthStencilView, ServedDevice, ServedDeviceContext,
    ServedDirectXGraphicsInfrastructureAdapter, ServedRenderTargetView, ServedShaderResourceView, ServedTexture1D,
    ServedTexture2D, ServedTexture3D, ServedUnorderedAccessView,
};
use wcontainers_direct3d_common::enumerations::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_SOFTWARE, D3D_DRIVER_TYPE_UNKNOWN,
    D3D_FEATURE_LEVEL_1_0_CORE, D3D_FEATURE_LEVEL_9_1, D3D_FEATURE_LEVEL_9_2,
    D3D_FEATURE_LEVEL_9_3, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1,
    D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_12_0,
    D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_2, DriverType, FeatureLevel, SrvDimension,
};
use wcontainers_directx_graphics_infrastructure_interface::enumerations::Format;
use wcontainers_directx_graphics_infrastructure_interface::structures::SampleDesc;
use wcontainers_directx_graphics_infrastructure_interface::constants::{
    DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_INVALID_CALL, DXGI_ERROR_SDK_COMPONENT_MISSING,
    DXGI_ERROR_UNSUPPORTED, DXGI_ERROR_WAS_STILL_DRAWING,
};
use wcontainers_gpu::Gpu;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use crate::context::Mapped as FrontMapped;
use crate::desc::{Box3, BufferDesc, SubresourceData as FrontData, TexDim, TextureDesc, ViewDesc};
use crate::error::{Error, WARNING_PREFIX, warn_once};
use crate::object::{Resource, ShaderView, View};
use crate::views::{
    AccessWords, Shader, ShaderWords, StencilWords, Target, TargetWords, depth_stencil, depth_stencil_back, render_target,
    render_target_back, shader_resource, shader_resource_back, unordered_access, unordered_access_back,
};
use crate::{Color, Device};

/// The feature levels Direct3D 11 knows, which a program's list may name.
const KNOWN_LEVELS: [FeatureLevel; 11] = [
    D3D_FEATURE_LEVEL_1_0_CORE,
    D3D_FEATURE_LEVEL_9_1,
    D3D_FEATURE_LEVEL_9_2,
    D3D_FEATURE_LEVEL_9_3,
    D3D_FEATURE_LEVEL_10_0,
    D3D_FEATURE_LEVEL_10_1,
    D3D_FEATURE_LEVEL_11_0,
    D3D_FEATURE_LEVEL_11_1,
    D3D_FEATURE_LEVEL_12_0,
    D3D_FEATURE_LEVEL_12_1,
    D3D_FEATURE_LEVEL_12_2,
];

/// Warned once when a device is asked of a driver other than the hardware one.
pub const NOT_HARDWARE: &str = "Direct3D 11 devices of a software, reference, WARP or null driver";

/// Warned once when a device is asked to have a video device, which is not served.
pub const NO_VIDEO: &str = "Direct3D 11 devices with video support";

impl Error {
    /// The HRESULT the API documents for this failure; an invalid argument is also reported on standard error, as
    /// Direct3D's debug layer reports an invalid call.
    pub fn hresult(self) -> HResult {
        match self {
            Error::InvalidArg(why) => {
                eprintln!("{WARNING_PREFIX}: invalid: {why}");
                E_INVALIDARG
            }
            Error::NotImplemented(_) => E_NOTIMPL,
            Error::Unsupported => DXGI_ERROR_UNSUPPORTED,
            Error::StillDrawing => DXGI_ERROR_WAS_STILL_DRAWING,
            Error::OutOfMemory => E_OUTOFMEMORY,
            Error::DeviceRemoved => DXGI_ERROR_DEVICE_REMOVED,
            Error::InvalidCall(_) => DXGI_ERROR_INVALID_CALL,
        }
    }
}

impl<B: Gpu> Device<B> {
    /// Settles what a call with no status answered: an invalid call is dropped (and reported on standard error), any
    /// other failure loses the device. Whether the call took effect.
    pub fn end_call(&mut self, what: &'static str, answered: crate::Result<()>) -> bool {
        match answered {
            Ok(()) => true,
            Err(Error::InvalidArg(why)) => {
                eprintln!("{WARNING_PREFIX}: {what} dropped: {why}");
                false
            }
            Err(e) => {
                self.lose(e);
                false
            }
        }
    }
}

/// What a device is made from: the levels asked of the front, in order, and the creation flags it keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceAsked {
    /// The levels asked, in order; none is Direct3D's default list.
    pub levels: Vec<u32>,
    /// The creation flags, as given; `GetCreationFlags` answers them.
    pub flags: CreateDeviceFlag,
}

/// The checks `D3D11CreateDevice` makes of its arguments before it makes anything, and what the device is made from.
///
/// No levels asked is Direct3D's default list (the page's "If pFeatureLevels is set to NULL" list): the generated traits
/// carry no list and a list of none as one empty list.
pub fn device_arguments(
    adapter: bool,
    driver_type: DriverType,
    software: Hmodule,
    flags: CreateDeviceFlag,
    levels: &[FeatureLevel],
    sdk_version: u32,
) -> Result<DeviceAsked, HResult> {
    // With an adapter the driver type is unknown; without one it is named. A software rasteriser's module goes with the
    // software driver alone.
    if adapter == (driver_type != D3D_DRIVER_TYPE_UNKNOWN)
        || (software == Hmodule::default()) == (driver_type == D3D_DRIVER_TYPE_SOFTWARE)
        || sdk_version != D3D11_SDK_VERSION
    {
        return Err(E_INVALIDARG);
    }
    if !adapter && driver_type != D3D_DRIVER_TYPE_HARDWARE {
        warn_once(NOT_HARDWARE);
        return Err(DXGI_ERROR_UNSUPPORTED);
    }
    if flags.0 & D3D11_CREATE_DEVICE_DEBUG.0 != 0 {
        return Err(DXGI_ERROR_SDK_COMPONENT_MISSING);
    }
    // No video device is served, so a device that must have one is refused as Direct3D refuses it on an adapter
    // without video.
    if flags.0 & D3D11_CREATE_DEVICE_VIDEO_SUPPORT.0 != 0 {
        warn_once(NO_VIDEO);
        return Err(DXGI_ERROR_UNSUPPORTED);
    }
    if levels.iter().any(|level| !KNOWN_LEVELS.contains(level)) {
        return Err(E_INVALIDARG);
    }
    Ok(DeviceAsked { levels: levels.iter().map(|level| level.0.cast_unsigned()).collect(), flags })
}

/// A buffer's description in the front's terms.
fn front_buffer(desc: &BufferDescription) -> BufferDesc {
    BufferDesc {
        byte_width: desc.byte_width,
        usage: desc.usage.0.cast_unsigned(),
        bind_flags: desc.bind_flags,
        cpu_access_flags: desc.cpu_access_flags,
        misc_flags: desc.misc_flags,
        structure_byte_stride: desc.structure_byte_stride,
    }
}

/// A texture's description in the front's terms: its dimension, extent, levels, layers, format, samples, usage and flags,
/// as the API's description of that dimension names them (a 1D texture one texel high and deep, a 3D one of one layer).
#[allow(clippy::too_many_arguments, reason = "every field of a texture's description")]
fn front_texture(
    dimension: TexDim,
    [width, height, depth]: [u32; 3],
    mip_levels: u32,
    array_size: u32,
    format: Format,
    samples: SampleDesc,
    usage: Usage,
    [bind_flags, cpu_access_flags, misc_flags]: [u32; 3],
) -> TextureDesc {
    TextureDesc {
        dimension,
        width,
        height,
        depth,
        mip_levels,
        array_size,
        format: format.0.cast_unsigned(),
        sample_count: samples.count,
        sample_quality: samples.quality,
        usage: usage.0.cast_unsigned(),
        bind_flags,
        cpu_access_flags,
        misc_flags,
    }
}

/// One texel high and deep, of one sample: what a 1D texture's description leaves out.
const ONE: u32 = 1;
const ONE_SAMPLE: SampleDesc = SampleDesc { count: ONE, quality: 0 };

fn texture_1d(d: &Texture1DDesc) -> TextureDesc {
    let flags = [d.bind_flags, d.cpu_access_flags, d.misc_flags];
    front_texture(TexDim::D1, [d.width, ONE, ONE], d.mip_levels, d.array_size, d.format, ONE_SAMPLE, d.usage, flags)
}

fn texture_2d(d: &Texture2DDesc) -> TextureDesc {
    let flags = [d.bind_flags, d.cpu_access_flags, d.misc_flags];
    front_texture(TexDim::D2, [d.width, d.height, ONE], d.mip_levels, d.array_size, d.format, d.sample_desc, d.usage, flags)
}

fn texture_3d(d: &Texture3DDesc) -> TextureDesc {
    let flags = [d.bind_flags, d.cpu_access_flags, d.misc_flags];
    front_texture(TexDim::D3, [d.width, d.height, d.depth], d.mip_levels, ONE, d.format, ONE_SAMPLE, d.usage, flags)
}

fn texture_1d_back(d: &TextureDesc) -> Texture1DDesc {
    Texture1DDesc {
        width: d.width,
        mip_levels: d.mip_levels,
        array_size: d.array_size,
        format: Format(d.format.cast_signed()),
        usage: Usage(d.usage.cast_signed()),
        bind_flags: d.bind_flags,
        cpu_access_flags: d.cpu_access_flags,
        misc_flags: d.misc_flags,
    }
}

fn texture_2d_back(d: &TextureDesc) -> Texture2DDesc {
    Texture2DDesc {
        width: d.width,
        height: d.height,
        mip_levels: d.mip_levels,
        array_size: d.array_size,
        format: Format(d.format.cast_signed()),
        sample_desc: SampleDesc { count: d.sample_count, quality: d.sample_quality },
        usage: Usage(d.usage.cast_signed()),
        bind_flags: d.bind_flags,
        cpu_access_flags: d.cpu_access_flags,
        misc_flags: d.misc_flags,
    }
}

fn texture_3d_back(d: &TextureDesc) -> Texture3DDesc {
    Texture3DDesc {
        width: d.width,
        height: d.height,
        depth: d.depth,
        mip_levels: d.mip_levels,
        format: Format(d.format.cast_signed()),
        usage: Usage(d.usage.cast_signed()),
        bind_flags: d.bind_flags,
        cpu_access_flags: d.cpu_access_flags,
        misc_flags: d.misc_flags,
    }
}

/// A program's initial data as the front's thread takes it: each subresource's bytes and pitches.
type Initial = Vec<(Vec<u8>, u32, u32)>;

fn initial(data: &[SubresourceData]) -> Initial {
    data.iter().map(|data| (data.sys_mem.clone(), data.sys_mem_pitch, data.sys_mem_slice_pitch)).collect()
}

/// A box in the front's terms.
fn front_box(region: &BoxDesc) -> Box3 {
    Box3 {
        left: region.left,
        top: region.top,
        front: region.front,
        right: region.right,
        bottom: region.bottom,
        back: region.back,
    }
}

/// The words of a render target view description's union (`crate::views`), read from its member of three words.
fn target_words(desc: &RenderTargetViewDesc) -> TargetWords {
    let words = desc.anonymous.texture_2d_array;
    [words.mip_slice, words.first_array_slice, words.array_size]
}

/// A render target view's description of `format`, `dimension` and union `words`, each member from the same words.
fn target_desc(format: u32, dimension: RtvDimension, [first, second, third]: TargetWords) -> RenderTargetViewDesc {
    RenderTargetViewDesc {
        format: Format(format.cast_signed()),
        view_dimension: dimension,
        anonymous: RenderTargetViewDescAnonymous {
            buffer: BufferRtv {
                anonymous1: BufferRtvAnonymous1 { first_element: first, element_offset: first },
                anonymous2: BufferRtvAnonymous2 { num_elements: second, element_width: second },
            },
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

/// The words of a depth stencil view description's union (`crate::views`), read from its member of three words.
fn stencil_words(desc: &DepthStencilViewDesc) -> StencilWords {
    let words = desc.anonymous.texture_2d_array;
    [words.mip_slice, words.first_array_slice, words.array_size]
}

/// A depth stencil view's description of `format`, `dimension`, read-only `flags` and union `words`, each member from
/// the same words.
fn stencil_desc(format: u32, dimension: DsvDimension, flags: u32, [first, second, third]: StencilWords) -> DepthStencilViewDesc {
    DepthStencilViewDesc {
        format: Format(format.cast_signed()),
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

/// The words of a shader resource view description's union (`crate::views`), read from its member of four words.
fn shader_words(desc: &ShaderResourceViewDesc) -> ShaderWords {
    let words = desc.anonymous.texture_2d_array;
    [words.most_detailed_mip, words.mip_levels, words.first_array_slice, words.array_size]
}

/// A shader resource view's description of `format`, `dimension` and union `words`, each member from the same words.
fn shader_desc(format: u32, dimension: SrvDimension, [first, second, third, fourth]: ShaderWords) -> ShaderResourceViewDesc {
    ShaderResourceViewDesc {
        format: Format(format.cast_signed()),
        view_dimension: dimension,
        anonymous: ShaderResourceViewDescAnonymous {
            buffer: BufferSrv {
                anonymous1: BufferSrvAnonymous1 { first_element: first, element_offset: first },
                anonymous2: BufferSrvAnonymous2 { num_elements: second, element_width: second },
            },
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

/// The words of an unordered access view description's union (`crate::views`), read from its member of three words.
fn access_words(desc: &UnorderedAccessViewDesc) -> AccessWords {
    let words = desc.anonymous.texture_2d_array;
    [words.mip_slice, words.first_array_slice, words.array_size]
}

/// An unordered access view's description of `format`, `dimension` and union `words`, each member from the same words.
fn access_desc(format: u32, dimension: UavDimension, [first, second, third]: AccessWords) -> UnorderedAccessViewDesc {
    UnorderedAccessViewDesc {
        format: Format(format.cast_signed()),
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

/// Memory a Map lends until its Unmap: a copy of the front's bytes of the mapping, taken at Map and given back at
/// Unmap. Shared by every clone.
#[derive(Clone, Debug, Default)]
pub struct MappedBytes(Arc<Mutex<Vec<u8>>>);

impl MappedBytes {
    /// Bytes holding `bytes`.
    pub fn new(bytes: Vec<u8>) -> MappedBytes {
        MappedBytes(Arc::new(Mutex::new(bytes)))
    }

    /// What the bytes hold now.
    pub fn held(&self) -> Vec<u8> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// The part of `held` from `offset`, none past its end.
fn from_offset(held: &[u8], offset: u64) -> &[u8] {
    usize::try_from(offset)
        .ok()
        .and_then(|offset| held.get(offset..))
        .unwrap_or_default()
}

/// A request past the end, which the owner's requirement rules out, moves only the bytes inside: a buffer read leaves
/// the rest of the buffer, an array read gives zero for each byte outside.
impl VolatileBytes for MappedBytes {
    type MemoryWriter = wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

    fn len(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter, offset: u64) -> [u8; LENGTH] {
        let mut bytes = [0; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(&self, _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter, offset: u64, into: &mut [u8]) {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let from = from_offset(&held, offset);
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl VolatileBytesMut for MappedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter, offset: u64, bytes: [u8; LENGTH]) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter, offset: u64, bytes: &[u8]) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(to) = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..))
        else {
            return;
        };
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    fn copy_from(&mut self, memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter, offset: u64, source: &MappedBytes, source_offset: u64, length: usize) {
        // The source's bytes are read first and the lock let go, so that a copy within one memory takes one lock at a
        // time; no more than the source holds from its offset.
        let moved = {
            let held = source.0.lock().unwrap_or_else(PoisonError::into_inner);
            let from = from_offset(&held, source_offset);
            from[..length.min(from.len())].to_vec()
        };
        self.write_at(memory_writer, offset, &moved);
    }
}

/// The front and the objects it made, owned by the front's thread.
struct Confined<B: Gpu> {
    front: Device<B>,
    /// Every buffer and texture alive, by its number.
    resources: HashMap<u64, Resource<B>>,
    /// Each mapping until its Unmap, by the buffer's number and the subresource: the front's memory for it, and the
    /// bytes lent for it.
    mappings: HashMap<(u64, u32), (FrontMapped, MappedBytes)>,
    /// Every render target and depth stencil view alive, by its number.
    views: HashMap<u64, Rc<View<B>>>,
    /// Every shader resource and unordered access view alive, by its number.
    shader_views: HashMap<u64, Rc<ShaderView<B>>>,
}

/// A job the front's thread runs.
type Job<B> = Box<dyn FnOnce(&mut Confined<B>) + Send>;

/// The numbers of resources, unique across devices, so that a resource of another device is found in no device's table.
static NEXT_RESOURCE: AtomicU64 = AtomicU64::new(1);

impl<B: Gpu> Confined<B> {
    /// The resource of number `number`, if this device made it and it is alive.
    fn resource(&self, number: u64) -> Result<Resource<B>, HResult> {
        self.resources.get(&number).cloned().ok_or(E_INVALIDARG)
    }

    /// Holds `made` under a number of its own.
    fn hold(&mut self, made: Resource<B>) -> u64 {
        let number = NEXT_RESOURCE.fetch_add(1, Ordering::Relaxed);
        self.resources.insert(number, made);
        number
    }

    fn create_buffer(&mut self, desc: &BufferDesc, initial: Option<&[u8]>) -> Result<u64, HResult> {
        let made = self.front.create_buffer(desc, initial).map_err(Error::hresult)?;
        Ok(self.hold(Resource::Buffer(made)))
    }

    /// A texture of `desc` and the initial data `initial`: its number, and its description with the levels it has.
    fn create_texture(&mut self, desc: &TextureDesc, initial: &Initial) -> Result<(u64, TextureDesc), HResult> {
        let data: Vec<FrontData<'_>> = initial
            .iter()
            .map(|(bytes, row_pitch, slice_pitch)| FrontData { bytes, row_pitch: *row_pitch, slice_pitch: *slice_pitch })
            .collect();
        let made = self.front.create_texture(desc, &data).map_err(Error::hresult)?;
        let resolved = made.desc;
        Ok((self.hold(Resource::Texture(made)), resolved))
    }

    fn map(&mut self, buffer: u64, subresource: u32, kind: u32, flags: u32) -> Result<MappedSubresource<MappedBytes>, HResult> {
        let resource = self.resource(buffer)?;
        let mapped = self.front.map(&resource, subresource, kind, flags).map_err(Error::hresult)?;
        let lent = MappedBytes::new(mapped.data.iter().map(Cell::get).collect());
        let answer = MappedSubresource {
            data: lent.clone(),
            row_pitch: mapped.row_pitch,
            depth_pitch: mapped.depth_pitch,
        };
        self.mappings.insert((buffer, subresource), (mapped, lent));
        Ok(answer)
    }

    /// A render target view of the resource of number `resource`, as `given` names it, and the description it answers.
    ///
    /// A buffer's view answers its description as given, a texture's with the defaults resolved.
    fn create_render_target_view(&mut self, resource: u64, given: Option<Target>) -> Result<(u64, RenderTargetViewDesc), HResult> {
        let resource = self.resource(resource)?;
        let view = self.front.create_render_target_view(&resource, given).map_err(Error::hresult)?;
        let answered = match given {
            Some(Target::Buffer { format, first, count }) => {
                target_desc(format, D3D11_RTV_DIMENSION_BUFFER, [first, count, Default::default()])
            }
            _ => {
                let (dimension, words) = render_target_back(&view.desc);
                target_desc(view.desc.format, dimension, words)
            }
        };
        Ok((self.hold_view(view), answered))
    }

    /// Holds the view `made` under a number of its own.
    fn hold_view(&mut self, made: Rc<View<B>>) -> u64 {
        let number = NEXT_RESOURCE.fetch_add(1, Ordering::Relaxed);
        self.views.insert(number, made);
        number
    }

    /// A depth stencil view of the resource of number `resource`, as `given` names it, and the description it answers:
    /// the defaults resolved, the flags as given.
    fn create_depth_stencil_view(&mut self, resource: u64, given: Option<ViewDesc>) -> Result<(u64, DepthStencilViewDesc), HResult> {
        let resource = self.resource(resource)?;
        let view = self.front.create_depth_stencil_view(&resource, given).map_err(Error::hresult)?;
        let (dimension, flags, words) = depth_stencil_back(&view.desc);
        let answered = stencil_desc(view.desc.format, dimension, flags, words);
        Ok((self.hold_view(view), answered))
    }

    /// `ClearDepthStencilView` of the view of number `view`, if this device made it and it is alive.
    fn clear_depth_stencil_view(&mut self, view: u64, flags: u32, depth: f32, stencil: u8) {
        if let Some(view) = self.views.get(&view).cloned() {
            self.front.clear_depth_stencil_view(&view, flags, depth, stencil);
        }
    }

    /// A shader resource view of the resource of number `resource`, as `given` names it: its number, and for a view of a
    /// texture the view the front made, the defaults resolved.
    fn create_shader_resource_view(&mut self, resource: u64, given: Option<Shader>) -> Result<(u64, Option<ViewDesc>), HResult> {
        let resource = self.resource(resource)?;
        let view = self.front.create_shader_resource_view(&resource, given).map_err(Error::hresult)?;
        Ok(self.hold_shader_view(view))
    }

    /// An unordered access view of the resource of number `resource`, as `given` names it: its number, and for a view of
    /// a texture the view the front made, the defaults resolved.
    fn create_unordered_access_view(&mut self, resource: u64, given: Option<Shader>) -> Result<(u64, Option<ViewDesc>), HResult> {
        let resource = self.resource(resource)?;
        let view = self.front.create_unordered_access_view(&resource, given).map_err(Error::hresult)?;
        Ok(self.hold_shader_view(view))
    }

    /// Holds the shader view `made` under a number of its own: the number, and a texture view's description.
    fn hold_shader_view(&mut self, made: Rc<ShaderView<B>>) -> (u64, Option<ViewDesc>) {
        let number = NEXT_RESOURCE.fetch_add(1, Ordering::Relaxed);
        let desc = match &*made {
            ShaderView::Texture(view) => Some(view.desc),
            ShaderView::Buffer(_) => None,
        };
        self.shader_views.insert(number, made);
        (number, desc)
    }

    /// `ClearUnorderedAccessViewUint` (`float` false) or `ClearUnorderedAccessViewFloat` (true, `values` their bits) of the
    /// view of number `view`, if this device made it and it is alive.
    fn clear_unordered_access_view(&mut self, view: u64, values: [u32; 4], float: bool) {
        if let Some(view) = self.shader_views.get(&view).cloned() {
            let answered = self.front.clear_uav(&view, values, float);
            let call = if float { "ClearUnorderedAccessViewFloat" } else { "ClearUnorderedAccessViewUint" };
            self.front.end_call(call, answered);
        }
    }

    /// `ClearRenderTargetView` of the view of number `view`, if this device made it and it is alive.
    fn clear_render_target_view(&mut self, view: u64, color: Color) {
        if let Some(view) = self.views.get(&view).cloned() {
            self.front.clear_render_target_view(&view, color);
        }
    }

    fn unmap(&mut self, buffer: u64, subresource: u32) {
        let Ok(resource) = self.resource(buffer) else {
            return;
        };
        // What the caller wrote into the lent bytes goes into the front's memory of the mapping before its Unmap.
        if let Some((mapped, lent)) = self.mappings.remove(&(buffer, subresource)) {
            for (to, from) in mapped.data.iter().zip(lent.held()) {
                to.set(from);
            }
        }
        self.front.unmap(&resource, subresource);
    }
}

/// A device: the way to its front's thread, its feature level and its creation flags.
pub struct TranslatedDevice<B: Gpu> {
    shared: Arc<DeviceShared<B>>,
}

struct DeviceShared<B: Gpu> {
    jobs: mpsc::Sender<Job<B>>,
    level: FeatureLevel,
    flags: CreateDeviceFlag,
}

impl<B: Gpu> TranslatedDevice<B> {
    /// Runs `job` on the front's thread and returns its answer; none if the thread has ended (a job panicked).
    fn run<R: Send + 'static>(&self, job: impl FnOnce(&mut Confined<B>) -> R + Send + 'static) -> Option<R> {
        let (answer, answered) = mpsc::channel();
        let job: Job<B> = Box::new(move |confined| {
            let _ = answer.send(job(confined));
        });
        self.shared.jobs.send(job).ok()?;
        answered.recv().ok()
    }

    /// How many buffers and textures the device's front holds alive.
    pub fn resources_held(&self) -> Option<usize> {
        self.run(|confined| confined.resources.len())
    }

    /// How many render target views the device's front holds alive.
    pub fn views_held(&self) -> Option<usize> {
        self.run(|confined| confined.views.len())
    }
}

impl<B: Gpu> Clone for TranslatedDevice<B> {
    fn clone(&self) -> TranslatedDevice<B> {
        TranslatedDevice { shared: Arc::clone(&self.shared) }
    }
}

impl<B: Gpu> PartialEq for TranslatedDevice<B> {
    fn eq(&self, other: &TranslatedDevice<B>) -> bool {
        Arc::ptr_eq(&self.shared, &other.shared)
    }
}

impl<B: Gpu> Eq for TranslatedDevice<B> {}

impl<B: Gpu> Hash for TranslatedDevice<B> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.shared).hash(state);
    }
}

/// A device's immediate context: one per device, equal to every other of the same device.
pub struct TranslatedContext<B: Gpu> {
    device: TranslatedDevice<B>,
}

impl<B: Gpu> Clone for TranslatedContext<B> {
    fn clone(&self) -> TranslatedContext<B> {
        TranslatedContext { device: self.device.clone() }
    }
}

impl<B: Gpu> PartialEq for TranslatedContext<B> {
    fn eq(&self, other: &TranslatedContext<B>) -> bool {
        self.device == other.device
    }
}

impl<B: Gpu> Eq for TranslatedContext<B> {}

impl<B: Gpu> Hash for TranslatedContext<B> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.device.hash(state);
    }
}

/// A buffer: its device, its number in the device's table, and its description.
pub struct TranslatedBuffer<B: Gpu> {
    shared: Arc<BufferShared<B>>,
}

struct BufferShared<B: Gpu> {
    device: TranslatedDevice<B>,
    number: u64,
    desc: BufferDescription,
}

impl<B: Gpu> Drop for BufferShared<B> {
    /// The front lets go of the buffer when no clone is left. The job is not waited for.
    fn drop(&mut self) {
        let number = self.number;
        let job: Job<B> = Box::new(move |confined| {
            confined.resources.remove(&number);
        });
        let _ = self.device.shared.jobs.send(job);
    }
}

/// A texture of any dimension: its device, its number in the device's table, and its description with the levels it
/// has.
pub struct TranslatedTexture<B: Gpu> {
    shared: Arc<TextureShared<B>>,
}

struct TextureShared<B: Gpu> {
    device: TranslatedDevice<B>,
    number: u64,
    desc: TextureDesc,
}

impl<B: Gpu> Drop for TextureShared<B> {
    /// The front lets go of the texture when no clone is left. The job is not waited for.
    fn drop(&mut self) {
        let number = self.number;
        let job: Job<B> = Box::new(move |confined| {
            confined.resources.remove(&number);
        });
        let _ = self.device.shared.jobs.send(job);
    }
}

impl<B: Gpu> Clone for TranslatedTexture<B> {
    fn clone(&self) -> TranslatedTexture<B> {
        TranslatedTexture { shared: Arc::clone(&self.shared) }
    }
}

impl<B: Gpu> PartialEq for TranslatedTexture<B> {
    fn eq(&self, other: &TranslatedTexture<B>) -> bool {
        self.shared.number == other.shared.number
    }
}

impl<B: Gpu> Eq for TranslatedTexture<B> {}

impl<B: Gpu> Hash for TranslatedTexture<B> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.shared.number.hash(state);
    }
}

impl<B: Gpu> TranslatedDevice<B> {
    /// A texture of `desc` and `initial` data, made on the front's thread.
    fn create_texture(&self, desc: TextureDesc, initial: Initial) -> Result<TranslatedTexture<B>, HResult> {
        let (number, desc) = self
            .run(move |confined| confined.create_texture(&desc, &initial))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)??;
        Ok(TranslatedTexture { shared: Arc::new(TextureShared { device: self.clone(), number, desc }) })
    }
}

impl<B: Gpu> Clone for TranslatedBuffer<B> {
    fn clone(&self) -> TranslatedBuffer<B> {
        TranslatedBuffer { shared: Arc::clone(&self.shared) }
    }
}

impl<B: Gpu> PartialEq for TranslatedBuffer<B> {
    fn eq(&self, other: &TranslatedBuffer<B>) -> bool {
        self.shared.number == other.shared.number
    }
}

impl<B: Gpu> Eq for TranslatedBuffer<B> {}

impl<B: Gpu> Hash for TranslatedBuffer<B> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.shared.number.hash(state);
    }
}

/// A view of any kind: its device, its number in the device's table, its resource and its description `D`.
///
/// The resource is held as long as the view, as COM's view holds its resource.
pub struct TranslatedView<B: Gpu + 'static, D> {
    shared: Arc<ViewShared<B, D>>,
}

/// A render target view.
pub type TranslatedRenderTargetView<B> = TranslatedView<B, RenderTargetViewDesc>;

/// A depth stencil view.
pub type TranslatedDepthStencilView<B> = TranslatedView<B, DepthStencilViewDesc>;

/// A shader resource view.
pub type TranslatedShaderResourceView<B> = TranslatedView<B, ShaderResourceViewDesc>;

/// An unordered access view.
pub type TranslatedUnorderedAccessView<B> = TranslatedView<B, UnorderedAccessViewDesc>;

struct ViewShared<B: Gpu + 'static, D> {
    device: TranslatedDevice<B>,
    number: u64,
    resource: ResourceObject<Served<Translated<B>>>,
    desc: D,
}

impl<B: Gpu + 'static, D> Drop for ViewShared<B, D> {
    /// The front lets go of the view when no clone is left, with no wait for the job.
    fn drop(&mut self) {
        let number = self.number;
        let job: Job<B> = Box::new(move |confined| {
            confined.views.remove(&number);
            confined.shader_views.remove(&number);
        });
        let _ = self.device.shared.jobs.send(job);
    }
}

impl<B: Gpu + 'static, D> Clone for TranslatedView<B, D> {
    fn clone(&self) -> TranslatedView<B, D> {
        TranslatedView { shared: Arc::clone(&self.shared) }
    }
}

impl<B: Gpu + 'static, D> PartialEq for TranslatedView<B, D> {
    fn eq(&self, other: &TranslatedView<B, D>) -> bool {
        self.shared.number == other.shared.number
    }
}

impl<B: Gpu + 'static, D> Eq for TranslatedView<B, D> {}

impl<B: Gpu + 'static, D> Hash for TranslatedView<B, D> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.shared.number.hash(state);
    }
}

impl<B: Gpu + 'static> TranslatedDevice<B> {
    /// The view of number `number` the front made of `resource`, answering `desc`.
    fn view<D>(&self, number: u64, resource: &ResourceRef<'_, Served<Translated<B>>>, desc: D) -> TranslatedView<B, D> {
        TranslatedView { shared: Arc::new(ViewShared { device: self.clone(), number, resource: object_of(resource), desc }) }
    }
}

/// The resource `resource` names, as an object of its own kind held for as long as the holder lives.
fn object_of<B: Gpu + 'static>(resource: &ResourceRef<'_, Served<Translated<B>>>) -> ResourceObject<Served<Translated<B>>> {
    match resource {
        ResourceRef::Buffer(buffer) => ResourceObject::Buffer((*buffer).clone()),
        ResourceRef::Texture1D(texture) => ResourceObject::Texture1D((*texture).clone()),
        ResourceRef::Texture2D(texture) => ResourceObject::Texture2D((*texture).clone()),
        ResourceRef::Texture3D(texture) => ResourceObject::Texture3D((*texture).clone()),
    }
}

/// Another holder of the same resource.
fn object_again<B: Gpu + 'static>(resource: &ResourceObject<Served<Translated<B>>>) -> ResourceObject<Served<Translated<B>>> {
    match resource {
        ResourceObject::Buffer(buffer) => ResourceObject::Buffer(buffer.clone()),
        ResourceObject::Texture1D(texture) => ResourceObject::Texture1D(texture.clone()),
        ResourceObject::Texture2D(texture) => ResourceObject::Texture2D(texture.clone()),
        ResourceObject::Texture3D(texture) => ResourceObject::Texture3D(texture.clone()),
    }
}

/// The back ends a `Translated` makes devices on: a new one for each device, made on the device's thread.
type MakeBackend<B> = Arc<dyn Fn() -> Option<B> + Send + Sync>;

/// This front as Direct3D 11's library: each device it makes draws on a back end of its own, made by `make`.
pub struct Translated<B: Gpu> {
    make: MakeBackend<B>,
    backend: PhantomData<fn() -> B>,
}

impl<B: Gpu + 'static> Translated<B> {
    /// The library, making each device's back end with `make` (none: no device can be made).
    pub fn new(make: impl Fn() -> Option<B> + Send + Sync + 'static) -> Served<Translated<B>> {
        Served(Translated { make: Arc::new(make), backend: PhantomData })
    }

    /// Makes a device's front on a thread of its own, at the first of `levels` served; its feature level.
    fn spawn(&self, DeviceAsked { levels, flags }: DeviceAsked) -> Result<TranslatedDevice<B>, HResult> {
        let (jobs, received) = mpsc::channel::<Job<B>>();
        let (made, answered) = mpsc::channel();
        let make = Arc::clone(&self.make);
        std::thread::spawn(move || {
            let front = make().ok_or(DXGI_ERROR_UNSUPPORTED).and_then(|backend| Device::new(backend, &levels).map_err(Error::hresult));
            let front = match front {
                Ok(front) => {
                    let _ = made.send(Ok(front.feature_level()));
                    front
                }
                Err(refused) => {
                    let _ = made.send(Err(refused));
                    return;
                }
            };
            let mut confined = Confined { front, resources: HashMap::new(), mappings: HashMap::new(), views: HashMap::new(), shader_views: HashMap::new() };
            // Until every object of the device is gone.
            while let Ok(job) = received.recv() {
                job(&mut confined);
            }
        });
        let level = answered.recv().map_err(|_| DXGI_ERROR_DEVICE_REMOVED)??;
        Ok(TranslatedDevice {
            shared: Arc::new(DeviceShared { jobs, level: FeatureLevel(level.cast_signed()), flags }),
        })
    }
}

/// The number of a resource in its device's table.
fn number_of<B: Gpu + 'static>(resource: &ResourceRef<'_, Served<Translated<B>>>) -> u64 {
    match resource {
        ResourceRef::Buffer(buffer) => buffer.0.shared.number,
        ResourceRef::Texture1D(texture) => texture.0.shared.number,
        ResourceRef::Texture2D(texture) => texture.0.shared.number,
        ResourceRef::Texture3D(texture) => texture.0.shared.number,
    }
}

impl<B: Gpu + 'static> Serve for Translated<B> {
    type AuthenticatedChannel = Infallible;
    type BlendState = Infallible;
    type Buffer = TranslatedBuffer<B>;
    type ClassInstance = Infallible;
    type ClassLinkage = Infallible;
    type CommandList = Infallible;
    type ComputeShader = Infallible;
    type Counter = Infallible;
    type CryptoSession = Infallible;
    type Debug = Infallible;
    type DepthStencilState = Infallible;
    type DepthStencilView = TranslatedDepthStencilView<B>;
    type Device = TranslatedDevice<B>;
    type DeviceContext = TranslatedContext<B>;
    type DomainShader = Infallible;
    type Fence = Infallible;
    type GeometryShader = Infallible;
    type HullShader = Infallible;
    type InfoQueue = Infallible;
    type InputLayout = Infallible;
    type Multithread = Infallible;
    type PixelShader = Infallible;
    type Predicate = Infallible;
    type Query = Infallible;
    type RasterizerState = Infallible;
    type RefDefaultTrackingOptions = Infallible;
    type RefTrackingOptions = Infallible;
    type RenderTargetView = TranslatedRenderTargetView<B>;
    type SamplerState = Infallible;
    type ShaderResourceView = TranslatedShaderResourceView<B>;
    type ShaderTrace = Infallible;
    type ShaderTraceFactory = Infallible;
    type SwitchToRef = Infallible;
    type Texture1D = TranslatedTexture<B>;
    type Texture2D = TranslatedTexture<B>;
    type Texture3D = TranslatedTexture<B>;
    type TracingDevice = Infallible;
    type UnorderedAccessView = TranslatedUnorderedAccessView<B>;
    type VertexShader = Infallible;
    type VideoContext = Infallible;
    type VideoDecoder = Infallible;
    type VideoDecoderOutputView = Infallible;
    type VideoDevice = Infallible;
    type VideoProcessor = Infallible;
    type VideoProcessorEnumerator = Infallible;
    type VideoProcessorInputView = Infallible;
    type VideoProcessorOutputView = Infallible;
    type DeviceContextState = Infallible;
    type UserDefinedAnnotation = Infallible;
    type Direct3DCommonBlob = Infallible;
    type Direct3DCommonDestructionNotifier = Infallible;
    type DirectXGraphicsInfrastructureAdapter = Infallible;
    type DirectXGraphicsInfrastructureDebug = Infallible;
    type DirectXGraphicsInfrastructureDecodeSwapChain = Infallible;
    type DirectXGraphicsInfrastructureDevice = Infallible;
    type DirectXGraphicsInfrastructureDisplayControl = Infallible;
    type DirectXGraphicsInfrastructureFactory = Infallible;
    type DirectXGraphicsInfrastructureFactoryMedia = Infallible;
    type DirectXGraphicsInfrastructureInfoQueue = Infallible;
    type DirectXGraphicsInfrastructureKeyedMutex = Infallible;
    type DirectXGraphicsInfrastructureOutput = Infallible;
    type DirectXGraphicsInfrastructureOutputDuplication = Infallible;
    type DirectXGraphicsInfrastructureResource = Infallible;
    type DirectXGraphicsInfrastructureSurface = Infallible;
    type DirectXGraphicsInfrastructureSwapChain = Infallible;
    type DirectXGraphicsInfrastructureSwapChainMedia = Infallible;
    type DirectXGraphicsInfrastructureGraphicsAnalysis = Infallible;
    type Mapped = MappedBytes;

    fn direct_3d11_create_device(
        &self,
        adapter: Option<&ServedDirectXGraphicsInfrastructureAdapter<Self>>,
        driver_type: DriverType,
        software: Hmodule,
        flags: CreateDeviceFlag,
        feature_levels: &[FeatureLevel],
        sdk_version: u32,
    ) -> Result<(ServedDevice<Self>, FeatureLevel, ServedDeviceContext<Self>), HResult> {
        // No adapter is served (its kind is `Infallible`), so none is ever passed.
        if let Some(held) = adapter {
            match held.0 {}
        }
        let asked = device_arguments(false, driver_type, software, flags, feature_levels, sdk_version)?;
        let device = self.spawn(asked)?;
        let level = device.shared.level;
        let context = TranslatedContext { device: device.clone() };
        Ok((ServedDevice(device), level, ServedDeviceContext(context)))
    }

    fn device_device_create_buffer(
        object: &TranslatedDevice<B>,
        desc: &BufferDescription,
        initial_data: Option<&SubresourceData>,
    ) -> Result<ServedBuffer<Self>, HResult> {
        let front_desc = front_buffer(desc);
        let initial = initial_data.map(|data| data.sys_mem.clone());
        let number = object
            .run(move |confined| confined.create_buffer(&front_desc, initial.as_deref()))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)??;
        Ok(ServedBuffer(TranslatedBuffer {
            shared: Arc::new(BufferShared { device: object.clone(), number, desc: *desc }),
        }))
    }

    fn device_device_get_feature_level(object: &TranslatedDevice<B>) -> FeatureLevel {
        object.shared.level
    }

    fn device_device_get_creation_flags(object: &TranslatedDevice<B>) -> u32 {
        object.shared.flags.0
    }

    fn device_device_get_immediate_context(object: &TranslatedDevice<B>) -> Option<ServedDeviceContext<Self>> {
        Some(ServedDeviceContext(TranslatedContext { device: object.clone() }))
    }

    fn device_device_create_render_target_view(
        object: &TranslatedDevice<B>,
        resource: ResourceRef<'_, Served<Self>>,
        desc: Option<&RenderTargetViewDesc>,
    ) -> Result<ServedRenderTargetView<Self>, HResult> {
        let given = desc
            .map(|desc| render_target(desc.format.0.cast_unsigned(), desc.view_dimension, target_words(desc)))
            .transpose()
            .map_err(Error::hresult)?;
        let number = number_of(&resource);
        let (view, desc) = object
            .run(move |confined| confined.create_render_target_view(number, given))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)??;
        Ok(ServedRenderTargetView(object.view(view, &resource, desc)))
    }

    fn device_device_create_depth_stencil_view(
        object: &TranslatedDevice<B>,
        resource: ResourceRef<'_, Served<Self>>,
        desc: Option<&DepthStencilViewDesc>,
    ) -> Result<ServedDepthStencilView<Self>, HResult> {
        let given = desc
            .map(|desc| depth_stencil(desc.format.0.cast_unsigned(), desc.view_dimension, desc.flags, stencil_words(desc)))
            .transpose()
            .map_err(Error::hresult)?;
        let number = number_of(&resource);
        let (view, desc) = object
            .run(move |confined| confined.create_depth_stencil_view(number, given))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)??;
        Ok(ServedDepthStencilView(object.view(view, &resource, desc)))
    }

    fn depth_stencil_view_depth_stencil_view_get_desc(object: &TranslatedDepthStencilView<B>) -> DepthStencilViewDesc {
        object.shared.desc
    }

    fn depth_stencil_view_view_get_resource(
        object: &TranslatedDepthStencilView<B>,
    ) -> Option<ResourceObject<Served<Self>>> {
        Some(object_again(&object.shared.resource))
    }

    fn depth_stencil_view_device_child_get_device(object: &TranslatedDepthStencilView<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn device_context_device_context_clear_depth_stencil_view(
        object: &TranslatedContext<B>,
        depth_stencil_view: &ServedDepthStencilView<Self>,
        clear_flags: u32,
        depth: f32,
        stencil: u8,
    ) {
        let view = depth_stencil_view.0.shared.number;
        let _ = object.device.run(move |confined| confined.clear_depth_stencil_view(view, clear_flags, depth, stencil));
    }

    fn device_device_create_shader_resource_view(
        object: &TranslatedDevice<B>,
        resource: ResourceRef<'_, Served<Self>>,
        desc: Option<&ShaderResourceViewDesc>,
    ) -> Result<ServedShaderResourceView<Self>, HResult> {
        let given = desc
            .map(|desc| shader_resource(desc.format.0.cast_unsigned(), desc.view_dimension, shader_words(desc)))
            .transpose()
            .map_err(Error::hresult)?;
        let number = number_of(&resource);
        let (view, made) = object
            .run(move |confined| confined.create_shader_resource_view(number, given))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)??;
        // A texture's view answers the view made, a buffer's its description as given (the front makes no view of a
        // buffer with no description).
        let asked = desc.map(|desc| shader_desc(desc.format.0.cast_unsigned(), desc.view_dimension, shader_words(desc)));
        let answered = made
            .map(|made| {
                let (dimension, words) = shader_resource_back(&made);
                shader_desc(made.format, dimension, words)
            })
            .or(asked)
            .ok_or(E_INVALIDARG)?;
        Ok(ServedShaderResourceView(object.view(view, &resource, answered)))
    }

    fn shader_resource_view_shader_resource_view_get_desc(object: &TranslatedShaderResourceView<B>) -> ShaderResourceViewDesc {
        object.shared.desc
    }

    fn shader_resource_view_view_get_resource(
        object: &TranslatedShaderResourceView<B>,
    ) -> Option<ResourceObject<Served<Self>>> {
        Some(object_again(&object.shared.resource))
    }

    fn shader_resource_view_device_child_get_device(object: &TranslatedShaderResourceView<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn device_device_create_unordered_access_view(
        object: &TranslatedDevice<B>,
        resource: ResourceRef<'_, Served<Self>>,
        desc: Option<&UnorderedAccessViewDesc>,
    ) -> Result<ServedUnorderedAccessView<Self>, HResult> {
        let given = desc
            .map(|desc| unordered_access(desc.format.0.cast_unsigned(), desc.view_dimension, access_words(desc)))
            .transpose()
            .map_err(Error::hresult)?;
        let number = number_of(&resource);
        let (view, made) = object
            .run(move |confined| confined.create_unordered_access_view(number, given))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)??;
        // A texture's view answers the view made, a buffer's its description as given (the front makes no view of a
        // buffer with no description).
        let asked = desc.map(|desc| access_desc(desc.format.0.cast_unsigned(), desc.view_dimension, access_words(desc)));
        let answered = made
            .map(|made| {
                let (dimension, words) = unordered_access_back(&made);
                access_desc(made.format, dimension, words)
            })
            .or(asked)
            .ok_or(E_INVALIDARG)?;
        Ok(ServedUnorderedAccessView(object.view(view, &resource, answered)))
    }

    fn unordered_access_view_unordered_access_view_get_desc(object: &TranslatedUnorderedAccessView<B>) -> UnorderedAccessViewDesc {
        object.shared.desc
    }

    fn unordered_access_view_view_get_resource(
        object: &TranslatedUnorderedAccessView<B>,
    ) -> Option<ResourceObject<Served<Self>>> {
        Some(object_again(&object.shared.resource))
    }

    fn unordered_access_view_device_child_get_device(object: &TranslatedUnorderedAccessView<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn device_context_device_context_clear_unordered_access_view_uint(
        object: &TranslatedContext<B>,
        unordered_access_view: &ServedUnorderedAccessView<Self>,
        values: &[u32; wcontainers_direct3d_11::constants::DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_UINT_VALUES_LENGTH],
    ) {
        let (view, values) = (unordered_access_view.0.shared.number, *values);
        let _ = object.device.run(move |confined| confined.clear_unordered_access_view(view, values, false));
    }

    fn device_context_device_context_clear_unordered_access_view_float(
        object: &TranslatedContext<B>,
        unordered_access_view: &ServedUnorderedAccessView<Self>,
        values: &[f32; wcontainers_direct3d_11::constants::DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT_VALUES_LENGTH],
    ) {
        let (view, bits) = (unordered_access_view.0.shared.number, values.map(f32::to_bits));
        let _ = object.device.run(move |confined| confined.clear_unordered_access_view(view, bits, true));
    }

    fn render_target_view_render_target_view_get_desc(object: &TranslatedRenderTargetView<B>) -> RenderTargetViewDesc {
        object.shared.desc
    }

    fn render_target_view_view_get_resource(
        object: &TranslatedRenderTargetView<B>,
    ) -> Option<ResourceObject<Served<Self>>> {
        Some(object_again(&object.shared.resource))
    }

    fn render_target_view_device_child_get_device(object: &TranslatedRenderTargetView<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn device_context_device_context_clear_render_target_view(
        object: &TranslatedContext<B>,
        render_target_view: &ServedRenderTargetView<Self>,
        color_rgba: &Color,
    ) {
        let (view, color) = (render_target_view.0.shared.number, *color_rgba);
        let _ = object.device.run(move |confined| confined.clear_render_target_view(view, color));
    }

    fn device_context_device_child_get_device(object: &TranslatedContext<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.device.clone()))
    }

    fn device_context_device_context_map(
        object: &TranslatedContext<B>,
        resource: ResourceRef<'_, Served<Self>>,
        subresource: u32,
        map_type: Map,
        map_flags: u32,
    ) -> Result<MappedSubresource<MappedBytes>, HResult> {
        let buffer = number_of(&resource);
        let kind = map_type.0.cast_unsigned();
        object
            .device
            .run(move |confined| confined.map(buffer, subresource, kind, map_flags))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)?
    }

    fn device_context_device_context_unmap(object: &TranslatedContext<B>, resource: ResourceRef<'_, Served<Self>>, subresource: u32) {
        let number = number_of(&resource);
        let _ = object.device.run(move |confined| confined.unmap(number, subresource));
    }

    fn device_context_device_context_update_subresource(
        object: &TranslatedContext<B>,
        dst_resource: ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_box: Option<&BoxDesc>,
        src_data: &[u8],
        src_row_pitch: u32,
        src_depth_pitch: u32,
    ) {
        let number = number_of(&dst_resource);
        let region = dst_box.map(front_box);
        let bytes = src_data.to_vec();
        let _ = object.device.run(move |confined| {
            let Ok(resource) = confined.resource(number) else {
                return;
            };
            let answered = confined.front.update_subresource(&resource, dst_subresource, region.as_ref(), &bytes, src_row_pitch, src_depth_pitch);
            confined.front.end_call("UpdateSubresource", answered);
        });
    }

    fn device_context_device_context_copy_resource(object: &TranslatedContext<B>, dst_resource: ResourceRef<'_, Served<Self>>, src_resource: ResourceRef<'_, Served<Self>>) {
        let (to, from) = (number_of(&dst_resource), number_of(&src_resource));
        let _ = object.device.run(move |confined| {
            let (Ok(to), Ok(from)) = (confined.resource(to), confined.resource(from)) else {
                return;
            };
            let answered = confined.front.copy_resource(&to, &from);
            confined.front.end_call("CopyResource", answered);
        });
    }

    fn device_context_device_context_copy_subresource_region(
        object: &TranslatedContext<B>,
        dst_resource: ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src_resource: ResourceRef<'_, Served<Self>>,
        src_subresource: u32,
        src_box: Option<&BoxDesc>,
    ) {
        let (to, from) = (number_of(&dst_resource), number_of(&src_resource));
        let region = src_box.map(front_box);
        let _ = object.device.run(move |confined| {
            let (Ok(to), Ok(from)) = (confined.resource(to), confined.resource(from)) else {
                return;
            };
            let answered = confined.front.copy_subresource_region(&to, dst_subresource, [dst_x, dst_y, dst_z], &from, src_subresource, region.as_ref());
            confined.front.end_call("CopySubresourceRegion", answered);
        });
    }

    fn buffer_buffer_get_desc(object: &TranslatedBuffer<B>) -> BufferDescription {
        object.shared.desc
    }

    fn buffer_resource_get_type(_object: &TranslatedBuffer<B>) -> ResourceDimension {
        D3D11_RESOURCE_DIMENSION_BUFFER
    }

    fn buffer_device_child_get_device(object: &TranslatedBuffer<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn device_device_create_texture_1d(object: &TranslatedDevice<B>, desc: &Texture1DDesc, initial_data: &[SubresourceData]) -> Result<ServedTexture1D<Self>, HResult> {
        object.create_texture(texture_1d(desc), initial(initial_data)).map(ServedTexture1D)
    }

    fn device_device_create_texture_2d(object: &TranslatedDevice<B>, desc: &Texture2DDesc, initial_data: &[SubresourceData]) -> Result<ServedTexture2D<Self>, HResult> {
        object.create_texture(texture_2d(desc), initial(initial_data)).map(ServedTexture2D)
    }

    fn device_device_create_texture_3d(object: &TranslatedDevice<B>, desc: &Texture3DDesc, initial_data: &[SubresourceData]) -> Result<ServedTexture3D<Self>, HResult> {
        object.create_texture(texture_3d(desc), initial(initial_data)).map(ServedTexture3D)
    }

    fn texture_1d_texture_1d_get_desc(object: &TranslatedTexture<B>) -> Texture1DDesc {
        texture_1d_back(&object.shared.desc)
    }

    fn texture_2d_texture_2d_get_desc(object: &TranslatedTexture<B>) -> Texture2DDesc {
        texture_2d_back(&object.shared.desc)
    }

    /// The layout is the undefined one: no other is served (CreateTexture2D1 is not).
    fn texture_2d_texture_2d1_get_desc1(object: &TranslatedTexture<B>) -> Texture2DDesc1 {
        let d = texture_2d_back(&object.shared.desc);
        Texture2DDesc1 {
            width: d.width,
            height: d.height,
            mip_levels: d.mip_levels,
            array_size: d.array_size,
            format: d.format,
            sample_desc: d.sample_desc,
            usage: d.usage,
            bind_flags: d.bind_flags,
            cpu_access_flags: d.cpu_access_flags,
            misc_flags: d.misc_flags,
            texture_layout: D3D11_TEXTURE_LAYOUT_UNDEFINED,
        }
    }

    fn texture_3d_texture_3d_get_desc(object: &TranslatedTexture<B>) -> Texture3DDesc {
        texture_3d_back(&object.shared.desc)
    }

    /// The layout is the undefined one: no other is served (CreateTexture3D1 is not).
    fn texture_3d_texture_3d1_get_desc1(object: &TranslatedTexture<B>) -> Texture3DDesc1 {
        let d = texture_3d_back(&object.shared.desc);
        Texture3DDesc1 {
            width: d.width,
            height: d.height,
            depth: d.depth,
            mip_levels: d.mip_levels,
            format: d.format,
            usage: d.usage,
            bind_flags: d.bind_flags,
            cpu_access_flags: d.cpu_access_flags,
            misc_flags: d.misc_flags,
            texture_layout: D3D11_TEXTURE_LAYOUT_UNDEFINED,
        }
    }

    fn texture_1d_resource_get_type(_object: &TranslatedTexture<B>) -> ResourceDimension {
        D3D11_RESOURCE_DIMENSION_TEXTURE1D
    }

    fn texture_2d_resource_get_type(_object: &TranslatedTexture<B>) -> ResourceDimension {
        D3D11_RESOURCE_DIMENSION_TEXTURE2D
    }

    fn texture_3d_resource_get_type(_object: &TranslatedTexture<B>) -> ResourceDimension {
        D3D11_RESOURCE_DIMENSION_TEXTURE3D
    }

    fn texture_1d_device_child_get_device(object: &TranslatedTexture<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn texture_2d_device_child_get_device(object: &TranslatedTexture<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }

    fn texture_3d_device_child_get_device(object: &TranslatedTexture<B>) -> Option<ServedDevice<Self>> {
        Some(ServedDevice(object.shared.device.clone()))
    }
}
