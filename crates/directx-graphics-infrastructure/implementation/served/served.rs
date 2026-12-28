//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The served form of directx-graphics-infrastructure's traits: an implementation implements `Serve`, a type per object kind
//! (`core::convert::Infallible` for a kind it never makes) and a function per method it serves; `Served<S>` implements
//! every trait of the API by calling
//! them. A function left out refuses: E_NOTIMPL, no result, no object, or a value that holds nothing.

#![allow(
    unused_variables,
    clippy::too_many_arguments,
    clippy::let_unit_value,
    clippy::unit_arg,
    reason = "generated: every method has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

use core::hash::{Hash, Hasher};

use wcontainers_component_object_model::constants::E_NOTIMPL;

/// The API value of an implementation `S`: every trait of the API, each method calling `S`'s function for it.
pub struct Served<S>(pub S);

/// What an implementation serves: a type per object kind, a function per method it serves (each one left out
/// refuses).
pub trait Serve: Sized + Send + Sync + 'static {
    /// The object of the kind `Adapter` (`Infallible` if none is made).
    type Adapter: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Debug` (`Infallible` if none is made).
    type Debug: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DecodeSwapChain` (`Infallible` if none is made).
    type DecodeSwapChain: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Device` (`Infallible` if none is made).
    type Device: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DisplayControl` (`Infallible` if none is made).
    type DisplayControl: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Factory` (`Infallible` if none is made).
    type Factory: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `FactoryMedia` (`Infallible` if none is made).
    type FactoryMedia: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `InfoQueue` (`Infallible` if none is made).
    type InfoQueue: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `KeyedMutex` (`Infallible` if none is made).
    type KeyedMutex: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Output` (`Infallible` if none is made).
    type Output: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `OutputDuplication` (`Infallible` if none is made).
    type OutputDuplication: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Resource` (`Infallible` if none is made).
    type Resource: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Surface` (`Infallible` if none is made).
    type Surface: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `SwapChain` (`Infallible` if none is made).
    type SwapChain: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `SwapChainMedia` (`Infallible` if none is made).
    type SwapChainMedia: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `GraphicsAnalysis` (`Infallible` if none is made).
    type GraphicsAnalysis: Clone + Eq + Hash + Send + Sync + 'static;

    /// `IDXGIAdapter4::GetDesc3`: left out, it refuses.
    fn adapter_adapter4_get_desc3(
        object: &Self::Adapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc3,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent`: left out, it refuses.
    fn adapter_adapter3_register_hardware_content_protection_teardown_status_event(
        object: &Self::Adapter,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus`: left out, it refuses.
    fn adapter_adapter3_unregister_hardware_content_protection_teardown_status(
        object: &Self::Adapter,
        dw_cookie: u32,
    ) {
    }
    /// `IDXGIAdapter3::QueryVideoMemoryInfo`: left out, it refuses.
    fn adapter_adapter3_query_video_memory_info(
        object: &Self::Adapter,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
    ) -> Result<
        directx_graphics_infrastructure::structures::QueryVideoMemoryInfo,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::SetVideoMemoryReservation`: left out, it refuses.
    fn adapter_adapter3_set_video_memory_reservation(
        object: &Self::Adapter,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
        reservation: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent`: left out, it refuses.
    fn adapter_adapter3_register_video_memory_budget_change_notification_event(
        object: &Self::Adapter,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification`: left out, it refuses.
    fn adapter_adapter3_unregister_video_memory_budget_change_notification(
        object: &Self::Adapter,
        dw_cookie: u32,
    ) {
    }
    /// `IDXGIAdapter2::GetDesc2`: left out, it refuses.
    fn adapter_adapter2_get_desc2(
        object: &Self::Adapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc2,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter1::GetDesc1`: left out, it refuses.
    fn adapter_adapter1_get_desc1(
        object: &Self::Adapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter::EnumOutputs`: left out, it refuses.
    fn adapter_adapter_enum_outputs(
        object: &Self::Adapter,
        output: u32,
    ) -> Result<ServedOutput<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter::GetDesc`: left out, it refuses.
    fn adapter_adapter_get_desc(
        object: &Self::Adapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter::CheckInterfaceSupport`: left out, it refuses.
    fn adapter_adapter_check_interface_support(
        object: &Self::Adapter,
        interface_name: &component_object_model::structures::Guid,
    ) -> Result<i64, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn adapter_object_set_private_data(
        object: &Self::Adapter,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn adapter_object_set_private_data_interface(
        object: &Self::Adapter,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn adapter_object_get_private_data(
        object: &Self::Adapter,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn adapter_object_get_parent(
        object: &Self::Adapter,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDebug1::EnableLeakTrackingForThread`: left out, it refuses.
    fn debug_debug1_enable_leak_tracking_for_thread(object: &Self::Debug) {}
    /// `IDXGIDebug1::DisableLeakTrackingForThread`: left out, it refuses.
    fn debug_debug1_disable_leak_tracking_for_thread(object: &Self::Debug) {}
    /// `IDXGIDebug1::IsLeakTrackingEnabledForThread`: left out, it refuses.
    fn debug_debug1_is_leak_tracking_enabled_for_thread(object: &Self::Debug) -> bool {
        Default::default()
    }
    /// `IDXGIDebug::ReportLiveObjects`: left out, it refuses.
    fn debug_debug_report_live_objects(
        object: &Self::Debug,
        apiid: component_object_model::structures::Guid,
        flags: directx_graphics_infrastructure::enumerations::DebugRloFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::PresentBuffer`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_present_buffer(
        object: &Self::DecodeSwapChain,
        buffer_to_present: u32,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetSourceRect`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_set_source_rect(
        object: &Self::DecodeSwapChain,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetTargetRect`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_set_target_rect(
        object: &Self::DecodeSwapChain,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetDestSize`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_set_dest_size(
        object: &Self::DecodeSwapChain,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetSourceRect`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_get_source_rect(
        object: &Self::DecodeSwapChain,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetTargetRect`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_get_target_rect(
        object: &Self::DecodeSwapChain,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetDestSize`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_get_dest_size(
        object: &Self::DecodeSwapChain,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetColorSpace`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_set_color_space(
        object: &Self::DecodeSwapChain,
        color_space: directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetColorSpace`: left out, it refuses.
    fn decode_swap_chain_decode_swap_chain_get_color_space(
        object: &Self::DecodeSwapChain,
    ) -> directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags {
        Default::default()
    }
    /// `IDXGIDevice4::OfferResources1`: left out, it refuses.
    fn device_device4_offer_resources1(
        object: &Self::Device,
        resources: &[Option<&ServedResource<Self>>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice4::ReclaimResources1`: left out, it refuses.
    fn device_device4_reclaim_resources1(
        object: &Self::Device,
        resources: &[Option<&ServedResource<Self>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice3::Trim`: left out, it refuses.
    fn device_device3_trim(object: &Self::Device) {}
    /// `IDXGIDevice2::OfferResources`: left out, it refuses.
    fn device_device2_offer_resources(
        object: &Self::Device,
        resources: &[Option<&ServedResource<Self>>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::ReclaimResources`: left out, it refuses.
    fn device_device2_reclaim_resources(
        object: &Self::Device,
        resources: &[Option<&ServedResource<Self>>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::EnqueueSetEvent`: left out, it refuses.
    fn device_device2_enqueue_set_event(
        object: &Self::Device,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice1::SetMaximumFrameLatency`: left out, it refuses.
    fn device_device1_set_maximum_frame_latency(
        object: &Self::Device,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice1::GetMaximumFrameLatency`: left out, it refuses.
    fn device_device1_get_maximum_frame_latency(
        object: &Self::Device,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::GetAdapter`: left out, it refuses.
    fn device_device_get_adapter(
        object: &Self::Device,
    ) -> Result<ServedAdapter<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::CreateSurface`: left out, it refuses.
    fn device_device_create_surface(
        object: &Self::Device,
        desc: &directx_graphics_infrastructure::structures::SurfaceDesc,
        num_surfaces: u32,
        usage: directx_graphics_infrastructure::enumerations::Usage,
        shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>,
    ) -> Result<Vec<Option<ServedSurface<Self>>>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::QueryResourceResidency`: left out, it refuses.
    fn device_device_query_resource_residency(
        object: &Self::Device,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::SetGPUThreadPriority`: left out, it refuses.
    fn device_device_set_gpu_thread_priority(
        object: &Self::Device,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::GetGPUThreadPriority`: left out, it refuses.
    fn device_device_get_gpu_thread_priority(
        object: &Self::Device,
    ) -> Result<i32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn device_object_set_private_data(
        object: &Self::Device,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn device_object_set_private_data_interface(
        object: &Self::Device,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn device_object_get_private_data(
        object: &Self::Device,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn device_object_get_parent(
        object: &Self::Device,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDisplayControl::IsStereoEnabled`: left out, it refuses.
    fn display_control_display_control_is_stereo_enabled(object: &Self::DisplayControl) -> bool {
        Default::default()
    }
    /// `IDXGIDisplayControl::SetStereoEnabled`: left out, it refuses.
    fn display_control_display_control_set_stereo_enabled(
        object: &Self::DisplayControl,
        enabled: bool,
    ) {
    }
    /// `IDXGIFactory7::RegisterAdaptersChangedEvent`: left out, it refuses.
    fn factory_factory7_register_adapters_changed_event(
        object: &Self::Factory,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory7::UnregisterAdaptersChangedEvent`: left out, it refuses.
    fn factory_factory7_unregister_adapters_changed_event(
        object: &Self::Factory,
        dw_cookie: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory6::EnumAdapterByGpuPreference`: left out, it refuses.
    fn factory_factory6_enum_adapter_by_gpu_preference(
        object: &Self::Factory,
        adapter: u32,
        gpu_preference: directx_graphics_infrastructure::enumerations::GpuPreference,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory5::CheckFeatureSupport`: left out, it refuses.
    fn factory_factory5_check_feature_support(
        object: &Self::Factory,
        feature: directx_graphics_infrastructure::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory4::EnumAdapterByLuid`: left out, it refuses.
    fn factory_factory4_enum_adapter_by_luid(
        object: &Self::Factory,
        adapter_luid: component_object_model::structures::Luid,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory4::EnumWarpAdapter`: left out, it refuses.
    fn factory_factory4_enum_warp_adapter(
        object: &Self::Factory,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory3::GetCreationFlags`: left out, it refuses.
    fn factory_factory3_get_creation_flags(
        object: &Self::Factory,
    ) -> directx_graphics_infrastructure::enumerations::CreateFactoryFlags {
        Default::default()
    }
    /// `IDXGIFactory2::IsWindowedStereoEnabled`: left out, it refuses.
    fn factory_factory2_is_windowed_stereo_enabled(object: &Self::Factory) -> bool {
        Default::default()
    }
    /// `IDXGIFactory2::CreateSwapChainForHwnd`: left out, it refuses.
    fn factory_factory2_create_swap_chain_for_hwnd(
        object: &Self::Factory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        h_wnd: component_object_model::structures::Hwnd,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        fullscreen_desc: Option<
            &directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        >,
        restrict_to_output: Option<&ServedOutput<Self>>,
    ) -> Result<ServedSwapChain<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::CreateSwapChainForCoreWindow`: left out, it refuses.
    fn factory_factory2_create_swap_chain_for_core_window(
        object: &Self::Factory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        window: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<&ServedOutput<Self>>,
    ) -> Result<ServedSwapChain<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::GetSharedResourceAdapterLuid`: left out, it refuses.
    fn factory_factory2_get_shared_resource_adapter_luid(
        object: &Self::Factory,
        h_resource: component_object_model::structures::Handle,
    ) -> Result<component_object_model::structures::Luid, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::RegisterStereoStatusWindow`: left out, it refuses.
    fn factory_factory2_register_stereo_status_window(
        object: &Self::Factory,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::RegisterStereoStatusEvent`: left out, it refuses.
    fn factory_factory2_register_stereo_status_event(
        object: &Self::Factory,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::UnregisterStereoStatus`: left out, it refuses.
    fn factory_factory2_unregister_stereo_status(object: &Self::Factory, dw_cookie: u32) {}
    /// `IDXGIFactory2::RegisterOcclusionStatusWindow`: left out, it refuses.
    fn factory_factory2_register_occlusion_status_window(
        object: &Self::Factory,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::RegisterOcclusionStatusEvent`: left out, it refuses.
    fn factory_factory2_register_occlusion_status_event(
        object: &Self::Factory,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::UnregisterOcclusionStatus`: left out, it refuses.
    fn factory_factory2_unregister_occlusion_status(object: &Self::Factory, dw_cookie: u32) {}
    /// `IDXGIFactory2::CreateSwapChainForComposition`: left out, it refuses.
    fn factory_factory2_create_swap_chain_for_composition(
        object: &Self::Factory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<&ServedOutput<Self>>,
    ) -> Result<ServedSwapChain<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory1::EnumAdapters1`: left out, it refuses.
    fn factory_factory1_enum_adapters1(
        object: &Self::Factory,
        adapter: u32,
    ) -> Result<ServedAdapter<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory1::IsCurrent`: left out, it refuses.
    fn factory_factory1_is_current(object: &Self::Factory) -> bool {
        Default::default()
    }
    /// `IDXGIFactory::EnumAdapters`: left out, it refuses.
    fn factory_factory_enum_adapters(
        object: &Self::Factory,
        adapter: u32,
    ) -> Result<ServedAdapter<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::MakeWindowAssociation`: left out, it refuses.
    fn factory_factory_make_window_association(
        object: &Self::Factory,
        window_handle: component_object_model::structures::Hwnd,
        flags: directx_graphics_infrastructure::enumerations::MwaFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::GetWindowAssociation`: left out, it refuses.
    fn factory_factory_get_window_association(
        object: &Self::Factory,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::CreateSwapChain`: left out, it refuses.
    fn factory_factory_create_swap_chain(
        object: &Self::Factory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc,
    ) -> Result<ServedSwapChain<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::CreateSoftwareAdapter`: left out, it refuses.
    fn factory_factory_create_software_adapter(
        object: &Self::Factory,
        module: component_object_model::structures::Hmodule,
    ) -> Result<ServedAdapter<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn factory_object_set_private_data(
        object: &Self::Factory,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn factory_object_set_private_data_interface(
        object: &Self::Factory,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn factory_object_get_private_data(
        object: &Self::Factory,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn factory_object_get_parent(
        object: &Self::Factory,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle`: left out, it refuses.
    fn factory_media_factory_media_create_swap_chain_for_composition_surface_handle(
        object: &Self::FactoryMedia,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        h_surface: component_object_model::structures::Handle,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<&ServedOutput<Self>>,
    ) -> Result<ServedSwapChain<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle`: left out, it refuses.
    fn factory_media_factory_media_create_decode_swap_chain_for_composition_surface_handle(
        object: &Self::FactoryMedia,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        h_surface: component_object_model::structures::Handle,
        desc: &directx_graphics_infrastructure::structures::DecodeSwapChainDesc,
        yuv_decode_buffers: &ServedResource<Self>,
        restrict_to_output: Option<&ServedOutput<Self>>,
    ) -> Result<ServedDecodeSwapChain<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetMessageCountLimit`: left out, it refuses.
    fn info_queue_info_queue_set_message_count_limit(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::ClearStoredMessages`: left out, it refuses.
    fn info_queue_info_queue_clear_stored_messages(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::GetMessage`: left out, it refuses.
    fn info_queue_info_queue_get_message(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        message_index: u64,
        message: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters`: left out, it refuses.
    fn info_queue_info_queue_get_num_stored_messages_allowed_by_retrieval_filters(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumStoredMessages`: left out, it refuses.
    fn info_queue_info_queue_get_num_stored_messages(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit`: left out, it refuses.
    fn info_queue_info_queue_get_num_messages_discarded_by_message_count_limit(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetMessageCountLimit`: left out, it refuses.
    fn info_queue_info_queue_get_message_count_limit(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_get_num_messages_allowed_by_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_get_num_messages_denied_by_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::AddStorageFilterEntries`: left out, it refuses.
    fn info_queue_info_queue_add_storage_filter_entries(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_get_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::ClearStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_clear_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::PushEmptyStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_empty_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushDenyAllStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_deny_all_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushCopyOfStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_copy_of_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PopStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_pop_storage_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::GetStorageFilterStackSize`: left out, it refuses.
    fn info_queue_info_queue_get_storage_filter_stack_size(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        Default::default()
    }
    /// `IDXGIInfoQueue::AddRetrievalFilterEntries`: left out, it refuses.
    fn info_queue_info_queue_add_retrieval_filter_entries(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_get_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::ClearRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_clear_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::PushEmptyRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_empty_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushDenyAllRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_deny_all_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushCopyOfRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_copy_of_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PopRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_pop_retrieval_filter(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::GetRetrievalFilterStackSize`: left out, it refuses.
    fn info_queue_info_queue_get_retrieval_filter_stack_size(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        Default::default()
    }
    /// `IDXGIInfoQueue::AddMessage`: left out, it refuses.
    fn info_queue_info_queue_add_message(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        id: i32,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::AddApplicationMessage`: left out, it refuses.
    fn info_queue_info_queue_add_application_message(
        object: &Self::InfoQueue,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetBreakOnCategory`: left out, it refuses.
    fn info_queue_info_queue_set_break_on_category(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetBreakOnSeverity`: left out, it refuses.
    fn info_queue_info_queue_set_break_on_severity(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetBreakOnID`: left out, it refuses.
    fn info_queue_info_queue_set_break_on_id(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        id: i32,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetBreakOnCategory`: left out, it refuses.
    fn info_queue_info_queue_get_break_on_category(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetBreakOnSeverity`: left out, it refuses.
    fn info_queue_info_queue_get_break_on_severity(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetBreakOnID`: left out, it refuses.
    fn info_queue_info_queue_get_break_on_id(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        id: i32,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIInfoQueue::SetMuteDebugOutput`: left out, it refuses.
    fn info_queue_info_queue_set_mute_debug_output(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
        b_mute: bool,
    ) {
    }
    /// `IDXGIInfoQueue::GetMuteDebugOutput`: left out, it refuses.
    fn info_queue_info_queue_get_mute_debug_output(
        object: &Self::InfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIKeyedMutex::AcquireSync`: left out, it refuses.
    fn keyed_mutex_keyed_mutex_acquire_sync(
        object: &Self::KeyedMutex,
        key: u64,
        dw_milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIKeyedMutex::ReleaseSync`: left out, it refuses.
    fn keyed_mutex_keyed_mutex_release_sync(
        object: &Self::KeyedMutex,
        key: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn keyed_mutex_device_sub_object_get_device(
        object: &Self::KeyedMutex,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn keyed_mutex_object_set_private_data(
        object: &Self::KeyedMutex,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn keyed_mutex_object_set_private_data_interface(
        object: &Self::KeyedMutex,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn keyed_mutex_object_get_private_data(
        object: &Self::KeyedMutex,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn keyed_mutex_object_get_parent(
        object: &Self::KeyedMutex,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput6::GetDesc1`: left out, it refuses.
    fn output_output6_get_desc1(
        object: &Self::Output,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput6::CheckHardwareCompositionSupport`: left out, it refuses.
    fn output_output6_check_hardware_composition_support(
        object: &Self::Output,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput5::DuplicateOutput1`: left out, it refuses.
    fn output_output5_duplicate_output1(
        object: &Self::Output,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        flags: u32,
        supported_formats: &[directx_graphics_infrastructure::enumerations::Format],
    ) -> Result<ServedOutputDuplication<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput4::CheckOverlayColorSpaceSupport`: left out, it refuses.
    fn output_output4_check_overlay_color_space_support(
        object: &Self::Output,
        format: directx_graphics_infrastructure::enumerations::Format,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput3::CheckOverlaySupport`: left out, it refuses.
    fn output_output3_check_overlay_support(
        object: &Self::Output,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput2::SupportsOverlays`: left out, it refuses.
    fn output_output2_supports_overlays(object: &Self::Output) -> bool {
        Default::default()
    }
    /// `IDXGIOutput1::GetDisplayModeList1`: left out, it refuses.
    fn output_output1_get_display_mode_list1(
        object: &Self::Output,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc1>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput1::FindClosestMatchingMode1`: left out, it refuses.
    fn output_output1_find_closest_matching_mode1(
        object: &Self::Output,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc1,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput1::GetDisplaySurfaceData1`: left out, it refuses.
    fn output_output1_get_display_surface_data1(
        object: &Self::Output,
        destination: &ServedResource<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput1::DuplicateOutput`: left out, it refuses.
    fn output_output1_duplicate_output(
        object: &Self::Output,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
    ) -> Result<ServedOutputDuplication<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetDesc`: left out, it refuses.
    fn output_output_get_desc(
        object: &Self::Output,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetDisplayModeList`: left out, it refuses.
    fn output_output_get_display_mode_list(
        object: &Self::Output,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::FindClosestMatchingMode`: left out, it refuses.
    fn output_output_find_closest_matching_mode(
        object: &Self::Output,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::WaitForVBlank`: left out, it refuses.
    fn output_output_wait_for_v_blank(
        object: &Self::Output,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::TakeOwnership`: left out, it refuses.
    fn output_output_take_ownership(
        object: &Self::Output,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        exclusive: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::ReleaseOwnership`: left out, it refuses.
    fn output_output_release_ownership(object: &Self::Output) {}
    /// `IDXGIOutput::GetGammaControlCapabilities`: left out, it refuses.
    fn output_output_get_gamma_control_capabilities(
        object: &Self::Output,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControlCapabilities,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::SetGammaControl`: left out, it refuses.
    fn output_output_set_gamma_control(
        object: &Self::Output,
        array: &directx_graphics_infrastructure::structures::GammaControl,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetGammaControl`: left out, it refuses.
    fn output_output_get_gamma_control(
        object: &Self::Output,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControl,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::SetDisplaySurface`: left out, it refuses.
    fn output_output_set_display_surface(
        object: &Self::Output,
        scanout_surface: &ServedSurface<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetDisplaySurfaceData`: left out, it refuses.
    fn output_output_get_display_surface_data(
        object: &Self::Output,
        destination: &ServedSurface<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetFrameStatistics`: left out, it refuses.
    fn output_output_get_frame_statistics(
        object: &Self::Output,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn output_object_set_private_data(
        object: &Self::Output,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn output_object_set_private_data_interface(
        object: &Self::Output,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn output_object_get_private_data(
        object: &Self::Output,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn output_object_get_parent(
        object: &Self::Output,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetDesc`: left out, it refuses.
    fn output_duplication_output_duplication_get_desc(
        object: &Self::OutputDuplication,
    ) -> directx_graphics_infrastructure::structures::OutduplDesc {
        directx_graphics_infrastructure::structures::OutduplDesc {
            mode_desc: directx_graphics_infrastructure::structures::ModeDesc {
                width: Default::default(),
                height: Default::default(),
                refresh_rate: directx_graphics_infrastructure::structures::Rational {
                    numerator: Default::default(),
                    denominator: Default::default(),
                },
                format: Default::default(),
                scanline_ordering: Default::default(),
                scaling: Default::default(),
            },
            rotation: Default::default(),
            desktop_image_in_system_memory: Default::default(),
        }
    }
    /// `IDXGIOutputDuplication::AcquireNextFrame`: left out, it refuses.
    fn output_duplication_output_duplication_acquire_next_frame(
        object: &Self::OutputDuplication,
        timeout_in_milliseconds: u32,
    ) -> Result<
        (
            directx_graphics_infrastructure::structures::OutduplFrameInfo,
            ServedResource<Self>,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetFrameDirtyRects`: left out, it refuses.
    fn output_duplication_output_duplication_get_frame_dirty_rects(
        object: &Self::OutputDuplication,
        dirty_rects_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetFrameMoveRects`: left out, it refuses.
    fn output_duplication_output_duplication_get_frame_move_rects(
        object: &Self::OutputDuplication,
        move_rect_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetFramePointerShape`: left out, it refuses.
    fn output_duplication_output_duplication_get_frame_pointer_shape(
        object: &Self::OutputDuplication,
        pointer_shape_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<
        (
            u32,
            directx_graphics_infrastructure::structures::OutduplPointerShapeInfo,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::MapDesktopSurface`: left out, it refuses.
    fn output_duplication_output_duplication_map_desktop_surface(
        object: &Self::OutputDuplication,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::UnMapDesktopSurface`: left out, it refuses.
    fn output_duplication_output_duplication_un_map_desktop_surface(
        object: &Self::OutputDuplication,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::ReleaseFrame`: left out, it refuses.
    fn output_duplication_output_duplication_release_frame(
        object: &Self::OutputDuplication,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn output_duplication_object_set_private_data(
        object: &Self::OutputDuplication,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn output_duplication_object_set_private_data_interface(
        object: &Self::OutputDuplication,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn output_duplication_object_get_private_data(
        object: &Self::OutputDuplication,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn output_duplication_object_get_parent(
        object: &Self::OutputDuplication,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSubresourceSurface`: left out, it refuses.
    fn resource_resource1_create_subresource_surface(
        object: &Self::Resource,
        index: u32,
    ) -> Result<ServedSurface<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSharedHandle`: left out, it refuses.
    fn resource_resource1_create_shared_handle(
        object: &Self::Resource,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetSharedHandle`: left out, it refuses.
    fn resource_resource_get_shared_handle(
        object: &Self::Resource,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetUsage`: left out, it refuses.
    fn resource_resource_get_usage(
        object: &Self::Resource,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::SetEvictionPriority`: left out, it refuses.
    fn resource_resource_set_eviction_priority(
        object: &Self::Resource,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetEvictionPriority`: left out, it refuses.
    fn resource_resource_get_eviction_priority(
        object: &Self::Resource,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn resource_device_sub_object_get_device(
        object: &Self::Resource,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn resource_object_set_private_data(
        object: &Self::Resource,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn resource_object_set_private_data_interface(
        object: &Self::Resource,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn resource_object_get_private_data(
        object: &Self::Resource,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn resource_object_get_parent(
        object: &Self::Resource,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface2::GetResource`: left out, it refuses.
    fn surface_surface2_get_resource(
        object: &Self::Surface,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        (
            directx_graphics_infrastructure::UnknownObject<Served<Self>>,
            u32,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface1::GetDC`: left out, it refuses.
    fn surface_surface1_get_dc(
        object: &Self::Surface,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface1::ReleaseDC`: left out, it refuses.
    fn surface_surface1_release_dc(
        object: &Self::Surface,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::GetDesc`: left out, it refuses.
    fn surface_surface_get_desc(
        object: &Self::Surface,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::Map`: left out, it refuses.
    fn surface_surface_map(
        object: &Self::Surface,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::Unmap`: left out, it refuses.
    fn surface_surface_unmap(
        object: &Self::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn surface_device_sub_object_get_device(
        object: &Self::Surface,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn surface_object_set_private_data(
        object: &Self::Surface,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn surface_object_set_private_data_interface(
        object: &Self::Surface,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn surface_object_get_private_data(
        object: &Self::Surface,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn surface_object_get_parent(
        object: &Self::Surface,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain4::SetHDRMetaData`: left out, it refuses.
    fn swap_chain_swap_chain4_set_hdr_meta_data(
        object: &Self::SwapChain,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        meta_data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain3::GetCurrentBackBufferIndex`: left out, it refuses.
    fn swap_chain_swap_chain3_get_current_back_buffer_index(object: &Self::SwapChain) -> u32 {
        Default::default()
    }
    /// `IDXGISwapChain3::CheckColorSpaceSupport`: left out, it refuses.
    fn swap_chain_swap_chain3_check_color_space_support(
        object: &Self::SwapChain,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain3::SetColorSpace1`: left out, it refuses.
    fn swap_chain_swap_chain3_set_color_space1(
        object: &Self::SwapChain,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain3::ResizeBuffers1`: left out, it refuses.
    fn swap_chain_swap_chain3_resize_buffers1(
        object: &Self::SwapChain,
        width: u32,
        height: u32,
        format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
        creation_node_mask: &[u32],
        present_queue: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::SetSourceSize`: left out, it refuses.
    fn swap_chain_swap_chain2_set_source_size(
        object: &Self::SwapChain,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetSourceSize`: left out, it refuses.
    fn swap_chain_swap_chain2_get_source_size(
        object: &Self::SwapChain,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::SetMaximumFrameLatency`: left out, it refuses.
    fn swap_chain_swap_chain2_set_maximum_frame_latency(
        object: &Self::SwapChain,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetMaximumFrameLatency`: left out, it refuses.
    fn swap_chain_swap_chain2_get_maximum_frame_latency(
        object: &Self::SwapChain,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetFrameLatencyWaitableObject`: left out, it refuses.
    fn swap_chain_swap_chain2_get_frame_latency_waitable_object(
        object: &Self::SwapChain,
    ) -> component_object_model::structures::Handle {
        Default::default()
    }
    /// `IDXGISwapChain2::SetMatrixTransform`: left out, it refuses.
    fn swap_chain_swap_chain2_set_matrix_transform(
        object: &Self::SwapChain,
        matrix: &directx_graphics_infrastructure::structures::Matrix3x2F,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetMatrixTransform`: left out, it refuses.
    fn swap_chain_swap_chain2_get_matrix_transform(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::Matrix3x2F,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetDesc1`: left out, it refuses.
    fn swap_chain_swap_chain1_get_desc1(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetFullscreenDesc`: left out, it refuses.
    fn swap_chain_swap_chain1_get_fullscreen_desc(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetHwnd`: left out, it refuses.
    fn swap_chain_swap_chain1_get_hwnd(
        object: &Self::SwapChain,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetCoreWindow`: left out, it refuses.
    fn swap_chain_swap_chain1_get_core_window(
        object: &Self::SwapChain,
        refiid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::Present1`: left out, it refuses.
    fn swap_chain_swap_chain1_present1(
        object: &Self::SwapChain,
        sync_interval: u32,
        present_flags: directx_graphics_infrastructure::enumerations::Present,
        present_parameters: &directx_graphics_infrastructure::structures::PresentParameters,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::IsTemporaryMonoSupported`: left out, it refuses.
    fn swap_chain_swap_chain1_is_temporary_mono_supported(object: &Self::SwapChain) -> bool {
        Default::default()
    }
    /// `IDXGISwapChain1::GetRestrictToOutput`: left out, it refuses.
    fn swap_chain_swap_chain1_get_restrict_to_output(
        object: &Self::SwapChain,
    ) -> Result<Option<ServedOutput<Self>>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::SetBackgroundColor`: left out, it refuses.
    fn swap_chain_swap_chain1_set_background_color(
        object: &Self::SwapChain,
        color: &directx_graphics_infrastructure::structures::Rgba,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetBackgroundColor`: left out, it refuses.
    fn swap_chain_swap_chain1_get_background_color(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::Rgba,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::SetRotation`: left out, it refuses.
    fn swap_chain_swap_chain1_set_rotation(
        object: &Self::SwapChain,
        rotation: directx_graphics_infrastructure::enumerations::ModeRotation,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetRotation`: left out, it refuses.
    fn swap_chain_swap_chain1_get_rotation(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ModeRotation,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::Present`: left out, it refuses.
    fn swap_chain_swap_chain_present(
        object: &Self::SwapChain,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetBuffer`: left out, it refuses.
    fn swap_chain_swap_chain_get_buffer(
        object: &Self::SwapChain,
        buffer: u32,
    ) -> Result<ServedSurface<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::SetFullscreenState`: left out, it refuses.
    fn swap_chain_swap_chain_set_fullscreen_state(
        object: &Self::SwapChain,
        fullscreen: bool,
        target: Option<&ServedOutput<Self>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetFullscreenState`: left out, it refuses.
    fn swap_chain_swap_chain_get_fullscreen_state(
        object: &Self::SwapChain,
    ) -> Result<(bool, ServedOutput<Self>), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetDesc`: left out, it refuses.
    fn swap_chain_swap_chain_get_desc(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::ResizeBuffers`: left out, it refuses.
    fn swap_chain_swap_chain_resize_buffers(
        object: &Self::SwapChain,
        buffer_count: u32,
        width: u32,
        height: u32,
        new_format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::ResizeTarget`: left out, it refuses.
    fn swap_chain_swap_chain_resize_target(
        object: &Self::SwapChain,
        new_target_parameters: &directx_graphics_infrastructure::structures::ModeDesc,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetContainingOutput`: left out, it refuses.
    fn swap_chain_swap_chain_get_containing_output(
        object: &Self::SwapChain,
    ) -> Result<ServedOutput<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetFrameStatistics`: left out, it refuses.
    fn swap_chain_swap_chain_get_frame_statistics(
        object: &Self::SwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetLastPresentCount`: left out, it refuses.
    fn swap_chain_swap_chain_get_last_present_count(
        object: &Self::SwapChain,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn swap_chain_device_sub_object_get_device(
        object: &Self::SwapChain,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn swap_chain_object_set_private_data(
        object: &Self::SwapChain,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn swap_chain_object_set_private_data_interface(
        object: &Self::SwapChain,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn swap_chain_object_get_private_data(
        object: &Self::SwapChain,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetParent`: left out, it refuses.
    fn swap_chain_object_get_parent(
        object: &Self::SwapChain,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChainMedia::GetFrameStatisticsMedia`: left out, it refuses.
    fn swap_chain_media_swap_chain_media_get_frame_statistics_media(
        object: &Self::SwapChainMedia,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatisticsMedia,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChainMedia::SetPresentDuration`: left out, it refuses.
    fn swap_chain_media_swap_chain_media_set_present_duration(
        object: &Self::SwapChainMedia,
        duration: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChainMedia::CheckPresentDurationSupport`: left out, it refuses.
    fn swap_chain_media_swap_chain_media_check_present_duration_support(
        object: &Self::SwapChainMedia,
        desired_present_duration: u32,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGraphicsAnalysis::BeginCapture`: left out, it refuses.
    fn graphics_analysis_graphics_analysis_begin_capture(object: &Self::GraphicsAnalysis) {}
    /// `IDXGraphicsAnalysis::EndCapture`: left out, it refuses.
    fn graphics_analysis_graphics_analysis_end_capture(object: &Self::GraphicsAnalysis) {}
    /// `CreateDXGIFactory`: left out, it refuses.
    fn direct_x_graphics_infrastructure_create_dxgi_factory(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `CreateDXGIFactory1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_create_dxgi_factory1(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `CreateDXGIFactory2`: left out, it refuses.
    fn direct_x_graphics_infrastructure_create_dxgi_factory2(
        &self,
        flags: directx_graphics_infrastructure::enumerations::CreateFactoryFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `DXGIDeclareAdapterRemovalSupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_dxgi_declare_adapter_removal_support(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `DXGIDisableVBlankVirtualization`: left out, it refuses.
    fn direct_x_graphics_infrastructure_dxgi_disable_v_blank_virtualization(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `DXGIGetDebugInterface1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_dxgi_get_debug_interface1(
        &self,
        flags: u32,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
}

/// An object of the kind `Adapter`, as the implementation made it.
pub struct ServedAdapter<S: Serve>(pub S::Adapter);

impl<S: Serve> Clone for ServedAdapter<S> {
    fn clone(&self) -> ServedAdapter<S> {
        ServedAdapter(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedAdapter<S> {
    fn eq(&self, other: &ServedAdapter<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedAdapter<S> {}

impl<S: Serve> Hash for ServedAdapter<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter4 for ServedAdapter<S> {
    fn get_desc3(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc3,
        component_object_model::structures::HResult,
    > {
        S::adapter_adapter4_get_desc3(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter3 for ServedAdapter<S> {
    fn register_hardware_content_protection_teardown_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::adapter_adapter3_register_hardware_content_protection_teardown_status_event(
            &self.0, h_event,
        )
    }
    fn unregister_hardware_content_protection_teardown_status(&self, dw_cookie: u32) {
        S::adapter_adapter3_unregister_hardware_content_protection_teardown_status(
            &self.0, dw_cookie,
        )
    }
    fn query_video_memory_info(
        &self,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
    ) -> Result<
        directx_graphics_infrastructure::structures::QueryVideoMemoryInfo,
        component_object_model::structures::HResult,
    > {
        S::adapter_adapter3_query_video_memory_info(&self.0, node_index, memory_segment_group)
    }
    fn set_video_memory_reservation(
        &self,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
        reservation: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::adapter_adapter3_set_video_memory_reservation(
            &self.0,
            node_index,
            memory_segment_group,
            reservation,
        )
    }
    fn register_video_memory_budget_change_notification_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::adapter_adapter3_register_video_memory_budget_change_notification_event(&self.0, h_event)
    }
    fn unregister_video_memory_budget_change_notification(&self, dw_cookie: u32) {
        S::adapter_adapter3_unregister_video_memory_budget_change_notification(&self.0, dw_cookie)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter2 for ServedAdapter<S> {
    fn get_desc2(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc2,
        component_object_model::structures::HResult,
    > {
        S::adapter_adapter2_get_desc2(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter1 for ServedAdapter<S> {
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc1,
        component_object_model::structures::HResult,
    > {
        S::adapter_adapter1_get_desc1(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter for ServedAdapter<S> {
    fn enum_outputs(
        &self,
        output: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        component_object_model::structures::HResult,
    > {
        S::adapter_adapter_enum_outputs(&self.0, output)
    }
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc,
        component_object_model::structures::HResult,
    > {
        S::adapter_adapter_get_desc(&self.0)
    }
    fn check_interface_support(
        &self,
        interface_name: &component_object_model::structures::Guid,
    ) -> Result<i64, component_object_model::structures::HResult> {
        S::adapter_adapter_check_interface_support(&self.0, interface_name)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedAdapter<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::adapter_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::adapter_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::adapter_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::adapter_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Debug`, as the implementation made it.
pub struct ServedDebug<S: Serve>(pub S::Debug);

impl<S: Serve> Clone for ServedDebug<S> {
    fn clone(&self) -> ServedDebug<S> {
        ServedDebug(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDebug<S> {
    fn eq(&self, other: &ServedDebug<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDebug<S> {}

impl<S: Serve> Hash for ServedDebug<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Debug1 for ServedDebug<S> {
    fn enable_leak_tracking_for_thread(&self) {
        S::debug_debug1_enable_leak_tracking_for_thread(&self.0)
    }
    fn disable_leak_tracking_for_thread(&self) {
        S::debug_debug1_disable_leak_tracking_for_thread(&self.0)
    }
    fn is_leak_tracking_enabled_for_thread(&self) -> bool {
        S::debug_debug1_is_leak_tracking_enabled_for_thread(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Debug for ServedDebug<S> {
    fn report_live_objects(
        &self,
        apiid: component_object_model::structures::Guid,
        flags: directx_graphics_infrastructure::enumerations::DebugRloFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_report_live_objects(&self.0, apiid, flags)
    }
}

/// An object of the kind `DecodeSwapChain`, as the implementation made it.
pub struct ServedDecodeSwapChain<S: Serve>(pub S::DecodeSwapChain);

impl<S: Serve> Clone for ServedDecodeSwapChain<S> {
    fn clone(&self) -> ServedDecodeSwapChain<S> {
        ServedDecodeSwapChain(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDecodeSwapChain<S> {
    fn eq(&self, other: &ServedDecodeSwapChain<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDecodeSwapChain<S> {}

impl<S: Serve> Hash for ServedDecodeSwapChain<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::DecodeSwapChain for ServedDecodeSwapChain<S> {
    fn present_buffer(
        &self,
        buffer_to_present: u32,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::decode_swap_chain_decode_swap_chain_present_buffer(
            &self.0,
            buffer_to_present,
            sync_interval,
            flags,
        )
    }
    fn set_source_rect(
        &self,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::decode_swap_chain_decode_swap_chain_set_source_rect(&self.0, rect)
    }
    fn set_target_rect(
        &self,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::decode_swap_chain_decode_swap_chain_set_target_rect(&self.0, rect)
    }
    fn set_dest_size(
        &self,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::decode_swap_chain_decode_swap_chain_set_dest_size(&self.0, width, height)
    }
    fn get_source_rect(
        &self,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        S::decode_swap_chain_decode_swap_chain_get_source_rect(&self.0)
    }
    fn get_target_rect(
        &self,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        S::decode_swap_chain_decode_swap_chain_get_target_rect(&self.0)
    }
    fn get_dest_size(&self) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::decode_swap_chain_decode_swap_chain_get_dest_size(&self.0)
    }
    fn set_color_space(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::decode_swap_chain_decode_swap_chain_set_color_space(&self.0, color_space)
    }
    fn get_color_space(
        &self,
    ) -> directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags {
        S::decode_swap_chain_decode_swap_chain_get_color_space(&self.0)
    }
}

/// An object of the kind `Device`, as the implementation made it.
pub struct ServedDevice<S: Serve>(pub S::Device);

impl<S: Serve> Clone for ServedDevice<S> {
    fn clone(&self) -> ServedDevice<S> {
        ServedDevice(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDevice<S> {
    fn eq(&self, other: &ServedDevice<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDevice<S> {}

impl<S: Serve> Hash for ServedDevice<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device4 for ServedDevice<S> {
    fn offer_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device4_offer_resources1(&self.0, resources, priority, flags)
    }
    fn reclaim_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        S::device_device4_reclaim_resources1(&self.0, resources)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device3 for ServedDevice<S> {
    fn trim(&self) {
        S::device_device3_trim(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device2 for ServedDevice<S> {
    fn offer_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device2_offer_resources(&self.0, resources, priority)
    }
    fn reclaim_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        S::device_device2_reclaim_resources(&self.0, resources)
    }
    fn enqueue_set_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device2_enqueue_set_event(&self.0, h_event)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device1 for ServedDevice<S> {
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device1_set_maximum_frame_latency(&self.0, max_latency)
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_device1_get_maximum_frame_latency(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device for ServedDevice<S> {
    fn get_adapter(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::device_device_get_adapter(&self.0)
    }
    fn create_surface(&self, desc: &directx_graphics_infrastructure::structures::SurfaceDesc, num_surfaces: u32, usage: directx_graphics_infrastructure::enumerations::Usage, shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>) -> Result<Vec<Option<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>>, component_object_model::structures::HResult>{
        S::device_device_create_surface(&self.0, desc, num_surfaces, usage, shared_resource)
    }
    fn query_resource_residency(
        &self,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        S::device_device_query_resource_residency(&self.0, resources)
    }
    fn set_gpu_thread_priority(
        &self,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device_set_gpu_thread_priority(&self.0, priority)
    }
    fn get_gpu_thread_priority(&self) -> Result<i32, component_object_model::structures::HResult> {
        S::device_device_get_gpu_thread_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedDevice<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::device_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `DisplayControl`, as the implementation made it.
pub struct ServedDisplayControl<S: Serve>(pub S::DisplayControl);

impl<S: Serve> Clone for ServedDisplayControl<S> {
    fn clone(&self) -> ServedDisplayControl<S> {
        ServedDisplayControl(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDisplayControl<S> {
    fn eq(&self, other: &ServedDisplayControl<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDisplayControl<S> {}

impl<S: Serve> Hash for ServedDisplayControl<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::DisplayControl for ServedDisplayControl<S> {
    fn is_stereo_enabled(&self) -> bool {
        S::display_control_display_control_is_stereo_enabled(&self.0)
    }
    fn set_stereo_enabled(&self, enabled: bool) {
        S::display_control_display_control_set_stereo_enabled(&self.0, enabled)
    }
}

/// An object of the kind `Factory`, as the implementation made it.
pub struct ServedFactory<S: Serve>(pub S::Factory);

impl<S: Serve> Clone for ServedFactory<S> {
    fn clone(&self) -> ServedFactory<S> {
        ServedFactory(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedFactory<S> {
    fn eq(&self, other: &ServedFactory<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedFactory<S> {}

impl<S: Serve> Hash for ServedFactory<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory7 for ServedFactory<S> {
    fn register_adapters_changed_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::factory_factory7_register_adapters_changed_event(&self.0, h_event)
    }
    fn unregister_adapters_changed_event(
        &self,
        dw_cookie: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::factory_factory7_unregister_adapters_changed_event(&self.0, dw_cookie)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory6 for ServedFactory<S> {
    fn enum_adapter_by_gpu_preference(
        &self,
        adapter: u32,
        gpu_preference: directx_graphics_infrastructure::enumerations::GpuPreference,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::factory_factory6_enum_adapter_by_gpu_preference(&self.0, adapter, gpu_preference, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory5 for ServedFactory<S> {
    fn check_feature_support(
        &self,
        feature: directx_graphics_infrastructure::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::factory_factory5_check_feature_support(&self.0, feature, feature_support_data)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory4 for ServedFactory<S> {
    fn enum_adapter_by_luid(
        &self,
        adapter_luid: component_object_model::structures::Luid,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::factory_factory4_enum_adapter_by_luid(&self.0, adapter_luid, riid)
    }
    fn enum_warp_adapter(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::factory_factory4_enum_warp_adapter(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory3 for ServedFactory<S> {
    fn get_creation_flags(
        &self,
    ) -> directx_graphics_infrastructure::enumerations::CreateFactoryFlags {
        S::factory_factory3_get_creation_flags(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory2 for ServedFactory<S> {
    fn is_windowed_stereo_enabled(&self) -> bool {
        S::factory_factory2_is_windowed_stereo_enabled(&self.0)
    }
    fn create_swap_chain_for_hwnd(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        h_wnd: component_object_model::structures::Hwnd,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        fullscreen_desc: Option<
            &directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        >,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        S::factory_factory2_create_swap_chain_for_hwnd(
            &self.0,
            device,
            h_wnd,
            desc,
            fullscreen_desc,
            restrict_to_output,
        )
    }
    fn create_swap_chain_for_core_window(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        window: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        S::factory_factory2_create_swap_chain_for_core_window(
            &self.0,
            device,
            window,
            desc,
            restrict_to_output,
        )
    }
    fn get_shared_resource_adapter_luid(
        &self,
        h_resource: component_object_model::structures::Handle,
    ) -> Result<component_object_model::structures::Luid, component_object_model::structures::HResult>
    {
        S::factory_factory2_get_shared_resource_adapter_luid(&self.0, h_resource)
    }
    fn register_stereo_status_window(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::factory_factory2_register_stereo_status_window(&self.0, window_handle, w_msg)
    }
    fn register_stereo_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::factory_factory2_register_stereo_status_event(&self.0, h_event)
    }
    fn unregister_stereo_status(&self, dw_cookie: u32) {
        S::factory_factory2_unregister_stereo_status(&self.0, dw_cookie)
    }
    fn register_occlusion_status_window(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::factory_factory2_register_occlusion_status_window(&self.0, window_handle, w_msg)
    }
    fn register_occlusion_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::factory_factory2_register_occlusion_status_event(&self.0, h_event)
    }
    fn unregister_occlusion_status(&self, dw_cookie: u32) {
        S::factory_factory2_unregister_occlusion_status(&self.0, dw_cookie)
    }
    fn create_swap_chain_for_composition(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        S::factory_factory2_create_swap_chain_for_composition(
            &self.0,
            device,
            desc,
            restrict_to_output,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory1 for ServedFactory<S> {
    fn enum_adapters1(
        &self,
        adapter: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::factory_factory1_enum_adapters1(&self.0, adapter)
    }
    fn is_current(&self) -> bool {
        S::factory_factory1_is_current(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory for ServedFactory<S> {
    fn enum_adapters(
        &self,
        adapter: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::factory_factory_enum_adapters(&self.0, adapter)
    }
    fn make_window_association(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        flags: directx_graphics_infrastructure::enumerations::MwaFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::factory_factory_make_window_association(&self.0, window_handle, flags)
    }
    fn get_window_association(
        &self,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        S::factory_factory_get_window_association(&self.0)
    }
    fn create_swap_chain(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        S::factory_factory_create_swap_chain(&self.0, device, desc)
    }
    fn create_software_adapter(
        &self,
        module: component_object_model::structures::Hmodule,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::factory_factory_create_software_adapter(&self.0, module)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedFactory<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::factory_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::factory_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::factory_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::factory_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `FactoryMedia`, as the implementation made it.
pub struct ServedFactoryMedia<S: Serve>(pub S::FactoryMedia);

impl<S: Serve> Clone for ServedFactoryMedia<S> {
    fn clone(&self) -> ServedFactoryMedia<S> {
        ServedFactoryMedia(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedFactoryMedia<S> {
    fn eq(&self, other: &ServedFactoryMedia<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedFactoryMedia<S> {}

impl<S: Serve> Hash for ServedFactoryMedia<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::FactoryMedia for ServedFactoryMedia<S> {
    type Api = Served<S>;

    fn create_swap_chain_for_composition_surface_handle(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        h_surface: component_object_model::structures::Handle,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        S::factory_media_factory_media_create_swap_chain_for_composition_surface_handle(
            &self.0,
            device,
            h_surface,
            desc,
            restrict_to_output,
        )
    }
    fn create_decode_swap_chain_for_composition_surface_handle(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>, h_surface: component_object_model::structures::Handle, desc: &directx_graphics_infrastructure::structures::DecodeSwapChainDesc, yuv_decode_buffers: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource, restrict_to_output: Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output>) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DecodeSwapChain, component_object_model::structures::HResult>{
        S::factory_media_factory_media_create_decode_swap_chain_for_composition_surface_handle(
            &self.0,
            device,
            h_surface,
            desc,
            yuv_decode_buffers,
            restrict_to_output,
        )
    }
}

/// An object of the kind `InfoQueue`, as the implementation made it.
pub struct ServedInfoQueue<S: Serve>(pub S::InfoQueue);

impl<S: Serve> Clone for ServedInfoQueue<S> {
    fn clone(&self) -> ServedInfoQueue<S> {
        ServedInfoQueue(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedInfoQueue<S> {
    fn eq(&self, other: &ServedInfoQueue<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedInfoQueue<S> {}

impl<S: Serve> Hash for ServedInfoQueue<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::InfoQueue for ServedInfoQueue<S> {
    fn set_message_count_limit(
        &self,
        producer: component_object_model::structures::Guid,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_message_count_limit(&self.0, producer, message_count_limit)
    }
    fn clear_stored_messages(&self, producer: component_object_model::structures::Guid) {
        S::info_queue_info_queue_clear_stored_messages(&self.0, producer)
    }
    fn get_message(
        &self,
        producer: component_object_model::structures::Guid,
        message_index: u64,
        message: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_info_queue_get_message(&self.0, producer, message_index, message)
    }
    fn get_num_stored_messages_allowed_by_retrieval_filters(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::info_queue_info_queue_get_num_stored_messages_allowed_by_retrieval_filters(
            &self.0, producer,
        )
    }
    fn get_num_stored_messages(&self, producer: component_object_model::structures::Guid) -> u64 {
        S::info_queue_info_queue_get_num_stored_messages(&self.0, producer)
    }
    fn get_num_messages_discarded_by_message_count_limit(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::info_queue_info_queue_get_num_messages_discarded_by_message_count_limit(
            &self.0, producer,
        )
    }
    fn get_message_count_limit(&self, producer: component_object_model::structures::Guid) -> u64 {
        S::info_queue_info_queue_get_message_count_limit(&self.0, producer)
    }
    fn get_num_messages_allowed_by_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::info_queue_info_queue_get_num_messages_allowed_by_storage_filter(&self.0, producer)
    }
    fn get_num_messages_denied_by_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::info_queue_info_queue_get_num_messages_denied_by_storage_filter(&self.0, producer)
    }
    fn add_storage_filter_entries(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_storage_filter_entries(&self.0, producer, filter)
    }
    fn get_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_info_queue_get_storage_filter(&self.0, producer, filter)
    }
    fn clear_storage_filter(&self, producer: component_object_model::structures::Guid) {
        S::info_queue_info_queue_clear_storage_filter(&self.0, producer)
    }
    fn push_empty_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_empty_storage_filter(&self.0, producer)
    }
    fn push_deny_all_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_deny_all_storage_filter(&self.0, producer)
    }
    fn push_copy_of_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_copy_of_storage_filter(&self.0, producer)
    }
    fn push_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_storage_filter(&self.0, producer, filter)
    }
    fn pop_storage_filter(&self, producer: component_object_model::structures::Guid) {
        S::info_queue_info_queue_pop_storage_filter(&self.0, producer)
    }
    fn get_storage_filter_stack_size(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        S::info_queue_info_queue_get_storage_filter_stack_size(&self.0, producer)
    }
    fn add_retrieval_filter_entries(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_retrieval_filter_entries(&self.0, producer, filter)
    }
    fn get_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_info_queue_get_retrieval_filter(&self.0, producer, filter)
    }
    fn clear_retrieval_filter(&self, producer: component_object_model::structures::Guid) {
        S::info_queue_info_queue_clear_retrieval_filter(&self.0, producer)
    }
    fn push_empty_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_empty_retrieval_filter(&self.0, producer)
    }
    fn push_deny_all_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_deny_all_retrieval_filter(&self.0, producer)
    }
    fn push_copy_of_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_copy_of_retrieval_filter(&self.0, producer)
    }
    fn push_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_retrieval_filter(&self.0, producer, filter)
    }
    fn pop_retrieval_filter(&self, producer: component_object_model::structures::Guid) {
        S::info_queue_info_queue_pop_retrieval_filter(&self.0, producer)
    }
    fn get_retrieval_filter_stack_size(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        S::info_queue_info_queue_get_retrieval_filter_stack_size(&self.0, producer)
    }
    fn add_message(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        id: i32,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_message(&self.0, producer, category, severity, id, description)
    }
    fn add_application_message(
        &self,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_application_message(&self.0, severity, description)
    }
    fn set_break_on_category(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_break_on_category(&self.0, producer, category, b_enable)
    }
    fn set_break_on_severity(
        &self,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_break_on_severity(&self.0, producer, severity, b_enable)
    }
    fn set_break_on_id(
        &self,
        producer: component_object_model::structures::Guid,
        id: i32,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_break_on_id(&self.0, producer, id, b_enable)
    }
    fn get_break_on_category(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
    ) -> bool {
        S::info_queue_info_queue_get_break_on_category(&self.0, producer, category)
    }
    fn get_break_on_severity(
        &self,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
    ) -> bool {
        S::info_queue_info_queue_get_break_on_severity(&self.0, producer, severity)
    }
    fn get_break_on_id(&self, producer: component_object_model::structures::Guid, id: i32) -> bool {
        S::info_queue_info_queue_get_break_on_id(&self.0, producer, id)
    }
    fn set_mute_debug_output(
        &self,
        producer: component_object_model::structures::Guid,
        b_mute: bool,
    ) {
        S::info_queue_info_queue_set_mute_debug_output(&self.0, producer, b_mute)
    }
    fn get_mute_debug_output(&self, producer: component_object_model::structures::Guid) -> bool {
        S::info_queue_info_queue_get_mute_debug_output(&self.0, producer)
    }
}

/// An object of the kind `KeyedMutex`, as the implementation made it.
pub struct ServedKeyedMutex<S: Serve>(pub S::KeyedMutex);

impl<S: Serve> Clone for ServedKeyedMutex<S> {
    fn clone(&self) -> ServedKeyedMutex<S> {
        ServedKeyedMutex(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedKeyedMutex<S> {
    fn eq(&self, other: &ServedKeyedMutex<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedKeyedMutex<S> {}

impl<S: Serve> Hash for ServedKeyedMutex<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::KeyedMutex for ServedKeyedMutex<S> {
    fn acquire_sync(
        &self,
        key: u64,
        dw_milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::keyed_mutex_keyed_mutex_acquire_sync(&self.0, key, dw_milliseconds)
    }
    fn release_sync(&self, key: u64) -> Result<(), component_object_model::structures::HResult> {
        S::keyed_mutex_keyed_mutex_release_sync(&self.0, key)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedKeyedMutex<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::keyed_mutex_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedKeyedMutex<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::keyed_mutex_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::keyed_mutex_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::keyed_mutex_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::keyed_mutex_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Output`, as the implementation made it.
pub struct ServedOutput<S: Serve>(pub S::Output);

impl<S: Serve> Clone for ServedOutput<S> {
    fn clone(&self) -> ServedOutput<S> {
        ServedOutput(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedOutput<S> {
    fn eq(&self, other: &ServedOutput<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedOutput<S> {}

impl<S: Serve> Hash for ServedOutput<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output6 for ServedOutput<S> {
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc1,
        component_object_model::structures::HResult,
    > {
        S::output_output6_get_desc1(&self.0)
    }
    fn check_hardware_composition_support(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_output6_check_hardware_composition_support(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output5 for ServedOutput<S> {
    fn duplicate_output1(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>, flags: u32, supported_formats: &[directx_graphics_infrastructure::enumerations::Format]) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication, component_object_model::structures::HResult>{
        S::output_output5_duplicate_output1(&self.0, device, flags, supported_formats)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output4 for ServedOutput<S> {
    fn check_overlay_color_space_support(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_output4_check_overlay_color_space_support(
            &self.0,
            format,
            color_space,
            concerned_device,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output3 for ServedOutput<S> {
    fn check_overlay_support(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_output3_check_overlay_support(&self.0, enum_format, concerned_device)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output2 for ServedOutput<S> {
    fn supports_overlays(&self) -> bool {
        S::output_output2_supports_overlays(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output1 for ServedOutput<S> {
    fn get_display_mode_list1(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc1>,
        component_object_model::structures::HResult,
    > {
        S::output_output1_get_display_mode_list1(&self.0, enum_format, flags)
    }
    fn find_closest_matching_mode1(
        &self,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc1,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc1,
        component_object_model::structures::HResult,
    > {
        S::output_output1_find_closest_matching_mode1(&self.0, mode_to_match, concerned_device)
    }
    fn get_display_surface_data1(
        &self,
        destination: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_output1_get_display_surface_data1(&self.0, destination)
    }
    fn duplicate_output(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication, component_object_model::structures::HResult>{
        S::output_output1_duplicate_output(&self.0, device)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output for ServedOutput<S> {
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc,
        component_object_model::structures::HResult,
    > {
        S::output_output_get_desc(&self.0)
    }
    fn get_display_mode_list(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc>,
        component_object_model::structures::HResult,
    > {
        S::output_output_get_display_mode_list(&self.0, enum_format, flags)
    }
    fn find_closest_matching_mode(
        &self,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc,
        component_object_model::structures::HResult,
    > {
        S::output_output_find_closest_matching_mode(&self.0, mode_to_match, concerned_device)
    }
    fn wait_for_v_blank(&self) -> Result<(), component_object_model::structures::HResult> {
        S::output_output_wait_for_v_blank(&self.0)
    }
    fn take_ownership(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        exclusive: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_output_take_ownership(&self.0, device, exclusive)
    }
    fn release_ownership(&self) {
        S::output_output_release_ownership(&self.0)
    }
    fn get_gamma_control_capabilities(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControlCapabilities,
        component_object_model::structures::HResult,
    > {
        S::output_output_get_gamma_control_capabilities(&self.0)
    }
    fn set_gamma_control(
        &self,
        array: &directx_graphics_infrastructure::structures::GammaControl,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_output_set_gamma_control(&self.0, array)
    }
    fn get_gamma_control(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControl,
        component_object_model::structures::HResult,
    > {
        S::output_output_get_gamma_control(&self.0)
    }
    fn set_display_surface(
        &self,
        scanout_surface: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_output_set_display_surface(&self.0, scanout_surface)
    }
    fn get_display_surface_data(
        &self,
        destination: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_output_get_display_surface_data(&self.0, destination)
    }
    fn get_frame_statistics(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        S::output_output_get_frame_statistics(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedOutput<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::output_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `OutputDuplication`, as the implementation made it.
pub struct ServedOutputDuplication<S: Serve>(pub S::OutputDuplication);

impl<S: Serve> Clone for ServedOutputDuplication<S> {
    fn clone(&self) -> ServedOutputDuplication<S> {
        ServedOutputDuplication(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedOutputDuplication<S> {
    fn eq(&self, other: &ServedOutputDuplication<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedOutputDuplication<S> {}

impl<S: Serve> Hash for ServedOutputDuplication<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::OutputDuplication for ServedOutputDuplication<S> {
    fn get_desc(&self) -> directx_graphics_infrastructure::structures::OutduplDesc {
        S::output_duplication_output_duplication_get_desc(&self.0)
    }
    fn acquire_next_frame(
        &self,
        timeout_in_milliseconds: u32,
    ) -> Result<
        (
            directx_graphics_infrastructure::structures::OutduplFrameInfo,
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource,
        ),
        component_object_model::structures::HResult,
    > {
        S::output_duplication_output_duplication_acquire_next_frame(
            &self.0,
            timeout_in_milliseconds,
        )
    }
    fn get_frame_dirty_rects(
        &self,
        dirty_rects_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_duplication_output_duplication_get_frame_dirty_rects(&self.0, dirty_rects_buffer)
    }
    fn get_frame_move_rects(
        &self,
        move_rect_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_duplication_output_duplication_get_frame_move_rects(&self.0, move_rect_buffer)
    }
    fn get_frame_pointer_shape(
        &self,
        pointer_shape_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<
        (
            u32,
            directx_graphics_infrastructure::structures::OutduplPointerShapeInfo,
        ),
        component_object_model::structures::HResult,
    > {
        S::output_duplication_output_duplication_get_frame_pointer_shape(
            &self.0,
            pointer_shape_buffer,
        )
    }
    fn map_desktop_surface(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        S::output_duplication_output_duplication_map_desktop_surface(&self.0)
    }
    fn un_map_desktop_surface(&self) -> Result<(), component_object_model::structures::HResult> {
        S::output_duplication_output_duplication_un_map_desktop_surface(&self.0)
    }
    fn release_frame(&self) -> Result<(), component_object_model::structures::HResult> {
        S::output_duplication_output_duplication_release_frame(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedOutputDuplication<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_duplication_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::output_duplication_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::output_duplication_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::output_duplication_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Resource`, as the implementation made it.
pub struct ServedResource<S: Serve>(pub S::Resource);

impl<S: Serve> Clone for ServedResource<S> {
    fn clone(&self) -> ServedResource<S> {
        ServedResource(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedResource<S> {
    fn eq(&self, other: &ServedResource<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedResource<S> {}

impl<S: Serve> Hash for ServedResource<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource1 for ServedResource<S> {
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        S::resource_resource1_create_subresource_surface(&self.0, index)
    }
    fn create_shared_handle(
        &self,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::resource_resource1_create_shared_handle(&self.0, attributes, dw_access, lp_name)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource for ServedResource<S> {
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::resource_resource_get_shared_handle(&self.0)
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        S::resource_resource_get_usage(&self.0)
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::resource_resource_set_eviction_priority(&self.0, eviction_priority)
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        S::resource_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedResource<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::resource_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedResource<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::resource_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::resource_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::resource_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::resource_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Surface`, as the implementation made it.
pub struct ServedSurface<S: Serve>(pub S::Surface);

impl<S: Serve> Clone for ServedSurface<S> {
    fn clone(&self) -> ServedSurface<S> {
        ServedSurface(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedSurface<S> {
    fn eq(&self, other: &ServedSurface<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedSurface<S> {}

impl<S: Serve> Hash for ServedSurface<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface2 for ServedSurface<S> {
    fn get_resource(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        (
            directx_graphics_infrastructure::UnknownObject<Self::Api>,
            u32,
        ),
        component_object_model::structures::HResult,
    > {
        S::surface_surface2_get_resource(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface1 for ServedSurface<S> {
    fn get_dc(
        &self,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        S::surface_surface1_get_dc(&self.0, discard)
    }
    fn release_dc(
        &self,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::surface_surface1_release_dc(&self.0, dirty_rect)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface for ServedSurface<S> {
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        S::surface_surface_get_desc(&self.0)
    }
    fn map(
        &self,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        S::surface_surface_map(&self.0, map_flags)
    }
    fn unmap(&self) -> Result<(), component_object_model::structures::HResult> {
        S::surface_surface_unmap(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedSurface<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::surface_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedSurface<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::surface_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::surface_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::surface_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::surface_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `SwapChain`, as the implementation made it.
pub struct ServedSwapChain<S: Serve>(pub S::SwapChain);

impl<S: Serve> Clone for ServedSwapChain<S> {
    fn clone(&self) -> ServedSwapChain<S> {
        ServedSwapChain(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedSwapChain<S> {
    fn eq(&self, other: &ServedSwapChain<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedSwapChain<S> {}

impl<S: Serve> Hash for ServedSwapChain<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain4 for ServedSwapChain<S> {
    fn set_hdr_meta_data(
        &self,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        meta_data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain4_set_hdr_meta_data(&self.0, type_, meta_data)
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain3 for ServedSwapChain<S> {
    fn get_current_back_buffer_index(&self) -> u32 {
        S::swap_chain_swap_chain3_get_current_back_buffer_index(&self.0)
    }
    fn check_color_space_support(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::swap_chain_swap_chain3_check_color_space_support(&self.0, color_space)
    }
    fn set_color_space1(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain3_set_color_space1(&self.0, color_space)
    }
    fn resize_buffers1(
        &self,
        width: u32,
        height: u32,
        format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
        creation_node_mask: &[u32],
        present_queue: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain3_resize_buffers1(
            &self.0,
            width,
            height,
            format,
            swap_chain_flags,
            creation_node_mask,
            present_queue,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain2 for ServedSwapChain<S> {
    fn set_source_size(
        &self,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain2_set_source_size(&self.0, width, height)
    }
    fn get_source_size(&self) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain2_get_source_size(&self.0)
    }
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain2_set_maximum_frame_latency(&self.0, max_latency)
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::swap_chain_swap_chain2_get_maximum_frame_latency(&self.0)
    }
    fn get_frame_latency_waitable_object(&self) -> component_object_model::structures::Handle {
        S::swap_chain_swap_chain2_get_frame_latency_waitable_object(&self.0)
    }
    fn set_matrix_transform(
        &self,
        matrix: &directx_graphics_infrastructure::structures::Matrix3x2F,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain2_set_matrix_transform(&self.0, matrix)
    }
    fn get_matrix_transform(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::Matrix3x2F,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain2_get_matrix_transform(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain1 for ServedSwapChain<S> {
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc1,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain1_get_desc1(&self.0)
    }
    fn get_fullscreen_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain1_get_fullscreen_desc(&self.0)
    }
    fn get_hwnd(
        &self,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        S::swap_chain_swap_chain1_get_hwnd(&self.0)
    }
    fn get_core_window(
        &self,
        refiid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain1_get_core_window(&self.0, refiid)
    }
    fn present1(
        &self,
        sync_interval: u32,
        present_flags: directx_graphics_infrastructure::enumerations::Present,
        present_parameters: &directx_graphics_infrastructure::structures::PresentParameters,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain1_present1(
            &self.0,
            sync_interval,
            present_flags,
            present_parameters,
        )
    }
    fn is_temporary_mono_supported(&self) -> bool {
        S::swap_chain_swap_chain1_is_temporary_mono_supported(&self.0)
    }
    fn get_restrict_to_output(
        &self,
    ) -> Result<
        Option<
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain1_get_restrict_to_output(&self.0)
    }
    fn set_background_color(
        &self,
        color: &directx_graphics_infrastructure::structures::Rgba,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain1_set_background_color(&self.0, color)
    }
    fn get_background_color(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::Rgba,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain1_get_background_color(&self.0)
    }
    fn set_rotation(
        &self,
        rotation: directx_graphics_infrastructure::enumerations::ModeRotation,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain1_set_rotation(&self.0, rotation)
    }
    fn get_rotation(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ModeRotation,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain1_get_rotation(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain for ServedSwapChain<S> {
    fn present(
        &self,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain_present(&self.0, sync_interval, flags)
    }
    fn get_buffer(
        &self,
        buffer: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Buffer,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain_get_buffer(&self.0, buffer)
    }
    fn set_fullscreen_state(
        &self,
        fullscreen: bool,
        target: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain_set_fullscreen_state(&self.0, fullscreen, target)
    }
    fn get_fullscreen_state(
        &self,
    ) -> Result<
        (
            bool,
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        ),
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain_get_fullscreen_state(&self.0)
    }
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain_get_desc(&self.0)
    }
    fn resize_buffers(
        &self,
        buffer_count: u32,
        width: u32,
        height: u32,
        new_format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain_resize_buffers(
            &self.0,
            buffer_count,
            width,
            height,
            new_format,
            swap_chain_flags,
        )
    }
    fn resize_target(
        &self,
        new_target_parameters: &directx_graphics_infrastructure::structures::ModeDesc,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_swap_chain_resize_target(&self.0, new_target_parameters)
    }
    fn get_containing_output(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain_get_containing_output(&self.0)
    }
    fn get_frame_statistics(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_swap_chain_get_frame_statistics(&self.0)
    }
    fn get_last_present_count(&self) -> Result<u32, component_object_model::structures::HResult> {
        S::swap_chain_swap_chain_get_last_present_count(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedSwapChain<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedSwapChain<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_object_set_private_data_interface(&self.0, name, unknown)
    }
    fn get_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::swap_chain_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `SwapChainMedia`, as the implementation made it.
pub struct ServedSwapChainMedia<S: Serve>(pub S::SwapChainMedia);

impl<S: Serve> Clone for ServedSwapChainMedia<S> {
    fn clone(&self) -> ServedSwapChainMedia<S> {
        ServedSwapChainMedia(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedSwapChainMedia<S> {
    fn eq(&self, other: &ServedSwapChainMedia<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedSwapChainMedia<S> {}

impl<S: Serve> Hash for ServedSwapChainMedia<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChainMedia for ServedSwapChainMedia<S> {
    fn get_frame_statistics_media(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatisticsMedia,
        component_object_model::structures::HResult,
    > {
        S::swap_chain_media_swap_chain_media_get_frame_statistics_media(&self.0)
    }
    fn set_present_duration(
        &self,
        duration: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::swap_chain_media_swap_chain_media_set_present_duration(&self.0, duration)
    }
    fn check_present_duration_support(
        &self,
        desired_present_duration: u32,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::swap_chain_media_swap_chain_media_check_present_duration_support(
            &self.0,
            desired_present_duration,
        )
    }
}

/// An object of the kind `GraphicsAnalysis`, as the implementation made it.
pub struct ServedGraphicsAnalysis<S: Serve>(pub S::GraphicsAnalysis);

impl<S: Serve> Clone for ServedGraphicsAnalysis<S> {
    fn clone(&self) -> ServedGraphicsAnalysis<S> {
        ServedGraphicsAnalysis(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedGraphicsAnalysis<S> {
    fn eq(&self, other: &ServedGraphicsAnalysis<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedGraphicsAnalysis<S> {}

impl<S: Serve> Hash for ServedGraphicsAnalysis<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::GraphicsAnalysis for ServedGraphicsAnalysis<S> {
    fn begin_capture(&self) {
        S::graphics_analysis_graphics_analysis_begin_capture(&self.0)
    }
    fn end_capture(&self) {
        S::graphics_analysis_graphics_analysis_end_capture(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DirectXGraphicsInfrastructure for Served<S> {
    type Adapter = ServedAdapter<S>;
    type Debug = ServedDebug<S>;
    type DecodeSwapChain = ServedDecodeSwapChain<S>;
    type Device = ServedDevice<S>;
    type DisplayControl = ServedDisplayControl<S>;
    type Factory = ServedFactory<S>;
    type FactoryMedia = ServedFactoryMedia<S>;
    type InfoQueue = ServedInfoQueue<S>;
    type KeyedMutex = ServedKeyedMutex<S>;
    type Output = ServedOutput<S>;
    type OutputDuplication = ServedOutputDuplication<S>;
    type Resource = ServedResource<S>;
    type Surface = ServedSurface<S>;
    type SwapChain = ServedSwapChain<S>;
    type SwapChainMedia = ServedSwapChainMedia<S>;
    type GraphicsAnalysis = ServedGraphicsAnalysis<S>;
    type Buffer = ServedSurface<S>;

    fn create_dxgi_factory(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_create_dxgi_factory(&self.0, riid)
    }
    fn create_dxgi_factory1(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_create_dxgi_factory1(&self.0, riid)
    }
    fn create_dxgi_factory2(
        &self,
        flags: directx_graphics_infrastructure::enumerations::CreateFactoryFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_create_dxgi_factory2(&self.0, flags, riid)
    }
    fn dxgi_declare_adapter_removal_support(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_dxgi_declare_adapter_removal_support(&self.0)
    }
    fn dxgi_disable_v_blank_virtualization(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_dxgi_disable_v_blank_virtualization(&self.0)
    }
    fn dxgi_get_debug_interface1(
        &self,
        flags: u32,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_dxgi_get_debug_interface1(&self.0, flags, riid)
    }
}
