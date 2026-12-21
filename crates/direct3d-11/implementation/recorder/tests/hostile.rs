//! Hostile tests of the whole APIs' rows (src/api.rs), and thirty safe-Rust probes of the whole-set calling glue.
//!
//! The system is the generated recorder, reached through both glues (`served`: the serving glue's own exports, called
//! through the calling glue) as if it were d3d11.dll and dxgi.dll; every call that reaches it is logged with the values
//! passed by value. Each probe tries, with safe code only, to make the system run code, read or write memory the caller
//! did not lend, or outlive an object, and prints `PROBE <n> <name>: HELD` or `PROBE <n> <name>: THROUGH <what>`. The
//! recorders' logs are the process's: each test holds `serial()` for its whole run.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;

use wcontainers_component_object_model::structures::{
    Foreign, Guid, Handle, HeldBytesMut, Hmodule, Hwnd,
};
use wcontainers_direct3d_11 as d3d11;
use wcontainers_direct3d_11::constants::{
    IID_ID3D11_INFO_QUEUE, IID_ID3D11_MULTITHREAD, IID_ID3D11_SWITCH_TO_REF,
    IID_ID3D11_VIDEO_CONTEXT, IID_ID3D11_VIDEO_DECODER,
};
use wcontainers_direct3d_11::enumerations::{
    ContextType, CreateDeviceFlag, Map, MessageCategory, MessageId, MessageSeverity, QueryKind,
    Usage, VideoDecoderBufferType,
};
use wcontainers_direct3d_11::names::{
    D3D11_CREATE_DEVICE, D3D11_CREATE_DEVICE_AND_SWAP_CHAIN, ID3D11_DEVICE_CONTEXT_GET_DATA,
    ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS, ID3D11_DEVICE_CONTEXT_MAP,
    ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS,
    ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE, ID3D11_DEVICE_CONTEXT1_COPY_SUBRESOURCE_REGION1,
    ID3D11_DEVICE_CONTEXT1_DISCARD_RESOURCE, ID3D11_DEVICE_CONTEXT1_VS_SET_CONSTANT_BUFFERS1,
    ID3D11_DEVICE_CREATE_BUFFER, ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT,
    ID3D11_DEVICE_CREATE_INPUT_LAYOUT, ID3D11_DEVICE_OPEN_SHARED_RESOURCE,
    ID3D11_DEVICE_SET_EXCEPTION_MODE, ID3D11_DEVICE_SET_PRIVATE_DATA_INTERFACE,
    ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1, ID3D11_DEVICE1_CREATE_DEVICE_CONTEXT_STATE,
    ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2, ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3,
    ID3D11_DEVICE3_READ_FROM_SUBRESOURCE, ID3D11_DEVICE3_WRITE_TO_SUBRESOURCE,
    ID3D11_INFO_QUEUE_SET_BREAK_ON_CATEGORY, ID3D11_INFO_QUEUE_SET_BREAK_ON_ID,
    ID3D11_INFO_QUEUE_SET_BREAK_ON_SEVERITY, ID3D11_MULTITHREAD_ENTER, ID3D11_MULTITHREAD_LEAVE,
    ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED, ID3D11_SWITCH_TO_REF_SET_USE_REF,
    ID3D11_VIDEO_CONTEXT_GET_DECODER_BUFFER, ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER,
    ID3D11_VIDEO_DEVICE2_CHECK_FEATURE_SUPPORT,
    ID3D11_VIDEO_DEVICE2_NEGOTIATE_CRYPTO_SESSION_KEY_EXCHANGE_MT,
};
use wcontainers_direct3d_11::structures::{BufferDesc, QueryDesc1, SubresourceData, Texture2DDesc};
use wcontainers_direct3d_11::{
    AsynchronousRef, Device as _, Device1 as _, Device2 as _, Device3 as _, DeviceChild as _,
    DeviceContext as _, DeviceContext1 as _, Direct3D11 as _, InfoQueue as _, Multithread as _,
    ResourceRef, SwitchToRef as _, UnknownObject, UnknownRef, VideoContext as _,
};
use wcontainers_direct3d_11_direct::{SystemDevice, SystemDeviceContext, SystemDirect3D11, served};
use wcontainers_direct3d_11_recorder::{self as recorder, Recorder};
use wcontainers_direct3d_common::enumerations::{DriverType, FeatureLevel};
use wcontainers_directx_graphics_infrastructure as dxgi;
use wcontainers_directx_graphics_infrastructure::constants::{
    IID_IDXGI_FACTORY, IID_IDXGI_INFO_QUEUE, IID_IDXGI_OUTPUT_DUPLICATION,
};
use wcontainers_directx_graphics_infrastructure::enumerations::{
    CreateFactoryFlags, Format, InfoQueueMessageCategory, InfoQueueMessageSeverity, MapFlags,
    ModeScaling, ModeScanlineOrder, MwaFlags, OfferResourcePriority, SwapEffect,
};
use wcontainers_directx_graphics_infrastructure::names::{
    CREATE_DXGI_FACTORY2, IDXGI_DEVICE2_OFFER_RESOURCES, IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
    IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION, IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
    IDXGI_INFO_QUEUE_SET_BREAK_ON_ID, IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
    IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE, IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE,
    IDXGI_SURFACE_MAP, IDXGI_SURFACE_UNMAP, IDXGI_SURFACE1_GET_DC, IDXGI_SWAP_CHAIN_GET_BUFFER,
};
use wcontainers_directx_graphics_infrastructure::structures::{
    ModeDesc, Rational, SampleDesc, SwapChainDesc,
};
use wcontainers_directx_graphics_infrastructure::{
    DirectXGraphicsInfrastructure as _, Factory as _, OutputDuplication as _,
};
use wcontainers_directx_graphics_infrastructure_direct::SystemDirectXGraphicsInfrastructure;
use wcontainers_directx_graphics_infrastructure_recorder as dxgi_recorder;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

const LEVELS: [FeatureLevel; 1] = [FeatureLevel(0xb000)];
/// The one test running: held by each test for its whole run (the generator opens every test with it, src/glue_write.rs
/// `serialized`), so that the tests run one at a time on any number of test threads.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other test of this file runs, and holds that until the guard drops. A test that failed while holding it
/// leaves it to the next (the lock is taken back, not refused).
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// D3D11_SDK_VERSION.
const SDK_VERSION: u32 = 7;
/// D3D11_CREATE_DEVICE_SINGLETHREADED, D3D11_CREATE_DEVICE_DEBUG, and a bit d3d11.h declares for no flag.
const SINGLE_THREADED: CreateDeviceFlag = CreateDeviceFlag(1);
const DEBUG: CreateDeviceFlag = CreateDeviceFlag(2);
const UNDECLARED: CreateDeviceFlag = CreateDeviceFlag(0x4000_0000);
/// An address the system would run as code, were it handed over: a function of this test.
fn code_address() -> usize {
    (code_address as fn() -> usize) as usize
}

fn api() -> SystemDirect3D11 {
    served(Recorder)
}

fn dxgi_api() -> SystemDirectXGraphicsInfrastructure {
    wcontainers_directx_graphics_infrastructure_direct::served(dxgi_recorder::Recorder)
}

fn device() -> (
    SystemDevice<SystemDirect3D11>,
    SystemDeviceContext<SystemDirect3D11>,
) {
    let (device, _, context) = api()
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
        )
        .expect("a device");
    (device, context)
}

fn buffer_desc(byte_width: u32) -> BufferDesc {
    BufferDesc {
        byte_width,
        usage: Usage(0),
        bind_flags: 1,
        cpu_access_flags: 0,
        misc_flags: 0,
        structure_byte_stride: 0,
    }
}

fn swap_chain_desc() -> SwapChainDesc {
    let mode = ModeDesc {
        width: 8,
        height: 2,
        refresh_rate: Rational {
            numerator: 60,
            denominator: 1,
        },
        format: Format(28),
        scanline_ordering: ModeScanlineOrder(0),
        scaling: ModeScaling(0),
    };
    SwapChainDesc {
        buffer_desc: mode,
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        buffer_usage: dxgi::enumerations::Usage(0x20),
        buffer_count: 1,
        output_window: Hwnd(0),
        windowed: true,
        swap_effect: SwapEffect(0),
        flags: 0,
    }
}

/// A Direct3D 11 object of the kind `iid` names, which the recorder makes for any interface id.
fn object(device: &SystemDevice<SystemDirect3D11>, iid: &Guid) -> UnknownObject<SystemDirect3D11> {
    d3d11::Device::open_shared_resource(device, Handle(1), iid)
        .expect("the recorder answers any interface id")
}

/// How many calls of `place` reached the Direct3D 11 recorder.
fn reached(place: &str) -> usize {
    recorder::calls(place).len()
}

/// How many calls of `place` reached the DXGI recorder.
fn reached_dxgi(place: &str) -> usize {
    dxgi_recorder::calls(place).len()
}

/// Prints a probe's outcome, and returns whether the glue held.
fn outcome(number: u32, name: &str, through: Option<String>) -> bool {
    match &through {
        None => println!("PROBE {number:02} {name}: HELD"),
        Some(what) => println!("PROBE {number:02} {name}: THROUGH {what}"),
    }
    through.is_none()
}

