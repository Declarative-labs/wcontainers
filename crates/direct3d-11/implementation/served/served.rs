//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The served form of direct3d-11's traits: an implementation implements `Serve`, a type per object kind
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
use wcontainers_direct3d_11 as direct3d_11;
use wcontainers_direct3d_common as direct3d_common;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

use core::hash::{Hash, Hasher};

use wcontainers_component_object_model::constants::E_NOTIMPL;

/// The API value of an implementation `S`: every trait of the API, each method calling `S`'s function for it.
pub struct Served<S>(pub S);

/// What an implementation serves: a type per object kind, a function per method it serves (each one left out
/// refuses).
pub trait Serve: Sized + Send + Sync + 'static {
    /// The object of the kind `AuthenticatedChannel` (`Infallible` if none is made).
    type AuthenticatedChannel: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `BlendState` (`Infallible` if none is made).
    type BlendState: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Buffer` (`Infallible` if none is made).
    type Buffer: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `ClassInstance` (`Infallible` if none is made).
    type ClassInstance: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `ClassLinkage` (`Infallible` if none is made).
    type ClassLinkage: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `CommandList` (`Infallible` if none is made).
    type CommandList: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `ComputeShader` (`Infallible` if none is made).
    type ComputeShader: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Counter` (`Infallible` if none is made).
    type Counter: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `CryptoSession` (`Infallible` if none is made).
    type CryptoSession: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Debug` (`Infallible` if none is made).
    type Debug: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DepthStencilState` (`Infallible` if none is made).
    type DepthStencilState: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DepthStencilView` (`Infallible` if none is made).
    type DepthStencilView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Device` (`Infallible` if none is made).
    type Device: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DeviceContext` (`Infallible` if none is made).
    type DeviceContext: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DomainShader` (`Infallible` if none is made).
    type DomainShader: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Fence` (`Infallible` if none is made).
    type Fence: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `GeometryShader` (`Infallible` if none is made).
    type GeometryShader: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `HullShader` (`Infallible` if none is made).
    type HullShader: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `InfoQueue` (`Infallible` if none is made).
    type InfoQueue: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `InputLayout` (`Infallible` if none is made).
    type InputLayout: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Multithread` (`Infallible` if none is made).
    type Multithread: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `PixelShader` (`Infallible` if none is made).
    type PixelShader: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Predicate` (`Infallible` if none is made).
    type Predicate: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Query` (`Infallible` if none is made).
    type Query: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `RasterizerState` (`Infallible` if none is made).
    type RasterizerState: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `RefDefaultTrackingOptions` (`Infallible` if none is made).
    type RefDefaultTrackingOptions: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `RefTrackingOptions` (`Infallible` if none is made).
    type RefTrackingOptions: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `RenderTargetView` (`Infallible` if none is made).
    type RenderTargetView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `SamplerState` (`Infallible` if none is made).
    type SamplerState: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `ShaderResourceView` (`Infallible` if none is made).
    type ShaderResourceView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `ShaderTrace` (`Infallible` if none is made).
    type ShaderTrace: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `ShaderTraceFactory` (`Infallible` if none is made).
    type ShaderTraceFactory: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `SwitchToRef` (`Infallible` if none is made).
    type SwitchToRef: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Texture1D` (`Infallible` if none is made).
    type Texture1D: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Texture2D` (`Infallible` if none is made).
    type Texture2D: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Texture3D` (`Infallible` if none is made).
    type Texture3D: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `TracingDevice` (`Infallible` if none is made).
    type TracingDevice: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `UnorderedAccessView` (`Infallible` if none is made).
    type UnorderedAccessView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VertexShader` (`Infallible` if none is made).
    type VertexShader: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoContext` (`Infallible` if none is made).
    type VideoContext: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoDecoder` (`Infallible` if none is made).
    type VideoDecoder: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoDecoderOutputView` (`Infallible` if none is made).
    type VideoDecoderOutputView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoDevice` (`Infallible` if none is made).
    type VideoDevice: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoProcessor` (`Infallible` if none is made).
    type VideoProcessor: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoProcessorEnumerator` (`Infallible` if none is made).
    type VideoProcessorEnumerator: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoProcessorInputView` (`Infallible` if none is made).
    type VideoProcessorInputView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `VideoProcessorOutputView` (`Infallible` if none is made).
    type VideoProcessorOutputView: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DeviceContextState` (`Infallible` if none is made).
    type DeviceContextState: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `UserDefinedAnnotation` (`Infallible` if none is made).
    type UserDefinedAnnotation: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Blob` (`Infallible` if none is made).
    type Direct3DCommonBlob: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DestructionNotifier` (`Infallible` if none is made).
    type Direct3DCommonDestructionNotifier: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Adapter` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureAdapter: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Debug` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureDebug: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DecodeSwapChain` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureDecodeSwapChain: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Device` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureDevice: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `DisplayControl` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureDisplayControl: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Factory` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureFactory: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `FactoryMedia` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureFactoryMedia: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `InfoQueue` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureInfoQueue: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `KeyedMutex` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureKeyedMutex: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Output` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureOutput: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `OutputDuplication` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureOutputDuplication: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Resource` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureResource: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `Surface` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureSurface: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `SwapChain` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureSwapChain: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `SwapChainMedia` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureSwapChainMedia: Clone + Eq + Hash + Send + Sync + 'static;
    /// The object of the kind `GraphicsAnalysis` (`Infallible` if none is made).
    type DirectXGraphicsInfrastructureGraphicsAnalysis: Clone + Eq + Hash + Send + Sync + 'static;
    /// Memory a Map of `direct3d-11` lends until its Unmap.
    type Mapped: wcontainers_volatile_bytes::VolatileBytesMut + Send + Sync + 'static;

    /// `ID3D11AuthenticatedChannel::GetCertificateSize`: left out, it refuses.
    fn authenticated_channel_authenticated_channel_get_certificate_size(
        object: &Self::AuthenticatedChannel,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11AuthenticatedChannel::GetCertificate`: left out, it refuses.
    fn authenticated_channel_authenticated_channel_get_certificate(
        object: &Self::AuthenticatedChannel,
        certificate: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11AuthenticatedChannel::GetChannelHandle`: left out, it refuses.
    fn authenticated_channel_authenticated_channel_get_channel_handle(
        object: &Self::AuthenticatedChannel,
    ) -> component_object_model::structures::Handle {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn authenticated_channel_device_child_get_device(
        object: &Self::AuthenticatedChannel,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn authenticated_channel_device_child_get_private_data(
        object: &Self::AuthenticatedChannel,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn authenticated_channel_device_child_set_private_data(
        object: &Self::AuthenticatedChannel,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn authenticated_channel_device_child_set_private_data_interface(
        object: &Self::AuthenticatedChannel,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn authenticated_channel_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::AuthenticatedChannel,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn authenticated_channel_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::AuthenticatedChannel,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11BlendState1::GetDesc1`: left out, it refuses.
    fn blend_state_blend_state1_get_desc1(
        object: &Self::BlendState,
    ) -> direct3d_11::structures::BlendDesc1 {
        direct3d_11::structures::BlendDesc1 {
            alpha_to_coverage_enable: Default::default(),
            independent_blend_enable: Default::default(),
            render_target: core::array::from_fn(|_| {
                direct3d_11::structures::RenderTargetBlendDesc1 {
                    blend_enable: Default::default(),
                    logic_op_enable: Default::default(),
                    src_blend: Default::default(),
                    dest_blend: Default::default(),
                    blend_op: Default::default(),
                    src_blend_alpha: Default::default(),
                    dest_blend_alpha: Default::default(),
                    blend_op_alpha: Default::default(),
                    logic_op: Default::default(),
                    render_target_write_mask: Default::default(),
                }
            }),
        }
    }
    /// `ID3D11BlendState::GetDesc`: left out, it refuses.
    fn blend_state_blend_state_get_desc(
        object: &Self::BlendState,
    ) -> direct3d_11::structures::BlendDesc {
        direct3d_11::structures::BlendDesc {
            alpha_to_coverage_enable: Default::default(),
            independent_blend_enable: Default::default(),
            render_target: core::array::from_fn(|_| {
                direct3d_11::structures::RenderTargetBlendDesc {
                    blend_enable: Default::default(),
                    src_blend: Default::default(),
                    dest_blend: Default::default(),
                    blend_op: Default::default(),
                    src_blend_alpha: Default::default(),
                    dest_blend_alpha: Default::default(),
                    blend_op_alpha: Default::default(),
                    render_target_write_mask: Default::default(),
                }
            }),
        }
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn blend_state_device_child_get_device(
        object: &Self::BlendState,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn blend_state_device_child_get_private_data(
        object: &Self::BlendState,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn blend_state_device_child_set_private_data(
        object: &Self::BlendState,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn blend_state_device_child_set_private_data_interface(
        object: &Self::BlendState,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn blend_state_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::BlendState,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn blend_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::BlendState,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Buffer::GetDesc`: left out, it refuses.
    fn buffer_buffer_get_desc(object: &Self::Buffer) -> direct3d_11::structures::BufferDesc {
        direct3d_11::structures::BufferDesc {
            byte_width: Default::default(),
            usage: Default::default(),
            bind_flags: Default::default(),
            cpu_access_flags: Default::default(),
            misc_flags: Default::default(),
            structure_byte_stride: Default::default(),
        }
    }
    /// `ID3D11Resource::GetType`: left out, it refuses.
    fn buffer_resource_get_type(
        object: &Self::Buffer,
    ) -> direct3d_11::enumerations::ResourceDimension {
        Default::default()
    }
    /// `ID3D11Resource::SetEvictionPriority`: left out, it refuses.
    fn buffer_resource_set_eviction_priority(object: &Self::Buffer, eviction_priority: u32) {}
    /// `ID3D11Resource::GetEvictionPriority`: left out, it refuses.
    fn buffer_resource_get_eviction_priority(object: &Self::Buffer) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn buffer_device_child_get_device(object: &Self::Buffer) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn buffer_device_child_get_private_data(
        object: &Self::Buffer,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn buffer_device_child_set_private_data(
        object: &Self::Buffer,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn buffer_device_child_set_private_data_interface(
        object: &Self::Buffer,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_object_set_private_data(
        object: &Self::Buffer,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_object_set_private_data_interface(
        object: &Self::Buffer,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_object_get_private_data(
        object: &Self::Buffer,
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
    fn buffer_directx_graphics_infrastructure_object_get_parent(
        object: &Self::Buffer,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_device_sub_object_get_device(
        object: &Self::Buffer,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetSharedHandle`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_resource_get_shared_handle(
        object: &Self::Buffer,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetUsage`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_resource_get_usage(
        object: &Self::Buffer,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::SetEvictionPriority`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_resource_set_eviction_priority(
        object: &Self::Buffer,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetEvictionPriority`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_resource_get_eviction_priority(
        object: &Self::Buffer,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSubresourceSurface`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_resource1_create_subresource_surface(
        object: &Self::Buffer,
        index: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSurface<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSharedHandle`: left out, it refuses.
    fn buffer_directx_graphics_infrastructure_resource1_create_shared_handle(
        object: &Self::Buffer,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn buffer_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Buffer,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn buffer_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Buffer,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ClassInstance::GetClassLinkage`: left out, it refuses.
    fn class_instance_class_instance_get_class_linkage(
        object: &Self::ClassInstance,
    ) -> Option<ServedClassLinkage<Self>> {
        None
    }
    /// `ID3D11ClassInstance::GetDesc`: left out, it refuses.
    fn class_instance_class_instance_get_desc(
        object: &Self::ClassInstance,
    ) -> direct3d_11::structures::ClassInstanceDesc {
        direct3d_11::structures::ClassInstanceDesc {
            instance_id: Default::default(),
            instance_index: Default::default(),
            type_id: Default::default(),
            constant_buffer: Default::default(),
            base_constant_buffer_offset: Default::default(),
            base_texture: Default::default(),
            base_sampler: Default::default(),
            created: Default::default(),
        }
    }
    /// `ID3D11ClassInstance::GetInstanceName`: left out, it refuses.
    fn class_instance_class_instance_get_instance_name(
        object: &Self::ClassInstance,
        instance_name: Option<&std::ffi::CStr>,
    ) {
    }
    /// `ID3D11ClassInstance::GetTypeName`: left out, it refuses.
    fn class_instance_class_instance_get_type_name(
        object: &Self::ClassInstance,
        type_name: Option<&std::ffi::CStr>,
    ) {
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn class_instance_device_child_get_device(
        object: &Self::ClassInstance,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn class_instance_device_child_get_private_data(
        object: &Self::ClassInstance,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn class_instance_device_child_set_private_data(
        object: &Self::ClassInstance,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn class_instance_device_child_set_private_data_interface(
        object: &Self::ClassInstance,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn class_instance_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::ClassInstance,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn class_instance_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::ClassInstance,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ClassLinkage::GetClassInstance`: left out, it refuses.
    fn class_linkage_class_linkage_get_class_instance(
        object: &Self::ClassLinkage,
        class_instance_name: &std::ffi::CStr,
        instance_index: u32,
    ) -> Result<ServedClassInstance<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ClassLinkage::CreateClassInstance`: left out, it refuses.
    fn class_linkage_class_linkage_create_class_instance(
        object: &Self::ClassLinkage,
        class_type_name: &std::ffi::CStr,
        constant_buffer_offset: u32,
        constant_vector_offset: u32,
        texture_offset: u32,
        sampler_offset: u32,
    ) -> Result<ServedClassInstance<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn class_linkage_device_child_get_device(
        object: &Self::ClassLinkage,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn class_linkage_device_child_get_private_data(
        object: &Self::ClassLinkage,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn class_linkage_device_child_set_private_data(
        object: &Self::ClassLinkage,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn class_linkage_device_child_set_private_data_interface(
        object: &Self::ClassLinkage,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn class_linkage_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::ClassLinkage,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn class_linkage_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::ClassLinkage,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11CommandList::GetContextFlags`: left out, it refuses.
    fn command_list_command_list_get_context_flags(object: &Self::CommandList) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn command_list_device_child_get_device(
        object: &Self::CommandList,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn command_list_device_child_get_private_data(
        object: &Self::CommandList,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn command_list_device_child_set_private_data(
        object: &Self::CommandList,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn command_list_device_child_set_private_data_interface(
        object: &Self::CommandList,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn command_list_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::CommandList,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn command_list_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::CommandList,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn compute_shader_device_child_get_device(
        object: &Self::ComputeShader,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn compute_shader_device_child_get_private_data(
        object: &Self::ComputeShader,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn compute_shader_device_child_set_private_data(
        object: &Self::ComputeShader,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn compute_shader_device_child_set_private_data_interface(
        object: &Self::ComputeShader,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn compute_shader_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::ComputeShader,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn compute_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::ComputeShader,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Counter::GetDesc`: left out, it refuses.
    fn counter_counter_get_desc(object: &Self::Counter) -> direct3d_11::structures::CounterDesc {
        direct3d_11::structures::CounterDesc {
            counter: Default::default(),
            misc_flags: Default::default(),
        }
    }
    /// `ID3D11Asynchronous::GetDataSize`: left out, it refuses.
    fn counter_asynchronous_get_data_size(object: &Self::Counter) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn counter_device_child_get_device(object: &Self::Counter) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn counter_device_child_get_private_data(
        object: &Self::Counter,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn counter_device_child_set_private_data(
        object: &Self::Counter,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn counter_device_child_set_private_data_interface(
        object: &Self::Counter,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn counter_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Counter,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn counter_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Counter,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11CryptoSession::GetCryptoType`: left out, it refuses.
    fn crypto_session_crypto_session_get_crypto_type(
        object: &Self::CryptoSession,
    ) -> component_object_model::structures::Guid {
        Default::default()
    }
    /// `ID3D11CryptoSession::GetDecoderProfile`: left out, it refuses.
    fn crypto_session_crypto_session_get_decoder_profile(
        object: &Self::CryptoSession,
    ) -> component_object_model::structures::Guid {
        Default::default()
    }
    /// `ID3D11CryptoSession::GetCertificateSize`: left out, it refuses.
    fn crypto_session_crypto_session_get_certificate_size(
        object: &Self::CryptoSession,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11CryptoSession::GetCertificate`: left out, it refuses.
    fn crypto_session_crypto_session_get_certificate(
        object: &Self::CryptoSession,
        certificate: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11CryptoSession::GetCryptoSessionHandle`: left out, it refuses.
    fn crypto_session_crypto_session_get_crypto_session_handle(
        object: &Self::CryptoSession,
    ) -> component_object_model::structures::Handle {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn crypto_session_device_child_get_device(
        object: &Self::CryptoSession,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn crypto_session_device_child_get_private_data(
        object: &Self::CryptoSession,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn crypto_session_device_child_set_private_data(
        object: &Self::CryptoSession,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn crypto_session_device_child_set_private_data_interface(
        object: &Self::CryptoSession,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn crypto_session_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::CryptoSession,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn crypto_session_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::CryptoSession,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::SetFeatureMask`: left out, it refuses.
    fn debug_debug_set_feature_mask(
        object: &Self::Debug,
        mask: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::GetFeatureMask`: left out, it refuses.
    fn debug_debug_get_feature_mask(object: &Self::Debug) -> u32 {
        Default::default()
    }
    /// `ID3D11Debug::SetPresentPerRenderOpDelay`: left out, it refuses.
    fn debug_debug_set_present_per_render_op_delay(
        object: &Self::Debug,
        milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::GetPresentPerRenderOpDelay`: left out, it refuses.
    fn debug_debug_get_present_per_render_op_delay(object: &Self::Debug) -> u32 {
        Default::default()
    }
    /// `ID3D11Debug::SetSwapChain`: left out, it refuses.
    fn debug_debug_set_swap_chain(
        object: &Self::Debug,
        swap_chain: Option<&ServedDirectXGraphicsInfrastructureSwapChain<Self>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::GetSwapChain`: left out, it refuses.
    fn debug_debug_get_swap_chain(
        object: &Self::Debug,
    ) -> Result<
        Option<ServedDirectXGraphicsInfrastructureSwapChain<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::ValidateContext`: left out, it refuses.
    fn debug_debug_validate_context(
        object: &Self::Debug,
        context: &ServedDeviceContext<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::ReportLiveDeviceObjects`: left out, it refuses.
    fn debug_debug_report_live_device_objects(
        object: &Self::Debug,
        flags: direct3d_11::enumerations::RldoFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Debug::ValidateContextForDispatch`: left out, it refuses.
    fn debug_debug_validate_context_for_dispatch(
        object: &Self::Debug,
        context: &ServedDeviceContext<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn debug_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Debug,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn debug_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Debug,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DepthStencilState::GetDesc`: left out, it refuses.
    fn depth_stencil_state_depth_stencil_state_get_desc(
        object: &Self::DepthStencilState,
    ) -> direct3d_11::structures::DepthStencilDesc {
        direct3d_11::structures::DepthStencilDesc {
            depth_enable: Default::default(),
            depth_write_mask: Default::default(),
            depth_func: Default::default(),
            stencil_enable: Default::default(),
            stencil_read_mask: Default::default(),
            stencil_write_mask: Default::default(),
            front_face: direct3d_11::structures::DepthStencilopDesc {
                stencil_fail_op: Default::default(),
                stencil_depth_fail_op: Default::default(),
                stencil_pass_op: Default::default(),
                stencil_func: Default::default(),
            },
            back_face: direct3d_11::structures::DepthStencilopDesc {
                stencil_fail_op: Default::default(),
                stencil_depth_fail_op: Default::default(),
                stencil_pass_op: Default::default(),
                stencil_func: Default::default(),
            },
        }
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn depth_stencil_state_device_child_get_device(
        object: &Self::DepthStencilState,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn depth_stencil_state_device_child_get_private_data(
        object: &Self::DepthStencilState,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn depth_stencil_state_device_child_set_private_data(
        object: &Self::DepthStencilState,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn depth_stencil_state_device_child_set_private_data_interface(
        object: &Self::DepthStencilState,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn depth_stencil_state_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::DepthStencilState,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn depth_stencil_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::DepthStencilState,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DepthStencilView::GetDesc`: left out, it refuses.
    fn depth_stencil_view_depth_stencil_view_get_desc(
        object: &Self::DepthStencilView,
    ) -> direct3d_11::structures::DepthStencilViewDesc {
        direct3d_11::structures::DepthStencilViewDesc {
            format: Default::default(),
            view_dimension: Default::default(),
            flags: Default::default(),
            anonymous: direct3d_11::structures::DepthStencilViewDescAnonymous {
                texture_1d: direct3d_11::structures::Tex1DDsv {
                    mip_slice: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArrayDsv {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DDsv {
                    mip_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArrayDsv {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2dms: direct3d_11::structures::Tex2DmsDsv {
                    unused_field_nothing_to_define: Default::default(),
                },
                texture_2dms_array: direct3d_11::structures::Tex2DmsArrayDsv {
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn depth_stencil_view_view_get_resource(
        object: &Self::DepthStencilView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn depth_stencil_view_device_child_get_device(
        object: &Self::DepthStencilView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn depth_stencil_view_device_child_get_private_data(
        object: &Self::DepthStencilView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn depth_stencil_view_device_child_set_private_data(
        object: &Self::DepthStencilView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn depth_stencil_view_device_child_set_private_data_interface(
        object: &Self::DepthStencilView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn depth_stencil_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::DepthStencilView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn depth_stencil_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::DepthStencilView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device5::OpenSharedFence`: left out, it refuses.
    fn device_device5_open_shared_fence(
        object: &Self::Device,
        h_fence: component_object_model::structures::Handle,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device5::CreateFence`: left out, it refuses.
    fn device_device5_create_fence(
        object: &Self::Device,
        initial_value: u64,
        flags: direct3d_11::enumerations::FenceFlag,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device4::RegisterDeviceRemovedEvent`: left out, it refuses.
    fn device_device4_register_device_removed_event(
        object: &Self::Device,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device4::UnregisterDeviceRemoved`: left out, it refuses.
    fn device_device4_unregister_device_removed(object: &Self::Device, dw_cookie: u32) {}
    /// `ID3D11Device3::CreateTexture2D1`: left out, it refuses.
    fn device_device3_create_texture_2d1(
        object: &Self::Device,
        desc1: &direct3d_11::structures::Texture2DDesc1,
        initial_data: Option<&direct3d_11::structures::SubresourceData>,
    ) -> Result<ServedTexture2D<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::CreateTexture3D1`: left out, it refuses.
    fn device_device3_create_texture_3d1(
        object: &Self::Device,
        desc1: &direct3d_11::structures::Texture3DDesc1,
        initial_data: Option<&direct3d_11::structures::SubresourceData>,
    ) -> Result<ServedTexture3D<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::CreateRasterizerState2`: left out, it refuses.
    fn device_device3_create_rasterizer_state2(
        object: &Self::Device,
        rasterizer_desc: &direct3d_11::structures::RasterizerDesc2,
    ) -> Result<ServedRasterizerState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::CreateShaderResourceView1`: left out, it refuses.
    fn device_device3_create_shader_resource_view1(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc1: Option<&direct3d_11::structures::ShaderResourceViewDesc1>,
    ) -> Result<ServedShaderResourceView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::CreateUnorderedAccessView1`: left out, it refuses.
    fn device_device3_create_unordered_access_view1(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc1: Option<&direct3d_11::structures::UnorderedAccessViewDesc1>,
    ) -> Result<ServedUnorderedAccessView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::CreateRenderTargetView1`: left out, it refuses.
    fn device_device3_create_render_target_view1(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc1: Option<&direct3d_11::structures::RenderTargetViewDesc1>,
    ) -> Result<ServedRenderTargetView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::CreateQuery1`: left out, it refuses.
    fn device_device3_create_query1(
        object: &Self::Device,
        query_desc1: &direct3d_11::structures::QueryDesc1,
    ) -> Result<ServedQuery<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::GetImmediateContext3`: left out, it refuses.
    fn device_device3_get_immediate_context3(
        object: &Self::Device,
    ) -> Option<ServedDeviceContext<Self>> {
        None
    }
    /// `ID3D11Device3::CreateDeferredContext3`: left out, it refuses.
    fn device_device3_create_deferred_context3(
        object: &Self::Device,
        context_flags: u32,
    ) -> Result<ServedDeviceContext<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device3::WriteToSubresource`: left out, it refuses.
    fn device_device3_write_to_subresource(
        object: &Self::Device,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_box: Option<&direct3d_11::structures::Box>,
        src_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        src_row_pitch: u32,
        src_depth_pitch: u32,
    ) {
    }
    /// `ID3D11Device3::ReadFromSubresource`: left out, it refuses.
    fn device_device3_read_from_subresource(
        object: &Self::Device,
        dst_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        dst_row_pitch: u32,
        dst_depth_pitch: u32,
        src_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        src_subresource: u32,
        src_box: Option<&direct3d_11::structures::Box>,
    ) {
    }
    /// `ID3D11Device2::GetImmediateContext2`: left out, it refuses.
    fn device_device2_get_immediate_context2(
        object: &Self::Device,
    ) -> Option<ServedDeviceContext<Self>> {
        None
    }
    /// `ID3D11Device2::CreateDeferredContext2`: left out, it refuses.
    fn device_device2_create_deferred_context2(
        object: &Self::Device,
        context_flags: u32,
    ) -> Result<ServedDeviceContext<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device2::GetResourceTiling`: left out, it refuses.
    fn device_device2_get_resource_tiling(
        object: &Self::Device,
        tiled_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        first_subresource_tiling_to_get: u32,
    ) -> (
        u32,
        direct3d_11::structures::PackedMipDesc,
        direct3d_11::structures::TileShape,
        Vec<direct3d_11::structures::SubresourceTiling>,
    ) {
        (
            Default::default(),
            direct3d_11::structures::PackedMipDesc {
                num_standard_mips: Default::default(),
                num_packed_mips: Default::default(),
                num_tiles_for_packed_mips: Default::default(),
                start_tile_index_in_overall_resource: Default::default(),
            },
            direct3d_11::structures::TileShape {
                width_in_texels: Default::default(),
                height_in_texels: Default::default(),
                depth_in_texels: Default::default(),
            },
            Vec::new(),
        )
    }
    /// `ID3D11Device2::CheckMultisampleQualityLevels1`: left out, it refuses.
    fn device_device2_check_multisample_quality_levels1(
        object: &Self::Device,
        format: directx_graphics_infrastructure::enumerations::Format,
        sample_count: u32,
        flags: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device1::GetImmediateContext1`: left out, it refuses.
    fn device_device1_get_immediate_context1(
        object: &Self::Device,
    ) -> Option<ServedDeviceContext<Self>> {
        None
    }
    /// `ID3D11Device1::CreateDeferredContext1`: left out, it refuses.
    fn device_device1_create_deferred_context1(
        object: &Self::Device,
        context_flags: u32,
    ) -> Result<ServedDeviceContext<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device1::CreateBlendState1`: left out, it refuses.
    fn device_device1_create_blend_state1(
        object: &Self::Device,
        blend_state_desc: &direct3d_11::structures::BlendDesc1,
    ) -> Result<ServedBlendState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device1::CreateRasterizerState1`: left out, it refuses.
    fn device_device1_create_rasterizer_state1(
        object: &Self::Device,
        rasterizer_desc: &direct3d_11::structures::RasterizerDesc1,
    ) -> Result<ServedRasterizerState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device1::CreateDeviceContextState`: left out, it refuses.
    fn device_device1_create_device_context_state(
        object: &Self::Device,
        flags: u32,
        feature_levels: &[direct3d_common::enumerations::FeatureLevel],
        sdk_version: u32,
        emulated_interface: &component_object_model::structures::Guid,
    ) -> Result<
        (
            direct3d_common::enumerations::FeatureLevel,
            Option<ServedDeviceContextState<Self>>,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device1::OpenSharedResource1`: left out, it refuses.
    fn device_device1_open_shared_resource1(
        object: &Self::Device,
        h_resource: component_object_model::structures::Handle,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device1::OpenSharedResourceByName`: left out, it refuses.
    fn device_device1_open_shared_resource_by_name(
        object: &Self::Device,
        lp_name: &[u16],
        dw_desired_access: u32,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateBuffer`: left out, it refuses.
    fn device_device_create_buffer(
        object: &Self::Device,
        desc: &direct3d_11::structures::BufferDesc,
        initial_data: Option<&direct3d_11::structures::SubresourceData>,
    ) -> Result<ServedBuffer<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateTexture1D`: left out, it refuses.
    fn device_device_create_texture_1d(
        object: &Self::Device,
        desc: &direct3d_11::structures::Texture1DDesc,
        initial_data: &[direct3d_11::structures::SubresourceData],
    ) -> Result<ServedTexture1D<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateTexture2D`: left out, it refuses.
    fn device_device_create_texture_2d(
        object: &Self::Device,
        desc: &direct3d_11::structures::Texture2DDesc,
        initial_data: &[direct3d_11::structures::SubresourceData],
    ) -> Result<ServedTexture2D<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateTexture3D`: left out, it refuses.
    fn device_device_create_texture_3d(
        object: &Self::Device,
        desc: &direct3d_11::structures::Texture3DDesc,
        initial_data: &[direct3d_11::structures::SubresourceData],
    ) -> Result<ServedTexture3D<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateShaderResourceView`: left out, it refuses.
    fn device_device_create_shader_resource_view(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc: Option<&direct3d_11::structures::ShaderResourceViewDesc>,
    ) -> Result<ServedShaderResourceView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateUnorderedAccessView`: left out, it refuses.
    fn device_device_create_unordered_access_view(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc: Option<&direct3d_11::structures::UnorderedAccessViewDesc>,
    ) -> Result<ServedUnorderedAccessView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateRenderTargetView`: left out, it refuses.
    fn device_device_create_render_target_view(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc: Option<&direct3d_11::structures::RenderTargetViewDesc>,
    ) -> Result<ServedRenderTargetView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateDepthStencilView`: left out, it refuses.
    fn device_device_create_depth_stencil_view(
        object: &Self::Device,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc: Option<&direct3d_11::structures::DepthStencilViewDesc>,
    ) -> Result<ServedDepthStencilView<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateInputLayout`: left out, it refuses.
    fn device_device_create_input_layout(
        object: &Self::Device,
        input_element_descs: &[direct3d_11::structures::InputElementDesc],
        shader_bytecode_with_input_signature: &[u8],
    ) -> Result<ServedInputLayout<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateVertexShader`: left out, it refuses.
    fn device_device_create_vertex_shader(
        object: &Self::Device,
        shader_bytecode: &[u8],
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedVertexShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateGeometryShader`: left out, it refuses.
    fn device_device_create_geometry_shader(
        object: &Self::Device,
        shader_bytecode: &[u8],
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedGeometryShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateGeometryShaderWithStreamOutput`: left out, it refuses.
    fn device_device_create_geometry_shader_with_stream_output(
        object: &Self::Device,
        shader_bytecode: &[u8],
        so_declaration: &[direct3d_11::structures::SoDeclarationEntry],
        buffer_strides: &[u32],
        rasterized_stream: u32,
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedGeometryShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreatePixelShader`: left out, it refuses.
    fn device_device_create_pixel_shader(
        object: &Self::Device,
        shader_bytecode: &[u8],
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedPixelShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateHullShader`: left out, it refuses.
    fn device_device_create_hull_shader(
        object: &Self::Device,
        shader_bytecode: &[u8],
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedHullShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateDomainShader`: left out, it refuses.
    fn device_device_create_domain_shader(
        object: &Self::Device,
        shader_bytecode: &[u8],
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedDomainShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateComputeShader`: left out, it refuses.
    fn device_device_create_compute_shader(
        object: &Self::Device,
        shader_bytecode: &[u8],
        class_linkage: Option<&ServedClassLinkage<Self>>,
    ) -> Result<ServedComputeShader<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateClassLinkage`: left out, it refuses.
    fn device_device_create_class_linkage(
        object: &Self::Device,
    ) -> Result<ServedClassLinkage<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateBlendState`: left out, it refuses.
    fn device_device_create_blend_state(
        object: &Self::Device,
        blend_state_desc: &direct3d_11::structures::BlendDesc,
    ) -> Result<ServedBlendState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateDepthStencilState`: left out, it refuses.
    fn device_device_create_depth_stencil_state(
        object: &Self::Device,
        depth_stencil_desc: &direct3d_11::structures::DepthStencilDesc,
    ) -> Result<ServedDepthStencilState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateRasterizerState`: left out, it refuses.
    fn device_device_create_rasterizer_state(
        object: &Self::Device,
        rasterizer_desc: &direct3d_11::structures::RasterizerDesc,
    ) -> Result<ServedRasterizerState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateSamplerState`: left out, it refuses.
    fn device_device_create_sampler_state(
        object: &Self::Device,
        sampler_desc: &direct3d_11::structures::SamplerDesc,
    ) -> Result<ServedSamplerState<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateQuery`: left out, it refuses.
    fn device_device_create_query(
        object: &Self::Device,
        query_desc: &direct3d_11::structures::QueryDesc,
    ) -> Result<direct3d_11::QueryObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreatePredicate`: left out, it refuses.
    fn device_device_create_predicate(
        object: &Self::Device,
        predicate_desc: &direct3d_11::structures::QueryDesc,
    ) -> Result<ServedPredicate<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateCounter`: left out, it refuses.
    fn device_device_create_counter(
        object: &Self::Device,
        counter_desc: &direct3d_11::structures::CounterDesc,
    ) -> Result<ServedCounter<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CreateDeferredContext`: left out, it refuses.
    fn device_device_create_deferred_context(
        object: &Self::Device,
        context_flags: u32,
    ) -> Result<ServedDeviceContext<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::OpenSharedResource`: left out, it refuses.
    fn device_device_open_shared_resource(
        object: &Self::Device,
        h_resource: component_object_model::structures::Handle,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CheckFormatSupport`: left out, it refuses.
    fn device_device_check_format_support(
        object: &Self::Device,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CheckMultisampleQualityLevels`: left out, it refuses.
    fn device_device_check_multisample_quality_levels(
        object: &Self::Device,
        format: directx_graphics_infrastructure::enumerations::Format,
        sample_count: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CheckCounterInfo`: left out, it refuses.
    fn device_device_check_counter_info(
        object: &Self::Device,
    ) -> direct3d_11::structures::CounterInfo {
        direct3d_11::structures::CounterInfo {
            last_device_dependent_counter: Default::default(),
            num_simultaneous_counters: Default::default(),
            num_detectable_parallel_units: Default::default(),
        }
    }
    /// `ID3D11Device::CheckCounter`: left out, it refuses.
    fn device_device_check_counter(
        object: &Self::Device,
        desc: &direct3d_11::structures::CounterDesc,
        sz_name: Option<&std::ffi::CStr>,
        sz_units: Option<&std::ffi::CStr>,
        sz_description: Option<&std::ffi::CStr>,
    ) -> Result<
        (direct3d_11::enumerations::CounterType, u32),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::CheckFeatureSupport`: left out, it refuses.
    fn device_device_check_feature_support(
        object: &Self::Device,
        feature: direct3d_11::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::GetPrivateData`: left out, it refuses.
    fn device_device_get_private_data(
        object: &Self::Device,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::SetPrivateData`: left out, it refuses.
    fn device_device_set_private_data(
        object: &Self::Device,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::SetPrivateDataInterface`: left out, it refuses.
    fn device_device_set_private_data_interface(
        object: &Self::Device,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::GetFeatureLevel`: left out, it refuses.
    fn device_device_get_feature_level(
        object: &Self::Device,
    ) -> direct3d_common::enumerations::FeatureLevel {
        Default::default()
    }
    /// `ID3D11Device::GetCreationFlags`: left out, it refuses.
    fn device_device_get_creation_flags(object: &Self::Device) -> u32 {
        Default::default()
    }
    /// `ID3D11Device::GetDeviceRemovedReason`: left out, it refuses.
    fn device_device_get_device_removed_reason(
        object: &Self::Device,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::GetImmediateContext`: left out, it refuses.
    fn device_device_get_immediate_context(
        object: &Self::Device,
    ) -> Option<ServedDeviceContext<Self>> {
        None
    }
    /// `ID3D11Device::SetExceptionMode`: left out, it refuses.
    fn device_device_set_exception_mode(
        object: &Self::Device,
        raise_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Device::GetExceptionMode`: left out, it refuses.
    fn device_device_get_exception_mode(object: &Self::Device) -> u32 {
        Default::default()
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn device_directx_graphics_infrastructure_object_set_private_data(
        object: &Self::Device,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn device_directx_graphics_infrastructure_object_set_private_data_interface(
        object: &Self::Device,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn device_directx_graphics_infrastructure_object_get_private_data(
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
    fn device_directx_graphics_infrastructure_object_get_parent(
        object: &Self::Device,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::GetAdapter`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device_get_adapter(
        object: &Self::Device,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureAdapter<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::CreateSurface`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device_create_surface(
        object: &Self::Device,
        desc: &directx_graphics_infrastructure::structures::SurfaceDesc,
        num_surfaces: u32,
        usage: directx_graphics_infrastructure::enumerations::Usage,
        shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>,
    ) -> Result<
        Vec<Option<ServedDirectXGraphicsInfrastructureSurface<Self>>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::QueryResourceResidency`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device_query_resource_residency(
        object: &Self::Device,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::SetGPUThreadPriority`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device_set_gpu_thread_priority(
        object: &Self::Device,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::GetGPUThreadPriority`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device_get_gpu_thread_priority(
        object: &Self::Device,
    ) -> Result<i32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice1::SetMaximumFrameLatency`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device1_set_maximum_frame_latency(
        object: &Self::Device,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice1::GetMaximumFrameLatency`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device1_get_maximum_frame_latency(
        object: &Self::Device,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::OfferResources`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device2_offer_resources(
        object: &Self::Device,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::ReclaimResources`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device2_reclaim_resources(
        object: &Self::Device,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::EnqueueSetEvent`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device2_enqueue_set_event(
        object: &Self::Device,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice3::Trim`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device3_trim(object: &Self::Device) {}
    /// `IDXGIDevice4::OfferResources1`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device4_offer_resources1(
        object: &Self::Device,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice4::ReclaimResources1`: left out, it refuses.
    fn device_directx_graphics_infrastructure_device4_reclaim_resources1(
        object: &Self::Device,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Multithread::Enter`: left out, it refuses.
    fn device_multithread_enter(object: &Self::Device) {}
    /// `ID3D11Multithread::Leave`: left out, it refuses.
    fn device_multithread_leave(object: &Self::Device) {}
    /// `ID3D11Multithread::SetMultithreadProtected`: left out, it refuses.
    fn device_multithread_set_multithread_protected(
        object: &Self::Device,
        b_mt_protect: bool,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11Multithread::GetMultithreadProtected`: left out, it refuses.
    fn device_multithread_get_multithread_protected(object: &Self::Device) -> bool {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn device_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Device,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn device_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Device,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext4::Signal`: left out, it refuses.
    fn device_context_device_context4_signal(
        object: &Self::DeviceContext,
        fence: &ServedFence<Self>,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext4::Wait`: left out, it refuses.
    fn device_context_device_context4_wait(
        object: &Self::DeviceContext,
        fence: &ServedFence<Self>,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext3::Flush1`: left out, it refuses.
    fn device_context_device_context3_flush1(
        object: &Self::DeviceContext,
        context_type: direct3d_11::enumerations::ContextType,
        h_event: component_object_model::structures::Handle,
    ) {
    }
    /// `ID3D11DeviceContext3::SetHardwareProtectionState`: left out, it refuses.
    fn device_context_device_context3_set_hardware_protection_state(
        object: &Self::DeviceContext,
        hw_protection_enable: bool,
    ) {
    }
    /// `ID3D11DeviceContext3::GetHardwareProtectionState`: left out, it refuses.
    fn device_context_device_context3_get_hardware_protection_state(
        object: &Self::DeviceContext,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11DeviceContext2::UpdateTileMappings`: left out, it refuses.
    fn device_context_device_context2_update_tile_mappings(
        object: &Self::DeviceContext,
        tiled_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        tiled_resource_region_start_coordinates: &[direct3d_11::structures::TiledResourceCoordinate],
        tiled_resource_region_sizes: &[direct3d_11::structures::TileRegionSize],
        tile_pool: Option<&ServedBuffer<Self>>,
        range_flags: &[u32],
        tile_pool_start_offsets: &[u32],
        range_tile_counts: &[u32],
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext2::CopyTileMappings`: left out, it refuses.
    fn device_context_device_context2_copy_tile_mappings(
        object: &Self::DeviceContext,
        dest_tiled_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dest_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        source_tiled_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        source_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        tile_region_size: &direct3d_11::structures::TileRegionSize,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext2::CopyTiles`: left out, it refuses.
    fn device_context_device_context2_copy_tiles(
        object: &Self::DeviceContext,
        tiled_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        tile_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        tile_region_size: &direct3d_11::structures::TileRegionSize,
        buffer: &ServedBuffer<Self>,
        buffer_start_offset_in_bytes: u64,
        flags: u32,
    ) {
    }
    /// `ID3D11DeviceContext2::UpdateTiles`: left out, it refuses.
    fn device_context_device_context2_update_tiles(
        object: &Self::DeviceContext,
        dest_tiled_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dest_tile_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        dest_tile_region_size: &direct3d_11::structures::TileRegionSize,
        source_tile_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        flags: u32,
    ) {
    }
    /// `ID3D11DeviceContext2::ResizeTilePool`: left out, it refuses.
    fn device_context_device_context2_resize_tile_pool(
        object: &Self::DeviceContext,
        tile_pool: &ServedBuffer<Self>,
        new_size_in_bytes: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext2::TiledResourceBarrier`: left out, it refuses.
    fn device_context_device_context2_tiled_resource_barrier(
        object: &Self::DeviceContext,
        tiled_resource_or_view_access_before_barrier: Option<
            direct3d_11::DeviceChildRef<'_, Served<Self>>,
        >,
        tiled_resource_or_view_access_after_barrier: Option<
            direct3d_11::DeviceChildRef<'_, Served<Self>>,
        >,
    ) {
    }
    /// `ID3D11DeviceContext2::IsAnnotationEnabled`: left out, it refuses.
    fn device_context_device_context2_is_annotation_enabled(object: &Self::DeviceContext) -> bool {
        Default::default()
    }
    /// `ID3D11DeviceContext2::SetMarkerInt`: left out, it refuses.
    fn device_context_device_context2_set_marker_int(
        object: &Self::DeviceContext,
        label: &[u16],
        data: i32,
    ) {
    }
    /// `ID3D11DeviceContext2::BeginEventInt`: left out, it refuses.
    fn device_context_device_context2_begin_event_int(
        object: &Self::DeviceContext,
        label: &[u16],
        data: i32,
    ) {
    }
    /// `ID3D11DeviceContext2::EndEvent`: left out, it refuses.
    fn device_context_device_context2_end_event(object: &Self::DeviceContext) {}
    /// `ID3D11DeviceContext1::CopySubresourceRegion1`: left out, it refuses.
    fn device_context_device_context1_copy_subresource_region1(
        object: &Self::DeviceContext,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        src_subresource: u32,
        src_box: Option<&direct3d_11::structures::Box>,
        copy_flags: u32,
    ) {
    }
    /// `ID3D11DeviceContext1::UpdateSubresource1`: left out, it refuses.
    fn device_context_device_context1_update_subresource1(
        object: &Self::DeviceContext,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_box: Option<&direct3d_11::structures::Box>,
        src_data: &[u8],
        src_row_pitch: u32,
        src_depth_pitch: u32,
        copy_flags: u32,
    ) {
    }
    /// `ID3D11DeviceContext1::DiscardResource`: left out, it refuses.
    fn device_context_device_context1_discard_resource(
        object: &Self::DeviceContext,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext1::DiscardView`: left out, it refuses.
    fn device_context_device_context1_discard_view(
        object: &Self::DeviceContext,
        resource_view: direct3d_11::ViewRef<'_, Served<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext1::VSSetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_vs_set_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext1::HSSetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_hs_set_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext1::DSSetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_ds_set_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext1::GSSetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_gs_set_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext1::PSSetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_ps_set_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext1::CSSetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_cs_set_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext1::VSGetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_vs_get_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext1::HSGetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_hs_get_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext1::DSGetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_ds_get_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext1::GSGetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_gs_get_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext1::PSGetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_ps_get_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext1::CSGetConstantBuffers1`: left out, it refuses.
    fn device_context_device_context1_cs_get_constant_buffers1(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext1::SwapDeviceContextState`: left out, it refuses.
    fn device_context_device_context1_swap_device_context_state(
        object: &Self::DeviceContext,
        state: &ServedDeviceContextState<Self>,
    ) -> Option<ServedDeviceContextState<Self>> {
        None
    }
    /// `ID3D11DeviceContext1::ClearView`: left out, it refuses.
    fn device_context_device_context1_clear_view(
        object: &Self::DeviceContext,
        view: direct3d_11::ViewRef<'_, Served<Self>>,
        color: &[f32; direct3d_11::constants::DEVICE_CONTEXT1_CLEAR_VIEW_COLOR_LENGTH],
        rect: &[component_object_model::structures::Rect],
    ) {
    }
    /// `ID3D11DeviceContext1::DiscardView1`: left out, it refuses.
    fn device_context_device_context1_discard_view1(
        object: &Self::DeviceContext,
        resource_view: direct3d_11::ViewRef<'_, Served<Self>>,
        rects: &[component_object_model::structures::Rect],
    ) {
    }
    /// `ID3D11DeviceContext::VSSetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_vs_set_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::PSSetShaderResources`: left out, it refuses.
    fn device_context_device_context_ps_set_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        shader_resource_views: &[Option<&ServedShaderResourceView<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::PSSetShader`: left out, it refuses.
    fn device_context_device_context_ps_set_shader(
        object: &Self::DeviceContext,
        pixel_shader: Option<&ServedPixelShader<Self>>,
        class_instances: &[Option<&ServedClassInstance<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::PSSetSamplers`: left out, it refuses.
    fn device_context_device_context_ps_set_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        samplers: &[Option<&ServedSamplerState<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::VSSetShader`: left out, it refuses.
    fn device_context_device_context_vs_set_shader(
        object: &Self::DeviceContext,
        vertex_shader: Option<&ServedVertexShader<Self>>,
        class_instances: &[Option<&ServedClassInstance<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::DrawIndexed`: left out, it refuses.
    fn device_context_device_context_draw_indexed(
        object: &Self::DeviceContext,
        index_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
    ) {
    }
    /// `ID3D11DeviceContext::Draw`: left out, it refuses.
    fn device_context_device_context_draw(
        object: &Self::DeviceContext,
        vertex_count: u32,
        start_vertex_location: u32,
    ) {
    }
    /// `ID3D11DeviceContext::Map`: left out, it refuses.
    fn device_context_device_context_map(
        object: &Self::DeviceContext,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        subresource: u32,
        map_type: direct3d_11::enumerations::Map,
        map_flags: u32,
    ) -> Result<
        direct3d_11::structures::MappedSubresource<Self::Mapped>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext::Unmap`: left out, it refuses.
    fn device_context_device_context_unmap(
        object: &Self::DeviceContext,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        subresource: u32,
    ) {
    }
    /// `ID3D11DeviceContext::PSSetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_ps_set_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::IASetInputLayout`: left out, it refuses.
    fn device_context_device_context_ia_set_input_layout(
        object: &Self::DeviceContext,
        input_layout: Option<&ServedInputLayout<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext::IASetVertexBuffers`: left out, it refuses.
    fn device_context_device_context_ia_set_vertex_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        vertex_buffers: &[Option<&ServedBuffer<Self>>],
        strides: &[u32],
        offsets: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext::IASetIndexBuffer`: left out, it refuses.
    fn device_context_device_context_ia_set_index_buffer(
        object: &Self::DeviceContext,
        index_buffer: Option<&ServedBuffer<Self>>,
        format: directx_graphics_infrastructure::enumerations::Format,
        offset: u32,
    ) {
    }
    /// `ID3D11DeviceContext::DrawIndexedInstanced`: left out, it refuses.
    fn device_context_device_context_draw_indexed_instanced(
        object: &Self::DeviceContext,
        index_count_per_instance: u32,
        instance_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
        start_instance_location: u32,
    ) {
    }
    /// `ID3D11DeviceContext::DrawInstanced`: left out, it refuses.
    fn device_context_device_context_draw_instanced(
        object: &Self::DeviceContext,
        vertex_count_per_instance: u32,
        instance_count: u32,
        start_vertex_location: u32,
        start_instance_location: u32,
    ) {
    }
    /// `ID3D11DeviceContext::GSSetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_gs_set_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::GSSetShader`: left out, it refuses.
    fn device_context_device_context_gs_set_shader(
        object: &Self::DeviceContext,
        shader: Option<&ServedGeometryShader<Self>>,
        class_instances: &[Option<&ServedClassInstance<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::IASetPrimitiveTopology`: left out, it refuses.
    fn device_context_device_context_ia_set_primitive_topology(
        object: &Self::DeviceContext,
        topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
    }
    /// `ID3D11DeviceContext::VSSetShaderResources`: left out, it refuses.
    fn device_context_device_context_vs_set_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        shader_resource_views: &[Option<&ServedShaderResourceView<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::VSSetSamplers`: left out, it refuses.
    fn device_context_device_context_vs_set_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        samplers: &[Option<&ServedSamplerState<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::Begin`: left out, it refuses.
    fn device_context_device_context_begin(
        object: &Self::DeviceContext,
        async_: direct3d_11::AsynchronousRef<'_, Served<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext::End`: left out, it refuses.
    fn device_context_device_context_end(
        object: &Self::DeviceContext,
        async_: direct3d_11::AsynchronousRef<'_, Served<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext::GetData`: left out, it refuses.
    fn device_context_device_context_get_data(
        object: &Self::DeviceContext,
        async_: direct3d_11::AsynchronousRef<'_, Served<Self>>,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
        get_data_flags: u32,
    ) -> Result<bool, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceContext::SetPredication`: left out, it refuses.
    fn device_context_device_context_set_predication(
        object: &Self::DeviceContext,
        predicate: Option<&ServedPredicate<Self>>,
        predicate_value: bool,
    ) {
    }
    /// `ID3D11DeviceContext::GSSetShaderResources`: left out, it refuses.
    fn device_context_device_context_gs_set_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        shader_resource_views: &[Option<&ServedShaderResourceView<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::GSSetSamplers`: left out, it refuses.
    fn device_context_device_context_gs_set_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        samplers: &[Option<&ServedSamplerState<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::OMSetRenderTargets`: left out, it refuses.
    fn device_context_device_context_om_set_render_targets(
        object: &Self::DeviceContext,
        render_target_views: &[Option<&ServedRenderTargetView<Self>>],
        depth_stencil_view: Option<&ServedDepthStencilView<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews`: left out, it refuses.
    fn device_context_device_context_om_set_render_targets_and_unordered_access_views(
        object: &Self::DeviceContext,
        render_target_views: Option<&[Option<&ServedRenderTargetView<Self>>]>,
        depth_stencil_view: Option<&ServedDepthStencilView<Self>>,
        uav_start_slot: u32,
        unordered_access_views: Option<&[Option<&ServedUnorderedAccessView<Self>>]>,
        uav_initial_counts: Option<&[u32]>,
    ) {
    }
    /// `ID3D11DeviceContext::OMSetBlendState`: left out, it refuses.
    fn device_context_device_context_om_set_blend_state(
        object: &Self::DeviceContext,
        blend_state: Option<&ServedBlendState<Self>>,
        blend_factor: Option<
            &[f32; direct3d_11::constants::DEVICE_CONTEXT_OM_SET_BLEND_STATE_BLEND_FACTOR_LENGTH],
        >,
        sample_mask: u32,
    ) {
    }
    /// `ID3D11DeviceContext::OMSetDepthStencilState`: left out, it refuses.
    fn device_context_device_context_om_set_depth_stencil_state(
        object: &Self::DeviceContext,
        depth_stencil_state: Option<&ServedDepthStencilState<Self>>,
        stencil_ref: u32,
    ) {
    }
    /// `ID3D11DeviceContext::SOSetTargets`: left out, it refuses.
    fn device_context_device_context_so_set_targets(
        object: &Self::DeviceContext,
        so_targets: &[Option<&ServedBuffer<Self>>],
        offsets: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext::DrawAuto`: left out, it refuses.
    fn device_context_device_context_draw_auto(object: &Self::DeviceContext) {}
    /// `ID3D11DeviceContext::DrawIndexedInstancedIndirect`: left out, it refuses.
    fn device_context_device_context_draw_indexed_instanced_indirect(
        object: &Self::DeviceContext,
        buffer_for_args: &ServedBuffer<Self>,
        aligned_byte_offset_for_args: u32,
    ) {
    }
    /// `ID3D11DeviceContext::DrawInstancedIndirect`: left out, it refuses.
    fn device_context_device_context_draw_instanced_indirect(
        object: &Self::DeviceContext,
        buffer_for_args: &ServedBuffer<Self>,
        aligned_byte_offset_for_args: u32,
    ) {
    }
    /// `ID3D11DeviceContext::Dispatch`: left out, it refuses.
    fn device_context_device_context_dispatch(
        object: &Self::DeviceContext,
        thread_group_count_x: u32,
        thread_group_count_y: u32,
        thread_group_count_z: u32,
    ) {
    }
    /// `ID3D11DeviceContext::DispatchIndirect`: left out, it refuses.
    fn device_context_device_context_dispatch_indirect(
        object: &Self::DeviceContext,
        buffer_for_args: &ServedBuffer<Self>,
        aligned_byte_offset_for_args: u32,
    ) {
    }
    /// `ID3D11DeviceContext::RSSetState`: left out, it refuses.
    fn device_context_device_context_rs_set_state(
        object: &Self::DeviceContext,
        rasterizer_state: Option<&ServedRasterizerState<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext::RSSetViewports`: left out, it refuses.
    fn device_context_device_context_rs_set_viewports(
        object: &Self::DeviceContext,
        viewports: &[direct3d_11::structures::Viewport],
    ) {
    }
    /// `ID3D11DeviceContext::RSSetScissorRects`: left out, it refuses.
    fn device_context_device_context_rs_set_scissor_rects(
        object: &Self::DeviceContext,
        rects: &[component_object_model::structures::Rect],
    ) {
    }
    /// `ID3D11DeviceContext::CopySubresourceRegion`: left out, it refuses.
    fn device_context_device_context_copy_subresource_region(
        object: &Self::DeviceContext,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        src_subresource: u32,
        src_box: Option<&direct3d_11::structures::Box>,
    ) {
    }
    /// `ID3D11DeviceContext::CopyResource`: left out, it refuses.
    fn device_context_device_context_copy_resource(
        object: &Self::DeviceContext,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        src_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
    ) {
    }
    /// `ID3D11DeviceContext::UpdateSubresource`: left out, it refuses.
    fn device_context_device_context_update_subresource(
        object: &Self::DeviceContext,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        dst_box: Option<&direct3d_11::structures::Box>,
        src_data: &[u8],
        src_row_pitch: u32,
        src_depth_pitch: u32,
    ) {
    }
    /// `ID3D11DeviceContext::CopyStructureCount`: left out, it refuses.
    fn device_context_device_context_copy_structure_count(
        object: &Self::DeviceContext,
        dst_buffer: &ServedBuffer<Self>,
        dst_aligned_byte_offset: u32,
        src_view: &ServedUnorderedAccessView<Self>,
    ) {
    }
    /// `ID3D11DeviceContext::ClearRenderTargetView`: left out, it refuses.
    fn device_context_device_context_clear_render_target_view(
        object: &Self::DeviceContext,
        render_target_view: &ServedRenderTargetView<Self>,
        color_rgba: &[f32; direct3d_11::constants::DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW_COLOR_RGBA_LENGTH],
    ) {
    }
    /// `ID3D11DeviceContext::ClearUnorderedAccessViewUint`: left out, it refuses.
    fn device_context_device_context_clear_unordered_access_view_uint(
        object: &Self::DeviceContext,
        unordered_access_view: &ServedUnorderedAccessView<Self>,
        values: &[u32; direct3d_11::constants::DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_UINT_VALUES_LENGTH],
    ) {
    }
    /// `ID3D11DeviceContext::ClearUnorderedAccessViewFloat`: left out, it refuses.
    fn device_context_device_context_clear_unordered_access_view_float(
        object: &Self::DeviceContext,
        unordered_access_view: &ServedUnorderedAccessView<Self>,
        values: &[f32; direct3d_11::constants::DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT_VALUES_LENGTH],
    ) {
    }
    /// `ID3D11DeviceContext::ClearDepthStencilView`: left out, it refuses.
    fn device_context_device_context_clear_depth_stencil_view(
        object: &Self::DeviceContext,
        depth_stencil_view: &ServedDepthStencilView<Self>,
        clear_flags: u32,
        depth: f32,
        stencil: u8,
    ) {
    }
    /// `ID3D11DeviceContext::GenerateMips`: left out, it refuses.
    fn device_context_device_context_generate_mips(
        object: &Self::DeviceContext,
        shader_resource_view: &ServedShaderResourceView<Self>,
    ) {
    }
    /// `ID3D11DeviceContext::SetResourceMinLOD`: left out, it refuses.
    fn device_context_device_context_set_resource_min_lod(
        object: &Self::DeviceContext,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        min_lod: f32,
    ) {
    }
    /// `ID3D11DeviceContext::GetResourceMinLOD`: left out, it refuses.
    fn device_context_device_context_get_resource_min_lod(
        object: &Self::DeviceContext,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
    ) -> f32 {
        Default::default()
    }
    /// `ID3D11DeviceContext::ResolveSubresource`: left out, it refuses.
    fn device_context_device_context_resolve_subresource(
        object: &Self::DeviceContext,
        dst_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        dst_subresource: u32,
        src_resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        src_subresource: u32,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) {
    }
    /// `ID3D11DeviceContext::ExecuteCommandList`: left out, it refuses.
    fn device_context_device_context_execute_command_list(
        object: &Self::DeviceContext,
        command_list: &ServedCommandList<Self>,
        restore_context_state: bool,
    ) {
    }
    /// `ID3D11DeviceContext::HSSetShaderResources`: left out, it refuses.
    fn device_context_device_context_hs_set_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        shader_resource_views: &[Option<&ServedShaderResourceView<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::HSSetShader`: left out, it refuses.
    fn device_context_device_context_hs_set_shader(
        object: &Self::DeviceContext,
        hull_shader: Option<&ServedHullShader<Self>>,
        class_instances: &[Option<&ServedClassInstance<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::HSSetSamplers`: left out, it refuses.
    fn device_context_device_context_hs_set_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        samplers: &[Option<&ServedSamplerState<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::HSSetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_hs_set_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::DSSetShaderResources`: left out, it refuses.
    fn device_context_device_context_ds_set_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        shader_resource_views: &[Option<&ServedShaderResourceView<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::DSSetShader`: left out, it refuses.
    fn device_context_device_context_ds_set_shader(
        object: &Self::DeviceContext,
        domain_shader: Option<&ServedDomainShader<Self>>,
        class_instances: &[Option<&ServedClassInstance<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::DSSetSamplers`: left out, it refuses.
    fn device_context_device_context_ds_set_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        samplers: &[Option<&ServedSamplerState<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::DSSetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_ds_set_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::CSSetShaderResources`: left out, it refuses.
    fn device_context_device_context_cs_set_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        shader_resource_views: &[Option<&ServedShaderResourceView<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::CSSetUnorderedAccessViews`: left out, it refuses.
    fn device_context_device_context_cs_set_unordered_access_views(
        object: &Self::DeviceContext,
        start_slot: u32,
        unordered_access_views: &[Option<&ServedUnorderedAccessView<Self>>],
        uav_initial_counts: &[u32],
    ) {
    }
    /// `ID3D11DeviceContext::CSSetShader`: left out, it refuses.
    fn device_context_device_context_cs_set_shader(
        object: &Self::DeviceContext,
        compute_shader: Option<&ServedComputeShader<Self>>,
        class_instances: &[Option<&ServedClassInstance<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::CSSetSamplers`: left out, it refuses.
    fn device_context_device_context_cs_set_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        samplers: &[Option<&ServedSamplerState<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::CSSetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_cs_set_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        constant_buffers: &[Option<&ServedBuffer<Self>>],
    ) {
    }
    /// `ID3D11DeviceContext::VSGetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_vs_get_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::PSGetShaderResources`: left out, it refuses.
    fn device_context_device_context_ps_get_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<ServedShaderResourceView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::PSGetShader`: left out, it refuses.
    fn device_context_device_context_ps_get_shader(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedPixelShader<Self>>,
        Vec<Option<ServedClassInstance<Self>>>,
    ) {
        (None, Vec::new())
    }
    /// `ID3D11DeviceContext::PSGetSamplers`: left out, it refuses.
    fn device_context_device_context_ps_get_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<ServedSamplerState<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::VSGetShader`: left out, it refuses.
    fn device_context_device_context_vs_get_shader(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedVertexShader<Self>>,
        Vec<Option<ServedClassInstance<Self>>>,
    ) {
        (None, Vec::new())
    }
    /// `ID3D11DeviceContext::PSGetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_ps_get_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::IAGetInputLayout`: left out, it refuses.
    fn device_context_device_context_ia_get_input_layout(
        object: &Self::DeviceContext,
    ) -> Option<ServedInputLayout<Self>> {
        None
    }
    /// `ID3D11DeviceContext::IAGetVertexBuffers`: left out, it refuses.
    fn device_context_device_context_ia_get_vertex_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> (Vec<Option<ServedBuffer<Self>>>, Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new(), Vec::new())
    }
    /// `ID3D11DeviceContext::IAGetIndexBuffer`: left out, it refuses.
    fn device_context_device_context_ia_get_index_buffer(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedBuffer<Self>>,
        directx_graphics_infrastructure::enumerations::Format,
        u32,
    ) {
        (None, Default::default(), Default::default())
    }
    /// `ID3D11DeviceContext::GSGetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_gs_get_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::GSGetShader`: left out, it refuses.
    fn device_context_device_context_gs_get_shader(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedGeometryShader<Self>>,
        Vec<Option<ServedClassInstance<Self>>>,
    ) {
        (None, Vec::new())
    }
    /// `ID3D11DeviceContext::IAGetPrimitiveTopology`: left out, it refuses.
    fn device_context_device_context_ia_get_primitive_topology(
        object: &Self::DeviceContext,
    ) -> direct3d_common::enumerations::PrimitiveTopology {
        Default::default()
    }
    /// `ID3D11DeviceContext::VSGetShaderResources`: left out, it refuses.
    fn device_context_device_context_vs_get_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<ServedShaderResourceView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::VSGetSamplers`: left out, it refuses.
    fn device_context_device_context_vs_get_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<ServedSamplerState<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::GetPredication`: left out, it refuses.
    fn device_context_device_context_get_predication(
        object: &Self::DeviceContext,
    ) -> (Option<ServedPredicate<Self>>, bool) {
        (None, Default::default())
    }
    /// `ID3D11DeviceContext::GSGetShaderResources`: left out, it refuses.
    fn device_context_device_context_gs_get_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<ServedShaderResourceView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::GSGetSamplers`: left out, it refuses.
    fn device_context_device_context_gs_get_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<ServedSamplerState<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::OMGetRenderTargets`: left out, it refuses.
    fn device_context_device_context_om_get_render_targets(
        object: &Self::DeviceContext,
        num_views: u32,
    ) -> (
        Vec<Option<ServedRenderTargetView<Self>>>,
        Option<ServedDepthStencilView<Self>>,
    ) {
        (Vec::new(), None)
    }
    /// `ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews`: left out, it refuses.
    fn device_context_device_context_om_get_render_targets_and_unordered_access_views(
        object: &Self::DeviceContext,
        num_rt_vs: u32,
        uav_start_slot: u32,
        num_ua_vs: u32,
    ) -> (
        Vec<Option<ServedRenderTargetView<Self>>>,
        Option<ServedDepthStencilView<Self>>,
        Vec<Option<ServedUnorderedAccessView<Self>>>,
    ) {
        (Vec::new(), None, Vec::new())
    }
    /// `ID3D11DeviceContext::OMGetBlendState`: left out, it refuses.
    fn device_context_device_context_om_get_blend_state(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedBlendState<Self>>,
        [f32; direct3d_11::constants::DEVICE_CONTEXT_OM_GET_BLEND_STATE_BLEND_FACTOR_LENGTH],
        u32,
    ) {
        (
            None,
            core::array::from_fn(|_| Default::default()),
            Default::default(),
        )
    }
    /// `ID3D11DeviceContext::OMGetDepthStencilState`: left out, it refuses.
    fn device_context_device_context_om_get_depth_stencil_state(
        object: &Self::DeviceContext,
    ) -> (Option<ServedDepthStencilState<Self>>, u32) {
        (None, Default::default())
    }
    /// `ID3D11DeviceContext::SOGetTargets`: left out, it refuses.
    fn device_context_device_context_so_get_targets(
        object: &Self::DeviceContext,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::RSGetState`: left out, it refuses.
    fn device_context_device_context_rs_get_state(
        object: &Self::DeviceContext,
    ) -> Option<ServedRasterizerState<Self>> {
        None
    }
    /// `ID3D11DeviceContext::RSGetViewports`: left out, it refuses.
    fn device_context_device_context_rs_get_viewports(
        object: &Self::DeviceContext,
    ) -> Vec<direct3d_11::structures::Viewport> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::RSGetScissorRects`: left out, it refuses.
    fn device_context_device_context_rs_get_scissor_rects(
        object: &Self::DeviceContext,
    ) -> Vec<component_object_model::structures::Rect> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::HSGetShaderResources`: left out, it refuses.
    fn device_context_device_context_hs_get_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<ServedShaderResourceView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::HSGetShader`: left out, it refuses.
    fn device_context_device_context_hs_get_shader(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedHullShader<Self>>,
        Vec<Option<ServedClassInstance<Self>>>,
    ) {
        (None, Vec::new())
    }
    /// `ID3D11DeviceContext::HSGetSamplers`: left out, it refuses.
    fn device_context_device_context_hs_get_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<ServedSamplerState<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::HSGetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_hs_get_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::DSGetShaderResources`: left out, it refuses.
    fn device_context_device_context_ds_get_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<ServedShaderResourceView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::DSGetShader`: left out, it refuses.
    fn device_context_device_context_ds_get_shader(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedDomainShader<Self>>,
        Vec<Option<ServedClassInstance<Self>>>,
    ) {
        (None, Vec::new())
    }
    /// `ID3D11DeviceContext::DSGetSamplers`: left out, it refuses.
    fn device_context_device_context_ds_get_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<ServedSamplerState<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::DSGetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_ds_get_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::CSGetShaderResources`: left out, it refuses.
    fn device_context_device_context_cs_get_shader_resources(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<ServedShaderResourceView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::CSGetUnorderedAccessViews`: left out, it refuses.
    fn device_context_device_context_cs_get_unordered_access_views(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_ua_vs: u32,
    ) -> Vec<Option<ServedUnorderedAccessView<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::CSGetShader`: left out, it refuses.
    fn device_context_device_context_cs_get_shader(
        object: &Self::DeviceContext,
    ) -> (
        Option<ServedComputeShader<Self>>,
        Vec<Option<ServedClassInstance<Self>>>,
    ) {
        (None, Vec::new())
    }
    /// `ID3D11DeviceContext::CSGetSamplers`: left out, it refuses.
    fn device_context_device_context_cs_get_samplers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<ServedSamplerState<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::CSGetConstantBuffers`: left out, it refuses.
    fn device_context_device_context_cs_get_constant_buffers(
        object: &Self::DeviceContext,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<ServedBuffer<Self>>> {
        Vec::new()
    }
    /// `ID3D11DeviceContext::ClearState`: left out, it refuses.
    fn device_context_device_context_clear_state(object: &Self::DeviceContext) {}
    /// `ID3D11DeviceContext::Flush`: left out, it refuses.
    fn device_context_device_context_flush(object: &Self::DeviceContext) {}
    /// `ID3D11DeviceContext::GetType`: left out, it refuses.
    fn device_context_device_context_get_type(
        object: &Self::DeviceContext,
    ) -> direct3d_11::enumerations::DeviceContextType {
        Default::default()
    }
    /// `ID3D11DeviceContext::GetContextFlags`: left out, it refuses.
    fn device_context_device_context_get_context_flags(object: &Self::DeviceContext) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceContext::FinishCommandList`: left out, it refuses.
    fn device_context_device_context_finish_command_list(
        object: &Self::DeviceContext,
        restore_deferred_context_state: bool,
    ) -> Result<ServedCommandList<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn device_context_device_child_get_device(
        object: &Self::DeviceContext,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn device_context_device_child_get_private_data(
        object: &Self::DeviceContext,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn device_context_device_child_set_private_data(
        object: &Self::DeviceContext,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn device_context_device_child_set_private_data_interface(
        object: &Self::DeviceContext,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Multithread::Enter`: left out, it refuses.
    fn device_context_multithread_enter(object: &Self::DeviceContext) {}
    /// `ID3D11Multithread::Leave`: left out, it refuses.
    fn device_context_multithread_leave(object: &Self::DeviceContext) {}
    /// `ID3D11Multithread::SetMultithreadProtected`: left out, it refuses.
    fn device_context_multithread_set_multithread_protected(
        object: &Self::DeviceContext,
        b_mt_protect: bool,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11Multithread::GetMultithreadProtected`: left out, it refuses.
    fn device_context_multithread_get_multithread_protected(object: &Self::DeviceContext) -> bool {
        Default::default()
    }
    /// `ID3DUserDefinedAnnotation::BeginEvent`: left out, it refuses.
    fn device_context_user_defined_annotation_begin_event(
        object: &Self::DeviceContext,
        name: &[u16],
    ) -> i32 {
        Default::default()
    }
    /// `ID3DUserDefinedAnnotation::EndEvent`: left out, it refuses.
    fn device_context_user_defined_annotation_end_event(object: &Self::DeviceContext) -> i32 {
        Default::default()
    }
    /// `ID3DUserDefinedAnnotation::SetMarker`: left out, it refuses.
    fn device_context_user_defined_annotation_set_marker(
        object: &Self::DeviceContext,
        name: &[u16],
    ) {
    }
    /// `ID3DUserDefinedAnnotation::GetStatus`: left out, it refuses.
    fn device_context_user_defined_annotation_get_status(object: &Self::DeviceContext) -> bool {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn device_context_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::DeviceContext,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn device_context_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::DeviceContext,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn domain_shader_device_child_get_device(
        object: &Self::DomainShader,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn domain_shader_device_child_get_private_data(
        object: &Self::DomainShader,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn domain_shader_device_child_set_private_data(
        object: &Self::DomainShader,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn domain_shader_device_child_set_private_data_interface(
        object: &Self::DomainShader,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn domain_shader_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::DomainShader,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn domain_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::DomainShader,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Fence::CreateSharedHandle`: left out, it refuses.
    fn fence_fence_create_shared_handle(
        object: &Self::Fence,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Fence::GetCompletedValue`: left out, it refuses.
    fn fence_fence_get_completed_value(object: &Self::Fence) -> u64 {
        Default::default()
    }
    /// `ID3D11Fence::SetEventOnCompletion`: left out, it refuses.
    fn fence_fence_set_event_on_completion(
        object: &Self::Fence,
        value: u64,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn fence_device_child_get_device(object: &Self::Fence) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn fence_device_child_get_private_data(
        object: &Self::Fence,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn fence_device_child_set_private_data(
        object: &Self::Fence,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn fence_device_child_set_private_data_interface(
        object: &Self::Fence,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn fence_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Fence,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn fence_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Fence,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn geometry_shader_device_child_get_device(
        object: &Self::GeometryShader,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn geometry_shader_device_child_get_private_data(
        object: &Self::GeometryShader,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn geometry_shader_device_child_set_private_data(
        object: &Self::GeometryShader,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn geometry_shader_device_child_set_private_data_interface(
        object: &Self::GeometryShader,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn geometry_shader_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::GeometryShader,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn geometry_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::GeometryShader,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn hull_shader_device_child_get_device(
        object: &Self::HullShader,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn hull_shader_device_child_get_private_data(
        object: &Self::HullShader,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn hull_shader_device_child_set_private_data(
        object: &Self::HullShader,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn hull_shader_device_child_set_private_data_interface(
        object: &Self::HullShader,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn hull_shader_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::HullShader,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn hull_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::HullShader,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::SetMessageCountLimit`: left out, it refuses.
    fn info_queue_info_queue_set_message_count_limit(
        object: &Self::InfoQueue,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::ClearStoredMessages`: left out, it refuses.
    fn info_queue_info_queue_clear_stored_messages(object: &Self::InfoQueue) {}
    /// `ID3D11InfoQueue::GetMessage`: left out, it refuses.
    fn info_queue_info_queue_get_message(
        object: &Self::InfoQueue,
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
    /// `ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_get_num_messages_allowed_by_storage_filter(
        object: &Self::InfoQueue,
    ) -> u64 {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_get_num_messages_denied_by_storage_filter(
        object: &Self::InfoQueue,
    ) -> u64 {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetNumStoredMessages`: left out, it refuses.
    fn info_queue_info_queue_get_num_stored_messages(object: &Self::InfoQueue) -> u64 {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_get_num_stored_messages_allowed_by_retrieval_filter(
        object: &Self::InfoQueue,
    ) -> u64 {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit`: left out, it refuses.
    fn info_queue_info_queue_get_num_messages_discarded_by_message_count_limit(
        object: &Self::InfoQueue,
    ) -> u64 {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetMessageCountLimit`: left out, it refuses.
    fn info_queue_info_queue_get_message_count_limit(object: &Self::InfoQueue) -> u64 {
        Default::default()
    }
    /// `ID3D11InfoQueue::AddStorageFilterEntries`: left out, it refuses.
    fn info_queue_info_queue_add_storage_filter_entries(
        object: &Self::InfoQueue,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::GetStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_get_storage_filter(
        object: &Self::InfoQueue,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::ClearStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_clear_storage_filter(object: &Self::InfoQueue) {}
    /// `ID3D11InfoQueue::PushEmptyStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_empty_storage_filter(
        object: &Self::InfoQueue,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::PushCopyOfStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_copy_of_storage_filter(
        object: &Self::InfoQueue,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::PushStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_push_storage_filter(
        object: &Self::InfoQueue,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::PopStorageFilter`: left out, it refuses.
    fn info_queue_info_queue_pop_storage_filter(object: &Self::InfoQueue) {}
    /// `ID3D11InfoQueue::GetStorageFilterStackSize`: left out, it refuses.
    fn info_queue_info_queue_get_storage_filter_stack_size(object: &Self::InfoQueue) -> u32 {
        Default::default()
    }
    /// `ID3D11InfoQueue::AddRetrievalFilterEntries`: left out, it refuses.
    fn info_queue_info_queue_add_retrieval_filter_entries(
        object: &Self::InfoQueue,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::GetRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_get_retrieval_filter(
        object: &Self::InfoQueue,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::ClearRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_clear_retrieval_filter(object: &Self::InfoQueue) {}
    /// `ID3D11InfoQueue::PushEmptyRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_empty_retrieval_filter(
        object: &Self::InfoQueue,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::PushCopyOfRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_copy_of_retrieval_filter(
        object: &Self::InfoQueue,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::PushRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_push_retrieval_filter(
        object: &Self::InfoQueue,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::PopRetrievalFilter`: left out, it refuses.
    fn info_queue_info_queue_pop_retrieval_filter(object: &Self::InfoQueue) {}
    /// `ID3D11InfoQueue::GetRetrievalFilterStackSize`: left out, it refuses.
    fn info_queue_info_queue_get_retrieval_filter_stack_size(object: &Self::InfoQueue) -> u32 {
        Default::default()
    }
    /// `ID3D11InfoQueue::AddMessage`: left out, it refuses.
    fn info_queue_info_queue_add_message(
        object: &Self::InfoQueue,
        category: direct3d_11::enumerations::MessageCategory,
        severity: direct3d_11::enumerations::MessageSeverity,
        id: direct3d_11::enumerations::MessageId,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::AddApplicationMessage`: left out, it refuses.
    fn info_queue_info_queue_add_application_message(
        object: &Self::InfoQueue,
        severity: direct3d_11::enumerations::MessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::SetBreakOnCategory`: left out, it refuses.
    fn info_queue_info_queue_set_break_on_category(
        object: &Self::InfoQueue,
        category: direct3d_11::enumerations::MessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::SetBreakOnSeverity`: left out, it refuses.
    fn info_queue_info_queue_set_break_on_severity(
        object: &Self::InfoQueue,
        severity: direct3d_11::enumerations::MessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::SetBreakOnID`: left out, it refuses.
    fn info_queue_info_queue_set_break_on_id(
        object: &Self::InfoQueue,
        id: direct3d_11::enumerations::MessageId,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11InfoQueue::GetBreakOnCategory`: left out, it refuses.
    fn info_queue_info_queue_get_break_on_category(
        object: &Self::InfoQueue,
        category: direct3d_11::enumerations::MessageCategory,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetBreakOnSeverity`: left out, it refuses.
    fn info_queue_info_queue_get_break_on_severity(
        object: &Self::InfoQueue,
        severity: direct3d_11::enumerations::MessageSeverity,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11InfoQueue::GetBreakOnID`: left out, it refuses.
    fn info_queue_info_queue_get_break_on_id(
        object: &Self::InfoQueue,
        id: direct3d_11::enumerations::MessageId,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11InfoQueue::SetMuteDebugOutput`: left out, it refuses.
    fn info_queue_info_queue_set_mute_debug_output(object: &Self::InfoQueue, b_mute: bool) {}
    /// `ID3D11InfoQueue::GetMuteDebugOutput`: left out, it refuses.
    fn info_queue_info_queue_get_mute_debug_output(object: &Self::InfoQueue) -> bool {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn info_queue_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::InfoQueue,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn info_queue_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::InfoQueue,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn input_layout_device_child_get_device(
        object: &Self::InputLayout,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn input_layout_device_child_get_private_data(
        object: &Self::InputLayout,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn input_layout_device_child_set_private_data(
        object: &Self::InputLayout,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn input_layout_device_child_set_private_data_interface(
        object: &Self::InputLayout,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn input_layout_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::InputLayout,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn input_layout_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::InputLayout,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Multithread::Enter`: left out, it refuses.
    fn multithread_multithread_enter(object: &Self::Multithread) {}
    /// `ID3D11Multithread::Leave`: left out, it refuses.
    fn multithread_multithread_leave(object: &Self::Multithread) {}
    /// `ID3D11Multithread::SetMultithreadProtected`: left out, it refuses.
    fn multithread_multithread_set_multithread_protected(
        object: &Self::Multithread,
        b_mt_protect: bool,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11Multithread::GetMultithreadProtected`: left out, it refuses.
    fn multithread_multithread_get_multithread_protected(object: &Self::Multithread) -> bool {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn multithread_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Multithread,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn multithread_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Multithread,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn pixel_shader_device_child_get_device(
        object: &Self::PixelShader,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn pixel_shader_device_child_get_private_data(
        object: &Self::PixelShader,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn pixel_shader_device_child_set_private_data(
        object: &Self::PixelShader,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn pixel_shader_device_child_set_private_data_interface(
        object: &Self::PixelShader,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn pixel_shader_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::PixelShader,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn pixel_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::PixelShader,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Query::GetDesc`: left out, it refuses.
    fn predicate_query_get_desc(object: &Self::Predicate) -> direct3d_11::structures::QueryDesc {
        direct3d_11::structures::QueryDesc {
            query: Default::default(),
            misc_flags: Default::default(),
        }
    }
    /// `ID3D11Asynchronous::GetDataSize`: left out, it refuses.
    fn predicate_asynchronous_get_data_size(object: &Self::Predicate) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn predicate_device_child_get_device(object: &Self::Predicate) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn predicate_device_child_get_private_data(
        object: &Self::Predicate,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn predicate_device_child_set_private_data(
        object: &Self::Predicate,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn predicate_device_child_set_private_data_interface(
        object: &Self::Predicate,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn predicate_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Predicate,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn predicate_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Predicate,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Query1::GetDesc1`: left out, it refuses.
    fn query_query1_get_desc1(object: &Self::Query) -> direct3d_11::structures::QueryDesc1 {
        direct3d_11::structures::QueryDesc1 {
            query: Default::default(),
            misc_flags: Default::default(),
            context_type: Default::default(),
        }
    }
    /// `ID3D11Query::GetDesc`: left out, it refuses.
    fn query_query_get_desc(object: &Self::Query) -> direct3d_11::structures::QueryDesc {
        direct3d_11::structures::QueryDesc {
            query: Default::default(),
            misc_flags: Default::default(),
        }
    }
    /// `ID3D11Asynchronous::GetDataSize`: left out, it refuses.
    fn query_asynchronous_get_data_size(object: &Self::Query) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn query_device_child_get_device(object: &Self::Query) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn query_device_child_get_private_data(
        object: &Self::Query,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn query_device_child_set_private_data(
        object: &Self::Query,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn query_device_child_set_private_data_interface(
        object: &Self::Query,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn query_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Query,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn query_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Query,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11RasterizerState2::GetDesc2`: left out, it refuses.
    fn rasterizer_state_rasterizer_state2_get_desc2(
        object: &Self::RasterizerState,
    ) -> direct3d_11::structures::RasterizerDesc2 {
        direct3d_11::structures::RasterizerDesc2 {
            fill_mode: Default::default(),
            cull_mode: Default::default(),
            front_counter_clockwise: Default::default(),
            depth_bias: Default::default(),
            depth_bias_clamp: Default::default(),
            slope_scaled_depth_bias: Default::default(),
            depth_clip_enable: Default::default(),
            scissor_enable: Default::default(),
            multisample_enable: Default::default(),
            antialiased_line_enable: Default::default(),
            forced_sample_count: Default::default(),
            conservative_raster: Default::default(),
        }
    }
    /// `ID3D11RasterizerState1::GetDesc1`: left out, it refuses.
    fn rasterizer_state_rasterizer_state1_get_desc1(
        object: &Self::RasterizerState,
    ) -> direct3d_11::structures::RasterizerDesc1 {
        direct3d_11::structures::RasterizerDesc1 {
            fill_mode: Default::default(),
            cull_mode: Default::default(),
            front_counter_clockwise: Default::default(),
            depth_bias: Default::default(),
            depth_bias_clamp: Default::default(),
            slope_scaled_depth_bias: Default::default(),
            depth_clip_enable: Default::default(),
            scissor_enable: Default::default(),
            multisample_enable: Default::default(),
            antialiased_line_enable: Default::default(),
            forced_sample_count: Default::default(),
        }
    }
    /// `ID3D11RasterizerState::GetDesc`: left out, it refuses.
    fn rasterizer_state_rasterizer_state_get_desc(
        object: &Self::RasterizerState,
    ) -> direct3d_11::structures::RasterizerDesc {
        direct3d_11::structures::RasterizerDesc {
            fill_mode: Default::default(),
            cull_mode: Default::default(),
            front_counter_clockwise: Default::default(),
            depth_bias: Default::default(),
            depth_bias_clamp: Default::default(),
            slope_scaled_depth_bias: Default::default(),
            depth_clip_enable: Default::default(),
            scissor_enable: Default::default(),
            multisample_enable: Default::default(),
            antialiased_line_enable: Default::default(),
        }
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn rasterizer_state_device_child_get_device(
        object: &Self::RasterizerState,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn rasterizer_state_device_child_get_private_data(
        object: &Self::RasterizerState,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn rasterizer_state_device_child_set_private_data(
        object: &Self::RasterizerState,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn rasterizer_state_device_child_set_private_data_interface(
        object: &Self::RasterizerState,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn rasterizer_state_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::RasterizerState,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn rasterizer_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::RasterizerState,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11RefDefaultTrackingOptions::SetTrackingOptions`: left out, it refuses.
    fn ref_default_tracking_options_ref_default_tracking_options_set_tracking_options(
        object: &Self::RefDefaultTrackingOptions,
        resource_type_flags: u32,
        options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn ref_default_tracking_options_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::RefDefaultTrackingOptions,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn ref_default_tracking_options_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::RefDefaultTrackingOptions,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11RefTrackingOptions::SetTrackingOptions`: left out, it refuses.
    fn ref_tracking_options_ref_tracking_options_set_tracking_options(
        object: &Self::RefTrackingOptions,
        u_options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn ref_tracking_options_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::RefTrackingOptions,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn ref_tracking_options_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::RefTrackingOptions,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11RenderTargetView1::GetDesc1`: left out, it refuses.
    fn render_target_view_render_target_view1_get_desc1(
        object: &Self::RenderTargetView,
    ) -> direct3d_11::structures::RenderTargetViewDesc1 {
        direct3d_11::structures::RenderTargetViewDesc1 {
            format: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::RenderTargetViewDesc1Anonymous {
                buffer: direct3d_11::structures::BufferRtv {
                    anonymous1: direct3d_11::structures::BufferRtvAnonymous1 {
                        first_element: Default::default(),
                        element_offset: Default::default(),
                    },
                    anonymous2: direct3d_11::structures::BufferRtvAnonymous2 {
                        num_elements: Default::default(),
                        element_width: Default::default(),
                    },
                },
                texture_1d: direct3d_11::structures::Tex1DRtv {
                    mip_slice: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArrayRtv {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DRtv1 {
                    mip_slice: Default::default(),
                    plane_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArrayRtv1 {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                    plane_slice: Default::default(),
                },
                texture_2dms: direct3d_11::structures::Tex2DmsRtv {
                    unused_field_nothing_to_define: Default::default(),
                },
                texture_2dms_array: direct3d_11::structures::Tex2DmsArrayRtv {
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_3d: direct3d_11::structures::Tex3DRtv {
                    mip_slice: Default::default(),
                    first_w_slice: Default::default(),
                    w_size: Default::default(),
                },
            },
        }
    }
    /// `ID3D11RenderTargetView::GetDesc`: left out, it refuses.
    fn render_target_view_render_target_view_get_desc(
        object: &Self::RenderTargetView,
    ) -> direct3d_11::structures::RenderTargetViewDesc {
        direct3d_11::structures::RenderTargetViewDesc {
            format: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::RenderTargetViewDescAnonymous {
                buffer: direct3d_11::structures::BufferRtv {
                    anonymous1: direct3d_11::structures::BufferRtvAnonymous1 {
                        first_element: Default::default(),
                        element_offset: Default::default(),
                    },
                    anonymous2: direct3d_11::structures::BufferRtvAnonymous2 {
                        num_elements: Default::default(),
                        element_width: Default::default(),
                    },
                },
                texture_1d: direct3d_11::structures::Tex1DRtv {
                    mip_slice: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArrayRtv {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DRtv {
                    mip_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArrayRtv {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2dms: direct3d_11::structures::Tex2DmsRtv {
                    unused_field_nothing_to_define: Default::default(),
                },
                texture_2dms_array: direct3d_11::structures::Tex2DmsArrayRtv {
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_3d: direct3d_11::structures::Tex3DRtv {
                    mip_slice: Default::default(),
                    first_w_slice: Default::default(),
                    w_size: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn render_target_view_view_get_resource(
        object: &Self::RenderTargetView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn render_target_view_device_child_get_device(
        object: &Self::RenderTargetView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn render_target_view_device_child_get_private_data(
        object: &Self::RenderTargetView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn render_target_view_device_child_set_private_data(
        object: &Self::RenderTargetView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn render_target_view_device_child_set_private_data_interface(
        object: &Self::RenderTargetView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn render_target_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::RenderTargetView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn render_target_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::RenderTargetView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11SamplerState::GetDesc`: left out, it refuses.
    fn sampler_state_sampler_state_get_desc(
        object: &Self::SamplerState,
    ) -> direct3d_11::structures::SamplerDesc {
        direct3d_11::structures::SamplerDesc {
            filter: Default::default(),
            address_u: Default::default(),
            address_v: Default::default(),
            address_w: Default::default(),
            mip_lod_bias: Default::default(),
            max_anisotropy: Default::default(),
            comparison_func: Default::default(),
            border_color: core::array::from_fn(|_| Default::default()),
            min_lod: Default::default(),
            max_lod: Default::default(),
        }
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn sampler_state_device_child_get_device(
        object: &Self::SamplerState,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn sampler_state_device_child_get_private_data(
        object: &Self::SamplerState,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn sampler_state_device_child_set_private_data(
        object: &Self::SamplerState,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn sampler_state_device_child_set_private_data_interface(
        object: &Self::SamplerState,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn sampler_state_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::SamplerState,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn sampler_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::SamplerState,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderResourceView1::GetDesc1`: left out, it refuses.
    fn shader_resource_view_shader_resource_view1_get_desc1(
        object: &Self::ShaderResourceView,
    ) -> direct3d_11::structures::ShaderResourceViewDesc1 {
        direct3d_11::structures::ShaderResourceViewDesc1 {
            format: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::ShaderResourceViewDesc1Anonymous {
                buffer: direct3d_11::structures::BufferSrv {
                    anonymous1: direct3d_11::structures::BufferSrvAnonymous1 {
                        first_element: Default::default(),
                        element_offset: Default::default(),
                    },
                    anonymous2: direct3d_11::structures::BufferSrvAnonymous2 {
                        num_elements: Default::default(),
                        element_width: Default::default(),
                    },
                },
                texture_1d: direct3d_11::structures::Tex1DSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArraySrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DSrv1 {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    plane_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArraySrv1 {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                    plane_slice: Default::default(),
                },
                texture_2dms: direct3d_11::structures::Tex2DmsSrv {
                    unused_field_nothing_to_define: Default::default(),
                },
                texture_2dms_array: direct3d_11::structures::Tex2DmsArraySrv {
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_3d: direct3d_11::structures::Tex3DSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_cube: direct3d_11::structures::TexcubeSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_cube_array: direct3d_11::structures::TexcubeArraySrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    first_2d_array_face: Default::default(),
                    num_cubes: Default::default(),
                },
                buffer_ex: direct3d_11::structures::BufferexSrv {
                    first_element: Default::default(),
                    num_elements: Default::default(),
                    flags: Default::default(),
                },
            },
        }
    }
    /// `ID3D11ShaderResourceView::GetDesc`: left out, it refuses.
    fn shader_resource_view_shader_resource_view_get_desc(
        object: &Self::ShaderResourceView,
    ) -> direct3d_11::structures::ShaderResourceViewDesc {
        direct3d_11::structures::ShaderResourceViewDesc {
            format: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::ShaderResourceViewDescAnonymous {
                buffer: direct3d_11::structures::BufferSrv {
                    anonymous1: direct3d_11::structures::BufferSrvAnonymous1 {
                        first_element: Default::default(),
                        element_offset: Default::default(),
                    },
                    anonymous2: direct3d_11::structures::BufferSrvAnonymous2 {
                        num_elements: Default::default(),
                        element_width: Default::default(),
                    },
                },
                texture_1d: direct3d_11::structures::Tex1DSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArraySrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArraySrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2dms: direct3d_11::structures::Tex2DmsSrv {
                    unused_field_nothing_to_define: Default::default(),
                },
                texture_2dms_array: direct3d_11::structures::Tex2DmsArraySrv {
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_3d: direct3d_11::structures::Tex3DSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_cube: direct3d_11::structures::TexcubeSrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                },
                texture_cube_array: direct3d_11::structures::TexcubeArraySrv {
                    most_detailed_mip: Default::default(),
                    mip_levels: Default::default(),
                    first_2d_array_face: Default::default(),
                    num_cubes: Default::default(),
                },
                buffer_ex: direct3d_11::structures::BufferexSrv {
                    first_element: Default::default(),
                    num_elements: Default::default(),
                    flags: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn shader_resource_view_view_get_resource(
        object: &Self::ShaderResourceView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn shader_resource_view_device_child_get_device(
        object: &Self::ShaderResourceView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn shader_resource_view_device_child_get_private_data(
        object: &Self::ShaderResourceView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn shader_resource_view_device_child_set_private_data(
        object: &Self::ShaderResourceView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn shader_resource_view_device_child_set_private_data_interface(
        object: &Self::ShaderResourceView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn shader_resource_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::ShaderResourceView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn shader_resource_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::ShaderResourceView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::TraceReady`: left out, it refuses.
    fn shader_trace_shader_trace_trace_ready(
        object: &Self::ShaderTrace,
    ) -> Result<u64, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::ResetTrace`: left out, it refuses.
    fn shader_trace_shader_trace_reset_trace(object: &Self::ShaderTrace) {}
    /// `ID3D11ShaderTrace::GetTraceStats`: left out, it refuses.
    fn shader_trace_shader_trace_get_trace_stats(
        object: &Self::ShaderTrace,
    ) -> Result<direct3d_11::structures::TraceStats, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::PSSelectStamp`: left out, it refuses.
    fn shader_trace_shader_trace_ps_select_stamp(
        object: &Self::ShaderTrace,
        stamp_index: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::GetInitialRegisterContents`: left out, it refuses.
    fn shader_trace_shader_trace_get_initial_register_contents(
        object: &Self::ShaderTrace,
        register: &direct3d_11::structures::TraceRegister,
    ) -> Result<direct3d_11::structures::TraceValue, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::GetStep`: left out, it refuses.
    fn shader_trace_shader_trace_get_step(
        object: &Self::ShaderTrace,
        step_index: u32,
    ) -> Result<direct3d_11::structures::TraceStep, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::GetWrittenRegister`: left out, it refuses.
    fn shader_trace_shader_trace_get_written_register(
        object: &Self::ShaderTrace,
        step_index: u32,
        written_register_index: u32,
    ) -> Result<
        (
            direct3d_11::structures::TraceRegister,
            direct3d_11::structures::TraceValue,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTrace::GetReadRegister`: left out, it refuses.
    fn shader_trace_shader_trace_get_read_register(
        object: &Self::ShaderTrace,
        step_index: u32,
        read_register_index: u32,
    ) -> Result<
        (
            direct3d_11::structures::TraceRegister,
            direct3d_11::structures::TraceValue,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn shader_trace_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::ShaderTrace,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn shader_trace_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::ShaderTrace,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11ShaderTraceFactory::CreateShaderTrace`: left out, it refuses.
    fn shader_trace_factory_shader_trace_factory_create_shader_trace(
        object: &Self::ShaderTraceFactory,
        shader: direct3d_11::UnknownRef<'_, Served<Self>>,
        trace_desc: &direct3d_11::structures::ShaderTraceDesc,
    ) -> Result<ServedShaderTrace<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn shader_trace_factory_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::ShaderTraceFactory,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn shader_trace_factory_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::ShaderTraceFactory,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11SwitchToRef::SetUseRef`: left out, it refuses.
    fn switch_to_ref_switch_to_ref_set_use_ref(object: &Self::SwitchToRef, use_ref: bool) -> bool {
        Default::default()
    }
    /// `ID3D11SwitchToRef::GetUseRef`: left out, it refuses.
    fn switch_to_ref_switch_to_ref_get_use_ref(object: &Self::SwitchToRef) -> bool {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn switch_to_ref_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::SwitchToRef,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn switch_to_ref_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::SwitchToRef,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Texture1D::GetDesc`: left out, it refuses.
    fn texture_1d_texture_1d_get_desc(
        object: &Self::Texture1D,
    ) -> direct3d_11::structures::Texture1DDesc {
        direct3d_11::structures::Texture1DDesc {
            width: Default::default(),
            mip_levels: Default::default(),
            array_size: Default::default(),
            format: Default::default(),
            usage: Default::default(),
            bind_flags: Default::default(),
            cpu_access_flags: Default::default(),
            misc_flags: Default::default(),
        }
    }
    /// `ID3D11Resource::GetType`: left out, it refuses.
    fn texture_1d_resource_get_type(
        object: &Self::Texture1D,
    ) -> direct3d_11::enumerations::ResourceDimension {
        Default::default()
    }
    /// `ID3D11Resource::SetEvictionPriority`: left out, it refuses.
    fn texture_1d_resource_set_eviction_priority(object: &Self::Texture1D, eviction_priority: u32) {
    }
    /// `ID3D11Resource::GetEvictionPriority`: left out, it refuses.
    fn texture_1d_resource_get_eviction_priority(object: &Self::Texture1D) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn texture_1d_device_child_get_device(object: &Self::Texture1D) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn texture_1d_device_child_get_private_data(
        object: &Self::Texture1D,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn texture_1d_device_child_set_private_data(
        object: &Self::Texture1D,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn texture_1d_device_child_set_private_data_interface(
        object: &Self::Texture1D,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_object_set_private_data(
        object: &Self::Texture1D,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_object_set_private_data_interface(
        object: &Self::Texture1D,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_object_get_private_data(
        object: &Self::Texture1D,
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
    fn texture_1d_directx_graphics_infrastructure_object_get_parent(
        object: &Self::Texture1D,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_device_sub_object_get_device(
        object: &Self::Texture1D,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetSharedHandle`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_resource_get_shared_handle(
        object: &Self::Texture1D,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetUsage`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_resource_get_usage(
        object: &Self::Texture1D,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::SetEvictionPriority`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_resource_set_eviction_priority(
        object: &Self::Texture1D,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetEvictionPriority`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_resource_get_eviction_priority(
        object: &Self::Texture1D,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSubresourceSurface`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_resource1_create_subresource_surface(
        object: &Self::Texture1D,
        index: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSurface<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSharedHandle`: left out, it refuses.
    fn texture_1d_directx_graphics_infrastructure_resource1_create_shared_handle(
        object: &Self::Texture1D,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn texture_1d_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Texture1D,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn texture_1d_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Texture1D,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Texture2D1::GetDesc1`: left out, it refuses.
    fn texture_2d_texture_2d1_get_desc1(
        object: &Self::Texture2D,
    ) -> direct3d_11::structures::Texture2DDesc1 {
        direct3d_11::structures::Texture2DDesc1 {
            width: Default::default(),
            height: Default::default(),
            mip_levels: Default::default(),
            array_size: Default::default(),
            format: Default::default(),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: Default::default(),
                quality: Default::default(),
            },
            usage: Default::default(),
            bind_flags: Default::default(),
            cpu_access_flags: Default::default(),
            misc_flags: Default::default(),
            texture_layout: Default::default(),
        }
    }
    /// `ID3D11Texture2D::GetDesc`: left out, it refuses.
    fn texture_2d_texture_2d_get_desc(
        object: &Self::Texture2D,
    ) -> direct3d_11::structures::Texture2DDesc {
        direct3d_11::structures::Texture2DDesc {
            width: Default::default(),
            height: Default::default(),
            mip_levels: Default::default(),
            array_size: Default::default(),
            format: Default::default(),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: Default::default(),
                quality: Default::default(),
            },
            usage: Default::default(),
            bind_flags: Default::default(),
            cpu_access_flags: Default::default(),
            misc_flags: Default::default(),
        }
    }
    /// `ID3D11Resource::GetType`: left out, it refuses.
    fn texture_2d_resource_get_type(
        object: &Self::Texture2D,
    ) -> direct3d_11::enumerations::ResourceDimension {
        Default::default()
    }
    /// `ID3D11Resource::SetEvictionPriority`: left out, it refuses.
    fn texture_2d_resource_set_eviction_priority(object: &Self::Texture2D, eviction_priority: u32) {
    }
    /// `ID3D11Resource::GetEvictionPriority`: left out, it refuses.
    fn texture_2d_resource_get_eviction_priority(object: &Self::Texture2D) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn texture_2d_device_child_get_device(object: &Self::Texture2D) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn texture_2d_device_child_get_private_data(
        object: &Self::Texture2D,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn texture_2d_device_child_set_private_data(
        object: &Self::Texture2D,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn texture_2d_device_child_set_private_data_interface(
        object: &Self::Texture2D,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_object_set_private_data(
        object: &Self::Texture2D,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_object_set_private_data_interface(
        object: &Self::Texture2D,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_object_get_private_data(
        object: &Self::Texture2D,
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
    fn texture_2d_directx_graphics_infrastructure_object_get_parent(
        object: &Self::Texture2D,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_device_sub_object_get_device(
        object: &Self::Texture2D,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetSharedHandle`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_resource_get_shared_handle(
        object: &Self::Texture2D,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetUsage`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_resource_get_usage(
        object: &Self::Texture2D,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::SetEvictionPriority`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_resource_set_eviction_priority(
        object: &Self::Texture2D,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetEvictionPriority`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_resource_get_eviction_priority(
        object: &Self::Texture2D,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSubresourceSurface`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_resource1_create_subresource_surface(
        object: &Self::Texture2D,
        index: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSurface<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSharedHandle`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_resource1_create_shared_handle(
        object: &Self::Texture2D,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::GetDesc`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_surface_get_desc(
        object: &Self::Texture2D,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::Map`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_surface_map(
        object: &Self::Texture2D,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::Unmap`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_surface_unmap(
        object: &Self::Texture2D,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface1::GetDC`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_surface1_get_dc(
        object: &Self::Texture2D,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface1::ReleaseDC`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_surface1_release_dc(
        object: &Self::Texture2D,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface2::GetResource`: left out, it refuses.
    fn texture_2d_directx_graphics_infrastructure_surface2_get_resource(
        object: &Self::Texture2D,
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
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn texture_2d_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Texture2D,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn texture_2d_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Texture2D,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11Texture3D1::GetDesc1`: left out, it refuses.
    fn texture_3d_texture_3d1_get_desc1(
        object: &Self::Texture3D,
    ) -> direct3d_11::structures::Texture3DDesc1 {
        direct3d_11::structures::Texture3DDesc1 {
            width: Default::default(),
            height: Default::default(),
            depth: Default::default(),
            mip_levels: Default::default(),
            format: Default::default(),
            usage: Default::default(),
            bind_flags: Default::default(),
            cpu_access_flags: Default::default(),
            misc_flags: Default::default(),
            texture_layout: Default::default(),
        }
    }
    /// `ID3D11Texture3D::GetDesc`: left out, it refuses.
    fn texture_3d_texture_3d_get_desc(
        object: &Self::Texture3D,
    ) -> direct3d_11::structures::Texture3DDesc {
        direct3d_11::structures::Texture3DDesc {
            width: Default::default(),
            height: Default::default(),
            depth: Default::default(),
            mip_levels: Default::default(),
            format: Default::default(),
            usage: Default::default(),
            bind_flags: Default::default(),
            cpu_access_flags: Default::default(),
            misc_flags: Default::default(),
        }
    }
    /// `ID3D11Resource::GetType`: left out, it refuses.
    fn texture_3d_resource_get_type(
        object: &Self::Texture3D,
    ) -> direct3d_11::enumerations::ResourceDimension {
        Default::default()
    }
    /// `ID3D11Resource::SetEvictionPriority`: left out, it refuses.
    fn texture_3d_resource_set_eviction_priority(object: &Self::Texture3D, eviction_priority: u32) {
    }
    /// `ID3D11Resource::GetEvictionPriority`: left out, it refuses.
    fn texture_3d_resource_get_eviction_priority(object: &Self::Texture3D) -> u32 {
        Default::default()
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn texture_3d_device_child_get_device(object: &Self::Texture3D) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn texture_3d_device_child_get_private_data(
        object: &Self::Texture3D,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn texture_3d_device_child_set_private_data(
        object: &Self::Texture3D,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn texture_3d_device_child_set_private_data_interface(
        object: &Self::Texture3D,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_object_set_private_data(
        object: &Self::Texture3D,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_object_set_private_data_interface(
        object: &Self::Texture3D,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_object_get_private_data(
        object: &Self::Texture3D,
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
    fn texture_3d_directx_graphics_infrastructure_object_get_parent(
        object: &Self::Texture3D,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_device_sub_object_get_device(
        object: &Self::Texture3D,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetSharedHandle`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_resource_get_shared_handle(
        object: &Self::Texture3D,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetUsage`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_resource_get_usage(
        object: &Self::Texture3D,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::SetEvictionPriority`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_resource_set_eviction_priority(
        object: &Self::Texture3D,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetEvictionPriority`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_resource_get_eviction_priority(
        object: &Self::Texture3D,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSubresourceSurface`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_resource1_create_subresource_surface(
        object: &Self::Texture3D,
        index: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSurface<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSharedHandle`: left out, it refuses.
    fn texture_3d_directx_graphics_infrastructure_resource1_create_shared_handle(
        object: &Self::Texture3D,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn texture_3d_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::Texture3D,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn texture_3d_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::Texture3D,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11TracingDevice::SetShaderTrackingOptionsByType`: left out, it refuses.
    fn tracing_device_tracing_device_set_shader_tracking_options_by_type(
        object: &Self::TracingDevice,
        resource_type_flags: u32,
        options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11TracingDevice::SetShaderTrackingOptions`: left out, it refuses.
    fn tracing_device_tracing_device_set_shader_tracking_options(
        object: &Self::TracingDevice,
        shader: direct3d_11::UnknownRef<'_, Served<Self>>,
        options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn tracing_device_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::TracingDevice,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn tracing_device_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::TracingDevice,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11UnorderedAccessView1::GetDesc1`: left out, it refuses.
    fn unordered_access_view_unordered_access_view1_get_desc1(
        object: &Self::UnorderedAccessView,
    ) -> direct3d_11::structures::UnorderedAccessViewDesc1 {
        direct3d_11::structures::UnorderedAccessViewDesc1 {
            format: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::UnorderedAccessViewDesc1Anonymous {
                buffer: direct3d_11::structures::BufferUav {
                    first_element: Default::default(),
                    num_elements: Default::default(),
                    flags: Default::default(),
                },
                texture_1d: direct3d_11::structures::Tex1DUav {
                    mip_slice: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArrayUav {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DUav1 {
                    mip_slice: Default::default(),
                    plane_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArrayUav1 {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                    plane_slice: Default::default(),
                },
                texture_3d: direct3d_11::structures::Tex3DUav {
                    mip_slice: Default::default(),
                    first_w_slice: Default::default(),
                    w_size: Default::default(),
                },
            },
        }
    }
    /// `ID3D11UnorderedAccessView::GetDesc`: left out, it refuses.
    fn unordered_access_view_unordered_access_view_get_desc(
        object: &Self::UnorderedAccessView,
    ) -> direct3d_11::structures::UnorderedAccessViewDesc {
        direct3d_11::structures::UnorderedAccessViewDesc {
            format: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::UnorderedAccessViewDescAnonymous {
                buffer: direct3d_11::structures::BufferUav {
                    first_element: Default::default(),
                    num_elements: Default::default(),
                    flags: Default::default(),
                },
                texture_1d: direct3d_11::structures::Tex1DUav {
                    mip_slice: Default::default(),
                },
                texture_1d_array: direct3d_11::structures::Tex1DArrayUav {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_2d: direct3d_11::structures::Tex2DUav {
                    mip_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArrayUav {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
                texture_3d: direct3d_11::structures::Tex3DUav {
                    mip_slice: Default::default(),
                    first_w_slice: Default::default(),
                    w_size: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn unordered_access_view_view_get_resource(
        object: &Self::UnorderedAccessView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn unordered_access_view_device_child_get_device(
        object: &Self::UnorderedAccessView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn unordered_access_view_device_child_get_private_data(
        object: &Self::UnorderedAccessView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn unordered_access_view_device_child_set_private_data(
        object: &Self::UnorderedAccessView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn unordered_access_view_device_child_set_private_data_interface(
        object: &Self::UnorderedAccessView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn unordered_access_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::UnorderedAccessView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn unordered_access_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::UnorderedAccessView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn vertex_shader_device_child_get_device(
        object: &Self::VertexShader,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn vertex_shader_device_child_get_private_data(
        object: &Self::VertexShader,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn vertex_shader_device_child_set_private_data(
        object: &Self::VertexShader,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn vertex_shader_device_child_set_private_data_interface(
        object: &Self::VertexShader,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn vertex_shader_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VertexShader,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn vertex_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VertexShader,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext3::DecoderBeginFrame1`: left out, it refuses.
    fn video_context_video_context3_decoder_begin_frame1(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        view: &ServedVideoDecoderOutputView<Self>,
        content_key: Option<&[u8]>,
        histogram_offsets: &[u32],
        histogram_buffers: &[Option<&ServedBuffer<Self>>],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext3::SubmitDecoderBuffers2`: left out, it refuses.
    fn video_context_video_context3_submit_decoder_buffers2(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        buffer_desc: &[direct3d_11::structures::VideoDecoderBufferDesc2],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData`: left out, it refuses.
    fn video_context_video_context2_video_processor_set_output_hdr_meta_data(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        hdr_meta_data: Option<&[u8]>,
    ) {
    }
    /// `ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData`: left out, it refuses.
    fn video_context_video_context2_video_processor_get_output_hdr_meta_data(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        meta_data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> directx_graphics_infrastructure::enumerations::HdrMetadataType {
        Default::default()
    }
    /// `ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData`: left out, it refuses.
    fn video_context_video_context2_video_processor_set_stream_hdr_meta_data(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        hdr_meta_data: Option<&[u8]>,
    ) {
    }
    /// `ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData`: left out, it refuses.
    fn video_context_video_context2_video_processor_get_stream_hdr_meta_data(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        meta_data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> directx_graphics_infrastructure::enumerations::HdrMetadataType {
        Default::default()
    }
    /// `ID3D11VideoContext1::SubmitDecoderBuffers1`: left out, it refuses.
    fn video_context_video_context1_submit_decoder_buffers1(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        buffer_desc: &[direct3d_11::structures::VideoDecoderBufferDesc1],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext1::GetDataForNewHardwareKey`: left out, it refuses.
    fn video_context_video_context1_get_data_for_new_hardware_key(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
        privat_input_data: &[u8],
    ) -> Result<u64, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext1::CheckCryptoSessionStatus`: left out, it refuses.
    fn video_context_video_context1_check_crypto_session_status(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
    ) -> Result<
        direct3d_11::enumerations::CryptoSessionStatus,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext1::DecoderEnableDownsampling`: left out, it refuses.
    fn video_context_video_context1_decoder_enable_downsampling(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        output_desc: &direct3d_11::structures::VideoSampleDesc,
        reference_frame_count: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext1::DecoderUpdateDownsampling`: left out, it refuses.
    fn video_context_video_context1_decoder_update_downsampling(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        output_desc: &direct3d_11::structures::VideoSampleDesc,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1`: left out, it refuses.
    fn video_context_video_context1_video_processor_set_output_color_space1(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) {
    }
    /// `ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage`: left out, it refuses.
    fn video_context_video_context1_video_processor_set_output_shader_usage(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        shader_usage: bool,
    ) {
    }
    /// `ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1`: left out, it refuses.
    fn video_context_video_context1_video_processor_get_output_color_space1(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> directx_graphics_infrastructure::enumerations::ColorSpaceType {
        Default::default()
    }
    /// `ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage`: left out, it refuses.
    fn video_context_video_context1_video_processor_get_output_shader_usage(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1`: left out, it refuses.
    fn video_context_video_context1_video_processor_set_stream_color_space1(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) {
    }
    /// `ID3D11VideoContext1::VideoProcessorSetStreamMirror`: left out, it refuses.
    fn video_context_video_context1_video_processor_set_stream_mirror(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        flip_horizontal: bool,
        flip_vertical: bool,
    ) {
    }
    /// `ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1`: left out, it refuses.
    fn video_context_video_context1_video_processor_get_stream_color_space1(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> directx_graphics_infrastructure::enumerations::ColorSpaceType {
        Default::default()
    }
    /// `ID3D11VideoContext1::VideoProcessorGetStreamMirror`: left out, it refuses.
    fn video_context_video_context1_video_processor_get_stream_mirror(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (bool, bool, bool) {
        (Default::default(), Default::default(), Default::default())
    }
    /// `ID3D11VideoContext1::VideoProcessorGetBehaviorHints`: left out, it refuses.
    fn video_context_video_context1_video_processor_get_behavior_hints(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        output_width: u32,
        output_height: u32,
        output_format: directx_graphics_infrastructure::enumerations::Format,
        streams: &[direct3d_11::structures::VideoProcessorStreamBehaviorHint],
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::GetDecoderBuffer`: left out, it refuses.
    fn video_context_video_context_get_decoder_buffer(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        type_: direct3d_11::enumerations::VideoDecoderBufferType,
        buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::ReleaseDecoderBuffer`: left out, it refuses.
    fn video_context_video_context_release_decoder_buffer(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        type_: direct3d_11::enumerations::VideoDecoderBufferType,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::DecoderBeginFrame`: left out, it refuses.
    fn video_context_video_context_decoder_begin_frame(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        view: &ServedVideoDecoderOutputView<Self>,
        content_key: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::DecoderEndFrame`: left out, it refuses.
    fn video_context_video_context_decoder_end_frame(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::SubmitDecoderBuffers`: left out, it refuses.
    fn video_context_video_context_submit_decoder_buffers(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        buffer_desc: &[direct3d_11::structures::VideoDecoderBufferDesc],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::DecoderExtension`: left out, it refuses.
    fn video_context_video_context_decoder_extension(
        object: &Self::VideoContext,
        decoder: &ServedVideoDecoder<Self>,
        extension_data: &direct3d_11::structures::VideoDecoderExtension<'_, Served<Self>>,
    ) -> i32 {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputTargetRect`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_target_rect(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        enable: bool,
        rect: Option<&component_object_model::structures::Rect>,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_background_color(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        y_cb_cr: bool,
        color: &direct3d_11::structures::VideoColor,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputColorSpace`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_color_space(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        color_space: &direct3d_11::structures::VideoProcessorColorSpace,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_alpha_fill_mode(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        alpha_fill_mode: direct3d_11::enumerations::VideoProcessorAlphaFillMode,
        stream_index: u32,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputConstriction`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_constriction(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        enable: bool,
        size: component_object_model::structures::Size,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputStereoMode`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_stereo_mode(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        enable: bool,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetOutputExtension`: left out, it refuses.
    fn video_context_video_context_video_processor_set_output_extension(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        extension_guid: &component_object_model::structures::Guid,
        data_size: u32,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputTargetRect`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_target_rect(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> (bool, component_object_model::structures::Rect) {
        (
            Default::default(),
            component_object_model::structures::Rect {
                left: Default::default(),
                top: Default::default(),
                right: Default::default(),
                bottom: Default::default(),
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_background_color(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> (bool, direct3d_11::structures::VideoColor) {
        (
            Default::default(),
            direct3d_11::structures::VideoColor {
                anonymous: direct3d_11::structures::VideoColorAnonymous {
                    y_cb_cr: direct3d_11::structures::VideoColorYcbcra {
                        y: Default::default(),
                        cb: Default::default(),
                        cr: Default::default(),
                        a: Default::default(),
                    },
                    rgba: direct3d_11::structures::VideoColorRgba {
                        r: Default::default(),
                        g: Default::default(),
                        b: Default::default(),
                        a: Default::default(),
                    },
                },
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputColorSpace`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_color_space(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> direct3d_11::structures::VideoProcessorColorSpace {
        direct3d_11::structures::VideoProcessorColorSpace {
            _bitfield: Default::default(),
        }
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_alpha_fill_mode(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> (direct3d_11::enumerations::VideoProcessorAlphaFillMode, u32) {
        (Default::default(), Default::default())
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputConstriction`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_constriction(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> (bool, component_object_model::structures::Size) {
        (
            Default::default(),
            component_object_model::structures::Size {
                cx: Default::default(),
                cy: Default::default(),
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputStereoMode`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_stereo_mode(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorGetOutputExtension`: left out, it refuses.
    fn video_context_video_context_video_processor_get_output_extension(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        extension_guid: &component_object_model::structures::Guid,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamFrameFormat`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_frame_format(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        frame_format: direct3d_11::enumerations::VideoFrameFormat,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamColorSpace`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_color_space(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        color_space: &direct3d_11::structures::VideoProcessorColorSpace,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamOutputRate`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_output_rate(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        output_rate: direct3d_11::enumerations::VideoProcessorOutputRate,
        repeat_frame: bool,
        custom_rate: Option<&directx_graphics_infrastructure::structures::Rational>,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamSourceRect`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_source_rect(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        rect: Option<&component_object_model::structures::Rect>,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamDestRect`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_dest_rect(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        rect: Option<&component_object_model::structures::Rect>,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamAlpha`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_alpha(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        alpha: f32,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamPalette`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_palette(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        entries: &[u32],
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_pixel_aspect_ratio(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        source_aspect_ratio: Option<&directx_graphics_infrastructure::structures::Rational>,
        destination_aspect_ratio: Option<&directx_graphics_infrastructure::structures::Rational>,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamLumaKey`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_luma_key(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        lower: f32,
        upper: f32,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamStereoFormat`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_stereo_format(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        format: direct3d_11::enumerations::VideoProcessorStereoFormat,
        left_view_frame0: bool,
        base_view_frame0: bool,
        flip_mode: direct3d_11::enumerations::VideoProcessorStereoFlipMode,
        mono_offset: i32,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_auto_processing_mode(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamFilter`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_filter(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        filter: direct3d_11::enumerations::VideoProcessorFilter,
        enable: bool,
        level: i32,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamExtension`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_extension(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        extension_guid: &component_object_model::structures::Guid,
        data_size: u32,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamFrameFormat`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_frame_format(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> direct3d_11::enumerations::VideoFrameFormat {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamColorSpace`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_color_space(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> direct3d_11::structures::VideoProcessorColorSpace {
        direct3d_11::structures::VideoProcessorColorSpace {
            _bitfield: Default::default(),
        }
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamOutputRate`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_output_rate(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (
        direct3d_11::enumerations::VideoProcessorOutputRate,
        bool,
        directx_graphics_infrastructure::structures::Rational,
    ) {
        (
            Default::default(),
            Default::default(),
            directx_graphics_infrastructure::structures::Rational {
                numerator: Default::default(),
                denominator: Default::default(),
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamSourceRect`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_source_rect(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (bool, component_object_model::structures::Rect) {
        (
            Default::default(),
            component_object_model::structures::Rect {
                left: Default::default(),
                top: Default::default(),
                right: Default::default(),
                bottom: Default::default(),
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamDestRect`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_dest_rect(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (bool, component_object_model::structures::Rect) {
        (
            Default::default(),
            component_object_model::structures::Rect {
                left: Default::default(),
                top: Default::default(),
                right: Default::default(),
                bottom: Default::default(),
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamAlpha`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_alpha(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (bool, f32) {
        (Default::default(), Default::default())
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamPalette`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_palette(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        count: u32,
    ) -> Vec<u32> {
        Vec::new()
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_pixel_aspect_ratio(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (
        bool,
        directx_graphics_infrastructure::structures::Rational,
        directx_graphics_infrastructure::structures::Rational,
    ) {
        (
            Default::default(),
            directx_graphics_infrastructure::structures::Rational {
                numerator: Default::default(),
                denominator: Default::default(),
            },
            directx_graphics_infrastructure::structures::Rational {
                numerator: Default::default(),
                denominator: Default::default(),
            },
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamLumaKey`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_luma_key(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (bool, f32, f32) {
        (Default::default(), Default::default(), Default::default())
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamStereoFormat`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_stereo_format(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (
        bool,
        direct3d_11::enumerations::VideoProcessorStereoFormat,
        bool,
        bool,
        direct3d_11::enumerations::VideoProcessorStereoFlipMode,
        i32,
    ) {
        (
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        )
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_auto_processing_mode(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> bool {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamFilter`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_filter(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        filter: direct3d_11::enumerations::VideoProcessorFilter,
    ) -> (bool, i32) {
        (Default::default(), Default::default())
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamExtension`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_extension(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        extension_guid: &component_object_model::structures::Guid,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        Default::default()
    }
    /// `ID3D11VideoContext::VideoProcessorBlt`: left out, it refuses.
    fn video_context_video_context_video_processor_blt(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        view: &ServedVideoProcessorOutputView<Self>,
        output_frame: u32,
        streams: &[direct3d_11::structures::VideoProcessorStream<'_, Served<Self>>],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::NegotiateCryptoSessionKeyExchange`: left out, it refuses.
    fn video_context_video_context_negotiate_crypto_session_key_exchange(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::EncryptionBlt`: left out, it refuses.
    fn video_context_video_context_encryption_blt(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
        src_surface: &ServedTexture2D<Self>,
        dst_surface: &ServedTexture2D<Self>,
        iv: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) {
    }
    /// `ID3D11VideoContext::DecryptionBlt`: left out, it refuses.
    fn video_context_video_context_decryption_blt(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
        src_surface: &ServedTexture2D<Self>,
        dst_surface: &ServedTexture2D<Self>,
        encrypted_block_info: Option<&direct3d_11::structures::EncryptedBlockInfo>,
        content_key: Option<&[u8]>,
        iv: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) {
    }
    /// `ID3D11VideoContext::StartSessionKeyRefresh`: left out, it refuses.
    fn video_context_video_context_start_session_key_refresh(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
        random_number: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) {
    }
    /// `ID3D11VideoContext::FinishSessionKeyRefresh`: left out, it refuses.
    fn video_context_video_context_finish_session_key_refresh(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
    ) {
    }
    /// `ID3D11VideoContext::GetEncryptionBltKey`: left out, it refuses.
    fn video_context_video_context_get_encryption_blt_key(
        object: &Self::VideoContext,
        crypto_session: &ServedCryptoSession<Self>,
        readback_key: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange`: left out, it refuses.
    fn video_context_video_context_negotiate_authenticated_channel_key_exchange(
        object: &Self::VideoContext,
        channel: &ServedAuthenticatedChannel<Self>,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::QueryAuthenticatedChannel`: left out, it refuses.
    fn video_context_video_context_query_authenticated_channel(
        object: &Self::VideoContext,
        channel: &ServedAuthenticatedChannel<Self>,
        input: &[u8],
        output: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::ConfigureAuthenticatedChannel`: left out, it refuses.
    fn video_context_video_context_configure_authenticated_channel(
        object: &Self::VideoContext,
        channel: &ServedAuthenticatedChannel<Self>,
        input: &[u8],
    ) -> Result<
        direct3d_11::structures::AuthenticatedConfigureOutput,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoContext::VideoProcessorSetStreamRotation`: left out, it refuses.
    fn video_context_video_context_video_processor_set_stream_rotation(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
        enable: bool,
        rotation: direct3d_11::enumerations::VideoProcessorRotation,
    ) {
    }
    /// `ID3D11VideoContext::VideoProcessorGetStreamRotation`: left out, it refuses.
    fn video_context_video_context_video_processor_get_stream_rotation(
        object: &Self::VideoContext,
        video_processor: &ServedVideoProcessor<Self>,
        stream_index: u32,
    ) -> (bool, direct3d_11::enumerations::VideoProcessorRotation) {
        (Default::default(), Default::default())
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_context_device_child_get_device(
        object: &Self::VideoContext,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_context_device_child_get_private_data(
        object: &Self::VideoContext,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_context_device_child_set_private_data(
        object: &Self::VideoContext,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_context_device_child_set_private_data_interface(
        object: &Self::VideoContext,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_context_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoContext,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_context_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoContext,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDecoder::GetCreationParameters`: left out, it refuses.
    fn video_decoder_video_decoder_get_creation_parameters(
        object: &Self::VideoDecoder,
    ) -> Result<
        (
            direct3d_11::structures::VideoDecoderDesc,
            direct3d_11::structures::VideoDecoderConfig,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDecoder::GetDriverHandle`: left out, it refuses.
    fn video_decoder_video_decoder_get_driver_handle(
        object: &Self::VideoDecoder,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_decoder_device_child_get_device(
        object: &Self::VideoDecoder,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_decoder_device_child_get_private_data(
        object: &Self::VideoDecoder,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_decoder_device_child_set_private_data(
        object: &Self::VideoDecoder,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_decoder_device_child_set_private_data_interface(
        object: &Self::VideoDecoder,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_decoder_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoDecoder,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_decoder_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoDecoder,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDecoderOutputView::GetDesc`: left out, it refuses.
    fn video_decoder_output_view_video_decoder_output_view_get_desc(
        object: &Self::VideoDecoderOutputView,
    ) -> direct3d_11::structures::VideoDecoderOutputViewDesc {
        direct3d_11::structures::VideoDecoderOutputViewDesc {
            decode_profile: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::VideoDecoderOutputViewDescAnonymous {
                texture_2d: direct3d_11::structures::Tex2DVdov {
                    array_slice: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn video_decoder_output_view_view_get_resource(
        object: &Self::VideoDecoderOutputView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_decoder_output_view_device_child_get_device(
        object: &Self::VideoDecoderOutputView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_decoder_output_view_device_child_get_private_data(
        object: &Self::VideoDecoderOutputView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_decoder_output_view_device_child_set_private_data(
        object: &Self::VideoDecoderOutputView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_decoder_output_view_device_child_set_private_data_interface(
        object: &Self::VideoDecoderOutputView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_decoder_output_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoDecoderOutputView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_decoder_output_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoDecoderOutputView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice2::CheckFeatureSupport`: left out, it refuses.
    fn video_device_video_device2_check_feature_support(
        object: &Self::VideoDevice,
        feature: direct3d_11::enumerations::FeatureVideo,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT`: left out, it refuses.
    fn video_device_video_device2_negotiate_crypto_session_key_exchange_mt(
        object: &Self::VideoDevice,
        crypto_session: &ServedCryptoSession<Self>,
        flags: direct3d_11::enumerations::CryptoSessionKeyExchangeFlags,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize`: left out, it refuses.
    fn video_device_video_device1_get_crypto_session_private_data_size(
        object: &Self::VideoDevice,
        crypto_type: &component_object_model::structures::Guid,
        decoder_profile: Option<&component_object_model::structures::Guid>,
        key_exchange_type: &component_object_model::structures::Guid,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice1::GetVideoDecoderCaps`: left out, it refuses.
    fn video_device_video_device1_get_video_decoder_caps(
        object: &Self::VideoDevice,
        decoder_profile: &component_object_model::structures::Guid,
        sample_width: u32,
        sample_height: u32,
        frame_rate: &directx_graphics_infrastructure::structures::Rational,
        bit_rate: u32,
        crypto_type: Option<&component_object_model::structures::Guid>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice1::CheckVideoDecoderDownsampling`: left out, it refuses.
    fn video_device_video_device1_check_video_decoder_downsampling(
        object: &Self::VideoDevice,
        input_desc: &direct3d_11::structures::VideoDecoderDesc,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        input_config: &direct3d_11::structures::VideoDecoderConfig,
        frame_rate: &directx_graphics_infrastructure::structures::Rational,
        output_desc: &direct3d_11::structures::VideoSampleDesc,
    ) -> Result<(bool, bool), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters`: left out, it refuses.
    fn video_device_video_device1_recommend_video_decoder_downsample_parameters(
        object: &Self::VideoDevice,
        input_desc: &direct3d_11::structures::VideoDecoderDesc,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        input_config: &direct3d_11::structures::VideoDecoderConfig,
        frame_rate: &directx_graphics_infrastructure::structures::Rational,
    ) -> Result<direct3d_11::structures::VideoSampleDesc, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateVideoDecoder`: left out, it refuses.
    fn video_device_video_device_create_video_decoder(
        object: &Self::VideoDevice,
        video_desc: &direct3d_11::structures::VideoDecoderDesc,
        config: &direct3d_11::structures::VideoDecoderConfig,
    ) -> Result<ServedVideoDecoder<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateVideoProcessor`: left out, it refuses.
    fn video_device_video_device_create_video_processor(
        object: &Self::VideoDevice,
        enum_: &ServedVideoProcessorEnumerator<Self>,
        rate_conversion_index: u32,
    ) -> Result<ServedVideoProcessor<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateAuthenticatedChannel`: left out, it refuses.
    fn video_device_video_device_create_authenticated_channel(
        object: &Self::VideoDevice,
        channel_type: direct3d_11::enumerations::AuthenticatedChannelType,
    ) -> Result<ServedAuthenticatedChannel<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateCryptoSession`: left out, it refuses.
    fn video_device_video_device_create_crypto_session(
        object: &Self::VideoDevice,
        crypto_type: &component_object_model::structures::Guid,
        decoder_profile: Option<&component_object_model::structures::Guid>,
        key_exchange_type: &component_object_model::structures::Guid,
    ) -> Result<ServedCryptoSession<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateVideoDecoderOutputView`: left out, it refuses.
    fn video_device_video_device_create_video_decoder_output_view(
        object: &Self::VideoDevice,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        desc: &direct3d_11::structures::VideoDecoderOutputViewDesc,
    ) -> Result<ServedVideoDecoderOutputView<Self>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateVideoProcessorInputView`: left out, it refuses.
    fn video_device_video_device_create_video_processor_input_view(
        object: &Self::VideoDevice,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        enum_: &ServedVideoProcessorEnumerator<Self>,
        desc: &direct3d_11::structures::VideoProcessorInputViewDesc,
    ) -> Result<ServedVideoProcessorInputView<Self>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateVideoProcessorOutputView`: left out, it refuses.
    fn video_device_video_device_create_video_processor_output_view(
        object: &Self::VideoDevice,
        resource: direct3d_11::ResourceRef<'_, Served<Self>>,
        enum_: &ServedVideoProcessorEnumerator<Self>,
        desc: &direct3d_11::structures::VideoProcessorOutputViewDesc,
    ) -> Result<ServedVideoProcessorOutputView<Self>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CreateVideoProcessorEnumerator`: left out, it refuses.
    fn video_device_video_device_create_video_processor_enumerator(
        object: &Self::VideoDevice,
        desc: &direct3d_11::structures::VideoProcessorContentDesc,
    ) -> Result<ServedVideoProcessorEnumerator<Self>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::GetVideoDecoderProfileCount`: left out, it refuses.
    fn video_device_video_device_get_video_decoder_profile_count(
        object: &Self::VideoDevice,
    ) -> u32 {
        Default::default()
    }
    /// `ID3D11VideoDevice::GetVideoDecoderProfile`: left out, it refuses.
    fn video_device_video_device_get_video_decoder_profile(
        object: &Self::VideoDevice,
        index: u32,
    ) -> Result<component_object_model::structures::Guid, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CheckVideoDecoderFormat`: left out, it refuses.
    fn video_device_video_device_check_video_decoder_format(
        object: &Self::VideoDevice,
        decoder_profile: &component_object_model::structures::Guid,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) -> Result<bool, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::GetVideoDecoderConfigCount`: left out, it refuses.
    fn video_device_video_device_get_video_decoder_config_count(
        object: &Self::VideoDevice,
        desc: &direct3d_11::structures::VideoDecoderDesc,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::GetVideoDecoderConfig`: left out, it refuses.
    fn video_device_video_device_get_video_decoder_config(
        object: &Self::VideoDevice,
        desc: &direct3d_11::structures::VideoDecoderDesc,
        index: u32,
    ) -> Result<
        direct3d_11::structures::VideoDecoderConfig,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::GetContentProtectionCaps`: left out, it refuses.
    fn video_device_video_device_get_content_protection_caps(
        object: &Self::VideoDevice,
        crypto_type: Option<&component_object_model::structures::Guid>,
        decoder_profile: Option<&component_object_model::structures::Guid>,
    ) -> Result<
        direct3d_11::structures::VideoContentProtectionCaps,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::CheckCryptoKeyExchange`: left out, it refuses.
    fn video_device_video_device_check_crypto_key_exchange(
        object: &Self::VideoDevice,
        crypto_type: &component_object_model::structures::Guid,
        decoder_profile: Option<&component_object_model::structures::Guid>,
        index: u32,
    ) -> Result<component_object_model::structures::Guid, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::SetPrivateData`: left out, it refuses.
    fn video_device_video_device_set_private_data(
        object: &Self::VideoDevice,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoDevice::SetPrivateDataInterface`: left out, it refuses.
    fn video_device_video_device_set_private_data_interface(
        object: &Self::VideoDevice,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_device_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoDevice,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_device_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoDevice,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessor::GetContentDesc`: left out, it refuses.
    fn video_processor_video_processor_get_content_desc(
        object: &Self::VideoProcessor,
    ) -> direct3d_11::structures::VideoProcessorContentDesc {
        direct3d_11::structures::VideoProcessorContentDesc {
            input_frame_format: Default::default(),
            input_frame_rate: directx_graphics_infrastructure::structures::Rational {
                numerator: Default::default(),
                denominator: Default::default(),
            },
            input_width: Default::default(),
            input_height: Default::default(),
            output_frame_rate: directx_graphics_infrastructure::structures::Rational {
                numerator: Default::default(),
                denominator: Default::default(),
            },
            output_width: Default::default(),
            output_height: Default::default(),
            usage: Default::default(),
        }
    }
    /// `ID3D11VideoProcessor::GetRateConversionCaps`: left out, it refuses.
    fn video_processor_video_processor_get_rate_conversion_caps(
        object: &Self::VideoProcessor,
    ) -> direct3d_11::structures::VideoProcessorRateConversionCaps {
        direct3d_11::structures::VideoProcessorRateConversionCaps {
            past_frames: Default::default(),
            future_frames: Default::default(),
            processor_caps: Default::default(),
            i_telecine_caps: Default::default(),
            custom_rate_count: Default::default(),
        }
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_processor_device_child_get_device(
        object: &Self::VideoProcessor,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_processor_device_child_get_private_data(
        object: &Self::VideoProcessor,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_processor_device_child_set_private_data(
        object: &Self::VideoProcessor,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_processor_device_child_set_private_data_interface(
        object: &Self::VideoProcessor,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_processor_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoProcessor,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_processor_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoProcessor,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator1_check_video_processor_format_conversion(
        object: &Self::VideoProcessorEnumerator,
        input_format: directx_graphics_infrastructure::enumerations::Format,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        output_format: directx_graphics_infrastructure::enumerations::Format,
        output_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<bool, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator_get_video_processor_content_desc(
        object: &Self::VideoProcessorEnumerator,
    ) -> Result<
        direct3d_11::structures::VideoProcessorContentDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator_check_video_processor_format(
        object: &Self::VideoProcessorEnumerator,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator_get_video_processor_caps(
        object: &Self::VideoProcessorEnumerator,
    ) -> Result<
        direct3d_11::structures::VideoProcessorCaps,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator_get_video_processor_rate_conversion_caps(
        object: &Self::VideoProcessorEnumerator,
        type_index: u32,
    ) -> Result<
        direct3d_11::structures::VideoProcessorRateConversionCaps,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator_get_video_processor_custom_rate(
        object: &Self::VideoProcessorEnumerator,
        type_index: u32,
        custom_rate_index: u32,
    ) -> Result<
        direct3d_11::structures::VideoProcessorCustomRate,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange`: left out, it refuses.
    fn video_processor_enumerator_video_processor_enumerator_get_video_processor_filter_range(
        object: &Self::VideoProcessorEnumerator,
        filter: direct3d_11::enumerations::VideoProcessorFilter,
    ) -> Result<
        direct3d_11::structures::VideoProcessorFilterRange,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_processor_enumerator_device_child_get_device(
        object: &Self::VideoProcessorEnumerator,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_processor_enumerator_device_child_get_private_data(
        object: &Self::VideoProcessorEnumerator,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_processor_enumerator_device_child_set_private_data(
        object: &Self::VideoProcessorEnumerator,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_processor_enumerator_device_child_set_private_data_interface(
        object: &Self::VideoProcessorEnumerator,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_processor_enumerator_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoProcessorEnumerator,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_processor_enumerator_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoProcessorEnumerator,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorInputView::GetDesc`: left out, it refuses.
    fn video_processor_input_view_video_processor_input_view_get_desc(
        object: &Self::VideoProcessorInputView,
    ) -> direct3d_11::structures::VideoProcessorInputViewDesc {
        direct3d_11::structures::VideoProcessorInputViewDesc {
            four_cc: Default::default(),
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::VideoProcessorInputViewDescAnonymous {
                texture_2d: direct3d_11::structures::Tex2DVpiv {
                    mip_slice: Default::default(),
                    array_slice: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn video_processor_input_view_view_get_resource(
        object: &Self::VideoProcessorInputView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_processor_input_view_device_child_get_device(
        object: &Self::VideoProcessorInputView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_processor_input_view_device_child_get_private_data(
        object: &Self::VideoProcessorInputView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_processor_input_view_device_child_set_private_data(
        object: &Self::VideoProcessorInputView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_processor_input_view_device_child_set_private_data_interface(
        object: &Self::VideoProcessorInputView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_processor_input_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoProcessorInputView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_processor_input_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoProcessorInputView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11VideoProcessorOutputView::GetDesc`: left out, it refuses.
    fn video_processor_output_view_video_processor_output_view_get_desc(
        object: &Self::VideoProcessorOutputView,
    ) -> direct3d_11::structures::VideoProcessorOutputViewDesc {
        direct3d_11::structures::VideoProcessorOutputViewDesc {
            view_dimension: Default::default(),
            anonymous: direct3d_11::structures::VideoProcessorOutputViewDescAnonymous {
                texture_2d: direct3d_11::structures::Tex2DVpov {
                    mip_slice: Default::default(),
                },
                texture_2d_array: direct3d_11::structures::Tex2DArrayVpov {
                    mip_slice: Default::default(),
                    first_array_slice: Default::default(),
                    array_size: Default::default(),
                },
            },
        }
    }
    /// `ID3D11View::GetResource`: left out, it refuses.
    fn video_processor_output_view_view_get_resource(
        object: &Self::VideoProcessorOutputView,
    ) -> Option<direct3d_11::ResourceObject<Served<Self>>> {
        None
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn video_processor_output_view_device_child_get_device(
        object: &Self::VideoProcessorOutputView,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn video_processor_output_view_device_child_get_private_data(
        object: &Self::VideoProcessorOutputView,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn video_processor_output_view_device_child_set_private_data(
        object: &Self::VideoProcessorOutputView,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn video_processor_output_view_device_child_set_private_data_interface(
        object: &Self::VideoProcessorOutputView,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn video_processor_output_view_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::VideoProcessorOutputView,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn video_processor_output_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::VideoProcessorOutputView,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::GetDevice`: left out, it refuses.
    fn device_context_state_device_child_get_device(
        object: &Self::DeviceContextState,
    ) -> Option<ServedDevice<Self>> {
        None
    }
    /// `ID3D11DeviceChild::GetPrivateData`: left out, it refuses.
    fn device_context_state_device_child_get_private_data(
        object: &Self::DeviceContextState,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateData`: left out, it refuses.
    fn device_context_state_device_child_set_private_data(
        object: &Self::DeviceContextState,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D11DeviceChild::SetPrivateDataInterface`: left out, it refuses.
    fn device_context_state_device_child_set_private_data_interface(
        object: &Self::DeviceContextState,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn device_context_state_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::DeviceContextState,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn device_context_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::DeviceContextState,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DUserDefinedAnnotation::BeginEvent`: left out, it refuses.
    fn user_defined_annotation_user_defined_annotation_begin_event(
        object: &Self::UserDefinedAnnotation,
        name: &[u16],
    ) -> i32 {
        Default::default()
    }
    /// `ID3DUserDefinedAnnotation::EndEvent`: left out, it refuses.
    fn user_defined_annotation_user_defined_annotation_end_event(
        object: &Self::UserDefinedAnnotation,
    ) -> i32 {
        Default::default()
    }
    /// `ID3DUserDefinedAnnotation::SetMarker`: left out, it refuses.
    fn user_defined_annotation_user_defined_annotation_set_marker(
        object: &Self::UserDefinedAnnotation,
        name: &[u16],
    ) {
    }
    /// `ID3DUserDefinedAnnotation::GetStatus`: left out, it refuses.
    fn user_defined_annotation_user_defined_annotation_get_status(
        object: &Self::UserDefinedAnnotation,
    ) -> bool {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn user_defined_annotation_direct3d_common_destruction_notifier_register_destruction_callback(
        object: &Self::UserDefinedAnnotation,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn user_defined_annotation_direct3d_common_destruction_notifier_unregister_destruction_callback(
        object: &Self::UserDefinedAnnotation,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DBlob::GetBufferPointer`: left out, it refuses.
    fn direct_3d_common_blob_blob_get_buffer_pointer(object: &Self::Direct3DCommonBlob) -> u8 {
        Default::default()
    }
    /// `ID3DBlob::GetBufferSize`: left out, it refuses.
    fn direct_3d_common_blob_blob_get_buffer_size(object: &Self::Direct3DCommonBlob) -> usize {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn direct_3d_common_destruction_notifier_destruction_notifier_register_destruction_callback(
        object: &Self::Direct3DCommonDestructionNotifier,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn direct_3d_common_destruction_notifier_destruction_notifier_unregister_destruction_callback(
        object: &Self::Direct3DCommonDestructionNotifier,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter4::GetDesc3`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter4_get_desc3(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc3,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter3_register_hardware_content_protection_teardown_status_event(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter3_unregister_hardware_content_protection_teardown_status(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        dw_cookie: u32,
    ) {
    }
    /// `IDXGIAdapter3::QueryVideoMemoryInfo`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter3_query_video_memory_info(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
    ) -> Result<
        directx_graphics_infrastructure::structures::QueryVideoMemoryInfo,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::SetVideoMemoryReservation`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter3_set_video_memory_reservation(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
        reservation: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter3_register_video_memory_budget_change_notification_event(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter3_unregister_video_memory_budget_change_notification(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        dw_cookie: u32,
    ) {
    }
    /// `IDXGIAdapter2::GetDesc2`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter2_get_desc2(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc2,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter1::GetDesc1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter1_get_desc1(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter::EnumOutputs`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter_enum_outputs(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        output: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureOutput<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter::GetDesc`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter_get_desc(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIAdapter::CheckInterfaceSupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_adapter_check_interface_support(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        interface_name: &component_object_model::structures::Guid,
    ) -> Result<i64, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_adapter_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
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
    fn direct_x_graphics_infrastructure_adapter_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureAdapter,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDebug1::EnableLeakTrackingForThread`: left out, it refuses.
    fn direct_x_graphics_infrastructure_debug_debug1_enable_leak_tracking_for_thread(
        object: &Self::DirectXGraphicsInfrastructureDebug,
    ) {
    }
    /// `IDXGIDebug1::DisableLeakTrackingForThread`: left out, it refuses.
    fn direct_x_graphics_infrastructure_debug_debug1_disable_leak_tracking_for_thread(
        object: &Self::DirectXGraphicsInfrastructureDebug,
    ) {
    }
    /// `IDXGIDebug1::IsLeakTrackingEnabledForThread`: left out, it refuses.
    fn direct_x_graphics_infrastructure_debug_debug1_is_leak_tracking_enabled_for_thread(
        object: &Self::DirectXGraphicsInfrastructureDebug,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIDebug::ReportLiveObjects`: left out, it refuses.
    fn direct_x_graphics_infrastructure_debug_debug_report_live_objects(
        object: &Self::DirectXGraphicsInfrastructureDebug,
        apiid: component_object_model::structures::Guid,
        flags: directx_graphics_infrastructure::enumerations::DebugRloFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::PresentBuffer`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_present_buffer(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
        buffer_to_present: u32,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetSourceRect`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_source_rect(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetTargetRect`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_target_rect(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetDestSize`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_dest_size(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetSourceRect`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_source_rect(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetTargetRect`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_target_rect(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetDestSize`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_dest_size(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::SetColorSpace`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_color_space(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
        color_space: directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDecodeSwapChain::GetColorSpace`: left out, it refuses.
    fn direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_color_space(
        object: &Self::DirectXGraphicsInfrastructureDecodeSwapChain,
    ) -> directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags {
        Default::default()
    }
    /// `IDXGIDevice4::OfferResources1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device4_offer_resources1(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice4::ReclaimResources1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device4_reclaim_resources1(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice3::Trim`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device3_trim(
        object: &Self::DirectXGraphicsInfrastructureDevice,
    ) {
    }
    /// `IDXGIDevice2::OfferResources`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device2_offer_resources(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::ReclaimResources`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device2_reclaim_resources(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        resources: &[Option<&ServedDirectXGraphicsInfrastructureResource<Self>>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice2::EnqueueSetEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device2_enqueue_set_event(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice1::SetMaximumFrameLatency`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device1_set_maximum_frame_latency(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice1::GetMaximumFrameLatency`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device1_get_maximum_frame_latency(
        object: &Self::DirectXGraphicsInfrastructureDevice,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::GetAdapter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device_get_adapter(
        object: &Self::DirectXGraphicsInfrastructureDevice,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureAdapter<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::CreateSurface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device_create_surface(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        desc: &directx_graphics_infrastructure::structures::SurfaceDesc,
        num_surfaces: u32,
        usage: directx_graphics_infrastructure::enumerations::Usage,
        shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>,
    ) -> Result<
        Vec<Option<ServedDirectXGraphicsInfrastructureSurface<Self>>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::QueryResourceResidency`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device_query_resource_residency(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::SetGPUThreadPriority`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device_set_gpu_thread_priority(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDevice::GetGPUThreadPriority`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_device_get_gpu_thread_priority(
        object: &Self::DirectXGraphicsInfrastructureDevice,
    ) -> Result<i32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_device_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureDevice,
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
    fn direct_x_graphics_infrastructure_device_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureDevice,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDisplayControl::IsStereoEnabled`: left out, it refuses.
    fn direct_x_graphics_infrastructure_display_control_display_control_is_stereo_enabled(
        object: &Self::DirectXGraphicsInfrastructureDisplayControl,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIDisplayControl::SetStereoEnabled`: left out, it refuses.
    fn direct_x_graphics_infrastructure_display_control_display_control_set_stereo_enabled(
        object: &Self::DirectXGraphicsInfrastructureDisplayControl,
        enabled: bool,
    ) {
    }
    /// `IDXGIFactory7::RegisterAdaptersChangedEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory7_register_adapters_changed_event(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory7::UnregisterAdaptersChangedEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory7_unregister_adapters_changed_event(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        dw_cookie: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory6::EnumAdapterByGpuPreference`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory6_enum_adapter_by_gpu_preference(
        object: &Self::DirectXGraphicsInfrastructureFactory,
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
    fn direct_x_graphics_infrastructure_factory_factory5_check_feature_support(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        feature: directx_graphics_infrastructure::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory4::EnumAdapterByLuid`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory4_enum_adapter_by_luid(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        adapter_luid: component_object_model::structures::Luid,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory4::EnumWarpAdapter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory4_enum_warp_adapter(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory3::GetCreationFlags`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory3_get_creation_flags(
        object: &Self::DirectXGraphicsInfrastructureFactory,
    ) -> directx_graphics_infrastructure::enumerations::CreateFactoryFlags {
        Default::default()
    }
    /// `IDXGIFactory2::IsWindowedStereoEnabled`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_is_windowed_stereo_enabled(
        object: &Self::DirectXGraphicsInfrastructureFactory,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIFactory2::CreateSwapChainForHwnd`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_create_swap_chain_for_hwnd(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        h_wnd: component_object_model::structures::Hwnd,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        fullscreen_desc: Option<
            &directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        >,
        restrict_to_output: Option<&ServedDirectXGraphicsInfrastructureOutput<Self>>,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSwapChain<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::CreateSwapChainForCoreWindow`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_create_swap_chain_for_core_window(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        window: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<&ServedDirectXGraphicsInfrastructureOutput<Self>>,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSwapChain<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::GetSharedResourceAdapterLuid`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_get_shared_resource_adapter_luid(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        h_resource: component_object_model::structures::Handle,
    ) -> Result<component_object_model::structures::Luid, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::RegisterStereoStatusWindow`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_register_stereo_status_window(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::RegisterStereoStatusEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_register_stereo_status_event(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::UnregisterStereoStatus`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_unregister_stereo_status(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        dw_cookie: u32,
    ) {
    }
    /// `IDXGIFactory2::RegisterOcclusionStatusWindow`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_register_occlusion_status_window(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::RegisterOcclusionStatusEvent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_register_occlusion_status_event(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory2::UnregisterOcclusionStatus`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_unregister_occlusion_status(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        dw_cookie: u32,
    ) {
    }
    /// `IDXGIFactory2::CreateSwapChainForComposition`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory2_create_swap_chain_for_composition(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<&ServedDirectXGraphicsInfrastructureOutput<Self>>,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSwapChain<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory1::EnumAdapters1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory1_enum_adapters1(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        adapter: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureAdapter<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory1::IsCurrent`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory1_is_current(
        object: &Self::DirectXGraphicsInfrastructureFactory,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIFactory::EnumAdapters`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory_enum_adapters(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        adapter: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureAdapter<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::MakeWindowAssociation`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory_make_window_association(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        window_handle: component_object_model::structures::Hwnd,
        flags: directx_graphics_infrastructure::enumerations::MwaFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::GetWindowAssociation`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory_get_window_association(
        object: &Self::DirectXGraphicsInfrastructureFactory,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::CreateSwapChain`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory_create_swap_chain(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSwapChain<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactory::CreateSoftwareAdapter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_factory_create_software_adapter(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        module: component_object_model::structures::Hmodule,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureAdapter<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureFactory,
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
    fn direct_x_graphics_infrastructure_factory_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureFactory,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_media_factory_media_create_swap_chain_for_composition_surface_handle(
        object: &Self::DirectXGraphicsInfrastructureFactoryMedia,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        h_surface: component_object_model::structures::Handle,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc1,
        restrict_to_output: Option<&ServedDirectXGraphicsInfrastructureOutput<Self>>,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSwapChain<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle`: left out, it refuses.
    fn direct_x_graphics_infrastructure_factory_media_factory_media_create_decode_swap_chain_for_composition_surface_handle(
        object: &Self::DirectXGraphicsInfrastructureFactoryMedia,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        h_surface: component_object_model::structures::Handle,
        desc: &directx_graphics_infrastructure::structures::DecodeSwapChainDesc,
        yuv_decode_buffers: &ServedDirectXGraphicsInfrastructureResource<Self>,
        restrict_to_output: Option<&ServedDirectXGraphicsInfrastructureOutput<Self>>,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureDecodeSwapChain<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetMessageCountLimit`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_set_message_count_limit(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::ClearStoredMessages`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_clear_stored_messages(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::GetMessage`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_message(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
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
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_num_stored_messages_allowed_by_retrieval_filters(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumStoredMessages`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_num_stored_messages(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_num_messages_discarded_by_message_count_limit(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetMessageCountLimit`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_message_count_limit(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_num_messages_allowed_by_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_num_messages_denied_by_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        Default::default()
    }
    /// `IDXGIInfoQueue::AddStorageFilterEntries`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_add_storage_filter_entries(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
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
    fn direct_x_graphics_infrastructure_info_queue_info_queue_clear_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::PushEmptyStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_empty_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushDenyAllStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_deny_all_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushCopyOfStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_copy_of_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PopStorageFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_pop_storage_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::GetStorageFilterStackSize`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_storage_filter_stack_size(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        Default::default()
    }
    /// `IDXGIInfoQueue::AddRetrievalFilterEntries`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_add_retrieval_filter_entries(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetRetrievalFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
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
    fn direct_x_graphics_infrastructure_info_queue_info_queue_clear_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::PushEmptyRetrievalFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_empty_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushDenyAllRetrievalFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_deny_all_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushCopyOfRetrievalFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_copy_of_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PushRetrievalFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_push_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::PopRetrievalFilter`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_pop_retrieval_filter(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) {
    }
    /// `IDXGIInfoQueue::GetRetrievalFilterStackSize`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_retrieval_filter_stack_size(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        Default::default()
    }
    /// `IDXGIInfoQueue::AddMessage`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_add_message(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        id: i32,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::AddApplicationMessage`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_add_application_message(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetBreakOnCategory`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_set_break_on_category(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetBreakOnSeverity`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_set_break_on_severity(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::SetBreakOnID`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_set_break_on_id(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        id: i32,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIInfoQueue::GetBreakOnCategory`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_break_on_category(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetBreakOnSeverity`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_break_on_severity(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIInfoQueue::GetBreakOnID`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_break_on_id(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        id: i32,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIInfoQueue::SetMuteDebugOutput`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_set_mute_debug_output(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
        b_mute: bool,
    ) {
    }
    /// `IDXGIInfoQueue::GetMuteDebugOutput`: left out, it refuses.
    fn direct_x_graphics_infrastructure_info_queue_info_queue_get_mute_debug_output(
        object: &Self::DirectXGraphicsInfrastructureInfoQueue,
        producer: component_object_model::structures::Guid,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIKeyedMutex::AcquireSync`: left out, it refuses.
    fn direct_x_graphics_infrastructure_keyed_mutex_keyed_mutex_acquire_sync(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
        key: u64,
        dw_milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIKeyedMutex::ReleaseSync`: left out, it refuses.
    fn direct_x_graphics_infrastructure_keyed_mutex_keyed_mutex_release_sync(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
        key: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn direct_x_graphics_infrastructure_keyed_mutex_device_sub_object_get_device(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_keyed_mutex_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_keyed_mutex_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_keyed_mutex_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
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
    fn direct_x_graphics_infrastructure_keyed_mutex_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureKeyedMutex,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput6::GetDesc1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output6_get_desc1(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput6::CheckHardwareCompositionSupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output6_check_hardware_composition_support(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput5::DuplicateOutput1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output5_duplicate_output1(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        flags: u32,
        supported_formats: &[directx_graphics_infrastructure::enumerations::Format],
    ) -> Result<
        ServedDirectXGraphicsInfrastructureOutputDuplication<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput4::CheckOverlayColorSpaceSupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output4_check_overlay_color_space_support(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        format: directx_graphics_infrastructure::enumerations::Format,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput3::CheckOverlaySupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output3_check_overlay_support(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput2::SupportsOverlays`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output2_supports_overlays(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> bool {
        Default::default()
    }
    /// `IDXGIOutput1::GetDisplayModeList1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output1_get_display_mode_list1(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc1>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput1::FindClosestMatchingMode1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output1_find_closest_matching_mode1(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc1,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput1::GetDisplaySurfaceData1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output1_get_display_surface_data1(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        destination: &ServedDirectXGraphicsInfrastructureResource<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput1::DuplicateOutput`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output1_duplicate_output(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureOutputDuplication<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetDesc`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_get_desc(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetDisplayModeList`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_get_display_mode_list(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::FindClosestMatchingMode`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_find_closest_matching_mode(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::WaitForVBlank`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_wait_for_v_blank(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::TakeOwnership`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_take_ownership(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        device: directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>,
        exclusive: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::ReleaseOwnership`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_release_ownership(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) {
    }
    /// `IDXGIOutput::GetGammaControlCapabilities`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_get_gamma_control_capabilities(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControlCapabilities,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::SetGammaControl`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_set_gamma_control(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        array: &directx_graphics_infrastructure::structures::GammaControl,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetGammaControl`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_get_gamma_control(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControl,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::SetDisplaySurface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_set_display_surface(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        scanout_surface: &ServedDirectXGraphicsInfrastructureSurface<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetDisplaySurfaceData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_get_display_surface_data(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        destination: &ServedDirectXGraphicsInfrastructureSurface<Self>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutput::GetFrameStatistics`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_output_get_frame_statistics(
        object: &Self::DirectXGraphicsInfrastructureOutput,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureOutput,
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
    fn direct_x_graphics_infrastructure_output_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureOutput,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetDesc`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_get_desc(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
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
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_acquire_next_frame(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
        timeout_in_milliseconds: u32,
    ) -> Result<
        (
            directx_graphics_infrastructure::structures::OutduplFrameInfo,
            ServedDirectXGraphicsInfrastructureResource<Self>,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetFrameDirtyRects`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_get_frame_dirty_rects(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
        dirty_rects_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetFrameMoveRects`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_get_frame_move_rects(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
        move_rect_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::GetFramePointerShape`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_get_frame_pointer_shape(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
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
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_map_desktop_surface(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::UnMapDesktopSurface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_un_map_desktop_surface(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIOutputDuplication::ReleaseFrame`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_output_duplication_release_frame(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_output_duplication_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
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
    fn direct_x_graphics_infrastructure_output_duplication_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureOutputDuplication,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSubresourceSurface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_resource1_create_subresource_surface(
        object: &Self::DirectXGraphicsInfrastructureResource,
        index: u32,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureSurface<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource1::CreateSharedHandle`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_resource1_create_shared_handle(
        object: &Self::DirectXGraphicsInfrastructureResource,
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
    fn direct_x_graphics_infrastructure_resource_resource_get_shared_handle(
        object: &Self::DirectXGraphicsInfrastructureResource,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetUsage`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_resource_get_usage(
        object: &Self::DirectXGraphicsInfrastructureResource,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::SetEvictionPriority`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_resource_set_eviction_priority(
        object: &Self::DirectXGraphicsInfrastructureResource,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIResource::GetEvictionPriority`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_resource_get_eviction_priority(
        object: &Self::DirectXGraphicsInfrastructureResource,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_device_sub_object_get_device(
        object: &Self::DirectXGraphicsInfrastructureResource,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureResource,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureResource,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_resource_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureResource,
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
    fn direct_x_graphics_infrastructure_resource_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureResource,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface2::GetResource`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_surface2_get_resource(
        object: &Self::DirectXGraphicsInfrastructureSurface,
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
    fn direct_x_graphics_infrastructure_surface_surface1_get_dc(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface1::ReleaseDC`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_surface1_release_dc(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::GetDesc`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_surface_get_desc(
        object: &Self::DirectXGraphicsInfrastructureSurface,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::Map`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_surface_map(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISurface::Unmap`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_surface_unmap(
        object: &Self::DirectXGraphicsInfrastructureSurface,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_device_sub_object_get_device(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_surface_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureSurface,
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
    fn direct_x_graphics_infrastructure_surface_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureSurface,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain4::SetHDRMetaData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain4_set_hdr_meta_data(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        meta_data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain3::GetCurrentBackBufferIndex`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain3_get_current_back_buffer_index(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> u32 {
        Default::default()
    }
    /// `IDXGISwapChain3::CheckColorSpaceSupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain3_check_color_space_support(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain3::SetColorSpace1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain3_set_color_space1(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain3::ResizeBuffers1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain3_resize_buffers1(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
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
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_set_source_size(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetSourceSize`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_source_size(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::SetMaximumFrameLatency`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_set_maximum_frame_latency(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetMaximumFrameLatency`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_maximum_frame_latency(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetFrameLatencyWaitableObject`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_frame_latency_waitable_object(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> component_object_model::structures::Handle {
        Default::default()
    }
    /// `IDXGISwapChain2::SetMatrixTransform`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_set_matrix_transform(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        matrix: &directx_graphics_infrastructure::structures::Matrix3x2F,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain2::GetMatrixTransform`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_matrix_transform(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::Matrix3x2F,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetDesc1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_desc1(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc1,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetFullscreenDesc`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_fullscreen_desc(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetHwnd`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_hwnd(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetCoreWindow`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_core_window(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        refiid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::Present1`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_present1(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        sync_interval: u32,
        present_flags: directx_graphics_infrastructure::enumerations::Present,
        present_parameters: &directx_graphics_infrastructure::structures::PresentParameters,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::IsTemporaryMonoSupported`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_is_temporary_mono_supported(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> bool {
        Default::default()
    }
    /// `IDXGISwapChain1::GetRestrictToOutput`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_restrict_to_output(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        Option<ServedDirectXGraphicsInfrastructureOutput<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::SetBackgroundColor`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_set_background_color(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        color: &directx_graphics_infrastructure::structures::Rgba,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetBackgroundColor`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_background_color(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::Rgba,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::SetRotation`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_set_rotation(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        rotation: directx_graphics_infrastructure::enumerations::ModeRotation,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain1::GetRotation`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_rotation(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ModeRotation,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::Present`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_present(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetBuffer`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_get_buffer(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        buffer: u32,
    ) -> Result<ServedTexture2D<Self>, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::SetFullscreenState`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_set_fullscreen_state(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        fullscreen: bool,
        target: Option<&ServedDirectXGraphicsInfrastructureOutput<Self>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetFullscreenState`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_get_fullscreen_state(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        (bool, ServedDirectXGraphicsInfrastructureOutput<Self>),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetDesc`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_get_desc(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::ResizeBuffers`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_resize_buffers(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        buffer_count: u32,
        width: u32,
        height: u32,
        new_format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::ResizeTarget`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_resize_target(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        new_target_parameters: &directx_graphics_infrastructure::structures::ModeDesc,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetContainingOutput`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_get_containing_output(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        ServedDirectXGraphicsInfrastructureOutput<Self>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetFrameStatistics`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_get_frame_statistics(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChain::GetLastPresentCount`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_swap_chain_get_last_present_count(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIDeviceSubObject::GetDevice`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_device_sub_object_get_device(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_object_set_private_data(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::SetPrivateDataInterface`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_object_set_private_data_interface(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Served<Self>>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGIObject::GetPrivateData`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_object_get_private_data(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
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
    fn direct_x_graphics_infrastructure_swap_chain_object_get_parent(
        object: &Self::DirectXGraphicsInfrastructureSwapChain,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Served<Self>>,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChainMedia::GetFrameStatisticsMedia`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_media_swap_chain_media_get_frame_statistics_media(
        object: &Self::DirectXGraphicsInfrastructureSwapChainMedia,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatisticsMedia,
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChainMedia::SetPresentDuration`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_media_swap_chain_media_set_present_duration(
        object: &Self::DirectXGraphicsInfrastructureSwapChainMedia,
        duration: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGISwapChainMedia::CheckPresentDurationSupport`: left out, it refuses.
    fn direct_x_graphics_infrastructure_swap_chain_media_swap_chain_media_check_present_duration_support(
        object: &Self::DirectXGraphicsInfrastructureSwapChainMedia,
        desired_present_duration: u32,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `IDXGraphicsAnalysis::BeginCapture`: left out, it refuses.
    fn direct_x_graphics_infrastructure_graphics_analysis_graphics_analysis_begin_capture(
        object: &Self::DirectXGraphicsInfrastructureGraphicsAnalysis,
    ) {
    }
    /// `IDXGraphicsAnalysis::EndCapture`: left out, it refuses.
    fn direct_x_graphics_infrastructure_graphics_analysis_graphics_analysis_end_capture(
        object: &Self::DirectXGraphicsInfrastructureGraphicsAnalysis,
    ) {
    }
    /// `D3D11CreateDevice`: left out, it refuses.
    fn direct_3d11_create_device(
        &self,
        adapter: Option<&ServedDirectXGraphicsInfrastructureAdapter<Self>>,
        driver_type: direct3d_common::enumerations::DriverType,
        software: component_object_model::structures::Hmodule,
        flags: direct3d_11::enumerations::CreateDeviceFlag,
        feature_levels: &[direct3d_common::enumerations::FeatureLevel],
        sdk_version: u32,
    ) -> Result<
        (
            ServedDevice<Self>,
            direct3d_common::enumerations::FeatureLevel,
            ServedDeviceContext<Self>,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
    /// `D3D11CreateDeviceAndSwapChain`: left out, it refuses.
    fn direct_3d11_create_device_and_swap_chain(
        &self,
        adapter: Option<&ServedDirectXGraphicsInfrastructureAdapter<Self>>,
        driver_type: direct3d_common::enumerations::DriverType,
        software: component_object_model::structures::Hmodule,
        flags: direct3d_11::enumerations::CreateDeviceFlag,
        feature_levels: &[direct3d_common::enumerations::FeatureLevel],
        sdk_version: u32,
        swap_chain_desc: Option<&directx_graphics_infrastructure::structures::SwapChainDesc>,
    ) -> Result<
        (
            ServedDirectXGraphicsInfrastructureSwapChain<Self>,
            ServedDevice<Self>,
            direct3d_common::enumerations::FeatureLevel,
            ServedDeviceContext<Self>,
        ),
        component_object_model::structures::HResult,
    > {
        Err(E_NOTIMPL)
    }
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

/// An object of the kind `AuthenticatedChannel`, as the implementation made it.
pub struct ServedAuthenticatedChannel<S: Serve>(pub S::AuthenticatedChannel);

impl<S: Serve> Clone for ServedAuthenticatedChannel<S> {
    fn clone(&self) -> ServedAuthenticatedChannel<S> {
        ServedAuthenticatedChannel(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedAuthenticatedChannel<S> {
    fn eq(&self, other: &ServedAuthenticatedChannel<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedAuthenticatedChannel<S> {}

impl<S: Serve> Hash for ServedAuthenticatedChannel<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::AuthenticatedChannel for ServedAuthenticatedChannel<S> {
    fn get_certificate_size(&self) -> Result<u32, component_object_model::structures::HResult> {
        S::authenticated_channel_authenticated_channel_get_certificate_size(&self.0)
    }
    fn get_certificate(
        &self,
        certificate: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::authenticated_channel_authenticated_channel_get_certificate(&self.0, certificate)
    }
    fn get_channel_handle(&self) -> component_object_model::structures::Handle {
        S::authenticated_channel_authenticated_channel_get_channel_handle(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedAuthenticatedChannel<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::authenticated_channel_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::authenticated_channel_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::authenticated_channel_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::authenticated_channel_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedAuthenticatedChannel<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::authenticated_channel_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::authenticated_channel_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `BlendState`, as the implementation made it.
pub struct ServedBlendState<S: Serve>(pub S::BlendState);

impl<S: Serve> Clone for ServedBlendState<S> {
    fn clone(&self) -> ServedBlendState<S> {
        ServedBlendState(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedBlendState<S> {
    fn eq(&self, other: &ServedBlendState<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedBlendState<S> {}

impl<S: Serve> Hash for ServedBlendState<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::BlendState1 for ServedBlendState<S> {
    fn get_desc1(&self) -> direct3d_11::structures::BlendDesc1 {
        S::blend_state_blend_state1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::BlendState for ServedBlendState<S> {
    fn get_desc(&self) -> direct3d_11::structures::BlendDesc {
        S::blend_state_blend_state_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedBlendState<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::blend_state_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::blend_state_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::blend_state_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::blend_state_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedBlendState<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::blend_state_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::blend_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Buffer`, as the implementation made it.
pub struct ServedBuffer<S: Serve>(pub S::Buffer);

impl<S: Serve> Clone for ServedBuffer<S> {
    fn clone(&self) -> ServedBuffer<S> {
        ServedBuffer(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedBuffer<S> {
    fn eq(&self, other: &ServedBuffer<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedBuffer<S> {}

impl<S: Serve> Hash for ServedBuffer<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Buffer for ServedBuffer<S> {
    fn get_desc(&self) -> direct3d_11::structures::BufferDesc {
        S::buffer_buffer_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Resource for ServedBuffer<S> {
    fn get_type(&self) -> direct3d_11::enumerations::ResourceDimension {
        S::buffer_resource_get_type(&self.0)
    }
    fn set_eviction_priority(&self, eviction_priority: u32) {
        S::buffer_resource_set_eviction_priority(&self.0, eviction_priority)
    }
    fn get_eviction_priority(&self) -> u32 {
        S::buffer_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedBuffer<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::buffer_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::buffer_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::buffer_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::buffer_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedBuffer<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::buffer_directx_graphics_infrastructure_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::buffer_directx_graphics_infrastructure_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::buffer_directx_graphics_infrastructure_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::buffer_directx_graphics_infrastructure_object_get_parent(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedBuffer<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::buffer_directx_graphics_infrastructure_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource for ServedBuffer<S> {
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::buffer_directx_graphics_infrastructure_resource_get_shared_handle(&self.0)
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        S::buffer_directx_graphics_infrastructure_resource_get_usage(&self.0)
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::buffer_directx_graphics_infrastructure_resource_set_eviction_priority(
            &self.0,
            eviction_priority,
        )
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        S::buffer_directx_graphics_infrastructure_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource1 for ServedBuffer<S> {
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        S::buffer_directx_graphics_infrastructure_resource1_create_subresource_surface(
            &self.0, index,
        )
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
        S::buffer_directx_graphics_infrastructure_resource1_create_shared_handle(
            &self.0, attributes, dw_access, lp_name,
        )
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedBuffer<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::buffer_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::buffer_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `ClassInstance`, as the implementation made it.
pub struct ServedClassInstance<S: Serve>(pub S::ClassInstance);

impl<S: Serve> Clone for ServedClassInstance<S> {
    fn clone(&self) -> ServedClassInstance<S> {
        ServedClassInstance(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedClassInstance<S> {
    fn eq(&self, other: &ServedClassInstance<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedClassInstance<S> {}

impl<S: Serve> Hash for ServedClassInstance<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::ClassInstance for ServedClassInstance<S> {
    fn get_class_linkage(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::ClassLinkage> {
        S::class_instance_class_instance_get_class_linkage(&self.0)
    }
    fn get_desc(&self) -> direct3d_11::structures::ClassInstanceDesc {
        S::class_instance_class_instance_get_desc(&self.0)
    }
    fn get_instance_name(&self, instance_name: Option<&std::ffi::CStr>) {
        S::class_instance_class_instance_get_instance_name(&self.0, instance_name)
    }
    fn get_type_name(&self, type_name: Option<&std::ffi::CStr>) {
        S::class_instance_class_instance_get_type_name(&self.0, type_name)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedClassInstance<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::class_instance_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::class_instance_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::class_instance_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::class_instance_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedClassInstance<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::class_instance_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::class_instance_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `ClassLinkage`, as the implementation made it.
pub struct ServedClassLinkage<S: Serve>(pub S::ClassLinkage);

impl<S: Serve> Clone for ServedClassLinkage<S> {
    fn clone(&self) -> ServedClassLinkage<S> {
        ServedClassLinkage(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedClassLinkage<S> {
    fn eq(&self, other: &ServedClassLinkage<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedClassLinkage<S> {}

impl<S: Serve> Hash for ServedClassLinkage<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::ClassLinkage for ServedClassLinkage<S> {
    fn get_class_instance(
        &self,
        class_instance_name: &std::ffi::CStr,
        instance_index: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ClassInstance,
        component_object_model::structures::HResult,
    > {
        S::class_linkage_class_linkage_get_class_instance(
            &self.0,
            class_instance_name,
            instance_index,
        )
    }
    fn create_class_instance(
        &self,
        class_type_name: &std::ffi::CStr,
        constant_buffer_offset: u32,
        constant_vector_offset: u32,
        texture_offset: u32,
        sampler_offset: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ClassInstance,
        component_object_model::structures::HResult,
    > {
        S::class_linkage_class_linkage_create_class_instance(
            &self.0,
            class_type_name,
            constant_buffer_offset,
            constant_vector_offset,
            texture_offset,
            sampler_offset,
        )
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedClassLinkage<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::class_linkage_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::class_linkage_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::class_linkage_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::class_linkage_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedClassLinkage<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::class_linkage_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::class_linkage_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `CommandList`, as the implementation made it.
pub struct ServedCommandList<S: Serve>(pub S::CommandList);

impl<S: Serve> Clone for ServedCommandList<S> {
    fn clone(&self) -> ServedCommandList<S> {
        ServedCommandList(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedCommandList<S> {
    fn eq(&self, other: &ServedCommandList<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedCommandList<S> {}

impl<S: Serve> Hash for ServedCommandList<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::CommandList for ServedCommandList<S> {
    fn get_context_flags(&self) -> u32 {
        S::command_list_command_list_get_context_flags(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedCommandList<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::command_list_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::command_list_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::command_list_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::command_list_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedCommandList<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::command_list_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::command_list_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `ComputeShader`, as the implementation made it.
pub struct ServedComputeShader<S: Serve>(pub S::ComputeShader);

impl<S: Serve> Clone for ServedComputeShader<S> {
    fn clone(&self) -> ServedComputeShader<S> {
        ServedComputeShader(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedComputeShader<S> {
    fn eq(&self, other: &ServedComputeShader<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedComputeShader<S> {}

impl<S: Serve> Hash for ServedComputeShader<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::ComputeShader for ServedComputeShader<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedComputeShader<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::compute_shader_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::compute_shader_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::compute_shader_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::compute_shader_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedComputeShader<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::compute_shader_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::compute_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Counter`, as the implementation made it.
pub struct ServedCounter<S: Serve>(pub S::Counter);

impl<S: Serve> Clone for ServedCounter<S> {
    fn clone(&self) -> ServedCounter<S> {
        ServedCounter(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedCounter<S> {
    fn eq(&self, other: &ServedCounter<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedCounter<S> {}

impl<S: Serve> Hash for ServedCounter<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Counter for ServedCounter<S> {
    fn get_desc(&self) -> direct3d_11::structures::CounterDesc {
        S::counter_counter_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Asynchronous for ServedCounter<S> {
    fn get_data_size(&self) -> u32 {
        S::counter_asynchronous_get_data_size(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedCounter<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::counter_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::counter_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::counter_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::counter_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedCounter<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::counter_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::counter_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `CryptoSession`, as the implementation made it.
pub struct ServedCryptoSession<S: Serve>(pub S::CryptoSession);

impl<S: Serve> Clone for ServedCryptoSession<S> {
    fn clone(&self) -> ServedCryptoSession<S> {
        ServedCryptoSession(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedCryptoSession<S> {
    fn eq(&self, other: &ServedCryptoSession<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedCryptoSession<S> {}

impl<S: Serve> Hash for ServedCryptoSession<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::CryptoSession for ServedCryptoSession<S> {
    fn get_crypto_type(&self) -> component_object_model::structures::Guid {
        S::crypto_session_crypto_session_get_crypto_type(&self.0)
    }
    fn get_decoder_profile(&self) -> component_object_model::structures::Guid {
        S::crypto_session_crypto_session_get_decoder_profile(&self.0)
    }
    fn get_certificate_size(&self) -> Result<u32, component_object_model::structures::HResult> {
        S::crypto_session_crypto_session_get_certificate_size(&self.0)
    }
    fn get_certificate(
        &self,
        certificate: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::crypto_session_crypto_session_get_certificate(&self.0, certificate)
    }
    fn get_crypto_session_handle(&self) -> component_object_model::structures::Handle {
        S::crypto_session_crypto_session_get_crypto_session_handle(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedCryptoSession<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::crypto_session_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::crypto_session_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::crypto_session_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::crypto_session_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedCryptoSession<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::crypto_session_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::crypto_session_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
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

impl<S: Serve> direct3d_11::Debug for ServedDebug<S> {
    type Api = Served<S>;

    fn set_feature_mask(
        &self,
        mask: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_set_feature_mask(&self.0, mask)
    }
    fn get_feature_mask(&self) -> u32 {
        S::debug_debug_get_feature_mask(&self.0)
    }
    fn set_present_per_render_op_delay(
        &self,
        milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_set_present_per_render_op_delay(&self.0, milliseconds)
    }
    fn get_present_per_render_op_delay(&self) -> u32 {
        S::debug_debug_get_present_per_render_op_delay(&self.0)
    }
    fn set_swap_chain(
        &self,
        swap_chain: Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_set_swap_chain(&self.0, swap_chain)
    }
    fn get_swap_chain(&self) -> Result<Option<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain>, component_object_model::structures::HResult>{
        S::debug_debug_get_swap_chain(&self.0)
    }
    fn validate_context(
        &self,
        context: &<Self::Api as direct3d_11::Direct3D11>::DeviceContext,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_validate_context(&self.0, context)
    }
    fn report_live_device_objects(
        &self,
        flags: direct3d_11::enumerations::RldoFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_report_live_device_objects(&self.0, flags)
    }
    fn validate_context_for_dispatch(
        &self,
        context: &<Self::Api as direct3d_11::Direct3D11>::DeviceContext,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_debug_validate_context_for_dispatch(&self.0, context)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDebug<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::debug_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::debug_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `DepthStencilState`, as the implementation made it.
pub struct ServedDepthStencilState<S: Serve>(pub S::DepthStencilState);

impl<S: Serve> Clone for ServedDepthStencilState<S> {
    fn clone(&self) -> ServedDepthStencilState<S> {
        ServedDepthStencilState(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDepthStencilState<S> {
    fn eq(&self, other: &ServedDepthStencilState<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDepthStencilState<S> {}

impl<S: Serve> Hash for ServedDepthStencilState<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::DepthStencilState for ServedDepthStencilState<S> {
    fn get_desc(&self) -> direct3d_11::structures::DepthStencilDesc {
        S::depth_stencil_state_depth_stencil_state_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedDepthStencilState<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::depth_stencil_state_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::depth_stencil_state_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::depth_stencil_state_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::depth_stencil_state_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDepthStencilState<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::depth_stencil_state_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::depth_stencil_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `DepthStencilView`, as the implementation made it.
pub struct ServedDepthStencilView<S: Serve>(pub S::DepthStencilView);

impl<S: Serve> Clone for ServedDepthStencilView<S> {
    fn clone(&self) -> ServedDepthStencilView<S> {
        ServedDepthStencilView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDepthStencilView<S> {
    fn eq(&self, other: &ServedDepthStencilView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDepthStencilView<S> {}

impl<S: Serve> Hash for ServedDepthStencilView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::DepthStencilView for ServedDepthStencilView<S> {
    fn get_desc(&self) -> direct3d_11::structures::DepthStencilViewDesc {
        S::depth_stencil_view_depth_stencil_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedDepthStencilView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::depth_stencil_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedDepthStencilView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::depth_stencil_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::depth_stencil_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::depth_stencil_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::depth_stencil_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDepthStencilView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::depth_stencil_view_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::depth_stencil_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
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

impl<S: Serve> direct3d_11::Device5 for ServedDevice<S> {
    fn open_shared_fence(
        &self,
        h_fence: component_object_model::structures::Handle,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device5_open_shared_fence(&self.0, h_fence, returned_interface)
    }
    fn create_fence(
        &self,
        initial_value: u64,
        flags: direct3d_11::enumerations::FenceFlag,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device5_create_fence(&self.0, initial_value, flags, returned_interface)
    }
}

impl<S: Serve> direct3d_11::Device4 for ServedDevice<S> {
    fn register_device_removed_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_device4_register_device_removed_event(&self.0, h_event)
    }
    fn unregister_device_removed(&self, dw_cookie: u32) {
        S::device_device4_unregister_device_removed(&self.0, dw_cookie)
    }
}

impl<S: Serve> direct3d_11::Device3 for ServedDevice<S> {
    fn create_texture_2d1(
        &self,
        desc1: &direct3d_11::structures::Texture2DDesc1,
        initial_data: Option<&direct3d_11::structures::SubresourceData>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Texture2D,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_texture_2d1(&self.0, desc1, initial_data)
    }
    fn create_texture_3d1(
        &self,
        desc1: &direct3d_11::structures::Texture3DDesc1,
        initial_data: Option<&direct3d_11::structures::SubresourceData>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Texture3D,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_texture_3d1(&self.0, desc1, initial_data)
    }
    fn create_rasterizer_state2(
        &self,
        rasterizer_desc: &direct3d_11::structures::RasterizerDesc2,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::RasterizerState,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_rasterizer_state2(&self.0, rasterizer_desc)
    }
    fn create_shader_resource_view1(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc1: Option<&direct3d_11::structures::ShaderResourceViewDesc1>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_shader_resource_view1(&self.0, resource, desc1)
    }
    fn create_unordered_access_view1(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc1: Option<&direct3d_11::structures::UnorderedAccessViewDesc1>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_unordered_access_view1(&self.0, resource, desc1)
    }
    fn create_render_target_view1(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc1: Option<&direct3d_11::structures::RenderTargetViewDesc1>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::RenderTargetView,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_render_target_view1(&self.0, resource, desc1)
    }
    fn create_query1(
        &self,
        query_desc1: &direct3d_11::structures::QueryDesc1,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Query,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_query1(&self.0, query_desc1)
    }
    fn get_immediate_context3(
        &self,
    ) -> Option<<Self::Api as direct3d_11::Direct3D11>::DeviceContext> {
        S::device_device3_get_immediate_context3(&self.0)
    }
    fn create_deferred_context3(
        &self,
        context_flags: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DeviceContext,
        component_object_model::structures::HResult,
    > {
        S::device_device3_create_deferred_context3(&self.0, context_flags)
    }
    fn write_to_subresource(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dst_subresource: u32,
        dst_box: Option<&direct3d_11::structures::Box>,
        src_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        src_row_pitch: u32,
        src_depth_pitch: u32,
    ) {
        S::device_device3_write_to_subresource(
            &self.0,
            dst_resource,
            dst_subresource,
            dst_box,
            src_data,
            src_row_pitch,
            src_depth_pitch,
        )
    }
    fn read_from_subresource(
        &self,
        dst_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        dst_row_pitch: u32,
        dst_depth_pitch: u32,
        src_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        src_subresource: u32,
        src_box: Option<&direct3d_11::structures::Box>,
    ) {
        S::device_device3_read_from_subresource(
            &self.0,
            dst_data,
            dst_row_pitch,
            dst_depth_pitch,
            src_resource,
            src_subresource,
            src_box,
        )
    }
}

impl<S: Serve> direct3d_11::Device2 for ServedDevice<S> {
    fn get_immediate_context2(
        &self,
    ) -> Option<<Self::Api as direct3d_11::Direct3D11>::DeviceContext> {
        S::device_device2_get_immediate_context2(&self.0)
    }
    fn create_deferred_context2(
        &self,
        context_flags: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DeviceContext,
        component_object_model::structures::HResult,
    > {
        S::device_device2_create_deferred_context2(&self.0, context_flags)
    }
    fn get_resource_tiling(
        &self,
        tiled_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        first_subresource_tiling_to_get: u32,
    ) -> (
        u32,
        direct3d_11::structures::PackedMipDesc,
        direct3d_11::structures::TileShape,
        Vec<direct3d_11::structures::SubresourceTiling>,
    ) {
        S::device_device2_get_resource_tiling(
            &self.0,
            tiled_resource,
            first_subresource_tiling_to_get,
        )
    }
    fn check_multisample_quality_levels1(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
        sample_count: u32,
        flags: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_device2_check_multisample_quality_levels1(&self.0, format, sample_count, flags)
    }
}

impl<S: Serve> direct3d_11::Device1 for ServedDevice<S> {
    fn get_immediate_context1(
        &self,
    ) -> Option<<Self::Api as direct3d_11::Direct3D11>::DeviceContext> {
        S::device_device1_get_immediate_context1(&self.0)
    }
    fn create_deferred_context1(
        &self,
        context_flags: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DeviceContext,
        component_object_model::structures::HResult,
    > {
        S::device_device1_create_deferred_context1(&self.0, context_flags)
    }
    fn create_blend_state1(
        &self,
        blend_state_desc: &direct3d_11::structures::BlendDesc1,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::BlendState,
        component_object_model::structures::HResult,
    > {
        S::device_device1_create_blend_state1(&self.0, blend_state_desc)
    }
    fn create_rasterizer_state1(
        &self,
        rasterizer_desc: &direct3d_11::structures::RasterizerDesc1,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::RasterizerState,
        component_object_model::structures::HResult,
    > {
        S::device_device1_create_rasterizer_state1(&self.0, rasterizer_desc)
    }
    fn create_device_context_state(
        &self,
        flags: u32,
        feature_levels: &[direct3d_common::enumerations::FeatureLevel],
        sdk_version: u32,
        emulated_interface: &component_object_model::structures::Guid,
    ) -> Result<
        (
            direct3d_common::enumerations::FeatureLevel,
            Option<<Self::Api as direct3d_11::Direct3D11>::DeviceContextState>,
        ),
        component_object_model::structures::HResult,
    > {
        S::device_device1_create_device_context_state(
            &self.0,
            flags,
            feature_levels,
            sdk_version,
            emulated_interface,
        )
    }
    fn open_shared_resource1(
        &self,
        h_resource: component_object_model::structures::Handle,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device1_open_shared_resource1(&self.0, h_resource, returned_interface)
    }
    fn open_shared_resource_by_name(
        &self,
        lp_name: &[u16],
        dw_desired_access: u32,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device1_open_shared_resource_by_name(
            &self.0,
            lp_name,
            dw_desired_access,
            returned_interface,
        )
    }
}

impl<S: Serve> direct3d_11::Device for ServedDevice<S> {
    type Api = Served<S>;

    fn create_buffer(
        &self,
        desc: &direct3d_11::structures::BufferDesc,
        initial_data: Option<&direct3d_11::structures::SubresourceData>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Buffer,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_buffer(&self.0, desc, initial_data)
    }
    fn create_texture_1d(
        &self,
        desc: &direct3d_11::structures::Texture1DDesc,
        initial_data: &[direct3d_11::structures::SubresourceData],
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Texture1D,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_texture_1d(&self.0, desc, initial_data)
    }
    fn create_texture_2d(
        &self,
        desc: &direct3d_11::structures::Texture2DDesc,
        initial_data: &[direct3d_11::structures::SubresourceData],
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Texture2D,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_texture_2d(&self.0, desc, initial_data)
    }
    fn create_texture_3d(
        &self,
        desc: &direct3d_11::structures::Texture3DDesc,
        initial_data: &[direct3d_11::structures::SubresourceData],
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Texture3D,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_texture_3d(&self.0, desc, initial_data)
    }
    fn create_shader_resource_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc: Option<&direct3d_11::structures::ShaderResourceViewDesc>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_shader_resource_view(&self.0, resource, desc)
    }
    fn create_unordered_access_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc: Option<&direct3d_11::structures::UnorderedAccessViewDesc>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_unordered_access_view(&self.0, resource, desc)
    }
    fn create_render_target_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc: Option<&direct3d_11::structures::RenderTargetViewDesc>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::RenderTargetView,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_render_target_view(&self.0, resource, desc)
    }
    fn create_depth_stencil_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc: Option<&direct3d_11::structures::DepthStencilViewDesc>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DepthStencilView,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_depth_stencil_view(&self.0, resource, desc)
    }
    fn create_input_layout(
        &self,
        input_element_descs: &[direct3d_11::structures::InputElementDesc],
        shader_bytecode_with_input_signature: &[u8],
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::InputLayout,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_input_layout(
            &self.0,
            input_element_descs,
            shader_bytecode_with_input_signature,
        )
    }
    fn create_vertex_shader(
        &self,
        shader_bytecode: &[u8],
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VertexShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_vertex_shader(&self.0, shader_bytecode, class_linkage)
    }
    fn create_geometry_shader(
        &self,
        shader_bytecode: &[u8],
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::GeometryShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_geometry_shader(&self.0, shader_bytecode, class_linkage)
    }
    fn create_geometry_shader_with_stream_output(
        &self,
        shader_bytecode: &[u8],
        so_declaration: &[direct3d_11::structures::SoDeclarationEntry],
        buffer_strides: &[u32],
        rasterized_stream: u32,
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::GeometryShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_geometry_shader_with_stream_output(
            &self.0,
            shader_bytecode,
            so_declaration,
            buffer_strides,
            rasterized_stream,
            class_linkage,
        )
    }
    fn create_pixel_shader(
        &self,
        shader_bytecode: &[u8],
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::PixelShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_pixel_shader(&self.0, shader_bytecode, class_linkage)
    }
    fn create_hull_shader(
        &self,
        shader_bytecode: &[u8],
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::HullShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_hull_shader(&self.0, shader_bytecode, class_linkage)
    }
    fn create_domain_shader(
        &self,
        shader_bytecode: &[u8],
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DomainShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_domain_shader(&self.0, shader_bytecode, class_linkage)
    }
    fn create_compute_shader(
        &self,
        shader_bytecode: &[u8],
        class_linkage: Option<&<Self::Api as direct3d_11::Direct3D11>::ClassLinkage>,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ComputeShader,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_compute_shader(&self.0, shader_bytecode, class_linkage)
    }
    fn create_class_linkage(
        &self,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ClassLinkage,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_class_linkage(&self.0)
    }
    fn create_blend_state(
        &self,
        blend_state_desc: &direct3d_11::structures::BlendDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::BlendState,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_blend_state(&self.0, blend_state_desc)
    }
    fn create_depth_stencil_state(
        &self,
        depth_stencil_desc: &direct3d_11::structures::DepthStencilDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DepthStencilState,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_depth_stencil_state(&self.0, depth_stencil_desc)
    }
    fn create_rasterizer_state(
        &self,
        rasterizer_desc: &direct3d_11::structures::RasterizerDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::RasterizerState,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_rasterizer_state(&self.0, rasterizer_desc)
    }
    fn create_sampler_state(
        &self,
        sampler_desc: &direct3d_11::structures::SamplerDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::SamplerState,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_sampler_state(&self.0, sampler_desc)
    }
    fn create_query(
        &self,
        query_desc: &direct3d_11::structures::QueryDesc,
    ) -> Result<direct3d_11::QueryObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_query(&self.0, query_desc)
    }
    fn create_predicate(
        &self,
        predicate_desc: &direct3d_11::structures::QueryDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Predicate,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_predicate(&self.0, predicate_desc)
    }
    fn create_counter(
        &self,
        counter_desc: &direct3d_11::structures::CounterDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::Counter,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_counter(&self.0, counter_desc)
    }
    fn create_deferred_context(
        &self,
        context_flags: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::DeviceContext,
        component_object_model::structures::HResult,
    > {
        S::device_device_create_deferred_context(&self.0, context_flags)
    }
    fn open_shared_resource(
        &self,
        h_resource: component_object_model::structures::Handle,
        returned_interface: &component_object_model::structures::Guid,
    ) -> Result<direct3d_11::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_open_shared_resource(&self.0, h_resource, returned_interface)
    }
    fn check_format_support(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_device_check_format_support(&self.0, format)
    }
    fn check_multisample_quality_levels(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
        sample_count: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_device_check_multisample_quality_levels(&self.0, format, sample_count)
    }
    fn check_counter_info(&self) -> direct3d_11::structures::CounterInfo {
        S::device_device_check_counter_info(&self.0)
    }
    fn check_counter(
        &self,
        desc: &direct3d_11::structures::CounterDesc,
        sz_name: Option<&std::ffi::CStr>,
        sz_units: Option<&std::ffi::CStr>,
        sz_description: Option<&std::ffi::CStr>,
    ) -> Result<
        (direct3d_11::enumerations::CounterType, u32),
        component_object_model::structures::HResult,
    > {
        S::device_device_check_counter(&self.0, desc, sz_name, sz_units, sz_description)
    }
    fn check_feature_support(
        &self,
        feature: direct3d_11::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device_check_feature_support(&self.0, feature, feature_support_data)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_device_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device_set_private_data_interface(&self.0, guid, data)
    }
    fn get_feature_level(&self) -> direct3d_common::enumerations::FeatureLevel {
        S::device_device_get_feature_level(&self.0)
    }
    fn get_creation_flags(&self) -> u32 {
        S::device_device_get_creation_flags(&self.0)
    }
    fn get_device_removed_reason(&self) -> Result<(), component_object_model::structures::HResult> {
        S::device_device_get_device_removed_reason(&self.0)
    }
    fn get_immediate_context(
        &self,
    ) -> Option<<Self::Api as direct3d_11::Direct3D11>::DeviceContext> {
        S::device_device_get_immediate_context(&self.0)
    }
    fn set_exception_mode(
        &self,
        raise_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_device_set_exception_mode(&self.0, raise_flags)
    }
    fn get_exception_mode(&self) -> u32 {
        S::device_device_get_exception_mode(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedDevice<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::device_directx_graphics_infrastructure_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::device_directx_graphics_infrastructure_object_get_parent(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device for ServedDevice<S> {
    fn get_adapter(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::device_directx_graphics_infrastructure_device_get_adapter(&self.0)
    }
    fn create_surface(&self, desc: &directx_graphics_infrastructure::structures::SurfaceDesc, num_surfaces: u32, usage: directx_graphics_infrastructure::enumerations::Usage, shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>) -> Result<Vec<Option<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>>, component_object_model::structures::HResult>{
        S::device_directx_graphics_infrastructure_device_create_surface(
            &self.0,
            desc,
            num_surfaces,
            usage,
            shared_resource,
        )
    }
    fn query_resource_residency(
        &self,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        S::device_directx_graphics_infrastructure_device_query_resource_residency(
            &self.0, resources,
        )
    }
    fn set_gpu_thread_priority(
        &self,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device_set_gpu_thread_priority(&self.0, priority)
    }
    fn get_gpu_thread_priority(&self) -> Result<i32, component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device_get_gpu_thread_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device1 for ServedDevice<S> {
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device1_set_maximum_frame_latency(
            &self.0,
            max_latency,
        )
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device1_get_maximum_frame_latency(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device2 for ServedDevice<S> {
    fn offer_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device2_offer_resources(
            &self.0, resources, priority,
        )
    }
    fn reclaim_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device2_reclaim_resources(&self.0, resources)
    }
    fn enqueue_set_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device2_enqueue_set_event(&self.0, h_event)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device3 for ServedDevice<S> {
    fn trim(&self) {
        S::device_directx_graphics_infrastructure_device3_trim(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device4 for ServedDevice<S> {
    fn offer_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_directx_graphics_infrastructure_device4_offer_resources1(
            &self.0, resources, priority, flags,
        )
    }
    fn reclaim_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        S::device_directx_graphics_infrastructure_device4_reclaim_resources1(&self.0, resources)
    }
}

impl<S: Serve> direct3d_11::Multithread for ServedDevice<S> {
    fn enter(&self) {
        S::device_multithread_enter(&self.0)
    }
    fn leave(&self) {
        S::device_multithread_leave(&self.0)
    }
    fn set_multithread_protected(&self, b_mt_protect: bool) -> bool {
        S::device_multithread_set_multithread_protected(&self.0, b_mt_protect)
    }
    fn get_multithread_protected(&self) -> bool {
        S::device_multithread_get_multithread_protected(&self.0)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDevice<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `DeviceContext`, as the implementation made it.
pub struct ServedDeviceContext<S: Serve>(pub S::DeviceContext);

impl<S: Serve> Clone for ServedDeviceContext<S> {
    fn clone(&self) -> ServedDeviceContext<S> {
        ServedDeviceContext(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDeviceContext<S> {
    fn eq(&self, other: &ServedDeviceContext<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDeviceContext<S> {}

impl<S: Serve> Hash for ServedDeviceContext<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::DeviceContext4 for ServedDeviceContext<S> {
    fn signal(
        &self,
        fence: &<Self::Api as direct3d_11::Direct3D11>::Fence,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_context4_signal(&self.0, fence, value)
    }
    fn wait(
        &self,
        fence: &<Self::Api as direct3d_11::Direct3D11>::Fence,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_context4_wait(&self.0, fence, value)
    }
}

impl<S: Serve> direct3d_11::DeviceContext3 for ServedDeviceContext<S> {
    fn flush1(
        &self,
        context_type: direct3d_11::enumerations::ContextType,
        h_event: component_object_model::structures::Handle,
    ) {
        S::device_context_device_context3_flush1(&self.0, context_type, h_event)
    }
    fn set_hardware_protection_state(&self, hw_protection_enable: bool) {
        S::device_context_device_context3_set_hardware_protection_state(
            &self.0,
            hw_protection_enable,
        )
    }
    fn get_hardware_protection_state(&self) -> bool {
        S::device_context_device_context3_get_hardware_protection_state(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceContext2 for ServedDeviceContext<S> {
    fn update_tile_mappings(
        &self,
        tiled_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        tiled_resource_region_start_coordinates: &[direct3d_11::structures::TiledResourceCoordinate],
        tiled_resource_region_sizes: &[direct3d_11::structures::TileRegionSize],
        tile_pool: Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>,
        range_flags: &[u32],
        tile_pool_start_offsets: &[u32],
        range_tile_counts: &[u32],
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_context2_update_tile_mappings(
            &self.0,
            tiled_resource,
            tiled_resource_region_start_coordinates,
            tiled_resource_region_sizes,
            tile_pool,
            range_flags,
            tile_pool_start_offsets,
            range_tile_counts,
            flags,
        )
    }
    fn copy_tile_mappings(
        &self,
        dest_tiled_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dest_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        source_tiled_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        source_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        tile_region_size: &direct3d_11::structures::TileRegionSize,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_context2_copy_tile_mappings(
            &self.0,
            dest_tiled_resource,
            dest_region_start_coordinate,
            source_tiled_resource,
            source_region_start_coordinate,
            tile_region_size,
            flags,
        )
    }
    fn copy_tiles(
        &self,
        tiled_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        tile_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        tile_region_size: &direct3d_11::structures::TileRegionSize,
        buffer: &<Self::Api as direct3d_11::Direct3D11>::Buffer,
        buffer_start_offset_in_bytes: u64,
        flags: u32,
    ) {
        S::device_context_device_context2_copy_tiles(
            &self.0,
            tiled_resource,
            tile_region_start_coordinate,
            tile_region_size,
            buffer,
            buffer_start_offset_in_bytes,
            flags,
        )
    }
    fn update_tiles(
        &self,
        dest_tiled_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dest_tile_region_start_coordinate: &direct3d_11::structures::TiledResourceCoordinate,
        dest_tile_region_size: &direct3d_11::structures::TileRegionSize,
        source_tile_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
        flags: u32,
    ) {
        S::device_context_device_context2_update_tiles(
            &self.0,
            dest_tiled_resource,
            dest_tile_region_start_coordinate,
            dest_tile_region_size,
            source_tile_data,
            flags,
        )
    }
    fn resize_tile_pool(
        &self,
        tile_pool: &<Self::Api as direct3d_11::Direct3D11>::Buffer,
        new_size_in_bytes: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_context2_resize_tile_pool(&self.0, tile_pool, new_size_in_bytes)
    }
    fn tiled_resource_barrier(
        &self,
        tiled_resource_or_view_access_before_barrier: Option<
            direct3d_11::DeviceChildRef<'_, Self::Api>,
        >,
        tiled_resource_or_view_access_after_barrier: Option<
            direct3d_11::DeviceChildRef<'_, Self::Api>,
        >,
    ) {
        S::device_context_device_context2_tiled_resource_barrier(
            &self.0,
            tiled_resource_or_view_access_before_barrier,
            tiled_resource_or_view_access_after_barrier,
        )
    }
    fn is_annotation_enabled(&self) -> bool {
        S::device_context_device_context2_is_annotation_enabled(&self.0)
    }
    fn set_marker_int(&self, label: &[u16], data: i32) {
        S::device_context_device_context2_set_marker_int(&self.0, label, data)
    }
    fn begin_event_int(&self, label: &[u16], data: i32) {
        S::device_context_device_context2_begin_event_int(&self.0, label, data)
    }
    fn end_event(&self) {
        S::device_context_device_context2_end_event(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceContext1 for ServedDeviceContext<S> {
    fn copy_subresource_region1(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dst_subresource: u32,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        src_subresource: u32,
        src_box: Option<&direct3d_11::structures::Box>,
        copy_flags: u32,
    ) {
        S::device_context_device_context1_copy_subresource_region1(
            &self.0,
            dst_resource,
            dst_subresource,
            dst_x,
            dst_y,
            dst_z,
            src_resource,
            src_subresource,
            src_box,
            copy_flags,
        )
    }
    fn update_subresource1(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dst_subresource: u32,
        dst_box: Option<&direct3d_11::structures::Box>,
        src_data: &[u8],
        src_row_pitch: u32,
        src_depth_pitch: u32,
        copy_flags: u32,
    ) {
        S::device_context_device_context1_update_subresource1(
            &self.0,
            dst_resource,
            dst_subresource,
            dst_box,
            src_data,
            src_row_pitch,
            src_depth_pitch,
            copy_flags,
        )
    }
    fn discard_resource(&self, resource: direct3d_11::ResourceRef<'_, Self::Api>) {
        S::device_context_device_context1_discard_resource(&self.0, resource)
    }
    fn discard_view(&self, resource_view: direct3d_11::ViewRef<'_, Self::Api>) {
        S::device_context_device_context1_discard_view(&self.0, resource_view)
    }
    fn vs_set_constant_buffers1(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
        S::device_context_device_context1_vs_set_constant_buffers1(
            &self.0,
            start_slot,
            constant_buffers,
            first_constant,
            num_constants,
        )
    }
    fn hs_set_constant_buffers1(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
        S::device_context_device_context1_hs_set_constant_buffers1(
            &self.0,
            start_slot,
            constant_buffers,
            first_constant,
            num_constants,
        )
    }
    fn ds_set_constant_buffers1(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
        S::device_context_device_context1_ds_set_constant_buffers1(
            &self.0,
            start_slot,
            constant_buffers,
            first_constant,
            num_constants,
        )
    }
    fn gs_set_constant_buffers1(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
        S::device_context_device_context1_gs_set_constant_buffers1(
            &self.0,
            start_slot,
            constant_buffers,
            first_constant,
            num_constants,
        )
    }
    fn ps_set_constant_buffers1(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
        S::device_context_device_context1_ps_set_constant_buffers1(
            &self.0,
            start_slot,
            constant_buffers,
            first_constant,
            num_constants,
        )
    }
    fn cs_set_constant_buffers1(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        first_constant: &[u32],
        num_constants: &[u32],
    ) {
        S::device_context_device_context1_cs_set_constant_buffers1(
            &self.0,
            start_slot,
            constant_buffers,
            first_constant,
            num_constants,
        )
    }
    fn vs_get_constant_buffers1(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context1_vs_get_constant_buffers1(&self.0, start_slot, num_buffers)
    }
    fn hs_get_constant_buffers1(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context1_hs_get_constant_buffers1(&self.0, start_slot, num_buffers)
    }
    fn ds_get_constant_buffers1(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context1_ds_get_constant_buffers1(&self.0, start_slot, num_buffers)
    }
    fn gs_get_constant_buffers1(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context1_gs_get_constant_buffers1(&self.0, start_slot, num_buffers)
    }
    fn ps_get_constant_buffers1(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context1_ps_get_constant_buffers1(&self.0, start_slot, num_buffers)
    }
    fn cs_get_constant_buffers1(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context1_cs_get_constant_buffers1(&self.0, start_slot, num_buffers)
    }
    fn swap_device_context_state(
        &self,
        state: &<Self::Api as direct3d_11::Direct3D11>::DeviceContextState,
    ) -> Option<<Self::Api as direct3d_11::Direct3D11>::DeviceContextState> {
        S::device_context_device_context1_swap_device_context_state(&self.0, state)
    }
    fn clear_view(
        &self,
        view: direct3d_11::ViewRef<'_, Self::Api>,
        color: &[f32; direct3d_11::constants::DEVICE_CONTEXT1_CLEAR_VIEW_COLOR_LENGTH],
        rect: &[component_object_model::structures::Rect],
    ) {
        S::device_context_device_context1_clear_view(&self.0, view, color, rect)
    }
    fn discard_view1(
        &self,
        resource_view: direct3d_11::ViewRef<'_, Self::Api>,
        rects: &[component_object_model::structures::Rect],
    ) {
        S::device_context_device_context1_discard_view1(&self.0, resource_view, rects)
    }
}

impl<S: Serve> direct3d_11::DeviceContext for ServedDeviceContext<S> {
    fn vs_set_constant_buffers(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) {
        S::device_context_device_context_vs_set_constant_buffers(
            &self.0,
            start_slot,
            constant_buffers,
        )
    }
    fn ps_set_shader_resources(
        &self,
        start_slot: u32,
        shader_resource_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        >],
    ) {
        S::device_context_device_context_ps_set_shader_resources(
            &self.0,
            start_slot,
            shader_resource_views,
        )
    }
    fn ps_set_shader(
        &self,
        pixel_shader: Option<&<Self::Api as direct3d_11::Direct3D11>::PixelShader>,
        class_instances: &[Option<&<Self::Api as direct3d_11::Direct3D11>::ClassInstance>],
    ) {
        S::device_context_device_context_ps_set_shader(&self.0, pixel_shader, class_instances)
    }
    fn ps_set_samplers(
        &self,
        start_slot: u32,
        samplers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::SamplerState>],
    ) {
        S::device_context_device_context_ps_set_samplers(&self.0, start_slot, samplers)
    }
    fn vs_set_shader(
        &self,
        vertex_shader: Option<&<Self::Api as direct3d_11::Direct3D11>::VertexShader>,
        class_instances: &[Option<&<Self::Api as direct3d_11::Direct3D11>::ClassInstance>],
    ) {
        S::device_context_device_context_vs_set_shader(&self.0, vertex_shader, class_instances)
    }
    fn draw_indexed(&self, index_count: u32, start_index_location: u32, base_vertex_location: i32) {
        S::device_context_device_context_draw_indexed(
            &self.0,
            index_count,
            start_index_location,
            base_vertex_location,
        )
    }
    fn draw(&self, vertex_count: u32, start_vertex_location: u32) {
        S::device_context_device_context_draw(&self.0, vertex_count, start_vertex_location)
    }
    fn map(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        subresource: u32,
        map_type: direct3d_11::enumerations::Map,
        map_flags: u32,
    ) -> Result<
        direct3d_11::structures::MappedSubresource<<Self::Api as direct3d_11::Direct3D11>::Mapped>,
        component_object_model::structures::HResult,
    > {
        S::device_context_device_context_map(&self.0, resource, subresource, map_type, map_flags)
    }
    fn unmap(&self, resource: direct3d_11::ResourceRef<'_, Self::Api>, subresource: u32) {
        S::device_context_device_context_unmap(&self.0, resource, subresource)
    }
    fn ps_set_constant_buffers(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) {
        S::device_context_device_context_ps_set_constant_buffers(
            &self.0,
            start_slot,
            constant_buffers,
        )
    }
    fn ia_set_input_layout(
        &self,
        input_layout: Option<&<Self::Api as direct3d_11::Direct3D11>::InputLayout>,
    ) {
        S::device_context_device_context_ia_set_input_layout(&self.0, input_layout)
    }
    fn ia_set_vertex_buffers(
        &self,
        start_slot: u32,
        vertex_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        strides: &[u32],
        offsets: &[u32],
    ) {
        S::device_context_device_context_ia_set_vertex_buffers(
            &self.0,
            start_slot,
            vertex_buffers,
            strides,
            offsets,
        )
    }
    fn ia_set_index_buffer(
        &self,
        index_buffer: Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>,
        format: directx_graphics_infrastructure::enumerations::Format,
        offset: u32,
    ) {
        S::device_context_device_context_ia_set_index_buffer(&self.0, index_buffer, format, offset)
    }
    fn draw_indexed_instanced(
        &self,
        index_count_per_instance: u32,
        instance_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
        start_instance_location: u32,
    ) {
        S::device_context_device_context_draw_indexed_instanced(
            &self.0,
            index_count_per_instance,
            instance_count,
            start_index_location,
            base_vertex_location,
            start_instance_location,
        )
    }
    fn draw_instanced(
        &self,
        vertex_count_per_instance: u32,
        instance_count: u32,
        start_vertex_location: u32,
        start_instance_location: u32,
    ) {
        S::device_context_device_context_draw_instanced(
            &self.0,
            vertex_count_per_instance,
            instance_count,
            start_vertex_location,
            start_instance_location,
        )
    }
    fn gs_set_constant_buffers(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) {
        S::device_context_device_context_gs_set_constant_buffers(
            &self.0,
            start_slot,
            constant_buffers,
        )
    }
    fn gs_set_shader(
        &self,
        shader: Option<&<Self::Api as direct3d_11::Direct3D11>::GeometryShader>,
        class_instances: &[Option<&<Self::Api as direct3d_11::Direct3D11>::ClassInstance>],
    ) {
        S::device_context_device_context_gs_set_shader(&self.0, shader, class_instances)
    }
    fn ia_set_primitive_topology(
        &self,
        topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
        S::device_context_device_context_ia_set_primitive_topology(&self.0, topology)
    }
    fn vs_set_shader_resources(
        &self,
        start_slot: u32,
        shader_resource_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        >],
    ) {
        S::device_context_device_context_vs_set_shader_resources(
            &self.0,
            start_slot,
            shader_resource_views,
        )
    }
    fn vs_set_samplers(
        &self,
        start_slot: u32,
        samplers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::SamplerState>],
    ) {
        S::device_context_device_context_vs_set_samplers(&self.0, start_slot, samplers)
    }
    fn begin(&self, async_: direct3d_11::AsynchronousRef<'_, Self::Api>) {
        S::device_context_device_context_begin(&self.0, async_)
    }
    fn end(&self, async_: direct3d_11::AsynchronousRef<'_, Self::Api>) {
        S::device_context_device_context_end(&self.0, async_)
    }
    fn get_data(
        &self,
        async_: direct3d_11::AsynchronousRef<'_, Self::Api>,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
        get_data_flags: u32,
    ) -> Result<bool, component_object_model::structures::HResult> {
        S::device_context_device_context_get_data(&self.0, async_, data, get_data_flags)
    }
    fn set_predication(
        &self,
        predicate: Option<&<Self::Api as direct3d_11::Direct3D11>::Predicate>,
        predicate_value: bool,
    ) {
        S::device_context_device_context_set_predication(&self.0, predicate, predicate_value)
    }
    fn gs_set_shader_resources(
        &self,
        start_slot: u32,
        shader_resource_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        >],
    ) {
        S::device_context_device_context_gs_set_shader_resources(
            &self.0,
            start_slot,
            shader_resource_views,
        )
    }
    fn gs_set_samplers(
        &self,
        start_slot: u32,
        samplers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::SamplerState>],
    ) {
        S::device_context_device_context_gs_set_samplers(&self.0, start_slot, samplers)
    }
    fn om_set_render_targets(
        &self,
        render_target_views: &[Option<&<Self::Api as direct3d_11::Direct3D11>::RenderTargetView>],
        depth_stencil_view: Option<&<Self::Api as direct3d_11::Direct3D11>::DepthStencilView>,
    ) {
        S::device_context_device_context_om_set_render_targets(
            &self.0,
            render_target_views,
            depth_stencil_view,
        )
    }
    fn om_set_render_targets_and_unordered_access_views(
        &self,
        render_target_views: Option<
            &[Option<&<Self::Api as direct3d_11::Direct3D11>::RenderTargetView>],
        >,
        depth_stencil_view: Option<&<Self::Api as direct3d_11::Direct3D11>::DepthStencilView>,
        uav_start_slot: u32,
        unordered_access_views: Option<
            &[Option<&<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView>],
        >,
        uav_initial_counts: Option<&[u32]>,
    ) {
        S::device_context_device_context_om_set_render_targets_and_unordered_access_views(
            &self.0,
            render_target_views,
            depth_stencil_view,
            uav_start_slot,
            unordered_access_views,
            uav_initial_counts,
        )
    }
    fn om_set_blend_state(
        &self,
        blend_state: Option<&<Self::Api as direct3d_11::Direct3D11>::BlendState>,
        blend_factor: Option<
            &[f32; direct3d_11::constants::DEVICE_CONTEXT_OM_SET_BLEND_STATE_BLEND_FACTOR_LENGTH],
        >,
        sample_mask: u32,
    ) {
        S::device_context_device_context_om_set_blend_state(
            &self.0,
            blend_state,
            blend_factor,
            sample_mask,
        )
    }
    fn om_set_depth_stencil_state(
        &self,
        depth_stencil_state: Option<&<Self::Api as direct3d_11::Direct3D11>::DepthStencilState>,
        stencil_ref: u32,
    ) {
        S::device_context_device_context_om_set_depth_stencil_state(
            &self.0,
            depth_stencil_state,
            stencil_ref,
        )
    }
    fn so_set_targets(
        &self,
        so_targets: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
        offsets: &[u32],
    ) {
        S::device_context_device_context_so_set_targets(&self.0, so_targets, offsets)
    }
    fn draw_auto(&self) {
        S::device_context_device_context_draw_auto(&self.0)
    }
    fn draw_indexed_instanced_indirect(
        &self,
        buffer_for_args: &<Self::Api as direct3d_11::Direct3D11>::Buffer,
        aligned_byte_offset_for_args: u32,
    ) {
        S::device_context_device_context_draw_indexed_instanced_indirect(
            &self.0,
            buffer_for_args,
            aligned_byte_offset_for_args,
        )
    }
    fn draw_instanced_indirect(
        &self,
        buffer_for_args: &<Self::Api as direct3d_11::Direct3D11>::Buffer,
        aligned_byte_offset_for_args: u32,
    ) {
        S::device_context_device_context_draw_instanced_indirect(
            &self.0,
            buffer_for_args,
            aligned_byte_offset_for_args,
        )
    }
    fn dispatch(
        &self,
        thread_group_count_x: u32,
        thread_group_count_y: u32,
        thread_group_count_z: u32,
    ) {
        S::device_context_device_context_dispatch(
            &self.0,
            thread_group_count_x,
            thread_group_count_y,
            thread_group_count_z,
        )
    }
    fn dispatch_indirect(
        &self,
        buffer_for_args: &<Self::Api as direct3d_11::Direct3D11>::Buffer,
        aligned_byte_offset_for_args: u32,
    ) {
        S::device_context_device_context_dispatch_indirect(
            &self.0,
            buffer_for_args,
            aligned_byte_offset_for_args,
        )
    }
    fn rs_set_state(
        &self,
        rasterizer_state: Option<&<Self::Api as direct3d_11::Direct3D11>::RasterizerState>,
    ) {
        S::device_context_device_context_rs_set_state(&self.0, rasterizer_state)
    }
    fn rs_set_viewports(&self, viewports: &[direct3d_11::structures::Viewport]) {
        S::device_context_device_context_rs_set_viewports(&self.0, viewports)
    }
    fn rs_set_scissor_rects(&self, rects: &[component_object_model::structures::Rect]) {
        S::device_context_device_context_rs_set_scissor_rects(&self.0, rects)
    }
    fn copy_subresource_region(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dst_subresource: u32,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        src_subresource: u32,
        src_box: Option<&direct3d_11::structures::Box>,
    ) {
        S::device_context_device_context_copy_subresource_region(
            &self.0,
            dst_resource,
            dst_subresource,
            dst_x,
            dst_y,
            dst_z,
            src_resource,
            src_subresource,
            src_box,
        )
    }
    fn copy_resource(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        src_resource: direct3d_11::ResourceRef<'_, Self::Api>,
    ) {
        S::device_context_device_context_copy_resource(&self.0, dst_resource, src_resource)
    }
    fn update_subresource(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dst_subresource: u32,
        dst_box: Option<&direct3d_11::structures::Box>,
        src_data: &[u8],
        src_row_pitch: u32,
        src_depth_pitch: u32,
    ) {
        S::device_context_device_context_update_subresource(
            &self.0,
            dst_resource,
            dst_subresource,
            dst_box,
            src_data,
            src_row_pitch,
            src_depth_pitch,
        )
    }
    fn copy_structure_count(
        &self,
        dst_buffer: &<Self::Api as direct3d_11::Direct3D11>::Buffer,
        dst_aligned_byte_offset: u32,
        src_view: &<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView,
    ) {
        S::device_context_device_context_copy_structure_count(
            &self.0,
            dst_buffer,
            dst_aligned_byte_offset,
            src_view,
        )
    }
    fn clear_render_target_view(
        &self,
        render_target_view: &<Self::Api as direct3d_11::Direct3D11>::RenderTargetView,
        color_rgba: &[f32; direct3d_11::constants::DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW_COLOR_RGBA_LENGTH],
    ) {
        S::device_context_device_context_clear_render_target_view(
            &self.0,
            render_target_view,
            color_rgba,
        )
    }
    fn clear_unordered_access_view_uint(
        &self,
        unordered_access_view: &<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView,
        values: &[u32; direct3d_11::constants::DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_UINT_VALUES_LENGTH],
    ) {
        S::device_context_device_context_clear_unordered_access_view_uint(
            &self.0,
            unordered_access_view,
            values,
        )
    }
    fn clear_unordered_access_view_float(
        &self,
        unordered_access_view: &<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView,
        values: &[f32; direct3d_11::constants::DEVICE_CONTEXT_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT_VALUES_LENGTH],
    ) {
        S::device_context_device_context_clear_unordered_access_view_float(
            &self.0,
            unordered_access_view,
            values,
        )
    }
    fn clear_depth_stencil_view(
        &self,
        depth_stencil_view: &<Self::Api as direct3d_11::Direct3D11>::DepthStencilView,
        clear_flags: u32,
        depth: f32,
        stencil: u8,
    ) {
        S::device_context_device_context_clear_depth_stencil_view(
            &self.0,
            depth_stencil_view,
            clear_flags,
            depth,
            stencil,
        )
    }
    fn generate_mips(
        &self,
        shader_resource_view: &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
    ) {
        S::device_context_device_context_generate_mips(&self.0, shader_resource_view)
    }
    fn set_resource_min_lod(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        min_lod: f32,
    ) {
        S::device_context_device_context_set_resource_min_lod(&self.0, resource, min_lod)
    }
    fn get_resource_min_lod(&self, resource: direct3d_11::ResourceRef<'_, Self::Api>) -> f32 {
        S::device_context_device_context_get_resource_min_lod(&self.0, resource)
    }
    fn resolve_subresource(
        &self,
        dst_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        dst_subresource: u32,
        src_resource: direct3d_11::ResourceRef<'_, Self::Api>,
        src_subresource: u32,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) {
        S::device_context_device_context_resolve_subresource(
            &self.0,
            dst_resource,
            dst_subresource,
            src_resource,
            src_subresource,
            format,
        )
    }
    fn execute_command_list(
        &self,
        command_list: &<Self::Api as direct3d_11::Direct3D11>::CommandList,
        restore_context_state: bool,
    ) {
        S::device_context_device_context_execute_command_list(
            &self.0,
            command_list,
            restore_context_state,
        )
    }
    fn hs_set_shader_resources(
        &self,
        start_slot: u32,
        shader_resource_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        >],
    ) {
        S::device_context_device_context_hs_set_shader_resources(
            &self.0,
            start_slot,
            shader_resource_views,
        )
    }
    fn hs_set_shader(
        &self,
        hull_shader: Option<&<Self::Api as direct3d_11::Direct3D11>::HullShader>,
        class_instances: &[Option<&<Self::Api as direct3d_11::Direct3D11>::ClassInstance>],
    ) {
        S::device_context_device_context_hs_set_shader(&self.0, hull_shader, class_instances)
    }
    fn hs_set_samplers(
        &self,
        start_slot: u32,
        samplers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::SamplerState>],
    ) {
        S::device_context_device_context_hs_set_samplers(&self.0, start_slot, samplers)
    }
    fn hs_set_constant_buffers(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) {
        S::device_context_device_context_hs_set_constant_buffers(
            &self.0,
            start_slot,
            constant_buffers,
        )
    }
    fn ds_set_shader_resources(
        &self,
        start_slot: u32,
        shader_resource_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        >],
    ) {
        S::device_context_device_context_ds_set_shader_resources(
            &self.0,
            start_slot,
            shader_resource_views,
        )
    }
    fn ds_set_shader(
        &self,
        domain_shader: Option<&<Self::Api as direct3d_11::Direct3D11>::DomainShader>,
        class_instances: &[Option<&<Self::Api as direct3d_11::Direct3D11>::ClassInstance>],
    ) {
        S::device_context_device_context_ds_set_shader(&self.0, domain_shader, class_instances)
    }
    fn ds_set_samplers(
        &self,
        start_slot: u32,
        samplers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::SamplerState>],
    ) {
        S::device_context_device_context_ds_set_samplers(&self.0, start_slot, samplers)
    }
    fn ds_set_constant_buffers(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) {
        S::device_context_device_context_ds_set_constant_buffers(
            &self.0,
            start_slot,
            constant_buffers,
        )
    }
    fn cs_set_shader_resources(
        &self,
        start_slot: u32,
        shader_resource_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView,
        >],
    ) {
        S::device_context_device_context_cs_set_shader_resources(
            &self.0,
            start_slot,
            shader_resource_views,
        )
    }
    fn cs_set_unordered_access_views(
        &self,
        start_slot: u32,
        unordered_access_views: &[Option<
            &<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView,
        >],
        uav_initial_counts: &[u32],
    ) {
        S::device_context_device_context_cs_set_unordered_access_views(
            &self.0,
            start_slot,
            unordered_access_views,
            uav_initial_counts,
        )
    }
    fn cs_set_shader(
        &self,
        compute_shader: Option<&<Self::Api as direct3d_11::Direct3D11>::ComputeShader>,
        class_instances: &[Option<&<Self::Api as direct3d_11::Direct3D11>::ClassInstance>],
    ) {
        S::device_context_device_context_cs_set_shader(&self.0, compute_shader, class_instances)
    }
    fn cs_set_samplers(
        &self,
        start_slot: u32,
        samplers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::SamplerState>],
    ) {
        S::device_context_device_context_cs_set_samplers(&self.0, start_slot, samplers)
    }
    fn cs_set_constant_buffers(
        &self,
        start_slot: u32,
        constant_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) {
        S::device_context_device_context_cs_set_constant_buffers(
            &self.0,
            start_slot,
            constant_buffers,
        )
    }
    fn vs_get_constant_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_vs_get_constant_buffers(&self.0, start_slot, num_buffers)
    }
    fn ps_get_shader_resources(
        &self,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView>> {
        S::device_context_device_context_ps_get_shader_resources(&self.0, start_slot, num_views)
    }
    fn ps_get_shader(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::PixelShader>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ClassInstance>>,
    ) {
        S::device_context_device_context_ps_get_shader(&self.0)
    }
    fn ps_get_samplers(
        &self,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::SamplerState>> {
        S::device_context_device_context_ps_get_samplers(&self.0, start_slot, num_samplers)
    }
    fn vs_get_shader(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::VertexShader>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ClassInstance>>,
    ) {
        S::device_context_device_context_vs_get_shader(&self.0)
    }
    fn ps_get_constant_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_ps_get_constant_buffers(&self.0, start_slot, num_buffers)
    }
    fn ia_get_input_layout(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::InputLayout> {
        S::device_context_device_context_ia_get_input_layout(&self.0)
    }
    fn ia_get_vertex_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>>,
        Vec<u32>,
        Vec<u32>,
    ) {
        S::device_context_device_context_ia_get_vertex_buffers(&self.0, start_slot, num_buffers)
    }
    fn ia_get_index_buffer(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>,
        directx_graphics_infrastructure::enumerations::Format,
        u32,
    ) {
        S::device_context_device_context_ia_get_index_buffer(&self.0)
    }
    fn gs_get_constant_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_gs_get_constant_buffers(&self.0, start_slot, num_buffers)
    }
    fn gs_get_shader(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::GeometryShader>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ClassInstance>>,
    ) {
        S::device_context_device_context_gs_get_shader(&self.0)
    }
    fn ia_get_primitive_topology(&self) -> direct3d_common::enumerations::PrimitiveTopology {
        S::device_context_device_context_ia_get_primitive_topology(&self.0)
    }
    fn vs_get_shader_resources(
        &self,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView>> {
        S::device_context_device_context_vs_get_shader_resources(&self.0, start_slot, num_views)
    }
    fn vs_get_samplers(
        &self,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::SamplerState>> {
        S::device_context_device_context_vs_get_samplers(&self.0, start_slot, num_samplers)
    }
    fn get_predication(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::Predicate>,
        bool,
    ) {
        S::device_context_device_context_get_predication(&self.0)
    }
    fn gs_get_shader_resources(
        &self,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView>> {
        S::device_context_device_context_gs_get_shader_resources(&self.0, start_slot, num_views)
    }
    fn gs_get_samplers(
        &self,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::SamplerState>> {
        S::device_context_device_context_gs_get_samplers(&self.0, start_slot, num_samplers)
    }
    fn om_get_render_targets(
        &self,
        num_views: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::RenderTargetView>>,
        Option<<Self::Api as direct3d_11::Direct3D11>::DepthStencilView>,
    ) {
        S::device_context_device_context_om_get_render_targets(&self.0, num_views)
    }
    fn om_get_render_targets_and_unordered_access_views(
        &self,
        num_rt_vs: u32,
        uav_start_slot: u32,
        num_ua_vs: u32,
    ) -> (
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::RenderTargetView>>,
        Option<<Self::Api as direct3d_11::Direct3D11>::DepthStencilView>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView>>,
    ) {
        S::device_context_device_context_om_get_render_targets_and_unordered_access_views(
            &self.0,
            num_rt_vs,
            uav_start_slot,
            num_ua_vs,
        )
    }
    fn om_get_blend_state(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::BlendState>,
        [f32; direct3d_11::constants::DEVICE_CONTEXT_OM_GET_BLEND_STATE_BLEND_FACTOR_LENGTH],
        u32,
    ) {
        S::device_context_device_context_om_get_blend_state(&self.0)
    }
    fn om_get_depth_stencil_state(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::DepthStencilState>,
        u32,
    ) {
        S::device_context_device_context_om_get_depth_stencil_state(&self.0)
    }
    fn so_get_targets(
        &self,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_so_get_targets(&self.0, num_buffers)
    }
    fn rs_get_state(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::RasterizerState> {
        S::device_context_device_context_rs_get_state(&self.0)
    }
    fn rs_get_viewports(&self) -> Vec<direct3d_11::structures::Viewport> {
        S::device_context_device_context_rs_get_viewports(&self.0)
    }
    fn rs_get_scissor_rects(&self) -> Vec<component_object_model::structures::Rect> {
        S::device_context_device_context_rs_get_scissor_rects(&self.0)
    }
    fn hs_get_shader_resources(
        &self,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView>> {
        S::device_context_device_context_hs_get_shader_resources(&self.0, start_slot, num_views)
    }
    fn hs_get_shader(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::HullShader>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ClassInstance>>,
    ) {
        S::device_context_device_context_hs_get_shader(&self.0)
    }
    fn hs_get_samplers(
        &self,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::SamplerState>> {
        S::device_context_device_context_hs_get_samplers(&self.0, start_slot, num_samplers)
    }
    fn hs_get_constant_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_hs_get_constant_buffers(&self.0, start_slot, num_buffers)
    }
    fn ds_get_shader_resources(
        &self,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView>> {
        S::device_context_device_context_ds_get_shader_resources(&self.0, start_slot, num_views)
    }
    fn ds_get_shader(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::DomainShader>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ClassInstance>>,
    ) {
        S::device_context_device_context_ds_get_shader(&self.0)
    }
    fn ds_get_samplers(
        &self,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::SamplerState>> {
        S::device_context_device_context_ds_get_samplers(&self.0, start_slot, num_samplers)
    }
    fn ds_get_constant_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_ds_get_constant_buffers(&self.0, start_slot, num_buffers)
    }
    fn cs_get_shader_resources(
        &self,
        start_slot: u32,
        num_views: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ShaderResourceView>> {
        S::device_context_device_context_cs_get_shader_resources(&self.0, start_slot, num_views)
    }
    fn cs_get_unordered_access_views(
        &self,
        start_slot: u32,
        num_ua_vs: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::UnorderedAccessView>> {
        S::device_context_device_context_cs_get_unordered_access_views(
            &self.0, start_slot, num_ua_vs,
        )
    }
    fn cs_get_shader(
        &self,
    ) -> (
        Option<<Self::Api as direct3d_11::Direct3D11>::ComputeShader>,
        Vec<Option<<Self::Api as direct3d_11::Direct3D11>::ClassInstance>>,
    ) {
        S::device_context_device_context_cs_get_shader(&self.0)
    }
    fn cs_get_samplers(
        &self,
        start_slot: u32,
        num_samplers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::SamplerState>> {
        S::device_context_device_context_cs_get_samplers(&self.0, start_slot, num_samplers)
    }
    fn cs_get_constant_buffers(
        &self,
        start_slot: u32,
        num_buffers: u32,
    ) -> Vec<Option<<Self::Api as direct3d_11::Direct3D11>::Buffer>> {
        S::device_context_device_context_cs_get_constant_buffers(&self.0, start_slot, num_buffers)
    }
    fn clear_state(&self) {
        S::device_context_device_context_clear_state(&self.0)
    }
    fn flush(&self) {
        S::device_context_device_context_flush(&self.0)
    }
    fn get_type(&self) -> direct3d_11::enumerations::DeviceContextType {
        S::device_context_device_context_get_type(&self.0)
    }
    fn get_context_flags(&self) -> u32 {
        S::device_context_device_context_get_context_flags(&self.0)
    }
    fn finish_command_list(
        &self,
        restore_deferred_context_state: bool,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::CommandList,
        component_object_model::structures::HResult,
    > {
        S::device_context_device_context_finish_command_list(
            &self.0,
            restore_deferred_context_state,
        )
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedDeviceContext<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::device_context_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_context_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_11::Multithread for ServedDeviceContext<S> {
    fn enter(&self) {
        S::device_context_multithread_enter(&self.0)
    }
    fn leave(&self) {
        S::device_context_multithread_leave(&self.0)
    }
    fn set_multithread_protected(&self, b_mt_protect: bool) -> bool {
        S::device_context_multithread_set_multithread_protected(&self.0, b_mt_protect)
    }
    fn get_multithread_protected(&self) -> bool {
        S::device_context_multithread_get_multithread_protected(&self.0)
    }
}

impl<S: Serve> direct3d_11::UserDefinedAnnotation for ServedDeviceContext<S> {
    fn begin_event(&self, name: &[u16]) -> i32 {
        S::device_context_user_defined_annotation_begin_event(&self.0, name)
    }
    fn end_event(&self) -> i32 {
        S::device_context_user_defined_annotation_end_event(&self.0)
    }
    fn set_marker(&self, name: &[u16]) {
        S::device_context_user_defined_annotation_set_marker(&self.0, name)
    }
    fn get_status(&self) -> bool {
        S::device_context_user_defined_annotation_get_status(&self.0)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDeviceContext<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_context_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `DomainShader`, as the implementation made it.
pub struct ServedDomainShader<S: Serve>(pub S::DomainShader);

impl<S: Serve> Clone for ServedDomainShader<S> {
    fn clone(&self) -> ServedDomainShader<S> {
        ServedDomainShader(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDomainShader<S> {
    fn eq(&self, other: &ServedDomainShader<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDomainShader<S> {}

impl<S: Serve> Hash for ServedDomainShader<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::DomainShader for ServedDomainShader<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedDomainShader<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::domain_shader_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::domain_shader_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::domain_shader_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::domain_shader_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDomainShader<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::domain_shader_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::domain_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Fence`, as the implementation made it.
pub struct ServedFence<S: Serve>(pub S::Fence);

impl<S: Serve> Clone for ServedFence<S> {
    fn clone(&self) -> ServedFence<S> {
        ServedFence(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedFence<S> {
    fn eq(&self, other: &ServedFence<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedFence<S> {}

impl<S: Serve> Hash for ServedFence<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Fence for ServedFence<S> {
    fn create_shared_handle(
        &self,
        attributes: Option<&component_object_model::structures::SecurityAttributes>,
        dw_access: u32,
        lp_name: Option<&[u16]>,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::fence_fence_create_shared_handle(&self.0, attributes, dw_access, lp_name)
    }
    fn get_completed_value(&self) -> u64 {
        S::fence_fence_get_completed_value(&self.0)
    }
    fn set_event_on_completion(
        &self,
        value: u64,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::fence_fence_set_event_on_completion(&self.0, value, h_event)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedFence<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::fence_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::fence_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::fence_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::fence_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedFence<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::fence_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::fence_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `GeometryShader`, as the implementation made it.
pub struct ServedGeometryShader<S: Serve>(pub S::GeometryShader);

impl<S: Serve> Clone for ServedGeometryShader<S> {
    fn clone(&self) -> ServedGeometryShader<S> {
        ServedGeometryShader(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedGeometryShader<S> {
    fn eq(&self, other: &ServedGeometryShader<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedGeometryShader<S> {}

impl<S: Serve> Hash for ServedGeometryShader<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::GeometryShader for ServedGeometryShader<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedGeometryShader<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::geometry_shader_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::geometry_shader_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::geometry_shader_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::geometry_shader_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedGeometryShader<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::geometry_shader_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::geometry_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `HullShader`, as the implementation made it.
pub struct ServedHullShader<S: Serve>(pub S::HullShader);

impl<S: Serve> Clone for ServedHullShader<S> {
    fn clone(&self) -> ServedHullShader<S> {
        ServedHullShader(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedHullShader<S> {
    fn eq(&self, other: &ServedHullShader<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedHullShader<S> {}

impl<S: Serve> Hash for ServedHullShader<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::HullShader for ServedHullShader<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedHullShader<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::hull_shader_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::hull_shader_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::hull_shader_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::hull_shader_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedHullShader<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::hull_shader_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::hull_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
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

impl<S: Serve> direct3d_11::InfoQueue for ServedInfoQueue<S> {
    fn set_message_count_limit(
        &self,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_message_count_limit(&self.0, message_count_limit)
    }
    fn clear_stored_messages(&self) {
        S::info_queue_info_queue_clear_stored_messages(&self.0)
    }
    fn get_message(
        &self,
        message_index: u64,
        message: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_info_queue_get_message(&self.0, message_index, message)
    }
    fn get_num_messages_allowed_by_storage_filter(&self) -> u64 {
        S::info_queue_info_queue_get_num_messages_allowed_by_storage_filter(&self.0)
    }
    fn get_num_messages_denied_by_storage_filter(&self) -> u64 {
        S::info_queue_info_queue_get_num_messages_denied_by_storage_filter(&self.0)
    }
    fn get_num_stored_messages(&self) -> u64 {
        S::info_queue_info_queue_get_num_stored_messages(&self.0)
    }
    fn get_num_stored_messages_allowed_by_retrieval_filter(&self) -> u64 {
        S::info_queue_info_queue_get_num_stored_messages_allowed_by_retrieval_filter(&self.0)
    }
    fn get_num_messages_discarded_by_message_count_limit(&self) -> u64 {
        S::info_queue_info_queue_get_num_messages_discarded_by_message_count_limit(&self.0)
    }
    fn get_message_count_limit(&self) -> u64 {
        S::info_queue_info_queue_get_message_count_limit(&self.0)
    }
    fn add_storage_filter_entries(
        &self,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_storage_filter_entries(&self.0, filter)
    }
    fn get_storage_filter(
        &self,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_info_queue_get_storage_filter(&self.0, filter)
    }
    fn clear_storage_filter(&self) {
        S::info_queue_info_queue_clear_storage_filter(&self.0)
    }
    fn push_empty_storage_filter(&self) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_empty_storage_filter(&self.0)
    }
    fn push_copy_of_storage_filter(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_copy_of_storage_filter(&self.0)
    }
    fn push_storage_filter(
        &self,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_storage_filter(&self.0, filter)
    }
    fn pop_storage_filter(&self) {
        S::info_queue_info_queue_pop_storage_filter(&self.0)
    }
    fn get_storage_filter_stack_size(&self) -> u32 {
        S::info_queue_info_queue_get_storage_filter_stack_size(&self.0)
    }
    fn add_retrieval_filter_entries(
        &self,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_retrieval_filter_entries(&self.0, filter)
    }
    fn get_retrieval_filter(
        &self,
        filter: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_info_queue_get_retrieval_filter(&self.0, filter)
    }
    fn clear_retrieval_filter(&self) {
        S::info_queue_info_queue_clear_retrieval_filter(&self.0)
    }
    fn push_empty_retrieval_filter(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_empty_retrieval_filter(&self.0)
    }
    fn push_copy_of_retrieval_filter(
        &self,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_copy_of_retrieval_filter(&self.0)
    }
    fn push_retrieval_filter(
        &self,
        filter: &direct3d_11::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_push_retrieval_filter(&self.0, filter)
    }
    fn pop_retrieval_filter(&self) {
        S::info_queue_info_queue_pop_retrieval_filter(&self.0)
    }
    fn get_retrieval_filter_stack_size(&self) -> u32 {
        S::info_queue_info_queue_get_retrieval_filter_stack_size(&self.0)
    }
    fn add_message(
        &self,
        category: direct3d_11::enumerations::MessageCategory,
        severity: direct3d_11::enumerations::MessageSeverity,
        id: direct3d_11::enumerations::MessageId,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_message(&self.0, category, severity, id, description)
    }
    fn add_application_message(
        &self,
        severity: direct3d_11::enumerations::MessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_add_application_message(&self.0, severity, description)
    }
    fn set_break_on_category(
        &self,
        category: direct3d_11::enumerations::MessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_break_on_category(&self.0, category, b_enable)
    }
    fn set_break_on_severity(
        &self,
        severity: direct3d_11::enumerations::MessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_break_on_severity(&self.0, severity, b_enable)
    }
    fn set_break_on_id(
        &self,
        id: direct3d_11::enumerations::MessageId,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_info_queue_set_break_on_id(&self.0, id, b_enable)
    }
    fn get_break_on_category(&self, category: direct3d_11::enumerations::MessageCategory) -> bool {
        S::info_queue_info_queue_get_break_on_category(&self.0, category)
    }
    fn get_break_on_severity(&self, severity: direct3d_11::enumerations::MessageSeverity) -> bool {
        S::info_queue_info_queue_get_break_on_severity(&self.0, severity)
    }
    fn get_break_on_id(&self, id: direct3d_11::enumerations::MessageId) -> bool {
        S::info_queue_info_queue_get_break_on_id(&self.0, id)
    }
    fn set_mute_debug_output(&self, b_mute: bool) {
        S::info_queue_info_queue_set_mute_debug_output(&self.0, b_mute)
    }
    fn get_mute_debug_output(&self) -> bool {
        S::info_queue_info_queue_get_mute_debug_output(&self.0)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedInfoQueue<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::info_queue_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::info_queue_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `InputLayout`, as the implementation made it.
pub struct ServedInputLayout<S: Serve>(pub S::InputLayout);

impl<S: Serve> Clone for ServedInputLayout<S> {
    fn clone(&self) -> ServedInputLayout<S> {
        ServedInputLayout(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedInputLayout<S> {
    fn eq(&self, other: &ServedInputLayout<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedInputLayout<S> {}

impl<S: Serve> Hash for ServedInputLayout<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::InputLayout for ServedInputLayout<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedInputLayout<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::input_layout_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::input_layout_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::input_layout_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::input_layout_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedInputLayout<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::input_layout_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::input_layout_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Multithread`, as the implementation made it.
pub struct ServedMultithread<S: Serve>(pub S::Multithread);

impl<S: Serve> Clone for ServedMultithread<S> {
    fn clone(&self) -> ServedMultithread<S> {
        ServedMultithread(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedMultithread<S> {
    fn eq(&self, other: &ServedMultithread<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedMultithread<S> {}

impl<S: Serve> Hash for ServedMultithread<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Multithread for ServedMultithread<S> {
    fn enter(&self) {
        S::multithread_multithread_enter(&self.0)
    }
    fn leave(&self) {
        S::multithread_multithread_leave(&self.0)
    }
    fn set_multithread_protected(&self, b_mt_protect: bool) -> bool {
        S::multithread_multithread_set_multithread_protected(&self.0, b_mt_protect)
    }
    fn get_multithread_protected(&self) -> bool {
        S::multithread_multithread_get_multithread_protected(&self.0)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedMultithread<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::multithread_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::multithread_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `PixelShader`, as the implementation made it.
pub struct ServedPixelShader<S: Serve>(pub S::PixelShader);

impl<S: Serve> Clone for ServedPixelShader<S> {
    fn clone(&self) -> ServedPixelShader<S> {
        ServedPixelShader(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedPixelShader<S> {
    fn eq(&self, other: &ServedPixelShader<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedPixelShader<S> {}

impl<S: Serve> Hash for ServedPixelShader<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::PixelShader for ServedPixelShader<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedPixelShader<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::pixel_shader_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::pixel_shader_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::pixel_shader_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::pixel_shader_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedPixelShader<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::pixel_shader_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::pixel_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Predicate`, as the implementation made it.
pub struct ServedPredicate<S: Serve>(pub S::Predicate);

impl<S: Serve> Clone for ServedPredicate<S> {
    fn clone(&self) -> ServedPredicate<S> {
        ServedPredicate(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedPredicate<S> {
    fn eq(&self, other: &ServedPredicate<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedPredicate<S> {}

impl<S: Serve> Hash for ServedPredicate<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Predicate for ServedPredicate<S> {}

impl<S: Serve> direct3d_11::Query for ServedPredicate<S> {
    fn get_desc(&self) -> direct3d_11::structures::QueryDesc {
        S::predicate_query_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Asynchronous for ServedPredicate<S> {
    fn get_data_size(&self) -> u32 {
        S::predicate_asynchronous_get_data_size(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedPredicate<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::predicate_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::predicate_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::predicate_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::predicate_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedPredicate<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::predicate_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::predicate_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Query`, as the implementation made it.
pub struct ServedQuery<S: Serve>(pub S::Query);

impl<S: Serve> Clone for ServedQuery<S> {
    fn clone(&self) -> ServedQuery<S> {
        ServedQuery(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedQuery<S> {
    fn eq(&self, other: &ServedQuery<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedQuery<S> {}

impl<S: Serve> Hash for ServedQuery<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Query1 for ServedQuery<S> {
    fn get_desc1(&self) -> direct3d_11::structures::QueryDesc1 {
        S::query_query1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::Query for ServedQuery<S> {
    fn get_desc(&self) -> direct3d_11::structures::QueryDesc {
        S::query_query_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Asynchronous for ServedQuery<S> {
    fn get_data_size(&self) -> u32 {
        S::query_asynchronous_get_data_size(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedQuery<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::query_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::query_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::query_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::query_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedQuery<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::query_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::query_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `RasterizerState`, as the implementation made it.
pub struct ServedRasterizerState<S: Serve>(pub S::RasterizerState);

impl<S: Serve> Clone for ServedRasterizerState<S> {
    fn clone(&self) -> ServedRasterizerState<S> {
        ServedRasterizerState(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedRasterizerState<S> {
    fn eq(&self, other: &ServedRasterizerState<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedRasterizerState<S> {}

impl<S: Serve> Hash for ServedRasterizerState<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::RasterizerState2 for ServedRasterizerState<S> {
    fn get_desc2(&self) -> direct3d_11::structures::RasterizerDesc2 {
        S::rasterizer_state_rasterizer_state2_get_desc2(&self.0)
    }
}

impl<S: Serve> direct3d_11::RasterizerState1 for ServedRasterizerState<S> {
    fn get_desc1(&self) -> direct3d_11::structures::RasterizerDesc1 {
        S::rasterizer_state_rasterizer_state1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::RasterizerState for ServedRasterizerState<S> {
    fn get_desc(&self) -> direct3d_11::structures::RasterizerDesc {
        S::rasterizer_state_rasterizer_state_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedRasterizerState<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::rasterizer_state_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::rasterizer_state_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::rasterizer_state_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::rasterizer_state_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedRasterizerState<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::rasterizer_state_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::rasterizer_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `RefDefaultTrackingOptions`, as the implementation made it.
pub struct ServedRefDefaultTrackingOptions<S: Serve>(pub S::RefDefaultTrackingOptions);

impl<S: Serve> Clone for ServedRefDefaultTrackingOptions<S> {
    fn clone(&self) -> ServedRefDefaultTrackingOptions<S> {
        ServedRefDefaultTrackingOptions(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedRefDefaultTrackingOptions<S> {
    fn eq(&self, other: &ServedRefDefaultTrackingOptions<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedRefDefaultTrackingOptions<S> {}

impl<S: Serve> Hash for ServedRefDefaultTrackingOptions<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::RefDefaultTrackingOptions for ServedRefDefaultTrackingOptions<S> {
    fn set_tracking_options(
        &self,
        resource_type_flags: u32,
        options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::ref_default_tracking_options_ref_default_tracking_options_set_tracking_options(
            &self.0,
            resource_type_flags,
            options,
        )
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedRefDefaultTrackingOptions<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::ref_default_tracking_options_direct3d_common_destruction_notifier_register_destruction_callback(&self.0, callback_fn, data)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::ref_default_tracking_options_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `RefTrackingOptions`, as the implementation made it.
pub struct ServedRefTrackingOptions<S: Serve>(pub S::RefTrackingOptions);

impl<S: Serve> Clone for ServedRefTrackingOptions<S> {
    fn clone(&self) -> ServedRefTrackingOptions<S> {
        ServedRefTrackingOptions(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedRefTrackingOptions<S> {
    fn eq(&self, other: &ServedRefTrackingOptions<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedRefTrackingOptions<S> {}

impl<S: Serve> Hash for ServedRefTrackingOptions<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::RefTrackingOptions for ServedRefTrackingOptions<S> {
    fn set_tracking_options(
        &self,
        u_options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::ref_tracking_options_ref_tracking_options_set_tracking_options(&self.0, u_options)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedRefTrackingOptions<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::ref_tracking_options_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::ref_tracking_options_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `RenderTargetView`, as the implementation made it.
pub struct ServedRenderTargetView<S: Serve>(pub S::RenderTargetView);

impl<S: Serve> Clone for ServedRenderTargetView<S> {
    fn clone(&self) -> ServedRenderTargetView<S> {
        ServedRenderTargetView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedRenderTargetView<S> {
    fn eq(&self, other: &ServedRenderTargetView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedRenderTargetView<S> {}

impl<S: Serve> Hash for ServedRenderTargetView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::RenderTargetView1 for ServedRenderTargetView<S> {
    fn get_desc1(&self) -> direct3d_11::structures::RenderTargetViewDesc1 {
        S::render_target_view_render_target_view1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::RenderTargetView for ServedRenderTargetView<S> {
    fn get_desc(&self) -> direct3d_11::structures::RenderTargetViewDesc {
        S::render_target_view_render_target_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedRenderTargetView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::render_target_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedRenderTargetView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::render_target_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::render_target_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::render_target_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::render_target_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedRenderTargetView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::render_target_view_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::render_target_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `SamplerState`, as the implementation made it.
pub struct ServedSamplerState<S: Serve>(pub S::SamplerState);

impl<S: Serve> Clone for ServedSamplerState<S> {
    fn clone(&self) -> ServedSamplerState<S> {
        ServedSamplerState(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedSamplerState<S> {
    fn eq(&self, other: &ServedSamplerState<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedSamplerState<S> {}

impl<S: Serve> Hash for ServedSamplerState<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::SamplerState for ServedSamplerState<S> {
    fn get_desc(&self) -> direct3d_11::structures::SamplerDesc {
        S::sampler_state_sampler_state_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedSamplerState<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::sampler_state_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::sampler_state_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::sampler_state_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::sampler_state_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedSamplerState<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::sampler_state_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::sampler_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `ShaderResourceView`, as the implementation made it.
pub struct ServedShaderResourceView<S: Serve>(pub S::ShaderResourceView);

impl<S: Serve> Clone for ServedShaderResourceView<S> {
    fn clone(&self) -> ServedShaderResourceView<S> {
        ServedShaderResourceView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedShaderResourceView<S> {
    fn eq(&self, other: &ServedShaderResourceView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedShaderResourceView<S> {}

impl<S: Serve> Hash for ServedShaderResourceView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::ShaderResourceView1 for ServedShaderResourceView<S> {
    fn get_desc1(&self) -> direct3d_11::structures::ShaderResourceViewDesc1 {
        S::shader_resource_view_shader_resource_view1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::ShaderResourceView for ServedShaderResourceView<S> {
    fn get_desc(&self) -> direct3d_11::structures::ShaderResourceViewDesc {
        S::shader_resource_view_shader_resource_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedShaderResourceView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::shader_resource_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedShaderResourceView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::shader_resource_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::shader_resource_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::shader_resource_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::shader_resource_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedShaderResourceView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::shader_resource_view_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::shader_resource_view_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `ShaderTrace`, as the implementation made it.
pub struct ServedShaderTrace<S: Serve>(pub S::ShaderTrace);

impl<S: Serve> Clone for ServedShaderTrace<S> {
    fn clone(&self) -> ServedShaderTrace<S> {
        ServedShaderTrace(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedShaderTrace<S> {
    fn eq(&self, other: &ServedShaderTrace<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedShaderTrace<S> {}

impl<S: Serve> Hash for ServedShaderTrace<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::ShaderTrace for ServedShaderTrace<S> {
    fn trace_ready(&self) -> Result<u64, component_object_model::structures::HResult> {
        S::shader_trace_shader_trace_trace_ready(&self.0)
    }
    fn reset_trace(&self) {
        S::shader_trace_shader_trace_reset_trace(&self.0)
    }
    fn get_trace_stats(
        &self,
    ) -> Result<direct3d_11::structures::TraceStats, component_object_model::structures::HResult>
    {
        S::shader_trace_shader_trace_get_trace_stats(&self.0)
    }
    fn ps_select_stamp(
        &self,
        stamp_index: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::shader_trace_shader_trace_ps_select_stamp(&self.0, stamp_index)
    }
    fn get_initial_register_contents(
        &self,
        register: &direct3d_11::structures::TraceRegister,
    ) -> Result<direct3d_11::structures::TraceValue, component_object_model::structures::HResult>
    {
        S::shader_trace_shader_trace_get_initial_register_contents(&self.0, register)
    }
    fn get_step(
        &self,
        step_index: u32,
    ) -> Result<direct3d_11::structures::TraceStep, component_object_model::structures::HResult>
    {
        S::shader_trace_shader_trace_get_step(&self.0, step_index)
    }
    fn get_written_register(
        &self,
        step_index: u32,
        written_register_index: u32,
    ) -> Result<
        (
            direct3d_11::structures::TraceRegister,
            direct3d_11::structures::TraceValue,
        ),
        component_object_model::structures::HResult,
    > {
        S::shader_trace_shader_trace_get_written_register(
            &self.0,
            step_index,
            written_register_index,
        )
    }
    fn get_read_register(
        &self,
        step_index: u32,
        read_register_index: u32,
    ) -> Result<
        (
            direct3d_11::structures::TraceRegister,
            direct3d_11::structures::TraceValue,
        ),
        component_object_model::structures::HResult,
    > {
        S::shader_trace_shader_trace_get_read_register(&self.0, step_index, read_register_index)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedShaderTrace<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::shader_trace_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::shader_trace_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `ShaderTraceFactory`, as the implementation made it.
pub struct ServedShaderTraceFactory<S: Serve>(pub S::ShaderTraceFactory);

impl<S: Serve> Clone for ServedShaderTraceFactory<S> {
    fn clone(&self) -> ServedShaderTraceFactory<S> {
        ServedShaderTraceFactory(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedShaderTraceFactory<S> {
    fn eq(&self, other: &ServedShaderTraceFactory<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedShaderTraceFactory<S> {}

impl<S: Serve> Hash for ServedShaderTraceFactory<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::ShaderTraceFactory for ServedShaderTraceFactory<S> {
    type Api = Served<S>;

    fn create_shader_trace(
        &self,
        shader: direct3d_11::UnknownRef<'_, Self::Api>,
        trace_desc: &direct3d_11::structures::ShaderTraceDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::ShaderTrace,
        component_object_model::structures::HResult,
    > {
        S::shader_trace_factory_shader_trace_factory_create_shader_trace(
            &self.0, shader, trace_desc,
        )
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedShaderTraceFactory<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::shader_trace_factory_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::shader_trace_factory_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `SwitchToRef`, as the implementation made it.
pub struct ServedSwitchToRef<S: Serve>(pub S::SwitchToRef);

impl<S: Serve> Clone for ServedSwitchToRef<S> {
    fn clone(&self) -> ServedSwitchToRef<S> {
        ServedSwitchToRef(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedSwitchToRef<S> {
    fn eq(&self, other: &ServedSwitchToRef<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedSwitchToRef<S> {}

impl<S: Serve> Hash for ServedSwitchToRef<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::SwitchToRef for ServedSwitchToRef<S> {
    fn set_use_ref(&self, use_ref: bool) -> bool {
        S::switch_to_ref_switch_to_ref_set_use_ref(&self.0, use_ref)
    }
    fn get_use_ref(&self) -> bool {
        S::switch_to_ref_switch_to_ref_get_use_ref(&self.0)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedSwitchToRef<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::switch_to_ref_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::switch_to_ref_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Texture1D`, as the implementation made it.
pub struct ServedTexture1D<S: Serve>(pub S::Texture1D);

impl<S: Serve> Clone for ServedTexture1D<S> {
    fn clone(&self) -> ServedTexture1D<S> {
        ServedTexture1D(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedTexture1D<S> {
    fn eq(&self, other: &ServedTexture1D<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedTexture1D<S> {}

impl<S: Serve> Hash for ServedTexture1D<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Texture1D for ServedTexture1D<S> {
    fn get_desc(&self) -> direct3d_11::structures::Texture1DDesc {
        S::texture_1d_texture_1d_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Resource for ServedTexture1D<S> {
    fn get_type(&self) -> direct3d_11::enumerations::ResourceDimension {
        S::texture_1d_resource_get_type(&self.0)
    }
    fn set_eviction_priority(&self, eviction_priority: u32) {
        S::texture_1d_resource_set_eviction_priority(&self.0, eviction_priority)
    }
    fn get_eviction_priority(&self) -> u32 {
        S::texture_1d_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedTexture1D<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::texture_1d_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::texture_1d_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_1d_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_1d_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedTexture1D<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_1d_directx_graphics_infrastructure_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_1d_directx_graphics_infrastructure_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::texture_1d_directx_graphics_infrastructure_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::texture_1d_directx_graphics_infrastructure_object_get_parent(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedTexture1D<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::texture_1d_directx_graphics_infrastructure_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource for ServedTexture1D<S> {
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::texture_1d_directx_graphics_infrastructure_resource_get_shared_handle(&self.0)
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        S::texture_1d_directx_graphics_infrastructure_resource_get_usage(&self.0)
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_1d_directx_graphics_infrastructure_resource_set_eviction_priority(
            &self.0,
            eviction_priority,
        )
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        S::texture_1d_directx_graphics_infrastructure_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource1 for ServedTexture1D<S> {
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        S::texture_1d_directx_graphics_infrastructure_resource1_create_subresource_surface(
            &self.0, index,
        )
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
        S::texture_1d_directx_graphics_infrastructure_resource1_create_shared_handle(
            &self.0, attributes, dw_access, lp_name,
        )
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedTexture1D<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::texture_1d_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_1d_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Texture2D`, as the implementation made it.
pub struct ServedTexture2D<S: Serve>(pub S::Texture2D);

impl<S: Serve> Clone for ServedTexture2D<S> {
    fn clone(&self) -> ServedTexture2D<S> {
        ServedTexture2D(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedTexture2D<S> {
    fn eq(&self, other: &ServedTexture2D<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedTexture2D<S> {}

impl<S: Serve> Hash for ServedTexture2D<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Texture2D1 for ServedTexture2D<S> {
    fn get_desc1(&self) -> direct3d_11::structures::Texture2DDesc1 {
        S::texture_2d_texture_2d1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::Texture2D for ServedTexture2D<S> {
    fn get_desc(&self) -> direct3d_11::structures::Texture2DDesc {
        S::texture_2d_texture_2d_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Resource for ServedTexture2D<S> {
    fn get_type(&self) -> direct3d_11::enumerations::ResourceDimension {
        S::texture_2d_resource_get_type(&self.0)
    }
    fn set_eviction_priority(&self, eviction_priority: u32) {
        S::texture_2d_resource_set_eviction_priority(&self.0, eviction_priority)
    }
    fn get_eviction_priority(&self) -> u32 {
        S::texture_2d_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedTexture2D<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::texture_2d_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::texture_2d_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedTexture2D<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_directx_graphics_infrastructure_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_directx_graphics_infrastructure_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::texture_2d_directx_graphics_infrastructure_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_object_get_parent(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedTexture2D<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource for ServedTexture2D<S> {
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_resource_get_shared_handle(&self.0)
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_resource_get_usage(&self.0)
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_directx_graphics_infrastructure_resource_set_eviction_priority(
            &self.0,
            eviction_priority,
        )
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource1 for ServedTexture2D<S> {
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_resource1_create_subresource_surface(
            &self.0, index,
        )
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
        S::texture_2d_directx_graphics_infrastructure_resource1_create_shared_handle(
            &self.0, attributes, dw_access, lp_name,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface for ServedTexture2D<S> {
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_surface_get_desc(&self.0)
    }
    fn map(
        &self,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        S::texture_2d_directx_graphics_infrastructure_surface_map(&self.0, map_flags)
    }
    fn unmap(&self) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_directx_graphics_infrastructure_surface_unmap(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface1 for ServedTexture2D<S> {
    fn get_dc(
        &self,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        S::texture_2d_directx_graphics_infrastructure_surface1_get_dc(&self.0, discard)
    }
    fn release_dc(
        &self,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_directx_graphics_infrastructure_surface1_release_dc(&self.0, dirty_rect)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface2 for ServedTexture2D<S> {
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
        S::texture_2d_directx_graphics_infrastructure_surface2_get_resource(&self.0, riid)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedTexture2D<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::texture_2d_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_2d_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `Texture3D`, as the implementation made it.
pub struct ServedTexture3D<S: Serve>(pub S::Texture3D);

impl<S: Serve> Clone for ServedTexture3D<S> {
    fn clone(&self) -> ServedTexture3D<S> {
        ServedTexture3D(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedTexture3D<S> {
    fn eq(&self, other: &ServedTexture3D<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedTexture3D<S> {}

impl<S: Serve> Hash for ServedTexture3D<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::Texture3D1 for ServedTexture3D<S> {
    fn get_desc1(&self) -> direct3d_11::structures::Texture3DDesc1 {
        S::texture_3d_texture_3d1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::Texture3D for ServedTexture3D<S> {
    fn get_desc(&self) -> direct3d_11::structures::Texture3DDesc {
        S::texture_3d_texture_3d_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::Resource for ServedTexture3D<S> {
    fn get_type(&self) -> direct3d_11::enumerations::ResourceDimension {
        S::texture_3d_resource_get_type(&self.0)
    }
    fn set_eviction_priority(&self, eviction_priority: u32) {
        S::texture_3d_resource_set_eviction_priority(&self.0, eviction_priority)
    }
    fn get_eviction_priority(&self) -> u32 {
        S::texture_3d_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedTexture3D<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::texture_3d_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::texture_3d_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_3d_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_3d_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object for ServedTexture3D<S> {
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_3d_directx_graphics_infrastructure_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_3d_directx_graphics_infrastructure_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::texture_3d_directx_graphics_infrastructure_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::texture_3d_directx_graphics_infrastructure_object_get_parent(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject for ServedTexture3D<S> {
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::texture_3d_directx_graphics_infrastructure_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource for ServedTexture3D<S> {
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::texture_3d_directx_graphics_infrastructure_resource_get_shared_handle(&self.0)
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        S::texture_3d_directx_graphics_infrastructure_resource_get_usage(&self.0)
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_3d_directx_graphics_infrastructure_resource_set_eviction_priority(
            &self.0,
            eviction_priority,
        )
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        S::texture_3d_directx_graphics_infrastructure_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource1 for ServedTexture3D<S> {
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        S::texture_3d_directx_graphics_infrastructure_resource1_create_subresource_surface(
            &self.0, index,
        )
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
        S::texture_3d_directx_graphics_infrastructure_resource1_create_shared_handle(
            &self.0, attributes, dw_access, lp_name,
        )
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedTexture3D<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::texture_3d_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::texture_3d_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `TracingDevice`, as the implementation made it.
pub struct ServedTracingDevice<S: Serve>(pub S::TracingDevice);

impl<S: Serve> Clone for ServedTracingDevice<S> {
    fn clone(&self) -> ServedTracingDevice<S> {
        ServedTracingDevice(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedTracingDevice<S> {
    fn eq(&self, other: &ServedTracingDevice<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedTracingDevice<S> {}

impl<S: Serve> Hash for ServedTracingDevice<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::TracingDevice for ServedTracingDevice<S> {
    type Api = Served<S>;

    fn set_shader_tracking_options_by_type(
        &self,
        resource_type_flags: u32,
        options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::tracing_device_tracing_device_set_shader_tracking_options_by_type(
            &self.0,
            resource_type_flags,
            options,
        )
    }
    fn set_shader_tracking_options(
        &self,
        shader: direct3d_11::UnknownRef<'_, Self::Api>,
        options: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::tracing_device_tracing_device_set_shader_tracking_options(&self.0, shader, options)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedTracingDevice<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::tracing_device_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::tracing_device_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `UnorderedAccessView`, as the implementation made it.
pub struct ServedUnorderedAccessView<S: Serve>(pub S::UnorderedAccessView);

impl<S: Serve> Clone for ServedUnorderedAccessView<S> {
    fn clone(&self) -> ServedUnorderedAccessView<S> {
        ServedUnorderedAccessView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedUnorderedAccessView<S> {
    fn eq(&self, other: &ServedUnorderedAccessView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedUnorderedAccessView<S> {}

impl<S: Serve> Hash for ServedUnorderedAccessView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::UnorderedAccessView1 for ServedUnorderedAccessView<S> {
    fn get_desc1(&self) -> direct3d_11::structures::UnorderedAccessViewDesc1 {
        S::unordered_access_view_unordered_access_view1_get_desc1(&self.0)
    }
}

impl<S: Serve> direct3d_11::UnorderedAccessView for ServedUnorderedAccessView<S> {
    fn get_desc(&self) -> direct3d_11::structures::UnorderedAccessViewDesc {
        S::unordered_access_view_unordered_access_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedUnorderedAccessView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::unordered_access_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedUnorderedAccessView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::unordered_access_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::unordered_access_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::unordered_access_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::unordered_access_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedUnorderedAccessView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::unordered_access_view_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::unordered_access_view_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `VertexShader`, as the implementation made it.
pub struct ServedVertexShader<S: Serve>(pub S::VertexShader);

impl<S: Serve> Clone for ServedVertexShader<S> {
    fn clone(&self) -> ServedVertexShader<S> {
        ServedVertexShader(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVertexShader<S> {
    fn eq(&self, other: &ServedVertexShader<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVertexShader<S> {}

impl<S: Serve> Hash for ServedVertexShader<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VertexShader for ServedVertexShader<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedVertexShader<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::vertex_shader_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::vertex_shader_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::vertex_shader_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::vertex_shader_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVertexShader<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::vertex_shader_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::vertex_shader_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `VideoContext`, as the implementation made it.
pub struct ServedVideoContext<S: Serve>(pub S::VideoContext);

impl<S: Serve> Clone for ServedVideoContext<S> {
    fn clone(&self) -> ServedVideoContext<S> {
        ServedVideoContext(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoContext<S> {
    fn eq(&self, other: &ServedVideoContext<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoContext<S> {}

impl<S: Serve> Hash for ServedVideoContext<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoContext3 for ServedVideoContext<S> {
    fn decoder_begin_frame1(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        view: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoderOutputView,
        content_key: Option<&[u8]>,
        histogram_offsets: &[u32],
        histogram_buffers: &[Option<&<Self::Api as direct3d_11::Direct3D11>::Buffer>],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context3_decoder_begin_frame1(
            &self.0,
            decoder,
            view,
            content_key,
            histogram_offsets,
            histogram_buffers,
        )
    }
    fn submit_decoder_buffers2(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        buffer_desc: &[direct3d_11::structures::VideoDecoderBufferDesc2],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context3_submit_decoder_buffers2(&self.0, decoder, buffer_desc)
    }
}

impl<S: Serve> direct3d_11::VideoContext2 for ServedVideoContext<S> {
    fn video_processor_set_output_hdr_meta_data(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        hdr_meta_data: Option<&[u8]>,
    ) {
        S::video_context_video_context2_video_processor_set_output_hdr_meta_data(
            &self.0,
            video_processor,
            type_,
            hdr_meta_data,
        )
    }
    fn video_processor_get_output_hdr_meta_data(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        meta_data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> directx_graphics_infrastructure::enumerations::HdrMetadataType {
        S::video_context_video_context2_video_processor_get_output_hdr_meta_data(
            &self.0,
            video_processor,
            meta_data,
        )
    }
    fn video_processor_set_stream_hdr_meta_data(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        hdr_meta_data: Option<&[u8]>,
    ) {
        S::video_context_video_context2_video_processor_set_stream_hdr_meta_data(
            &self.0,
            video_processor,
            stream_index,
            type_,
            hdr_meta_data,
        )
    }
    fn video_processor_get_stream_hdr_meta_data(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        meta_data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> directx_graphics_infrastructure::enumerations::HdrMetadataType {
        S::video_context_video_context2_video_processor_get_stream_hdr_meta_data(
            &self.0,
            video_processor,
            stream_index,
            meta_data,
        )
    }
}

impl<S: Serve> direct3d_11::VideoContext1 for ServedVideoContext<S> {
    fn submit_decoder_buffers1(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        buffer_desc: &[direct3d_11::structures::VideoDecoderBufferDesc1],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context1_submit_decoder_buffers1(&self.0, decoder, buffer_desc)
    }
    fn get_data_for_new_hardware_key(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        privat_input_data: &[u8],
    ) -> Result<u64, component_object_model::structures::HResult> {
        S::video_context_video_context1_get_data_for_new_hardware_key(
            &self.0,
            crypto_session,
            privat_input_data,
        )
    }
    fn check_crypto_session_status(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
    ) -> Result<
        direct3d_11::enumerations::CryptoSessionStatus,
        component_object_model::structures::HResult,
    > {
        S::video_context_video_context1_check_crypto_session_status(&self.0, crypto_session)
    }
    fn decoder_enable_downsampling(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        output_desc: &direct3d_11::structures::VideoSampleDesc,
        reference_frame_count: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context1_decoder_enable_downsampling(
            &self.0,
            decoder,
            input_color_space,
            output_desc,
            reference_frame_count,
        )
    }
    fn decoder_update_downsampling(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        output_desc: &direct3d_11::structures::VideoSampleDesc,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context1_decoder_update_downsampling(&self.0, decoder, output_desc)
    }
    fn video_processor_set_output_color_space1(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) {
        S::video_context_video_context1_video_processor_set_output_color_space1(
            &self.0,
            video_processor,
            color_space,
        )
    }
    fn video_processor_set_output_shader_usage(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        shader_usage: bool,
    ) {
        S::video_context_video_context1_video_processor_set_output_shader_usage(
            &self.0,
            video_processor,
            shader_usage,
        )
    }
    fn video_processor_get_output_color_space1(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> directx_graphics_infrastructure::enumerations::ColorSpaceType {
        S::video_context_video_context1_video_processor_get_output_color_space1(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_shader_usage(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> bool {
        S::video_context_video_context1_video_processor_get_output_shader_usage(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_set_stream_color_space1(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) {
        S::video_context_video_context1_video_processor_set_stream_color_space1(
            &self.0,
            video_processor,
            stream_index,
            color_space,
        )
    }
    fn video_processor_set_stream_mirror(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        flip_horizontal: bool,
        flip_vertical: bool,
    ) {
        S::video_context_video_context1_video_processor_set_stream_mirror(
            &self.0,
            video_processor,
            stream_index,
            enable,
            flip_horizontal,
            flip_vertical,
        )
    }
    fn video_processor_get_stream_color_space1(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> directx_graphics_infrastructure::enumerations::ColorSpaceType {
        S::video_context_video_context1_video_processor_get_stream_color_space1(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_mirror(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (bool, bool, bool) {
        S::video_context_video_context1_video_processor_get_stream_mirror(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_behavior_hints(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        output_width: u32,
        output_height: u32,
        output_format: directx_graphics_infrastructure::enumerations::Format,
        streams: &[direct3d_11::structures::VideoProcessorStreamBehaviorHint],
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_context_video_context1_video_processor_get_behavior_hints(
            &self.0,
            video_processor,
            output_width,
            output_height,
            output_format,
            streams,
        )
    }
}

impl<S: Serve> direct3d_11::VideoContext for ServedVideoContext<S> {
    fn get_decoder_buffer(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        type_: direct3d_11::enumerations::VideoDecoderBufferType,
        buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_context_video_context_get_decoder_buffer(&self.0, decoder, type_, buffer)
    }
    fn release_decoder_buffer(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        type_: direct3d_11::enumerations::VideoDecoderBufferType,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_release_decoder_buffer(&self.0, decoder, type_)
    }
    fn decoder_begin_frame(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        view: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoderOutputView,
        content_key: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_decoder_begin_frame(&self.0, decoder, view, content_key)
    }
    fn decoder_end_frame(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_decoder_end_frame(&self.0, decoder)
    }
    fn submit_decoder_buffers(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        buffer_desc: &[direct3d_11::structures::VideoDecoderBufferDesc],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_submit_decoder_buffers(&self.0, decoder, buffer_desc)
    }
    fn decoder_extension(
        &self,
        decoder: &<Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        extension_data: &direct3d_11::structures::VideoDecoderExtension<'_, Self::Api>,
    ) -> i32 {
        S::video_context_video_context_decoder_extension(&self.0, decoder, extension_data)
    }
    fn video_processor_set_output_target_rect(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        enable: bool,
        rect: Option<&component_object_model::structures::Rect>,
    ) {
        S::video_context_video_context_video_processor_set_output_target_rect(
            &self.0,
            video_processor,
            enable,
            rect,
        )
    }
    fn video_processor_set_output_background_color(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        y_cb_cr: bool,
        color: &direct3d_11::structures::VideoColor,
    ) {
        S::video_context_video_context_video_processor_set_output_background_color(
            &self.0,
            video_processor,
            y_cb_cr,
            color,
        )
    }
    fn video_processor_set_output_color_space(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        color_space: &direct3d_11::structures::VideoProcessorColorSpace,
    ) {
        S::video_context_video_context_video_processor_set_output_color_space(
            &self.0,
            video_processor,
            color_space,
        )
    }
    fn video_processor_set_output_alpha_fill_mode(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        alpha_fill_mode: direct3d_11::enumerations::VideoProcessorAlphaFillMode,
        stream_index: u32,
    ) {
        S::video_context_video_context_video_processor_set_output_alpha_fill_mode(
            &self.0,
            video_processor,
            alpha_fill_mode,
            stream_index,
        )
    }
    fn video_processor_set_output_constriction(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        enable: bool,
        size: component_object_model::structures::Size,
    ) {
        S::video_context_video_context_video_processor_set_output_constriction(
            &self.0,
            video_processor,
            enable,
            size,
        )
    }
    fn video_processor_set_output_stereo_mode(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        enable: bool,
    ) {
        S::video_context_video_context_video_processor_set_output_stereo_mode(
            &self.0,
            video_processor,
            enable,
        )
    }
    fn video_processor_set_output_extension(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        extension_guid: &component_object_model::structures::Guid,
        data_size: u32,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        S::video_context_video_context_video_processor_set_output_extension(
            &self.0,
            video_processor,
            extension_guid,
            data_size,
            data,
        )
    }
    fn video_processor_get_output_target_rect(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> (bool, component_object_model::structures::Rect) {
        S::video_context_video_context_video_processor_get_output_target_rect(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_background_color(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> (bool, direct3d_11::structures::VideoColor) {
        S::video_context_video_context_video_processor_get_output_background_color(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_color_space(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> direct3d_11::structures::VideoProcessorColorSpace {
        S::video_context_video_context_video_processor_get_output_color_space(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_alpha_fill_mode(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> (direct3d_11::enumerations::VideoProcessorAlphaFillMode, u32) {
        S::video_context_video_context_video_processor_get_output_alpha_fill_mode(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_constriction(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> (bool, component_object_model::structures::Size) {
        S::video_context_video_context_video_processor_get_output_constriction(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_stereo_mode(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
    ) -> bool {
        S::video_context_video_context_video_processor_get_output_stereo_mode(
            &self.0,
            video_processor,
        )
    }
    fn video_processor_get_output_extension(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        extension_guid: &component_object_model::structures::Guid,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        S::video_context_video_context_video_processor_get_output_extension(
            &self.0,
            video_processor,
            extension_guid,
            data,
        )
    }
    fn video_processor_set_stream_frame_format(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        frame_format: direct3d_11::enumerations::VideoFrameFormat,
    ) {
        S::video_context_video_context_video_processor_set_stream_frame_format(
            &self.0,
            video_processor,
            stream_index,
            frame_format,
        )
    }
    fn video_processor_set_stream_color_space(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        color_space: &direct3d_11::structures::VideoProcessorColorSpace,
    ) {
        S::video_context_video_context_video_processor_set_stream_color_space(
            &self.0,
            video_processor,
            stream_index,
            color_space,
        )
    }
    fn video_processor_set_stream_output_rate(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        output_rate: direct3d_11::enumerations::VideoProcessorOutputRate,
        repeat_frame: bool,
        custom_rate: Option<&directx_graphics_infrastructure::structures::Rational>,
    ) {
        S::video_context_video_context_video_processor_set_stream_output_rate(
            &self.0,
            video_processor,
            stream_index,
            output_rate,
            repeat_frame,
            custom_rate,
        )
    }
    fn video_processor_set_stream_source_rect(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        rect: Option<&component_object_model::structures::Rect>,
    ) {
        S::video_context_video_context_video_processor_set_stream_source_rect(
            &self.0,
            video_processor,
            stream_index,
            enable,
            rect,
        )
    }
    fn video_processor_set_stream_dest_rect(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        rect: Option<&component_object_model::structures::Rect>,
    ) {
        S::video_context_video_context_video_processor_set_stream_dest_rect(
            &self.0,
            video_processor,
            stream_index,
            enable,
            rect,
        )
    }
    fn video_processor_set_stream_alpha(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        alpha: f32,
    ) {
        S::video_context_video_context_video_processor_set_stream_alpha(
            &self.0,
            video_processor,
            stream_index,
            enable,
            alpha,
        )
    }
    fn video_processor_set_stream_palette(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        entries: &[u32],
    ) {
        S::video_context_video_context_video_processor_set_stream_palette(
            &self.0,
            video_processor,
            stream_index,
            entries,
        )
    }
    fn video_processor_set_stream_pixel_aspect_ratio(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        source_aspect_ratio: Option<&directx_graphics_infrastructure::structures::Rational>,
        destination_aspect_ratio: Option<&directx_graphics_infrastructure::structures::Rational>,
    ) {
        S::video_context_video_context_video_processor_set_stream_pixel_aspect_ratio(
            &self.0,
            video_processor,
            stream_index,
            enable,
            source_aspect_ratio,
            destination_aspect_ratio,
        )
    }
    fn video_processor_set_stream_luma_key(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        lower: f32,
        upper: f32,
    ) {
        S::video_context_video_context_video_processor_set_stream_luma_key(
            &self.0,
            video_processor,
            stream_index,
            enable,
            lower,
            upper,
        )
    }
    fn video_processor_set_stream_stereo_format(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        format: direct3d_11::enumerations::VideoProcessorStereoFormat,
        left_view_frame0: bool,
        base_view_frame0: bool,
        flip_mode: direct3d_11::enumerations::VideoProcessorStereoFlipMode,
        mono_offset: i32,
    ) {
        S::video_context_video_context_video_processor_set_stream_stereo_format(
            &self.0,
            video_processor,
            stream_index,
            enable,
            format,
            left_view_frame0,
            base_view_frame0,
            flip_mode,
            mono_offset,
        )
    }
    fn video_processor_set_stream_auto_processing_mode(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
    ) {
        S::video_context_video_context_video_processor_set_stream_auto_processing_mode(
            &self.0,
            video_processor,
            stream_index,
            enable,
        )
    }
    fn video_processor_set_stream_filter(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        filter: direct3d_11::enumerations::VideoProcessorFilter,
        enable: bool,
        level: i32,
    ) {
        S::video_context_video_context_video_processor_set_stream_filter(
            &self.0,
            video_processor,
            stream_index,
            filter,
            enable,
            level,
        )
    }
    fn video_processor_set_stream_extension(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        extension_guid: &component_object_model::structures::Guid,
        data_size: u32,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        S::video_context_video_context_video_processor_set_stream_extension(
            &self.0,
            video_processor,
            stream_index,
            extension_guid,
            data_size,
            data,
        )
    }
    fn video_processor_get_stream_frame_format(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> direct3d_11::enumerations::VideoFrameFormat {
        S::video_context_video_context_video_processor_get_stream_frame_format(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_color_space(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> direct3d_11::structures::VideoProcessorColorSpace {
        S::video_context_video_context_video_processor_get_stream_color_space(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_output_rate(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (
        direct3d_11::enumerations::VideoProcessorOutputRate,
        bool,
        directx_graphics_infrastructure::structures::Rational,
    ) {
        S::video_context_video_context_video_processor_get_stream_output_rate(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_source_rect(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (bool, component_object_model::structures::Rect) {
        S::video_context_video_context_video_processor_get_stream_source_rect(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_dest_rect(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (bool, component_object_model::structures::Rect) {
        S::video_context_video_context_video_processor_get_stream_dest_rect(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_alpha(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (bool, f32) {
        S::video_context_video_context_video_processor_get_stream_alpha(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_palette(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        count: u32,
    ) -> Vec<u32> {
        S::video_context_video_context_video_processor_get_stream_palette(
            &self.0,
            video_processor,
            stream_index,
            count,
        )
    }
    fn video_processor_get_stream_pixel_aspect_ratio(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (
        bool,
        directx_graphics_infrastructure::structures::Rational,
        directx_graphics_infrastructure::structures::Rational,
    ) {
        S::video_context_video_context_video_processor_get_stream_pixel_aspect_ratio(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_luma_key(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (bool, f32, f32) {
        S::video_context_video_context_video_processor_get_stream_luma_key(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_stereo_format(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (
        bool,
        direct3d_11::enumerations::VideoProcessorStereoFormat,
        bool,
        bool,
        direct3d_11::enumerations::VideoProcessorStereoFlipMode,
        i32,
    ) {
        S::video_context_video_context_video_processor_get_stream_stereo_format(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_auto_processing_mode(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> bool {
        S::video_context_video_context_video_processor_get_stream_auto_processing_mode(
            &self.0,
            video_processor,
            stream_index,
        )
    }
    fn video_processor_get_stream_filter(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        filter: direct3d_11::enumerations::VideoProcessorFilter,
    ) -> (bool, i32) {
        S::video_context_video_context_video_processor_get_stream_filter(
            &self.0,
            video_processor,
            stream_index,
            filter,
        )
    }
    fn video_processor_get_stream_extension(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        extension_guid: &component_object_model::structures::Guid,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> i32 {
        S::video_context_video_context_video_processor_get_stream_extension(
            &self.0,
            video_processor,
            stream_index,
            extension_guid,
            data,
        )
    }
    fn video_processor_blt(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        view: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessorOutputView,
        output_frame: u32,
        streams: &[direct3d_11::structures::VideoProcessorStream<'_, Self::Api>],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_video_processor_blt(
            &self.0,
            video_processor,
            view,
            output_frame,
            streams,
        )
    }
    fn negotiate_crypto_session_key_exchange(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_negotiate_crypto_session_key_exchange(
            &self.0,
            crypto_session,
            data,
        )
    }
    fn encryption_blt(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        src_surface: &<Self::Api as direct3d_11::Direct3D11>::Texture2D,
        dst_surface: &<Self::Api as direct3d_11::Direct3D11>::Texture2D,
        iv: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) {
        S::video_context_video_context_encryption_blt(
            &self.0,
            crypto_session,
            src_surface,
            dst_surface,
            iv,
        )
    }
    fn decryption_blt(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        src_surface: &<Self::Api as direct3d_11::Direct3D11>::Texture2D,
        dst_surface: &<Self::Api as direct3d_11::Direct3D11>::Texture2D,
        encrypted_block_info: Option<&direct3d_11::structures::EncryptedBlockInfo>,
        content_key: Option<&[u8]>,
        iv: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) {
        S::video_context_video_context_decryption_blt(
            &self.0,
            crypto_session,
            src_surface,
            dst_surface,
            encrypted_block_info,
            content_key,
            iv,
        )
    }
    fn start_session_key_refresh(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        random_number: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) {
        S::video_context_video_context_start_session_key_refresh(
            &self.0,
            crypto_session,
            random_number,
        )
    }
    fn finish_session_key_refresh(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
    ) {
        S::video_context_video_context_finish_session_key_refresh(&self.0, crypto_session)
    }
    fn get_encryption_blt_key(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        readback_key: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_get_encryption_blt_key(&self.0, crypto_session, readback_key)
    }
    fn negotiate_authenticated_channel_key_exchange(
        &self,
        channel: &<Self::Api as direct3d_11::Direct3D11>::AuthenticatedChannel,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_negotiate_authenticated_channel_key_exchange(
            &self.0, channel, data,
        )
    }
    fn query_authenticated_channel(
        &self,
        channel: &<Self::Api as direct3d_11::Direct3D11>::AuthenticatedChannel,
        input: &[u8],
        output: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_video_context_query_authenticated_channel(&self.0, channel, input, output)
    }
    fn configure_authenticated_channel(
        &self,
        channel: &<Self::Api as direct3d_11::Direct3D11>::AuthenticatedChannel,
        input: &[u8],
    ) -> Result<
        direct3d_11::structures::AuthenticatedConfigureOutput,
        component_object_model::structures::HResult,
    > {
        S::video_context_video_context_configure_authenticated_channel(&self.0, channel, input)
    }
    fn video_processor_set_stream_rotation(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
        enable: bool,
        rotation: direct3d_11::enumerations::VideoProcessorRotation,
    ) {
        S::video_context_video_context_video_processor_set_stream_rotation(
            &self.0,
            video_processor,
            stream_index,
            enable,
            rotation,
        )
    }
    fn video_processor_get_stream_rotation(
        &self,
        video_processor: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        stream_index: u32,
    ) -> (bool, direct3d_11::enumerations::VideoProcessorRotation) {
        S::video_context_video_context_video_processor_get_stream_rotation(
            &self.0,
            video_processor,
            stream_index,
        )
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoContext<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_context_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_context_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoContext<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_context_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_context_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `VideoDecoder`, as the implementation made it.
pub struct ServedVideoDecoder<S: Serve>(pub S::VideoDecoder);

impl<S: Serve> Clone for ServedVideoDecoder<S> {
    fn clone(&self) -> ServedVideoDecoder<S> {
        ServedVideoDecoder(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoDecoder<S> {
    fn eq(&self, other: &ServedVideoDecoder<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoDecoder<S> {}

impl<S: Serve> Hash for ServedVideoDecoder<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoDecoder for ServedVideoDecoder<S> {
    fn get_creation_parameters(
        &self,
    ) -> Result<
        (
            direct3d_11::structures::VideoDecoderDesc,
            direct3d_11::structures::VideoDecoderConfig,
        ),
        component_object_model::structures::HResult,
    > {
        S::video_decoder_video_decoder_get_creation_parameters(&self.0)
    }
    fn get_driver_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::video_decoder_video_decoder_get_driver_handle(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoDecoder<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_decoder_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_decoder_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_decoder_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_decoder_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoDecoder<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_decoder_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_decoder_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `VideoDecoderOutputView`, as the implementation made it.
pub struct ServedVideoDecoderOutputView<S: Serve>(pub S::VideoDecoderOutputView);

impl<S: Serve> Clone for ServedVideoDecoderOutputView<S> {
    fn clone(&self) -> ServedVideoDecoderOutputView<S> {
        ServedVideoDecoderOutputView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoDecoderOutputView<S> {
    fn eq(&self, other: &ServedVideoDecoderOutputView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoDecoderOutputView<S> {}

impl<S: Serve> Hash for ServedVideoDecoderOutputView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoDecoderOutputView for ServedVideoDecoderOutputView<S> {
    fn get_desc(&self) -> direct3d_11::structures::VideoDecoderOutputViewDesc {
        S::video_decoder_output_view_video_decoder_output_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedVideoDecoderOutputView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::video_decoder_output_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoDecoderOutputView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_decoder_output_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_decoder_output_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_decoder_output_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_decoder_output_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoDecoderOutputView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_decoder_output_view_direct3d_common_destruction_notifier_register_destruction_callback(&self.0, callback_fn, data)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_decoder_output_view_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `VideoDevice`, as the implementation made it.
pub struct ServedVideoDevice<S: Serve>(pub S::VideoDevice);

impl<S: Serve> Clone for ServedVideoDevice<S> {
    fn clone(&self) -> ServedVideoDevice<S> {
        ServedVideoDevice(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoDevice<S> {
    fn eq(&self, other: &ServedVideoDevice<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoDevice<S> {}

impl<S: Serve> Hash for ServedVideoDevice<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoDevice2 for ServedVideoDevice<S> {
    fn check_feature_support(
        &self,
        feature: direct3d_11::enumerations::FeatureVideo,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_device_video_device2_check_feature_support(&self.0, feature, feature_support_data)
    }
    fn negotiate_crypto_session_key_exchange_mt(
        &self,
        crypto_session: &<Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        flags: direct3d_11::enumerations::CryptoSessionKeyExchangeFlags,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_device_video_device2_negotiate_crypto_session_key_exchange_mt(
            &self.0,
            crypto_session,
            flags,
            data,
        )
    }
}

impl<S: Serve> direct3d_11::VideoDevice1 for ServedVideoDevice<S> {
    fn get_crypto_session_private_data_size(
        &self,
        crypto_type: &component_object_model::structures::Guid,
        decoder_profile: Option<&component_object_model::structures::Guid>,
        key_exchange_type: &component_object_model::structures::Guid,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::video_device_video_device1_get_crypto_session_private_data_size(
            &self.0,
            crypto_type,
            decoder_profile,
            key_exchange_type,
        )
    }
    fn get_video_decoder_caps(
        &self,
        decoder_profile: &component_object_model::structures::Guid,
        sample_width: u32,
        sample_height: u32,
        frame_rate: &directx_graphics_infrastructure::structures::Rational,
        bit_rate: u32,
        crypto_type: Option<&component_object_model::structures::Guid>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_device_video_device1_get_video_decoder_caps(
            &self.0,
            decoder_profile,
            sample_width,
            sample_height,
            frame_rate,
            bit_rate,
            crypto_type,
        )
    }
    fn check_video_decoder_downsampling(
        &self,
        input_desc: &direct3d_11::structures::VideoDecoderDesc,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        input_config: &direct3d_11::structures::VideoDecoderConfig,
        frame_rate: &directx_graphics_infrastructure::structures::Rational,
        output_desc: &direct3d_11::structures::VideoSampleDesc,
    ) -> Result<(bool, bool), component_object_model::structures::HResult> {
        S::video_device_video_device1_check_video_decoder_downsampling(
            &self.0,
            input_desc,
            input_color_space,
            input_config,
            frame_rate,
            output_desc,
        )
    }
    fn recommend_video_decoder_downsample_parameters(
        &self,
        input_desc: &direct3d_11::structures::VideoDecoderDesc,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        input_config: &direct3d_11::structures::VideoDecoderConfig,
        frame_rate: &directx_graphics_infrastructure::structures::Rational,
    ) -> Result<direct3d_11::structures::VideoSampleDesc, component_object_model::structures::HResult>
    {
        S::video_device_video_device1_recommend_video_decoder_downsample_parameters(
            &self.0,
            input_desc,
            input_color_space,
            input_config,
            frame_rate,
        )
    }
}

impl<S: Serve> direct3d_11::VideoDevice for ServedVideoDevice<S> {
    type Api = Served<S>;

    fn create_video_decoder(
        &self,
        video_desc: &direct3d_11::structures::VideoDecoderDesc,
        config: &direct3d_11::structures::VideoDecoderConfig,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VideoDecoder,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_video_decoder(&self.0, video_desc, config)
    }
    fn create_video_processor(
        &self,
        enum_: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessorEnumerator,
        rate_conversion_index: u32,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VideoProcessor,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_video_processor(&self.0, enum_, rate_conversion_index)
    }
    fn create_authenticated_channel(
        &self,
        channel_type: direct3d_11::enumerations::AuthenticatedChannelType,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::AuthenticatedChannel,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_authenticated_channel(&self.0, channel_type)
    }
    fn create_crypto_session(
        &self,
        crypto_type: &component_object_model::structures::Guid,
        decoder_profile: Option<&component_object_model::structures::Guid>,
        key_exchange_type: &component_object_model::structures::Guid,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::CryptoSession,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_crypto_session(
            &self.0,
            crypto_type,
            decoder_profile,
            key_exchange_type,
        )
    }
    fn create_video_decoder_output_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        desc: &direct3d_11::structures::VideoDecoderOutputViewDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VideoDecoderOutputView,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_video_decoder_output_view(&self.0, resource, desc)
    }
    fn create_video_processor_input_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        enum_: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessorEnumerator,
        desc: &direct3d_11::structures::VideoProcessorInputViewDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VideoProcessorInputView,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_video_processor_input_view(
            &self.0, resource, enum_, desc,
        )
    }
    fn create_video_processor_output_view(
        &self,
        resource: direct3d_11::ResourceRef<'_, Self::Api>,
        enum_: &<Self::Api as direct3d_11::Direct3D11>::VideoProcessorEnumerator,
        desc: &direct3d_11::structures::VideoProcessorOutputViewDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VideoProcessorOutputView,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_video_processor_output_view(
            &self.0, resource, enum_, desc,
        )
    }
    fn create_video_processor_enumerator(
        &self,
        desc: &direct3d_11::structures::VideoProcessorContentDesc,
    ) -> Result<
        <Self::Api as direct3d_11::Direct3D11>::VideoProcessorEnumerator,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_create_video_processor_enumerator(&self.0, desc)
    }
    fn get_video_decoder_profile_count(&self) -> u32 {
        S::video_device_video_device_get_video_decoder_profile_count(&self.0)
    }
    fn get_video_decoder_profile(
        &self,
        index: u32,
    ) -> Result<component_object_model::structures::Guid, component_object_model::structures::HResult>
    {
        S::video_device_video_device_get_video_decoder_profile(&self.0, index)
    }
    fn check_video_decoder_format(
        &self,
        decoder_profile: &component_object_model::structures::Guid,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) -> Result<bool, component_object_model::structures::HResult> {
        S::video_device_video_device_check_video_decoder_format(&self.0, decoder_profile, format)
    }
    fn get_video_decoder_config_count(
        &self,
        desc: &direct3d_11::structures::VideoDecoderDesc,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_device_video_device_get_video_decoder_config_count(&self.0, desc)
    }
    fn get_video_decoder_config(
        &self,
        desc: &direct3d_11::structures::VideoDecoderDesc,
        index: u32,
    ) -> Result<
        direct3d_11::structures::VideoDecoderConfig,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_get_video_decoder_config(&self.0, desc, index)
    }
    fn get_content_protection_caps(
        &self,
        crypto_type: Option<&component_object_model::structures::Guid>,
        decoder_profile: Option<&component_object_model::structures::Guid>,
    ) -> Result<
        direct3d_11::structures::VideoContentProtectionCaps,
        component_object_model::structures::HResult,
    > {
        S::video_device_video_device_get_content_protection_caps(
            &self.0,
            crypto_type,
            decoder_profile,
        )
    }
    fn check_crypto_key_exchange(
        &self,
        crypto_type: &component_object_model::structures::Guid,
        decoder_profile: Option<&component_object_model::structures::Guid>,
        index: u32,
    ) -> Result<component_object_model::structures::Guid, component_object_model::structures::HResult>
    {
        S::video_device_video_device_check_crypto_key_exchange(
            &self.0,
            crypto_type,
            decoder_profile,
            index,
        )
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_device_video_device_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_device_video_device_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoDevice<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_device_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_device_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `VideoProcessor`, as the implementation made it.
pub struct ServedVideoProcessor<S: Serve>(pub S::VideoProcessor);

impl<S: Serve> Clone for ServedVideoProcessor<S> {
    fn clone(&self) -> ServedVideoProcessor<S> {
        ServedVideoProcessor(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoProcessor<S> {
    fn eq(&self, other: &ServedVideoProcessor<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoProcessor<S> {}

impl<S: Serve> Hash for ServedVideoProcessor<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoProcessor for ServedVideoProcessor<S> {
    fn get_content_desc(&self) -> direct3d_11::structures::VideoProcessorContentDesc {
        S::video_processor_video_processor_get_content_desc(&self.0)
    }
    fn get_rate_conversion_caps(
        &self,
    ) -> direct3d_11::structures::VideoProcessorRateConversionCaps {
        S::video_processor_video_processor_get_rate_conversion_caps(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoProcessor<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_processor_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoProcessor<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `VideoProcessorEnumerator`, as the implementation made it.
pub struct ServedVideoProcessorEnumerator<S: Serve>(pub S::VideoProcessorEnumerator);

impl<S: Serve> Clone for ServedVideoProcessorEnumerator<S> {
    fn clone(&self) -> ServedVideoProcessorEnumerator<S> {
        ServedVideoProcessorEnumerator(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoProcessorEnumerator<S> {
    fn eq(&self, other: &ServedVideoProcessorEnumerator<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoProcessorEnumerator<S> {}

impl<S: Serve> Hash for ServedVideoProcessorEnumerator<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoProcessorEnumerator1 for ServedVideoProcessorEnumerator<S> {
    fn check_video_processor_format_conversion(
        &self,
        input_format: directx_graphics_infrastructure::enumerations::Format,
        input_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        output_format: directx_graphics_infrastructure::enumerations::Format,
        output_color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<bool, component_object_model::structures::HResult> {
        S::video_processor_enumerator_video_processor_enumerator1_check_video_processor_format_conversion(&self.0, input_format, input_color_space, output_format, output_color_space)
    }
}

impl<S: Serve> direct3d_11::VideoProcessorEnumerator for ServedVideoProcessorEnumerator<S> {
    fn get_video_processor_content_desc(
        &self,
    ) -> Result<
        direct3d_11::structures::VideoProcessorContentDesc,
        component_object_model::structures::HResult,
    > {
        S::video_processor_enumerator_video_processor_enumerator_get_video_processor_content_desc(
            &self.0,
        )
    }
    fn check_video_processor_format(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_enumerator_video_processor_enumerator_check_video_processor_format(
            &self.0, format,
        )
    }
    fn get_video_processor_caps(
        &self,
    ) -> Result<
        direct3d_11::structures::VideoProcessorCaps,
        component_object_model::structures::HResult,
    > {
        S::video_processor_enumerator_video_processor_enumerator_get_video_processor_caps(&self.0)
    }
    fn get_video_processor_rate_conversion_caps(
        &self,
        type_index: u32,
    ) -> Result<
        direct3d_11::structures::VideoProcessorRateConversionCaps,
        component_object_model::structures::HResult,
    > {
        S::video_processor_enumerator_video_processor_enumerator_get_video_processor_rate_conversion_caps(&self.0, type_index)
    }
    fn get_video_processor_custom_rate(
        &self,
        type_index: u32,
        custom_rate_index: u32,
    ) -> Result<
        direct3d_11::structures::VideoProcessorCustomRate,
        component_object_model::structures::HResult,
    > {
        S::video_processor_enumerator_video_processor_enumerator_get_video_processor_custom_rate(
            &self.0,
            type_index,
            custom_rate_index,
        )
    }
    fn get_video_processor_filter_range(
        &self,
        filter: direct3d_11::enumerations::VideoProcessorFilter,
    ) -> Result<
        direct3d_11::structures::VideoProcessorFilterRange,
        component_object_model::structures::HResult,
    > {
        S::video_processor_enumerator_video_processor_enumerator_get_video_processor_filter_range(
            &self.0, filter,
        )
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoProcessorEnumerator<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_processor_enumerator_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_enumerator_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_enumerator_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_enumerator_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoProcessorEnumerator<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_enumerator_direct3d_common_destruction_notifier_register_destruction_callback(&self.0, callback_fn, data)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_enumerator_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `VideoProcessorInputView`, as the implementation made it.
pub struct ServedVideoProcessorInputView<S: Serve>(pub S::VideoProcessorInputView);

impl<S: Serve> Clone for ServedVideoProcessorInputView<S> {
    fn clone(&self) -> ServedVideoProcessorInputView<S> {
        ServedVideoProcessorInputView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoProcessorInputView<S> {
    fn eq(&self, other: &ServedVideoProcessorInputView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoProcessorInputView<S> {}

impl<S: Serve> Hash for ServedVideoProcessorInputView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoProcessorInputView for ServedVideoProcessorInputView<S> {
    fn get_desc(&self) -> direct3d_11::structures::VideoProcessorInputViewDesc {
        S::video_processor_input_view_video_processor_input_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedVideoProcessorInputView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::video_processor_input_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoProcessorInputView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_processor_input_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_input_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_input_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_input_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoProcessorInputView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_input_view_direct3d_common_destruction_notifier_register_destruction_callback(&self.0, callback_fn, data)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_input_view_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `VideoProcessorOutputView`, as the implementation made it.
pub struct ServedVideoProcessorOutputView<S: Serve>(pub S::VideoProcessorOutputView);

impl<S: Serve> Clone for ServedVideoProcessorOutputView<S> {
    fn clone(&self) -> ServedVideoProcessorOutputView<S> {
        ServedVideoProcessorOutputView(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedVideoProcessorOutputView<S> {
    fn eq(&self, other: &ServedVideoProcessorOutputView<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedVideoProcessorOutputView<S> {}

impl<S: Serve> Hash for ServedVideoProcessorOutputView<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::VideoProcessorOutputView for ServedVideoProcessorOutputView<S> {
    fn get_desc(&self) -> direct3d_11::structures::VideoProcessorOutputViewDesc {
        S::video_processor_output_view_video_processor_output_view_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_11::View for ServedVideoProcessorOutputView<S> {
    fn get_resource(&self) -> Option<direct3d_11::ResourceObject<Self::Api>> {
        S::video_processor_output_view_view_get_resource(&self.0)
    }
}

impl<S: Serve> direct3d_11::DeviceChild for ServedVideoProcessorOutputView<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::video_processor_output_view_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_output_view_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_output_view_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_output_view_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedVideoProcessorOutputView<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::video_processor_output_view_direct3d_common_destruction_notifier_register_destruction_callback(&self.0, callback_fn, data)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::video_processor_output_view_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `DeviceContextState`, as the implementation made it.
pub struct ServedDeviceContextState<S: Serve>(pub S::DeviceContextState);

impl<S: Serve> Clone for ServedDeviceContextState<S> {
    fn clone(&self) -> ServedDeviceContextState<S> {
        ServedDeviceContextState(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDeviceContextState<S> {
    fn eq(&self, other: &ServedDeviceContextState<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDeviceContextState<S> {}

impl<S: Serve> Hash for ServedDeviceContextState<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::DeviceContextState for ServedDeviceContextState<S> {}

impl<S: Serve> direct3d_11::DeviceChild for ServedDeviceContextState<S> {
    type Api = Served<S>;

    fn get_device(&self) -> Option<<Self::Api as direct3d_11::Direct3D11>::Device> {
        S::device_context_state_device_child_get_device(&self.0)
    }
    fn get_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<
            component_object_model::structures::HeldBytesMut<
                '_,
                impl wcontainers_volatile_bytes::VolatileBytesMut,
            >,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_context_state_device_child_get_private_data(&self.0, guid, data)
    }
    fn set_private_data(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_state_device_child_set_private_data(&self.0, guid, data)
    }
    fn set_private_data_interface(
        &self,
        guid: &component_object_model::structures::Guid,
        data: Option<direct3d_11::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_state_device_child_set_private_data_interface(&self.0, guid, data)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDeviceContextState<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::device_context_state_direct3d_common_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::device_context_state_direct3d_common_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

/// An object of the kind `UserDefinedAnnotation`, as the implementation made it.
pub struct ServedUserDefinedAnnotation<S: Serve>(pub S::UserDefinedAnnotation);

impl<S: Serve> Clone for ServedUserDefinedAnnotation<S> {
    fn clone(&self) -> ServedUserDefinedAnnotation<S> {
        ServedUserDefinedAnnotation(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedUserDefinedAnnotation<S> {
    fn eq(&self, other: &ServedUserDefinedAnnotation<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedUserDefinedAnnotation<S> {}

impl<S: Serve> Hash for ServedUserDefinedAnnotation<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_11::UserDefinedAnnotation for ServedUserDefinedAnnotation<S> {
    fn begin_event(&self, name: &[u16]) -> i32 {
        S::user_defined_annotation_user_defined_annotation_begin_event(&self.0, name)
    }
    fn end_event(&self) -> i32 {
        S::user_defined_annotation_user_defined_annotation_end_event(&self.0)
    }
    fn set_marker(&self, name: &[u16]) {
        S::user_defined_annotation_user_defined_annotation_set_marker(&self.0, name)
    }
    fn get_status(&self) -> bool {
        S::user_defined_annotation_user_defined_annotation_get_status(&self.0)
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedUserDefinedAnnotation<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::user_defined_annotation_direct3d_common_destruction_notifier_register_destruction_callback(&self.0, callback_fn, data)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::user_defined_annotation_direct3d_common_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `Blob`, as the implementation made it.
pub struct ServedDirect3DCommonBlob<S: Serve>(pub S::Direct3DCommonBlob);

impl<S: Serve> Clone for ServedDirect3DCommonBlob<S> {
    fn clone(&self) -> ServedDirect3DCommonBlob<S> {
        ServedDirect3DCommonBlob(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirect3DCommonBlob<S> {
    fn eq(&self, other: &ServedDirect3DCommonBlob<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirect3DCommonBlob<S> {}

impl<S: Serve> Hash for ServedDirect3DCommonBlob<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_common::Blob for ServedDirect3DCommonBlob<S> {
    fn get_buffer_pointer(&self) -> u8 {
        S::direct_3d_common_blob_blob_get_buffer_pointer(&self.0)
    }
    fn get_buffer_size(&self) -> usize {
        S::direct_3d_common_blob_blob_get_buffer_size(&self.0)
    }
}

/// An object of the kind `DestructionNotifier`, as the implementation made it.
pub struct ServedDirect3DCommonDestructionNotifier<S: Serve>(
    pub S::Direct3DCommonDestructionNotifier,
);

impl<S: Serve> Clone for ServedDirect3DCommonDestructionNotifier<S> {
    fn clone(&self) -> ServedDirect3DCommonDestructionNotifier<S> {
        ServedDirect3DCommonDestructionNotifier(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirect3DCommonDestructionNotifier<S> {
    fn eq(&self, other: &ServedDirect3DCommonDestructionNotifier<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirect3DCommonDestructionNotifier<S> {}

impl<S: Serve> Hash for ServedDirect3DCommonDestructionNotifier<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDirect3DCommonDestructionNotifier<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_3d_common_destruction_notifier_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_3d_common_destruction_notifier_destruction_notifier_unregister_destruction_callback(&self.0, callback_id)
    }
}

/// An object of the kind `Adapter`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureAdapter<S: Serve>(
    pub S::DirectXGraphicsInfrastructureAdapter,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureAdapter<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureAdapter<S> {
        ServedDirectXGraphicsInfrastructureAdapter(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureAdapter<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureAdapter<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureAdapter<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureAdapter<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter4
    for ServedDirectXGraphicsInfrastructureAdapter<S>
{
    fn get_desc3(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc3,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_adapter4_get_desc3(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter3
    for ServedDirectXGraphicsInfrastructureAdapter<S>
{
    fn register_hardware_content_protection_teardown_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_adapter_adapter3_register_hardware_content_protection_teardown_status_event(&self.0, h_event)
    }
    fn unregister_hardware_content_protection_teardown_status(&self, dw_cookie: u32) {
        S::direct_x_graphics_infrastructure_adapter_adapter3_unregister_hardware_content_protection_teardown_status(&self.0, dw_cookie)
    }
    fn query_video_memory_info(
        &self,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
    ) -> Result<
        directx_graphics_infrastructure::structures::QueryVideoMemoryInfo,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_adapter3_query_video_memory_info(
            &self.0,
            node_index,
            memory_segment_group,
        )
    }
    fn set_video_memory_reservation(
        &self,
        node_index: u32,
        memory_segment_group: directx_graphics_infrastructure::enumerations::MemorySegmentGroup,
        reservation: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_adapter_adapter3_set_video_memory_reservation(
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
        S::direct_x_graphics_infrastructure_adapter_adapter3_register_video_memory_budget_change_notification_event(&self.0, h_event)
    }
    fn unregister_video_memory_budget_change_notification(&self, dw_cookie: u32) {
        S::direct_x_graphics_infrastructure_adapter_adapter3_unregister_video_memory_budget_change_notification(&self.0, dw_cookie)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter2
    for ServedDirectXGraphicsInfrastructureAdapter<S>
{
    fn get_desc2(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc2,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_adapter2_get_desc2(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter1
    for ServedDirectXGraphicsInfrastructureAdapter<S>
{
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc1,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_adapter1_get_desc1(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Adapter
    for ServedDirectXGraphicsInfrastructureAdapter<S>
{
    fn enum_outputs(
        &self,
        output: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_adapter_enum_outputs(&self.0, output)
    }
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::AdapterDesc,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_adapter_get_desc(&self.0)
    }
    fn check_interface_support(
        &self,
        interface_name: &component_object_model::structures::Guid,
    ) -> Result<i64, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_adapter_adapter_check_interface_support(
            &self.0,
            interface_name,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureAdapter<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_adapter_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_adapter_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_adapter_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_adapter_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Debug`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureDebug<S: Serve>(
    pub S::DirectXGraphicsInfrastructureDebug,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureDebug<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureDebug<S> {
        ServedDirectXGraphicsInfrastructureDebug(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureDebug<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureDebug<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureDebug<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureDebug<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Debug1
    for ServedDirectXGraphicsInfrastructureDebug<S>
{
    fn enable_leak_tracking_for_thread(&self) {
        S::direct_x_graphics_infrastructure_debug_debug1_enable_leak_tracking_for_thread(&self.0)
    }
    fn disable_leak_tracking_for_thread(&self) {
        S::direct_x_graphics_infrastructure_debug_debug1_disable_leak_tracking_for_thread(&self.0)
    }
    fn is_leak_tracking_enabled_for_thread(&self) -> bool {
        S::direct_x_graphics_infrastructure_debug_debug1_is_leak_tracking_enabled_for_thread(
            &self.0,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Debug
    for ServedDirectXGraphicsInfrastructureDebug<S>
{
    fn report_live_objects(
        &self,
        apiid: component_object_model::structures::Guid,
        flags: directx_graphics_infrastructure::enumerations::DebugRloFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_debug_debug_report_live_objects(&self.0, apiid, flags)
    }
}

/// An object of the kind `DecodeSwapChain`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureDecodeSwapChain<S: Serve>(
    pub S::DirectXGraphicsInfrastructureDecodeSwapChain,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureDecodeSwapChain<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureDecodeSwapChain<S> {
        ServedDirectXGraphicsInfrastructureDecodeSwapChain(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureDecodeSwapChain<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureDecodeSwapChain<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureDecodeSwapChain<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureDecodeSwapChain<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::DecodeSwapChain
    for ServedDirectXGraphicsInfrastructureDecodeSwapChain<S>
{
    fn present_buffer(
        &self,
        buffer_to_present: u32,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_present_buffer(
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
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_source_rect(
            &self.0, rect,
        )
    }
    fn set_target_rect(
        &self,
        rect: &component_object_model::structures::Rect,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_target_rect(
            &self.0, rect,
        )
    }
    fn set_dest_size(
        &self,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_dest_size(
            &self.0, width, height,
        )
    }
    fn get_source_rect(
        &self,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_source_rect(
            &self.0,
        )
    }
    fn get_target_rect(
        &self,
    ) -> Result<component_object_model::structures::Rect, component_object_model::structures::HResult>
    {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_target_rect(
            &self.0,
        )
    }
    fn get_dest_size(&self) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_dest_size(
            &self.0,
        )
    }
    fn set_color_space(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_set_color_space(
            &self.0,
            color_space,
        )
    }
    fn get_color_space(
        &self,
    ) -> directx_graphics_infrastructure::enumerations::MultiplaneOverlayYcbcrFlags {
        S::direct_x_graphics_infrastructure_decode_swap_chain_decode_swap_chain_get_color_space(
            &self.0,
        )
    }
}

/// An object of the kind `Device`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureDevice<S: Serve>(
    pub S::DirectXGraphicsInfrastructureDevice,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureDevice<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureDevice<S> {
        ServedDirectXGraphicsInfrastructureDevice(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureDevice<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureDevice<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureDevice<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureDevice<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device4
    for ServedDirectXGraphicsInfrastructureDevice<S>
{
    fn offer_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
        flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device4_offer_resources1(
            &self.0, resources, priority, flags,
        )
    }
    fn reclaim_resources1(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::ReclaimResourceResults>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_device_device4_reclaim_resources1(&self.0, resources)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device3
    for ServedDirectXGraphicsInfrastructureDevice<S>
{
    fn trim(&self) {
        S::direct_x_graphics_infrastructure_device_device3_trim(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device2
    for ServedDirectXGraphicsInfrastructureDevice<S>
{
    fn offer_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
        priority: directx_graphics_infrastructure::enumerations::OfferResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device2_offer_resources(
            &self.0, resources, priority,
        )
    }
    fn reclaim_resources(
        &self,
        resources: &[Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>],
    ) -> Result<Vec<bool>, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device2_reclaim_resources(&self.0, resources)
    }
    fn enqueue_set_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device2_enqueue_set_event(&self.0, h_event)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device1
    for ServedDirectXGraphicsInfrastructureDevice<S>
{
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device1_set_maximum_frame_latency(
            &self.0,
            max_latency,
        )
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device1_get_maximum_frame_latency(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Device
    for ServedDirectXGraphicsInfrastructureDevice<S>
{
    fn get_adapter(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_device_device_get_adapter(&self.0)
    }
    fn create_surface(&self, desc: &directx_graphics_infrastructure::structures::SurfaceDesc, num_surfaces: u32, usage: directx_graphics_infrastructure::enumerations::Usage, shared_resource: Option<&directx_graphics_infrastructure::structures::SharedResource>) -> Result<Vec<Option<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>>, component_object_model::structures::HResult>{
        S::direct_x_graphics_infrastructure_device_device_create_surface(
            &self.0,
            desc,
            num_surfaces,
            usage,
            shared_resource,
        )
    }
    fn query_resource_residency(
        &self,
        resources: &[Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>],
    ) -> Result<
        Vec<directx_graphics_infrastructure::enumerations::Residency>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_device_device_query_resource_residency(
            &self.0, resources,
        )
    }
    fn set_gpu_thread_priority(
        &self,
        priority: i32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device_set_gpu_thread_priority(&self.0, priority)
    }
    fn get_gpu_thread_priority(&self) -> Result<i32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_device_get_gpu_thread_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureDevice<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_device_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_device_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_device_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `DisplayControl`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureDisplayControl<S: Serve>(
    pub S::DirectXGraphicsInfrastructureDisplayControl,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureDisplayControl<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureDisplayControl<S> {
        ServedDirectXGraphicsInfrastructureDisplayControl(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureDisplayControl<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureDisplayControl<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureDisplayControl<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureDisplayControl<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::DisplayControl
    for ServedDirectXGraphicsInfrastructureDisplayControl<S>
{
    fn is_stereo_enabled(&self) -> bool {
        S::direct_x_graphics_infrastructure_display_control_display_control_is_stereo_enabled(
            &self.0,
        )
    }
    fn set_stereo_enabled(&self, enabled: bool) {
        S::direct_x_graphics_infrastructure_display_control_display_control_set_stereo_enabled(
            &self.0, enabled,
        )
    }
}

/// An object of the kind `Factory`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureFactory<S: Serve>(
    pub S::DirectXGraphicsInfrastructureFactory,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureFactory<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureFactory<S> {
        ServedDirectXGraphicsInfrastructureFactory(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureFactory<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureFactory<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureFactory<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureFactory<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory7
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn register_adapters_changed_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory7_register_adapters_changed_event(
            &self.0, h_event,
        )
    }
    fn unregister_adapters_changed_event(
        &self,
        dw_cookie: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory7_unregister_adapters_changed_event(
            &self.0, dw_cookie,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory6
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn enum_adapter_by_gpu_preference(
        &self,
        adapter: u32,
        gpu_preference: directx_graphics_infrastructure::enumerations::GpuPreference,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory6_enum_adapter_by_gpu_preference(
            &self.0,
            adapter,
            gpu_preference,
            riid,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory5
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn check_feature_support(
        &self,
        feature: directx_graphics_infrastructure::enumerations::Feature,
        feature_support_data: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory5_check_feature_support(
            &self.0,
            feature,
            feature_support_data,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory4
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn enum_adapter_by_luid(
        &self,
        adapter_luid: component_object_model::structures::Luid,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory4_enum_adapter_by_luid(
            &self.0,
            adapter_luid,
            riid,
        )
    }
    fn enum_warp_adapter(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory4_enum_warp_adapter(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory3
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn get_creation_flags(
        &self,
    ) -> directx_graphics_infrastructure::enumerations::CreateFactoryFlags {
        S::direct_x_graphics_infrastructure_factory_factory3_get_creation_flags(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory2
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn is_windowed_stereo_enabled(&self) -> bool {
        S::direct_x_graphics_infrastructure_factory_factory2_is_windowed_stereo_enabled(&self.0)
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
        S::direct_x_graphics_infrastructure_factory_factory2_create_swap_chain_for_hwnd(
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
        S::direct_x_graphics_infrastructure_factory_factory2_create_swap_chain_for_core_window(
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
        S::direct_x_graphics_infrastructure_factory_factory2_get_shared_resource_adapter_luid(
            &self.0, h_resource,
        )
    }
    fn register_stereo_status_window(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory2_register_stereo_status_window(
            &self.0,
            window_handle,
            w_msg,
        )
    }
    fn register_stereo_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory2_register_stereo_status_event(
            &self.0, h_event,
        )
    }
    fn unregister_stereo_status(&self, dw_cookie: u32) {
        S::direct_x_graphics_infrastructure_factory_factory2_unregister_stereo_status(
            &self.0, dw_cookie,
        )
    }
    fn register_occlusion_status_window(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        w_msg: u32,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory2_register_occlusion_status_window(
            &self.0,
            window_handle,
            w_msg,
        )
    }
    fn register_occlusion_status_event(
        &self,
        h_event: component_object_model::structures::Handle,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory2_register_occlusion_status_event(
            &self.0, h_event,
        )
    }
    fn unregister_occlusion_status(&self, dw_cookie: u32) {
        S::direct_x_graphics_infrastructure_factory_factory2_unregister_occlusion_status(
            &self.0, dw_cookie,
        )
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
        S::direct_x_graphics_infrastructure_factory_factory2_create_swap_chain_for_composition(
            &self.0,
            device,
            desc,
            restrict_to_output,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory1
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn enum_adapters1(
        &self,
        adapter: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory1_enum_adapters1(&self.0, adapter)
    }
    fn is_current(&self) -> bool {
        S::direct_x_graphics_infrastructure_factory_factory1_is_current(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Factory
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    fn enum_adapters(
        &self,
        adapter: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory_enum_adapters(&self.0, adapter)
    }
    fn make_window_association(
        &self,
        window_handle: component_object_model::structures::Hwnd,
        flags: directx_graphics_infrastructure::enumerations::MwaFlags,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_factory_make_window_association(
            &self.0,
            window_handle,
            flags,
        )
    }
    fn get_window_association(
        &self,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        S::direct_x_graphics_infrastructure_factory_factory_get_window_association(&self.0)
    }
    fn create_swap_chain(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        desc: &directx_graphics_infrastructure::structures::SwapChainDesc,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory_create_swap_chain(&self.0, device, desc)
    }
    fn create_software_adapter(
        &self,
        module: component_object_model::structures::Hmodule,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_factory_create_software_adapter(&self.0, module)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureFactory<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_factory_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_factory_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_factory_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `FactoryMedia`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureFactoryMedia<S: Serve>(
    pub S::DirectXGraphicsInfrastructureFactoryMedia,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureFactoryMedia<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureFactoryMedia<S> {
        ServedDirectXGraphicsInfrastructureFactoryMedia(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureFactoryMedia<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureFactoryMedia<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureFactoryMedia<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureFactoryMedia<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::FactoryMedia
    for ServedDirectXGraphicsInfrastructureFactoryMedia<S>
{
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
        S::direct_x_graphics_infrastructure_factory_media_factory_media_create_swap_chain_for_composition_surface_handle(&self.0, device, h_surface, desc, restrict_to_output)
    }
    fn create_decode_swap_chain_for_composition_surface_handle(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>, h_surface: component_object_model::structures::Handle, desc: &directx_graphics_infrastructure::structures::DecodeSwapChainDesc, yuv_decode_buffers: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource, restrict_to_output: Option<&<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output>) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DecodeSwapChain, component_object_model::structures::HResult>{
        S::direct_x_graphics_infrastructure_factory_media_factory_media_create_decode_swap_chain_for_composition_surface_handle(&self.0, device, h_surface, desc, yuv_decode_buffers, restrict_to_output)
    }
}

/// An object of the kind `InfoQueue`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureInfoQueue<S: Serve>(
    pub S::DirectXGraphicsInfrastructureInfoQueue,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureInfoQueue<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureInfoQueue<S> {
        ServedDirectXGraphicsInfrastructureInfoQueue(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureInfoQueue<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureInfoQueue<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureInfoQueue<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureInfoQueue<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::InfoQueue
    for ServedDirectXGraphicsInfrastructureInfoQueue<S>
{
    fn set_message_count_limit(
        &self,
        producer: component_object_model::structures::Guid,
        message_count_limit: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_set_message_count_limit(
            &self.0,
            producer,
            message_count_limit,
        )
    }
    fn clear_stored_messages(&self, producer: component_object_model::structures::Guid) {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_clear_stored_messages(
            &self.0, producer,
        )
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
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_message(
            &self.0,
            producer,
            message_index,
            message,
        )
    }
    fn get_num_stored_messages_allowed_by_retrieval_filters(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_num_stored_messages_allowed_by_retrieval_filters(&self.0, producer)
    }
    fn get_num_stored_messages(&self, producer: component_object_model::structures::Guid) -> u64 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_num_stored_messages(
            &self.0, producer,
        )
    }
    fn get_num_messages_discarded_by_message_count_limit(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_num_messages_discarded_by_message_count_limit(&self.0, producer)
    }
    fn get_message_count_limit(&self, producer: component_object_model::structures::Guid) -> u64 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_message_count_limit(
            &self.0, producer,
        )
    }
    fn get_num_messages_allowed_by_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_num_messages_allowed_by_storage_filter(&self.0, producer)
    }
    fn get_num_messages_denied_by_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u64 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_num_messages_denied_by_storage_filter(&self.0, producer)
    }
    fn add_storage_filter_entries(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_add_storage_filter_entries(
            &self.0, producer, filter,
        )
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
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_storage_filter(
            &self.0, producer, filter,
        )
    }
    fn clear_storage_filter(&self, producer: component_object_model::structures::Guid) {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_clear_storage_filter(
            &self.0, producer,
        )
    }
    fn push_empty_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_empty_storage_filter(
            &self.0, producer,
        )
    }
    fn push_deny_all_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_deny_all_storage_filter(
            &self.0, producer,
        )
    }
    fn push_copy_of_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_copy_of_storage_filter(
            &self.0, producer,
        )
    }
    fn push_storage_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_storage_filter(
            &self.0, producer, filter,
        )
    }
    fn pop_storage_filter(&self, producer: component_object_model::structures::Guid) {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_pop_storage_filter(
            &self.0, producer,
        )
    }
    fn get_storage_filter_stack_size(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_storage_filter_stack_size(
            &self.0, producer,
        )
    }
    fn add_retrieval_filter_entries(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_add_retrieval_filter_entries(
            &self.0, producer, filter,
        )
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
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_retrieval_filter(
            &self.0, producer, filter,
        )
    }
    fn clear_retrieval_filter(&self, producer: component_object_model::structures::Guid) {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_clear_retrieval_filter(
            &self.0, producer,
        )
    }
    fn push_empty_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_empty_retrieval_filter(
            &self.0, producer,
        )
    }
    fn push_deny_all_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_deny_all_retrieval_filter(
            &self.0, producer,
        )
    }
    fn push_copy_of_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_copy_of_retrieval_filter(
            &self.0, producer,
        )
    }
    fn push_retrieval_filter(
        &self,
        producer: component_object_model::structures::Guid,
        filter: &directx_graphics_infrastructure::structures::InfoQueueFilter,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_push_retrieval_filter(
            &self.0, producer, filter,
        )
    }
    fn pop_retrieval_filter(&self, producer: component_object_model::structures::Guid) {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_pop_retrieval_filter(
            &self.0, producer,
        )
    }
    fn get_retrieval_filter_stack_size(
        &self,
        producer: component_object_model::structures::Guid,
    ) -> u32 {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_retrieval_filter_stack_size(
            &self.0, producer,
        )
    }
    fn add_message(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        id: i32,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_add_message(
            &self.0,
            producer,
            category,
            severity,
            id,
            description,
        )
    }
    fn add_application_message(
        &self,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        description: &std::ffi::CStr,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_add_application_message(
            &self.0,
            severity,
            description,
        )
    }
    fn set_break_on_category(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_set_break_on_category(
            &self.0, producer, category, b_enable,
        )
    }
    fn set_break_on_severity(
        &self,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_set_break_on_severity(
            &self.0, producer, severity, b_enable,
        )
    }
    fn set_break_on_id(
        &self,
        producer: component_object_model::structures::Guid,
        id: i32,
        b_enable: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_set_break_on_id(
            &self.0, producer, id, b_enable,
        )
    }
    fn get_break_on_category(
        &self,
        producer: component_object_model::structures::Guid,
        category: directx_graphics_infrastructure::enumerations::InfoQueueMessageCategory,
    ) -> bool {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_break_on_category(
            &self.0, producer, category,
        )
    }
    fn get_break_on_severity(
        &self,
        producer: component_object_model::structures::Guid,
        severity: directx_graphics_infrastructure::enumerations::InfoQueueMessageSeverity,
    ) -> bool {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_break_on_severity(
            &self.0, producer, severity,
        )
    }
    fn get_break_on_id(&self, producer: component_object_model::structures::Guid, id: i32) -> bool {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_break_on_id(
            &self.0, producer, id,
        )
    }
    fn set_mute_debug_output(
        &self,
        producer: component_object_model::structures::Guid,
        b_mute: bool,
    ) {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_set_mute_debug_output(
            &self.0, producer, b_mute,
        )
    }
    fn get_mute_debug_output(&self, producer: component_object_model::structures::Guid) -> bool {
        S::direct_x_graphics_infrastructure_info_queue_info_queue_get_mute_debug_output(
            &self.0, producer,
        )
    }
}

/// An object of the kind `KeyedMutex`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureKeyedMutex<S: Serve>(
    pub S::DirectXGraphicsInfrastructureKeyedMutex,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureKeyedMutex<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureKeyedMutex<S> {
        ServedDirectXGraphicsInfrastructureKeyedMutex(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureKeyedMutex<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureKeyedMutex<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureKeyedMutex<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureKeyedMutex<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::KeyedMutex
    for ServedDirectXGraphicsInfrastructureKeyedMutex<S>
{
    fn acquire_sync(
        &self,
        key: u64,
        dw_milliseconds: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_keyed_mutex_keyed_mutex_acquire_sync(
            &self.0,
            key,
            dw_milliseconds,
        )
    }
    fn release_sync(&self, key: u64) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_keyed_mutex_keyed_mutex_release_sync(&self.0, key)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject
    for ServedDirectXGraphicsInfrastructureKeyedMutex<S>
{
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_keyed_mutex_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureKeyedMutex<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_keyed_mutex_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_keyed_mutex_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_keyed_mutex_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_keyed_mutex_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Output`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureOutput<S: Serve>(
    pub S::DirectXGraphicsInfrastructureOutput,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureOutput<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureOutput<S> {
        ServedDirectXGraphicsInfrastructureOutput(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureOutput<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureOutput<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureOutput<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureOutput<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output6
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc1,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output6_get_desc1(&self.0)
    }
    fn check_hardware_composition_support(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output6_check_hardware_composition_support(
            &self.0,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output5
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn duplicate_output1(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>, flags: u32, supported_formats: &[directx_graphics_infrastructure::enumerations::Format]) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication, component_object_model::structures::HResult>{
        S::direct_x_graphics_infrastructure_output_output5_duplicate_output1(
            &self.0,
            device,
            flags,
            supported_formats,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output4
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn check_overlay_color_space_support(
        &self,
        format: directx_graphics_infrastructure::enumerations::Format,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output4_check_overlay_color_space_support(
            &self.0,
            format,
            color_space,
            concerned_device,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output3
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn check_overlay_support(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        concerned_device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output3_check_overlay_support(
            &self.0,
            enum_format,
            concerned_device,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output2
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn supports_overlays(&self) -> bool {
        S::direct_x_graphics_infrastructure_output_output2_supports_overlays(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output1
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn get_display_mode_list1(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc1>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output1_get_display_mode_list1(
            &self.0,
            enum_format,
            flags,
        )
    }
    fn find_closest_matching_mode1(
        &self,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc1,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc1,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output1_find_closest_matching_mode1(
            &self.0,
            mode_to_match,
            concerned_device,
        )
    }
    fn get_display_surface_data1(
        &self,
        destination: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output1_get_display_surface_data1(
            &self.0,
            destination,
        )
    }
    fn duplicate_output(&self, device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>) -> Result<<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication, component_object_model::structures::HResult>{
        S::direct_x_graphics_infrastructure_output_output1_duplicate_output(&self.0, device)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Output
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::OutputDesc,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output_get_desc(&self.0)
    }
    fn get_display_mode_list(
        &self,
        enum_format: directx_graphics_infrastructure::enumerations::Format,
        flags: directx_graphics_infrastructure::enumerations::EnumModes,
    ) -> Result<
        Vec<directx_graphics_infrastructure::structures::ModeDesc>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output_get_display_mode_list(
            &self.0,
            enum_format,
            flags,
        )
    }
    fn find_closest_matching_mode(
        &self,
        mode_to_match: &directx_graphics_infrastructure::structures::ModeDesc,
        concerned_device: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<
        directx_graphics_infrastructure::structures::ModeDesc,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output_find_closest_matching_mode(
            &self.0,
            mode_to_match,
            concerned_device,
        )
    }
    fn wait_for_v_blank(&self) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output_wait_for_v_blank(&self.0)
    }
    fn take_ownership(
        &self,
        device: directx_graphics_infrastructure::UnknownRef<'_, Self::Api>,
        exclusive: bool,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output_take_ownership(&self.0, device, exclusive)
    }
    fn release_ownership(&self) {
        S::direct_x_graphics_infrastructure_output_output_release_ownership(&self.0)
    }
    fn get_gamma_control_capabilities(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControlCapabilities,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output_get_gamma_control_capabilities(&self.0)
    }
    fn set_gamma_control(
        &self,
        array: &directx_graphics_infrastructure::structures::GammaControl,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output_set_gamma_control(&self.0, array)
    }
    fn get_gamma_control(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::GammaControl,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output_get_gamma_control(&self.0)
    }
    fn set_display_surface(
        &self,
        scanout_surface: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output_set_display_surface(
            &self.0,
            scanout_surface,
        )
    }
    fn get_display_surface_data(
        &self,
        destination: &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_output_get_display_surface_data(
            &self.0,
            destination,
        )
    }
    fn get_frame_statistics(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_output_get_frame_statistics(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureOutput<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_output_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `OutputDuplication`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureOutputDuplication<S: Serve>(
    pub S::DirectXGraphicsInfrastructureOutputDuplication,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureOutputDuplication<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureOutputDuplication<S> {
        ServedDirectXGraphicsInfrastructureOutputDuplication(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureOutputDuplication<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureOutputDuplication<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureOutputDuplication<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureOutputDuplication<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::OutputDuplication
    for ServedDirectXGraphicsInfrastructureOutputDuplication<S>
{
    fn get_desc(&self) -> directx_graphics_infrastructure::structures::OutduplDesc {
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_get_desc(&self.0)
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
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_acquire_next_frame(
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
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_get_frame_dirty_rects(&self.0, dirty_rects_buffer)
    }
    fn get_frame_move_rects(
        &self,
        move_rect_buffer: component_object_model::structures::HeldBytesMut<
            '_,
            impl wcontainers_volatile_bytes::VolatileBytesMut,
        >,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_get_frame_move_rects(&self.0, move_rect_buffer)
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
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_get_frame_pointer_shape(&self.0, pointer_shape_buffer)
    }
    fn map_desktop_surface(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_map_desktop_surface(&self.0)
    }
    fn un_map_desktop_surface(&self) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_un_map_desktop_surface(&self.0)
    }
    fn release_frame(&self) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_duplication_output_duplication_release_frame(
            &self.0,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureOutputDuplication<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_duplication_object_set_private_data(
            &self.0, name, data,
        )
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_output_duplication_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_output_duplication_object_get_private_data(
            &self.0, name, data,
        )
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_output_duplication_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Resource`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureResource<S: Serve>(
    pub S::DirectXGraphicsInfrastructureResource,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureResource<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureResource<S> {
        ServedDirectXGraphicsInfrastructureResource(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureResource<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureResource<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureResource<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureResource<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource1
    for ServedDirectXGraphicsInfrastructureResource<S>
{
    fn create_subresource_surface(
        &self,
        index: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_resource_resource1_create_subresource_surface(
            &self.0, index,
        )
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
        S::direct_x_graphics_infrastructure_resource_resource1_create_shared_handle(
            &self.0, attributes, dw_access, lp_name,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::Resource
    for ServedDirectXGraphicsInfrastructureResource<S>
{
    fn get_shared_handle(
        &self,
    ) -> Result<
        component_object_model::structures::Handle,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_resource_resource_get_shared_handle(&self.0)
    }
    fn get_usage(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::Usage,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_resource_resource_get_usage(&self.0)
    }
    fn set_eviction_priority(
        &self,
        eviction_priority: directx_graphics_infrastructure::enumerations::ResourcePriority,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_resource_resource_set_eviction_priority(
            &self.0,
            eviction_priority,
        )
    }
    fn get_eviction_priority(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ResourcePriority,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_resource_resource_get_eviction_priority(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject
    for ServedDirectXGraphicsInfrastructureResource<S>
{
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_resource_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureResource<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_resource_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_resource_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_resource_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_resource_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `Surface`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureSurface<S: Serve>(
    pub S::DirectXGraphicsInfrastructureSurface,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureSurface<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureSurface<S> {
        ServedDirectXGraphicsInfrastructureSurface(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureSurface<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureSurface<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureSurface<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureSurface<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface2
    for ServedDirectXGraphicsInfrastructureSurface<S>
{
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
        S::direct_x_graphics_infrastructure_surface_surface2_get_resource(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface1
    for ServedDirectXGraphicsInfrastructureSurface<S>
{
    fn get_dc(
        &self,
        discard: bool,
    ) -> Result<component_object_model::structures::Hdc, component_object_model::structures::HResult>
    {
        S::direct_x_graphics_infrastructure_surface_surface1_get_dc(&self.0, discard)
    }
    fn release_dc(
        &self,
        dirty_rect: Option<&component_object_model::structures::Rect>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_surface_surface1_release_dc(&self.0, dirty_rect)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Surface
    for ServedDirectXGraphicsInfrastructureSurface<S>
{
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SurfaceDesc,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_surface_surface_get_desc(&self.0)
    }
    fn map(
        &self,
        map_flags: directx_graphics_infrastructure::enumerations::MapFlags,
    ) -> Result<
        directx_graphics_infrastructure::structures::MappedRect,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_surface_surface_map(&self.0, map_flags)
    }
    fn unmap(&self) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_surface_surface_unmap(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject
    for ServedDirectXGraphicsInfrastructureSurface<S>
{
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_surface_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureSurface<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_surface_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_surface_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_surface_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_surface_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `SwapChain`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureSwapChain<S: Serve>(
    pub S::DirectXGraphicsInfrastructureSwapChain,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureSwapChain<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureSwapChain<S> {
        ServedDirectXGraphicsInfrastructureSwapChain(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureSwapChain<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureSwapChain<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureSwapChain<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureSwapChain<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain4
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    fn set_hdr_meta_data(
        &self,
        type_: directx_graphics_infrastructure::enumerations::HdrMetadataType,
        meta_data: Option<&[u8]>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain4_set_hdr_meta_data(
            &self.0, type_, meta_data,
        )
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain3
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    fn get_current_back_buffer_index(&self) -> u32 {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain3_get_current_back_buffer_index(
            &self.0,
        )
    }
    fn check_color_space_support(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain3_check_color_space_support(
            &self.0,
            color_space,
        )
    }
    fn set_color_space1(
        &self,
        color_space: directx_graphics_infrastructure::enumerations::ColorSpaceType,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain3_set_color_space1(
            &self.0,
            color_space,
        )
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
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain3_resize_buffers1(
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

impl<S: Serve> directx_graphics_infrastructure::SwapChain2
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    fn set_source_size(
        &self,
        width: u32,
        height: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_set_source_size(
            &self.0, width, height,
        )
    }
    fn get_source_size(&self) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_source_size(&self.0)
    }
    fn set_maximum_frame_latency(
        &self,
        max_latency: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_set_maximum_frame_latency(
            &self.0,
            max_latency,
        )
    }
    fn get_maximum_frame_latency(
        &self,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_maximum_frame_latency(
            &self.0,
        )
    }
    fn get_frame_latency_waitable_object(&self) -> component_object_model::structures::Handle {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_frame_latency_waitable_object(
            &self.0,
        )
    }
    fn set_matrix_transform(
        &self,
        matrix: &directx_graphics_infrastructure::structures::Matrix3x2F,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_set_matrix_transform(
            &self.0, matrix,
        )
    }
    fn get_matrix_transform(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::Matrix3x2F,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain2_get_matrix_transform(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain1
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    fn get_desc1(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc1,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_desc1(&self.0)
    }
    fn get_fullscreen_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainFullscreenDesc,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_fullscreen_desc(&self.0)
    }
    fn get_hwnd(
        &self,
    ) -> Result<component_object_model::structures::Hwnd, component_object_model::structures::HResult>
    {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_hwnd(&self.0)
    }
    fn get_core_window(
        &self,
        refiid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_core_window(&self.0, refiid)
    }
    fn present1(
        &self,
        sync_interval: u32,
        present_flags: directx_graphics_infrastructure::enumerations::Present,
        present_parameters: &directx_graphics_infrastructure::structures::PresentParameters,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_present1(
            &self.0,
            sync_interval,
            present_flags,
            present_parameters,
        )
    }
    fn is_temporary_mono_supported(&self) -> bool {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_is_temporary_mono_supported(
            &self.0,
        )
    }
    fn get_restrict_to_output(
        &self,
    ) -> Result<
        Option<
            <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_restrict_to_output(&self.0)
    }
    fn set_background_color(
        &self,
        color: &directx_graphics_infrastructure::structures::Rgba,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_set_background_color(
            &self.0, color,
        )
    }
    fn get_background_color(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::Rgba,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_background_color(&self.0)
    }
    fn set_rotation(
        &self,
        rotation: directx_graphics_infrastructure::enumerations::ModeRotation,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_set_rotation(&self.0, rotation)
    }
    fn get_rotation(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::enumerations::ModeRotation,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain1_get_rotation(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChain
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    fn present(
        &self,
        sync_interval: u32,
        flags: directx_graphics_infrastructure::enumerations::Present,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_present(
            &self.0,
            sync_interval,
            flags,
        )
    }
    fn get_buffer(
        &self,
        buffer: u32,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Buffer,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_get_buffer(&self.0, buffer)
    }
    fn set_fullscreen_state(
        &self,
        fullscreen: bool,
        target: Option<
            &<Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        >,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_set_fullscreen_state(
            &self.0, fullscreen, target,
        )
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
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_get_fullscreen_state(&self.0)
    }
    fn get_desc(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::SwapChainDesc,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_get_desc(&self.0)
    }
    fn resize_buffers(
        &self,
        buffer_count: u32,
        width: u32,
        height: u32,
        new_format: directx_graphics_infrastructure::enumerations::Format,
        swap_chain_flags: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_resize_buffers(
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
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_resize_target(
            &self.0,
            new_target_parameters,
        )
    }
    fn get_containing_output(
        &self,
    ) -> Result<
        <Self::Api as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_get_containing_output(&self.0)
    }
    fn get_frame_statistics(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatistics,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_get_frame_statistics(&self.0)
    }
    fn get_last_present_count(&self) -> Result<u32, component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_swap_chain_get_last_present_count(&self.0)
    }
}

impl<S: Serve> directx_graphics_infrastructure::DeviceSubObject
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    fn get_device(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_device_sub_object_get_device(&self.0, riid)
    }
}

impl<S: Serve> directx_graphics_infrastructure::Object
    for ServedDirectXGraphicsInfrastructureSwapChain<S>
{
    type Api = Served<S>;

    fn set_private_data(
        &self,
        name: &component_object_model::structures::Guid,
        data: &[u8],
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_object_set_private_data(&self.0, name, data)
    }
    fn set_private_data_interface(
        &self,
        name: &component_object_model::structures::Guid,
        unknown: Option<directx_graphics_infrastructure::UnknownRef<'_, Self::Api>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_object_set_private_data_interface(
            &self.0, name, unknown,
        )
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
        S::direct_x_graphics_infrastructure_swap_chain_object_get_private_data(&self.0, name, data)
    }
    fn get_parent(
        &self,
        riid: &component_object_model::structures::Guid,
    ) -> Result<
        directx_graphics_infrastructure::UnknownObject<Self::Api>,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_object_get_parent(&self.0, riid)
    }
}

/// An object of the kind `SwapChainMedia`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureSwapChainMedia<S: Serve>(
    pub S::DirectXGraphicsInfrastructureSwapChainMedia,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureSwapChainMedia<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureSwapChainMedia<S> {
        ServedDirectXGraphicsInfrastructureSwapChainMedia(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureSwapChainMedia<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureSwapChainMedia<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureSwapChainMedia<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureSwapChainMedia<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::SwapChainMedia
    for ServedDirectXGraphicsInfrastructureSwapChainMedia<S>
{
    fn get_frame_statistics_media(
        &self,
    ) -> Result<
        directx_graphics_infrastructure::structures::FrameStatisticsMedia,
        component_object_model::structures::HResult,
    > {
        S::direct_x_graphics_infrastructure_swap_chain_media_swap_chain_media_get_frame_statistics_media(&self.0)
    }
    fn set_present_duration(
        &self,
        duration: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_media_swap_chain_media_set_present_duration(
            &self.0, duration,
        )
    }
    fn check_present_duration_support(
        &self,
        desired_present_duration: u32,
    ) -> Result<(u32, u32), component_object_model::structures::HResult> {
        S::direct_x_graphics_infrastructure_swap_chain_media_swap_chain_media_check_present_duration_support(&self.0, desired_present_duration)
    }
}

/// An object of the kind `GraphicsAnalysis`, as the implementation made it.
pub struct ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S: Serve>(
    pub S::DirectXGraphicsInfrastructureGraphicsAnalysis,
);

impl<S: Serve> Clone for ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S> {
    fn clone(&self) -> ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S> {
        ServedDirectXGraphicsInfrastructureGraphicsAnalysis(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S> {
    fn eq(&self, other: &ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S> {}

impl<S: Serve> Hash for ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> directx_graphics_infrastructure::GraphicsAnalysis
    for ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S>
{
    fn begin_capture(&self) {
        S::direct_x_graphics_infrastructure_graphics_analysis_graphics_analysis_begin_capture(
            &self.0,
        )
    }
    fn end_capture(&self) {
        S::direct_x_graphics_infrastructure_graphics_analysis_graphics_analysis_end_capture(&self.0)
    }
}

impl<S: Serve> direct3d_11::Direct3D11 for Served<S> {
    type AuthenticatedChannel = ServedAuthenticatedChannel<S>;
    type BlendState = ServedBlendState<S>;
    type Buffer = ServedBuffer<S>;
    type ClassInstance = ServedClassInstance<S>;
    type ClassLinkage = ServedClassLinkage<S>;
    type CommandList = ServedCommandList<S>;
    type ComputeShader = ServedComputeShader<S>;
    type Counter = ServedCounter<S>;
    type CryptoSession = ServedCryptoSession<S>;
    type Debug = ServedDebug<S>;
    type DepthStencilState = ServedDepthStencilState<S>;
    type DepthStencilView = ServedDepthStencilView<S>;
    type Device = ServedDevice<S>;
    type DeviceContext = ServedDeviceContext<S>;
    type DomainShader = ServedDomainShader<S>;
    type Fence = ServedFence<S>;
    type GeometryShader = ServedGeometryShader<S>;
    type HullShader = ServedHullShader<S>;
    type InfoQueue = ServedInfoQueue<S>;
    type InputLayout = ServedInputLayout<S>;
    type Multithread = ServedMultithread<S>;
    type PixelShader = ServedPixelShader<S>;
    type Predicate = ServedPredicate<S>;
    type Query = ServedQuery<S>;
    type RasterizerState = ServedRasterizerState<S>;
    type RefDefaultTrackingOptions = ServedRefDefaultTrackingOptions<S>;
    type RefTrackingOptions = ServedRefTrackingOptions<S>;
    type RenderTargetView = ServedRenderTargetView<S>;
    type SamplerState = ServedSamplerState<S>;
    type ShaderResourceView = ServedShaderResourceView<S>;
    type ShaderTrace = ServedShaderTrace<S>;
    type ShaderTraceFactory = ServedShaderTraceFactory<S>;
    type SwitchToRef = ServedSwitchToRef<S>;
    type Texture1D = ServedTexture1D<S>;
    type Texture2D = ServedTexture2D<S>;
    type Texture3D = ServedTexture3D<S>;
    type TracingDevice = ServedTracingDevice<S>;
    type UnorderedAccessView = ServedUnorderedAccessView<S>;
    type VertexShader = ServedVertexShader<S>;
    type VideoContext = ServedVideoContext<S>;
    type VideoDecoder = ServedVideoDecoder<S>;
    type VideoDecoderOutputView = ServedVideoDecoderOutputView<S>;
    type VideoDevice = ServedVideoDevice<S>;
    type VideoProcessor = ServedVideoProcessor<S>;
    type VideoProcessorEnumerator = ServedVideoProcessorEnumerator<S>;
    type VideoProcessorInputView = ServedVideoProcessorInputView<S>;
    type VideoProcessorOutputView = ServedVideoProcessorOutputView<S>;
    type DeviceContextState = ServedDeviceContextState<S>;
    type UserDefinedAnnotation = ServedUserDefinedAnnotation<S>;
    type Mapped = S::Mapped;

    fn create_device(
        &self,
        adapter: Option<
            &<Self as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        >,
        driver_type: direct3d_common::enumerations::DriverType,
        software: component_object_model::structures::Hmodule,
        flags: direct3d_11::enumerations::CreateDeviceFlag,
        feature_levels: &[direct3d_common::enumerations::FeatureLevel],
        sdk_version: u32,
    ) -> Result<
        (
            <Self as direct3d_11::Direct3D11>::Device,
            direct3d_common::enumerations::FeatureLevel,
            <Self as direct3d_11::Direct3D11>::DeviceContext,
        ),
        component_object_model::structures::HResult,
    > {
        S::direct_3d11_create_device(
            &self.0,
            adapter,
            driver_type,
            software,
            flags,
            feature_levels,
            sdk_version,
        )
    }
    fn create_device_and_swap_chain(
        &self,
        adapter: Option<
            &<Self as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter,
        >,
        driver_type: direct3d_common::enumerations::DriverType,
        software: component_object_model::structures::Hmodule,
        flags: direct3d_11::enumerations::CreateDeviceFlag,
        feature_levels: &[direct3d_common::enumerations::FeatureLevel],
        sdk_version: u32,
        swap_chain_desc: Option<&directx_graphics_infrastructure::structures::SwapChainDesc>,
    ) -> Result<
        (
            <Self as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain,
            <Self as direct3d_11::Direct3D11>::Device,
            direct3d_common::enumerations::FeatureLevel,
            <Self as direct3d_11::Direct3D11>::DeviceContext,
        ),
        component_object_model::structures::HResult,
    > {
        S::direct_3d11_create_device_and_swap_chain(
            &self.0,
            adapter,
            driver_type,
            software,
            flags,
            feature_levels,
            sdk_version,
            swap_chain_desc,
        )
    }
}

impl<S: Serve> direct3d_common::Direct3DCommon for Served<S> {
    type Blob = ServedDirect3DCommonBlob<S>;
    type DestructionNotifier = ServedDirect3DCommonDestructionNotifier<S>;
}

impl<S: Serve> directx_graphics_infrastructure::DirectXGraphicsInfrastructure for Served<S> {
    type Adapter = ServedDirectXGraphicsInfrastructureAdapter<S>;
    type Debug = ServedDirectXGraphicsInfrastructureDebug<S>;
    type DecodeSwapChain = ServedDirectXGraphicsInfrastructureDecodeSwapChain<S>;
    type Device = ServedDirectXGraphicsInfrastructureDevice<S>;
    type DisplayControl = ServedDirectXGraphicsInfrastructureDisplayControl<S>;
    type Factory = ServedDirectXGraphicsInfrastructureFactory<S>;
    type FactoryMedia = ServedDirectXGraphicsInfrastructureFactoryMedia<S>;
    type InfoQueue = ServedDirectXGraphicsInfrastructureInfoQueue<S>;
    type KeyedMutex = ServedDirectXGraphicsInfrastructureKeyedMutex<S>;
    type Output = ServedDirectXGraphicsInfrastructureOutput<S>;
    type OutputDuplication = ServedDirectXGraphicsInfrastructureOutputDuplication<S>;
    type Resource = ServedDirectXGraphicsInfrastructureResource<S>;
    type Surface = ServedDirectXGraphicsInfrastructureSurface<S>;
    type SwapChain = ServedDirectXGraphicsInfrastructureSwapChain<S>;
    type SwapChainMedia = ServedDirectXGraphicsInfrastructureSwapChainMedia<S>;
    type GraphicsAnalysis = ServedDirectXGraphicsInfrastructureGraphicsAnalysis<S>;
    type Buffer = ServedTexture2D<S>;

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
