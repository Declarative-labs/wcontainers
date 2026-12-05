//! This front through Direct3D 11's generated traits: `Translated` serves the device, its immediate context and buffers
//! (crate `wcontainers-direct3d-11-served`), and every other method refuses as the served crate writes it (Flush among
//! them: a Map for reading waits for the GPU itself, so a Flush that does nothing is one Direct3D allows).
//!
//! The front shares its objects by `Rc` and is used from one thread, while the traits' objects are sent between threads:
//! each device's front lives on a thread of its own, and every call is a job that thread runs, answered before the call
//! returns. The traits' objects hold only the way to that thread and numbers the front's tables know.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use wcontainers_component_object_model::constants::{E_INVALIDARG, E_NOTIMPL, E_OUTOFMEMORY};
use wcontainers_component_object_model::structures::{HResult, Hmodule};
use wcontainers_direct3d_11::ResourceRef;
use wcontainers_direct3d_11::constants::D3D11_SDK_VERSION;
use wcontainers_direct3d_11::enumerations::{
    CreateDeviceFlag, D3D11_CREATE_DEVICE_DEBUG, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
    D3D11_MAP_FLAG_DO_NOT_WAIT, D3D11_RESOURCE_DIMENSION_BUFFER, Map, ResourceDimension,
};
use wcontainers_direct3d_11::structures::{
    Box as BoxDesc, BufferDesc as BufferDescription, MappedSubresource, SubresourceData,
};
use wcontainers_direct3d_11_served::{
    Never, Serve, Served, ServedBuffer, ServedDevice, ServedDeviceContext,
    ServedDirectXGraphicsInfrastructureAdapter,
};
use wcontainers_direct3d_common::enumerations::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_SOFTWARE, D3D_DRIVER_TYPE_UNKNOWN,
    D3D_FEATURE_LEVEL_1_0_CORE, D3D_FEATURE_LEVEL_9_1, D3D_FEATURE_LEVEL_9_2,
    D3D_FEATURE_LEVEL_9_3, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1,
    D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_12_0,
    D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_2, DriverType, FeatureLevel,
};
use wcontainers_directx_graphics_infrastructure_interface::constants::{
    DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_INVALID_CALL, DXGI_ERROR_SDK_COMPONENT_MISSING,
    DXGI_ERROR_UNSUPPORTED, DXGI_ERROR_WAS_STILL_DRAWING,
};
use wcontainers_gpu::Gpu;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use crate::context::Mapped as FrontMapped;
use crate::desc::{Box3, BufferDesc};
use crate::error::{Error, WARNING_PREFIX};
use crate::object::{Buffer, Resource};
use crate::Device;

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

/// Warned when a device is asked of a driver other than the hardware one.
const NOT_HARDWARE: &str = "Direct3D 11 devices of a software, reference, WARP or null driver";

/// Warned when a device is asked to have a video device, which is not served.
const NO_VIDEO: &str = "Direct3D 11 devices with video support";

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