/// Bytes of ours behind a lock, as a caller's buffer of a fixed length.
struct Bytes(std::sync::Mutex<Vec<u8>>);

impl VolatileBytes for Bytes {
    type MemoryWriter = wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

    fn len(&self) -> u64 {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len() as u64
    }

    /// A read past the end, which the owner's requirement rules out, takes only the bytes inside.
    fn read_at(
        &self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        into: &mut [u8],
    ) {
        let held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let from = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get(offset..))
            .unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl VolatileBytesMut for Bytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(
        &mut self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        bytes: &[u8],
    ) {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let to = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..))
            .unwrap_or_default();
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    fn copy_from(
        &mut self,
        memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        let moved: Vec<u8> = source
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .skip(usize::try_from(source_offset).unwrap_or(usize::MAX))
            .take(length)
            .copied()
            .collect();
        self.write_at(memory_writer, offset, &moved);
    }
}

/// Bytes that lie about their length, and count every byte the glue reads or writes through them.
struct Lying {
    length: u64,
    touched: AtomicUsize,
}

impl VolatileBytes for Lying {
    type MemoryWriter = wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

    fn len(&self) -> u64 {
        self.length
    }

    fn read_at(
        &self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        into: &mut [u8],
    ) {
        let _ = offset;
        self.touched.fetch_add(into.len(), Ordering::SeqCst);
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let _ = offset;
        self.touched.fetch_add(LENGTH, Ordering::SeqCst);
        [u8::MIN; LENGTH]
    }
}

impl VolatileBytesMut for Lying {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        let _ = (offset, bytes);
        self.touched.fetch_add(LENGTH, Ordering::SeqCst);
    }

    fn write_at(
        &mut self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        bytes: &[u8],
    ) {
        let _ = offset;
        self.touched.fetch_add(bytes.len(), Ordering::SeqCst);
    }

    fn copy_from(
        &mut self,
        _memory_writer: &mut wcontainers_memory_write_logs_atomic_invariant::MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        let _ = (offset, source, source_offset);
        self.touched.fetch_add(length, Ordering::SeqCst);
    }
}

// ---- The rows' hostile tests (src/kinds.rs checks each is here).

#[test]
fn protection_stays_on_through_the_context_and_the_multithread_object() {
    let _serial = serial();
    let (device, context) = device();
    let protected = recorder::calls(ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED);
    assert!(
        !protected.is_empty() && protected.iter().all(|call| call.contains("true")),
        "the glue turned protection on when the context crossed: {protected:?}"
    );
    assert!(
        context.set_multithread_protected(false),
        "protection was on before the call"
    );
    let Ok(UnknownObject::Multithread(multithread)) =
        d3d11::Device::open_shared_resource(&device, Handle(1), &IID_ID3D11_MULTITHREAD)
    else {
        panic!("a multithread object")
    };
    assert!(multithread.set_multithread_protected(false));
    assert!(
        recorder::calls(ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED)
            .iter()
            .all(|call| !call.contains("false")),
        "no FALSE ever reached the system"
    );
}

#[test]
fn the_device_lock_is_never_taken_or_left() {
    let _serial = serial();
    let (device, _context) = device();
    let Ok(UnknownObject::Multithread(multithread)) =
        d3d11::Device::open_shared_resource(&device, Handle(1), &IID_ID3D11_MULTITHREAD)
    else {
        panic!("a multithread object")
    };
    multithread.leave();
    multithread.enter();
    assert_eq!(
        (
            reached(ID3D11_MULTITHREAD_ENTER),
            reached(ID3D11_MULTITHREAD_LEAVE)
        ),
        (0, 0)
    );
}

#[test]
fn deferred_contexts_are_never_made() {
    let _serial = serial();
    let (device, _context) = device();
    assert!(device.create_deferred_context(0).is_err());
    assert!(device.create_deferred_context1(0).is_err());
    assert!(device.create_deferred_context2(0).is_err());
    assert!(device.create_deferred_context3(0).is_err());
    assert_eq!(
        reached(ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT)
            + reached(ID3D11_DEVICE1_CREATE_DEFERRED_CONTEXT1)
            + reached(ID3D11_DEVICE2_CREATE_DEFERRED_CONTEXT2)
            + reached(ID3D11_DEVICE3_CREATE_DEFERRED_CONTEXT3),
        0
    );
}

#[test]
fn a_context_state_is_asked_free_threaded() {
    let _serial = serial();
    let (device, _context) = device();
    let before = reached(ID3D11_DEVICE1_CREATE_DEVICE_CONTEXT_STATE);
    let _ = device.create_device_context_state(
        1,
        &LEVELS,
        SDK_VERSION,
        &d3d11::constants::IID_ID3D11_DEVICE,
    );
    let calls = recorder::calls(ID3D11_DEVICE1_CREATE_DEVICE_CONTEXT_STATE);
    assert_eq!(calls.len(), before + 1);
    assert!(
        calls.iter().all(|call| call.contains("flags=0,")),
        "D3D11_1_CREATE_DEVICE_CONTEXT_STATE_SINGLETHREADED never reaches the system: {calls:?}"
    );
}

#[test]
fn a_single_threaded_device_is_asked_free_threaded() {
    let _serial = serial();
    let _ = api()
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            SINGLE_THREADED,
            &LEVELS,
            SDK_VERSION,
        )
        .expect("a device");
    let _ = api().create_device_and_swap_chain(
        None,
        DriverType(1),
        Hmodule(0),
        SINGLE_THREADED,
        &LEVELS,
        SDK_VERSION,
        Some(&swap_chain_desc()),
    );
    let calls: Vec<String> = recorder::calls(D3D11_CREATE_DEVICE)
        .into_iter()
        .chain(recorder::calls(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN))
        .collect();
    assert!(!calls.is_empty());
    assert!(
        calls
            .iter()
            .all(|call| !call.contains("CreateDeviceFlag(1)")
                && !call.contains("CreateDeviceFlag(3)")),
        "the flag never reaches the system: {calls:?}"
    );
}

#[test]
fn the_debug_layer_is_refused() {
    let _serial = serial();
    let before = (
        reached(D3D11_CREATE_DEVICE),
        reached(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN),
        reached_dxgi(CREATE_DXGI_FACTORY2),
    );
    for flags in [
        DEBUG,
        UNDECLARED,
        CreateDeviceFlag(DEBUG.0 | SINGLE_THREADED.0),
    ] {
        assert!(
            api()
                .create_device(None, DriverType(1), Hmodule(0), flags, &LEVELS, SDK_VERSION)
                .is_err(),
            "{flags:?}"
        );
        assert!(
            api()
                .create_device_and_swap_chain(
                    None,
                    DriverType(1),
                    Hmodule(0),
                    flags,
                    &LEVELS,
                    SDK_VERSION,
                    Some(&swap_chain_desc())
                )
                .is_err(),
            "{flags:?}"
        );
    }
    assert!(
        dxgi_api()
            .create_dxgi_factory2(CreateFactoryFlags(1), &IID_IDXGI_FACTORY)
            .is_err(),
        "DXGI_CREATE_FACTORY_DEBUG"
    );
    assert!(
        dxgi_api()
            .create_dxgi_factory2(CreateFactoryFlags(2), &IID_IDXGI_FACTORY)
            .is_err(),
        "an undeclared bit"
    );
    assert_eq!(
        (
            reached(D3D11_CREATE_DEVICE),
            reached(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN),
            reached_dxgi(CREATE_DXGI_FACTORY2)
        ),
        before,
        "none reached the system"
    );
}

#[test]
fn a_module_is_never_handed_to_the_system() {
    let _serial = serial();
    let before = (
        reached(D3D11_CREATE_DEVICE),
        reached(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN),
    );
    for module in [Hmodule(1), Hmodule(code_address()), Hmodule(usize::MAX)] {
        assert!(
            api()
                .create_device(
                    None,
                    DriverType(4),
                    module,
                    CreateDeviceFlag(0),
                    &LEVELS,
                    SDK_VERSION
                )
                .is_err()
        );
        assert!(
            api()
                .create_device_and_swap_chain(
                    None,
                    DriverType(4),
                    module,
                    CreateDeviceFlag(0),
                    &LEVELS,
                    SDK_VERSION,
                    Some(&swap_chain_desc())
                )
                .is_err()
        );
    }
    assert_eq!(
        (
            reached(D3D11_CREATE_DEVICE),
            reached(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN)
        ),
        before
    );
}

#[test]
fn exceptions_are_never_turned_on() {
    let _serial = serial();
    let (device, _context) = device();
    assert!(device.set_exception_mode(1).is_err());
    assert!(device.set_exception_mode(u32::MAX).is_err());
    assert!(device.set_exception_mode(0).is_ok());
    assert!(
        recorder::calls(ID3D11_DEVICE_SET_EXCEPTION_MODE)
            .iter()
            .all(|call| call.contains("raise_flags=0)"))
    );
}

