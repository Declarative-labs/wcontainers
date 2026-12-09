//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.

// Each text by which every log, answer and label of the set names a method (`Interface::Method`), an export or an
// object kind (`alias::Kind`).

pub const COMMAND_ALLOCATOR_KIND: &str = "direct3d_12::CommandAllocator";
pub const COMMAND_QUEUE_KIND: &str = "direct3d_12::CommandQueue";
pub const D3D12_CREATE_DEVICE: &str = "D3D12CreateDevice";
pub const DESCRIPTOR_HEAP_KIND: &str = "direct3d_12::DescriptorHeap";
pub const DEVICE_KIND: &str = "direct3d_12::Device";
pub const FENCE_KIND: &str = "direct3d_12::Fence";
pub const GRAPHICS_COMMAND_LIST_KIND: &str = "direct3d_12::GraphicsCommandList";
pub const ID3D12_COMMAND_ALLOCATOR_RESET: &str = "ID3D12CommandAllocator::Reset";
pub const ID3D12_COMMAND_LIST_GET_TYPE: &str = "ID3D12CommandList::GetType";
pub const ID3D12_COMMAND_QUEUE_BEGIN_EVENT: &str = "ID3D12CommandQueue::BeginEvent";
pub const ID3D12_COMMAND_QUEUE_COPY_TILE_MAPPINGS: &str = "ID3D12CommandQueue::CopyTileMappings";
pub const ID3D12_COMMAND_QUEUE_END_EVENT: &str = "ID3D12CommandQueue::EndEvent";
pub const ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS: &str =
    "ID3D12CommandQueue::ExecuteCommandLists";
pub const ID3D12_COMMAND_QUEUE_GET_CLOCK_CALIBRATION: &str =
    "ID3D12CommandQueue::GetClockCalibration";
pub const ID3D12_COMMAND_QUEUE_GET_DESC: &str = "ID3D12CommandQueue::GetDesc";
pub const ID3D12_COMMAND_QUEUE_GET_TIMESTAMP_FREQUENCY: &str =
    "ID3D12CommandQueue::GetTimestampFrequency";
pub const ID3D12_COMMAND_QUEUE_SET_MARKER: &str = "ID3D12CommandQueue::SetMarker";
pub const ID3D12_COMMAND_QUEUE_SIGNAL: &str = "ID3D12CommandQueue::Signal";
pub const ID3D12_COMMAND_QUEUE_UPDATE_TILE_MAPPINGS: &str =
    "ID3D12CommandQueue::UpdateTileMappings";
pub const ID3D12_COMMAND_QUEUE_WAIT: &str = "ID3D12CommandQueue::Wait";
pub const ID3D12_DESCRIPTOR_HEAP_GET_CPU_DESCRIPTOR_HANDLE_FOR_HEAP_START: &str =
    "ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart";
pub const ID3D12_DESCRIPTOR_HEAP_GET_DESC: &str = "ID3D12DescriptorHeap::GetDesc";
pub const ID3D12_DESCRIPTOR_HEAP_GET_GPU_DESCRIPTOR_HANDLE_FOR_HEAP_START: &str =
    "ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart";
pub const ID3D12_DEVICE_CHECK_FEATURE_SUPPORT: &str = "ID3D12Device::CheckFeatureSupport";
pub const ID3D12_DEVICE_CHILD_GET_DEVICE: &str = "ID3D12DeviceChild::GetDevice";
pub const ID3D12_DEVICE_COPY_DESCRIPTORS: &str = "ID3D12Device::CopyDescriptors";
pub const ID3D12_DEVICE_COPY_DESCRIPTORS_SIMPLE: &str = "ID3D12Device::CopyDescriptorsSimple";
pub const ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR: &str = "ID3D12Device::CreateCommandAllocator";
pub const ID3D12_DEVICE_CREATE_COMMAND_LIST: &str = "ID3D12Device::CreateCommandList";
pub const ID3D12_DEVICE_CREATE_COMMAND_QUEUE: &str = "ID3D12Device::CreateCommandQueue";
pub const ID3D12_DEVICE_CREATE_COMMAND_SIGNATURE: &str = "ID3D12Device::CreateCommandSignature";
pub const ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE: &str = "ID3D12Device::CreateCommittedResource";
pub const ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE: &str =
    "ID3D12Device::CreateComputePipelineState";
pub const ID3D12_DEVICE_CREATE_CONSTANT_BUFFER_VIEW: &str =
    "ID3D12Device::CreateConstantBufferView";
pub const ID3D12_DEVICE_CREATE_DEPTH_STENCIL_VIEW: &str = "ID3D12Device::CreateDepthStencilView";
pub const ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP: &str = "ID3D12Device::CreateDescriptorHeap";
pub const ID3D12_DEVICE_CREATE_FENCE: &str = "ID3D12Device::CreateFence";
pub const ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE: &str =
    "ID3D12Device::CreateGraphicsPipelineState";