/// The checks `D3D11CreateDevice` makes of its arguments before it makes anything, and the feature levels it asks the
/// front for (none: Direct3D's default list). `levels` is none where the program passed no list; an empty list names no
/// level to make.
pub fn device_arguments(
    adapter: bool,
    driver_type: DriverType,
    software: Hmodule,
    flags: CreateDeviceFlag,
    levels: Option<&[FeatureLevel]>,
    sdk_version: u32,
) -> Result<Vec<u32>, HResult> {
    // With an adapter the driver type is unknown; without one it is named. A software rasteriser's module goes with the
    // software driver alone.
    if adapter == (driver_type != D3D_DRIVER_TYPE_UNKNOWN)
        || (software == Hmodule::default()) == (driver_type == D3D_DRIVER_TYPE_SOFTWARE)
        || sdk_version != D3D11_SDK_VERSION
    {
        return Err(E_INVALIDARG);
    }
    if !adapter && driver_type != D3D_DRIVER_TYPE_HARDWARE {
        eprintln!("{WARNING_PREFIX}: not implemented: {NOT_HARDWARE}");
        return Err(DXGI_ERROR_UNSUPPORTED);
    }
    if flags.0 & D3D11_CREATE_DEVICE_DEBUG.0 != 0 {
        return Err(DXGI_ERROR_SDK_COMPONENT_MISSING);
    }
    // No video device is served, so a device that must have one is refused as Direct3D refuses it on an adapter
    // without video.
    if flags.0 & D3D11_CREATE_DEVICE_VIDEO_SUPPORT.0 != 0 {
        eprintln!("{WARNING_PREFIX}: not implemented: {NO_VIDEO}");
        return Err(DXGI_ERROR_UNSUPPORTED);
    }
    let asked = levels.unwrap_or_default();
    if asked.iter().any(|level| !KNOWN_LEVELS.contains(level)) {
        return Err(E_INVALIDARG);
    }
    if levels.is_some_and(<[FeatureLevel]>::is_empty) {
        return Err(DXGI_ERROR_UNSUPPORTED);
    }
    Ok(asked.iter().map(|level| level.0.cast_unsigned()).collect())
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

impl VolatileBytes for MappedBytes {
    fn len(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        from_offset(&held, offset).get(..LENGTH)?.try_into().ok()
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let from = from_offset(&held, offset);
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
        count
    }
}

impl VolatileBytesMut for MappedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(to) = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..)?.get_mut(..LENGTH))
        else {
            return false;
        };
        to.copy_from_slice(&bytes);
        true
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(to) = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..))
        else {
            return 0;
        };
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
        count
    }

    fn copy_from(&mut self, offset: u64, source: &MappedBytes, source_offset: u64, length: usize) -> usize {
        // The source's bytes are read first and the lock let go, so that a copy within one memory takes one lock at a
        // time.
        let mut read = vec![0; length];
        let count = source.read_at(source_offset, &mut read);
        self.write_at(offset, &read[..count])
    }
}

/// The front and the objects it made, owned by the front's thread.
struct Confined<B: Gpu> {
    front: Device<B>,
    /// Every buffer alive, by its number.
    buffers: HashMap<u64, Rc<Buffer<B>>>,
    /// Each mapping until its Unmap, by the buffer's number and the subresource: the front's memory for it, and the
    /// bytes lent for it.
    mappings: HashMap<(u64, u32), (FrontMapped, MappedBytes)>,
}

/// A job the front's thread runs.
type Job<B> = Box<dyn FnOnce(&mut Confined<B>) + Send>;

/// The numbers of buffers, unique across devices, so that a buffer of another device is found in no device's table.
static NEXT_BUFFER: AtomicU64 = AtomicU64::new(1);

impl<B: Gpu> Confined<B> {
    /// The buffer of number `buffer`, if this device made it and it is alive.
    fn buffer(&self, buffer: u64) -> Result<Rc<Buffer<B>>, HResult> {
        self.buffers.get(&buffer).cloned().ok_or(E_INVALIDARG)
    }

    fn create_buffer(&mut self, desc: &BufferDesc, initial: Option<&[u8]>) -> Result<u64, HResult> {
        let made = self.front.create_buffer(desc, initial).map_err(Error::hresult)?;
        let number = NEXT_BUFFER.fetch_add(1, Ordering::Relaxed);
        self.buffers.insert(number, made);
        Ok(number)
    }