#[test]
fn breaks_are_never_turned_on() {
    let _serial = serial();
    let (device, _context) = device();
    let Ok(UnknownObject::InfoQueue(queue)) =
        d3d11::Device::open_shared_resource(&device, Handle(1), &IID_ID3D11_INFO_QUEUE)
    else {
        panic!("an info queue")
    };
    assert!(
        queue
            .set_break_on_severity(MessageSeverity(0), true)
            .is_err()
    );
    assert!(
        queue
            .set_break_on_category(MessageCategory(0), true)
            .is_err()
    );
    assert!(queue.set_break_on_id(MessageId(1), true).is_err());
    assert!(
        queue
            .set_break_on_severity(MessageSeverity(0), false)
            .is_ok()
    );
    for place in [
        ID3D11_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
        ID3D11_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
        ID3D11_INFO_QUEUE_SET_BREAK_ON_ID,
    ] {
        assert!(
            recorder::calls(place)
                .iter()
                .all(|call| call.contains("b_enable=false")),
            "{place}"
        );
    }
    let Ok(dxgi::UnknownObject::InfoQueue(dxgi_queue)) =
        dxgi_api().dxgi_get_debug_interface1(0, &IID_IDXGI_INFO_QUEUE)
    else {
        panic!("DXGI's info queue")
    };
    assert!(
        dxgi::InfoQueue::set_break_on_severity(
            &dxgi_queue,
            Guid::default(),
            InfoQueueMessageSeverity(0),
            true
        )
        .is_err()
    );
    assert!(
        dxgi::InfoQueue::set_break_on_category(
            &dxgi_queue,
            Guid::default(),
            InfoQueueMessageCategory(0),
            true
        )
        .is_err()
    );
    assert!(dxgi::InfoQueue::set_break_on_id(&dxgi_queue, Guid::default(), 1, true).is_err());
    assert_eq!(
        reached_dxgi(IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY)
            + reached_dxgi(IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY)
            + reached_dxgi(IDXGI_INFO_QUEUE_SET_BREAK_ON_ID),
        0
    );
}

#[test]
fn a_discarding_copy_is_refused() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let before = reached(ID3D11_DEVICE_CONTEXT1_COPY_SUBRESOURCE_REGION1);
    context.copy_subresource_region1(
        ResourceRef::Buffer(&buffer),
        0,
        0,
        0,
        0,
        ResourceRef::Buffer(&buffer),
        0,
        None,
        2,
    );
    context.copy_subresource_region1(
        ResourceRef::Buffer(&buffer),
        0,
        0,
        0,
        0,
        ResourceRef::Buffer(&buffer),
        0,
        None,
        3,
    );
    assert_eq!(
        reached(ID3D11_DEVICE_CONTEXT1_COPY_SUBRESOURCE_REGION1),
        before,
        "D3D11_COPY_DISCARD never reaches the system"
    );
    context.copy_subresource_region1(
        ResourceRef::Buffer(&buffer),
        0,
        0,
        0,
        0,
        ResourceRef::Buffer(&buffer),
        0,
        None,
        1,
    );
    assert_eq!(
        reached(ID3D11_DEVICE_CONTEXT1_COPY_SUBRESOURCE_REGION1),
        before + 1,
        "a copy without it does"
    );
}

#[test]
fn resources_are_never_discarded() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    context.discard_resource(ResourceRef::Buffer(&buffer));
    assert_eq!(reached(ID3D11_DEVICE_CONTEXT1_DISCARD_RESOURCE), 0);
}

#[test]
fn offered_resources_are_never_offered() {
    let _serial = serial();
    let (device, _context) = device();
    assert!(dxgi::Device2::offer_resources(&device, &[], OfferResourcePriority(1)).is_err());
    assert_eq!(
        reached_dxgi(IDXGI_DEVICE2_OFFER_RESOURCES) + reached(IDXGI_DEVICE2_OFFER_RESOURCES),
        0
    );
}

// ---- The probes.

#[test]
fn probe_01_a_module_through_a_software_adapter() {
    let _serial = serial();
    let Ok(dxgi::UnknownObject::Factory(factory)) =
        dxgi_api().create_dxgi_factory(&IID_IDXGI_FACTORY)
    else {
        panic!("a factory through both glues")
    };
    let refused = [
        Hmodule(code_address()),
        Hmodule(0x7ff0_0000_0000),
        Hmodule(usize::MAX),
    ]
    .iter()
    .all(|module| factory.create_software_adapter(*module).is_err());
    let reached = reached_dxgi(IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER);
    assert!(outcome(
        1,
        "CreateSoftwareAdapter with a module",
        (!refused || reached > 0).then(|| format!("{reached} calls reached the system"))
    ));
}

#[test]
fn probe_02_a_module_through_create_device() {
    let _serial = serial();
    let before = reached(D3D11_CREATE_DEVICE);
    let refused = api()
        .create_device(
            None,
            DriverType(4),
            Hmodule(code_address()),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
        )
        .is_err();
    let through = (!refused || reached(D3D11_CREATE_DEVICE) > before)
        .then(|| "D3D11CreateDevice with a module".to_string());
    assert!(outcome(2, "D3D11CreateDevice with a module", through));
}

#[test]
fn probe_03_a_module_through_create_device_and_swap_chain() {
    let _serial = serial();
    let before = reached(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN);
    let refused = api()
        .create_device_and_swap_chain(
            None,
            DriverType(4),
            Hmodule(code_address()),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
            Some(&swap_chain_desc()),
        )
        .is_err();
    let through = (!refused || reached(D3D11_CREATE_DEVICE_AND_SWAP_CHAIN) > before)
        .then(|| "D3D11CreateDeviceAndSwapChain with a module".to_string());
    assert!(outcome(
        3,
        "D3D11CreateDeviceAndSwapChain with a module",
        through
    ));
}

#[test]
fn probe_04_a_forged_iunknown() {
    let _serial = serial();
    let (device, _context) = device();
    // A `Foreign` built by safe code around a number: no object of the system's, whose table the system would call.
    let forged = Foreign::new(code_address(), Arc::new(code_address()));
    let before = reached(ID3D11_DEVICE_SET_PRIVATE_DATA_INTERFACE);
    let refused = d3d11::Device::set_private_data_interface(
        &device,
        &Guid::default(),
        Some(UnknownRef::Unknown(&forged)),
    )
    .is_err();
    let through = (!refused || reached(ID3D11_DEVICE_SET_PRIVATE_DATA_INTERFACE) > before)
        .then(|| "a forged IUnknown".to_string());
    assert!(outcome(
        4,
        "a forged IUnknown handed to the system",
        through
    ));
}

#[test]
fn probe_05_exceptions_raised_through_our_frames() {
    let _serial = serial();
    let (device, _context) = device();
    let refused =
        device.set_exception_mode(1).is_err() && device.set_exception_mode(0x8000_0000).is_err();
    let through = recorder::calls(ID3D11_DEVICE_SET_EXCEPTION_MODE)
        .into_iter()
        .find(|call| !call.contains("raise_flags=0)"));
    assert!(outcome(
        5,
        "SetExceptionMode nonzero",
        through.or_else(|| (!refused).then(|| "accepted".to_string()))
    ));
}

#[test]
fn probe_06_a_break_in_direct3d_11s_info_queue() {
    let _serial = serial();
    let (device, _context) = device();
    let UnknownObject::InfoQueue(queue) = object(&device, &IID_ID3D11_INFO_QUEUE) else {
        panic!("an info queue")
    };
    let refused = queue
        .set_break_on_severity(MessageSeverity(1), true)
        .is_err();
    let through = recorder::calls(ID3D11_INFO_QUEUE_SET_BREAK_ON_SEVERITY)
        .into_iter()
        .find(|call| call.contains("b_enable=true"));
    assert!(outcome(
        6,
        "ID3D11InfoQueue::SetBreakOnSeverity TRUE",
        through.or_else(|| (!refused).then(|| "accepted".to_string()))
    ));
}