pub const ID3D12_DEVICE_CREATE_HEAP: &str = "ID3D12Device::CreateHeap";
pub const ID3D12_DEVICE_CREATE_PLACED_RESOURCE: &str = "ID3D12Device::CreatePlacedResource";
pub const ID3D12_DEVICE_CREATE_QUERY_HEAP: &str = "ID3D12Device::CreateQueryHeap";
pub const ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW: &str = "ID3D12Device::CreateRenderTargetView";
pub const ID3D12_DEVICE_CREATE_RESERVED_RESOURCE: &str = "ID3D12Device::CreateReservedResource";
pub const ID3D12_DEVICE_CREATE_ROOT_SIGNATURE: &str = "ID3D12Device::CreateRootSignature";
pub const ID3D12_DEVICE_CREATE_SAMPLER: &str = "ID3D12Device::CreateSampler";
pub const ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW: &str =
    "ID3D12Device::CreateShaderResourceView";
pub const ID3D12_DEVICE_CREATE_SHARED_HANDLE: &str = "ID3D12Device::CreateSharedHandle";
pub const ID3D12_DEVICE_CREATE_UNORDERED_ACCESS_VIEW: &str =
    "ID3D12Device::CreateUnorderedAccessView";
pub const ID3D12_DEVICE_EVICT: &str = "ID3D12Device::Evict";
pub const ID3D12_DEVICE_GET_ADAPTER_LUID: &str = "ID3D12Device::GetAdapterLuid";
pub const ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS: &str = "ID3D12Device::GetCopyableFootprints";
pub const ID3D12_DEVICE_GET_CUSTOM_HEAP_PROPERTIES: &str = "ID3D12Device::GetCustomHeapProperties";
pub const ID3D12_DEVICE_GET_DESCRIPTOR_HANDLE_INCREMENT_SIZE: &str =
    "ID3D12Device::GetDescriptorHandleIncrementSize";
pub const ID3D12_DEVICE_GET_DEVICE_REMOVED_REASON: &str = "ID3D12Device::GetDeviceRemovedReason";
pub const ID3D12_DEVICE_GET_NODE_COUNT: &str = "ID3D12Device::GetNodeCount";
pub const ID3D12_DEVICE_GET_RESOURCE_ALLOCATION_INFO: &str =
    "ID3D12Device::GetResourceAllocationInfo";
pub const ID3D12_DEVICE_GET_RESOURCE_TILING: &str = "ID3D12Device::GetResourceTiling";
pub const ID3D12_DEVICE_MAKE_RESIDENT: &str = "ID3D12Device::MakeResident";
pub const ID3D12_DEVICE_OPEN_SHARED_HANDLE: &str = "ID3D12Device::OpenSharedHandle";
pub const ID3D12_DEVICE_OPEN_SHARED_HANDLE_BY_NAME: &str = "ID3D12Device::OpenSharedHandleByName";
pub const ID3D12_DEVICE_SET_STABLE_POWER_STATE: &str = "ID3D12Device::SetStablePowerState";
pub const ID3D12_FENCE_GET_COMPLETED_VALUE: &str = "ID3D12Fence::GetCompletedValue";
pub const ID3D12_FENCE_SET_EVENT_ON_COMPLETION: &str = "ID3D12Fence::SetEventOnCompletion";
pub const ID3D12_FENCE_SIGNAL: &str = "ID3D12Fence::Signal";
pub const ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_EVENT: &str = "ID3D12GraphicsCommandList::BeginEvent";
pub const ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY: &str = "ID3D12GraphicsCommandList::BeginQuery";
pub const ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_DEPTH_STENCIL_VIEW: &str =
    "ID3D12GraphicsCommandList::ClearDepthStencilView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW: &str =
    "ID3D12GraphicsCommandList::ClearRenderTargetView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_STATE: &str = "ID3D12GraphicsCommandList::ClearState";
pub const ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_UNORDERED_ACCESS_VIEW_FLOAT: &str =
    "ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat";
pub const ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_UNORDERED_ACCESS_VIEW_UINT: &str =
    "ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint";
pub const ID3D12_GRAPHICS_COMMAND_LIST_CLOSE: &str = "ID3D12GraphicsCommandList::Close";
pub const ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION: &str =
    "ID3D12GraphicsCommandList::CopyBufferRegion";
pub const ID3D12_GRAPHICS_COMMAND_LIST_COPY_RESOURCE: &str =
    "ID3D12GraphicsCommandList::CopyResource";
pub const ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION: &str =
    "ID3D12GraphicsCommandList::CopyTextureRegion";
pub const ID3D12_GRAPHICS_COMMAND_LIST_COPY_TILES: &str = "ID3D12GraphicsCommandList::CopyTiles";
pub const ID3D12_GRAPHICS_COMMAND_LIST_DISCARD_RESOURCE: &str =
    "ID3D12GraphicsCommandList::DiscardResource";
pub const ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH: &str = "ID3D12GraphicsCommandList::Dispatch";
pub const ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED: &str =
    "ID3D12GraphicsCommandList::DrawIndexedInstanced";
pub const ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED: &str =
    "ID3D12GraphicsCommandList::DrawInstanced";