    fn map(&mut self, buffer: u64, subresource: u32, kind: u32, flags: u32) -> Result<MappedSubresource<MappedBytes>, HResult> {
        let resource = Resource::Buffer(self.buffer(buffer)?);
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

    fn unmap(&mut self, buffer: u64, subresource: u32) {
        let Ok(resource) = self.buffer(buffer).map(Resource::Buffer) else {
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

    /// How many buffers the device's front holds alive.
    pub fn buffers_held(&self) -> Option<usize> {
        self.run(|confined| confined.buffers.len())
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
            confined.buffers.remove(&number);
        });
        let _ = self.device.shared.jobs.send(job);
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
    fn spawn(&self, levels: Vec<u32>, flags: CreateDeviceFlag) -> Result<TranslatedDevice<B>, HResult> {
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
            let mut confined = Confined { front, buffers: HashMap::new(), mappings: HashMap::new() };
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

/// A buffer's one subresource (Microsoft's Subresources page: a buffer is a single subresource).
const BUFFER_SUBRESOURCE: u32 = 0;

/// The number of the buffer a resource is, if it is one; textures are not served yet.
fn buffer_of<B: Gpu + 'static>(resource: &ResourceRef<'_, Served<Translated<B>>>) -> Option<u64> {
    match resource {
        ResourceRef::Buffer(buffer) => Some(buffer.0.shared.number),
        _ => None,
    }
}

impl<B: Gpu + 'static> Serve for Translated<B> {
    type AuthenticatedChannel = Never;
    type BlendState = Never;
    type Buffer = TranslatedBuffer<B>;
    type ClassInstance = Never;
    type ClassLinkage = Never;
    type CommandList = Never;
    type ComputeShader = Never;
    type Counter = Never;
    type CryptoSession = Never;
    type Debug = Never;
    type DepthStencilState = Never;
    type DepthStencilView = Never;
    type Device = TranslatedDevice<B>;
    type DeviceContext = TranslatedContext<B>;
    type DomainShader = Never;
    type Fence = Never;
    type GeometryShader = Never;
    type HullShader = Never;
    type InfoQueue = Never;
    type InputLayout = Never;
    type Multithread = Never;
    type PixelShader = Never;
    type Predicate = Never;
    type Query = Never;
    type RasterizerState = Never;
    type RefDefaultTrackingOptions = Never;
    type RefTrackingOptions = Never;
    type RenderTargetView = Never;
    type SamplerState = Never;
    type ShaderResourceView = Never;
    type ShaderTrace = Never;
    type ShaderTraceFactory = Never;
    type SwitchToRef = Never;
    type Texture1D = Never;
    type Texture2D = Never;
    type Texture3D = Never;
    type TracingDevice = Never;
    type UnorderedAccessView = Never;
    type VertexShader = Never;
    type VideoContext = Never;
    type VideoDecoder = Never;
    type VideoDecoderOutputView = Never;
    type VideoDevice = Never;
    type VideoProcessor = Never;
    type VideoProcessorEnumerator = Never;
    type VideoProcessorInputView = Never;
    type VideoProcessorOutputView = Never;
    type DeviceContextState = Never;
    type UserDefinedAnnotation = Never;
    type Direct3DCommonBlob = Never;
    type Direct3DCommonDestructionNotifier = Never;
    type DirectXGraphicsInfrastructureAdapter = Never;
    type DirectXGraphicsInfrastructureDebug = Never;
    type DirectXGraphicsInfrastructureDecodeSwapChain = Never;
    type DirectXGraphicsInfrastructureDevice = Never;
    type DirectXGraphicsInfrastructureDisplayControl = Never;
    type DirectXGraphicsInfrastructureFactory = Never;
    type DirectXGraphicsInfrastructureFactoryMedia = Never;
    type DirectXGraphicsInfrastructureInfoQueue = Never;
    type DirectXGraphicsInfrastructureKeyedMutex = Never;
    type DirectXGraphicsInfrastructureOutput = Never;
    type DirectXGraphicsInfrastructureOutputDuplication = Never;
    type DirectXGraphicsInfrastructureResource = Never;
    type DirectXGraphicsInfrastructureSurface = Never;
    type DirectXGraphicsInfrastructureSwapChain = Never;
    type DirectXGraphicsInfrastructureSwapChainMedia = Never;
    type DirectXGraphicsInfrastructureGraphicsAnalysis = Never;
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
        // The traits carry no list as an empty one: Direct3D's default list.
        let levels = (!feature_levels.is_empty()).then_some(feature_levels);
        let asked = device_arguments(adapter.is_some(), driver_type, software, flags, levels, sdk_version)?;
        let device = self.spawn(asked, flags)?;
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
        // Initial data shorter than the buffer is invalid, as Direct3D answers initial data without bytes.
        let initial = match initial_data {
            Some(data) => Some(data.sys_mem.get(..desc.byte_width as usize).ok_or(E_INVALIDARG)?.to_vec()),
            None => None,
        };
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
        let buffer = buffer_of(&resource).ok_or(E_NOTIMPL)?;
        // D3D11_MAP_FLAG names one flag, which alone a Map takes.
        if map_flags & !D3D11_MAP_FLAG_DO_NOT_WAIT.0.cast_unsigned() != 0 {
            return Err(E_INVALIDARG);
        }
        let kind = map_type.0.cast_unsigned();
        object
            .device
            .run(move |confined| confined.map(buffer, subresource, kind, map_flags))
            .ok_or(DXGI_ERROR_DEVICE_REMOVED)?
    }

    fn device_context_device_context_unmap(object: &TranslatedContext<B>, resource: ResourceRef<'_, Served<Self>>, subresource: u32) {
        if let Some(buffer) = buffer_of(&resource) {
            let _ = object.device.run(move |confined| confined.unmap(buffer, subresource));
        }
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
        // An update of a buffer's subresource other than its one is invalid, and dropped.
        let Some(buffer) = buffer_of(&dst_resource).filter(|_| dst_subresource == BUFFER_SUBRESOURCE) else {
            return;
        };
        let region = dst_box.map(front_box);
        let bytes = src_data.to_vec();
        let _ = object.device.run(move |confined| {
            let Ok(made) = confined.buffer(buffer) else {
                return;
            };
            // A buffer's update takes the box's width of bytes, or the whole buffer's.
            let length = region.map_or(made.desc.byte_width, |region| region.right.saturating_sub(region.left));
            let Some(bytes) = bytes.get(..length as usize) else {
                return;
            };
            let resource = Resource::Buffer(made);
            let answered = confined.front.update_subresource(&resource, dst_subresource, region.as_ref(), bytes, src_row_pitch, src_depth_pitch);
            confined.front.end_call("UpdateSubresource", answered);
        });
    }

    fn device_context_device_context_copy_resource(object: &TranslatedContext<B>, dst_resource: ResourceRef<'_, Served<Self>>, src_resource: ResourceRef<'_, Served<Self>>) {
        let (Some(to), Some(from)) = (buffer_of(&dst_resource), buffer_of(&src_resource)) else {
            return;
        };
        let _ = object.device.run(move |confined| {
            let (Ok(to), Ok(from)) = (confined.buffer(to), confined.buffer(from)) else {
                return;
            };
            let answered = confined.front.copy_resource(&Resource::Buffer(to), &Resource::Buffer(from));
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
        // A buffer has one subresource and is one row: another subresource, or a row or slice other than the first, is
        // invalid and the copy is dropped (CopySubresourceRegion's page: DstY and DstZ are zero for one dimension).
        if [dst_subresource, src_subresource, dst_y, dst_z] != [BUFFER_SUBRESOURCE; 4] {
            return;
        }
        let (Some(to), Some(from)) = (buffer_of(&dst_resource), buffer_of(&src_resource)) else {
            return;
        };
        let region = src_box.map(front_box);
        let _ = object.device.run(move |confined| {
            let (Ok(to), Ok(from)) = (confined.buffer(to), confined.buffer(from)) else {
                return;
            };
            let answered = confined.front.copy_subresource_region(&Resource::Buffer(to), dst_subresource, [dst_x, dst_y, dst_z], &Resource::Buffer(from), src_subresource, region.as_ref());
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
}