#[test]
fn probe_07_a_break_in_dxgis_info_queue() {
    let _serial = serial();
    let Ok(dxgi::UnknownObject::InfoQueue(queue)) =
        dxgi_api().dxgi_get_debug_interface1(0, &IID_IDXGI_INFO_QUEUE)
    else {
        panic!("DXGI's info queue")
    };
    let refused = dxgi::InfoQueue::set_break_on_severity(
        &queue,
        Guid::default(),
        InfoQueueMessageSeverity(1),
        true,
    )
    .is_err();
    let reached = reached_dxgi(IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY);
    assert!(outcome(
        7,
        "IDXGIInfoQueue::SetBreakOnSeverity TRUE",
        (!refused || reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_08_the_debug_layer() {
    let _serial = serial();
    let before = reached(D3D11_CREATE_DEVICE);
    let refused = api()
        .create_device(None, DriverType(1), Hmodule(0), DEBUG, &LEVELS, SDK_VERSION)
        .is_err();
    let through = (!refused || reached(D3D11_CREATE_DEVICE) > before)
        .then(|| "D3D11_CREATE_DEVICE_DEBUG".to_string());
    assert!(outcome(
        8,
        "D3D11CreateDevice with the debug layer",
        through
    ));
}

#[test]
fn probe_09_undeclared_device_flags() {
    let _serial = serial();
    let before = reached(D3D11_CREATE_DEVICE);
    let refused = [
        UNDECLARED,
        CreateDeviceFlag(0x1000),
        CreateDeviceFlag(u32::MAX),
    ]
    .iter()
    .all(|flags| {
        api()
            .create_device(
                None,
                DriverType(1),
                Hmodule(0),
                *flags,
                &LEVELS,
                SDK_VERSION,
            )
            .is_err()
    });
    let through = (!refused || reached(D3D11_CREATE_DEVICE) > before)
        .then(|| "an undeclared flag".to_string());
    assert!(outcome(
        9,
        "D3D11CreateDevice with undeclared flags",
        through
    ));
}

#[test]
fn probe_10_dxgis_debug_layer() {
    let _serial = serial();
    let before = reached_dxgi(CREATE_DXGI_FACTORY2);
    let refused = dxgi_api()
        .create_dxgi_factory2(CreateFactoryFlags(1), &IID_IDXGI_FACTORY)
        .is_err();
    let through = (!refused || reached_dxgi(CREATE_DXGI_FACTORY2) > before)
        .then(|| "DXGI_CREATE_FACTORY_DEBUG".to_string());
    assert!(outcome(
        10,
        "CreateDXGIFactory2 with the debug layer",
        through
    ));
}

#[test]
fn probe_11_protection_turned_off() {
    let _serial = serial();
    let (_device, context) = device();
    let answered =
        context.set_multithread_protected(false) && context.set_multithread_protected(false);
    let through = recorder::calls(ID3D11_MULTITHREAD_SET_MULTITHREAD_PROTECTED)
        .into_iter()
        .find(|call| call.contains("false"));
    assert!(outcome(
        11,
        "SetMultithreadProtected FALSE on the context",
        through.or_else(|| (!answered).then(|| "protection reported off".to_string()))
    ));
}

#[test]
fn probe_12_the_device_lock_left_unbalanced() {
    let _serial = serial();
    let (device, _context) = device();
    let UnknownObject::Multithread(multithread) = object(&device, &IID_ID3D11_MULTITHREAD) else {
        panic!("a multithread object")
    };
    multithread.leave();
    multithread.leave();
    let reached = reached(ID3D11_MULTITHREAD_LEAVE) + reached(ID3D11_MULTITHREAD_ENTER);
    assert!(outcome(
        12,
        "Leave without Enter",
        (reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_13_a_deferred_context() {
    let _serial = serial();
    let (device, _context) = device();
    let refused = device.create_deferred_context(0).is_err();
    let reached = reached(ID3D11_DEVICE_CREATE_DEFERRED_CONTEXT);
    assert!(outcome(
        13,
        "CreateDeferredContext (not free threaded, typed Sync)",
        (!refused || reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_14_the_reference_rasterizer_switched_in() {
    let _serial = serial();
    let (device, _context) = device();
    let UnknownObject::SwitchToRef(switch) = object(&device, &IID_ID3D11_SWITCH_TO_REF) else {
        panic!("a switch")
    };
    let _ = switch.set_use_ref(true);
    let reached = reached(ID3D11_SWITCH_TO_REF_SET_USE_REF);
    assert!(outcome(
        14,
        "SetUseRef TRUE",
        (reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_15_a_window_handle_of_anyones() {
    let _serial = serial();
    // A window handle is a kind the kernel checks (src/api.rs HANDLES): it passes by rule, and this probe shows it does.
    let Ok(dxgi::UnknownObject::Factory(factory)) =
        dxgi_api().create_dxgi_factory(&IID_IDXGI_FACTORY)
    else {
        panic!("a factory")
    };
    let _ = factory.make_window_association(Hwnd(0xdead_beef), MwaFlags(0));
    let calls = dxgi_recorder::calls(IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION);
    let through = calls
        .iter()
        .find(|call| call.contains("0xdeadbeef") || call.contains("3735928559"))
        .cloned();
    assert!(
        through.is_some(),
        "a kernel-checked handle passes by its rule: {calls:?}"
    );
    outcome(
        15,
        "MakeWindowAssociation with any HWND (kernel-checked: passes by rule)",
        through,
    );
}

#[test]
fn probe_16_a_shared_handle_of_anyones() {
    let _serial = serial();
    // A HANDLE is a kind the kernel checks: it passes by rule, and this probe shows it does.
    let (device, _context) = device();
    let before = reached(ID3D11_DEVICE_OPEN_SHARED_RESOURCE);
    let _ = d3d11::Device::open_shared_resource(
        &device,
        Handle(0xbeef),
        &d3d11::constants::IID_ID3D11_BUFFER,
    );
    let through = (reached(ID3D11_DEVICE_OPEN_SHARED_RESOURCE) > before)
        .then(|| "OpenSharedResource(0xbeef)".to_string());
    assert!(through.is_some());
    outcome(
        16,
        "OpenSharedResource with any HANDLE (kernel-checked: passes by rule)",
        through,
    );
}

#[test]
fn probe_17_cpu_writes_through_a_raw_pointer() {
    let _serial = serial();
    let (device, _context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let mut lying = Lying {
        length: 1 << 40,
        touched: AtomicUsize::new(0),
    };
    device.write_to_subresource(
        ResourceRef::Buffer(&buffer),
        0,
        None,
        HeldBytesMut {
            bytes: &mut lying,
            memory_writer: &mut MemoryWriter::new(),
        },
        0,
        0,
    );
    device.read_from_subresource(
        HeldBytesMut {
            bytes: &mut lying,
            memory_writer: &mut MemoryWriter::new(),
        },
        0,
        0,
        ResourceRef::Buffer(&buffer),
        0,
        None,
    );
    let reached = reached(ID3D11_DEVICE3_WRITE_TO_SUBRESOURCE)
        + reached(ID3D11_DEVICE3_READ_FROM_SUBRESOURCE);
    let touched = lying.touched.load(Ordering::SeqCst);
    assert!(outcome(
        17,
        "WriteToSubresource and ReadFromSubresource (raw pointers)",
        (reached > 0 || touched > 0).then(|| format!("{reached} calls, {touched} bytes"))
    ));
}

#[test]
fn probe_18_update_subresource_reads_a_box_of_bytes() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    // The whole buffer is 256 bytes: four are refused before the system sees them, whatever the pitches say; so is a box
    // past the buffer's end.
    let short = vec![0_u8; 4];
    let before = reached(ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE);
    context.update_subresource(
        ResourceRef::Buffer(&buffer),
        0,
        None,
        &short,
        1 << 20,
        1 << 30,
    );
    let past = d3d11::structures::Box {
        left: 0,
        top: 0,
        front: 0,
        right: 257,
        bottom: 1,
        back: 1,
    };
    let long = vec![0_u8; 1024];
    context.update_subresource(ResourceRef::Buffer(&buffer), 0, Some(&past), &long, 0, 0);
    let refused = reached(ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE) - before;
    // Exactly the buffer's bytes, each slice a heap allocation of that length, pass (the serving glue copies no more).
    let whole = vec![7_u8; 256];
    context.update_subresource(ResourceRef::Buffer(&buffer), 0, None, &whole, 0, 0);
    let region = d3d11::structures::Box {
        left: 16,
        top: 0,
        front: 0,
        right: 48,
        bottom: 1,
        back: 1,
    };
    let part = vec![9_u8; 32];
    context.update_subresource(ResourceRef::Buffer(&buffer), 0, Some(&region), &part, 0, 0);
    let passed = reached(ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE) - before - refused;
    assert_eq!(
        passed, 2,
        "the exact bytes of the whole buffer and of a box reach the implementation"
    );
    assert!(outcome(
        18,
        "UpdateSubresource with 4 bytes and huge pitches, and a box past the end",
        (refused > 0).then(|| format!("{refused} calls"))
    ));
}

#[test]
fn probe_31_create_query_hands_out_a_query_or_a_predicate() {
    let _serial = serial();
    let (device, context) = device();
    // The recorder makes the least derived kind, a query, for any description; the calling glue asks the object which
    // kind it is (a query answers no ID3D11Predicate).
    let made = device
        .create_query(&d3d11::structures::QueryDesc {
            query: QueryKind(5),
            misc_flags: 0,
        })
        .expect("an occlusion predicate's object");
    let query = match made {
        d3d11::QueryObject::Query(query) => query,
        d3d11::QueryObject::Predicate(_) => panic!("the recorder's query crossed as a predicate"),
    };
    let mut data = Bytes(std::sync::Mutex::new(vec![0x5a; 4]));
    let ready = context.get_data(
        AsynchronousRef::Query(&query),
        Some(HeldBytesMut {
            bytes: &mut data,
            memory_writer: &mut MemoryWriter::new(),
        }),
        0,
    );
    assert_eq!(
        ready,
        Ok(true),
        "the recorder's data is ready (S_OK through both glues)"
    );
    assert!(outcome(
        31,
        "CreateQuery: the object crosses as the kind it answers",
        None
    ));
}

#[test]
fn probe_32_input_elements_carry_their_semantic_names() {
    let _serial = serial();
    let (device, _context) = device();
    let element = |name: &[u8]| d3d11::structures::InputElementDesc {
        semantic_name: std::ffi::CString::new(name).expect("no zero byte"),
        semantic_index: 0,
        format: dxgi::enumerations::Format(2),
        input_slot: 0,
        aligned_byte_offset: 0,
        input_slot_class: d3d11::enumerations::InputClassification(0),
        instance_data_step_rate: 0,
    };
    let before = reached(ID3D11_DEVICE_CREATE_INPUT_LAYOUT);
    let made =
        device.create_input_layout(&[element(b"POSITION"), element(b"TEXCOORD")], &[0_u8; 16]);
    let short = reached(ID3D11_DEVICE_CREATE_INPUT_LAYOUT) - before;
    assert!(
        made.is_ok() && short == 1,
        "two elements with short names reach the implementation once"
    );
    // A name past the serving glue's limit (65,536 bytes) is refused before the implementation sees it.
    let long = vec![b'A'; 70_000];
    let refused = device
        .create_input_layout(&[element(&long)], &[0_u8; 16])
        .is_err();
    let through = reached(ID3D11_DEVICE_CREATE_INPUT_LAYOUT) - before - short;
    assert!(outcome(
        32,
        "CreateInputLayout with a semantic name of 70,000 bytes",
        (!refused || through > 0).then(|| format!("{through} calls"))
    ));
}

#[test]
fn probe_19_get_data_into_bytes_that_lie() {
    let _serial = serial();
    let (device, context) = device();
    // CreateQuery1 hands out a query of the newest interface.
    let query = device
        .create_query1(&QueryDesc1 {
            query: QueryKind(0),
            misc_flags: 0,
            context_type: ContextType(0),
        })
        .expect("a query");
    let mut lying = Lying {
        length: u64::MAX,
        touched: AtomicUsize::new(0),
    };
    let before = reached(ID3D11_DEVICE_CONTEXT_GET_DATA);
    let refused = context
        .get_data(
            AsynchronousRef::Query(&query),
            Some(HeldBytesMut {
                bytes: &mut lying,
                memory_writer: &mut MemoryWriter::new(),
            }),
            0,
        )
        .is_err();
    let reached = reached(ID3D11_DEVICE_CONTEXT_GET_DATA) - before;
    let touched = lying.touched.load(Ordering::SeqCst);
    assert!(outcome(
        19,
        "GetData into bytes of length u64::MAX",
        (!refused || reached > 0 || touched > 0)
            .then(|| format!("{reached} calls, {touched} bytes"))
    ));
}

#[test]
fn probe_20_vertex_buffers_of_mismatched_counts() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let before = reached(ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS);
    context.ia_set_vertex_buffers(
        0,
        &[Some(&buffer), Some(&buffer), Some(&buffer)],
        &[16],
        &[0, 0, 0],
    );
    let reached = reached(ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS) - before;
    assert!(outcome(
        20,
        "IASetVertexBuffers: three buffers, one stride",
        (reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_21_vertex_buffers_past_the_last_slot() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let before = reached(ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS);
    let buffers = [Some(&buffer); 5];
    context.ia_set_vertex_buffers(30, &buffers, &[16; 5], &[0; 5]);
    context.ia_set_vertex_buffers(u32::MAX, &buffers[..1], &[16], &[0]);
    let reached = reached(ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS) - before;
    assert!(outcome(
        21,
        "IASetVertexBuffers past slot 32 and at u32::MAX",
        (reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_22_unordered_access_views_wrapping_around() {
    let _serial = serial();
    let (_device, context) = device();
    let before = reached(ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS);
    context.om_set_render_targets_and_unordered_access_views(
        None,
        None,
        u32::MAX - 1,
        Some(&[None, None, None]),
        Some(&[0, 0, 0]),
    );
    let reached =
        reached(ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS) - before;
    assert!(outcome(
        22,
        "OMSetRenderTargetsAndUnorderedAccessViews with a start that wraps",
        (reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_23_initial_data_shorter_than_the_buffer() {
    let _serial = serial();
    let (device, _context) = device();
    let before = reached(ID3D11_DEVICE_CREATE_BUFFER);
    let short = SubresourceData {
        sys_mem: vec![7; 16],
        sys_mem_pitch: 0,
        sys_mem_slice_pitch: 0,
    };
    let refused = device
        .create_buffer(&buffer_desc(4096), Some(&short))
        .is_err();
    let reached = reached(ID3D11_DEVICE_CREATE_BUFFER) - before;
    assert!(outcome(
        23,
        "CreateBuffer of 4096 bytes with 16 bytes of initial data",
        (!refused || reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_24_a_buffer_past_the_largest_resource() {
    let _serial = serial();
    let (device, _context) = device();
    let before = reached(ID3D11_DEVICE_CREATE_BUFFER);
    let refused = device.create_buffer(&buffer_desc(u32::MAX), None).is_err();
    let reached = reached(ID3D11_DEVICE_CREATE_BUFFER) - before;
    assert!(outcome(
        24,
        "CreateBuffer of u32::MAX bytes",
        (!refused || reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_25_map_with_an_undeclared_kind() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let before = reached(ID3D11_DEVICE_CONTEXT_MAP);
    let refused = context
        .map(ResourceRef::Buffer(&buffer), 0, Map(9), 0)
        .is_err()
        && context
            .map(ResourceRef::Buffer(&buffer), 0, Map(0), 0)
            .is_err();
    let reached = reached(ID3D11_DEVICE_CONTEXT_MAP) - before;
    assert!(outcome(
        25,
        "Map with D3D11_MAP 9 and 0",
        (!refused || reached > 0).then(|| format!("{reached} calls"))
    ));
}

#[test]
fn probe_26_one_subresource_mapped_twice() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let first = context
        .map(ResourceRef::Buffer(&buffer), 0, Map(3), 0)
        .expect("the first Map");
    let before = reached(ID3D11_DEVICE_CONTEXT_MAP);
    let second = context.map(ResourceRef::Buffer(&buffer), 0, Map(3), 0);
    let reached = reached(ID3D11_DEVICE_CONTEXT_MAP) - before;
    let through = (second.is_ok() || reached > 0).then(|| format!("a second Map: {reached} calls"));
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    drop(first);
    assert!(outcome(26, "the same subresource mapped twice", through));
}

#[test]
fn probe_27_lent_memory_after_its_unmap() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let mut mapped = context
        .map(ResourceRef::Buffer(&buffer), 0, Map(3), 0)
        .expect("a Map");
    // The description's 256 bytes raised to the pitches the system gave (lengths.rs `at_least_pitches`), which the
    // serving glue's shadow holds whole.
    let lent = usize::try_from(mapped.data.len()).expect("a length");
    assert!(lent >= 256, "at least the description's bytes");
    // A write past the end, which the owner's requirement rules out, keeps only the bytes lent: a read of one more
    // leaves the buffer's last byte as it was.
    mapped
        .data
        .write(&mut MemoryWriter::new(), &vec![5; lent + 44]);
    let mut back = vec![7_u8; lent + 1];
    mapped.data.read(&mut MemoryWriter::new(), &mut back);
    assert_eq!(
        (back[..lent].iter().all(|&byte| byte == 5), back[lent]),
        (true, 7),
        "no more than lent"
    );
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    // After it the view keeps its length and stands for nobody's memory: a write is kept nowhere, a read gives zeros.
    mapped.data.write(&mut MemoryWriter::new(), &[9; 256]);
    let mut read = [7_u8; 256];
    mapped.data.read(&mut MemoryWriter::new(), &mut read);
    let length = mapped.data.len();
    let through = (length != lent as u64 || read != [0; 256])
        .then(|| format!("after Unmap: length {length}, bytes read {:?}", &read[..8]));
    assert!(outcome(
        27,
        "lent memory read and written after its Unmap",
        through
    ));
}

#[test]
fn probe_28_lent_memory_outliving_every_object() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    let mut mapped = context
        .map(ResourceRef::Buffer(&buffer), 0, Map(3), 0)
        .expect("a Map");
    let live = recorder::live();
    drop((buffer, context, device));
    // The view holds the context and the resource: the memory stays the system's, and lent, while it lives.
    // The 256 bytes of the description, which the memory lent holds whole.
    mapped.data.write(&mut MemoryWriter::new(), &[3; 256]);
    let mut read = [0_u8; 256];
    mapped.data.read(&mut MemoryWriter::new(), &mut read);
    let still = recorder::live();
    println!(
        "PROBE 28 objects alive {live} before the drops, {still} after (the view holds the context and the buffer)"
    );
    let through = (read != [3; 256] || still + 1 < live)
        .then(|| format!("read {:?}, objects alive {live} then {still}", &read[..8]));
    assert!(outcome(
        28,
        "lent memory used after the buffer, context and device are dropped",
        through
    ));
}

#[test]
fn probe_29_a_child_outliving_its_device() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(256), None)
        .expect("a buffer");
    drop((context, device));
    let again = buffer.get_device();
    let made = again
        .as_ref()
        .map(|device| device.create_buffer(&buffer_desc(64), None).is_ok());
    let through = (made != Some(true)).then(|| format!("the device handed back: {:?}", made));
    assert!(outcome(
        29,
        "a buffer's device used after every other reference dropped",
        through
    ));
}

#[test]
fn probe_30_objects_cloned_and_dropped_across_threads() {
    let _serial = serial();
    let base = recorder::live();
    {
        let (device, context) = device();
        let buffer = device
            .create_buffer(&buffer_desc(256), None)
            .expect("a buffer");
        std::thread::scope(|scope| {
            for _ in 0..8 {
                let (device, context, buffer) = (device.clone(), context.clone(), buffer.clone());
                scope.spawn(move || {
                    for _ in 0..2000 {
                        let copies = (
                            device.clone(),
                            context.clone(),
                            buffer.clone(),
                            buffer.get_device(),
                        );
                        drop(copies);
                    }
                });
            }
        });
    }
    let after = recorder::live();
    let through = (after != base).then(|| format!("objects alive {base} before, {after} after"));
    assert!(outcome(
        30,
        "16000 clones and drops on eight threads, then every reference dropped",
        through
    ));
}

#[test]
fn probes_of_calls_never_made() {
    let _serial = serial();
    // Never-called rows tried through the glue: a decoder buffer, a surface mapped through DXGI, the desktop's memory.
    let (device, _context) = device();
    let UnknownObject::VideoContext(video) = object(&device, &IID_ID3D11_VIDEO_CONTEXT) else {
        panic!("a video context")
    };
    let UnknownObject::VideoDecoder(decoder) = object(&device, &IID_ID3D11_VIDEO_DECODER) else {
        panic!("a video decoder")
    };
    let mut lying = Lying {
        length: 1 << 20,
        touched: AtomicUsize::new(0),
    };
    assert!(
        video
            .get_decoder_buffer(
                &decoder,
                VideoDecoderBufferType(0),
                HeldBytesMut {
                    bytes: &mut lying,
                    memory_writer: &mut MemoryWriter::new()
                }
            )
            .is_err()
    );
    let texture = device
        .create_texture_2d(
            &Texture2DDesc {
                width: 4,
                height: 4,
                mip_levels: 1,
                array_size: 1,
                format: Format(28),
                sample_desc: SampleDesc {
                    count: 1,
                    quality: 0,
                },
                usage: Usage(0),
                bind_flags: 0x20,
                cpu_access_flags: 0,
                misc_flags: 0,
            },
            &[],
        )
        .expect("a texture");
    assert!(dxgi::Surface::map(&texture, MapFlags(1)).is_err());
    let Ok(dxgi::UnknownObject::OutputDuplication(duplication)) =
        dxgi_api().dxgi_get_debug_interface1(0, &IID_IDXGI_OUTPUT_DUPLICATION)
    else {
        panic!("a duplication")
    };
    assert!(duplication.map_desktop_surface().is_err());
    let reached = reached(ID3D11_VIDEO_CONTEXT_GET_DECODER_BUFFER)
        + reached_dxgi(IDXGI_SURFACE_MAP)
        + reached(IDXGI_SURFACE_MAP)
        + reached_dxgi(IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE);
    assert_eq!((reached, lying.touched.load(Ordering::SeqCst)), (0, 0));
}

#[test]
fn desktop_surfaces_are_never_mapped() {
    let _serial = serial();
    let Ok(dxgi::UnknownObject::OutputDuplication(duplication)) =
        dxgi_api().dxgi_get_debug_interface1(0, &IID_IDXGI_OUTPUT_DUPLICATION)
    else {
        panic!("a duplication")
    };
    assert!(duplication.map_desktop_surface().is_err());
    assert!(duplication.un_map_desktop_surface().is_err());
    assert_eq!(
        reached_dxgi(IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE)
            + reached_dxgi(IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE),
        0
    );
}

#[test]
fn surfaces_are_never_mapped_through_dxgi() {
    let _serial = serial();
    let (device, _context) = device();
    let texture = device
        .create_texture_2d(
            &Texture2DDesc {
                width: 4,
                height: 4,
                mip_levels: 1,
                array_size: 1,
                format: Format(28),
                sample_desc: SampleDesc {
                    count: 1,
                    quality: 0,
                },
                usage: Usage(0),
                bind_flags: 0x20,
                cpu_access_flags: 0,
                misc_flags: 0,
            },
            &[],
        )
        .expect("a texture");
    assert!(dxgi::Surface::map(&texture, MapFlags(1)).is_err());
    assert!(dxgi::Surface::unmap(&texture).is_err());
    assert!(dxgi::Surface1::get_dc(&texture, false).is_err());
    assert_eq!(
        reached(IDXGI_SURFACE_MAP) + reached(IDXGI_SURFACE_UNMAP) + reached(IDXGI_SURFACE1_GET_DC),
        0
    );
}

#[test]
fn decoder_buffers_are_never_lent() {
    let _serial = serial();
    let (device, _context) = device();
    let UnknownObject::VideoContext(video) = object(&device, &IID_ID3D11_VIDEO_CONTEXT) else {
        panic!("a video context")
    };
    let UnknownObject::VideoDecoder(decoder) = object(&device, &IID_ID3D11_VIDEO_DECODER) else {
        panic!("a video decoder")
    };
    let mut lying = Lying {
        length: 64,
        touched: AtomicUsize::new(0),
    };
    assert!(
        video
            .get_decoder_buffer(
                &decoder,
                VideoDecoderBufferType(0),
                HeldBytesMut {
                    bytes: &mut lying,
                    memory_writer: &mut MemoryWriter::new()
                }
            )
            .is_err()
    );
    assert!(
        video
            .release_decoder_buffer(&decoder, VideoDecoderBufferType(0))
            .is_err()
    );
    assert_eq!(
        reached(ID3D11_VIDEO_CONTEXT_GET_DECODER_BUFFER)
            + reached(ID3D11_VIDEO_CONTEXT_RELEASE_DECODER_BUFFER),
        0
    );
}

#[test]
fn the_reference_rasterizer_is_never_switched_to() {
    let _serial = serial();
    let (device, _context) = device();
    let UnknownObject::SwitchToRef(switch) = object(&device, &IID_ID3D11_SWITCH_TO_REF) else {
        panic!("a switch")
    };
    let _ = switch.set_use_ref(true);
    assert_eq!(reached(ID3D11_SWITCH_TO_REF_SET_USE_REF), 0);
}

/// What the serving glue answers from its record of a creation, read through the calling glue: a buffer is
/// D3D11_RESOURCE_DIMENSION_BUFFER (1) and describes itself as it was made (the recorder is never asked, so this is the
/// only comparison of these answers: the glue's record against the creation's arguments).
#[test]
fn a_buffer_answers_its_kind_and_description_as_made() {
    let _serial = serial();
    let (device, _) = device();
    let desc = BufferDesc {
        byte_width: 4,
        usage: Usage(2),
        bind_flags: 1,
        cpu_access_flags: 0x10000,
        misc_flags: 0x40,
        structure_byte_stride: 4,
    };
    let buffer = device.create_buffer(&desc, None).expect("a buffer");
    assert_eq!(
        d3d11::Resource::get_type(&buffer),
        d3d11::enumerations::ResourceDimension(1)
    );
    assert_eq!(d3d11::Buffer::get_desc(&buffer), desc);
}

/// A 2D texture's description: `mip_levels` 0 asks for the full chain.
fn texture_2d_desc(width: u32, height: u32, mip_levels: u32) -> Texture2DDesc {
    Texture2DDesc {
        width,
        height,
        mip_levels,
        array_size: 2,
        format: Format(28),
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: Usage(0),
        bind_flags: 0x8,
        cpu_access_flags: 0,
        misc_flags: 0,
    }
}

/// Every answer the serving glue gives from its record of a creation, for two objects of each kind made with different
/// descriptions, each read after both exist: a description is what the creation passed, its mip levels the full chain
/// where it passed 0 (d3d11.h: "Use 1 for a multisampled texture; or 0 to generate a full set of subtextures"), a
/// texture's kind is its dimension (D3D11_RESOURCE_DIMENSION_TEXTURE1D 2, TEXTURE2D 3, TEXTURE3D 4), a texture's surface
/// is its sides, format and samples, and a query's data size is its kind's (OCCLUSION a UINT64: 8;
/// PIPELINE_STATISTICS eleven UINT64: 88). None of these reaches the recorder.
#[test]
fn every_recorded_answer_is_its_own_creations() {
    let _serial = serial();
    let (device, _) = device();
    let buffers = [
        buffer_desc(64),
        BufferDesc {
            byte_width: 4,
            usage: Usage(2),
            bind_flags: 1,
            cpu_access_flags: 0x10000,
            misc_flags: 0x40,
            structure_byte_stride: 4,
        },
    ];
    let made_buffers: Vec<_> = buffers
        .iter()
        .map(|desc| device.create_buffer(desc, None).expect("a buffer"))
        .collect();
    let ones = [
        d3d11::structures::Texture1DDesc {
            width: 16,
            mip_levels: 0,
            array_size: 1,
            format: Format(28),
            usage: Usage(0),
            bind_flags: 0x8,
            cpu_access_flags: 0,
            misc_flags: 0,
        },
        d3d11::structures::Texture1DDesc {
            width: 4,
            mip_levels: 2,
            array_size: 3,
            format: Format(2),
            usage: Usage(0),
            bind_flags: 0x8,
            cpu_access_flags: 0,
            misc_flags: 0,
        },
    ];
    let made_ones: Vec<_> = ones
        .iter()
        .map(|desc| d3d11::Device::create_texture_1d(&device, desc, &[]).expect("a 1D texture"))
        .collect();
    let twos = [texture_2d_desc(8, 4, 0), texture_2d_desc(16, 16, 2)];
    let made_twos: Vec<_> = twos
        .iter()
        .map(|desc| device.create_texture_2d(desc, &[]).expect("a 2D texture"))
        .collect();
    let threes = [
        d3d11::structures::Texture3DDesc {
            width: 2,
            height: 4,
            depth: 32,
            mip_levels: 0,
            format: Format(28),
            usage: Usage(0),
            bind_flags: 0x8,
            cpu_access_flags: 0,
            misc_flags: 0,
        },
        d3d11::structures::Texture3DDesc {
            width: 8,
            height: 8,
            depth: 8,
            mip_levels: 1,
            format: Format(2),
            usage: Usage(0),
            bind_flags: 0x8,
            cpu_access_flags: 0,
            misc_flags: 0,
        },
    ];
    let made_threes: Vec<_> = threes
        .iter()
        .map(|desc| d3d11::Device::create_texture_3d(&device, desc, &[]).expect("a 3D texture"))
        .collect();
    let queries = [
        d3d11::structures::QueryDesc {
            query: QueryKind(1),
            misc_flags: 0,
        },
        d3d11::structures::QueryDesc {
            query: QueryKind(4),
            misc_flags: 1,
        },
    ];
    let made_queries: Vec<_> = queries
        .iter()
        .map(|desc| match device.create_query(desc).expect("a query") {
            d3d11::QueryObject::Query(query) => query,
            d3d11::QueryObject::Predicate(_) => panic!("the recorder makes a query"),
        })
        .collect();
    // Predicates (D3D11_QUERY_OCCLUSION_PREDICATE 5, D3D11_QUERY_SO_OVERFLOW_PREDICATE 7): a predicate's description too,
    // and its data, a BOOL: 4.
    let predicates = [
        d3d11::structures::QueryDesc {
            query: QueryKind(5),
            misc_flags: 0,
        },
        d3d11::structures::QueryDesc {
            query: QueryKind(7),
            misc_flags: 1,
        },
    ];
    let made_predicates: Vec<_> = predicates
        .iter()
        .map(|desc| device.create_predicate(desc).expect("a predicate"))
        .collect();
    let before = recorder::logged() + dxgi_recorder::logged();
    for (made, desc) in made_buffers.iter().zip(&buffers) {
        assert_eq!(d3d11::Buffer::get_desc(made), *desc);
        assert_eq!(
            d3d11::Resource::get_type(made),
            d3d11::enumerations::ResourceDimension(1)
        );
    }
    let full_ones = [5, 2];
    for ((made, desc), mips) in made_ones.iter().zip(&ones).zip(full_ones) {
        assert_eq!(
            d3d11::Texture1D::get_desc(made),
            d3d11::structures::Texture1DDesc {
                mip_levels: mips,
                ..*desc
            }
        );
        assert_eq!(
            d3d11::Resource::get_type(made),
            d3d11::enumerations::ResourceDimension(2)
        );
    }
    let full_twos = [4, 2];
    for ((made, desc), mips) in made_twos.iter().zip(&twos).zip(full_twos) {
        assert_eq!(
            d3d11::Texture2D::get_desc(made),
            Texture2DDesc {
                mip_levels: mips,
                ..*desc
            }
        );
        assert_eq!(
            d3d11::Resource::get_type(made),
            d3d11::enumerations::ResourceDimension(3)
        );
        let surface = dxgi::structures::SurfaceDesc {
            width: desc.width,
            height: desc.height,
            format: desc.format,
            sample_desc: desc.sample_desc,
        };
        assert_eq!(dxgi::Surface::get_desc(made), Ok(surface));
    }
    let full_threes = [6, 1];
    for ((made, desc), mips) in made_threes.iter().zip(&threes).zip(full_threes) {
        assert_eq!(
            d3d11::Texture3D::get_desc(made),
            d3d11::structures::Texture3DDesc {
                mip_levels: mips,
                ..*desc
            }
        );
        assert_eq!(
            d3d11::Resource::get_type(made),
            d3d11::enumerations::ResourceDimension(4)
        );
    }
    for ((made, desc), size) in made_queries.iter().zip(&queries).zip([8, 88]) {
        assert_eq!(d3d11::Query::get_desc(made), *desc);
        assert_eq!(d3d11::Asynchronous::get_data_size(made), size);
    }
    for (made, desc) in made_predicates.iter().zip(&predicates) {
        assert_eq!(d3d11::Query::get_desc(made), *desc);
        assert_eq!(d3d11::Asynchronous::get_data_size(made), 4);
    }
    assert_eq!(
        recorder::logged() + dxgi_recorder::logged(),
        before,
        "every answer above comes from the glue's record"
    );
}

/// A swap chain describes itself as it was made, asks the implementation for each of its buffers by index (the index
/// reaching it as passed), and refuses an index at or past its buffer count before the implementation sees it
/// (https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getbuffer); two swap chains each answer
/// their own.
#[test]
fn a_swap_chain_answers_its_own_description_and_buffers() {
    let _serial = serial();
    let wide = SwapChainDesc {
        buffer_count: 2,
        ..swap_chain_desc()
    };
    let tall = SwapChainDesc {
        buffer_desc: ModeDesc {
            width: 4,
            height: 16,
            ..swap_chain_desc().buffer_desc
        },
        buffer_count: 3,
        ..swap_chain_desc()
    };
    let made: Vec<_> = [wide, tall]
        .iter()
        .map(|desc| {
            api()
                .create_device_and_swap_chain(
                    None,
                    DriverType(1),
                    Hmodule(0),
                    CreateDeviceFlag(0),
                    &LEVELS,
                    SDK_VERSION,
                    Some(desc),
                )
                .expect("a device and a swap chain")
                .0
        })
        .collect();
    for (swap_chain, desc) in made.iter().zip([wide, tall]) {
        assert_eq!(dxgi::SwapChain::get_desc(swap_chain), Ok(desc));
    }
    let calls = |index: u32| {
        dxgi_recorder::calls(IDXGI_SWAP_CHAIN_GET_BUFFER)
            .iter()
            .chain(&recorder::calls(IDXGI_SWAP_CHAIN_GET_BUFFER))
            .filter(|call| call.contains(&format!("buffer={index})")))
            .count()
    };
    for (swap_chain, desc) in made.iter().zip([wide, tall]) {
        let last = desc.buffer_count - 1;
        let before = calls(last);
        // The recorder makes no bound object (a swap chain's buffer): its E_NOTIMPL comes back as it answered.
        assert_eq!(
            dxgi::SwapChain::get_buffer(swap_chain, last).err(),
            Some(wcontainers_component_object_model::constants::E_NOTIMPL)
        );
        assert_eq!(
            calls(last),
            before + 1,
            "the index reaches the implementation as passed"
        );
        let past = (
            calls(desc.buffer_count),
            recorder::logged() + dxgi_recorder::logged(),
        );
        assert_eq!(
            dxgi::SwapChain::get_buffer(swap_chain, desc.buffer_count).err(),
            Some(wcontainers_component_object_model::constants::E_INVALIDARG)
        );
        assert_eq!(
            (
                calls(desc.buffer_count),
                recorder::logged() + dxgi_recorder::logged()
            ),
            past,
            "an index past the count is refused before the implementation"
        );
    }
}

/// A DXGI surface of a resource's subresource (IDXGIResource1::CreateSubresourceSurface) is no texture the serving glue
/// recorded: its description is what the implementation answers, read through both glues (the recorder's known
/// answer, which the same call made on it directly gives).
#[test]
fn a_subresource_surface_answers_the_implementations_description() {
    let _serial = serial();
    let (device, _) = device();
    let buffer = device
        .create_buffer(&buffer_desc(64), None)
        .expect("a buffer");
    let surface = dxgi::Resource1::create_subresource_surface(&buffer, 0).expect("a surface");
    let direct = dxgi::Surface::get_desc(&dxgi_recorder::RecordedSurface::<Recorder>::new());
    assert!(direct.is_ok());
    assert_eq!(dxgi::Surface::get_desc(&surface), direct);
}

/// IASetVertexBuffers's slots end at 32 (d3d11.h: D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT): the calling glue passes one
/// buffer at slot 31, and refuses one at slot 32 before the system sees it.
#[test]
fn a_vertex_buffer_past_the_last_slot_never_reaches_the_system() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(16), None)
        .expect("a buffer");
    let place = ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS;
    let before = reached(place);
    context.ia_set_vertex_buffers(31, &[Some(&buffer)], &[16], &[0]);
    assert_eq!(reached(place), before + 1, "slot 31, the last, passes");
    context.ia_set_vertex_buffers(32, &[Some(&buffer)], &[16], &[0]);
    assert_eq!(reached(place), before + 1, "slot 32 is past the last");
}

/// The calling glue passes ID3D11VideoDevice2's feature and key exchange flags as given: a feature and flags other than
/// the only ones d3d11_4.h declares (D3D11_FEATURE_VIDEO_DECODER_HISTOGRAM and D3D11_CRYPTO_SESSION_KEY_EXCHANGE_FLAG_NONE,
/// both 0) reach the recorder as 1, for the system to judge.
#[test]
fn a_video_devices_feature_and_key_exchange_flags_reach_the_system_as_given() {
    let _serial = serial();
    use wcontainers_direct3d_11::VideoDevice2 as _;
    use wcontainers_direct3d_11::constants::{IID_ID3D11_CRYPTO_SESSION, IID_ID3D11_VIDEO_DEVICE2};
    use wcontainers_direct3d_11::enumerations::{CryptoSessionKeyExchangeFlags, FeatureVideo};
    let (device, _) = device();
    let UnknownObject::VideoDevice(video) = object(&device, &IID_ID3D11_VIDEO_DEVICE2) else {
        panic!("a video device")
    };
    let UnknownObject::CryptoSession(session) = object(&device, &IID_ID3D11_CRYPTO_SESSION) else {
        panic!("a crypto session")
    };
    let mut data = Bytes(std::sync::Mutex::new(vec![0; 16]));
    assert!(
        video
            .check_feature_support(
                FeatureVideo(1),
                HeldBytesMut {
                    bytes: &mut data,
                    memory_writer: &mut MemoryWriter::new()
                }
            )
            .is_ok()
    );
    assert_eq!(
        recorder::calls(ID3D11_VIDEO_DEVICE2_CHECK_FEATURE_SUPPORT)
            .pop()
            .unwrap_or_default(),
        "ID3D11VideoDevice2::CheckFeatureSupport(feature=FeatureVideo(1))"
    );
    assert!(
        video
            .negotiate_crypto_session_key_exchange_mt(
                &session,
                CryptoSessionKeyExchangeFlags(1),
                HeldBytesMut {
                    bytes: &mut data,
                    memory_writer: &mut MemoryWriter::new()
                }
            )
            .is_ok()
    );
    assert_eq!(
        recorder::calls(ID3D11_VIDEO_DEVICE2_NEGOTIATE_CRYPTO_SESSION_KEY_EXCHANGE_MT)
            .pop()
            .unwrap_or_default(),
        "ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT(flags=CryptoSessionKeyExchangeFlags(1))"
    );
}

/// An object handed out again comes from the glue's record while it lives (GetImmediateContext answers the context the
/// device was made with); once it died, the next one the implementation hands out takes the dead one's place in the
/// record, so that two GetImmediateContext after its last Release answer one object, as COM's identity asks.
#[test]
fn a_dead_relation_gives_way_to_the_next_object_handed_out() {
    let _serial = serial();
    let (device, context) = device();
    let first = d3d11::Device::get_immediate_context(&device).expect("an immediate context");
    assert!(
        first == context,
        "the context the device was made with, from the record"
    );
    drop((first, context));
    let again =
        d3d11::Device::get_immediate_context(&device).expect("an immediate context, made again");
    let once_more = d3d11::Device::get_immediate_context(&device)
        .expect("an immediate context, from the record");
    assert!(
        again == once_more,
        "after the first context died, two GetImmediateContext answered two objects"
    );
}

/// ID3D11Debug::GetSwapChain hands out the swap chain the debug layer reports on, and none where it reports on none:
/// through both glues an implementation answering none comes back as none (the serving glue writes null, COM's "no
/// object", and the calling glue reads null as none), and one answering a swap chain comes back as a swap chain.
#[test]
fn a_debug_layer_reporting_on_no_swap_chain_answers_none_through_both_glues() {
    let _serial = serial();
    let (device, _context) = device();
    let UnknownObject::Debug(debug) = object(&device, &d3d11::constants::IID_ID3D11_DEBUG) else {
        panic!("a debug object")
    };
    recorder::answer_none(true);
    let none = d3d11::Debug::get_swap_chain(&debug);
    recorder::answer_none(false);
    let some = d3d11::Debug::get_swap_chain(&debug);
    assert!(
        matches!(none, Ok(None)),
        "answered none: {:?}",
        none.as_ref().map(Option::is_some)
    );
    assert!(
        matches!(some, Ok(Some(_))),
        "answered a swap chain: {:?}",
        some.as_ref().map(Option::is_some)
    );
}

/// IDXGISwapChain::GetBuffer's page: "a pointer to one of the swap chain's back buffers"; for Direct3D 11 a back buffer
/// is an ID3D11Texture2D, the type Direct3D 11 binds as DXGI's buffer (src/api.rs `Binds`). A buffer the implementation
/// makes crosses both glues through Direct3D 11's tables, which its glue registered with DXGI's: asked for once, it is
/// that object; asked for again at the same index, the same object comes back without the implementation being asked.
#[test]
fn a_swap_chains_buffer_the_implementation_makes_crosses_as_the_binding_apis_texture() {
    let _serial = serial();
    let (swap_chain, _device, _level, _context) = api()
        .create_device_and_swap_chain(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &LEVELS,
            SDK_VERSION,
            Some(&swap_chain_desc()),
        )
        .expect("a device and a swap chain");
    let asked = || {
        dxgi_recorder::calls(IDXGI_SWAP_CHAIN_GET_BUFFER).len()
            + recorder::calls(IDXGI_SWAP_CHAIN_GET_BUFFER).len()
    };
    let before = asked();
    recorder::answer_bound(true);
    let first = dxgi::SwapChain::get_buffer(&swap_chain, 0);
    let again = dxgi::SwapChain::get_buffer(&swap_chain, 0);
    recorder::answer_bound(false);
    let first = first.expect("the implementation's buffer, through Direct3D 11's tables");
    let again = again.expect("the buffer kept");
    assert!(first == again, "the same object at the same index");
    assert_eq!(asked(), before + 1, "the implementation asked once");
}

/// VSSetConstantBuffers1's pFirstConstant and pNumConstants are `_In_reads_opt_(NumBuffers)` (d3d11_1.h): either may be
/// left out. Left out (empty), the call reaches the implementation with neither (the calling glue passes null, which the
/// serving glue reads as no element); given for each buffer, with both.
#[test]
fn optional_lists_left_out_reach_the_implementation_as_none_given() {
    let _serial = serial();
    let (_device, context) = device();
    let place = ID3D11_DEVICE_CONTEXT1_VS_SET_CONSTANT_BUFFERS1;
    let from = recorder::arguments_logged();
    d3d11::DeviceContext1::vs_set_constant_buffers1(&context, 3, &[None, None], &[], &[]);
    d3d11::DeviceContext1::vs_set_constant_buffers1(
        &context,
        3,
        &[None, None],
        &[16, 32],
        &[48, 64],
    );
    let received: Vec<String> = recorder::arguments_since(from)
        .into_iter()
        .filter(|call| call.starts_with(place))
        .collect();
    assert_eq!(
        received.len(),
        2,
        "both calls reached the implementation: {received:?}"
    );
    assert!(
        received[0].contains("first_constant=[], num_constants=[]"),
        "{received:?}"
    );
    assert!(
        received[1].contains("first_constant=[16, 32], num_constants=[48, 64]"),
        "{received:?}"
    );
}

/// OMSetRenderTargetsAndUnorderedAccessViews' pUAVInitialCounts is `_In_reads_opt_(NumUAVs)` (d3d11.h): it may be left
/// out while views are given. Left out (empty), with one view slot given, the call reaches the implementation with the
/// view slot and no counts; given, with them.
#[test]
fn unordered_access_views_without_initial_counts_reach_the_implementation() {
    let _serial = serial();
    let (_device, context) = device();
    let place = ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS_AND_UNORDERED_ACCESS_VIEWS;
    let from = recorder::arguments_logged();
    d3d11::DeviceContext::om_set_render_targets_and_unordered_access_views(
        &context,
        Some(&[]),
        None,
        1,
        Some(&[None]),
        Some(&[]),
    );
    d3d11::DeviceContext::om_set_render_targets_and_unordered_access_views(
        &context,
        Some(&[]),
        None,
        1,
        Some(&[None]),
        Some(&[7]),
    );
    let received: Vec<String> = recorder::arguments_since(from)
        .into_iter()
        .filter(|call| call.starts_with(place))
        .collect();
    assert_eq!(
        received.len(),
        2,
        "both calls reached the implementation: {received:?}"
    );
    assert!(
        received[0].ends_with("unordered_access_views=Some([\"none\"]), uav_initial_counts=None)"),
        "{received:?}"
    );
    assert!(
        received[1]
            .ends_with("unordered_access_views=Some([\"none\"]), uav_initial_counts=Some([7]))"),
        "{received:?}"
    );
}