pub const ID3D12_GRAPHICS_COMMAND_LIST_END_EVENT: &str = "ID3D12GraphicsCommandList::EndEvent";
pub const ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY: &str = "ID3D12GraphicsCommandList::EndQuery";
pub const ID3D12_GRAPHICS_COMMAND_LIST_EXECUTE_BUNDLE: &str =
    "ID3D12GraphicsCommandList::ExecuteBundle";
pub const ID3D12_GRAPHICS_COMMAND_LIST_EXECUTE_INDIRECT: &str =
    "ID3D12GraphicsCommandList::ExecuteIndirect";
pub const ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER: &str =
    "ID3D12GraphicsCommandList::IASetIndexBuffer";
pub const ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY: &str =
    "ID3D12GraphicsCommandList::IASetPrimitiveTopology";
pub const ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS: &str =
    "ID3D12GraphicsCommandList::IASetVertexBuffers";
pub const ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_BLEND_FACTOR: &str =
    "ID3D12GraphicsCommandList::OMSetBlendFactor";
pub const ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS: &str =
    "ID3D12GraphicsCommandList::OMSetRenderTargets";
pub const ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_STENCIL_REF: &str =
    "ID3D12GraphicsCommandList::OMSetStencilRef";
pub const ID3D12_GRAPHICS_COMMAND_LIST_RESET: &str = "ID3D12GraphicsCommandList::Reset";
pub const ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA: &str =
    "ID3D12GraphicsCommandList::ResolveQueryData";
pub const ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_SUBRESOURCE: &str =
    "ID3D12GraphicsCommandList::ResolveSubresource";
pub const ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER: &str =
    "ID3D12GraphicsCommandList::ResourceBarrier";
pub const ID3D12_GRAPHICS_COMMAND_LIST_RS_SET_SCISSOR_RECTS: &str =
    "ID3D12GraphicsCommandList::RSSetScissorRects";
pub const ID3D12_GRAPHICS_COMMAND_LIST_RS_SET_VIEWPORTS: &str =
    "ID3D12GraphicsCommandList::RSSetViewports";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT32_BIT_CONSTANT: &str =
    "ID3D12GraphicsCommandList::SetComputeRoot32BitConstant";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT32_BIT_CONSTANTS: &str =
    "ID3D12GraphicsCommandList::SetComputeRoot32BitConstants";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW: &str =
    "ID3D12GraphicsCommandList::SetComputeRootConstantBufferView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_DESCRIPTOR_TABLE: &str =
    "ID3D12GraphicsCommandList::SetComputeRootDescriptorTable";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SHADER_RESOURCE_VIEW: &str =
    "ID3D12GraphicsCommandList::SetComputeRootShaderResourceView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE: &str =
    "ID3D12GraphicsCommandList::SetComputeRootSignature";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW: &str =
    "ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS: &str =
    "ID3D12GraphicsCommandList::SetDescriptorHeaps";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT32_BIT_CONSTANT: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT32_BIT_CONSTANTS: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SHADER_RESOURCE_VIEW: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRootSignature";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_UNORDERED_ACCESS_VIEW: &str =
    "ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_MARKER: &str = "ID3D12GraphicsCommandList::SetMarker";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE: &str =
    "ID3D12GraphicsCommandList::SetPipelineState";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SET_PREDICATION: &str =
    "ID3D12GraphicsCommandList::SetPredication";
pub const ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS: &str =
    "ID3D12GraphicsCommandList::SOSetTargets";
pub const ID3D12_OBJECT_GET_PRIVATE_DATA: &str = "ID3D12Object::GetPrivateData";
pub const ID3D12_OBJECT_SET_NAME: &str = "ID3D12Object::SetName";
pub const ID3D12_OBJECT_SET_PRIVATE_DATA: &str = "ID3D12Object::SetPrivateData";
pub const ID3D12_OBJECT_SET_PRIVATE_DATA_INTERFACE: &str = "ID3D12Object::SetPrivateDataInterface";
pub const ID3D12_PIPELINE_STATE_GET_CACHED_BLOB: &str = "ID3D12PipelineState::GetCachedBlob";
pub const ID3D12_RESOURCE_GET_DESC: &str = "ID3D12Resource::GetDesc";
pub const ID3D12_RESOURCE_GET_GPU_VIRTUAL_ADDRESS: &str = "ID3D12Resource::GetGPUVirtualAddress";
pub const ID3D12_RESOURCE_GET_HEAP_PROPERTIES: &str = "ID3D12Resource::GetHeapProperties";
pub const ID3D12_RESOURCE_MAP: &str = "ID3D12Resource::Map";
pub const ID3D12_RESOURCE_READ_FROM_SUBRESOURCE: &str = "ID3D12Resource::ReadFromSubresource";
pub const ID3D12_RESOURCE_UNMAP: &str = "ID3D12Resource::Unmap";
pub const ID3D12_RESOURCE_WRITE_TO_SUBRESOURCE: &str = "ID3D12Resource::WriteToSubresource";
pub const PIPELINE_STATE_KIND: &str = "direct3d_12::PipelineState";
pub const QUERY_HEAP_KIND: &str = "direct3d_12::QueryHeap";
pub const RESOURCE_KIND: &str = "direct3d_12::Resource";
pub const ROOT_SIGNATURE_KIND: &str = "direct3d_12::RootSignature";
