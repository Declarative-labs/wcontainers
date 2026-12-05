//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The served form of direct3d-12's traits: an implementation implements `Serve`, a type per object kind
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
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_direct3d_common as direct3d_common;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

use core::hash::{Hash, Hasher};

use wcontainers_component_object_model::constants::E_NOTIMPL;

/// The API value of an implementation `S`: every trait of the API, each method calling `S`'s function for it.
pub struct Served<S>(pub S);

/// What an implementation serves: a type per object kind, a function per method it serves (each one left out
/// refuses).
pub trait Serve: Sized + Send + Sync + 'static {
    /// The implementation's object of the kind `CommandAllocator` (`core::convert::Infallible` if it makes
    /// none).
    type CommandAllocator: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `CommandQueue` (`core::convert::Infallible` if it makes
    /// none).
    type CommandQueue: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `DescriptorHeap` (`core::convert::Infallible` if it makes
    /// none).
    type DescriptorHeap: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `Device` (`core::convert::Infallible` if it makes
    /// none).
    type Device: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `Fence` (`core::convert::Infallible` if it makes
    /// none).
    type Fence: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `GraphicsCommandList` (`core::convert::Infallible` if it makes
    /// none).
    type GraphicsCommandList: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `PipelineState` (`core::convert::Infallible` if it makes
    /// none).
    type PipelineState: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `QueryHeap` (`core::convert::Infallible` if it makes
    /// none).
    type QueryHeap: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `Resource` (`core::convert::Infallible` if it makes
    /// none).
    type Resource: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `RootSignature` (`core::convert::Infallible` if it makes
    /// none).
    type RootSignature: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `Blob` (`core::convert::Infallible` if it makes
    /// none).
    type Direct3DCommonBlob: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `DestructionNotifier` (`core::convert::Infallible` if it makes
    /// none).
    type Direct3DCommonDestructionNotifier: Clone + Eq + Hash + Send + Sync + 'static;
    /// Memory a Map of `direct3d-12` lends until its Unmap.
    type Mapped: wcontainers_volatile_bytes::VolatileBytesMut + Send + Sync + 'static;

    /// `ID3D12CommandAllocator::Reset`: left out, it refuses.
    fn command_allocator_command_allocator_reset(
        object: &Self::CommandAllocator,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D12CommandQueue::ExecuteCommandLists`: left out, it refuses.
    fn command_queue_command_queue_execute_command_lists(
        object: &Self::CommandQueue,
        command_lists: &[Option<direct3d_12::CommandListRef<'_, Served<Self>>>],
    ) {
    }
    /// `ID3D12CommandQueue::Signal`: left out, it refuses.
    fn command_queue_command_queue_signal(
        object: &Self::CommandQueue,
        fence: &ServedFence<Self>,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D12DescriptorHeap::GetDesc`: left out, it refuses.
    fn descriptor_heap_descriptor_heap_get_desc(
        object: &Self::DescriptorHeap,
    ) -> direct3d_12::structures::DescriptorHeapDesc {
        direct3d_12::structures::DescriptorHeapDesc {
            type_: Default::default(),
            num_descriptors: Default::default(),
            flags: Default::default(),
            node_mask: Default::default(),
        }
    }
    /// `ID3D12Device::CreateCommandQueue`: left out, it refuses.
    fn device_device_create_command_queue(
        object: &Self::Device,
        desc: &direct3d_12::structures::CommandQueueDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateCommandAllocator`: left out, it refuses.
    fn device_device_create_command_allocator(
        object: &Self::Device,
        type_: direct3d_12::enumerations::CommandListType,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateGraphicsPipelineState`: left out, it refuses.
    fn device_device_create_graphics_pipeline_state(
        object: &Self::Device,
        desc: &direct3d_12::structures::GraphicsPipelineStateDesc<'_, Served<Self>>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateComputePipelineState`: left out, it refuses.
    fn device_device_create_compute_pipeline_state(
        object: &Self::Device,
        desc: &direct3d_12::structures::ComputePipelineStateDesc<'_, Served<Self>>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateCommandList`: left out, it refuses.
    fn device_device_create_command_list(
        object: &Self::Device,
        node_mask: u32,
        type_: direct3d_12::enumerations::CommandListType,
        command_allocator: &ServedCommandAllocator<Self>,
        initial_state: Option<&ServedPipelineState<Self>>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateDescriptorHeap`: left out, it refuses.
    fn device_device_create_descriptor_heap(
        object: &Self::Device,
        descriptor_heap_desc: &direct3d_12::structures::DescriptorHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateRootSignature`: left out, it refuses.
    fn device_device_create_root_signature(
        object: &Self::Device,
        node_mask: u32,
        blob_with_root_signature: &[u8],
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateShaderResourceView`: left out, it refuses.
    fn device_device_create_shader_resource_view(
        object: &Self::Device,
        resource: Option<&ServedResource<Self>>,
        desc: Option<&direct3d_12::structures::ShaderResourceViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Served<Self>>,
    ) {
    }
    /// `ID3D12Device::CreateRenderTargetView`: left out, it refuses.
    fn device_device_create_render_target_view(
        object: &Self::Device,
        resource: Option<&ServedResource<Self>>,
        desc: Option<&direct3d_12::structures::RenderTargetViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Served<Self>>,
    ) {
    }
    /// `ID3D12Device::CreateCommittedResource`: left out, it refuses.
    fn device_device_create_committed_resource(
        object: &Self::Device,
        heap_properties: &direct3d_12::structures::HeapProperties,
        heap_flags: direct3d_12::enumerations::HeapFlags,
        desc: &direct3d_12::structures::ResourceDesc,
        initial_resource_state: direct3d_12::enumerations::ResourceStates,
        optimized_clear_value: Option<&direct3d_12::structures::ClearValue>,
        riid_resource: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::CreateFence`: left out, it refuses.
    fn device_device_create_fence(
        object: &Self::Device,
        initial_value: u64,
        flags: direct3d_12::enumerations::FenceFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Device::GetCopyableFootprints`: left out, it refuses.
    fn device_device_get_copyable_footprints(
        object: &Self::Device,
        resource_desc: &direct3d_12::structures::ResourceDesc,
        first_subresource: u32,
        num_subresources: u32,
        base_offset: u64,
    ) -> (
        Vec<direct3d_12::structures::PlacedSubresourceFootprint>,
        Vec<u32>,
        Vec<u64>,
        u64,
    ) {
        (Vec::new(), Vec::new(), Vec::new(), Default::default())
    }
    /// `ID3D12Device::CreateQueryHeap`: left out, it refuses.
    fn device_device_create_query_heap(
        object: &Self::Device,
        desc: &direct3d_12::structures::QueryHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Fence::GetCompletedValue`: left out, it refuses.
    fn fence_fence_get_completed_value(object: &Self::Fence) -> u64 {
        Default::default()
    }
    /// `ID3D12Fence::SetEventOnCompletion`: left out, it refuses.
    fn fence_fence_set_event_on_completion(
        object: &Self::Fence,
        value: u64,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D12GraphicsCommandList::Close`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_close(
        object: &Self::GraphicsCommandList,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D12GraphicsCommandList::Reset`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_reset(
        object: &Self::GraphicsCommandList,
        allocator: &ServedCommandAllocator<Self>,
        initial_state: Option<&ServedPipelineState<Self>>,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D12GraphicsCommandList::DrawInstanced`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_draw_instanced(
        object: &Self::GraphicsCommandList,
        vertex_count_per_instance: u32,
        instance_count: u32,
        start_vertex_location: u32,
        start_instance_location: u32,
    ) {
    }
    /// `ID3D12GraphicsCommandList::DrawIndexedInstanced`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_draw_indexed_instanced(
        object: &Self::GraphicsCommandList,
        index_count_per_instance: u32,
        instance_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
        start_instance_location: u32,
    ) {
    }
    /// `ID3D12GraphicsCommandList::Dispatch`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_dispatch(
        object: &Self::GraphicsCommandList,
        thread_group_count_x: u32,
        thread_group_count_y: u32,
        thread_group_count_z: u32,
    ) {
    }
    /// `ID3D12GraphicsCommandList::CopyBufferRegion`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_copy_buffer_region(
        object: &Self::GraphicsCommandList,
        dst_buffer: &ServedResource<Self>,
        dst_offset: u64,
        src_buffer: &ServedResource<Self>,
        src_offset: u64,
        num_bytes: u64,
    ) {
    }
    /// `ID3D12GraphicsCommandList::CopyTextureRegion`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_copy_texture_region(
        object: &Self::GraphicsCommandList,
        dst: &direct3d_12::structures::TextureCopyLocation<'_, Served<Self>>,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src: &direct3d_12::structures::TextureCopyLocation<'_, Served<Self>>,
        src_box: Option<&direct3d_12::structures::Box>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::IASetPrimitiveTopology`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_ia_set_primitive_topology(
        object: &Self::GraphicsCommandList,
        primitive_topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetPipelineState`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_pipeline_state(
        object: &Self::GraphicsCommandList,
        pipeline_state: &ServedPipelineState<Self>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::ResourceBarrier`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_resource_barrier(
        object: &Self::GraphicsCommandList,
        barriers: &[direct3d_12::structures::ResourceBarrier<'_, Served<Self>>],
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetDescriptorHeaps`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_descriptor_heaps(
        object: &Self::GraphicsCommandList,
        descriptor_heaps: &[Option<&ServedDescriptorHeap<Self>>],
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetComputeRootSignature`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_compute_root_signature(
        object: &Self::GraphicsCommandList,
        root_signature: Option<&ServedRootSignature<Self>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetGraphicsRootSignature`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_graphics_root_signature(
        object: &Self::GraphicsCommandList,
        root_signature: Option<&ServedRootSignature<Self>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_graphics_root_descriptor_table(
        object: &Self::GraphicsCommandList,
        root_parameter_index: u32,
        base_descriptor: direct3d_12::Descriptor<'_, Served<Self>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetComputeRootConstantBufferView`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_compute_root_constant_buffer_view(
        object: &Self::GraphicsCommandList,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Served<Self>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_graphics_root_constant_buffer_view(
        object: &Self::GraphicsCommandList,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Served<Self>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_set_compute_root_unordered_access_view(
        object: &Self::GraphicsCommandList,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Served<Self>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::IASetIndexBuffer`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_ia_set_index_buffer(
        object: &Self::GraphicsCommandList,
        view: Option<
            &direct3d_12::structures::IndexBufferView<direct3d_12::GpuAddress<'_, Served<Self>>>,
        >,
    ) {
    }
    /// `ID3D12GraphicsCommandList::IASetVertexBuffers`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_ia_set_vertex_buffers(
        object: &Self::GraphicsCommandList,
        start_slot: u32,
        views: &[direct3d_12::structures::VertexBufferView<
            direct3d_12::GpuAddress<'_, Served<Self>>,
        >],
    ) {
    }
    /// `ID3D12GraphicsCommandList::SOSetTargets`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_so_set_targets(
        object: &Self::GraphicsCommandList,
        start_slot: u32,
        views: &[direct3d_12::structures::StreamOutputBufferView<
            Option<direct3d_12::GpuAddress<'_, Served<Self>>>,
        >],
    ) {
    }
    /// `ID3D12GraphicsCommandList::OMSetRenderTargets`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_om_set_render_targets(
        object: &Self::GraphicsCommandList,
        render_target_descriptors: &[direct3d_12::Descriptor<'_, Served<Self>>],
        depth_stencil_descriptor: Option<direct3d_12::Descriptor<'_, Served<Self>>>,
    ) {
    }
    /// `ID3D12GraphicsCommandList::ClearRenderTargetView`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_clear_render_target_view(
        object: &Self::GraphicsCommandList,
        render_target_view: direct3d_12::Descriptor<'_, Served<Self>>,
        color_rgba: &[f32; direct3d_12::constants::GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW_COLOR_RGBA_LENGTH],
        rects: &[component_object_model::structures::Rect],
    ) {
    }
    /// `ID3D12GraphicsCommandList::BeginQuery`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_begin_query(
        object: &Self::GraphicsCommandList,
        query_heap: &ServedQueryHeap<Self>,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
    }
    /// `ID3D12GraphicsCommandList::EndQuery`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_end_query(
        object: &Self::GraphicsCommandList,
        query_heap: &ServedQueryHeap<Self>,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
    }
    /// `ID3D12GraphicsCommandList::ResolveQueryData`: left out, it refuses.
    fn graphics_command_list_graphics_command_list_resolve_query_data(
        object: &Self::GraphicsCommandList,
        query_heap: &ServedQueryHeap<Self>,
        type_: direct3d_12::enumerations::QueryType,
        start_index: u32,
        num_queries: u32,
        destination_buffer: &ServedResource<Self>,
        aligned_destination_buffer_offset: u64,
    ) {
    }
    /// `ID3D12Resource::Map`: left out, it refuses.
    fn resource_resource_map(
        object: &Self::Resource,
        subresource: u32,
        read_range: Option<&direct3d_12::structures::Range>,
    ) -> Result<Self::Mapped, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3D12Resource::Unmap`: left out, it refuses.
    fn resource_resource_unmap(
        object: &Self::Resource,
        subresource: u32,
        written_range: Option<&direct3d_12::structures::Range>,
    ) {
    }
    /// `ID3D12Resource::GetDesc`: left out, it refuses.
    fn resource_resource_get_desc(
        object: &Self::Resource,
    ) -> direct3d_12::structures::ResourceDesc {
        direct3d_12::structures::ResourceDesc {
            dimension: Default::default(),
            alignment: Default::default(),
            width: Default::default(),
            height: Default::default(),
            depth_or_array_size: Default::default(),
            mip_levels: Default::default(),
            format: Default::default(),
            sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                count: Default::default(),
                quality: Default::default(),
            },
            layout: Default::default(),
            flags: Default::default(),
        }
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
        data: &mut impl wcontainers_volatile_bytes::VolatileBytesMut,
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
    /// `D3D12CreateDevice`: left out, it refuses.
    fn direct_3d12_create_device(
        &self,
        adapter: Option<direct3d_12::UnknownRef<'_, Served<Self>>>,
        minimum_feature_level: direct3d_common::enumerations::FeatureLevel,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Served<Self>>, component_object_model::structures::HResult>
    {
        Err(E_NOTIMPL)
    }
}

/// An object of the kind `CommandAllocator`, as the implementation made it.
pub struct ServedCommandAllocator<S: Serve>(pub S::CommandAllocator);

impl<S: Serve> Clone for ServedCommandAllocator<S> {
    fn clone(&self) -> ServedCommandAllocator<S> {
        ServedCommandAllocator(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedCommandAllocator<S> {
    fn eq(&self, other: &ServedCommandAllocator<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedCommandAllocator<S> {}

impl<S: Serve> Hash for ServedCommandAllocator<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::CommandAllocator for ServedCommandAllocator<S> {
    fn reset(&self) -> Result<(), component_object_model::structures::HResult> {
        S::command_allocator_command_allocator_reset(&self.0)
    }
}

impl<S: Serve> direct3d_12::Pageable for ServedCommandAllocator<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedCommandAllocator<S> {}

impl<S: Serve> direct3d_12::Object for ServedCommandAllocator<S> {
    type Api = Served<S>;
}

/// An object of the kind `CommandQueue`, as the implementation made it.
pub struct ServedCommandQueue<S: Serve>(pub S::CommandQueue);

impl<S: Serve> Clone for ServedCommandQueue<S> {
    fn clone(&self) -> ServedCommandQueue<S> {
        ServedCommandQueue(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedCommandQueue<S> {
    fn eq(&self, other: &ServedCommandQueue<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedCommandQueue<S> {}

impl<S: Serve> Hash for ServedCommandQueue<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::CommandQueue for ServedCommandQueue<S> {
    fn execute_command_lists(
        &self,
        command_lists: &[Option<direct3d_12::CommandListRef<'_, Self::Api>>],
    ) {
        S::command_queue_command_queue_execute_command_lists(&self.0, command_lists)
    }
    fn signal(
        &self,
        fence: &<Self::Api as direct3d_12::Direct3D12>::Fence,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::command_queue_command_queue_signal(&self.0, fence, value)
    }
}

impl<S: Serve> direct3d_12::Pageable for ServedCommandQueue<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedCommandQueue<S> {}

impl<S: Serve> direct3d_12::Object for ServedCommandQueue<S> {
    type Api = Served<S>;
}

/// An object of the kind `DescriptorHeap`, as the implementation made it.
pub struct ServedDescriptorHeap<S: Serve>(pub S::DescriptorHeap);

impl<S: Serve> Clone for ServedDescriptorHeap<S> {
    fn clone(&self) -> ServedDescriptorHeap<S> {
        ServedDescriptorHeap(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDescriptorHeap<S> {
    fn eq(&self, other: &ServedDescriptorHeap<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDescriptorHeap<S> {}

impl<S: Serve> Hash for ServedDescriptorHeap<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::DescriptorHeap for ServedDescriptorHeap<S> {
    fn get_desc(&self) -> direct3d_12::structures::DescriptorHeapDesc {
        S::descriptor_heap_descriptor_heap_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_12::Pageable for ServedDescriptorHeap<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedDescriptorHeap<S> {}

impl<S: Serve> direct3d_12::Object for ServedDescriptorHeap<S> {
    type Api = Served<S>;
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

impl<S: Serve> direct3d_12::Device for ServedDevice<S> {
    fn create_command_queue(
        &self,
        desc: &direct3d_12::structures::CommandQueueDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_command_queue(&self.0, desc, riid)
    }
    fn create_command_allocator(
        &self,
        type_: direct3d_12::enumerations::CommandListType,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_command_allocator(&self.0, type_, riid)
    }
    fn create_graphics_pipeline_state(
        &self,
        desc: &direct3d_12::structures::GraphicsPipelineStateDesc<'_, Self::Api>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_graphics_pipeline_state(&self.0, desc, riid)
    }
    fn create_compute_pipeline_state(
        &self,
        desc: &direct3d_12::structures::ComputePipelineStateDesc<'_, Self::Api>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_compute_pipeline_state(&self.0, desc, riid)
    }
    fn create_command_list(
        &self,
        node_mask: u32,
        type_: direct3d_12::enumerations::CommandListType,
        command_allocator: &<Self::Api as direct3d_12::Direct3D12>::CommandAllocator,
        initial_state: Option<&<Self::Api as direct3d_12::Direct3D12>::PipelineState>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_command_list(
            &self.0,
            node_mask,
            type_,
            command_allocator,
            initial_state,
            riid,
        )
    }
    fn create_descriptor_heap(
        &self,
        descriptor_heap_desc: &direct3d_12::structures::DescriptorHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_descriptor_heap(&self.0, descriptor_heap_desc, riid)
    }
    fn create_root_signature(
        &self,
        node_mask: u32,
        blob_with_root_signature: &[u8],
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_root_signature(&self.0, node_mask, blob_with_root_signature, riid)
    }
    fn create_shader_resource_view(
        &self,
        resource: Option<&<Self::Api as direct3d_12::Direct3D12>::Resource>,
        desc: Option<&direct3d_12::structures::ShaderResourceViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        S::device_device_create_shader_resource_view(&self.0, resource, desc, dest_descriptor)
    }
    fn create_render_target_view(
        &self,
        resource: Option<&<Self::Api as direct3d_12::Direct3D12>::Resource>,
        desc: Option<&direct3d_12::structures::RenderTargetViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        S::device_device_create_render_target_view(&self.0, resource, desc, dest_descriptor)
    }
    fn create_committed_resource(
        &self,
        heap_properties: &direct3d_12::structures::HeapProperties,
        heap_flags: direct3d_12::enumerations::HeapFlags,
        desc: &direct3d_12::structures::ResourceDesc,
        initial_resource_state: direct3d_12::enumerations::ResourceStates,
        optimized_clear_value: Option<&direct3d_12::structures::ClearValue>,
        riid_resource: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_committed_resource(
            &self.0,
            heap_properties,
            heap_flags,
            desc,
            initial_resource_state,
            optimized_clear_value,
            riid_resource,
        )
    }
    fn create_fence(
        &self,
        initial_value: u64,
        flags: direct3d_12::enumerations::FenceFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_fence(&self.0, initial_value, flags, riid)
    }
    fn get_copyable_footprints(
        &self,
        resource_desc: &direct3d_12::structures::ResourceDesc,
        first_subresource: u32,
        num_subresources: u32,
        base_offset: u64,
    ) -> (
        Vec<direct3d_12::structures::PlacedSubresourceFootprint>,
        Vec<u32>,
        Vec<u64>,
        u64,
    ) {
        S::device_device_get_copyable_footprints(
            &self.0,
            resource_desc,
            first_subresource,
            num_subresources,
            base_offset,
        )
    }
    fn create_query_heap(
        &self,
        desc: &direct3d_12::structures::QueryHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        S::device_device_create_query_heap(&self.0, desc, riid)
    }
}

impl<S: Serve> direct3d_12::Object for ServedDevice<S> {
    type Api = Served<S>;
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

impl<S: Serve> direct3d_12::Fence for ServedFence<S> {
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

impl<S: Serve> direct3d_12::Pageable for ServedFence<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedFence<S> {}

impl<S: Serve> direct3d_12::Object for ServedFence<S> {
    type Api = Served<S>;
}

/// An object of the kind `GraphicsCommandList`, as the implementation made it.
pub struct ServedGraphicsCommandList<S: Serve>(pub S::GraphicsCommandList);

impl<S: Serve> Clone for ServedGraphicsCommandList<S> {
    fn clone(&self) -> ServedGraphicsCommandList<S> {
        ServedGraphicsCommandList(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedGraphicsCommandList<S> {
    fn eq(&self, other: &ServedGraphicsCommandList<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedGraphicsCommandList<S> {}

impl<S: Serve> Hash for ServedGraphicsCommandList<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::GraphicsCommandList for ServedGraphicsCommandList<S> {
    fn close(&self) -> Result<(), component_object_model::structures::HResult> {
        S::graphics_command_list_graphics_command_list_close(&self.0)
    }
    fn reset(
        &self,
        allocator: &<Self::Api as direct3d_12::Direct3D12>::CommandAllocator,
        initial_state: Option<&<Self::Api as direct3d_12::Direct3D12>::PipelineState>,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::graphics_command_list_graphics_command_list_reset(&self.0, allocator, initial_state)
    }
    fn draw_instanced(
        &self,
        vertex_count_per_instance: u32,
        instance_count: u32,
        start_vertex_location: u32,
        start_instance_location: u32,
    ) {
        S::graphics_command_list_graphics_command_list_draw_instanced(
            &self.0,
            vertex_count_per_instance,
            instance_count,
            start_vertex_location,
            start_instance_location,
        )
    }
    fn draw_indexed_instanced(
        &self,
        index_count_per_instance: u32,
        instance_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
        start_instance_location: u32,
    ) {
        S::graphics_command_list_graphics_command_list_draw_indexed_instanced(
            &self.0,
            index_count_per_instance,
            instance_count,
            start_index_location,
            base_vertex_location,
            start_instance_location,
        )
    }
    fn dispatch(
        &self,
        thread_group_count_x: u32,
        thread_group_count_y: u32,
        thread_group_count_z: u32,
    ) {
        S::graphics_command_list_graphics_command_list_dispatch(
            &self.0,
            thread_group_count_x,
            thread_group_count_y,
            thread_group_count_z,
        )
    }
    fn copy_buffer_region(
        &self,
        dst_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        dst_offset: u64,
        src_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        src_offset: u64,
        num_bytes: u64,
    ) {
        S::graphics_command_list_graphics_command_list_copy_buffer_region(
            &self.0, dst_buffer, dst_offset, src_buffer, src_offset, num_bytes,
        )
    }
    fn copy_texture_region(
        &self,
        dst: &direct3d_12::structures::TextureCopyLocation<'_, Self::Api>,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src: &direct3d_12::structures::TextureCopyLocation<'_, Self::Api>,
        src_box: Option<&direct3d_12::structures::Box>,
    ) {
        S::graphics_command_list_graphics_command_list_copy_texture_region(
            &self.0, dst, dst_x, dst_y, dst_z, src, src_box,
        )
    }
    fn ia_set_primitive_topology(
        &self,
        primitive_topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
        S::graphics_command_list_graphics_command_list_ia_set_primitive_topology(
            &self.0,
            primitive_topology,
        )
    }
    fn set_pipeline_state(
        &self,
        pipeline_state: &<Self::Api as direct3d_12::Direct3D12>::PipelineState,
    ) {
        S::graphics_command_list_graphics_command_list_set_pipeline_state(&self.0, pipeline_state)
    }
    fn resource_barrier(
        &self,
        barriers: &[direct3d_12::structures::ResourceBarrier<'_, Self::Api>],
    ) {
        S::graphics_command_list_graphics_command_list_resource_barrier(&self.0, barriers)
    }
    fn set_descriptor_heaps(
        &self,
        descriptor_heaps: &[Option<&<Self::Api as direct3d_12::Direct3D12>::DescriptorHeap>],
    ) {
        S::graphics_command_list_graphics_command_list_set_descriptor_heaps(
            &self.0,
            descriptor_heaps,
        )
    }
    fn set_compute_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        S::graphics_command_list_graphics_command_list_set_compute_root_signature(
            &self.0,
            root_signature,
        )
    }
    fn set_graphics_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        S::graphics_command_list_graphics_command_list_set_graphics_root_signature(
            &self.0,
            root_signature,
        )
    }
    fn set_graphics_root_descriptor_table(
        &self,
        root_parameter_index: u32,
        base_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        S::graphics_command_list_graphics_command_list_set_graphics_root_descriptor_table(
            &self.0,
            root_parameter_index,
            base_descriptor,
        )
    }
    fn set_compute_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        S::graphics_command_list_graphics_command_list_set_compute_root_constant_buffer_view(
            &self.0,
            root_parameter_index,
            buffer_location,
        )
    }
    fn set_graphics_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        S::graphics_command_list_graphics_command_list_set_graphics_root_constant_buffer_view(
            &self.0,
            root_parameter_index,
            buffer_location,
        )
    }
    fn set_compute_root_unordered_access_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        S::graphics_command_list_graphics_command_list_set_compute_root_unordered_access_view(
            &self.0,
            root_parameter_index,
            buffer_location,
        )
    }
    fn ia_set_index_buffer(
        &self,
        view: Option<
            &direct3d_12::structures::IndexBufferView<direct3d_12::GpuAddress<'_, Self::Api>>,
        >,
    ) {
        S::graphics_command_list_graphics_command_list_ia_set_index_buffer(&self.0, view)
    }
    fn ia_set_vertex_buffers(
        &self,
        start_slot: u32,
        views: &[direct3d_12::structures::VertexBufferView<
            direct3d_12::GpuAddress<'_, Self::Api>,
        >],
    ) {
        S::graphics_command_list_graphics_command_list_ia_set_vertex_buffers(
            &self.0, start_slot, views,
        )
    }
    fn so_set_targets(
        &self,
        start_slot: u32,
        views: &[direct3d_12::structures::StreamOutputBufferView<
            Option<direct3d_12::GpuAddress<'_, Self::Api>>,
        >],
    ) {
        S::graphics_command_list_graphics_command_list_so_set_targets(&self.0, start_slot, views)
    }
    fn om_set_render_targets(
        &self,
        render_target_descriptors: &[direct3d_12::Descriptor<'_, Self::Api>],
        depth_stencil_descriptor: Option<direct3d_12::Descriptor<'_, Self::Api>>,
    ) {
        S::graphics_command_list_graphics_command_list_om_set_render_targets(
            &self.0,
            render_target_descriptors,
            depth_stencil_descriptor,
        )
    }
    fn clear_render_target_view(
        &self,
        render_target_view: direct3d_12::Descriptor<'_, Self::Api>,
        color_rgba: &[f32; direct3d_12::constants::GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW_COLOR_RGBA_LENGTH],
        rects: &[component_object_model::structures::Rect],
    ) {
        S::graphics_command_list_graphics_command_list_clear_render_target_view(
            &self.0,
            render_target_view,
            color_rgba,
            rects,
        )
    }
    fn begin_query(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
        S::graphics_command_list_graphics_command_list_begin_query(
            &self.0, query_heap, type_, index,
        )
    }
    fn end_query(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
        S::graphics_command_list_graphics_command_list_end_query(&self.0, query_heap, type_, index)
    }
    fn resolve_query_data(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        start_index: u32,
        num_queries: u32,
        destination_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        aligned_destination_buffer_offset: u64,
    ) {
        S::graphics_command_list_graphics_command_list_resolve_query_data(
            &self.0,
            query_heap,
            type_,
            start_index,
            num_queries,
            destination_buffer,
            aligned_destination_buffer_offset,
        )
    }
}

impl<S: Serve> direct3d_12::CommandList for ServedGraphicsCommandList<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedGraphicsCommandList<S> {}

impl<S: Serve> direct3d_12::Object for ServedGraphicsCommandList<S> {
    type Api = Served<S>;
}

/// An object of the kind `PipelineState`, as the implementation made it.
pub struct ServedPipelineState<S: Serve>(pub S::PipelineState);

impl<S: Serve> Clone for ServedPipelineState<S> {
    fn clone(&self) -> ServedPipelineState<S> {
        ServedPipelineState(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedPipelineState<S> {
    fn eq(&self, other: &ServedPipelineState<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedPipelineState<S> {}

impl<S: Serve> Hash for ServedPipelineState<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::PipelineState for ServedPipelineState<S> {}

impl<S: Serve> direct3d_12::Pageable for ServedPipelineState<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedPipelineState<S> {}

impl<S: Serve> direct3d_12::Object for ServedPipelineState<S> {
    type Api = Served<S>;
}

/// An object of the kind `QueryHeap`, as the implementation made it.
pub struct ServedQueryHeap<S: Serve>(pub S::QueryHeap);

impl<S: Serve> Clone for ServedQueryHeap<S> {
    fn clone(&self) -> ServedQueryHeap<S> {
        ServedQueryHeap(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedQueryHeap<S> {
    fn eq(&self, other: &ServedQueryHeap<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedQueryHeap<S> {}

impl<S: Serve> Hash for ServedQueryHeap<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::QueryHeap for ServedQueryHeap<S> {}

impl<S: Serve> direct3d_12::Pageable for ServedQueryHeap<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedQueryHeap<S> {}

impl<S: Serve> direct3d_12::Object for ServedQueryHeap<S> {
    type Api = Served<S>;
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

impl<S: Serve> direct3d_12::Resource for ServedResource<S> {
    fn map(
        &self,
        subresource: u32,
        read_range: Option<&direct3d_12::structures::Range>,
    ) -> Result<
        <Self::Api as direct3d_12::Direct3D12>::Mapped,
        component_object_model::structures::HResult,
    > {
        S::resource_resource_map(&self.0, subresource, read_range)
    }
    fn unmap(&self, subresource: u32, written_range: Option<&direct3d_12::structures::Range>) {
        S::resource_resource_unmap(&self.0, subresource, written_range)
    }
    fn get_desc(&self) -> direct3d_12::structures::ResourceDesc {
        S::resource_resource_get_desc(&self.0)
    }
}

impl<S: Serve> direct3d_12::Pageable for ServedResource<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedResource<S> {}

impl<S: Serve> direct3d_12::Object for ServedResource<S> {
    type Api = Served<S>;
}

/// An object of the kind `RootSignature`, as the implementation made it.
pub struct ServedRootSignature<S: Serve>(pub S::RootSignature);

impl<S: Serve> Clone for ServedRootSignature<S> {
    fn clone(&self) -> ServedRootSignature<S> {
        ServedRootSignature(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedRootSignature<S> {
    fn eq(&self, other: &ServedRootSignature<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedRootSignature<S> {}

impl<S: Serve> Hash for ServedRootSignature<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_12::RootSignature for ServedRootSignature<S> {}

impl<S: Serve> direct3d_12::DeviceChild for ServedRootSignature<S> {}

impl<S: Serve> direct3d_12::Object for ServedRootSignature<S> {
    type Api = Served<S>;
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
        data: &mut impl wcontainers_volatile_bytes::VolatileBytesMut,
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

impl<S: Serve> direct3d_12::Direct3D12 for Served<S> {
    type CommandAllocator = ServedCommandAllocator<S>;
    type CommandQueue = ServedCommandQueue<S>;
    type DescriptorHeap = ServedDescriptorHeap<S>;
    type Device = ServedDevice<S>;
    type Fence = ServedFence<S>;
    type GraphicsCommandList = ServedGraphicsCommandList<S>;
    type PipelineState = ServedPipelineState<S>;
    type QueryHeap = ServedQueryHeap<S>;
    type Resource = ServedResource<S>;
    type RootSignature = ServedRootSignature<S>;
    type Mapped = S::Mapped;

    fn create_device(
        &self,
        adapter: Option<direct3d_12::UnknownRef<'_, Self>>,
        minimum_feature_level: direct3d_common::enumerations::FeatureLevel,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self>, component_object_model::structures::HResult> {
        S::direct_3d12_create_device(&self.0, adapter, minimum_feature_level, riid)
    }
}

impl<S: Serve> direct3d_common::Direct3DCommon for Served<S> {
    type Blob = ServedDirect3DCommonBlob<S>;
    type DestructionNotifier = ServedDirect3DCommonDestructionNotifier<S>;
}
