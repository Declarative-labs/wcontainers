/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The documented names of what both glues of direct3d-12 take from the generator's table (src/glue_between.rs). */
#ifndef NAMES_DIRECT3D_12
#define NAMES_DIRECT3D_12

#define INTERFACES_DIRECT3D_12(row) \
    row(ID3D12CommandAllocator) row(ID3D12CommandList) row(ID3D12CommandQueue) row(ID3D12DescriptorHeap) row(ID3D12Device) row(ID3D12DeviceChild) \
    row(ID3D12Fence) row(ID3D12GraphicsCommandList) row(ID3D12Object) row(ID3D12Pageable) row(ID3D12PipelineState) row(ID3D12QueryHeap) \
    row(ID3D12Resource) row(ID3D12RootSignature) \

#define METHODS_DIRECT3D_12(row) \
    row(ID3D12CommandAllocator, Reset, HRESULT) row(ID3D12CommandList, GetType, D3D12_COMMAND_LIST_TYPE) \
    row(ID3D12CommandQueue, UpdateTileMappings, void, ID3D12Resource *, uint32_t, D3D12_TILED_RESOURCE_COORDINATE *, D3D12_TILE_REGION_SIZE *, ID3D12Heap *, uint32_t, D3D12_TILE_RANGE_FLAGS *, uint32_t *, uint32_t *, D3D12_TILE_MAPPING_FLAGS) \
    row(ID3D12CommandQueue, CopyTileMappings, void, ID3D12Resource *, D3D12_TILED_RESOURCE_COORDINATE *, ID3D12Resource *, D3D12_TILED_RESOURCE_COORDINATE *, D3D12_TILE_REGION_SIZE *, D3D12_TILE_MAPPING_FLAGS) \
    row(ID3D12CommandQueue, ExecuteCommandLists, void, uint32_t, ID3D12CommandList **) \
    row(ID3D12CommandQueue, SetMarker, void, uint32_t, void *, uint32_t) row(ID3D12CommandQueue, BeginEvent, void, uint32_t, void *, uint32_t) \
    row(ID3D12CommandQueue, EndEvent, void) row(ID3D12CommandQueue, Signal, HRESULT, ID3D12Fence *, uint64_t) \
    row(ID3D12CommandQueue, Wait, HRESULT, ID3D12Fence *, uint64_t) row(ID3D12CommandQueue, GetTimestampFrequency, HRESULT, uint64_t *) \
    row(ID3D12CommandQueue, GetClockCalibration, HRESULT, uint64_t *, uint64_t *) \
    row(ID3D12CommandQueue, GetDesc, D3D12_COMMAND_QUEUE_DESC *, D3D12_COMMAND_QUEUE_DESC *) \
    row(ID3D12DescriptorHeap, GetDesc, D3D12_DESCRIPTOR_HEAP_DESC *, D3D12_DESCRIPTOR_HEAP_DESC *) \
    row(ID3D12DescriptorHeap, GetCPUDescriptorHandleForHeapStart, D3D12_CPU_DESCRIPTOR_HANDLE *, D3D12_CPU_DESCRIPTOR_HANDLE *) \
    row(ID3D12DescriptorHeap, GetGPUDescriptorHandleForHeapStart, D3D12_GPU_DESCRIPTOR_HANDLE *, D3D12_GPU_DESCRIPTOR_HANDLE *) \
    row(ID3D12Device, GetNodeCount, uint32_t) row(ID3D12Device, CreateCommandQueue, HRESULT, D3D12_COMMAND_QUEUE_DESC *, GUID *, void **) \
    row(ID3D12Device, CreateCommandAllocator, HRESULT, D3D12_COMMAND_LIST_TYPE, GUID *, void **) \
    row(ID3D12Device, CreateGraphicsPipelineState, HRESULT, D3D12_GRAPHICS_PIPELINE_STATE_DESC *, GUID *, void **) \
    row(ID3D12Device, CreateComputePipelineState, HRESULT, D3D12_COMPUTE_PIPELINE_STATE_DESC *, GUID *, void **) \
    row(ID3D12Device, CreateCommandList, HRESULT, uint32_t, D3D12_COMMAND_LIST_TYPE, ID3D12CommandAllocator *, ID3D12PipelineState *, GUID *, void **) \
    row(ID3D12Device, CheckFeatureSupport, HRESULT, D3D12_FEATURE, void *, uint32_t) \
    row(ID3D12Device, CreateDescriptorHeap, HRESULT, D3D12_DESCRIPTOR_HEAP_DESC *, GUID *, void **) \
    row(ID3D12Device, GetDescriptorHandleIncrementSize, uint32_t, D3D12_DESCRIPTOR_HEAP_TYPE) \
    row(ID3D12Device, CreateRootSignature, HRESULT, uint32_t, void *, uintptr_t, GUID *, void **) \
    row(ID3D12Device, CreateConstantBufferView, void, D3D12_CONSTANT_BUFFER_VIEW_DESC *, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(ID3D12Device, CreateShaderResourceView, void, ID3D12Resource *, D3D12_SHADER_RESOURCE_VIEW_DESC *, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(ID3D12Device, CreateUnorderedAccessView, void, ID3D12Resource *, ID3D12Resource *, D3D12_UNORDERED_ACCESS_VIEW_DESC *, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(ID3D12Device, CreateRenderTargetView, void, ID3D12Resource *, D3D12_RENDER_TARGET_VIEW_DESC *, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(ID3D12Device, CreateDepthStencilView, void, ID3D12Resource *, D3D12_DEPTH_STENCIL_VIEW_DESC *, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(ID3D12Device, CreateSampler, void, D3D12_SAMPLER_DESC *, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(ID3D12Device, CopyDescriptors, void, uint32_t, D3D12_CPU_DESCRIPTOR_HANDLE *, uint32_t *, uint32_t, D3D12_CPU_DESCRIPTOR_HANDLE *, uint32_t *, D3D12_DESCRIPTOR_HEAP_TYPE) \
    row(ID3D12Device, CopyDescriptorsSimple, void, uint32_t, D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_DESCRIPTOR_HEAP_TYPE) \
    row(ID3D12Device, GetResourceAllocationInfo, D3D12_RESOURCE_ALLOCATION_INFO *, D3D12_RESOURCE_ALLOCATION_INFO *, uint32_t, uint32_t, D3D12_RESOURCE_DESC *) \
    row(ID3D12Device, GetCustomHeapProperties, D3D12_HEAP_PROPERTIES *, D3D12_HEAP_PROPERTIES *, uint32_t, D3D12_HEAP_TYPE) \
    row(ID3D12Device, CreateCommittedResource, HRESULT, D3D12_HEAP_PROPERTIES *, D3D12_HEAP_FLAGS, D3D12_RESOURCE_DESC *, D3D12_RESOURCE_STATES, D3D12_CLEAR_VALUE *, GUID *, void **) \
    row(ID3D12Device, CreateHeap, HRESULT, D3D12_HEAP_DESC *, GUID *, void **) \
    row(ID3D12Device, CreatePlacedResource, HRESULT, ID3D12Heap *, uint64_t, D3D12_RESOURCE_DESC *, D3D12_RESOURCE_STATES, D3D12_CLEAR_VALUE *, GUID *, void **) \
    row(ID3D12Device, CreateReservedResource, HRESULT, D3D12_RESOURCE_DESC *, D3D12_RESOURCE_STATES, D3D12_CLEAR_VALUE *, GUID *, void **) \
    row(ID3D12Device, CreateSharedHandle, HRESULT, ID3D12DeviceChild *, SECURITY_ATTRIBUTES *, uint32_t, PWSTR, HANDLE *) \
    row(ID3D12Device, OpenSharedHandle, HRESULT, HANDLE, GUID *, void **) \
    row(ID3D12Device, OpenSharedHandleByName, HRESULT, PWSTR, uint32_t, HANDLE *) \
    row(ID3D12Device, MakeResident, HRESULT, uint32_t, ID3D12Pageable **) row(ID3D12Device, Evict, HRESULT, uint32_t, ID3D12Pageable **) \
    row(ID3D12Device, CreateFence, HRESULT, uint64_t, D3D12_FENCE_FLAGS, GUID *, void **) row(ID3D12Device, GetDeviceRemovedReason, HRESULT) \
    row(ID3D12Device, GetCopyableFootprints, void, D3D12_RESOURCE_DESC *, uint32_t, uint32_t, uint64_t, D3D12_PLACED_SUBRESOURCE_FOOTPRINT *, uint32_t *, uint64_t *, uint64_t *) \
    row(ID3D12Device, CreateQueryHeap, HRESULT, D3D12_QUERY_HEAP_DESC *, GUID *, void **) row(ID3D12Device, SetStablePowerState, HRESULT, BOOL) \
    row(ID3D12Device, CreateCommandSignature, HRESULT, D3D12_COMMAND_SIGNATURE_DESC *, ID3D12RootSignature *, GUID *, void **) \
    row(ID3D12Device, GetResourceTiling, void, ID3D12Resource *, uint32_t *, D3D12_PACKED_MIP_INFO *, D3D12_TILE_SHAPE *, uint32_t *, uint32_t, D3D12_SUBRESOURCE_TILING *) \
    row(ID3D12Device, GetAdapterLuid, LUID *, LUID *) row(ID3D12DeviceChild, GetDevice, HRESULT, GUID *, void **) \
    row(ID3D12Fence, GetCompletedValue, uint64_t) row(ID3D12Fence, SetEventOnCompletion, HRESULT, uint64_t, HANDLE) \
    row(ID3D12Fence, Signal, HRESULT, uint64_t) row(ID3D12GraphicsCommandList, Close, HRESULT) \
    row(ID3D12GraphicsCommandList, Reset, HRESULT, ID3D12CommandAllocator *, ID3D12PipelineState *) \
    row(ID3D12GraphicsCommandList, ClearState, void, ID3D12PipelineState *) \
    row(ID3D12GraphicsCommandList, DrawInstanced, void, uint32_t, uint32_t, uint32_t, uint32_t) \
    row(ID3D12GraphicsCommandList, DrawIndexedInstanced, void, uint32_t, uint32_t, uint32_t, int32_t, uint32_t) \
    row(ID3D12GraphicsCommandList, Dispatch, void, uint32_t, uint32_t, uint32_t) \
    row(ID3D12GraphicsCommandList, CopyBufferRegion, void, ID3D12Resource *, uint64_t, ID3D12Resource *, uint64_t, uint64_t) \
    row(ID3D12GraphicsCommandList, CopyTextureRegion, void, D3D12_TEXTURE_COPY_LOCATION *, uint32_t, uint32_t, uint32_t, D3D12_TEXTURE_COPY_LOCATION *, D3D12_BOX *) \
    row(ID3D12GraphicsCommandList, CopyResource, void, ID3D12Resource *, ID3D12Resource *) \
    row(ID3D12GraphicsCommandList, CopyTiles, void, ID3D12Resource *, D3D12_TILED_RESOURCE_COORDINATE *, D3D12_TILE_REGION_SIZE *, ID3D12Resource *, uint64_t, D3D12_TILE_COPY_FLAGS) \
    row(ID3D12GraphicsCommandList, ResolveSubresource, void, ID3D12Resource *, uint32_t, ID3D12Resource *, uint32_t, DXGI_FORMAT) \
    row(ID3D12GraphicsCommandList, IASetPrimitiveTopology, void, D3D_PRIMITIVE_TOPOLOGY) \
    row(ID3D12GraphicsCommandList, RSSetViewports, void, uint32_t, D3D12_VIEWPORT *) \
    row(ID3D12GraphicsCommandList, RSSetScissorRects, void, uint32_t, RECT *) row(ID3D12GraphicsCommandList, OMSetBlendFactor, void, float *) \
    row(ID3D12GraphicsCommandList, OMSetStencilRef, void, uint32_t) row(ID3D12GraphicsCommandList, SetPipelineState, void, ID3D12PipelineState *) \
    row(ID3D12GraphicsCommandList, ResourceBarrier, void, uint32_t, D3D12_RESOURCE_BARRIER *) \
    row(ID3D12GraphicsCommandList, ExecuteBundle, void, ID3D12GraphicsCommandList *) \
    row(ID3D12GraphicsCommandList, SetDescriptorHeaps, void, uint32_t, ID3D12DescriptorHeap **) \
    row(ID3D12GraphicsCommandList, SetComputeRootSignature, void, ID3D12RootSignature *) \
    row(ID3D12GraphicsCommandList, SetGraphicsRootSignature, void, ID3D12RootSignature *) \
    row(ID3D12GraphicsCommandList, SetComputeRootDescriptorTable, void, uint32_t, D3D12_GPU_DESCRIPTOR_HANDLE) \
    row(ID3D12GraphicsCommandList, SetGraphicsRootDescriptorTable, void, uint32_t, D3D12_GPU_DESCRIPTOR_HANDLE) \
    row(ID3D12GraphicsCommandList, SetComputeRoot32BitConstant, void, uint32_t, uint32_t, uint32_t) \
    row(ID3D12GraphicsCommandList, SetGraphicsRoot32BitConstant, void, uint32_t, uint32_t, uint32_t) \
    row(ID3D12GraphicsCommandList, SetComputeRoot32BitConstants, void, uint32_t, uint32_t, void *, uint32_t) \
    row(ID3D12GraphicsCommandList, SetGraphicsRoot32BitConstants, void, uint32_t, uint32_t, void *, uint32_t) \
    row(ID3D12GraphicsCommandList, SetComputeRootConstantBufferView, void, uint32_t, uint64_t) \
    row(ID3D12GraphicsCommandList, SetGraphicsRootConstantBufferView, void, uint32_t, uint64_t) \
    row(ID3D12GraphicsCommandList, SetComputeRootShaderResourceView, void, uint32_t, uint64_t) \
    row(ID3D12GraphicsCommandList, SetGraphicsRootShaderResourceView, void, uint32_t, uint64_t) \
    row(ID3D12GraphicsCommandList, SetComputeRootUnorderedAccessView, void, uint32_t, uint64_t) \
    row(ID3D12GraphicsCommandList, SetGraphicsRootUnorderedAccessView, void, uint32_t, uint64_t) \
    row(ID3D12GraphicsCommandList, IASetIndexBuffer, void, D3D12_INDEX_BUFFER_VIEW *) \
    row(ID3D12GraphicsCommandList, IASetVertexBuffers, void, uint32_t, uint32_t, D3D12_VERTEX_BUFFER_VIEW *) \
    row(ID3D12GraphicsCommandList, SOSetTargets, void, uint32_t, uint32_t, D3D12_STREAM_OUTPUT_BUFFER_VIEW *) \
    row(ID3D12GraphicsCommandList, OMSetRenderTargets, void, uint32_t, D3D12_CPU_DESCRIPTOR_HANDLE *, BOOL, D3D12_CPU_DESCRIPTOR_HANDLE *) \
    row(ID3D12GraphicsCommandList, ClearDepthStencilView, void, D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_CLEAR_FLAGS, float, uint8_t, uint32_t, RECT *) \
    row(ID3D12GraphicsCommandList, ClearRenderTargetView, void, D3D12_CPU_DESCRIPTOR_HANDLE, float *, uint32_t, RECT *) \
    row(ID3D12GraphicsCommandList, ClearUnorderedAccessViewUint, void, D3D12_GPU_DESCRIPTOR_HANDLE, D3D12_CPU_DESCRIPTOR_HANDLE, ID3D12Resource *, uint32_t *, uint32_t, RECT *) \
    row(ID3D12GraphicsCommandList, ClearUnorderedAccessViewFloat, void, D3D12_GPU_DESCRIPTOR_HANDLE, D3D12_CPU_DESCRIPTOR_HANDLE, ID3D12Resource *, float *, uint32_t, RECT *) \
    row(ID3D12GraphicsCommandList, DiscardResource, void, ID3D12Resource *, D3D12_DISCARD_REGION *) \
    row(ID3D12GraphicsCommandList, BeginQuery, void, ID3D12QueryHeap *, D3D12_QUERY_TYPE, uint32_t) \
    row(ID3D12GraphicsCommandList, EndQuery, void, ID3D12QueryHeap *, D3D12_QUERY_TYPE, uint32_t) \
    row(ID3D12GraphicsCommandList, ResolveQueryData, void, ID3D12QueryHeap *, D3D12_QUERY_TYPE, uint32_t, uint32_t, ID3D12Resource *, uint64_t) \
    row(ID3D12GraphicsCommandList, SetPredication, void, ID3D12Resource *, uint64_t, D3D12_PREDICATION_OP) \
    row(ID3D12GraphicsCommandList, SetMarker, void, uint32_t, void *, uint32_t) \
    row(ID3D12GraphicsCommandList, BeginEvent, void, uint32_t, void *, uint32_t) row(ID3D12GraphicsCommandList, EndEvent, void) \
    row(ID3D12GraphicsCommandList, ExecuteIndirect, void, ID3D12CommandSignature *, uint32_t, ID3D12Resource *, uint64_t, ID3D12Resource *, uint64_t) \
    row(ID3D12Object, GetPrivateData, HRESULT, GUID *, uint32_t *, void *) row(ID3D12Object, SetPrivateData, HRESULT, GUID *, uint32_t, void *) \
    row(ID3D12Object, SetPrivateDataInterface, HRESULT, GUID *, IUnknown *) row(ID3D12Object, SetName, HRESULT, PWSTR) \
    row(ID3D12PipelineState, GetCachedBlob, HRESULT, ID3DBlob **) row(ID3D12Resource, Map, HRESULT, uint32_t, D3D12_RANGE *, void **) \
    row(ID3D12Resource, Unmap, void, uint32_t, D3D12_RANGE *) row(ID3D12Resource, GetDesc, D3D12_RESOURCE_DESC *, D3D12_RESOURCE_DESC *) \
    row(ID3D12Resource, GetGPUVirtualAddress, uint64_t) \
    row(ID3D12Resource, WriteToSubresource, HRESULT, uint32_t, D3D12_BOX *, void *, uint32_t, uint32_t) \
    row(ID3D12Resource, ReadFromSubresource, HRESULT, void *, uint32_t, uint32_t, uint32_t, D3D12_BOX *) \
    row(ID3D12Resource, GetHeapProperties, HRESULT, D3D12_HEAP_PROPERTIES *, D3D12_HEAP_FLAGS *) \

#define EXPORTS_DIRECT3D_12(row) \
    row(D3D12CreateDevice, HRESULT, IUnknown *, D3D_FEATURE_LEVEL, GUID *, void **) \

#define STRUCTURES_DIRECT3D_12(size, field) \
    size(D3D12_DESCRIPTOR_HEAP_DESC) field(D3D12_DESCRIPTOR_HEAP_DESC, Type) field(D3D12_DESCRIPTOR_HEAP_DESC, NumDescriptors) \
    field(D3D12_DESCRIPTOR_HEAP_DESC, Flags) field(D3D12_DESCRIPTOR_HEAP_DESC, NodeMask) size(D3D12_COMMAND_QUEUE_DESC) \
    field(D3D12_COMMAND_QUEUE_DESC, Type) field(D3D12_COMMAND_QUEUE_DESC, Priority) field(D3D12_COMMAND_QUEUE_DESC, Flags) \
    field(D3D12_COMMAND_QUEUE_DESC, NodeMask) size(D3D12_SHADER_BYTECODE) field(D3D12_SHADER_BYTECODE, pShaderBytecode) \
    field(D3D12_SHADER_BYTECODE, BytecodeLength) size(D3D12_SO_DECLARATION_ENTRY) field(D3D12_SO_DECLARATION_ENTRY, Stream) \
    field(D3D12_SO_DECLARATION_ENTRY, SemanticName) field(D3D12_SO_DECLARATION_ENTRY, SemanticIndex) field(D3D12_SO_DECLARATION_ENTRY, StartComponent) \
    field(D3D12_SO_DECLARATION_ENTRY, ComponentCount) field(D3D12_SO_DECLARATION_ENTRY, OutputSlot) size(D3D12_STREAM_OUTPUT_DESC) \
    field(D3D12_STREAM_OUTPUT_DESC, pSODeclaration) field(D3D12_STREAM_OUTPUT_DESC, NumEntries) field(D3D12_STREAM_OUTPUT_DESC, pBufferStrides) \
    field(D3D12_STREAM_OUTPUT_DESC, NumStrides) field(D3D12_STREAM_OUTPUT_DESC, RasterizedStream) size(D3D12_RENDER_TARGET_BLEND_DESC) \
    field(D3D12_RENDER_TARGET_BLEND_DESC, BlendEnable) field(D3D12_RENDER_TARGET_BLEND_DESC, LogicOpEnable) \
    field(D3D12_RENDER_TARGET_BLEND_DESC, SrcBlend) field(D3D12_RENDER_TARGET_BLEND_DESC, DestBlend) field(D3D12_RENDER_TARGET_BLEND_DESC, BlendOp) \
    field(D3D12_RENDER_TARGET_BLEND_DESC, SrcBlendAlpha) field(D3D12_RENDER_TARGET_BLEND_DESC, DestBlendAlpha) \
    field(D3D12_RENDER_TARGET_BLEND_DESC, BlendOpAlpha) field(D3D12_RENDER_TARGET_BLEND_DESC, LogicOp) \
    field(D3D12_RENDER_TARGET_BLEND_DESC, RenderTargetWriteMask) size(D3D12_BLEND_DESC) field(D3D12_BLEND_DESC, AlphaToCoverageEnable) \
    field(D3D12_BLEND_DESC, IndependentBlendEnable) field(D3D12_BLEND_DESC, RenderTarget) size(D3D12_RASTERIZER_DESC) \
    field(D3D12_RASTERIZER_DESC, FillMode) field(D3D12_RASTERIZER_DESC, CullMode) field(D3D12_RASTERIZER_DESC, FrontCounterClockwise) \
    field(D3D12_RASTERIZER_DESC, DepthBias) field(D3D12_RASTERIZER_DESC, DepthBiasClamp) field(D3D12_RASTERIZER_DESC, SlopeScaledDepthBias) \
    field(D3D12_RASTERIZER_DESC, DepthClipEnable) field(D3D12_RASTERIZER_DESC, MultisampleEnable) field(D3D12_RASTERIZER_DESC, AntialiasedLineEnable) \
    field(D3D12_RASTERIZER_DESC, ForcedSampleCount) field(D3D12_RASTERIZER_DESC, ConservativeRaster) size(D3D12_DEPTH_STENCILOP_DESC) \
    field(D3D12_DEPTH_STENCILOP_DESC, StencilFailOp) field(D3D12_DEPTH_STENCILOP_DESC, StencilDepthFailOp) \
    field(D3D12_DEPTH_STENCILOP_DESC, StencilPassOp) field(D3D12_DEPTH_STENCILOP_DESC, StencilFunc) size(D3D12_DEPTH_STENCIL_DESC) \
    field(D3D12_DEPTH_STENCIL_DESC, DepthEnable) field(D3D12_DEPTH_STENCIL_DESC, DepthWriteMask) field(D3D12_DEPTH_STENCIL_DESC, DepthFunc) \
    field(D3D12_DEPTH_STENCIL_DESC, StencilEnable) field(D3D12_DEPTH_STENCIL_DESC, StencilReadMask) field(D3D12_DEPTH_STENCIL_DESC, StencilWriteMask) \
    field(D3D12_DEPTH_STENCIL_DESC, FrontFace) field(D3D12_DEPTH_STENCIL_DESC, BackFace) size(D3D12_INPUT_ELEMENT_DESC) \
    field(D3D12_INPUT_ELEMENT_DESC, SemanticName) field(D3D12_INPUT_ELEMENT_DESC, SemanticIndex) field(D3D12_INPUT_ELEMENT_DESC, Format) \
    field(D3D12_INPUT_ELEMENT_DESC, InputSlot) field(D3D12_INPUT_ELEMENT_DESC, AlignedByteOffset) field(D3D12_INPUT_ELEMENT_DESC, InputSlotClass) \
    field(D3D12_INPUT_ELEMENT_DESC, InstanceDataStepRate) size(D3D12_INPUT_LAYOUT_DESC) field(D3D12_INPUT_LAYOUT_DESC, pInputElementDescs) \
    field(D3D12_INPUT_LAYOUT_DESC, NumElements) size(DXGI_SAMPLE_DESC) field(DXGI_SAMPLE_DESC, Count) field(DXGI_SAMPLE_DESC, Quality) \
    size(D3D12_CACHED_PIPELINE_STATE) field(D3D12_CACHED_PIPELINE_STATE, pCachedBlob) field(D3D12_CACHED_PIPELINE_STATE, CachedBlobSizeInBytes) \
    size(D3D12_GRAPHICS_PIPELINE_STATE_DESC) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, pRootSignature) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, VS) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, PS) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, DS) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, HS) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, GS) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, StreamOutput) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, BlendState) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, SampleMask) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, RasterizerState) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, DepthStencilState) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, InputLayout) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, IBStripCutValue) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, PrimitiveTopologyType) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, NumRenderTargets) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, RTVFormats) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, DSVFormat) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, SampleDesc) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, NodeMask) \
    field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, CachedPSO) field(D3D12_GRAPHICS_PIPELINE_STATE_DESC, Flags) size(D3D12_COMPUTE_PIPELINE_STATE_DESC) \
    field(D3D12_COMPUTE_PIPELINE_STATE_DESC, pRootSignature) field(D3D12_COMPUTE_PIPELINE_STATE_DESC, CS) \
    field(D3D12_COMPUTE_PIPELINE_STATE_DESC, NodeMask) field(D3D12_COMPUTE_PIPELINE_STATE_DESC, CachedPSO) \
    field(D3D12_COMPUTE_PIPELINE_STATE_DESC, Flags) size(D3D12_BUFFER_SRV) field(D3D12_BUFFER_SRV, FirstElement) field(D3D12_BUFFER_SRV, NumElements) \
    field(D3D12_BUFFER_SRV, StructureByteStride) field(D3D12_BUFFER_SRV, Flags) size(D3D12_TEX1D_SRV) field(D3D12_TEX1D_SRV, MostDetailedMip) \
    field(D3D12_TEX1D_SRV, MipLevels) field(D3D12_TEX1D_SRV, ResourceMinLODClamp) size(D3D12_TEX1D_ARRAY_SRV) \
    field(D3D12_TEX1D_ARRAY_SRV, MostDetailedMip) field(D3D12_TEX1D_ARRAY_SRV, MipLevels) field(D3D12_TEX1D_ARRAY_SRV, FirstArraySlice) \
    field(D3D12_TEX1D_ARRAY_SRV, ArraySize) field(D3D12_TEX1D_ARRAY_SRV, ResourceMinLODClamp) size(D3D12_TEX2D_SRV) \
    field(D3D12_TEX2D_SRV, MostDetailedMip) field(D3D12_TEX2D_SRV, MipLevels) field(D3D12_TEX2D_SRV, PlaneSlice) \
    field(D3D12_TEX2D_SRV, ResourceMinLODClamp) size(D3D12_TEX2D_ARRAY_SRV) field(D3D12_TEX2D_ARRAY_SRV, MostDetailedMip) \
    field(D3D12_TEX2D_ARRAY_SRV, MipLevels) field(D3D12_TEX2D_ARRAY_SRV, FirstArraySlice) field(D3D12_TEX2D_ARRAY_SRV, ArraySize) \
    field(D3D12_TEX2D_ARRAY_SRV, PlaneSlice) field(D3D12_TEX2D_ARRAY_SRV, ResourceMinLODClamp) size(D3D12_TEX2DMS_SRV) \
    field(D3D12_TEX2DMS_SRV, UnusedField_NothingToDefine) size(D3D12_TEX2DMS_ARRAY_SRV) field(D3D12_TEX2DMS_ARRAY_SRV, FirstArraySlice) \
    field(D3D12_TEX2DMS_ARRAY_SRV, ArraySize) size(D3D12_TEX3D_SRV) field(D3D12_TEX3D_SRV, MostDetailedMip) field(D3D12_TEX3D_SRV, MipLevels) \
    field(D3D12_TEX3D_SRV, ResourceMinLODClamp) size(D3D12_TEXCUBE_SRV) field(D3D12_TEXCUBE_SRV, MostDetailedMip) field(D3D12_TEXCUBE_SRV, MipLevels) \
    field(D3D12_TEXCUBE_SRV, ResourceMinLODClamp) size(D3D12_TEXCUBE_ARRAY_SRV) field(D3D12_TEXCUBE_ARRAY_SRV, MostDetailedMip) \
    field(D3D12_TEXCUBE_ARRAY_SRV, MipLevels) field(D3D12_TEXCUBE_ARRAY_SRV, First2DArrayFace) field(D3D12_TEXCUBE_ARRAY_SRV, NumCubes) \
    field(D3D12_TEXCUBE_ARRAY_SRV, ResourceMinLODClamp) size(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV) \
    field(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV, Location) size(D3D12_SHADER_RESOURCE_VIEW_DESC) field(D3D12_SHADER_RESOURCE_VIEW_DESC, Format) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, ViewDimension) field(D3D12_SHADER_RESOURCE_VIEW_DESC, Shader4ComponentMapping) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, Buffer) field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture1D) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture1DArray) field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2D) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2DArray) field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2DMS) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2DMSArray) field(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture3D) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, TextureCube) field(D3D12_SHADER_RESOURCE_VIEW_DESC, TextureCubeArray) \
    field(D3D12_SHADER_RESOURCE_VIEW_DESC, RaytracingAccelerationStructure) size(D3D12_BUFFER_RTV) field(D3D12_BUFFER_RTV, FirstElement) \
    field(D3D12_BUFFER_RTV, NumElements) size(D3D12_TEX1D_RTV) field(D3D12_TEX1D_RTV, MipSlice) size(D3D12_TEX1D_ARRAY_RTV) \
    field(D3D12_TEX1D_ARRAY_RTV, MipSlice) field(D3D12_TEX1D_ARRAY_RTV, FirstArraySlice) field(D3D12_TEX1D_ARRAY_RTV, ArraySize) size(D3D12_TEX2D_RTV) \
    field(D3D12_TEX2D_RTV, MipSlice) field(D3D12_TEX2D_RTV, PlaneSlice) size(D3D12_TEX2D_ARRAY_RTV) field(D3D12_TEX2D_ARRAY_RTV, MipSlice) \
    field(D3D12_TEX2D_ARRAY_RTV, FirstArraySlice) field(D3D12_TEX2D_ARRAY_RTV, ArraySize) field(D3D12_TEX2D_ARRAY_RTV, PlaneSlice) \
    size(D3D12_TEX2DMS_RTV) field(D3D12_TEX2DMS_RTV, UnusedField_NothingToDefine) size(D3D12_TEX2DMS_ARRAY_RTV) \
    field(D3D12_TEX2DMS_ARRAY_RTV, FirstArraySlice) field(D3D12_TEX2DMS_ARRAY_RTV, ArraySize) size(D3D12_TEX3D_RTV) field(D3D12_TEX3D_RTV, MipSlice) \
    field(D3D12_TEX3D_RTV, FirstWSlice) field(D3D12_TEX3D_RTV, WSize) size(D3D12_RENDER_TARGET_VIEW_DESC) field(D3D12_RENDER_TARGET_VIEW_DESC, Format) \
    field(D3D12_RENDER_TARGET_VIEW_DESC, ViewDimension) field(D3D12_RENDER_TARGET_VIEW_DESC, Buffer) field(D3D12_RENDER_TARGET_VIEW_DESC, Texture1D) \
    field(D3D12_RENDER_TARGET_VIEW_DESC, Texture1DArray) field(D3D12_RENDER_TARGET_VIEW_DESC, Texture2D) \
    field(D3D12_RENDER_TARGET_VIEW_DESC, Texture2DArray) field(D3D12_RENDER_TARGET_VIEW_DESC, Texture2DMS) \
    field(D3D12_RENDER_TARGET_VIEW_DESC, Texture2DMSArray) field(D3D12_RENDER_TARGET_VIEW_DESC, Texture3D) size(D3D12_HEAP_PROPERTIES) \
    field(D3D12_HEAP_PROPERTIES, Type) field(D3D12_HEAP_PROPERTIES, CPUPageProperty) field(D3D12_HEAP_PROPERTIES, MemoryPoolPreference) \
    field(D3D12_HEAP_PROPERTIES, CreationNodeMask) field(D3D12_HEAP_PROPERTIES, VisibleNodeMask) size(D3D12_RESOURCE_DESC) \
    field(D3D12_RESOURCE_DESC, Dimension) field(D3D12_RESOURCE_DESC, Alignment) field(D3D12_RESOURCE_DESC, Width) field(D3D12_RESOURCE_DESC, Height) \
    field(D3D12_RESOURCE_DESC, DepthOrArraySize) field(D3D12_RESOURCE_DESC, MipLevels) field(D3D12_RESOURCE_DESC, Format) \
    field(D3D12_RESOURCE_DESC, SampleDesc) field(D3D12_RESOURCE_DESC, Layout) field(D3D12_RESOURCE_DESC, Flags) size(D3D12_DEPTH_STENCIL_VALUE) \
    field(D3D12_DEPTH_STENCIL_VALUE, Depth) field(D3D12_DEPTH_STENCIL_VALUE, Stencil) size(D3D12_CLEAR_VALUE) field(D3D12_CLEAR_VALUE, Format) \
    field(D3D12_CLEAR_VALUE, Color) field(D3D12_CLEAR_VALUE, DepthStencil) size(D3D12_SUBRESOURCE_FOOTPRINT) \
    field(D3D12_SUBRESOURCE_FOOTPRINT, Format) field(D3D12_SUBRESOURCE_FOOTPRINT, Width) field(D3D12_SUBRESOURCE_FOOTPRINT, Height) \
    field(D3D12_SUBRESOURCE_FOOTPRINT, Depth) field(D3D12_SUBRESOURCE_FOOTPRINT, RowPitch) size(D3D12_PLACED_SUBRESOURCE_FOOTPRINT) \
    field(D3D12_PLACED_SUBRESOURCE_FOOTPRINT, Offset) field(D3D12_PLACED_SUBRESOURCE_FOOTPRINT, Footprint) size(D3D12_QUERY_HEAP_DESC) \
    field(D3D12_QUERY_HEAP_DESC, Type) field(D3D12_QUERY_HEAP_DESC, Count) field(D3D12_QUERY_HEAP_DESC, NodeMask) size(D3D12_TEXTURE_COPY_LOCATION) \
    field(D3D12_TEXTURE_COPY_LOCATION, pResource) field(D3D12_TEXTURE_COPY_LOCATION, Type) field(D3D12_TEXTURE_COPY_LOCATION, PlacedFootprint) \
    field(D3D12_TEXTURE_COPY_LOCATION, SubresourceIndex) size(D3D12_BOX) field(D3D12_BOX, left) field(D3D12_BOX, top) field(D3D12_BOX, front) \
    field(D3D12_BOX, right) field(D3D12_BOX, bottom) field(D3D12_BOX, back) size(D3D12_RESOURCE_TRANSITION_BARRIER) \
    field(D3D12_RESOURCE_TRANSITION_BARRIER, pResource) field(D3D12_RESOURCE_TRANSITION_BARRIER, Subresource) \
    field(D3D12_RESOURCE_TRANSITION_BARRIER, StateBefore) field(D3D12_RESOURCE_TRANSITION_BARRIER, StateAfter) size(D3D12_RESOURCE_ALIASING_BARRIER) \
    field(D3D12_RESOURCE_ALIASING_BARRIER, pResourceBefore) field(D3D12_RESOURCE_ALIASING_BARRIER, pResourceAfter) size(D3D12_RESOURCE_UAV_BARRIER) \
    field(D3D12_RESOURCE_UAV_BARRIER, pResource) size(D3D12_RESOURCE_BARRIER) field(D3D12_RESOURCE_BARRIER, Type) field(D3D12_RESOURCE_BARRIER, Flags) \
    field(D3D12_RESOURCE_BARRIER, Transition) field(D3D12_RESOURCE_BARRIER, Aliasing) field(D3D12_RESOURCE_BARRIER, UAV) size(D3D12_INDEX_BUFFER_VIEW) \
    field(D3D12_INDEX_BUFFER_VIEW, BufferLocation) field(D3D12_INDEX_BUFFER_VIEW, SizeInBytes) field(D3D12_INDEX_BUFFER_VIEW, Format) \
    size(D3D12_VERTEX_BUFFER_VIEW) field(D3D12_VERTEX_BUFFER_VIEW, BufferLocation) field(D3D12_VERTEX_BUFFER_VIEW, SizeInBytes) \
    field(D3D12_VERTEX_BUFFER_VIEW, StrideInBytes) size(D3D12_STREAM_OUTPUT_BUFFER_VIEW) field(D3D12_STREAM_OUTPUT_BUFFER_VIEW, BufferLocation) \
    field(D3D12_STREAM_OUTPUT_BUFFER_VIEW, SizeInBytes) field(D3D12_STREAM_OUTPUT_BUFFER_VIEW, BufferFilledSizeLocation) size(RECT) field(RECT, left) \
    field(RECT, top) field(RECT, right) field(RECT, bottom) size(D3D12_RANGE) field(D3D12_RANGE, Begin) field(D3D12_RANGE, End) \

#define FIELDS_DIRECT3D_12(row) \
    row(D3D12_AUTO_BREADCRUMB_NODE, pCommandListDebugNameA, uint8_t *) row(D3D12_AUTO_BREADCRUMB_NODE, pCommandListDebugNameW, PWSTR) \
    row(D3D12_AUTO_BREADCRUMB_NODE, pCommandQueueDebugNameA, uint8_t *) row(D3D12_AUTO_BREADCRUMB_NODE, pCommandQueueDebugNameW, PWSTR) \
    row(D3D12_AUTO_BREADCRUMB_NODE, pCommandList, ID3D12GraphicsCommandList *) row(D3D12_AUTO_BREADCRUMB_NODE, pCommandQueue, ID3D12CommandQueue *) \
    row(D3D12_AUTO_BREADCRUMB_NODE, BreadcrumbCount, uint32_t) row(D3D12_AUTO_BREADCRUMB_NODE, pLastBreadcrumbValue, uint32_t *) \
    row(D3D12_AUTO_BREADCRUMB_NODE, pCommandHistory, D3D12_AUTO_BREADCRUMB_OP *) row(D3D12_AUTO_BREADCRUMB_NODE, pNext, D3D12_AUTO_BREADCRUMB_NODE *) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandListDebugNameA, uint8_t *) row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandListDebugNameW, PWSTR) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandQueueDebugNameA, uint8_t *) row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandQueueDebugNameW, PWSTR) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandList, ID3D12GraphicsCommandList *) row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandQueue, ID3D12CommandQueue *) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, BreadcrumbCount, uint32_t) row(D3D12_AUTO_BREADCRUMB_NODE1, pLastBreadcrumbValue, uint32_t *) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, pCommandHistory, D3D12_AUTO_BREADCRUMB_OP *) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, pNext, D3D12_AUTO_BREADCRUMB_NODE1 *) row(D3D12_AUTO_BREADCRUMB_NODE1, BreadcrumbContextsCount, uint32_t) \
    row(D3D12_AUTO_BREADCRUMB_NODE1, pBreadcrumbContexts, D3D12_DRED_BREADCRUMB_CONTEXT *) row(D3D12_BARRIER_GROUP, Type, D3D12_BARRIER_TYPE) \
    row(D3D12_BARRIER_GROUP, NumBarriers, uint32_t) row(D3D12_BARRIER_GROUP, pGlobalBarriers, D3D12_GLOBAL_BARRIER *) \
    row(D3D12_BARRIER_GROUP, pTextureBarriers, D3D12_TEXTURE_BARRIER *) row(D3D12_BARRIER_GROUP, pBufferBarriers, D3D12_BUFFER_BARRIER *) \
    row(D3D12_BARRIER_SUBRESOURCE_RANGE, IndexOrFirstMipLevel, uint32_t) row(D3D12_BARRIER_SUBRESOURCE_RANGE, NumMipLevels, uint32_t) \
    row(D3D12_BARRIER_SUBRESOURCE_RANGE, FirstArraySlice, uint32_t) row(D3D12_BARRIER_SUBRESOURCE_RANGE, NumArraySlices, uint32_t) \
    row(D3D12_BARRIER_SUBRESOURCE_RANGE, FirstPlane, uint32_t) row(D3D12_BARRIER_SUBRESOURCE_RANGE, NumPlanes, uint32_t) \
    row(D3D12_BLEND_DESC, AlphaToCoverageEnable, BOOL) row(D3D12_BLEND_DESC, IndependentBlendEnable, BOOL) \
    row(D3D12_BLEND_DESC, RenderTarget, D3D12_RENDER_TARGET_BLEND_DESC [8]) row(D3D12_BOX, left, uint32_t) row(D3D12_BOX, top, uint32_t) \
    row(D3D12_BOX, front, uint32_t) row(D3D12_BOX, right, uint32_t) row(D3D12_BOX, bottom, uint32_t) row(D3D12_BOX, back, uint32_t) \
    row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pLocalRootArgumentsTableIndex, uint32_t *) \
    row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pProgramEntry, BOOL *) row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pNewName, D3D12_NODE_ID *) \
    row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pShareInputOf, D3D12_NODE_ID *) row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pDispatchGrid, uint32_t *) \
    row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pMaxDispatchGrid, uint32_t *) row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, NumOutputOverrides, uint32_t) \
    row(D3D12_BROADCASTING_LAUNCH_OVERRIDES, pOutputOverrides, D3D12_NODE_OUTPUT_OVERRIDES *) \
    row(D3D12_BUFFER_BARRIER, SyncBefore, D3D12_BARRIER_SYNC) row(D3D12_BUFFER_BARRIER, SyncAfter, D3D12_BARRIER_SYNC) \
    row(D3D12_BUFFER_BARRIER, AccessBefore, D3D12_BARRIER_ACCESS) row(D3D12_BUFFER_BARRIER, AccessAfter, D3D12_BARRIER_ACCESS) \
    row(D3D12_BUFFER_BARRIER, pResource, ID3D12Resource *) row(D3D12_BUFFER_BARRIER, Offset, uint64_t) row(D3D12_BUFFER_BARRIER, Size, uint64_t) \
    row(D3D12_BUFFER_RTV, FirstElement, uint64_t) row(D3D12_BUFFER_RTV, NumElements, uint32_t) row(D3D12_BUFFER_SRV, FirstElement, uint64_t) \
    row(D3D12_BUFFER_SRV, NumElements, uint32_t) row(D3D12_BUFFER_SRV, StructureByteStride, uint32_t) \
    row(D3D12_BUFFER_SRV, Flags, D3D12_BUFFER_SRV_FLAGS) row(D3D12_BUFFER_UAV, FirstElement, uint64_t) row(D3D12_BUFFER_UAV, NumElements, uint32_t) \
    row(D3D12_BUFFER_UAV, StructureByteStride, uint32_t) row(D3D12_BUFFER_UAV, CounterOffsetInBytes, uint64_t) \
    row(D3D12_BUFFER_UAV, Flags, D3D12_BUFFER_UAV_FLAGS) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC, DestAccelerationStructureData, uint64_t) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC, Inputs, D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC, SourceAccelerationStructureData, uint64_t) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC, ScratchAccelerationStructureData, uint64_t) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, Type, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, Flags, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, NumDescs, uint32_t) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, DescsLayout, D3D12_ELEMENTS_LAYOUT) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, InstanceDescs, uint64_t) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, pGeometryDescs, D3D12_RAYTRACING_GEOMETRY_DESC *) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS, ppGeometryDescs, D3D12_RAYTRACING_GEOMETRY_DESC **) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_TOOLS_VISUALIZATION_HEADER, Type, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE) \
    row(D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_TOOLS_VISUALIZATION_HEADER, NumDescs, uint32_t) \
    row(D3D12_CACHED_PIPELINE_STATE, pCachedBlob, void *) row(D3D12_CACHED_PIPELINE_STATE, CachedBlobSizeInBytes, uintptr_t) \
    row(D3D12_CLEAR_VALUE, Format, DXGI_FORMAT) row(D3D12_CLEAR_VALUE, Color, float [4]) \
    row(D3D12_CLEAR_VALUE, DepthStencil, D3D12_DEPTH_STENCIL_VALUE) row(D3D12_COALESCING_LAUNCH_OVERRIDES, pLocalRootArgumentsTableIndex, uint32_t *) \
    row(D3D12_COALESCING_LAUNCH_OVERRIDES, pProgramEntry, BOOL *) row(D3D12_COALESCING_LAUNCH_OVERRIDES, pNewName, D3D12_NODE_ID *) \
    row(D3D12_COALESCING_LAUNCH_OVERRIDES, pShareInputOf, D3D12_NODE_ID *) row(D3D12_COALESCING_LAUNCH_OVERRIDES, NumOutputOverrides, uint32_t) \
    row(D3D12_COALESCING_LAUNCH_OVERRIDES, pOutputOverrides, D3D12_NODE_OUTPUT_OVERRIDES *) \
    row(D3D12_COMMAND_QUEUE_DESC, Type, D3D12_COMMAND_LIST_TYPE) row(D3D12_COMMAND_QUEUE_DESC, Priority, int32_t) \
    row(D3D12_COMMAND_QUEUE_DESC, Flags, D3D12_COMMAND_QUEUE_FLAGS) row(D3D12_COMMAND_QUEUE_DESC, NodeMask, uint32_t) \
    row(D3D12_COMMAND_SIGNATURE_DESC, ByteStride, uint32_t) row(D3D12_COMMAND_SIGNATURE_DESC, NumArgumentDescs, uint32_t) \
    row(D3D12_COMMAND_SIGNATURE_DESC, pArgumentDescs, D3D12_INDIRECT_ARGUMENT_DESC *) row(D3D12_COMMAND_SIGNATURE_DESC, NodeMask, uint32_t) \
    row(D3D12_COMMON_COMPUTE_NODE_OVERRIDES, pLocalRootArgumentsTableIndex, uint32_t *) \
    row(D3D12_COMMON_COMPUTE_NODE_OVERRIDES, pProgramEntry, BOOL *) row(D3D12_COMMON_COMPUTE_NODE_OVERRIDES, pNewName, D3D12_NODE_ID *) \
    row(D3D12_COMMON_COMPUTE_NODE_OVERRIDES, pShareInputOf, D3D12_NODE_ID *) row(D3D12_COMMON_COMPUTE_NODE_OVERRIDES, NumOutputOverrides, uint32_t) \
    row(D3D12_COMMON_COMPUTE_NODE_OVERRIDES, pOutputOverrides, D3D12_NODE_OUTPUT_OVERRIDES *) \
    row(D3D12_COMPUTE_PIPELINE_STATE_DESC, pRootSignature, ID3D12RootSignature *) row(D3D12_COMPUTE_PIPELINE_STATE_DESC, CS, D3D12_SHADER_BYTECODE) \
    row(D3D12_COMPUTE_PIPELINE_STATE_DESC, NodeMask, uint32_t) row(D3D12_COMPUTE_PIPELINE_STATE_DESC, CachedPSO, D3D12_CACHED_PIPELINE_STATE) \
    row(D3D12_COMPUTE_PIPELINE_STATE_DESC, Flags, D3D12_PIPELINE_STATE_FLAGS) row(D3D12_CONSTANT_BUFFER_VIEW_DESC, BufferLocation, uint64_t) \
    row(D3D12_CONSTANT_BUFFER_VIEW_DESC, SizeInBytes, uint32_t) row(D3D12_CPU_DESCRIPTOR_HANDLE, ptr, uintptr_t) \
    row(D3D12_DEBUG_COMMAND_LIST_GPU_BASED_VALIDATION_SETTINGS, ShaderPatchMode, D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE) \
    row(D3D12_DEBUG_DEVICE_GPU_BASED_VALIDATION_SETTINGS, MaxMessagesPerCommandList, uint32_t) \
    row(D3D12_DEBUG_DEVICE_GPU_BASED_VALIDATION_SETTINGS, DefaultShaderPatchMode, D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE) \
    row(D3D12_DEBUG_DEVICE_GPU_BASED_VALIDATION_SETTINGS, PipelineStateCreateFlags, D3D12_GPU_BASED_VALIDATION_PIPELINE_STATE_CREATE_FLAGS) \
    row(D3D12_DEBUG_DEVICE_GPU_SLOWDOWN_PERFORMANCE_FACTOR, SlowdownFactor, float) row(D3D12_DEPTH_STENCILOP_DESC, StencilFailOp, D3D12_STENCIL_OP) \
    row(D3D12_DEPTH_STENCILOP_DESC, StencilDepthFailOp, D3D12_STENCIL_OP) row(D3D12_DEPTH_STENCILOP_DESC, StencilPassOp, D3D12_STENCIL_OP) \
    row(D3D12_DEPTH_STENCILOP_DESC, StencilFunc, D3D12_COMPARISON_FUNC) row(D3D12_DEPTH_STENCILOP_DESC1, StencilFailOp, D3D12_STENCIL_OP) \
    row(D3D12_DEPTH_STENCILOP_DESC1, StencilDepthFailOp, D3D12_STENCIL_OP) row(D3D12_DEPTH_STENCILOP_DESC1, StencilPassOp, D3D12_STENCIL_OP) \
    row(D3D12_DEPTH_STENCILOP_DESC1, StencilFunc, D3D12_COMPARISON_FUNC) row(D3D12_DEPTH_STENCILOP_DESC1, StencilReadMask, uint8_t) \
    row(D3D12_DEPTH_STENCILOP_DESC1, StencilWriteMask, uint8_t) row(D3D12_DEPTH_STENCIL_DESC, DepthEnable, BOOL) \
    row(D3D12_DEPTH_STENCIL_DESC, DepthWriteMask, D3D12_DEPTH_WRITE_MASK) row(D3D12_DEPTH_STENCIL_DESC, DepthFunc, D3D12_COMPARISON_FUNC) \
    row(D3D12_DEPTH_STENCIL_DESC, StencilEnable, BOOL) row(D3D12_DEPTH_STENCIL_DESC, StencilReadMask, uint8_t) \
    row(D3D12_DEPTH_STENCIL_DESC, StencilWriteMask, uint8_t) row(D3D12_DEPTH_STENCIL_DESC, FrontFace, D3D12_DEPTH_STENCILOP_DESC) \
    row(D3D12_DEPTH_STENCIL_DESC, BackFace, D3D12_DEPTH_STENCILOP_DESC) row(D3D12_DEPTH_STENCIL_DESC1, DepthEnable, BOOL) \
    row(D3D12_DEPTH_STENCIL_DESC1, DepthWriteMask, D3D12_DEPTH_WRITE_MASK) row(D3D12_DEPTH_STENCIL_DESC1, DepthFunc, D3D12_COMPARISON_FUNC) \
    row(D3D12_DEPTH_STENCIL_DESC1, StencilEnable, BOOL) row(D3D12_DEPTH_STENCIL_DESC1, StencilReadMask, uint8_t) \
    row(D3D12_DEPTH_STENCIL_DESC1, StencilWriteMask, uint8_t) row(D3D12_DEPTH_STENCIL_DESC1, FrontFace, D3D12_DEPTH_STENCILOP_DESC) \
    row(D3D12_DEPTH_STENCIL_DESC1, BackFace, D3D12_DEPTH_STENCILOP_DESC) row(D3D12_DEPTH_STENCIL_DESC1, DepthBoundsTestEnable, BOOL) \
    row(D3D12_DEPTH_STENCIL_DESC2, DepthEnable, BOOL) row(D3D12_DEPTH_STENCIL_DESC2, DepthWriteMask, D3D12_DEPTH_WRITE_MASK) \
    row(D3D12_DEPTH_STENCIL_DESC2, DepthFunc, D3D12_COMPARISON_FUNC) row(D3D12_DEPTH_STENCIL_DESC2, StencilEnable, BOOL) \
    row(D3D12_DEPTH_STENCIL_DESC2, FrontFace, D3D12_DEPTH_STENCILOP_DESC1) row(D3D12_DEPTH_STENCIL_DESC2, BackFace, D3D12_DEPTH_STENCILOP_DESC1) \
    row(D3D12_DEPTH_STENCIL_DESC2, DepthBoundsTestEnable, BOOL) row(D3D12_DEPTH_STENCIL_FORMAT, DepthStencilFormat, DXGI_FORMAT) \
    row(D3D12_DEPTH_STENCIL_VALUE, Depth, float) row(D3D12_DEPTH_STENCIL_VALUE, Stencil, uint8_t) \
    row(D3D12_DEPTH_STENCIL_VIEW_DESC, Format, DXGI_FORMAT) row(D3D12_DEPTH_STENCIL_VIEW_DESC, ViewDimension, D3D12_DSV_DIMENSION) \
    row(D3D12_DEPTH_STENCIL_VIEW_DESC, Flags, D3D12_DSV_FLAGS) row(D3D12_DEPTH_STENCIL_VIEW_DESC, Texture1D, D3D12_TEX1D_DSV) \
    row(D3D12_DEPTH_STENCIL_VIEW_DESC, Texture1DArray, D3D12_TEX1D_ARRAY_DSV) row(D3D12_DEPTH_STENCIL_VIEW_DESC, Texture2D, D3D12_TEX2D_DSV) \
    row(D3D12_DEPTH_STENCIL_VIEW_DESC, Texture2DArray, D3D12_TEX2D_ARRAY_DSV) row(D3D12_DEPTH_STENCIL_VIEW_DESC, Texture2DMS, D3D12_TEX2DMS_DSV) \
    row(D3D12_DEPTH_STENCIL_VIEW_DESC, Texture2DMSArray, D3D12_TEX2DMS_ARRAY_DSV) row(D3D12_DESCRIPTOR_HEAP_DESC, Type, D3D12_DESCRIPTOR_HEAP_TYPE) \
    row(D3D12_DESCRIPTOR_HEAP_DESC, NumDescriptors, uint32_t) row(D3D12_DESCRIPTOR_HEAP_DESC, Flags, D3D12_DESCRIPTOR_HEAP_FLAGS) \
    row(D3D12_DESCRIPTOR_HEAP_DESC, NodeMask, uint32_t) row(D3D12_DESCRIPTOR_RANGE, RangeType, D3D12_DESCRIPTOR_RANGE_TYPE) \
    row(D3D12_DESCRIPTOR_RANGE, NumDescriptors, uint32_t) row(D3D12_DESCRIPTOR_RANGE, BaseShaderRegister, uint32_t) \
    row(D3D12_DESCRIPTOR_RANGE, RegisterSpace, uint32_t) row(D3D12_DESCRIPTOR_RANGE, OffsetInDescriptorsFromTableStart, uint32_t) \
    row(D3D12_DESCRIPTOR_RANGE1, RangeType, D3D12_DESCRIPTOR_RANGE_TYPE) row(D3D12_DESCRIPTOR_RANGE1, NumDescriptors, uint32_t) \
    row(D3D12_DESCRIPTOR_RANGE1, BaseShaderRegister, uint32_t) row(D3D12_DESCRIPTOR_RANGE1, RegisterSpace, uint32_t) \
    row(D3D12_DESCRIPTOR_RANGE1, Flags, D3D12_DESCRIPTOR_RANGE_FLAGS) row(D3D12_DESCRIPTOR_RANGE1, OffsetInDescriptorsFromTableStart, uint32_t) \
    row(D3D12_DEVICE_CONFIGURATION_DESC, Flags, D3D12_DEVICE_FLAGS) row(D3D12_DEVICE_CONFIGURATION_DESC, GpuBasedValidationFlags, uint32_t) \
    row(D3D12_DEVICE_CONFIGURATION_DESC, SDKVersion, uint32_t) row(D3D12_DEVICE_CONFIGURATION_DESC, NumEnabledExperimentalFeatures, uint32_t) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA, Flags, D3D12_DRED_FLAGS) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA, pHeadAutoBreadcrumbNode, D3D12_AUTO_BREADCRUMB_NODE *) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA1, DeviceRemovedReason, HRESULT) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA1, AutoBreadcrumbsOutput, D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA1, PageFaultOutput, D3D12_DRED_PAGE_FAULT_OUTPUT) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA2, DeviceRemovedReason, HRESULT) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA2, AutoBreadcrumbsOutput, D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT1) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA2, PageFaultOutput, D3D12_DRED_PAGE_FAULT_OUTPUT1) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA3, DeviceRemovedReason, HRESULT) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA3, AutoBreadcrumbsOutput, D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT1) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA3, PageFaultOutput, D3D12_DRED_PAGE_FAULT_OUTPUT2) \
    row(D3D12_DEVICE_REMOVED_EXTENDED_DATA3, DeviceState, D3D12_DRED_DEVICE_STATE) row(D3D12_DISCARD_REGION, NumRects, uint32_t) \
    row(D3D12_DISCARD_REGION, pRects, RECT *) row(D3D12_DISCARD_REGION, FirstSubresource, uint32_t) \
    row(D3D12_DISCARD_REGION, NumSubresources, uint32_t) row(D3D12_DISPATCH_ARGUMENTS, ThreadGroupCountX, uint32_t) \
    row(D3D12_DISPATCH_ARGUMENTS, ThreadGroupCountY, uint32_t) row(D3D12_DISPATCH_ARGUMENTS, ThreadGroupCountZ, uint32_t) \
    row(D3D12_DISPATCH_GRAPH_DESC, Mode, D3D12_DISPATCH_MODE) row(D3D12_DISPATCH_GRAPH_DESC, NodeCPUInput, D3D12_NODE_CPU_INPUT) \
    row(D3D12_DISPATCH_GRAPH_DESC, NodeGPUInput, uint64_t) row(D3D12_DISPATCH_GRAPH_DESC, MultiNodeCPUInput, D3D12_MULTI_NODE_CPU_INPUT) \
    row(D3D12_DISPATCH_GRAPH_DESC, MultiNodeGPUInput, uint64_t) row(D3D12_DISPATCH_MESH_ARGUMENTS, ThreadGroupCountX, uint32_t) \
    row(D3D12_DISPATCH_MESH_ARGUMENTS, ThreadGroupCountY, uint32_t) row(D3D12_DISPATCH_MESH_ARGUMENTS, ThreadGroupCountZ, uint32_t) \
    row(D3D12_DISPATCH_RAYS_DESC, RayGenerationShaderRecord, D3D12_GPU_VIRTUAL_ADDRESS_RANGE) \
    row(D3D12_DISPATCH_RAYS_DESC, MissShaderTable, D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE) \
    row(D3D12_DISPATCH_RAYS_DESC, HitGroupTable, D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE) \
    row(D3D12_DISPATCH_RAYS_DESC, CallableShaderTable, D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE) row(D3D12_DISPATCH_RAYS_DESC, Width, uint32_t) \
    row(D3D12_DISPATCH_RAYS_DESC, Height, uint32_t) row(D3D12_DISPATCH_RAYS_DESC, Depth, uint32_t) \
    row(D3D12_DRAW_ARGUMENTS, VertexCountPerInstance, uint32_t) row(D3D12_DRAW_ARGUMENTS, InstanceCount, uint32_t) \
    row(D3D12_DRAW_ARGUMENTS, StartVertexLocation, uint32_t) row(D3D12_DRAW_ARGUMENTS, StartInstanceLocation, uint32_t) \
    row(D3D12_DRAW_INDEXED_ARGUMENTS, IndexCountPerInstance, uint32_t) row(D3D12_DRAW_INDEXED_ARGUMENTS, InstanceCount, uint32_t) \
    row(D3D12_DRAW_INDEXED_ARGUMENTS, StartIndexLocation, uint32_t) row(D3D12_DRAW_INDEXED_ARGUMENTS, BaseVertexLocation, int32_t) \
    row(D3D12_DRAW_INDEXED_ARGUMENTS, StartInstanceLocation, uint32_t) row(D3D12_DRED_ALLOCATION_NODE, ObjectNameA, uint8_t *) \
    row(D3D12_DRED_ALLOCATION_NODE, ObjectNameW, PWSTR) row(D3D12_DRED_ALLOCATION_NODE, AllocationType, D3D12_DRED_ALLOCATION_TYPE) \
    row(D3D12_DRED_ALLOCATION_NODE, pNext, D3D12_DRED_ALLOCATION_NODE *) row(D3D12_DRED_ALLOCATION_NODE1, ObjectNameA, uint8_t *) \
    row(D3D12_DRED_ALLOCATION_NODE1, ObjectNameW, PWSTR) row(D3D12_DRED_ALLOCATION_NODE1, AllocationType, D3D12_DRED_ALLOCATION_TYPE) \
    row(D3D12_DRED_ALLOCATION_NODE1, pNext, D3D12_DRED_ALLOCATION_NODE1 *) row(D3D12_DRED_ALLOCATION_NODE1, pObject, IUnknown *) \
    row(D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT, pHeadAutoBreadcrumbNode, D3D12_AUTO_BREADCRUMB_NODE *) \
    row(D3D12_DRED_AUTO_BREADCRUMBS_OUTPUT1, pHeadAutoBreadcrumbNode, D3D12_AUTO_BREADCRUMB_NODE1 *) \
    row(D3D12_DRED_BREADCRUMB_CONTEXT, BreadcrumbIndex, uint32_t) row(D3D12_DRED_BREADCRUMB_CONTEXT, pContextString, PWSTR) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT, PageFaultVA, uint64_t) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT, pHeadExistingAllocationNode, D3D12_DRED_ALLOCATION_NODE *) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT, pHeadRecentFreedAllocationNode, D3D12_DRED_ALLOCATION_NODE *) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT1, PageFaultVA, uint64_t) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT1, pHeadExistingAllocationNode, D3D12_DRED_ALLOCATION_NODE1 *) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT1, pHeadRecentFreedAllocationNode, D3D12_DRED_ALLOCATION_NODE1 *) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT2, PageFaultVA, uint64_t) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT2, pHeadExistingAllocationNode, D3D12_DRED_ALLOCATION_NODE1 *) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT2, pHeadRecentFreedAllocationNode, D3D12_DRED_ALLOCATION_NODE1 *) \
    row(D3D12_DRED_PAGE_FAULT_OUTPUT2, PageFaultFlags, D3D12_DRED_PAGE_FAULT_FLAGS) row(D3D12_DXIL_LIBRARY_DESC, DXILLibrary, D3D12_SHADER_BYTECODE) \
    row(D3D12_DXIL_LIBRARY_DESC, NumExports, uint32_t) row(D3D12_DXIL_LIBRARY_DESC, pExports, D3D12_EXPORT_DESC *) \
    row(D3D12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION, SubobjectToAssociate, PWSTR) \
    row(D3D12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION, NumExports, uint32_t) row(D3D12_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION, pExports, PWSTR *) \
    row(D3D12_EXISTING_COLLECTION_DESC, pExistingCollection, ID3D12StateObject *) row(D3D12_EXISTING_COLLECTION_DESC, NumExports, uint32_t) \
    row(D3D12_EXISTING_COLLECTION_DESC, pExports, D3D12_EXPORT_DESC *) row(D3D12_EXPORT_DESC, Name, PWSTR) \
    row(D3D12_EXPORT_DESC, ExportToRename, PWSTR) row(D3D12_EXPORT_DESC, Flags, D3D12_EXPORT_FLAGS) \
    row(D3D12_FEATURE_DATA_ARCHITECTURE, NodeIndex, uint32_t) row(D3D12_FEATURE_DATA_ARCHITECTURE, TileBasedRenderer, BOOL) \
    row(D3D12_FEATURE_DATA_ARCHITECTURE, UMA, BOOL) row(D3D12_FEATURE_DATA_ARCHITECTURE, CacheCoherentUMA, BOOL) \
    row(D3D12_FEATURE_DATA_ARCHITECTURE1, NodeIndex, uint32_t) row(D3D12_FEATURE_DATA_ARCHITECTURE1, TileBasedRenderer, BOOL) \
    row(D3D12_FEATURE_DATA_ARCHITECTURE1, UMA, BOOL) row(D3D12_FEATURE_DATA_ARCHITECTURE1, CacheCoherentUMA, BOOL) \
    row(D3D12_FEATURE_DATA_ARCHITECTURE1, IsolatedMMU, BOOL) row(D3D12_FEATURE_DATA_COMMAND_QUEUE_PRIORITY, CommandListType, D3D12_COMMAND_LIST_TYPE) \
    row(D3D12_FEATURE_DATA_COMMAND_QUEUE_PRIORITY, Priority, uint32_t) \
    row(D3D12_FEATURE_DATA_COMMAND_QUEUE_PRIORITY, PriorityForTypeIsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_CROSS_NODE, SharingTier, D3D12_CROSS_NODE_SHARING_TIER) row(D3D12_FEATURE_DATA_CROSS_NODE, AtomicShaderInstructions, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, DoublePrecisionFloatShaderOps, BOOL) row(D3D12_FEATURE_DATA_D3D12_OPTIONS, OutputMergerLogicOp, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, MinPrecisionSupport, D3D12_SHADER_MIN_PRECISION_SUPPORT) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, TiledResourcesTier, D3D12_TILED_RESOURCES_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, ResourceBindingTier, D3D12_RESOURCE_BINDING_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, PSSpecifiedStencilRefSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, TypedUAVLoadAdditionalFormats, BOOL) row(D3D12_FEATURE_DATA_D3D12_OPTIONS, ROVsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, ConservativeRasterizationTier, D3D12_CONSERVATIVE_RASTERIZATION_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, MaxGPUVirtualAddressBitsPerResource, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, StandardSwizzle64KBSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, CrossNodeSharingTier, D3D12_CROSS_NODE_SHARING_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, CrossAdapterRowMajorTextureSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, VPAndRTArrayIndexFromAnyShaderFeedingRasterizerSupportedWithoutGSEmulation, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS, ResourceHeapTier, D3D12_RESOURCE_HEAP_TIER) row(D3D12_FEATURE_DATA_D3D12_OPTIONS1, WaveOps, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS1, WaveLaneCountMin, uint32_t) row(D3D12_FEATURE_DATA_D3D12_OPTIONS1, WaveLaneCountMax, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS1, TotalLaneCount, uint32_t) row(D3D12_FEATURE_DATA_D3D12_OPTIONS1, ExpandedComputeResourceStates, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS1, Int64ShaderOps, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS10, VariableRateShadingSumCombinerSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS10, MeshShaderPerPrimitiveShadingRateSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS11, AtomicInt64OnDescriptorHeapResourceSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS12, MSPrimitivesPipelineStatisticIncludesCulledPrimitives, D3D12_TRI_STATE) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS12, EnhancedBarriersSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS12, RelaxedFormatCastingSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS13, UnrestrictedBufferTextureCopyPitchSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS13, UnrestrictedVertexElementAlignmentSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS13, InvertedViewportHeightFlipsYSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS13, InvertedViewportDepthFlipsZSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS13, TextureCopyBetweenDimensionsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS13, AlphaBlendFactorSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS14, AdvancedTextureOpsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS14, WriteableMSAATexturesSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS14, IndependentFrontAndBackStencilRefMaskSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS15, TriangleFanSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS15, DynamicIndexBufferStripCutSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS16, DynamicDepthBiasSupported, BOOL) row(D3D12_FEATURE_DATA_D3D12_OPTIONS16, GPUUploadHeapSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS17, NonNormalizedCoordinateSamplersSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS17, ManualWriteTrackingResourceSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS18, RenderPassesValid, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, MismatchingOutputDimensionsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, SupportedSampleCountsWithNoOutputs, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, PointSamplingAddressesNeverRoundUp, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, RasterizerDesc2Supported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, NarrowQuadrilateralLinesSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, AnisoFilterWithPointMipSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, MaxSamplerDescriptorHeapSize, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, MaxSamplerDescriptorHeapSizeWithStaticSamplers, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, MaxViewDescriptorHeapSize, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS19, ComputeOnlyCustomHeapSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS2, DepthBoundsTestSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS2, ProgrammableSamplePositionsTier, D3D12_PROGRAMMABLE_SAMPLE_POSITIONS_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS20, ComputeOnlyWriteWatchSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS20, RecreateAtTier, D3D12_RECREATE_AT_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS21, WorkGraphsTier, D3D12_WORK_GRAPHS_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS21, ExecuteIndirectTier, D3D12_EXECUTE_INDIRECT_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS21, SampleCmpGradientAndBiasSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS21, ExtendedCommandInfoSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS3, CopyQueueTimestampQueriesSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS3, CastingFullyTypedFormatSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS3, WriteBufferImmediateSupportFlags, D3D12_COMMAND_LIST_SUPPORT_FLAGS) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS3, ViewInstancingTier, D3D12_VIEW_INSTANCING_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS3, BarycentricsSupported, BOOL) row(D3D12_FEATURE_DATA_D3D12_OPTIONS4, MSAA64KBAlignedTextureSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS4, SharedResourceCompatibilityTier, D3D12_SHARED_RESOURCE_COMPATIBILITY_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS4, Native16BitShaderOpsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS5, SRVOnlyTiledResourceTier3, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS5, RenderPassesTier, D3D12_RENDER_PASS_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS5, RaytracingTier, D3D12_RAYTRACING_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS6, AdditionalShadingRatesSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS6, PerPrimitiveShadingRateSupportedWithViewportIndexing, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS6, VariableShadingRateTier, D3D12_VARIABLE_SHADING_RATE_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS6, ShadingRateImageTileSize, uint32_t) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS6, BackgroundProcessingSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS7, MeshShaderTier, D3D12_MESH_SHADER_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS7, SamplerFeedbackTier, D3D12_SAMPLER_FEEDBACK_TIER) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS8, UnalignedBlockTexturesSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS9, MeshShaderPipelineStatsSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS9, MeshShaderSupportsFullRangeRenderTargetArrayIndex, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS9, AtomicInt64OnTypedResourceSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS9, AtomicInt64OnGroupSharedSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS9, DerivativesInMeshAndAmplificationShadersSupported, BOOL) \
    row(D3D12_FEATURE_DATA_D3D12_OPTIONS9, WaveMMATier, D3D12_WAVE_MMA_TIER) row(D3D12_FEATURE_DATA_DISPLAYABLE, DisplayableTexture, BOOL) \
    row(D3D12_FEATURE_DATA_DISPLAYABLE, SharedResourceCompatibilityTier, D3D12_SHARED_RESOURCE_COMPATIBILITY_TIER) \
    row(D3D12_FEATURE_DATA_EXISTING_HEAPS, Supported, BOOL) row(D3D12_FEATURE_DATA_FEATURE_LEVELS, NumFeatureLevels, uint32_t) \
    row(D3D12_FEATURE_DATA_FEATURE_LEVELS, pFeatureLevelsRequested, D3D_FEATURE_LEVEL *) \
    row(D3D12_FEATURE_DATA_FEATURE_LEVELS, MaxSupportedFeatureLevel, D3D_FEATURE_LEVEL) row(D3D12_FEATURE_DATA_FORMAT_INFO, Format, DXGI_FORMAT) \
    row(D3D12_FEATURE_DATA_FORMAT_INFO, PlaneCount, uint8_t) row(D3D12_FEATURE_DATA_FORMAT_SUPPORT, Format, DXGI_FORMAT) \
    row(D3D12_FEATURE_DATA_FORMAT_SUPPORT, Support1, D3D12_FORMAT_SUPPORT1) row(D3D12_FEATURE_DATA_FORMAT_SUPPORT, Support2, D3D12_FORMAT_SUPPORT2) \
    row(D3D12_FEATURE_DATA_GPU_VIRTUAL_ADDRESS_SUPPORT, MaxGPUVirtualAddressBitsPerResource, uint32_t) \
    row(D3D12_FEATURE_DATA_GPU_VIRTUAL_ADDRESS_SUPPORT, MaxGPUVirtualAddressBitsPerProcess, uint32_t) \
    row(D3D12_FEATURE_DATA_HARDWARE_COPY, Supported, BOOL) row(D3D12_FEATURE_DATA_MULTISAMPLE_QUALITY_LEVELS, Format, DXGI_FORMAT) \
    row(D3D12_FEATURE_DATA_MULTISAMPLE_QUALITY_LEVELS, SampleCount, uint32_t) \
    row(D3D12_FEATURE_DATA_MULTISAMPLE_QUALITY_LEVELS, Flags, D3D12_MULTISAMPLE_QUALITY_LEVEL_FLAGS) \
    row(D3D12_FEATURE_DATA_MULTISAMPLE_QUALITY_LEVELS, NumQualityLevels, uint32_t) \
    row(D3D12_FEATURE_DATA_PLACED_RESOURCE_SUPPORT_INFO, Format, DXGI_FORMAT) \
    row(D3D12_FEATURE_DATA_PLACED_RESOURCE_SUPPORT_INFO, Dimension, D3D12_RESOURCE_DIMENSION) \
    row(D3D12_FEATURE_DATA_PLACED_RESOURCE_SUPPORT_INFO, DestHeapProperties, D3D12_HEAP_PROPERTIES) \
    row(D3D12_FEATURE_DATA_PLACED_RESOURCE_SUPPORT_INFO, Supported, BOOL) row(D3D12_FEATURE_DATA_PREDICATION, Supported, BOOL) \
    row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_SUPPORT, NodeIndex, uint32_t) \
    row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_SUPPORT, Support, D3D12_PROTECTED_RESOURCE_SESSION_SUPPORT_FLAGS) \
    row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_TYPES, NodeIndex, uint32_t) \
    row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_TYPES, Count, uint32_t) row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_TYPES, pTypes, GUID *) \
    row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_TYPE_COUNT, NodeIndex, uint32_t) \
    row(D3D12_FEATURE_DATA_PROTECTED_RESOURCE_SESSION_TYPE_COUNT, Count, uint32_t) row(D3D12_FEATURE_DATA_QUERY_META_COMMAND, CommandId, GUID) \
    row(D3D12_FEATURE_DATA_QUERY_META_COMMAND, NodeMask, uint32_t) row(D3D12_FEATURE_DATA_QUERY_META_COMMAND, pQueryInputData, void *) \
    row(D3D12_FEATURE_DATA_QUERY_META_COMMAND, QueryInputDataSizeInBytes, uintptr_t) \
    row(D3D12_FEATURE_DATA_QUERY_META_COMMAND, pQueryOutputData, void *) \
    row(D3D12_FEATURE_DATA_QUERY_META_COMMAND, QueryOutputDataSizeInBytes, uintptr_t) \
    row(D3D12_FEATURE_DATA_ROOT_SIGNATURE, HighestVersion, D3D_ROOT_SIGNATURE_VERSION) row(D3D12_FEATURE_DATA_SERIALIZATION, NodeIndex, uint32_t) \
    row(D3D12_FEATURE_DATA_SERIALIZATION, HeapSerializationTier, D3D12_HEAP_SERIALIZATION_TIER) \
    row(D3D12_FEATURE_DATA_SHADER_CACHE, SupportFlags, D3D12_SHADER_CACHE_SUPPORT_FLAGS) \
    row(D3D12_FEATURE_DATA_SHADER_MODEL, HighestShaderModel, D3D_SHADER_MODEL) row(D3D12_FUNCTION_DESC, Version, uint32_t) \
    row(D3D12_FUNCTION_DESC, Creator, PSTR) row(D3D12_FUNCTION_DESC, Flags, uint32_t) row(D3D12_FUNCTION_DESC, ConstantBuffers, uint32_t) \
    row(D3D12_FUNCTION_DESC, BoundResources, uint32_t) row(D3D12_FUNCTION_DESC, InstructionCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, TempRegisterCount, uint32_t) row(D3D12_FUNCTION_DESC, TempArrayCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, DefCount, uint32_t) row(D3D12_FUNCTION_DESC, DclCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, TextureNormalInstructions, uint32_t) row(D3D12_FUNCTION_DESC, TextureLoadInstructions, uint32_t) \
    row(D3D12_FUNCTION_DESC, TextureCompInstructions, uint32_t) row(D3D12_FUNCTION_DESC, TextureBiasInstructions, uint32_t) \
    row(D3D12_FUNCTION_DESC, TextureGradientInstructions, uint32_t) row(D3D12_FUNCTION_DESC, FloatInstructionCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, IntInstructionCount, uint32_t) row(D3D12_FUNCTION_DESC, UintInstructionCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, StaticFlowControlCount, uint32_t) row(D3D12_FUNCTION_DESC, DynamicFlowControlCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, MacroInstructionCount, uint32_t) row(D3D12_FUNCTION_DESC, ArrayInstructionCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, MovInstructionCount, uint32_t) row(D3D12_FUNCTION_DESC, MovcInstructionCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, ConversionInstructionCount, uint32_t) row(D3D12_FUNCTION_DESC, BitwiseInstructionCount, uint32_t) \
    row(D3D12_FUNCTION_DESC, MinFeatureLevel, D3D_FEATURE_LEVEL) row(D3D12_FUNCTION_DESC, RequiredFeatureFlags, uint64_t) \
    row(D3D12_FUNCTION_DESC, Name, PSTR) row(D3D12_FUNCTION_DESC, FunctionParameterCount, int32_t) row(D3D12_FUNCTION_DESC, HasReturn, BOOL) \
    row(D3D12_FUNCTION_DESC, Has10Level9VertexShader, BOOL) row(D3D12_FUNCTION_DESC, Has10Level9PixelShader, BOOL) \
    row(D3D12_GENERIC_PROGRAM_DESC, ProgramName, PWSTR) row(D3D12_GENERIC_PROGRAM_DESC, NumExports, uint32_t) \
    row(D3D12_GENERIC_PROGRAM_DESC, pExports, PWSTR *) row(D3D12_GENERIC_PROGRAM_DESC, NumSubobjects, uint32_t) \
    row(D3D12_GENERIC_PROGRAM_DESC, ppSubobjects, D3D12_STATE_SUBOBJECT **) row(D3D12_GLOBAL_BARRIER, SyncBefore, D3D12_BARRIER_SYNC) \
    row(D3D12_GLOBAL_BARRIER, SyncAfter, D3D12_BARRIER_SYNC) row(D3D12_GLOBAL_BARRIER, AccessBefore, D3D12_BARRIER_ACCESS) \
    row(D3D12_GLOBAL_BARRIER, AccessAfter, D3D12_BARRIER_ACCESS) row(D3D12_GLOBAL_ROOT_SIGNATURE, pGlobalRootSignature, ID3D12RootSignature *) \
    row(D3D12_GPU_DESCRIPTOR_HANDLE, ptr, uint64_t) row(D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE, StartAddress, uint64_t) \
    row(D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE, StrideInBytes, uint64_t) row(D3D12_GPU_VIRTUAL_ADDRESS_RANGE, StartAddress, uint64_t) \
    row(D3D12_GPU_VIRTUAL_ADDRESS_RANGE, SizeInBytes, uint64_t) row(D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE, StartAddress, uint64_t) \
    row(D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE, SizeInBytes, uint64_t) row(D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE, StrideInBytes, uint64_t) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, pRootSignature, ID3D12RootSignature *) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, VS, D3D12_SHADER_BYTECODE) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, PS, D3D12_SHADER_BYTECODE) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, DS, D3D12_SHADER_BYTECODE) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, HS, D3D12_SHADER_BYTECODE) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, GS, D3D12_SHADER_BYTECODE) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, StreamOutput, D3D12_STREAM_OUTPUT_DESC) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, BlendState, D3D12_BLEND_DESC) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, SampleMask, uint32_t) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, RasterizerState, D3D12_RASTERIZER_DESC) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, DepthStencilState, D3D12_DEPTH_STENCIL_DESC) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, InputLayout, D3D12_INPUT_LAYOUT_DESC) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, IBStripCutValue, D3D12_INDEX_BUFFER_STRIP_CUT_VALUE) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, PrimitiveTopologyType, D3D12_PRIMITIVE_TOPOLOGY_TYPE) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, NumRenderTargets, uint32_t) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, RTVFormats, DXGI_FORMAT [8]) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, DSVFormat, DXGI_FORMAT) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, SampleDesc, DXGI_SAMPLE_DESC) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, NodeMask, uint32_t) row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, CachedPSO, D3D12_CACHED_PIPELINE_STATE) \
    row(D3D12_GRAPHICS_PIPELINE_STATE_DESC, Flags, D3D12_PIPELINE_STATE_FLAGS) row(D3D12_HEAP_DESC, SizeInBytes, uint64_t) \
    row(D3D12_HEAP_DESC, Properties, D3D12_HEAP_PROPERTIES) row(D3D12_HEAP_DESC, Alignment, uint64_t) row(D3D12_HEAP_DESC, Flags, D3D12_HEAP_FLAGS) \
    row(D3D12_HEAP_PROPERTIES, Type, D3D12_HEAP_TYPE) row(D3D12_HEAP_PROPERTIES, CPUPageProperty, D3D12_CPU_PAGE_PROPERTY) \
    row(D3D12_HEAP_PROPERTIES, MemoryPoolPreference, D3D12_MEMORY_POOL) row(D3D12_HEAP_PROPERTIES, CreationNodeMask, uint32_t) \
    row(D3D12_HEAP_PROPERTIES, VisibleNodeMask, uint32_t) row(D3D12_HIT_GROUP_DESC, HitGroupExport, PWSTR) \
    row(D3D12_HIT_GROUP_DESC, Type, D3D12_HIT_GROUP_TYPE) row(D3D12_HIT_GROUP_DESC, AnyHitShaderImport, PWSTR) \
    row(D3D12_HIT_GROUP_DESC, ClosestHitShaderImport, PWSTR) row(D3D12_HIT_GROUP_DESC, IntersectionShaderImport, PWSTR) \
    row(D3D12_IB_STRIP_CUT_VALUE, IndexBufferStripCutValue, D3D12_INDEX_BUFFER_STRIP_CUT_VALUE) row(D3D12_INDEX_BUFFER_VIEW, BufferLocation, uint64_t) \
    row(D3D12_INDEX_BUFFER_VIEW, SizeInBytes, uint32_t) row(D3D12_INDEX_BUFFER_VIEW, Format, DXGI_FORMAT) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, Type, D3D12_INDIRECT_ARGUMENT_TYPE) row(D3D12_INDIRECT_ARGUMENT_DESC, VertexBuffer.Slot, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, Constant.RootParameterIndex, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, Constant.DestOffsetIn32BitValues, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, Constant.Num32BitValuesToSet, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, ConstantBufferView.RootParameterIndex, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, ShaderResourceView.RootParameterIndex, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, UnorderedAccessView.RootParameterIndex, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, IncrementingConstant.RootParameterIndex, uint32_t) \
    row(D3D12_INDIRECT_ARGUMENT_DESC, IncrementingConstant.DestOffsetIn32BitValues, uint32_t) \
    row(D3D12_INFO_QUEUE_FILTER, AllowList, D3D12_INFO_QUEUE_FILTER_DESC) row(D3D12_INFO_QUEUE_FILTER, DenyList, D3D12_INFO_QUEUE_FILTER_DESC) \
    row(D3D12_INFO_QUEUE_FILTER_DESC, NumCategories, uint32_t) row(D3D12_INFO_QUEUE_FILTER_DESC, pCategoryList, D3D12_MESSAGE_CATEGORY *) \
    row(D3D12_INFO_QUEUE_FILTER_DESC, NumSeverities, uint32_t) row(D3D12_INFO_QUEUE_FILTER_DESC, pSeverityList, D3D12_MESSAGE_SEVERITY *) \
    row(D3D12_INFO_QUEUE_FILTER_DESC, NumIDs, uint32_t) row(D3D12_INFO_QUEUE_FILTER_DESC, pIDList, D3D12_MESSAGE_ID *) \
    row(D3D12_INPUT_ELEMENT_DESC, SemanticName, PSTR) row(D3D12_INPUT_ELEMENT_DESC, SemanticIndex, uint32_t) \
    row(D3D12_INPUT_ELEMENT_DESC, Format, DXGI_FORMAT) row(D3D12_INPUT_ELEMENT_DESC, InputSlot, uint32_t) \
    row(D3D12_INPUT_ELEMENT_DESC, AlignedByteOffset, uint32_t) row(D3D12_INPUT_ELEMENT_DESC, InputSlotClass, D3D12_INPUT_CLASSIFICATION) \
    row(D3D12_INPUT_ELEMENT_DESC, InstanceDataStepRate, uint32_t) row(D3D12_INPUT_LAYOUT_DESC, pInputElementDescs, D3D12_INPUT_ELEMENT_DESC *) \
    row(D3D12_INPUT_LAYOUT_DESC, NumElements, uint32_t) row(D3D12_LIBRARY_DESC, Creator, PSTR) row(D3D12_LIBRARY_DESC, Flags, uint32_t) \
    row(D3D12_LIBRARY_DESC, FunctionCount, uint32_t) row(D3D12_LOCAL_ROOT_SIGNATURE, pLocalRootSignature, ID3D12RootSignature *) \
    row(D3D12_MEMCPY_DEST, pData, void *) row(D3D12_MEMCPY_DEST, RowPitch, uintptr_t) row(D3D12_MEMCPY_DEST, SlicePitch, uintptr_t) \
    row(D3D12_MESSAGE, Category, D3D12_MESSAGE_CATEGORY) row(D3D12_MESSAGE, Severity, D3D12_MESSAGE_SEVERITY) row(D3D12_MESSAGE, ID, D3D12_MESSAGE_ID) \
    row(D3D12_MESSAGE, pDescription, uint8_t *) row(D3D12_MESSAGE, DescriptionByteLength, uintptr_t) row(D3D12_META_COMMAND_DESC, Id, GUID) \
    row(D3D12_META_COMMAND_DESC, Name, PWSTR) row(D3D12_META_COMMAND_DESC, InitializationDirtyState, D3D12_GRAPHICS_STATES) \
    row(D3D12_META_COMMAND_DESC, ExecutionDirtyState, D3D12_GRAPHICS_STATES) row(D3D12_META_COMMAND_PARAMETER_DESC, Name, PWSTR) \
    row(D3D12_META_COMMAND_PARAMETER_DESC, Type, D3D12_META_COMMAND_PARAMETER_TYPE) \
    row(D3D12_META_COMMAND_PARAMETER_DESC, Flags, D3D12_META_COMMAND_PARAMETER_FLAGS) \
    row(D3D12_META_COMMAND_PARAMETER_DESC, RequiredResourceState, D3D12_RESOURCE_STATES) \
    row(D3D12_META_COMMAND_PARAMETER_DESC, StructureOffset, uint32_t) row(D3D12_MIP_REGION, Width, uint32_t) row(D3D12_MIP_REGION, Height, uint32_t) \
    row(D3D12_MIP_REGION, Depth, uint32_t) row(D3D12_MULTI_NODE_CPU_INPUT, NumNodeInputs, uint32_t) \
    row(D3D12_MULTI_NODE_CPU_INPUT, pNodeInputs, D3D12_NODE_CPU_INPUT *) row(D3D12_MULTI_NODE_CPU_INPUT, NodeInputStrideInBytes, uint64_t) \
    row(D3D12_MULTI_NODE_GPU_INPUT, NumNodeInputs, uint32_t) row(D3D12_MULTI_NODE_GPU_INPUT, NodeInputs, D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE) \
    row(D3D12_NODE, NodeType, D3D12_NODE_TYPE) row(D3D12_NODE, Shader, D3D12_SHADER_NODE) row(D3D12_NODE_CPU_INPUT, EntrypointIndex, uint32_t) \
    row(D3D12_NODE_CPU_INPUT, NumRecords, uint32_t) row(D3D12_NODE_CPU_INPUT, pRecords, void *) \
    row(D3D12_NODE_CPU_INPUT, RecordStrideInBytes, uint64_t) row(D3D12_NODE_GPU_INPUT, EntrypointIndex, uint32_t) \
    row(D3D12_NODE_GPU_INPUT, NumRecords, uint32_t) row(D3D12_NODE_GPU_INPUT, Records, D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE) \
    row(D3D12_NODE_ID, Name, PWSTR) row(D3D12_NODE_ID, ArrayIndex, uint32_t) row(D3D12_NODE_MASK, NodeMask, uint32_t) \
    row(D3D12_NODE_OUTPUT_OVERRIDES, OutputIndex, uint32_t) row(D3D12_NODE_OUTPUT_OVERRIDES, pNewName, D3D12_NODE_ID *) \
    row(D3D12_NODE_OUTPUT_OVERRIDES, pAllowSparseNodes, BOOL *) row(D3D12_NODE_OUTPUT_OVERRIDES, pMaxRecords, uint32_t *) \
    row(D3D12_NODE_OUTPUT_OVERRIDES, pMaxRecordsSharedWithOutputIndex, uint32_t *) row(D3D12_PACKED_MIP_INFO, NumStandardMips, uint8_t) \
    row(D3D12_PACKED_MIP_INFO, NumPackedMips, uint8_t) row(D3D12_PACKED_MIP_INFO, NumTilesForPackedMips, uint32_t) \
    row(D3D12_PACKED_MIP_INFO, StartTileIndexInOverallResource, uint32_t) row(D3D12_PARAMETER_DESC, Name, PSTR) \
    row(D3D12_PARAMETER_DESC, SemanticName, PSTR) row(D3D12_PARAMETER_DESC, Type, D3D_SHADER_VARIABLE_TYPE) \
    row(D3D12_PARAMETER_DESC, Class, D3D_SHADER_VARIABLE_CLASS) row(D3D12_PARAMETER_DESC, Rows, uint32_t) row(D3D12_PARAMETER_DESC, Columns, uint32_t) \
    row(D3D12_PARAMETER_DESC, InterpolationMode, D3D_INTERPOLATION_MODE) row(D3D12_PARAMETER_DESC, Flags, D3D_PARAMETER_FLAGS) \
    row(D3D12_PARAMETER_DESC, FirstInRegister, uint32_t) row(D3D12_PARAMETER_DESC, FirstInComponent, uint32_t) \
    row(D3D12_PARAMETER_DESC, FirstOutRegister, uint32_t) row(D3D12_PARAMETER_DESC, FirstOutComponent, uint32_t) \
    row(D3D12_PIPELINE_STATE_STREAM_DESC, SizeInBytes, uintptr_t) row(D3D12_PIPELINE_STATE_STREAM_DESC, pPipelineStateSubobjectStream, void *) \
    row(D3D12_PLACED_SUBRESOURCE_FOOTPRINT, Offset, uint64_t) row(D3D12_PLACED_SUBRESOURCE_FOOTPRINT, Footprint, D3D12_SUBRESOURCE_FOOTPRINT) \
    row(D3D12_PRIMITIVE_TOPOLOGY_DESC, PrimitiveTopology, D3D12_PRIMITIVE_TOPOLOGY_TYPE) row(D3D12_PROGRAM_IDENTIFIER, OpaqueData, uint64_t [4]) \
    row(D3D12_PROTECTED_RESOURCE_SESSION_DESC, NodeMask, uint32_t) \
    row(D3D12_PROTECTED_RESOURCE_SESSION_DESC, Flags, D3D12_PROTECTED_RESOURCE_SESSION_FLAGS) \
    row(D3D12_PROTECTED_RESOURCE_SESSION_DESC1, NodeMask, uint32_t) \
    row(D3D12_PROTECTED_RESOURCE_SESSION_DESC1, Flags, D3D12_PROTECTED_RESOURCE_SESSION_FLAGS) \
    row(D3D12_PROTECTED_RESOURCE_SESSION_DESC1, ProtectionType, GUID) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, IAVertices, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, IAPrimitives, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, VSInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, GSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, GSPrimitives, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, CInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, CPrimitives, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, PSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, HSInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, DSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS, CSInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, IAVertices, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, IAPrimitives, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, VSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, GSInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, GSPrimitives, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, CInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, CPrimitives, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, PSInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, HSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, DSInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, CSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, ASInvocations, uint64_t) \
    row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, MSInvocations, uint64_t) row(D3D12_QUERY_DATA_PIPELINE_STATISTICS1, MSPrimitives, uint64_t) \
    row(D3D12_QUERY_DATA_SO_STATISTICS, NumPrimitivesWritten, uint64_t) row(D3D12_QUERY_DATA_SO_STATISTICS, PrimitivesStorageNeeded, uint64_t) \
    row(D3D12_QUERY_HEAP_DESC, Type, D3D12_QUERY_HEAP_TYPE) row(D3D12_QUERY_HEAP_DESC, Count, uint32_t) row(D3D12_QUERY_HEAP_DESC, NodeMask, uint32_t) \
    row(D3D12_RANGE, Begin, uintptr_t) row(D3D12_RANGE, End, uintptr_t) row(D3D12_RANGE_UINT64, Begin, uint64_t) \
    row(D3D12_RANGE_UINT64, End, uint64_t) row(D3D12_RASTERIZER_DESC, FillMode, D3D12_FILL_MODE) row(D3D12_RASTERIZER_DESC, CullMode, D3D12_CULL_MODE) \
    row(D3D12_RASTERIZER_DESC, FrontCounterClockwise, BOOL) row(D3D12_RASTERIZER_DESC, DepthBias, int32_t) \
    row(D3D12_RASTERIZER_DESC, DepthBiasClamp, float) row(D3D12_RASTERIZER_DESC, SlopeScaledDepthBias, float) \
    row(D3D12_RASTERIZER_DESC, DepthClipEnable, BOOL) row(D3D12_RASTERIZER_DESC, MultisampleEnable, BOOL) \
    row(D3D12_RASTERIZER_DESC, AntialiasedLineEnable, BOOL) row(D3D12_RASTERIZER_DESC, ForcedSampleCount, uint32_t) \
    row(D3D12_RASTERIZER_DESC, ConservativeRaster, D3D12_CONSERVATIVE_RASTERIZATION_MODE) row(D3D12_RASTERIZER_DESC1, FillMode, D3D12_FILL_MODE) \
    row(D3D12_RASTERIZER_DESC1, CullMode, D3D12_CULL_MODE) row(D3D12_RASTERIZER_DESC1, FrontCounterClockwise, BOOL) \
    row(D3D12_RASTERIZER_DESC1, DepthBias, float) row(D3D12_RASTERIZER_DESC1, DepthBiasClamp, float) \
    row(D3D12_RASTERIZER_DESC1, SlopeScaledDepthBias, float) row(D3D12_RASTERIZER_DESC1, DepthClipEnable, BOOL) \
    row(D3D12_RASTERIZER_DESC1, MultisampleEnable, BOOL) row(D3D12_RASTERIZER_DESC1, AntialiasedLineEnable, BOOL) \
    row(D3D12_RASTERIZER_DESC1, ForcedSampleCount, uint32_t) row(D3D12_RASTERIZER_DESC1, ConservativeRaster, D3D12_CONSERVATIVE_RASTERIZATION_MODE) \
    row(D3D12_RASTERIZER_DESC2, FillMode, D3D12_FILL_MODE) row(D3D12_RASTERIZER_DESC2, CullMode, D3D12_CULL_MODE) \
    row(D3D12_RASTERIZER_DESC2, FrontCounterClockwise, BOOL) row(D3D12_RASTERIZER_DESC2, DepthBias, float) \
    row(D3D12_RASTERIZER_DESC2, DepthBiasClamp, float) row(D3D12_RASTERIZER_DESC2, SlopeScaledDepthBias, float) \
    row(D3D12_RASTERIZER_DESC2, DepthClipEnable, BOOL) row(D3D12_RASTERIZER_DESC2, LineRasterizationMode, D3D12_LINE_RASTERIZATION_MODE) \
    row(D3D12_RASTERIZER_DESC2, ForcedSampleCount, uint32_t) row(D3D12_RASTERIZER_DESC2, ConservativeRaster, D3D12_CONSERVATIVE_RASTERIZATION_MODE) \
    row(D3D12_RAYTRACING_AABB, MinX, float) row(D3D12_RAYTRACING_AABB, MinY, float) row(D3D12_RAYTRACING_AABB, MinZ, float) \
    row(D3D12_RAYTRACING_AABB, MaxX, float) row(D3D12_RAYTRACING_AABB, MaxY, float) row(D3D12_RAYTRACING_AABB, MaxZ, float) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_COMPACTED_SIZE_DESC, CompactedSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_CURRENT_SIZE_DESC, CurrentSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC, DestBuffer, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC, InfoType, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_TYPE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_SERIALIZATION_DESC, SerializedSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_SERIALIZATION_DESC, NumBottomLevelAccelerationStructurePointers, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_TOOLS_VISUALIZATION_DESC, DecodedSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO, ResultDataMaxSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO, ScratchDataSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO, UpdateScratchDataSizeInBytes, uint64_t) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV, Location, uint64_t) row(D3D12_RAYTRACING_GEOMETRY_AABBS_DESC, AABBCount, uint64_t) \
    row(D3D12_RAYTRACING_GEOMETRY_AABBS_DESC, AABBs, D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE) \
    row(D3D12_RAYTRACING_GEOMETRY_DESC, Type, D3D12_RAYTRACING_GEOMETRY_TYPE) \
    row(D3D12_RAYTRACING_GEOMETRY_DESC, Flags, D3D12_RAYTRACING_GEOMETRY_FLAGS) \
    row(D3D12_RAYTRACING_GEOMETRY_DESC, Triangles, D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC) \
    row(D3D12_RAYTRACING_GEOMETRY_DESC, AABBs, D3D12_RAYTRACING_GEOMETRY_AABBS_DESC) \
    row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, Transform3x4, uint64_t) row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, IndexFormat, DXGI_FORMAT) \
    row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, VertexFormat, DXGI_FORMAT) row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, IndexCount, uint32_t) \
    row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, VertexCount, uint32_t) row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, IndexBuffer, uint64_t) \
    row(D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC, VertexBuffer, D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE) \
    row(D3D12_RAYTRACING_INSTANCE_DESC, Transform, float [12]) row(D3D12_RAYTRACING_INSTANCE_DESC, AccelerationStructure, uint64_t) \
    row(D3D12_RAYTRACING_PIPELINE_CONFIG, MaxTraceRecursionDepth, uint32_t) row(D3D12_RAYTRACING_PIPELINE_CONFIG1, MaxTraceRecursionDepth, uint32_t) \
    row(D3D12_RAYTRACING_PIPELINE_CONFIG1, Flags, D3D12_RAYTRACING_PIPELINE_FLAGS) \
    row(D3D12_RAYTRACING_SHADER_CONFIG, MaxPayloadSizeInBytes, uint32_t) row(D3D12_RAYTRACING_SHADER_CONFIG, MaxAttributeSizeInBytes, uint32_t) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS, Type, D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS, Clear, D3D12_RENDER_PASS_BEGINNING_ACCESS_CLEAR_PARAMETERS) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS, PreserveLocal, D3D12_RENDER_PASS_BEGINNING_ACCESS_PRESERVE_LOCAL_PARAMETERS) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_CLEAR_PARAMETERS, ClearValue, D3D12_CLEAR_VALUE) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_PRESERVE_LOCAL_PARAMETERS, AdditionalWidth, uint32_t) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_PRESERVE_LOCAL_PARAMETERS, AdditionalHeight, uint32_t) \
    row(D3D12_RENDER_PASS_DEPTH_STENCIL_DESC, cpuDescriptor, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(D3D12_RENDER_PASS_DEPTH_STENCIL_DESC, DepthBeginningAccess, D3D12_RENDER_PASS_BEGINNING_ACCESS) \
    row(D3D12_RENDER_PASS_DEPTH_STENCIL_DESC, StencilBeginningAccess, D3D12_RENDER_PASS_BEGINNING_ACCESS) \
    row(D3D12_RENDER_PASS_DEPTH_STENCIL_DESC, DepthEndingAccess, D3D12_RENDER_PASS_ENDING_ACCESS) \
    row(D3D12_RENDER_PASS_DEPTH_STENCIL_DESC, StencilEndingAccess, D3D12_RENDER_PASS_ENDING_ACCESS) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS, Type, D3D12_RENDER_PASS_ENDING_ACCESS_TYPE) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS, Resolve, D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS, PreserveLocal, D3D12_RENDER_PASS_ENDING_ACCESS_PRESERVE_LOCAL_PARAMETERS) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_PRESERVE_LOCAL_PARAMETERS, AdditionalWidth, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_PRESERVE_LOCAL_PARAMETERS, AdditionalHeight, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, pSrcResource, ID3D12Resource *) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, pDstResource, ID3D12Resource *) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, SubresourceCount, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, pSubresourceParameters, D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_SUBRESOURCE_PARAMETERS *) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, Format, DXGI_FORMAT) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, ResolveMode, D3D12_RESOLVE_MODE) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS, PreserveResolveSource, BOOL) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_SUBRESOURCE_PARAMETERS, SrcSubresource, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_SUBRESOURCE_PARAMETERS, DstSubresource, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_SUBRESOURCE_PARAMETERS, DstX, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_SUBRESOURCE_PARAMETERS, DstY, uint32_t) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_SUBRESOURCE_PARAMETERS, SrcRect, RECT) \
    row(D3D12_RENDER_PASS_RENDER_TARGET_DESC, cpuDescriptor, D3D12_CPU_DESCRIPTOR_HANDLE) \
    row(D3D12_RENDER_PASS_RENDER_TARGET_DESC, BeginningAccess, D3D12_RENDER_PASS_BEGINNING_ACCESS) \
    row(D3D12_RENDER_PASS_RENDER_TARGET_DESC, EndingAccess, D3D12_RENDER_PASS_ENDING_ACCESS) row(D3D12_RENDER_TARGET_BLEND_DESC, BlendEnable, BOOL) \
    row(D3D12_RENDER_TARGET_BLEND_DESC, LogicOpEnable, BOOL) row(D3D12_RENDER_TARGET_BLEND_DESC, SrcBlend, D3D12_BLEND) \
    row(D3D12_RENDER_TARGET_BLEND_DESC, DestBlend, D3D12_BLEND) row(D3D12_RENDER_TARGET_BLEND_DESC, BlendOp, D3D12_BLEND_OP) \
    row(D3D12_RENDER_TARGET_BLEND_DESC, SrcBlendAlpha, D3D12_BLEND) row(D3D12_RENDER_TARGET_BLEND_DESC, DestBlendAlpha, D3D12_BLEND) \
    row(D3D12_RENDER_TARGET_BLEND_DESC, BlendOpAlpha, D3D12_BLEND_OP) row(D3D12_RENDER_TARGET_BLEND_DESC, LogicOp, D3D12_LOGIC_OP) \
    row(D3D12_RENDER_TARGET_BLEND_DESC, RenderTargetWriteMask, uint8_t) row(D3D12_RENDER_TARGET_VIEW_DESC, Format, DXGI_FORMAT) \
    row(D3D12_RENDER_TARGET_VIEW_DESC, ViewDimension, D3D12_RTV_DIMENSION) row(D3D12_RENDER_TARGET_VIEW_DESC, Buffer, D3D12_BUFFER_RTV) \
    row(D3D12_RENDER_TARGET_VIEW_DESC, Texture1D, D3D12_TEX1D_RTV) row(D3D12_RENDER_TARGET_VIEW_DESC, Texture1DArray, D3D12_TEX1D_ARRAY_RTV) \
    row(D3D12_RENDER_TARGET_VIEW_DESC, Texture2D, D3D12_TEX2D_RTV) row(D3D12_RENDER_TARGET_VIEW_DESC, Texture2DArray, D3D12_TEX2D_ARRAY_RTV) \
    row(D3D12_RENDER_TARGET_VIEW_DESC, Texture2DMS, D3D12_TEX2DMS_RTV) row(D3D12_RENDER_TARGET_VIEW_DESC, Texture2DMSArray, D3D12_TEX2DMS_ARRAY_RTV) \
    row(D3D12_RENDER_TARGET_VIEW_DESC, Texture3D, D3D12_TEX3D_RTV) row(D3D12_RESOURCE_ALIASING_BARRIER, pResourceBefore, ID3D12Resource *) \
    row(D3D12_RESOURCE_ALIASING_BARRIER, pResourceAfter, ID3D12Resource *) row(D3D12_RESOURCE_ALLOCATION_INFO, SizeInBytes, uint64_t) \
    row(D3D12_RESOURCE_ALLOCATION_INFO, Alignment, uint64_t) row(D3D12_RESOURCE_ALLOCATION_INFO1, Offset, uint64_t) \
    row(D3D12_RESOURCE_ALLOCATION_INFO1, Alignment, uint64_t) row(D3D12_RESOURCE_ALLOCATION_INFO1, SizeInBytes, uint64_t) \
    row(D3D12_RESOURCE_BARRIER, Type, D3D12_RESOURCE_BARRIER_TYPE) row(D3D12_RESOURCE_BARRIER, Flags, D3D12_RESOURCE_BARRIER_FLAGS) \
    row(D3D12_RESOURCE_BARRIER, Transition, D3D12_RESOURCE_TRANSITION_BARRIER) row(D3D12_RESOURCE_BARRIER, Aliasing, D3D12_RESOURCE_ALIASING_BARRIER) \
    row(D3D12_RESOURCE_BARRIER, UAV, D3D12_RESOURCE_UAV_BARRIER) row(D3D12_RESOURCE_DESC, Dimension, D3D12_RESOURCE_DIMENSION) \
    row(D3D12_RESOURCE_DESC, Alignment, uint64_t) row(D3D12_RESOURCE_DESC, Width, uint64_t) row(D3D12_RESOURCE_DESC, Height, uint32_t) \
    row(D3D12_RESOURCE_DESC, DepthOrArraySize, uint16_t) row(D3D12_RESOURCE_DESC, MipLevels, uint16_t) row(D3D12_RESOURCE_DESC, Format, DXGI_FORMAT) \
    row(D3D12_RESOURCE_DESC, SampleDesc, DXGI_SAMPLE_DESC) row(D3D12_RESOURCE_DESC, Layout, D3D12_TEXTURE_LAYOUT) \
    row(D3D12_RESOURCE_DESC, Flags, D3D12_RESOURCE_FLAGS) row(D3D12_RESOURCE_DESC1, Dimension, D3D12_RESOURCE_DIMENSION) \
    row(D3D12_RESOURCE_DESC1, Alignment, uint64_t) row(D3D12_RESOURCE_DESC1, Width, uint64_t) row(D3D12_RESOURCE_DESC1, Height, uint32_t) \
    row(D3D12_RESOURCE_DESC1, DepthOrArraySize, uint16_t) row(D3D12_RESOURCE_DESC1, MipLevels, uint16_t) \
    row(D3D12_RESOURCE_DESC1, Format, DXGI_FORMAT) row(D3D12_RESOURCE_DESC1, SampleDesc, DXGI_SAMPLE_DESC) \
    row(D3D12_RESOURCE_DESC1, Layout, D3D12_TEXTURE_LAYOUT) row(D3D12_RESOURCE_DESC1, Flags, D3D12_RESOURCE_FLAGS) \
    row(D3D12_RESOURCE_DESC1, SamplerFeedbackMipRegion, D3D12_MIP_REGION) row(D3D12_RESOURCE_TRANSITION_BARRIER, pResource, ID3D12Resource *) \
    row(D3D12_RESOURCE_TRANSITION_BARRIER, Subresource, uint32_t) row(D3D12_RESOURCE_TRANSITION_BARRIER, StateBefore, D3D12_RESOURCE_STATES) \
    row(D3D12_RESOURCE_TRANSITION_BARRIER, StateAfter, D3D12_RESOURCE_STATES) row(D3D12_RESOURCE_UAV_BARRIER, pResource, ID3D12Resource *) \
    row(D3D12_ROOT_CONSTANTS, ShaderRegister, uint32_t) row(D3D12_ROOT_CONSTANTS, RegisterSpace, uint32_t) \
    row(D3D12_ROOT_CONSTANTS, Num32BitValues, uint32_t) row(D3D12_ROOT_DESCRIPTOR, ShaderRegister, uint32_t) \
    row(D3D12_ROOT_DESCRIPTOR, RegisterSpace, uint32_t) row(D3D12_ROOT_DESCRIPTOR1, ShaderRegister, uint32_t) \
    row(D3D12_ROOT_DESCRIPTOR1, RegisterSpace, uint32_t) row(D3D12_ROOT_DESCRIPTOR1, Flags, D3D12_ROOT_DESCRIPTOR_FLAGS) \
    row(D3D12_ROOT_DESCRIPTOR_TABLE, NumDescriptorRanges, uint32_t) row(D3D12_ROOT_DESCRIPTOR_TABLE, pDescriptorRanges, D3D12_DESCRIPTOR_RANGE *) \
    row(D3D12_ROOT_DESCRIPTOR_TABLE1, NumDescriptorRanges, uint32_t) row(D3D12_ROOT_DESCRIPTOR_TABLE1, pDescriptorRanges, D3D12_DESCRIPTOR_RANGE1 *) \
    row(D3D12_ROOT_PARAMETER, ParameterType, D3D12_ROOT_PARAMETER_TYPE) row(D3D12_ROOT_PARAMETER, DescriptorTable, D3D12_ROOT_DESCRIPTOR_TABLE) \
    row(D3D12_ROOT_PARAMETER, Constants, D3D12_ROOT_CONSTANTS) row(D3D12_ROOT_PARAMETER, Descriptor, D3D12_ROOT_DESCRIPTOR) \
    row(D3D12_ROOT_PARAMETER, ShaderVisibility, D3D12_SHADER_VISIBILITY) row(D3D12_ROOT_PARAMETER1, ParameterType, D3D12_ROOT_PARAMETER_TYPE) \
    row(D3D12_ROOT_PARAMETER1, DescriptorTable, D3D12_ROOT_DESCRIPTOR_TABLE1) row(D3D12_ROOT_PARAMETER1, Constants, D3D12_ROOT_CONSTANTS) \
    row(D3D12_ROOT_PARAMETER1, Descriptor, D3D12_ROOT_DESCRIPTOR1) row(D3D12_ROOT_PARAMETER1, ShaderVisibility, D3D12_SHADER_VISIBILITY) \
    row(D3D12_ROOT_SIGNATURE_DESC, NumParameters, uint32_t) row(D3D12_ROOT_SIGNATURE_DESC, pParameters, D3D12_ROOT_PARAMETER *) \
    row(D3D12_ROOT_SIGNATURE_DESC, NumStaticSamplers, uint32_t) row(D3D12_ROOT_SIGNATURE_DESC, pStaticSamplers, D3D12_STATIC_SAMPLER_DESC *) \
    row(D3D12_ROOT_SIGNATURE_DESC, Flags, D3D12_ROOT_SIGNATURE_FLAGS) row(D3D12_ROOT_SIGNATURE_DESC1, NumParameters, uint32_t) \
    row(D3D12_ROOT_SIGNATURE_DESC1, pParameters, D3D12_ROOT_PARAMETER1 *) row(D3D12_ROOT_SIGNATURE_DESC1, NumStaticSamplers, uint32_t) \
    row(D3D12_ROOT_SIGNATURE_DESC1, pStaticSamplers, D3D12_STATIC_SAMPLER_DESC *) row(D3D12_ROOT_SIGNATURE_DESC1, Flags, D3D12_ROOT_SIGNATURE_FLAGS) \
    row(D3D12_ROOT_SIGNATURE_DESC2, NumParameters, uint32_t) row(D3D12_ROOT_SIGNATURE_DESC2, pParameters, D3D12_ROOT_PARAMETER1 *) \
    row(D3D12_ROOT_SIGNATURE_DESC2, NumStaticSamplers, uint32_t) row(D3D12_ROOT_SIGNATURE_DESC2, pStaticSamplers, D3D12_STATIC_SAMPLER_DESC1 *) \
    row(D3D12_ROOT_SIGNATURE_DESC2, Flags, D3D12_ROOT_SIGNATURE_FLAGS) row(D3D12_RT_FORMAT_ARRAY, RTFormats, DXGI_FORMAT [8]) \
    row(D3D12_RT_FORMAT_ARRAY, NumRenderTargets, uint32_t) row(D3D12_SAMPLER_DESC, Filter, D3D12_FILTER) \
    row(D3D12_SAMPLER_DESC, AddressU, D3D12_TEXTURE_ADDRESS_MODE) row(D3D12_SAMPLER_DESC, AddressV, D3D12_TEXTURE_ADDRESS_MODE) \
    row(D3D12_SAMPLER_DESC, AddressW, D3D12_TEXTURE_ADDRESS_MODE) row(D3D12_SAMPLER_DESC, MipLODBias, float) \
    row(D3D12_SAMPLER_DESC, MaxAnisotropy, uint32_t) row(D3D12_SAMPLER_DESC, ComparisonFunc, D3D12_COMPARISON_FUNC) \
    row(D3D12_SAMPLER_DESC, BorderColor, float [4]) row(D3D12_SAMPLER_DESC, MinLOD, float) row(D3D12_SAMPLER_DESC, MaxLOD, float) \
    row(D3D12_SAMPLER_DESC2, Filter, D3D12_FILTER) row(D3D12_SAMPLER_DESC2, AddressU, D3D12_TEXTURE_ADDRESS_MODE) \
    row(D3D12_SAMPLER_DESC2, AddressV, D3D12_TEXTURE_ADDRESS_MODE) row(D3D12_SAMPLER_DESC2, AddressW, D3D12_TEXTURE_ADDRESS_MODE) \
    row(D3D12_SAMPLER_DESC2, MipLODBias, float) row(D3D12_SAMPLER_DESC2, MaxAnisotropy, uint32_t) \
    row(D3D12_SAMPLER_DESC2, ComparisonFunc, D3D12_COMPARISON_FUNC) row(D3D12_SAMPLER_DESC2, FloatBorderColor, float [4]) \
    row(D3D12_SAMPLER_DESC2, UintBorderColor, uint32_t [4]) row(D3D12_SAMPLER_DESC2, MinLOD, float) row(D3D12_SAMPLER_DESC2, MaxLOD, float) \
    row(D3D12_SAMPLER_DESC2, Flags, D3D12_SAMPLER_FLAGS) row(D3D12_SAMPLE_MASK, SampleMask, uint32_t) row(D3D12_SAMPLE_POSITION, X, int8_t) \
    row(D3D12_SAMPLE_POSITION, Y, int8_t) row(D3D12_SERIALIZED_DATA_DRIVER_MATCHING_IDENTIFIER, DriverOpaqueGUID, GUID) \
    row(D3D12_SERIALIZED_DATA_DRIVER_MATCHING_IDENTIFIER, DriverOpaqueVersioningData, uint8_t [16]) \
    row(D3D12_SERIALIZED_RAYTRACING_ACCELERATION_STRUCTURE_HEADER, DriverMatchingIdentifier, D3D12_SERIALIZED_DATA_DRIVER_MATCHING_IDENTIFIER) \
    row(D3D12_SERIALIZED_RAYTRACING_ACCELERATION_STRUCTURE_HEADER, SerializedSizeInBytesIncludingHeader, uint64_t) \
    row(D3D12_SERIALIZED_RAYTRACING_ACCELERATION_STRUCTURE_HEADER, DeserializedSizeInBytes, uint64_t) \
    row(D3D12_SERIALIZED_RAYTRACING_ACCELERATION_STRUCTURE_HEADER, NumBottomLevelAccelerationStructurePointersAfterHeader, uint64_t) \
    row(D3D12_SET_GENERIC_PIPELINE_DESC, ProgramIdentifier, D3D12_PROGRAM_IDENTIFIER) row(D3D12_SET_PROGRAM_DESC, Type, D3D12_PROGRAM_TYPE) \
    row(D3D12_SET_PROGRAM_DESC, GenericPipeline, D3D12_SET_GENERIC_PIPELINE_DESC) \
    row(D3D12_SET_PROGRAM_DESC, RaytracingPipeline, D3D12_SET_RAYTRACING_PIPELINE_DESC) \
    row(D3D12_SET_PROGRAM_DESC, WorkGraph, D3D12_SET_WORK_GRAPH_DESC) \
    row(D3D12_SET_RAYTRACING_PIPELINE_DESC, ProgramIdentifier, D3D12_PROGRAM_IDENTIFIER) \
    row(D3D12_SET_WORK_GRAPH_DESC, ProgramIdentifier, D3D12_PROGRAM_IDENTIFIER) row(D3D12_SET_WORK_GRAPH_DESC, Flags, D3D12_SET_WORK_GRAPH_FLAGS) \
    row(D3D12_SET_WORK_GRAPH_DESC, BackingMemory, D3D12_GPU_VIRTUAL_ADDRESS_RANGE) \
    row(D3D12_SET_WORK_GRAPH_DESC, NodeLocalRootArgumentsTable, D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE) row(D3D12_SHADER_BUFFER_DESC, Name, PSTR) \
    row(D3D12_SHADER_BUFFER_DESC, Type, D3D_CBUFFER_TYPE) row(D3D12_SHADER_BUFFER_DESC, Variables, uint32_t) \
    row(D3D12_SHADER_BUFFER_DESC, Size, uint32_t) row(D3D12_SHADER_BUFFER_DESC, uFlags, uint32_t) row(D3D12_SHADER_BYTECODE, pShaderBytecode, void *) \
    row(D3D12_SHADER_BYTECODE, BytecodeLength, uintptr_t) row(D3D12_SHADER_CACHE_SESSION_DESC, Identifier, GUID) \
    row(D3D12_SHADER_CACHE_SESSION_DESC, Mode, D3D12_SHADER_CACHE_MODE) row(D3D12_SHADER_CACHE_SESSION_DESC, Flags, D3D12_SHADER_CACHE_FLAGS) \
    row(D3D12_SHADER_CACHE_SESSION_DESC, MaximumInMemoryCacheSizeBytes, uint32_t) \
    row(D3D12_SHADER_CACHE_SESSION_DESC, MaximumInMemoryCacheEntries, uint32_t) \
    row(D3D12_SHADER_CACHE_SESSION_DESC, MaximumValueFileSizeBytes, uint32_t) row(D3D12_SHADER_CACHE_SESSION_DESC, Version, uint64_t) \
    row(D3D12_SHADER_DESC, Version, uint32_t) row(D3D12_SHADER_DESC, Creator, PSTR) row(D3D12_SHADER_DESC, Flags, uint32_t) \
    row(D3D12_SHADER_DESC, ConstantBuffers, uint32_t) row(D3D12_SHADER_DESC, BoundResources, uint32_t) \
    row(D3D12_SHADER_DESC, InputParameters, uint32_t) row(D3D12_SHADER_DESC, OutputParameters, uint32_t) \
    row(D3D12_SHADER_DESC, InstructionCount, uint32_t) row(D3D12_SHADER_DESC, TempRegisterCount, uint32_t) \
    row(D3D12_SHADER_DESC, TempArrayCount, uint32_t) row(D3D12_SHADER_DESC, DefCount, uint32_t) row(D3D12_SHADER_DESC, DclCount, uint32_t) \
    row(D3D12_SHADER_DESC, TextureNormalInstructions, uint32_t) row(D3D12_SHADER_DESC, TextureLoadInstructions, uint32_t) \
    row(D3D12_SHADER_DESC, TextureCompInstructions, uint32_t) row(D3D12_SHADER_DESC, TextureBiasInstructions, uint32_t) \
    row(D3D12_SHADER_DESC, TextureGradientInstructions, uint32_t) row(D3D12_SHADER_DESC, FloatInstructionCount, uint32_t) \
    row(D3D12_SHADER_DESC, IntInstructionCount, uint32_t) row(D3D12_SHADER_DESC, UintInstructionCount, uint32_t) \
    row(D3D12_SHADER_DESC, StaticFlowControlCount, uint32_t) row(D3D12_SHADER_DESC, DynamicFlowControlCount, uint32_t) \
    row(D3D12_SHADER_DESC, MacroInstructionCount, uint32_t) row(D3D12_SHADER_DESC, ArrayInstructionCount, uint32_t) \
    row(D3D12_SHADER_DESC, CutInstructionCount, uint32_t) row(D3D12_SHADER_DESC, EmitInstructionCount, uint32_t) \
    row(D3D12_SHADER_DESC, GSOutputTopology, D3D_PRIMITIVE_TOPOLOGY) row(D3D12_SHADER_DESC, GSMaxOutputVertexCount, uint32_t) \
    row(D3D12_SHADER_DESC, InputPrimitive, D3D_PRIMITIVE) row(D3D12_SHADER_DESC, PatchConstantParameters, uint32_t) \
    row(D3D12_SHADER_DESC, cGSInstanceCount, uint32_t) row(D3D12_SHADER_DESC, cControlPoints, uint32_t) \
    row(D3D12_SHADER_DESC, HSOutputPrimitive, D3D_TESSELLATOR_OUTPUT_PRIMITIVE) row(D3D12_SHADER_DESC, HSPartitioning, D3D_TESSELLATOR_PARTITIONING) \
    row(D3D12_SHADER_DESC, TessellatorDomain, D3D_TESSELLATOR_DOMAIN) row(D3D12_SHADER_DESC, cBarrierInstructions, uint32_t) \
    row(D3D12_SHADER_DESC, cInterlockedInstructions, uint32_t) row(D3D12_SHADER_DESC, cTextureStoreInstructions, uint32_t) \
    row(D3D12_SHADER_INPUT_BIND_DESC, Name, PSTR) row(D3D12_SHADER_INPUT_BIND_DESC, Type, D3D_SHADER_INPUT_TYPE) \
    row(D3D12_SHADER_INPUT_BIND_DESC, BindPoint, uint32_t) row(D3D12_SHADER_INPUT_BIND_DESC, BindCount, uint32_t) \
    row(D3D12_SHADER_INPUT_BIND_DESC, uFlags, uint32_t) row(D3D12_SHADER_INPUT_BIND_DESC, ReturnType, D3D_RESOURCE_RETURN_TYPE) \
    row(D3D12_SHADER_INPUT_BIND_DESC, Dimension, D3D_SRV_DIMENSION) row(D3D12_SHADER_INPUT_BIND_DESC, NumSamples, uint32_t) \
    row(D3D12_SHADER_INPUT_BIND_DESC, Space, uint32_t) row(D3D12_SHADER_INPUT_BIND_DESC, uID, uint32_t) row(D3D12_SHADER_NODE, Shader, PWSTR) \
    row(D3D12_SHADER_NODE, OverridesType, D3D12_NODE_OVERRIDES_TYPE) \
    row(D3D12_SHADER_NODE, pBroadcastingLaunchOverrides, D3D12_BROADCASTING_LAUNCH_OVERRIDES *) \
    row(D3D12_SHADER_NODE, pCoalescingLaunchOverrides, D3D12_COALESCING_LAUNCH_OVERRIDES *) \
    row(D3D12_SHADER_NODE, pThreadLaunchOverrides, D3D12_THREAD_LAUNCH_OVERRIDES *) \
    row(D3D12_SHADER_NODE, pCommonComputeNodeOverrides, D3D12_COMMON_COMPUTE_NODE_OVERRIDES *) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, Format, DXGI_FORMAT) row(D3D12_SHADER_RESOURCE_VIEW_DESC, ViewDimension, D3D12_SRV_DIMENSION) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, Shader4ComponentMapping, uint32_t) row(D3D12_SHADER_RESOURCE_VIEW_DESC, Buffer, D3D12_BUFFER_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture1D, D3D12_TEX1D_SRV) row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture1DArray, D3D12_TEX1D_ARRAY_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2D, D3D12_TEX2D_SRV) row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2DArray, D3D12_TEX2D_ARRAY_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2DMS, D3D12_TEX2DMS_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2DMSArray, D3D12_TEX2DMS_ARRAY_SRV) row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture3D, D3D12_TEX3D_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, TextureCube, D3D12_TEXCUBE_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, TextureCubeArray, D3D12_TEXCUBE_ARRAY_SRV) \
    row(D3D12_SHADER_RESOURCE_VIEW_DESC, RaytracingAccelerationStructure, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV) \
    row(D3D12_SHADER_TYPE_DESC, Class, D3D_SHADER_VARIABLE_CLASS) row(D3D12_SHADER_TYPE_DESC, Type, D3D_SHADER_VARIABLE_TYPE) \
    row(D3D12_SHADER_TYPE_DESC, Rows, uint32_t) row(D3D12_SHADER_TYPE_DESC, Columns, uint32_t) row(D3D12_SHADER_TYPE_DESC, Elements, uint32_t) \
    row(D3D12_SHADER_TYPE_DESC, Members, uint32_t) row(D3D12_SHADER_TYPE_DESC, Offset, uint32_t) row(D3D12_SHADER_TYPE_DESC, Name, PSTR) \
    row(D3D12_SHADER_VARIABLE_DESC, Name, PSTR) row(D3D12_SHADER_VARIABLE_DESC, StartOffset, uint32_t) row(D3D12_SHADER_VARIABLE_DESC, Size, uint32_t) \
    row(D3D12_SHADER_VARIABLE_DESC, uFlags, uint32_t) row(D3D12_SHADER_VARIABLE_DESC, DefaultValue, void *) \
    row(D3D12_SHADER_VARIABLE_DESC, StartTexture, uint32_t) row(D3D12_SHADER_VARIABLE_DESC, TextureSize, uint32_t) \
    row(D3D12_SHADER_VARIABLE_DESC, StartSampler, uint32_t) row(D3D12_SHADER_VARIABLE_DESC, SamplerSize, uint32_t) \
    row(D3D12_SIGNATURE_PARAMETER_DESC, SemanticName, PSTR) row(D3D12_SIGNATURE_PARAMETER_DESC, SemanticIndex, uint32_t) \
    row(D3D12_SIGNATURE_PARAMETER_DESC, Register, uint32_t) row(D3D12_SIGNATURE_PARAMETER_DESC, SystemValueType, D3D_NAME) \
    row(D3D12_SIGNATURE_PARAMETER_DESC, ComponentType, D3D_REGISTER_COMPONENT_TYPE) row(D3D12_SIGNATURE_PARAMETER_DESC, Mask, uint8_t) \
    row(D3D12_SIGNATURE_PARAMETER_DESC, ReadWriteMask, uint8_t) row(D3D12_SIGNATURE_PARAMETER_DESC, Stream, uint32_t) \
    row(D3D12_SIGNATURE_PARAMETER_DESC, MinPrecision, D3D_MIN_PRECISION) row(D3D12_SO_DECLARATION_ENTRY, Stream, uint32_t) \
    row(D3D12_SO_DECLARATION_ENTRY, SemanticName, PSTR) row(D3D12_SO_DECLARATION_ENTRY, SemanticIndex, uint32_t) \
    row(D3D12_SO_DECLARATION_ENTRY, StartComponent, uint8_t) row(D3D12_SO_DECLARATION_ENTRY, ComponentCount, uint8_t) \
    row(D3D12_SO_DECLARATION_ENTRY, OutputSlot, uint8_t) row(D3D12_STATE_OBJECT_CONFIG, Flags, D3D12_STATE_OBJECT_FLAGS) \
    row(D3D12_STATE_OBJECT_DESC, Type, D3D12_STATE_OBJECT_TYPE) row(D3D12_STATE_OBJECT_DESC, NumSubobjects, uint32_t) \
    row(D3D12_STATE_OBJECT_DESC, pSubobjects, D3D12_STATE_SUBOBJECT *) row(D3D12_STATE_SUBOBJECT, Type, D3D12_STATE_SUBOBJECT_TYPE) \
    row(D3D12_STATE_SUBOBJECT, pDesc, void *) row(D3D12_STATIC_SAMPLER_DESC, Filter, D3D12_FILTER) \
    row(D3D12_STATIC_SAMPLER_DESC, AddressU, D3D12_TEXTURE_ADDRESS_MODE) row(D3D12_STATIC_SAMPLER_DESC, AddressV, D3D12_TEXTURE_ADDRESS_MODE) \
    row(D3D12_STATIC_SAMPLER_DESC, AddressW, D3D12_TEXTURE_ADDRESS_MODE) row(D3D12_STATIC_SAMPLER_DESC, MipLODBias, float) \
    row(D3D12_STATIC_SAMPLER_DESC, MaxAnisotropy, uint32_t) row(D3D12_STATIC_SAMPLER_DESC, ComparisonFunc, D3D12_COMPARISON_FUNC) \
    row(D3D12_STATIC_SAMPLER_DESC, BorderColor, D3D12_STATIC_BORDER_COLOR) row(D3D12_STATIC_SAMPLER_DESC, MinLOD, float) \
    row(D3D12_STATIC_SAMPLER_DESC, MaxLOD, float) row(D3D12_STATIC_SAMPLER_DESC, ShaderRegister, uint32_t) \
    row(D3D12_STATIC_SAMPLER_DESC, RegisterSpace, uint32_t) row(D3D12_STATIC_SAMPLER_DESC, ShaderVisibility, D3D12_SHADER_VISIBILITY) \
    row(D3D12_STATIC_SAMPLER_DESC1, Filter, D3D12_FILTER) row(D3D12_STATIC_SAMPLER_DESC1, AddressU, D3D12_TEXTURE_ADDRESS_MODE) \
    row(D3D12_STATIC_SAMPLER_DESC1, AddressV, D3D12_TEXTURE_ADDRESS_MODE) row(D3D12_STATIC_SAMPLER_DESC1, AddressW, D3D12_TEXTURE_ADDRESS_MODE) \
    row(D3D12_STATIC_SAMPLER_DESC1, MipLODBias, float) row(D3D12_STATIC_SAMPLER_DESC1, MaxAnisotropy, uint32_t) \
    row(D3D12_STATIC_SAMPLER_DESC1, ComparisonFunc, D3D12_COMPARISON_FUNC) row(D3D12_STATIC_SAMPLER_DESC1, BorderColor, D3D12_STATIC_BORDER_COLOR) \
    row(D3D12_STATIC_SAMPLER_DESC1, MinLOD, float) row(D3D12_STATIC_SAMPLER_DESC1, MaxLOD, float) \
    row(D3D12_STATIC_SAMPLER_DESC1, ShaderRegister, uint32_t) row(D3D12_STATIC_SAMPLER_DESC1, RegisterSpace, uint32_t) \
    row(D3D12_STATIC_SAMPLER_DESC1, ShaderVisibility, D3D12_SHADER_VISIBILITY) row(D3D12_STATIC_SAMPLER_DESC1, Flags, D3D12_SAMPLER_FLAGS) \
    row(D3D12_STREAM_OUTPUT_BUFFER_VIEW, BufferLocation, uint64_t) row(D3D12_STREAM_OUTPUT_BUFFER_VIEW, SizeInBytes, uint64_t) \
    row(D3D12_STREAM_OUTPUT_BUFFER_VIEW, BufferFilledSizeLocation, uint64_t) \
    row(D3D12_STREAM_OUTPUT_DESC, pSODeclaration, D3D12_SO_DECLARATION_ENTRY *) row(D3D12_STREAM_OUTPUT_DESC, NumEntries, uint32_t) \
    row(D3D12_STREAM_OUTPUT_DESC, pBufferStrides, uint32_t *) row(D3D12_STREAM_OUTPUT_DESC, NumStrides, uint32_t) \
    row(D3D12_STREAM_OUTPUT_DESC, RasterizedStream, uint32_t) \
    row(D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION, pSubobjectToAssociate, D3D12_STATE_SUBOBJECT *) \
    row(D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION, NumExports, uint32_t) row(D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION, pExports, PWSTR *) \
    row(D3D12_SUBRESOURCE_DATA, pData, void *) row(D3D12_SUBRESOURCE_DATA, RowPitch, intptr_t) row(D3D12_SUBRESOURCE_DATA, SlicePitch, intptr_t) \
    row(D3D12_SUBRESOURCE_FOOTPRINT, Format, DXGI_FORMAT) row(D3D12_SUBRESOURCE_FOOTPRINT, Width, uint32_t) \
    row(D3D12_SUBRESOURCE_FOOTPRINT, Height, uint32_t) row(D3D12_SUBRESOURCE_FOOTPRINT, Depth, uint32_t) \
    row(D3D12_SUBRESOURCE_FOOTPRINT, RowPitch, uint32_t) row(D3D12_SUBRESOURCE_INFO, Offset, uint64_t) row(D3D12_SUBRESOURCE_INFO, RowPitch, uint32_t) \
    row(D3D12_SUBRESOURCE_INFO, DepthPitch, uint32_t) row(D3D12_SUBRESOURCE_RANGE_UINT64, Subresource, uint32_t) \
    row(D3D12_SUBRESOURCE_RANGE_UINT64, Range, D3D12_RANGE_UINT64) row(D3D12_SUBRESOURCE_TILING, WidthInTiles, uint32_t) \
    row(D3D12_SUBRESOURCE_TILING, HeightInTiles, uint16_t) row(D3D12_SUBRESOURCE_TILING, DepthInTiles, uint16_t) \
    row(D3D12_SUBRESOURCE_TILING, StartTileIndexInOverallResource, uint32_t) row(D3D12_TEX1D_ARRAY_DSV, MipSlice, uint32_t) \
    row(D3D12_TEX1D_ARRAY_DSV, FirstArraySlice, uint32_t) row(D3D12_TEX1D_ARRAY_DSV, ArraySize, uint32_t) \
    row(D3D12_TEX1D_ARRAY_RTV, MipSlice, uint32_t) row(D3D12_TEX1D_ARRAY_RTV, FirstArraySlice, uint32_t) \
    row(D3D12_TEX1D_ARRAY_RTV, ArraySize, uint32_t) row(D3D12_TEX1D_ARRAY_SRV, MostDetailedMip, uint32_t) \
    row(D3D12_TEX1D_ARRAY_SRV, MipLevels, uint32_t) row(D3D12_TEX1D_ARRAY_SRV, FirstArraySlice, uint32_t) \
    row(D3D12_TEX1D_ARRAY_SRV, ArraySize, uint32_t) row(D3D12_TEX1D_ARRAY_SRV, ResourceMinLODClamp, float) \
    row(D3D12_TEX1D_ARRAY_UAV, MipSlice, uint32_t) row(D3D12_TEX1D_ARRAY_UAV, FirstArraySlice, uint32_t) \
    row(D3D12_TEX1D_ARRAY_UAV, ArraySize, uint32_t) row(D3D12_TEX1D_DSV, MipSlice, uint32_t) row(D3D12_TEX1D_RTV, MipSlice, uint32_t) \
    row(D3D12_TEX1D_SRV, MostDetailedMip, uint32_t) row(D3D12_TEX1D_SRV, MipLevels, uint32_t) row(D3D12_TEX1D_SRV, ResourceMinLODClamp, float) \
    row(D3D12_TEX1D_UAV, MipSlice, uint32_t) row(D3D12_TEX2DMS_ARRAY_DSV, FirstArraySlice, uint32_t) row(D3D12_TEX2DMS_ARRAY_DSV, ArraySize, uint32_t) \
    row(D3D12_TEX2DMS_ARRAY_RTV, FirstArraySlice, uint32_t) row(D3D12_TEX2DMS_ARRAY_RTV, ArraySize, uint32_t) \
    row(D3D12_TEX2DMS_ARRAY_SRV, FirstArraySlice, uint32_t) row(D3D12_TEX2DMS_ARRAY_SRV, ArraySize, uint32_t) \
    row(D3D12_TEX2DMS_ARRAY_UAV, FirstArraySlice, uint32_t) row(D3D12_TEX2DMS_ARRAY_UAV, ArraySize, uint32_t) \
    row(D3D12_TEX2DMS_DSV, UnusedField_NothingToDefine, uint32_t) row(D3D12_TEX2DMS_RTV, UnusedField_NothingToDefine, uint32_t) \
    row(D3D12_TEX2DMS_SRV, UnusedField_NothingToDefine, uint32_t) row(D3D12_TEX2DMS_UAV, UnusedField_NothingToDefine, uint32_t) \
    row(D3D12_TEX2D_ARRAY_DSV, MipSlice, uint32_t) row(D3D12_TEX2D_ARRAY_DSV, FirstArraySlice, uint32_t) \
    row(D3D12_TEX2D_ARRAY_DSV, ArraySize, uint32_t) row(D3D12_TEX2D_ARRAY_RTV, MipSlice, uint32_t) \
    row(D3D12_TEX2D_ARRAY_RTV, FirstArraySlice, uint32_t) row(D3D12_TEX2D_ARRAY_RTV, ArraySize, uint32_t) \
    row(D3D12_TEX2D_ARRAY_RTV, PlaneSlice, uint32_t) row(D3D12_TEX2D_ARRAY_SRV, MostDetailedMip, uint32_t) \
    row(D3D12_TEX2D_ARRAY_SRV, MipLevels, uint32_t) row(D3D12_TEX2D_ARRAY_SRV, FirstArraySlice, uint32_t) \
    row(D3D12_TEX2D_ARRAY_SRV, ArraySize, uint32_t) row(D3D12_TEX2D_ARRAY_SRV, PlaneSlice, uint32_t) \
    row(D3D12_TEX2D_ARRAY_SRV, ResourceMinLODClamp, float) row(D3D12_TEX2D_ARRAY_UAV, MipSlice, uint32_t) \
    row(D3D12_TEX2D_ARRAY_UAV, FirstArraySlice, uint32_t) row(D3D12_TEX2D_ARRAY_UAV, ArraySize, uint32_t) \
    row(D3D12_TEX2D_ARRAY_UAV, PlaneSlice, uint32_t) row(D3D12_TEX2D_DSV, MipSlice, uint32_t) row(D3D12_TEX2D_RTV, MipSlice, uint32_t) \
    row(D3D12_TEX2D_RTV, PlaneSlice, uint32_t) row(D3D12_TEX2D_SRV, MostDetailedMip, uint32_t) row(D3D12_TEX2D_SRV, MipLevels, uint32_t) \
    row(D3D12_TEX2D_SRV, PlaneSlice, uint32_t) row(D3D12_TEX2D_SRV, ResourceMinLODClamp, float) row(D3D12_TEX2D_UAV, MipSlice, uint32_t) \
    row(D3D12_TEX2D_UAV, PlaneSlice, uint32_t) row(D3D12_TEX3D_RTV, MipSlice, uint32_t) row(D3D12_TEX3D_RTV, FirstWSlice, uint32_t) \
    row(D3D12_TEX3D_RTV, WSize, uint32_t) row(D3D12_TEX3D_SRV, MostDetailedMip, uint32_t) row(D3D12_TEX3D_SRV, MipLevels, uint32_t) \
    row(D3D12_TEX3D_SRV, ResourceMinLODClamp, float) row(D3D12_TEX3D_UAV, MipSlice, uint32_t) row(D3D12_TEX3D_UAV, FirstWSlice, uint32_t) \
    row(D3D12_TEX3D_UAV, WSize, uint32_t) row(D3D12_TEXCUBE_ARRAY_SRV, MostDetailedMip, uint32_t) row(D3D12_TEXCUBE_ARRAY_SRV, MipLevels, uint32_t) \
    row(D3D12_TEXCUBE_ARRAY_SRV, First2DArrayFace, uint32_t) row(D3D12_TEXCUBE_ARRAY_SRV, NumCubes, uint32_t) \
    row(D3D12_TEXCUBE_ARRAY_SRV, ResourceMinLODClamp, float) row(D3D12_TEXCUBE_SRV, MostDetailedMip, uint32_t) \
    row(D3D12_TEXCUBE_SRV, MipLevels, uint32_t) row(D3D12_TEXCUBE_SRV, ResourceMinLODClamp, float) \
    row(D3D12_TEXTURE_BARRIER, SyncBefore, D3D12_BARRIER_SYNC) row(D3D12_TEXTURE_BARRIER, SyncAfter, D3D12_BARRIER_SYNC) \
    row(D3D12_TEXTURE_BARRIER, AccessBefore, D3D12_BARRIER_ACCESS) row(D3D12_TEXTURE_BARRIER, AccessAfter, D3D12_BARRIER_ACCESS) \
    row(D3D12_TEXTURE_BARRIER, LayoutBefore, D3D12_BARRIER_LAYOUT) row(D3D12_TEXTURE_BARRIER, LayoutAfter, D3D12_BARRIER_LAYOUT) \
    row(D3D12_TEXTURE_BARRIER, pResource, ID3D12Resource *) row(D3D12_TEXTURE_BARRIER, Subresources, D3D12_BARRIER_SUBRESOURCE_RANGE) \
    row(D3D12_TEXTURE_BARRIER, Flags, D3D12_TEXTURE_BARRIER_FLAGS) row(D3D12_TEXTURE_COPY_LOCATION, pResource, ID3D12Resource *) \
    row(D3D12_TEXTURE_COPY_LOCATION, Type, D3D12_TEXTURE_COPY_TYPE) \
    row(D3D12_TEXTURE_COPY_LOCATION, PlacedFootprint, D3D12_PLACED_SUBRESOURCE_FOOTPRINT) row(D3D12_TEXTURE_COPY_LOCATION, SubresourceIndex, uint32_t) \
    row(D3D12_THREAD_LAUNCH_OVERRIDES, pLocalRootArgumentsTableIndex, uint32_t *) row(D3D12_THREAD_LAUNCH_OVERRIDES, pProgramEntry, BOOL *) \
    row(D3D12_THREAD_LAUNCH_OVERRIDES, pNewName, D3D12_NODE_ID *) row(D3D12_THREAD_LAUNCH_OVERRIDES, pShareInputOf, D3D12_NODE_ID *) \
    row(D3D12_THREAD_LAUNCH_OVERRIDES, NumOutputOverrides, uint32_t) \
    row(D3D12_THREAD_LAUNCH_OVERRIDES, pOutputOverrides, D3D12_NODE_OUTPUT_OVERRIDES *) row(D3D12_TILED_RESOURCE_COORDINATE, X, uint32_t) \
    row(D3D12_TILED_RESOURCE_COORDINATE, Y, uint32_t) row(D3D12_TILED_RESOURCE_COORDINATE, Z, uint32_t) \
    row(D3D12_TILED_RESOURCE_COORDINATE, Subresource, uint32_t) row(D3D12_TILE_REGION_SIZE, NumTiles, uint32_t) \
    row(D3D12_TILE_REGION_SIZE, UseBox, BOOL) row(D3D12_TILE_REGION_SIZE, Width, uint32_t) row(D3D12_TILE_REGION_SIZE, Height, uint16_t) \
    row(D3D12_TILE_REGION_SIZE, Depth, uint16_t) row(D3D12_TILE_SHAPE, WidthInTexels, uint32_t) row(D3D12_TILE_SHAPE, HeightInTexels, uint32_t) \
    row(D3D12_TILE_SHAPE, DepthInTexels, uint32_t) row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Format, DXGI_FORMAT) \
    row(D3D12_UNORDERED_ACCESS_VIEW_DESC, ViewDimension, D3D12_UAV_DIMENSION) row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Buffer, D3D12_BUFFER_UAV) \
    row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture1D, D3D12_TEX1D_UAV) row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture1DArray, D3D12_TEX1D_ARRAY_UAV) \
    row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture2D, D3D12_TEX2D_UAV) row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture2DArray, D3D12_TEX2D_ARRAY_UAV) \
    row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture2DMS, D3D12_TEX2DMS_UAV) \
    row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture2DMSArray, D3D12_TEX2DMS_ARRAY_UAV) row(D3D12_UNORDERED_ACCESS_VIEW_DESC, Texture3D, D3D12_TEX3D_UAV) \
    row(D3D12_VERSIONED_DEVICE_REMOVED_EXTENDED_DATA, Version, D3D12_DRED_VERSION) \
    row(D3D12_VERSIONED_DEVICE_REMOVED_EXTENDED_DATA, Dred_1_0, D3D12_DEVICE_REMOVED_EXTENDED_DATA) \
    row(D3D12_VERSIONED_DEVICE_REMOVED_EXTENDED_DATA, Dred_1_1, D3D12_DEVICE_REMOVED_EXTENDED_DATA1) \
    row(D3D12_VERSIONED_DEVICE_REMOVED_EXTENDED_DATA, Dred_1_2, D3D12_DEVICE_REMOVED_EXTENDED_DATA2) \
    row(D3D12_VERSIONED_DEVICE_REMOVED_EXTENDED_DATA, Dred_1_3, D3D12_DEVICE_REMOVED_EXTENDED_DATA3) \
    row(D3D12_VERSIONED_ROOT_SIGNATURE_DESC, Version, D3D_ROOT_SIGNATURE_VERSION) \
    row(D3D12_VERSIONED_ROOT_SIGNATURE_DESC, Desc_1_0, D3D12_ROOT_SIGNATURE_DESC) \
    row(D3D12_VERSIONED_ROOT_SIGNATURE_DESC, Desc_1_1, D3D12_ROOT_SIGNATURE_DESC1) \
    row(D3D12_VERSIONED_ROOT_SIGNATURE_DESC, Desc_1_2, D3D12_ROOT_SIGNATURE_DESC2) row(D3D12_VERTEX_BUFFER_VIEW, BufferLocation, uint64_t) \
    row(D3D12_VERTEX_BUFFER_VIEW, SizeInBytes, uint32_t) row(D3D12_VERTEX_BUFFER_VIEW, StrideInBytes, uint32_t) row(D3D12_VIEWPORT, TopLeftX, float) \
    row(D3D12_VIEWPORT, TopLeftY, float) row(D3D12_VIEWPORT, Width, float) row(D3D12_VIEWPORT, Height, float) row(D3D12_VIEWPORT, MinDepth, float) \
    row(D3D12_VIEWPORT, MaxDepth, float) row(D3D12_VIEW_INSTANCE_LOCATION, ViewportArrayIndex, uint32_t) \
    row(D3D12_VIEW_INSTANCE_LOCATION, RenderTargetArrayIndex, uint32_t) row(D3D12_VIEW_INSTANCING_DESC, ViewInstanceCount, uint32_t) \
    row(D3D12_VIEW_INSTANCING_DESC, pViewInstanceLocations, D3D12_VIEW_INSTANCE_LOCATION *) \
    row(D3D12_VIEW_INSTANCING_DESC, Flags, D3D12_VIEW_INSTANCING_FLAGS) row(D3D12_WORK_GRAPH_DESC, ProgramName, PWSTR) \
    row(D3D12_WORK_GRAPH_DESC, Flags, D3D12_WORK_GRAPH_FLAGS) row(D3D12_WORK_GRAPH_DESC, NumEntrypoints, uint32_t) \
    row(D3D12_WORK_GRAPH_DESC, pEntrypoints, D3D12_NODE_ID *) row(D3D12_WORK_GRAPH_DESC, NumExplicitlyDefinedNodes, uint32_t) \
    row(D3D12_WORK_GRAPH_DESC, pExplicitlyDefinedNodes, D3D12_NODE *) row(D3D12_WORK_GRAPH_MEMORY_REQUIREMENTS, MinSizeInBytes, uint64_t) \
    row(D3D12_WORK_GRAPH_MEMORY_REQUIREMENTS, MaxSizeInBytes, uint64_t) row(D3D12_WORK_GRAPH_MEMORY_REQUIREMENTS, SizeGranularityInBytes, uint32_t) \
    row(D3D12_WRITEBUFFERIMMEDIATE_PARAMETER, Dest, uint64_t) row(D3D12_WRITEBUFFERIMMEDIATE_PARAMETER, Value, uint32_t) \

#define LENGTHS_DIRECT3D_12(row) \
    row("D3D12_BLEND_DESC::RenderTarget", D3D12_BLEND_DESC, RenderTarget, D3D12_RENDER_TARGET_BLEND_DESC) \
    row("D3D12_CLEAR_VALUE::_Anonymous_e__Union::Color", D3D12_CLEAR_VALUE, Color, float) \
    row("D3D12_GRAPHICS_PIPELINE_STATE_DESC::RTVFormats", D3D12_GRAPHICS_PIPELINE_STATE_DESC, RTVFormats, DXGI_FORMAT) \
    row("D3D12_PROGRAM_IDENTIFIER::OpaqueData", D3D12_PROGRAM_IDENTIFIER, OpaqueData, uint64_t) \
    row("D3D12_RAYTRACING_INSTANCE_DESC::Transform", D3D12_RAYTRACING_INSTANCE_DESC, Transform, float) \
    row("D3D12_RT_FORMAT_ARRAY::RTFormats", D3D12_RT_FORMAT_ARRAY, RTFormats, DXGI_FORMAT) \
    row("D3D12_SAMPLER_DESC2::_Anonymous_e__Union::FloatBorderColor", D3D12_SAMPLER_DESC2, FloatBorderColor, float) \
    row("D3D12_SAMPLER_DESC2::_Anonymous_e__Union::UintBorderColor", D3D12_SAMPLER_DESC2, UintBorderColor, uint32_t) \
    row("D3D12_SAMPLER_DESC::BorderColor", D3D12_SAMPLER_DESC, BorderColor, float) \
    row("D3D12_SERIALIZED_DATA_DRIVER_MATCHING_IDENTIFIER::DriverOpaqueVersioningData", D3D12_SERIALIZED_DATA_DRIVER_MATCHING_IDENTIFIER, DriverOpaqueVersioningData, uint8_t) \

#define IDS_DIRECT3D_12(row) \
    row(CLSID_D3D12Debug) row(CLSID_D3D12DeviceFactory) row(CLSID_D3D12DeviceRemovedExtendedData) row(CLSID_D3D12SDKConfiguration) \
    row(CLSID_D3D12Tools) row(D3D12ExperimentalShaderModels) row(D3D12TiledResourceTier4) row(D3D12_PROTECTED_RESOURCES_SESSION_HARDWARE_PROTECTED) \
    row(DXGI_DEBUG_D3D12) row(WKPDID_D3DAutoDebugObjectNameW) row(IID_ID3D12CommandAllocator) row(IID_ID3D12CommandList) row(IID_ID3D12CommandQueue) \
    row(IID_ID3D12DescriptorHeap) row(IID_ID3D12Device) row(IID_ID3D12DeviceChild) row(IID_ID3D12Fence) row(IID_ID3D12GraphicsCommandList) \
    row(IID_ID3D12Object) row(IID_ID3D12Pageable) row(IID_ID3D12PipelineState) row(IID_ID3D12QueryHeap) row(IID_ID3D12Resource) \
    row(IID_ID3D12RootSignature) \

#define CONSTANTS_DIRECT3D_12(row) \
    row(D3D12_AUTO_BREADCRUMB_OP_SETMARKER) row(D3D12_AUTO_BREADCRUMB_OP_BEGINEVENT) row(D3D12_AUTO_BREADCRUMB_OP_ENDEVENT) \
    row(D3D12_AUTO_BREADCRUMB_OP_DRAWINSTANCED) row(D3D12_AUTO_BREADCRUMB_OP_DRAWINDEXEDINSTANCED) row(D3D12_AUTO_BREADCRUMB_OP_EXECUTEINDIRECT) \
    row(D3D12_AUTO_BREADCRUMB_OP_DISPATCH) row(D3D12_AUTO_BREADCRUMB_OP_COPYBUFFERREGION) row(D3D12_AUTO_BREADCRUMB_OP_COPYTEXTUREREGION) \
    row(D3D12_AUTO_BREADCRUMB_OP_COPYRESOURCE) row(D3D12_AUTO_BREADCRUMB_OP_COPYTILES) row(D3D12_AUTO_BREADCRUMB_OP_RESOLVESUBRESOURCE) \
    row(D3D12_AUTO_BREADCRUMB_OP_CLEARRENDERTARGETVIEW) row(D3D12_AUTO_BREADCRUMB_OP_CLEARUNORDEREDACCESSVIEW) \
    row(D3D12_AUTO_BREADCRUMB_OP_CLEARDEPTHSTENCILVIEW) row(D3D12_AUTO_BREADCRUMB_OP_RESOURCEBARRIER) row(D3D12_AUTO_BREADCRUMB_OP_EXECUTEBUNDLE) \
    row(D3D12_AUTO_BREADCRUMB_OP_PRESENT) row(D3D12_AUTO_BREADCRUMB_OP_RESOLVEQUERYDATA) row(D3D12_AUTO_BREADCRUMB_OP_BEGINSUBMISSION) \
    row(D3D12_AUTO_BREADCRUMB_OP_ENDSUBMISSION) row(D3D12_AUTO_BREADCRUMB_OP_DECODEFRAME) row(D3D12_AUTO_BREADCRUMB_OP_PROCESSFRAMES) \
    row(D3D12_AUTO_BREADCRUMB_OP_ATOMICCOPYBUFFERUINT) row(D3D12_AUTO_BREADCRUMB_OP_ATOMICCOPYBUFFERUINT64) \
    row(D3D12_AUTO_BREADCRUMB_OP_RESOLVESUBRESOURCEREGION) row(D3D12_AUTO_BREADCRUMB_OP_WRITEBUFFERIMMEDIATE) \
    row(D3D12_AUTO_BREADCRUMB_OP_DECODEFRAME1) row(D3D12_AUTO_BREADCRUMB_OP_SETPROTECTEDRESOURCESESSION) row(D3D12_AUTO_BREADCRUMB_OP_DECODEFRAME2) \
    row(D3D12_AUTO_BREADCRUMB_OP_PROCESSFRAMES1) row(D3D12_AUTO_BREADCRUMB_OP_BUILDRAYTRACINGACCELERATIONSTRUCTURE) \
    row(D3D12_AUTO_BREADCRUMB_OP_EMITRAYTRACINGACCELERATIONSTRUCTUREPOSTBUILDINFO) row(D3D12_AUTO_BREADCRUMB_OP_COPYRAYTRACINGACCELERATIONSTRUCTURE) \
    row(D3D12_AUTO_BREADCRUMB_OP_DISPATCHRAYS) row(D3D12_AUTO_BREADCRUMB_OP_INITIALIZEMETACOMMAND) row(D3D12_AUTO_BREADCRUMB_OP_EXECUTEMETACOMMAND) \
    row(D3D12_AUTO_BREADCRUMB_OP_ESTIMATEMOTION) row(D3D12_AUTO_BREADCRUMB_OP_RESOLVEMOTIONVECTORHEAP) row(D3D12_AUTO_BREADCRUMB_OP_SETPIPELINESTATE1) \
    row(D3D12_AUTO_BREADCRUMB_OP_INITIALIZEEXTENSIONCOMMAND) row(D3D12_AUTO_BREADCRUMB_OP_EXECUTEEXTENSIONCOMMAND) \
    row(D3D12_AUTO_BREADCRUMB_OP_DISPATCHMESH) row(D3D12_AUTO_BREADCRUMB_OP_ENCODEFRAME) row(D3D12_AUTO_BREADCRUMB_OP_RESOLVEENCODEROUTPUTMETADATA) \
    row(D3D12_AUTO_BREADCRUMB_OP_BARRIER) row(D3D12_AUTO_BREADCRUMB_OP_BEGIN_COMMAND_LIST) row(D3D12_AUTO_BREADCRUMB_OP_DISPATCHGRAPH) \
    row(D3D12_AUTO_BREADCRUMB_OP_SETPROGRAM) row(D3D12_AXIS_SHADING_RATE_1X) row(D3D12_AXIS_SHADING_RATE_2X) row(D3D12_AXIS_SHADING_RATE_4X) \
    row(D3D12_BACKGROUND_PROCESSING_MODE_ALLOWED) row(D3D12_BACKGROUND_PROCESSING_MODE_ALLOW_INTRUSIVE_MEASUREMENTS) \
    row(D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_BACKGROUND_WORK) row(D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_PROFILING_BY_SYSTEM) \
    row(D3D12_BARRIER_ACCESS_COMMON) row(D3D12_BARRIER_ACCESS_VERTEX_BUFFER) row(D3D12_BARRIER_ACCESS_CONSTANT_BUFFER) \
    row(D3D12_BARRIER_ACCESS_INDEX_BUFFER) row(D3D12_BARRIER_ACCESS_RENDER_TARGET) row(D3D12_BARRIER_ACCESS_UNORDERED_ACCESS) \
    row(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_WRITE) row(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ) row(D3D12_BARRIER_ACCESS_SHADER_RESOURCE) \
    row(D3D12_BARRIER_ACCESS_STREAM_OUTPUT) row(D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT) row(D3D12_BARRIER_ACCESS_PREDICATION) \
    row(D3D12_BARRIER_ACCESS_COPY_DEST) row(D3D12_BARRIER_ACCESS_COPY_SOURCE) row(D3D12_BARRIER_ACCESS_RESOLVE_DEST) \
    row(D3D12_BARRIER_ACCESS_RESOLVE_SOURCE) row(D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_READ) \
    row(D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_WRITE) row(D3D12_BARRIER_ACCESS_SHADING_RATE_SOURCE) \
    row(D3D12_BARRIER_ACCESS_VIDEO_DECODE_READ) row(D3D12_BARRIER_ACCESS_VIDEO_DECODE_WRITE) row(D3D12_BARRIER_ACCESS_VIDEO_PROCESS_READ) \
    row(D3D12_BARRIER_ACCESS_VIDEO_PROCESS_WRITE) row(D3D12_BARRIER_ACCESS_VIDEO_ENCODE_READ) row(D3D12_BARRIER_ACCESS_VIDEO_ENCODE_WRITE) \
    row(D3D12_BARRIER_ACCESS_NO_ACCESS) row(D3D12_BARRIER_LAYOUT_UNDEFINED) row(D3D12_BARRIER_LAYOUT_COMMON) row(D3D12_BARRIER_LAYOUT_PRESENT) \
    row(D3D12_BARRIER_LAYOUT_GENERIC_READ) row(D3D12_BARRIER_LAYOUT_RENDER_TARGET) row(D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS) \
    row(D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_WRITE) row(D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_READ) row(D3D12_BARRIER_LAYOUT_SHADER_RESOURCE) \
    row(D3D12_BARRIER_LAYOUT_COPY_SOURCE) row(D3D12_BARRIER_LAYOUT_COPY_DEST) row(D3D12_BARRIER_LAYOUT_RESOLVE_SOURCE) \
    row(D3D12_BARRIER_LAYOUT_RESOLVE_DEST) row(D3D12_BARRIER_LAYOUT_SHADING_RATE_SOURCE) row(D3D12_BARRIER_LAYOUT_VIDEO_DECODE_READ) \
    row(D3D12_BARRIER_LAYOUT_VIDEO_DECODE_WRITE) row(D3D12_BARRIER_LAYOUT_VIDEO_PROCESS_READ) row(D3D12_BARRIER_LAYOUT_VIDEO_PROCESS_WRITE) \
    row(D3D12_BARRIER_LAYOUT_VIDEO_ENCODE_READ) row(D3D12_BARRIER_LAYOUT_VIDEO_ENCODE_WRITE) row(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON) \
    row(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ) row(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_UNORDERED_ACCESS) \
    row(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_SHADER_RESOURCE) row(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_SOURCE) \
    row(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_DEST) row(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COMMON) \
    row(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_GENERIC_READ) row(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_UNORDERED_ACCESS) \
    row(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_SHADER_RESOURCE) row(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_SOURCE) \
    row(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_DEST) row(D3D12_BARRIER_LAYOUT_VIDEO_QUEUE_COMMON) row(D3D12_BARRIER_SYNC_NONE) \
    row(D3D12_BARRIER_SYNC_ALL) row(D3D12_BARRIER_SYNC_DRAW) row(D3D12_BARRIER_SYNC_INDEX_INPUT) row(D3D12_BARRIER_SYNC_VERTEX_SHADING) \
    row(D3D12_BARRIER_SYNC_PIXEL_SHADING) row(D3D12_BARRIER_SYNC_DEPTH_STENCIL) row(D3D12_BARRIER_SYNC_RENDER_TARGET) \
    row(D3D12_BARRIER_SYNC_COMPUTE_SHADING) row(D3D12_BARRIER_SYNC_RAYTRACING) row(D3D12_BARRIER_SYNC_COPY) row(D3D12_BARRIER_SYNC_RESOLVE) \
    row(D3D12_BARRIER_SYNC_EXECUTE_INDIRECT) row(D3D12_BARRIER_SYNC_PREDICATION) row(D3D12_BARRIER_SYNC_ALL_SHADING) \
    row(D3D12_BARRIER_SYNC_NON_PIXEL_SHADING) row(D3D12_BARRIER_SYNC_EMIT_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO) \
    row(D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW) row(D3D12_BARRIER_SYNC_VIDEO_DECODE) row(D3D12_BARRIER_SYNC_VIDEO_PROCESS) \
    row(D3D12_BARRIER_SYNC_VIDEO_ENCODE) row(D3D12_BARRIER_SYNC_BUILD_RAYTRACING_ACCELERATION_STRUCTURE) \
    row(D3D12_BARRIER_SYNC_COPY_RAYTRACING_ACCELERATION_STRUCTURE) row(D3D12_BARRIER_SYNC_SPLIT) row(D3D12_BARRIER_TYPE_GLOBAL) \
    row(D3D12_BARRIER_TYPE_TEXTURE) row(D3D12_BARRIER_TYPE_BUFFER) row(D3D12_BLEND_ZERO) row(D3D12_BLEND_ONE) row(D3D12_BLEND_SRC_COLOR) \
    row(D3D12_BLEND_INV_SRC_COLOR) row(D3D12_BLEND_SRC_ALPHA) row(D3D12_BLEND_INV_SRC_ALPHA) row(D3D12_BLEND_DEST_ALPHA) \
    row(D3D12_BLEND_INV_DEST_ALPHA) row(D3D12_BLEND_DEST_COLOR) row(D3D12_BLEND_INV_DEST_COLOR) row(D3D12_BLEND_SRC_ALPHA_SAT) \
    row(D3D12_BLEND_BLEND_FACTOR) row(D3D12_BLEND_INV_BLEND_FACTOR) row(D3D12_BLEND_SRC1_COLOR) row(D3D12_BLEND_INV_SRC1_COLOR) \
    row(D3D12_BLEND_SRC1_ALPHA) row(D3D12_BLEND_INV_SRC1_ALPHA) row(D3D12_BLEND_ALPHA_FACTOR) row(D3D12_BLEND_INV_ALPHA_FACTOR) \
    row(D3D12_BLEND_OP_ADD) row(D3D12_BLEND_OP_SUBTRACT) row(D3D12_BLEND_OP_REV_SUBTRACT) row(D3D12_BLEND_OP_MIN) row(D3D12_BLEND_OP_MAX) \
    row(D3D12_BUFFER_SRV_FLAG_NONE) row(D3D12_BUFFER_SRV_FLAG_RAW) row(D3D12_BUFFER_UAV_FLAG_NONE) row(D3D12_BUFFER_UAV_FLAG_RAW) \
    row(D3D12_CLEAR_FLAG_DEPTH) row(D3D12_CLEAR_FLAG_STENCIL) row(D3D12_COLOR_WRITE_ENABLE_RED) row(D3D12_COLOR_WRITE_ENABLE_GREEN) \
    row(D3D12_COLOR_WRITE_ENABLE_BLUE) row(D3D12_COLOR_WRITE_ENABLE_ALPHA) row(D3D12_COLOR_WRITE_ENABLE_ALL) row(D3D12_COMMAND_LIST_FLAG_NONE) \
    row(D3D12_COMMAND_LIST_SUPPORT_FLAG_NONE) row(D3D12_COMMAND_LIST_SUPPORT_FLAG_DIRECT) row(D3D12_COMMAND_LIST_SUPPORT_FLAG_BUNDLE) \
    row(D3D12_COMMAND_LIST_SUPPORT_FLAG_COMPUTE) row(D3D12_COMMAND_LIST_SUPPORT_FLAG_COPY) row(D3D12_COMMAND_LIST_SUPPORT_FLAG_VIDEO_DECODE) \
    row(D3D12_COMMAND_LIST_SUPPORT_FLAG_VIDEO_PROCESS) row(D3D12_COMMAND_LIST_SUPPORT_FLAG_VIDEO_ENCODE) row(D3D12_COMMAND_LIST_TYPE_DIRECT) \
    row(D3D12_COMMAND_LIST_TYPE_BUNDLE) row(D3D12_COMMAND_LIST_TYPE_COMPUTE) row(D3D12_COMMAND_LIST_TYPE_COPY) \
    row(D3D12_COMMAND_LIST_TYPE_VIDEO_DECODE) row(D3D12_COMMAND_LIST_TYPE_VIDEO_PROCESS) row(D3D12_COMMAND_LIST_TYPE_VIDEO_ENCODE) \
    row(D3D12_COMMAND_LIST_TYPE_NONE) row(D3D12_COMMAND_POOL_FLAG_NONE) row(D3D12_COMMAND_QUEUE_FLAG_NONE) \
    row(D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT) row(D3D12_COMMAND_QUEUE_PRIORITY_NORMAL) row(D3D12_COMMAND_QUEUE_PRIORITY_HIGH) \
    row(D3D12_COMMAND_QUEUE_PRIORITY_GLOBAL_REALTIME) row(D3D12_COMMAND_RECORDER_FLAG_NONE) row(D3D12_COMPARISON_FUNC_NONE) \
    row(D3D12_COMPARISON_FUNC_NEVER) row(D3D12_COMPARISON_FUNC_LESS) row(D3D12_COMPARISON_FUNC_EQUAL) row(D3D12_COMPARISON_FUNC_LESS_EQUAL) \
    row(D3D12_COMPARISON_FUNC_GREATER) row(D3D12_COMPARISON_FUNC_NOT_EQUAL) row(D3D12_COMPARISON_FUNC_GREATER_EQUAL) row(D3D12_COMPARISON_FUNC_ALWAYS) \
    row(D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF) row(D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON) \
    row(D3D12_CONSERVATIVE_RASTERIZATION_TIER_NOT_SUPPORTED) row(D3D12_CONSERVATIVE_RASTERIZATION_TIER_1) row(D3D12_CONSERVATIVE_RASTERIZATION_TIER_2) \
    row(D3D12_CONSERVATIVE_RASTERIZATION_TIER_3) row(D3D12_CPU_PAGE_PROPERTY_UNKNOWN) row(D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE) \
    row(D3D12_CPU_PAGE_PROPERTY_WRITE_COMBINE) row(D3D12_CPU_PAGE_PROPERTY_WRITE_BACK) row(D3D12_CROSS_NODE_SHARING_TIER_NOT_SUPPORTED) \
    row(D3D12_CROSS_NODE_SHARING_TIER_1_EMULATED) row(D3D12_CROSS_NODE_SHARING_TIER_1) row(D3D12_CROSS_NODE_SHARING_TIER_2) \
    row(D3D12_CROSS_NODE_SHARING_TIER_3) row(D3D12_CULL_MODE_NONE) row(D3D12_CULL_MODE_FRONT) row(D3D12_CULL_MODE_BACK) \
    row(D3D12_DEBUG_COMMAND_LIST_PARAMETER_GPU_BASED_VALIDATION_SETTINGS) row(D3D12_DEBUG_DEVICE_PARAMETER_FEATURE_FLAGS) \
    row(D3D12_DEBUG_DEVICE_PARAMETER_GPU_BASED_VALIDATION_SETTINGS) row(D3D12_DEBUG_DEVICE_PARAMETER_GPU_SLOWDOWN_PERFORMANCE_FACTOR) \
    row(D3D12_DEBUG_FEATURE_NONE) row(D3D12_DEBUG_FEATURE_ALLOW_BEHAVIOR_CHANGING_DEBUG_AIDS) \
    row(D3D12_DEBUG_FEATURE_CONSERVATIVE_RESOURCE_STATE_TRACKING) row(D3D12_DEBUG_FEATURE_DISABLE_VIRTUALIZED_BUNDLES_VALIDATION) \
    row(D3D12_DEBUG_FEATURE_EMULATE_WINDOWS7) row(D3D12_DEPTH_WRITE_MASK_ZERO) row(D3D12_DEPTH_WRITE_MASK_ALL) row(D3D12_DESCRIPTOR_HEAP_FLAG_NONE) \
    row(D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE) row(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) row(D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER) \
    row(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) row(D3D12_DESCRIPTOR_HEAP_TYPE_DSV) row(D3D12_DESCRIPTOR_HEAP_TYPE_NUM_TYPES) \
    row(D3D12_DESCRIPTOR_RANGE_FLAG_NONE) row(D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE) row(D3D12_DESCRIPTOR_RANGE_FLAG_DATA_VOLATILE) \
    row(D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE) row(D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC) \
    row(D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_STATIC_KEEPING_BUFFER_BOUNDS_CHECKS) row(D3D12_DESCRIPTOR_RANGE_TYPE_SRV) \
    row(D3D12_DESCRIPTOR_RANGE_TYPE_UAV) row(D3D12_DESCRIPTOR_RANGE_TYPE_CBV) row(D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER) \
    row(D3D12_DEVICE_FACTORY_FLAG_NONE) row(D3D12_DEVICE_FACTORY_FLAG_ALLOW_RETURNING_EXISTING_DEVICE) \
    row(D3D12_DEVICE_FACTORY_FLAG_ALLOW_RETURNING_INCOMPATIBLE_EXISTING_DEVICE) \
    row(D3D12_DEVICE_FACTORY_FLAG_DISALLOW_STORING_NEW_DEVICE_AS_SINGLETON) row(D3D12_DEVICE_FLAG_NONE) row(D3D12_DEVICE_FLAG_DEBUG_LAYER_ENABLED) \
    row(D3D12_DEVICE_FLAG_GPU_BASED_VALIDATION_ENABLED) row(D3D12_DEVICE_FLAG_SYNCHRONIZED_COMMAND_QUEUE_VALIDATION_DISABLED) \
    row(D3D12_DEVICE_FLAG_DRED_AUTO_BREADCRUMBS_ENABLED) row(D3D12_DEVICE_FLAG_DRED_PAGE_FAULT_REPORTING_ENABLED) \
    row(D3D12_DEVICE_FLAG_DRED_WATSON_REPORTING_ENABLED) row(D3D12_DEVICE_FLAG_DRED_BREADCRUMB_CONTEXT_ENABLED) \
    row(D3D12_DEVICE_FLAG_DRED_USE_MARKERS_ONLY_BREADCRUMBS) row(D3D12_DEVICE_FLAG_SHADER_INSTRUMENTATION_ENABLED) \
    row(D3D12_DEVICE_FLAG_AUTO_DEBUG_NAME_ENABLED) row(D3D12_DEVICE_FLAG_FORCE_LEGACY_STATE_VALIDATION) row(D3D12_DISPATCH_MODE_NODE_CPU_INPUT) \
    row(D3D12_DISPATCH_MODE_NODE_GPU_INPUT) row(D3D12_DISPATCH_MODE_MULTI_NODE_CPU_INPUT) row(D3D12_DISPATCH_MODE_MULTI_NODE_GPU_INPUT) \
    row(D3D12_DRED_ALLOCATION_TYPE_COMMAND_QUEUE) row(D3D12_DRED_ALLOCATION_TYPE_COMMAND_ALLOCATOR) row(D3D12_DRED_ALLOCATION_TYPE_PIPELINE_STATE) \
    row(D3D12_DRED_ALLOCATION_TYPE_COMMAND_LIST) row(D3D12_DRED_ALLOCATION_TYPE_FENCE) row(D3D12_DRED_ALLOCATION_TYPE_DESCRIPTOR_HEAP) \
    row(D3D12_DRED_ALLOCATION_TYPE_HEAP) row(D3D12_DRED_ALLOCATION_TYPE_QUERY_HEAP) row(D3D12_DRED_ALLOCATION_TYPE_COMMAND_SIGNATURE) \
    row(D3D12_DRED_ALLOCATION_TYPE_PIPELINE_LIBRARY) row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_DECODER) row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_PROCESSOR) \
    row(D3D12_DRED_ALLOCATION_TYPE_RESOURCE) row(D3D12_DRED_ALLOCATION_TYPE_PASS) row(D3D12_DRED_ALLOCATION_TYPE_CRYPTOSESSION) \
    row(D3D12_DRED_ALLOCATION_TYPE_CRYPTOSESSIONPOLICY) row(D3D12_DRED_ALLOCATION_TYPE_PROTECTEDRESOURCESESSION) \
    row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_DECODER_HEAP) row(D3D12_DRED_ALLOCATION_TYPE_COMMAND_POOL) row(D3D12_DRED_ALLOCATION_TYPE_COMMAND_RECORDER) \
    row(D3D12_DRED_ALLOCATION_TYPE_STATE_OBJECT) row(D3D12_DRED_ALLOCATION_TYPE_METACOMMAND) row(D3D12_DRED_ALLOCATION_TYPE_SCHEDULINGGROUP) \
    row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_MOTION_ESTIMATOR) row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_MOTION_VECTOR_HEAP) \
    row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_EXTENSION_COMMAND) row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_ENCODER) \
    row(D3D12_DRED_ALLOCATION_TYPE_VIDEO_ENCODER_HEAP) row(D3D12_DRED_ALLOCATION_TYPE_INVALID) row(D3D12_DRED_DEVICE_STATE_UNKNOWN) \
    row(D3D12_DRED_DEVICE_STATE_HUNG) row(D3D12_DRED_DEVICE_STATE_FAULT) row(D3D12_DRED_DEVICE_STATE_PAGEFAULT) \
    row(D3D12_DRED_ENABLEMENT_SYSTEM_CONTROLLED) row(D3D12_DRED_ENABLEMENT_FORCED_OFF) row(D3D12_DRED_ENABLEMENT_FORCED_ON) row(D3D12_DRED_FLAG_NONE) \
    row(D3D12_DRED_FLAG_FORCE_ENABLE) row(D3D12_DRED_FLAG_DISABLE_AUTOBREADCRUMBS) row(D3D12_DRED_PAGE_FAULT_FLAGS_NONE) row(D3D12_DRED_VERSION_1_0) \
    row(D3D12_DRED_VERSION_1_1) row(D3D12_DRED_VERSION_1_2) row(D3D12_DRED_VERSION_1_3) row(D3D12_DRIVER_MATCHING_IDENTIFIER_COMPATIBLE_WITH_DEVICE) \
    row(D3D12_DRIVER_MATCHING_IDENTIFIER_UNSUPPORTED_TYPE) row(D3D12_DRIVER_MATCHING_IDENTIFIER_UNRECOGNIZED) \
    row(D3D12_DRIVER_MATCHING_IDENTIFIER_INCOMPATIBLE_VERSION) row(D3D12_DRIVER_MATCHING_IDENTIFIER_INCOMPATIBLE_TYPE) \
    row(D3D12_DSV_DIMENSION_UNKNOWN) row(D3D12_DSV_DIMENSION_TEXTURE1D) row(D3D12_DSV_DIMENSION_TEXTURE1DARRAY) row(D3D12_DSV_DIMENSION_TEXTURE2D) \
    row(D3D12_DSV_DIMENSION_TEXTURE2DARRAY) row(D3D12_DSV_DIMENSION_TEXTURE2DMS) row(D3D12_DSV_DIMENSION_TEXTURE2DMSARRAY) row(D3D12_DSV_FLAG_NONE) \
    row(D3D12_DSV_FLAG_READ_ONLY_DEPTH) row(D3D12_DSV_FLAG_READ_ONLY_STENCIL) row(D3D12_ELEMENTS_LAYOUT_ARRAY) \
    row(D3D12_ELEMENTS_LAYOUT_ARRAY_OF_POINTERS) row(D3D12_EXECUTE_INDIRECT_TIER_1_0) row(D3D12_EXECUTE_INDIRECT_TIER_1_1) row(D3D12_EXPORT_FLAG_NONE) \
    row(D3D12_FEATURE_D3D12_OPTIONS) row(D3D12_FEATURE_ARCHITECTURE) row(D3D12_FEATURE_FEATURE_LEVELS) row(D3D12_FEATURE_FORMAT_SUPPORT) \
    row(D3D12_FEATURE_MULTISAMPLE_QUALITY_LEVELS) row(D3D12_FEATURE_FORMAT_INFO) row(D3D12_FEATURE_GPU_VIRTUAL_ADDRESS_SUPPORT) \
    row(D3D12_FEATURE_SHADER_MODEL) row(D3D12_FEATURE_D3D12_OPTIONS1) row(D3D12_FEATURE_PROTECTED_RESOURCE_SESSION_SUPPORT) \
    row(D3D12_FEATURE_ROOT_SIGNATURE) row(D3D12_FEATURE_ARCHITECTURE1) row(D3D12_FEATURE_D3D12_OPTIONS2) row(D3D12_FEATURE_SHADER_CACHE) \
    row(D3D12_FEATURE_COMMAND_QUEUE_PRIORITY) row(D3D12_FEATURE_D3D12_OPTIONS3) row(D3D12_FEATURE_EXISTING_HEAPS) row(D3D12_FEATURE_D3D12_OPTIONS4) \
    row(D3D12_FEATURE_SERIALIZATION) row(D3D12_FEATURE_CROSS_NODE) row(D3D12_FEATURE_D3D12_OPTIONS5) row(D3D12_FEATURE_DISPLAYABLE) \
    row(D3D12_FEATURE_D3D12_OPTIONS6) row(D3D12_FEATURE_QUERY_META_COMMAND) row(D3D12_FEATURE_D3D12_OPTIONS7) \
    row(D3D12_FEATURE_PROTECTED_RESOURCE_SESSION_TYPE_COUNT) row(D3D12_FEATURE_PROTECTED_RESOURCE_SESSION_TYPES) row(D3D12_FEATURE_D3D12_OPTIONS8) \
    row(D3D12_FEATURE_D3D12_OPTIONS9) row(D3D12_FEATURE_D3D12_OPTIONS10) row(D3D12_FEATURE_D3D12_OPTIONS11) row(D3D12_FEATURE_D3D12_OPTIONS12) \
    row(D3D12_FEATURE_D3D12_OPTIONS13) row(D3D12_FEATURE_D3D12_OPTIONS14) row(D3D12_FEATURE_D3D12_OPTIONS15) row(D3D12_FEATURE_D3D12_OPTIONS16) \
    row(D3D12_FEATURE_D3D12_OPTIONS17) row(D3D12_FEATURE_D3D12_OPTIONS18) row(D3D12_FEATURE_D3D12_OPTIONS19) row(D3D12_FEATURE_D3D12_OPTIONS20) \
    row(D3D12_FEATURE_PREDICATION) row(D3D12_FEATURE_PLACED_RESOURCE_SUPPORT_INFO) row(D3D12_FEATURE_HARDWARE_COPY) row(D3D12_FEATURE_D3D12_OPTIONS21) \
    row(D3D12_FENCE_FLAG_NONE) row(D3D12_FENCE_FLAG_SHARED) row(D3D12_FENCE_FLAG_SHARED_CROSS_ADAPTER) row(D3D12_FENCE_FLAG_NON_MONITORED) \
    row(D3D12_FILL_MODE_WIREFRAME) row(D3D12_FILL_MODE_SOLID) row(D3D12_FILTER_MIN_MAG_MIP_POINT) row(D3D12_FILTER_MIN_MAG_POINT_MIP_LINEAR) \
    row(D3D12_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT) row(D3D12_FILTER_MIN_POINT_MAG_MIP_LINEAR) row(D3D12_FILTER_MIN_LINEAR_MAG_MIP_POINT) \
    row(D3D12_FILTER_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT) row(D3D12_FILTER_MIN_MAG_MIP_LINEAR) \
    row(D3D12_FILTER_MIN_MAG_ANISOTROPIC_MIP_POINT) row(D3D12_FILTER_ANISOTROPIC) row(D3D12_FILTER_COMPARISON_MIN_MAG_MIP_POINT) \
    row(D3D12_FILTER_COMPARISON_MIN_MAG_POINT_MIP_LINEAR) row(D3D12_FILTER_COMPARISON_MIN_POINT_MAG_LINEAR_MIP_POINT) \
    row(D3D12_FILTER_COMPARISON_MIN_POINT_MAG_MIP_LINEAR) row(D3D12_FILTER_COMPARISON_MIN_LINEAR_MAG_MIP_POINT) \
    row(D3D12_FILTER_COMPARISON_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D12_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT) \
    row(D3D12_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR) row(D3D12_FILTER_COMPARISON_MIN_MAG_ANISOTROPIC_MIP_POINT) \
    row(D3D12_FILTER_COMPARISON_ANISOTROPIC) row(D3D12_FILTER_MINIMUM_MIN_MAG_MIP_POINT) row(D3D12_FILTER_MINIMUM_MIN_MAG_POINT_MIP_LINEAR) \
    row(D3D12_FILTER_MINIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT) row(D3D12_FILTER_MINIMUM_MIN_POINT_MAG_MIP_LINEAR) \
    row(D3D12_FILTER_MINIMUM_MIN_LINEAR_MAG_MIP_POINT) row(D3D12_FILTER_MINIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR) \
    row(D3D12_FILTER_MINIMUM_MIN_MAG_LINEAR_MIP_POINT) row(D3D12_FILTER_MINIMUM_MIN_MAG_MIP_LINEAR) \
    row(D3D12_FILTER_MINIMUM_MIN_MAG_ANISOTROPIC_MIP_POINT) row(D3D12_FILTER_MINIMUM_ANISOTROPIC) row(D3D12_FILTER_MAXIMUM_MIN_MAG_MIP_POINT) \
    row(D3D12_FILTER_MAXIMUM_MIN_MAG_POINT_MIP_LINEAR) row(D3D12_FILTER_MAXIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT) \
    row(D3D12_FILTER_MAXIMUM_MIN_POINT_MAG_MIP_LINEAR) row(D3D12_FILTER_MAXIMUM_MIN_LINEAR_MAG_MIP_POINT) \
    row(D3D12_FILTER_MAXIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D12_FILTER_MAXIMUM_MIN_MAG_LINEAR_MIP_POINT) \
    row(D3D12_FILTER_MAXIMUM_MIN_MAG_MIP_LINEAR) row(D3D12_FILTER_MAXIMUM_MIN_MAG_ANISOTROPIC_MIP_POINT) row(D3D12_FILTER_MAXIMUM_ANISOTROPIC) \
    row(D3D12_FILTER_REDUCTION_TYPE_STANDARD) row(D3D12_FILTER_REDUCTION_TYPE_COMPARISON) row(D3D12_FILTER_REDUCTION_TYPE_MINIMUM) \
    row(D3D12_FILTER_REDUCTION_TYPE_MAXIMUM) row(D3D12_FILTER_TYPE_POINT) row(D3D12_FILTER_TYPE_LINEAR) row(D3D12_FORMAT_SUPPORT1_NONE) \
    row(D3D12_FORMAT_SUPPORT1_BUFFER) row(D3D12_FORMAT_SUPPORT1_IA_VERTEX_BUFFER) row(D3D12_FORMAT_SUPPORT1_IA_INDEX_BUFFER) \
    row(D3D12_FORMAT_SUPPORT1_SO_BUFFER) row(D3D12_FORMAT_SUPPORT1_TEXTURE1D) row(D3D12_FORMAT_SUPPORT1_TEXTURE2D) \
    row(D3D12_FORMAT_SUPPORT1_TEXTURE3D) row(D3D12_FORMAT_SUPPORT1_TEXTURECUBE) row(D3D12_FORMAT_SUPPORT1_SHADER_LOAD) \
    row(D3D12_FORMAT_SUPPORT1_SHADER_SAMPLE) row(D3D12_FORMAT_SUPPORT1_SHADER_SAMPLE_COMPARISON) row(D3D12_FORMAT_SUPPORT1_SHADER_SAMPLE_MONO_TEXT) \
    row(D3D12_FORMAT_SUPPORT1_MIP) row(D3D12_FORMAT_SUPPORT1_RENDER_TARGET) row(D3D12_FORMAT_SUPPORT1_BLENDABLE) \
    row(D3D12_FORMAT_SUPPORT1_DEPTH_STENCIL) row(D3D12_FORMAT_SUPPORT1_MULTISAMPLE_RESOLVE) row(D3D12_FORMAT_SUPPORT1_DISPLAY) \
    row(D3D12_FORMAT_SUPPORT1_CAST_WITHIN_BIT_LAYOUT) row(D3D12_FORMAT_SUPPORT1_MULTISAMPLE_RENDERTARGET) row(D3D12_FORMAT_SUPPORT1_MULTISAMPLE_LOAD) \
    row(D3D12_FORMAT_SUPPORT1_SHADER_GATHER) row(D3D12_FORMAT_SUPPORT1_BACK_BUFFER_CAST) row(D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW) \
    row(D3D12_FORMAT_SUPPORT1_SHADER_GATHER_COMPARISON) row(D3D12_FORMAT_SUPPORT1_DECODER_OUTPUT) row(D3D12_FORMAT_SUPPORT1_VIDEO_PROCESSOR_OUTPUT) \
    row(D3D12_FORMAT_SUPPORT1_VIDEO_PROCESSOR_INPUT) row(D3D12_FORMAT_SUPPORT1_VIDEO_ENCODER) row(D3D12_FORMAT_SUPPORT2_NONE) \
    row(D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_ADD) row(D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_BITWISE_OPS) \
    row(D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_COMPARE_STORE_OR_COMPARE_EXCHANGE) row(D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_EXCHANGE) \
    row(D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_SIGNED_MIN_OR_MAX) row(D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_UNSIGNED_MIN_OR_MAX) \
    row(D3D12_FORMAT_SUPPORT2_UAV_TYPED_LOAD) row(D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE) row(D3D12_FORMAT_SUPPORT2_OUTPUT_MERGER_LOGIC_OP) \
    row(D3D12_FORMAT_SUPPORT2_TILED) row(D3D12_FORMAT_SUPPORT2_MULTIPLANE_OVERLAY) row(D3D12_FORMAT_SUPPORT2_SAMPLER_FEEDBACK) \
    row(D3D12_GPU_BASED_VALIDATION_FLAGS_NONE) row(D3D12_GPU_BASED_VALIDATION_FLAGS_DISABLE_STATE_TRACKING) \
    row(D3D12_GPU_BASED_VALIDATION_PIPELINE_STATE_CREATE_FLAG_NONE) \
    row(D3D12_GPU_BASED_VALIDATION_PIPELINE_STATE_CREATE_FLAG_FRONT_LOAD_CREATE_TRACKING_ONLY_SHADERS) \
    row(D3D12_GPU_BASED_VALIDATION_PIPELINE_STATE_CREATE_FLAG_FRONT_LOAD_CREATE_UNGUARDED_VALIDATION_SHADERS) \
    row(D3D12_GPU_BASED_VALIDATION_PIPELINE_STATE_CREATE_FLAG_FRONT_LOAD_CREATE_GUARDED_VALIDATION_SHADERS) \
    row(D3D12_GPU_BASED_VALIDATION_PIPELINE_STATE_CREATE_FLAGS_VALID_MASK) row(D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE_NONE) \
    row(D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE_STATE_TRACKING_ONLY) row(D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE_UNGUARDED_VALIDATION) \
    row(D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE_GUARDED_VALIDATION) row(NUM_D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODES) \
    row(D3D12_GRAPHICS_STATE_NONE) row(D3D12_GRAPHICS_STATE_IA_VERTEX_BUFFERS) row(D3D12_GRAPHICS_STATE_IA_INDEX_BUFFER) \
    row(D3D12_GRAPHICS_STATE_IA_PRIMITIVE_TOPOLOGY) row(D3D12_GRAPHICS_STATE_DESCRIPTOR_HEAP) row(D3D12_GRAPHICS_STATE_GRAPHICS_ROOT_SIGNATURE) \
    row(D3D12_GRAPHICS_STATE_COMPUTE_ROOT_SIGNATURE) row(D3D12_GRAPHICS_STATE_RS_VIEWPORTS) row(D3D12_GRAPHICS_STATE_RS_SCISSOR_RECTS) \
    row(D3D12_GRAPHICS_STATE_PREDICATION) row(D3D12_GRAPHICS_STATE_OM_RENDER_TARGETS) row(D3D12_GRAPHICS_STATE_OM_STENCIL_REF) \
    row(D3D12_GRAPHICS_STATE_OM_BLEND_FACTOR) row(D3D12_GRAPHICS_STATE_PIPELINE_STATE) row(D3D12_GRAPHICS_STATE_SO_TARGETS) \
    row(D3D12_GRAPHICS_STATE_OM_DEPTH_BOUNDS) row(D3D12_GRAPHICS_STATE_SAMPLE_POSITIONS) row(D3D12_GRAPHICS_STATE_VIEW_INSTANCE_MASK) \
    row(D3D12_HEAP_FLAG_NONE) row(D3D12_HEAP_FLAG_SHARED) row(D3D12_HEAP_FLAG_DENY_BUFFERS) row(D3D12_HEAP_FLAG_ALLOW_DISPLAY) \
    row(D3D12_HEAP_FLAG_SHARED_CROSS_ADAPTER) row(D3D12_HEAP_FLAG_DENY_RT_DS_TEXTURES) row(D3D12_HEAP_FLAG_DENY_NON_RT_DS_TEXTURES) \
    row(D3D12_HEAP_FLAG_HARDWARE_PROTECTED) row(D3D12_HEAP_FLAG_ALLOW_WRITE_WATCH) row(D3D12_HEAP_FLAG_ALLOW_SHADER_ATOMICS) \
    row(D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT) row(D3D12_HEAP_FLAG_CREATE_NOT_ZEROED) row(D3D12_HEAP_FLAG_TOOLS_USE_MANUAL_WRITE_TRACKING) \
    row(D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES) row(D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS) row(D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES) \
    row(D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES) row(D3D12_HEAP_SERIALIZATION_TIER_0) row(D3D12_HEAP_SERIALIZATION_TIER_10) \
    row(D3D12_HEAP_TYPE_DEFAULT) row(D3D12_HEAP_TYPE_UPLOAD) row(D3D12_HEAP_TYPE_READBACK) row(D3D12_HEAP_TYPE_CUSTOM) row(D3D12_HEAP_TYPE_GPU_UPLOAD) \
    row(D3D12_HIT_GROUP_TYPE_TRIANGLES) row(D3D12_HIT_GROUP_TYPE_PROCEDURAL_PRIMITIVE) row(D3D12_HIT_KIND_TRIANGLE_FRONT_FACE) \
    row(D3D12_HIT_KIND_TRIANGLE_BACK_FACE) row(D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_DISABLED) row(D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0xFFFF) \
    row(D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0xFFFFFFFF) row(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW) row(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED) \
    row(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH) row(D3D12_INDIRECT_ARGUMENT_TYPE_VERTEX_BUFFER_VIEW) \
    row(D3D12_INDIRECT_ARGUMENT_TYPE_INDEX_BUFFER_VIEW) row(D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT) \
    row(D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT_BUFFER_VIEW) row(D3D12_INDIRECT_ARGUMENT_TYPE_SHADER_RESOURCE_VIEW) \
    row(D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW) row(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_RAYS) \
    row(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH_MESH) row(D3D12_INDIRECT_ARGUMENT_TYPE_INCREMENTING_CONSTANT) \
    row(D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA) row(D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA) row(D3D12_LIFETIME_STATE_IN_USE) \
    row(D3D12_LIFETIME_STATE_NOT_IN_USE) row(D3D12_LINE_RASTERIZATION_MODE_ALIASED) row(D3D12_LINE_RASTERIZATION_MODE_ALPHA_ANTIALIASED) \
    row(D3D12_LINE_RASTERIZATION_MODE_QUADRILATERAL_WIDE) row(D3D12_LINE_RASTERIZATION_MODE_QUADRILATERAL_NARROW) row(D3D12_LOGIC_OP_CLEAR) \
    row(D3D12_LOGIC_OP_SET) row(D3D12_LOGIC_OP_COPY) row(D3D12_LOGIC_OP_COPY_INVERTED) row(D3D12_LOGIC_OP_NOOP) row(D3D12_LOGIC_OP_INVERT) \
    row(D3D12_LOGIC_OP_AND) row(D3D12_LOGIC_OP_NAND) row(D3D12_LOGIC_OP_OR) row(D3D12_LOGIC_OP_NOR) row(D3D12_LOGIC_OP_XOR) row(D3D12_LOGIC_OP_EQUIV) \
    row(D3D12_LOGIC_OP_AND_REVERSE) row(D3D12_LOGIC_OP_AND_INVERTED) row(D3D12_LOGIC_OP_OR_REVERSE) row(D3D12_LOGIC_OP_OR_INVERTED) \
    row(D3D12_MEASUREMENTS_ACTION_KEEP_ALL) row(D3D12_MEASUREMENTS_ACTION_COMMIT_RESULTS) row(D3D12_MEASUREMENTS_ACTION_COMMIT_RESULTS_HIGH_PRIORITY) \
    row(D3D12_MEASUREMENTS_ACTION_DISCARD_PREVIOUS) row(D3D12_MEMORY_POOL_UNKNOWN) row(D3D12_MEMORY_POOL_L0) row(D3D12_MEMORY_POOL_L1) \
    row(D3D12_MESH_SHADER_TIER_NOT_SUPPORTED) row(D3D12_MESH_SHADER_TIER_1) row(D3D12_MESSAGE_CALLBACK_FLAG_NONE) \
    row(D3D12_MESSAGE_CALLBACK_IGNORE_FILTERS) row(D3D12_MESSAGE_CATEGORY_APPLICATION_DEFINED) row(D3D12_MESSAGE_CATEGORY_MISCELLANEOUS) \
    row(D3D12_MESSAGE_CATEGORY_INITIALIZATION) row(D3D12_MESSAGE_CATEGORY_CLEANUP) row(D3D12_MESSAGE_CATEGORY_COMPILATION) \
    row(D3D12_MESSAGE_CATEGORY_STATE_CREATION) row(D3D12_MESSAGE_CATEGORY_STATE_SETTING) row(D3D12_MESSAGE_CATEGORY_STATE_GETTING) \
    row(D3D12_MESSAGE_CATEGORY_RESOURCE_MANIPULATION) row(D3D12_MESSAGE_CATEGORY_EXECUTION) row(D3D12_MESSAGE_CATEGORY_SHADER) \
    row(D3D12_MESSAGE_ID_UNKNOWN) row(D3D12_MESSAGE_ID_STRING_FROM_APPLICATION) row(D3D12_MESSAGE_ID_CORRUPTED_THIS) \
    row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER1) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER2) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER3) \
    row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER4) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER5) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER6) \
    row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER7) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER8) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER9) \
    row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER10) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER11) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER12) \
    row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER13) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER14) row(D3D12_MESSAGE_ID_CORRUPTED_PARAMETER15) \
    row(D3D12_MESSAGE_ID_CORRUPTED_MULTITHREADING) row(D3D12_MESSAGE_ID_MESSAGE_REPORTING_OUTOFMEMORY) row(D3D12_MESSAGE_ID_GETPRIVATEDATA_MOREDATA) \
    row(D3D12_MESSAGE_ID_SETPRIVATEDATA_INVALIDFREEDATA) row(D3D12_MESSAGE_ID_SETPRIVATEDATA_CHANGINGPARAMS) \
    row(D3D12_MESSAGE_ID_SETPRIVATEDATA_OUTOFMEMORY) row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_UNRECOGNIZEDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDDESC) row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDVIDEOPLANESLICE) row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDPLANESLICE) \
    row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDDIMENSIONS) row(D3D12_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDRESOURCE) \
    row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_UNRECOGNIZEDFORMAT) row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_UNSUPPORTEDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDDESC) row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDVIDEOPLANESLICE) row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDPLANESLICE) \
    row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDDIMENSIONS) row(D3D12_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDRESOURCE) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_UNRECOGNIZEDFORMAT) row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDDESC) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDFORMAT) row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDDIMENSIONS) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDRESOURCE) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_TOOMANYELEMENTS) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INCOMPATIBLEFORMAT) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDSLOT) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDINPUTSLOTCLASS) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_STEPRATESLOTCLASSMISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDSLOTCLASSCHANGE) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDSTEPRATECHANGE) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDALIGNMENT) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_DUPLICATESEMANTIC) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_UNPARSEABLEINPUTSIGNATURE) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_NULLSEMANTIC) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_MISSINGELEMENT) row(D3D12_MESSAGE_ID_CREATEVERTEXSHADER_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEVERTEXSHADER_INVALIDSHADERBYTECODE) row(D3D12_MESSAGE_ID_CREATEVERTEXSHADER_INVALIDSHADERTYPE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADER_OUTOFMEMORY) row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADER_INVALIDSHADERBYTECODE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADER_INVALIDSHADERTYPE) row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSHADERBYTECODE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSHADERTYPE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDNUMENTRIES) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_OUTPUTSTREAMSTRIDEUNUSED) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_OUTPUTSLOT0EXPECTED) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDOUTPUTSLOT) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_ONLYONEELEMENTPERSLOT) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDCOMPONENTCOUNT) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSTARTCOMPONENTANDCOMPONENTCOUNT) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDGAPDEFINITION) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_REPEATEDOUTPUT) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDOUTPUTSTREAMSTRIDE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_MISSINGSEMANTIC) row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_MASKMISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_CANTHAVEONLYGAPS) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_DECLTOOCOMPLEX) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_MISSINGOUTPUTSIGNATURE) row(D3D12_MESSAGE_ID_CREATEPIXELSHADER_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEPIXELSHADER_INVALIDSHADERBYTECODE) row(D3D12_MESSAGE_ID_CREATEPIXELSHADER_INVALIDSHADERTYPE) \
    row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDFILLMODE) row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDCULLMODE) \
    row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDDEPTHBIASCLAMP) row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDSLOPESCALEDDEPTHBIAS) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDDEPTHWRITEMASK) row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDDEPTHFUNC) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILFAILOP) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILZFAILOP) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILPASSOP) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILFUNC) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILFAILOP) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILZFAILOP) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILPASSOP) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILFUNC) row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDSRCBLEND) \
    row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDDESTBLEND) row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDBLENDOP) \
    row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDSRCBLENDALPHA) row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDDESTBLENDALPHA) \
    row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDBLENDOPALPHA) row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDRENDERTARGETWRITEMASK) \
    row(D3D12_MESSAGE_ID_GET_PROGRAM_IDENTIFIER_ERROR) row(D3D12_MESSAGE_ID_GET_WORK_GRAPH_PROPERTIES_ERROR) row(D3D12_MESSAGE_ID_SET_PROGRAM_ERROR) \
    row(D3D12_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_INVALID) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_ROOT_SIGNATURE_NOT_SET) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_ROOT_SIGNATURE_MISMATCH) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_VERTEX_BUFFER_NOT_SET) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_VERTEX_BUFFER_STRIDE_TOO_SMALL) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_VERTEX_BUFFER_TOO_SMALL) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INDEX_BUFFER_NOT_SET) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INDEX_BUFFER_FORMAT_INVALID) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INDEX_BUFFER_TOO_SMALL) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INVALID_PRIMITIVETOPOLOGY) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_VERTEX_STRIDE_UNALIGNED) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INDEX_OFFSET_UNALIGNED) \
    row(D3D12_MESSAGE_ID_DEVICE_REMOVAL_PROCESS_AT_FAULT) row(D3D12_MESSAGE_ID_DEVICE_REMOVAL_PROCESS_POSSIBLY_AT_FAULT) \
    row(D3D12_MESSAGE_ID_DEVICE_REMOVAL_PROCESS_NOT_AT_FAULT) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_TRAILING_DIGIT_IN_SEMANTIC) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_TRAILING_DIGIT_IN_SEMANTIC) row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_TYPE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_EMPTY_LAYOUT) row(D3D12_MESSAGE_ID_LIVE_OBJECT_SUMMARY) row(D3D12_MESSAGE_ID_LIVE_DEVICE) \
    row(D3D12_MESSAGE_ID_LIVE_SWAPCHAIN) row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDFLAGS) \
    row(D3D12_MESSAGE_ID_CREATEVERTEXSHADER_INVALIDCLASSLINKAGE) row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADER_INVALIDCLASSLINKAGE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSTREAMTORASTERIZER) row(D3D12_MESSAGE_ID_CREATEPIXELSHADER_INVALIDCLASSLINKAGE) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSTREAM) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UNEXPECTEDENTRIES) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UNEXPECTEDSTRIDES) \
    row(D3D12_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDNUMSTRIDES) row(D3D12_MESSAGE_ID_CREATEHULLSHADER_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEHULLSHADER_INVALIDSHADERBYTECODE) row(D3D12_MESSAGE_ID_CREATEHULLSHADER_INVALIDSHADERTYPE) \
    row(D3D12_MESSAGE_ID_CREATEHULLSHADER_INVALIDCLASSLINKAGE) row(D3D12_MESSAGE_ID_CREATEDOMAINSHADER_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDSHADERBYTECODE) row(D3D12_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDSHADERTYPE) \
    row(D3D12_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDCLASSLINKAGE) row(D3D12_MESSAGE_ID_RESOURCE_UNMAP_NOTMAPPED) \
    row(D3D12_MESSAGE_ID_DEVICE_CHECKFEATURESUPPORT_MISMATCHED_DATA_SIZE) row(D3D12_MESSAGE_ID_CREATECOMPUTESHADER_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATECOMPUTESHADER_INVALIDSHADERBYTECODE) row(D3D12_MESSAGE_ID_CREATECOMPUTESHADER_INVALIDCLASSLINKAGE) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEHULLSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_DOUBLEFLOATOPSNOTSUPPORTED) row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDRESOURCE) \
    row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDDESC) row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDVIDEOPLANESLICE) row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDPLANESLICE) \
    row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDDIMENSIONS) row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_UNRECOGNIZEDFORMAT) \
    row(D3D12_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDFLAGS) row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDFORCEDSAMPLECOUNT) \
    row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_INVALIDLOGICOPS) row(D3D12_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEHULLSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_DOUBLEEXTENSIONSNOTSUPPORTED) row(D3D12_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_UAVSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEHULLSHADER_UAVSNOTSUPPORTED) row(D3D12_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_UAVSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_UAVSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UAVSNOTSUPPORTED) row(D3D12_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_UAVSNOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_UAVSNOTSUPPORTED) row(D3D12_MESSAGE_ID_DEVICE_CLEARVIEW_INVALIDSOURCERECT) \
    row(D3D12_MESSAGE_ID_DEVICE_CLEARVIEW_EMPTYRECT) row(D3D12_MESSAGE_ID_UPDATETILEMAPPINGS_INVALID_PARAMETER) \
    row(D3D12_MESSAGE_ID_COPYTILEMAPPINGS_INVALID_PARAMETER) row(D3D12_MESSAGE_ID_CREATEDEVICE_INVALIDARGS) row(D3D12_MESSAGE_ID_CREATEDEVICE_WARNING) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_TYPE) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_NULL_POINTER) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_SUBRESOURCE) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_RESERVED_BITS) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_MISSING_BIND_FLAGS) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_MISMATCHING_MISC_FLAGS) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_MATCHING_STATES) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_COMBINATION) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_BEFORE_AFTER_MISMATCH) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_RESOURCE) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_SAMPLE_COUNT) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_FLAGS) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_COMBINED_FLAGS) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_FLAGS_FOR_FORMAT) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_SPLIT_BARRIER) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_UNMATCHED_END) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_UNMATCHED_BEGIN) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_FLAG) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_COMMAND_LIST_TYPE) row(D3D12_MESSAGE_ID_INVALID_SUBRESOURCE_STATE) \
    row(D3D12_MESSAGE_ID_COMMAND_ALLOCATOR_CONTENTION) row(D3D12_MESSAGE_ID_COMMAND_ALLOCATOR_RESET) \
    row(D3D12_MESSAGE_ID_COMMAND_ALLOCATOR_RESET_BUNDLE) row(D3D12_MESSAGE_ID_COMMAND_ALLOCATOR_CANNOT_RESET) row(D3D12_MESSAGE_ID_COMMAND_LIST_OPEN) \
    row(D3D12_MESSAGE_ID_INVALID_BUNDLE_API) row(D3D12_MESSAGE_ID_COMMAND_LIST_CLOSED) row(D3D12_MESSAGE_ID_WRONG_COMMAND_ALLOCATOR_TYPE) \
    row(D3D12_MESSAGE_ID_COMMAND_ALLOCATOR_SYNC) row(D3D12_MESSAGE_ID_COMMAND_LIST_SYNC) row(D3D12_MESSAGE_ID_SET_DESCRIPTOR_HEAP_INVALID) \
    row(D3D12_MESSAGE_ID_CREATE_COMMANDQUEUE) row(D3D12_MESSAGE_ID_CREATE_COMMANDALLOCATOR) row(D3D12_MESSAGE_ID_CREATE_PIPELINESTATE) \
    row(D3D12_MESSAGE_ID_CREATE_COMMANDLIST12) row(D3D12_MESSAGE_ID_CREATE_RESOURCE) row(D3D12_MESSAGE_ID_CREATE_DESCRIPTORHEAP) \
    row(D3D12_MESSAGE_ID_CREATE_ROOTSIGNATURE) row(D3D12_MESSAGE_ID_CREATE_LIBRARY) row(D3D12_MESSAGE_ID_CREATE_HEAP) \
    row(D3D12_MESSAGE_ID_CREATE_MONITOREDFENCE) row(D3D12_MESSAGE_ID_CREATE_QUERYHEAP) row(D3D12_MESSAGE_ID_CREATE_COMMANDSIGNATURE) \
    row(D3D12_MESSAGE_ID_LIVE_COMMANDQUEUE) row(D3D12_MESSAGE_ID_LIVE_COMMANDALLOCATOR) row(D3D12_MESSAGE_ID_LIVE_PIPELINESTATE) \
    row(D3D12_MESSAGE_ID_LIVE_COMMANDLIST12) row(D3D12_MESSAGE_ID_LIVE_RESOURCE) row(D3D12_MESSAGE_ID_LIVE_DESCRIPTORHEAP) \
    row(D3D12_MESSAGE_ID_LIVE_ROOTSIGNATURE) row(D3D12_MESSAGE_ID_LIVE_LIBRARY) row(D3D12_MESSAGE_ID_LIVE_HEAP) \
    row(D3D12_MESSAGE_ID_LIVE_MONITOREDFENCE) row(D3D12_MESSAGE_ID_LIVE_QUERYHEAP) row(D3D12_MESSAGE_ID_LIVE_COMMANDSIGNATURE) \
    row(D3D12_MESSAGE_ID_DESTROY_COMMANDQUEUE) row(D3D12_MESSAGE_ID_DESTROY_COMMANDALLOCATOR) row(D3D12_MESSAGE_ID_DESTROY_PIPELINESTATE) \
    row(D3D12_MESSAGE_ID_DESTROY_COMMANDLIST12) row(D3D12_MESSAGE_ID_DESTROY_RESOURCE) row(D3D12_MESSAGE_ID_DESTROY_DESCRIPTORHEAP) \
    row(D3D12_MESSAGE_ID_DESTROY_ROOTSIGNATURE) row(D3D12_MESSAGE_ID_DESTROY_LIBRARY) row(D3D12_MESSAGE_ID_DESTROY_HEAP) \
    row(D3D12_MESSAGE_ID_DESTROY_MONITOREDFENCE) row(D3D12_MESSAGE_ID_DESTROY_QUERYHEAP) row(D3D12_MESSAGE_ID_DESTROY_COMMANDSIGNATURE) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDDIMENSIONS) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDMISCFLAGS) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDARG_RETURN) row(D3D12_MESSAGE_ID_CREATERESOURCE_OUTOFMEMORY_RETURN) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDDESC) row(D3D12_MESSAGE_ID_POSSIBLY_INVALID_SUBRESOURCE_STATE) \
    row(D3D12_MESSAGE_ID_INVALID_USE_OF_NON_RESIDENT_RESOURCE) row(D3D12_MESSAGE_ID_POSSIBLE_INVALID_USE_OF_NON_RESIDENT_RESOURCE) \
    row(D3D12_MESSAGE_ID_BUNDLE_PIPELINE_STATE_MISMATCH) row(D3D12_MESSAGE_ID_PRIMITIVE_TOPOLOGY_MISMATCH_PIPELINE_STATE) \
    row(D3D12_MESSAGE_ID_RENDER_TARGET_FORMAT_MISMATCH_PIPELINE_STATE) row(D3D12_MESSAGE_ID_RENDER_TARGET_SAMPLE_DESC_MISMATCH_PIPELINE_STATE) \
    row(D3D12_MESSAGE_ID_DEPTH_STENCIL_FORMAT_MISMATCH_PIPELINE_STATE) row(D3D12_MESSAGE_ID_DEPTH_STENCIL_SAMPLE_DESC_MISMATCH_PIPELINE_STATE) \
    row(D3D12_MESSAGE_ID_CREATESHADER_INVALIDBYTECODE) row(D3D12_MESSAGE_ID_CREATEHEAP_NULLDESC) row(D3D12_MESSAGE_ID_CREATEHEAP_INVALIDSIZE) \
    row(D3D12_MESSAGE_ID_CREATEHEAP_UNRECOGNIZEDHEAPTYPE) row(D3D12_MESSAGE_ID_CREATEHEAP_UNRECOGNIZEDCPUPAGEPROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATEHEAP_UNRECOGNIZEDMEMORYPOOL) row(D3D12_MESSAGE_ID_CREATEHEAP_INVALIDPROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATEHEAP_INVALIDALIGNMENT) row(D3D12_MESSAGE_ID_CREATEHEAP_UNRECOGNIZEDMISCFLAGS) \
    row(D3D12_MESSAGE_ID_CREATEHEAP_INVALIDMISCFLAGS) row(D3D12_MESSAGE_ID_CREATEHEAP_INVALIDARG_RETURN) \
    row(D3D12_MESSAGE_ID_CREATEHEAP_OUTOFMEMORY_RETURN) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_NULLHEAPPROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_UNRECOGNIZEDHEAPTYPE) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_UNRECOGNIZEDCPUPAGEPROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_UNRECOGNIZEDMEMORYPOOL) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_INVALIDHEAPPROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_UNRECOGNIZEDHEAPMISCFLAGS) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_INVALIDHEAPMISCFLAGS) \
    row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_INVALIDARG_RETURN) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_OUTOFMEMORY_RETURN) \
    row(D3D12_MESSAGE_ID_GETCUSTOMHEAPPROPERTIES_UNRECOGNIZEDHEAPTYPE) row(D3D12_MESSAGE_ID_GETCUSTOMHEAPPROPERTIES_INVALIDHEAPTYPE) \
    row(D3D12_MESSAGE_ID_CREATE_DESCRIPTOR_HEAP_INVALID_DESC) row(D3D12_MESSAGE_ID_INVALID_DESCRIPTOR_HANDLE) \
    row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALID_CONSERVATIVERASTERMODE) row(D3D12_MESSAGE_ID_CREATE_CONSTANT_BUFFER_VIEW_INVALID_RESOURCE) \
    row(D3D12_MESSAGE_ID_CREATE_CONSTANT_BUFFER_VIEW_INVALID_DESC) row(D3D12_MESSAGE_ID_CREATE_UNORDEREDACCESS_VIEW_INVALID_COUNTER_USAGE) \
    row(D3D12_MESSAGE_ID_COPY_DESCRIPTORS_INVALID_RANGES) row(D3D12_MESSAGE_ID_COPY_DESCRIPTORS_WRITE_ONLY_DESCRIPTOR) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_RTV_FORMAT_NOT_UNKNOWN) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_RENDER_TARGET_COUNT) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_VERTEX_SHADER_NOT_SET) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INPUTLAYOUT_NOT_SET) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_HS_DS_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_REGISTERINDEX) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_COMPONENTTYPE) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_REGISTERMASK) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_SYSTEMVALUE) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_NEVERWRITTEN_ALWAYSREADS) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_MINPRECISION) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_LINKAGE_SEMANTICNAME_NOT_FOUND) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_HS_XOR_DS_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_HULL_SHADER_INPUT_TOPOLOGY_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_HS_DS_CONTROL_POINT_COUNT_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_HS_DS_TESSELLATOR_DOMAIN_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_USE_OF_CENTER_MULTISAMPLE_PATTERN) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_USE_OF_FORCED_SAMPLE_COUNT) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_PRIMITIVETOPOLOGY) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_SYSTEMVALUE) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_OM_DUAL_SOURCE_BLENDING_CAN_ONLY_HAVE_RENDER_TARGET_0) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_OM_RENDER_TARGET_DOES_NOT_SUPPORT_BLENDING) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_PS_OUTPUT_TYPE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_OM_RENDER_TARGET_DOES_NOT_SUPPORT_LOGIC_OPS) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_RENDERTARGETVIEW_NOT_SET) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_DEPTHSTENCILVIEW_NOT_SET) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_GS_INPUT_PRIMITIVE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_POSITION_NOT_PRESENT) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_MISSING_ROOT_SIGNATURE_FLAGS) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_INDEX_BUFFER_PROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INVALID_SAMPLE_DESC) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_HS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_DS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_VS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_GS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_PS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_MISSING_ROOT_SIGNATURE) row(D3D12_MESSAGE_ID_EXECUTE_BUNDLE_OPEN_BUNDLE) \
    row(D3D12_MESSAGE_ID_EXECUTE_BUNDLE_DESCRIPTOR_HEAP_MISMATCH) row(D3D12_MESSAGE_ID_EXECUTE_BUNDLE_TYPE) \
    row(D3D12_MESSAGE_ID_DRAW_EMPTY_SCISSOR_RECTANGLE) row(D3D12_MESSAGE_ID_CREATE_ROOT_SIGNATURE_BLOB_NOT_FOUND) \
    row(D3D12_MESSAGE_ID_CREATE_ROOT_SIGNATURE_DESERIALIZE_FAILED) row(D3D12_MESSAGE_ID_CREATE_ROOT_SIGNATURE_INVALID_CONFIGURATION) \
    row(D3D12_MESSAGE_ID_CREATE_ROOT_SIGNATURE_NOT_SUPPORTED_ON_DEVICE) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_NULLRESOURCEPROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_NULLHEAP) row(D3D12_MESSAGE_ID_GETRESOURCEALLOCATIONINFO_INVALIDRDESCS) \
    row(D3D12_MESSAGE_ID_MAKERESIDENT_NULLOBJECTARRAY) row(D3D12_MESSAGE_ID_EVICT_NULLOBJECTARRAY) row(D3D12_MESSAGE_ID_SET_DESCRIPTOR_TABLE_INVALID) \
    row(D3D12_MESSAGE_ID_SET_ROOT_CONSTANT_INVALID) row(D3D12_MESSAGE_ID_SET_ROOT_CONSTANT_BUFFER_VIEW_INVALID) \
    row(D3D12_MESSAGE_ID_SET_ROOT_SHADER_RESOURCE_VIEW_INVALID) row(D3D12_MESSAGE_ID_SET_ROOT_UNORDERED_ACCESS_VIEW_INVALID) \
    row(D3D12_MESSAGE_ID_SET_VERTEX_BUFFERS_INVALID_DESC) row(D3D12_MESSAGE_ID_SET_INDEX_BUFFER_INVALID_DESC) \
    row(D3D12_MESSAGE_ID_SET_STREAM_OUTPUT_BUFFERS_INVALID_DESC) row(D3D12_MESSAGE_ID_CREATERESOURCE_UNRECOGNIZEDDIMENSIONALITY) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_UNRECOGNIZEDLAYOUT) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDDIMENSIONALITY) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDALIGNMENT) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDMIPLEVELS) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDSAMPLEDESC) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDLAYOUT) \
    row(D3D12_MESSAGE_ID_SET_INDEX_BUFFER_INVALID) row(D3D12_MESSAGE_ID_SET_VERTEX_BUFFERS_INVALID) \
    row(D3D12_MESSAGE_ID_SET_STREAM_OUTPUT_BUFFERS_INVALID) row(D3D12_MESSAGE_ID_SET_RENDER_TARGETS_INVALID) \
    row(D3D12_MESSAGE_ID_CREATEQUERY_HEAP_INVALID_PARAMETERS) row(D3D12_MESSAGE_ID_BEGIN_END_QUERY_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_CLOSE_COMMAND_LIST_OPEN_QUERY) row(D3D12_MESSAGE_ID_RESOLVE_QUERY_DATA_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_SET_PREDICATION_INVALID_PARAMETERS) row(D3D12_MESSAGE_ID_TIMESTAMPS_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_UNRECOGNIZEDFORMAT) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDFORMAT) \
    row(D3D12_MESSAGE_ID_GETCOPYABLEFOOTPRINTS_INVALIDSUBRESOURCERANGE) row(D3D12_MESSAGE_ID_GETCOPYABLEFOOTPRINTS_INVALIDBASEOFFSET) \
    row(D3D12_MESSAGE_ID_GETCOPYABLELAYOUT_INVALIDSUBRESOURCERANGE) row(D3D12_MESSAGE_ID_GETCOPYABLELAYOUT_INVALIDBASEOFFSET) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_INVALID_HEAP) row(D3D12_MESSAGE_ID_CREATE_SAMPLER_INVALID) \
    row(D3D12_MESSAGE_ID_CREATECOMMANDSIGNATURE_INVALID) row(D3D12_MESSAGE_ID_EXECUTE_INDIRECT_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_GETGPUVIRTUALADDRESS_INVALID_RESOURCE_DIMENSION) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDCLEARVALUE) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_UNRECOGNIZEDCLEARVALUEFORMAT) row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDCLEARVALUEFORMAT) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_CLEARVALUEDENORMFLUSH) row(D3D12_MESSAGE_ID_CLEARRENDERTARGETVIEW_MISMATCHINGCLEARVALUE) \
    row(D3D12_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_MISMATCHINGCLEARVALUE) row(D3D12_MESSAGE_ID_MAP_INVALIDHEAP) row(D3D12_MESSAGE_ID_UNMAP_INVALIDHEAP) \
    row(D3D12_MESSAGE_ID_MAP_INVALIDRESOURCE) row(D3D12_MESSAGE_ID_UNMAP_INVALIDRESOURCE) row(D3D12_MESSAGE_ID_MAP_INVALIDSUBRESOURCE) \
    row(D3D12_MESSAGE_ID_UNMAP_INVALIDSUBRESOURCE) row(D3D12_MESSAGE_ID_MAP_INVALIDRANGE) row(D3D12_MESSAGE_ID_UNMAP_INVALIDRANGE) \
    row(D3D12_MESSAGE_ID_MAP_INVALIDDATAPOINTER) row(D3D12_MESSAGE_ID_MAP_INVALIDARG_RETURN) row(D3D12_MESSAGE_ID_MAP_OUTOFMEMORY_RETURN) \
    row(D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_BUNDLENOTSUPPORTED) row(D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_COMMANDLISTMISMATCH) \
    row(D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_OPENCOMMANDLIST) row(D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_FAILEDCOMMANDLIST) \
    row(D3D12_MESSAGE_ID_COPYBUFFERREGION_NULLDST) row(D3D12_MESSAGE_ID_COPYBUFFERREGION_INVALIDDSTRESOURCEDIMENSION) \
    row(D3D12_MESSAGE_ID_COPYBUFFERREGION_DSTRANGEOUTOFBOUNDS) row(D3D12_MESSAGE_ID_COPYBUFFERREGION_NULLSRC) \
    row(D3D12_MESSAGE_ID_COPYBUFFERREGION_INVALIDSRCRESOURCEDIMENSION) row(D3D12_MESSAGE_ID_COPYBUFFERREGION_SRCRANGEOUTOFBOUNDS) \
    row(D3D12_MESSAGE_ID_COPYBUFFERREGION_INVALIDCOPYFLAGS) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_NULLDST) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_UNRECOGNIZEDDSTTYPE) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTRESOURCEDIMENSION) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTRESOURCE) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTSUBRESOURCE) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTOFFSET) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_UNRECOGNIZEDDSTFORMAT) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTFORMAT) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTDIMENSIONS) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTROWPITCH) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTPLACEMENT) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTDSPLACEDFOOTPRINTFORMAT) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_DSTREGIONOUTOFBOUNDS) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_NULLSRC) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_UNRECOGNIZEDSRCTYPE) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCRESOURCEDIMENSION) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCRESOURCE) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCSUBRESOURCE) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCOFFSET) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_UNRECOGNIZEDSRCFORMAT) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCFORMAT) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCDIMENSIONS) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCROWPITCH) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCPLACEMENT) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCDSPLACEDFOOTPRINTFORMAT) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_SRCREGIONOUTOFBOUNDS) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDDSTCOORDINATES) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDSRCBOX) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_FORMATMISMATCH) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_EMPTYBOX) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_INVALIDCOPYFLAGS) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_INVALID_SUBRESOURCE_INDEX) row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_INVALID_FORMAT) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_RESOURCE_MISMATCH) row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_INVALID_SAMPLE_COUNT) \
    row(D3D12_MESSAGE_ID_CREATECOMPUTEPIPELINESTATE_INVALID_SHADER) row(D3D12_MESSAGE_ID_CREATECOMPUTEPIPELINESTATE_CS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATECOMPUTEPIPELINESTATE_MISSING_ROOT_SIGNATURE) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_INVALIDCACHEDBLOB) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_CACHEDBLOBADAPTERMISMATCH) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_CACHEDBLOBDRIVERVERSIONMISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_CACHEDBLOBDESCMISMATCH) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_CACHEDBLOBIGNORED) \
    row(D3D12_MESSAGE_ID_WRITETOSUBRESOURCE_INVALIDHEAP) row(D3D12_MESSAGE_ID_WRITETOSUBRESOURCE_INVALIDRESOURCE) \
    row(D3D12_MESSAGE_ID_WRITETOSUBRESOURCE_INVALIDBOX) row(D3D12_MESSAGE_ID_WRITETOSUBRESOURCE_INVALIDSUBRESOURCE) \
    row(D3D12_MESSAGE_ID_WRITETOSUBRESOURCE_EMPTYBOX) row(D3D12_MESSAGE_ID_READFROMSUBRESOURCE_INVALIDHEAP) \
    row(D3D12_MESSAGE_ID_READFROMSUBRESOURCE_INVALIDRESOURCE) row(D3D12_MESSAGE_ID_READFROMSUBRESOURCE_INVALIDBOX) \
    row(D3D12_MESSAGE_ID_READFROMSUBRESOURCE_INVALIDSUBRESOURCE) row(D3D12_MESSAGE_ID_READFROMSUBRESOURCE_EMPTYBOX) \
    row(D3D12_MESSAGE_ID_TOO_MANY_NODES_SPECIFIED) row(D3D12_MESSAGE_ID_INVALID_NODE_INDEX) row(D3D12_MESSAGE_ID_GETHEAPPROPERTIES_INVALIDRESOURCE) \
    row(D3D12_MESSAGE_ID_NODE_MASK_MISMATCH) row(D3D12_MESSAGE_ID_COMMAND_LIST_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_MULTIPLE_SWAPCHAIN_BUFFER_REFERENCES) row(D3D12_MESSAGE_ID_COMMAND_LIST_TOO_MANY_SWAPCHAIN_REFERENCES) \
    row(D3D12_MESSAGE_ID_COMMAND_QUEUE_TOO_MANY_SWAPCHAIN_REFERENCES) row(D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_WRONGSWAPCHAINBUFFERREFERENCE) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_SETRENDERTARGETS_INVALIDNUMRENDERTARGETS) row(D3D12_MESSAGE_ID_CREATE_QUEUE_INVALID_TYPE) \
    row(D3D12_MESSAGE_ID_CREATE_QUEUE_INVALID_FLAGS) row(D3D12_MESSAGE_ID_CREATESHAREDRESOURCE_INVALIDFLAGS) \
    row(D3D12_MESSAGE_ID_CREATESHAREDRESOURCE_INVALIDFORMAT) row(D3D12_MESSAGE_ID_CREATESHAREDHEAP_INVALIDFLAGS) \
    row(D3D12_MESSAGE_ID_REFLECTSHAREDPROPERTIES_UNRECOGNIZEDPROPERTIES) row(D3D12_MESSAGE_ID_REFLECTSHAREDPROPERTIES_INVALIDSIZE) \
    row(D3D12_MESSAGE_ID_REFLECTSHAREDPROPERTIES_INVALIDOBJECT) row(D3D12_MESSAGE_ID_KEYEDMUTEX_INVALIDOBJECT) \
    row(D3D12_MESSAGE_ID_KEYEDMUTEX_INVALIDKEY) row(D3D12_MESSAGE_ID_KEYEDMUTEX_WRONGSTATE) row(D3D12_MESSAGE_ID_CREATE_QUEUE_INVALID_PRIORITY) \
    row(D3D12_MESSAGE_ID_OBJECT_DELETED_WHILE_STILL_IN_USE) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_INVALID_FLAGS) \
    row(D3D12_MESSAGE_ID_HEAP_ADDRESS_RANGE_HAS_NO_RESOURCE) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_RENDER_TARGET_DELETED) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_ALL_RENDER_TARGETS_HAVE_UNKNOWN_FORMAT) \
    row(D3D12_MESSAGE_ID_HEAP_ADDRESS_RANGE_INTERSECTS_MULTIPLE_BUFFERS) \
    row(D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_GPU_WRITTEN_READBACK_RESOURCE_MAPPED) row(D3D12_MESSAGE_ID_UNMAP_RANGE_NOT_EMPTY) \
    row(D3D12_MESSAGE_ID_MAP_INVALID_NULLRANGE) row(D3D12_MESSAGE_ID_UNMAP_INVALID_NULLRANGE) row(D3D12_MESSAGE_ID_NO_GRAPHICS_API_SUPPORT) \
    row(D3D12_MESSAGE_ID_NO_COMPUTE_API_SUPPORT) row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_RESOURCE_FLAGS_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_ROOT_ARGUMENT_UNINITIALIZED) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_DESCRIPTOR_HEAP_INDEX_OUT_OF_BOUNDS) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_DESCRIPTOR_TABLE_REGISTER_INDEX_OUT_OF_BOUNDS) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_DESCRIPTOR_UNINITIALIZED) row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_DESCRIPTOR_TYPE_MISMATCH) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_SRV_RESOURCE_DIMENSION_MISMATCH) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_UAV_RESOURCE_DIMENSION_MISMATCH) row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_INCOMPATIBLE_RESOURCE_STATE) \
    row(D3D12_MESSAGE_ID_COPYRESOURCE_NULLDST) row(D3D12_MESSAGE_ID_COPYRESOURCE_INVALIDDSTRESOURCE) row(D3D12_MESSAGE_ID_COPYRESOURCE_NULLSRC) \
    row(D3D12_MESSAGE_ID_COPYRESOURCE_INVALIDSRCRESOURCE) row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_NULLDST) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_INVALIDDSTRESOURCE) row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_NULLSRC) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_INVALIDSRCRESOURCE) row(D3D12_MESSAGE_ID_PIPELINE_STATE_TYPE_MISMATCH) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DISPATCH_ROOT_SIGNATURE_NOT_SET) row(D3D12_MESSAGE_ID_COMMAND_LIST_DISPATCH_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_ZERO_BARRIERS) row(D3D12_MESSAGE_ID_BEGIN_END_EVENT_MISMATCH) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_POSSIBLE_BEFORE_AFTER_MISMATCH) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_MISMATCHING_BEGIN_END) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_INVALID_RESOURCE) row(D3D12_MESSAGE_ID_USE_OF_ZERO_REFCOUNT_OBJECT) \
    row(D3D12_MESSAGE_ID_OBJECT_EVICTED_WHILE_STILL_IN_USE) row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_ROOT_DESCRIPTOR_ACCESS_OUT_OF_BOUNDS) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINELIBRARY_INVALIDLIBRARYBLOB) row(D3D12_MESSAGE_ID_CREATEPIPELINELIBRARY_DRIVERVERSIONMISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINELIBRARY_ADAPTERVERSIONMISMATCH) row(D3D12_MESSAGE_ID_CREATEPIPELINELIBRARY_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATE_PIPELINELIBRARY) row(D3D12_MESSAGE_ID_LIVE_PIPELINELIBRARY) row(D3D12_MESSAGE_ID_DESTROY_PIPELINELIBRARY) \
    row(D3D12_MESSAGE_ID_STOREPIPELINE_NONAME) row(D3D12_MESSAGE_ID_STOREPIPELINE_DUPLICATENAME) row(D3D12_MESSAGE_ID_LOADPIPELINE_NAMENOTFOUND) \
    row(D3D12_MESSAGE_ID_LOADPIPELINE_INVALIDDESC) row(D3D12_MESSAGE_ID_PIPELINELIBRARY_SERIALIZE_NOTENOUGHMEMORY) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_PS_OUTPUT_RT_OUTPUT_MISMATCH) \
    row(D3D12_MESSAGE_ID_SETEVENTONMULTIPLEFENCECOMPLETION_INVALIDFLAGS) row(D3D12_MESSAGE_ID_CREATE_QUEUE_VIDEO_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_ALLOCATOR_VIDEO_NOT_SUPPORTED) row(D3D12_MESSAGE_ID_CREATEQUERY_HEAP_VIDEO_DECODE_STATISTICS_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEODECODECOMMANDLIST) row(D3D12_MESSAGE_ID_CREATE_VIDEODECODER) row(D3D12_MESSAGE_ID_CREATE_VIDEODECODESTREAM) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEODECODECOMMANDLIST) row(D3D12_MESSAGE_ID_LIVE_VIDEODECODER) row(D3D12_MESSAGE_ID_LIVE_VIDEODECODESTREAM) \
    row(D3D12_MESSAGE_ID_DESTROY_VIDEODECODECOMMANDLIST) row(D3D12_MESSAGE_ID_DESTROY_VIDEODECODER) row(D3D12_MESSAGE_ID_DESTROY_VIDEODECODESTREAM) \
    row(D3D12_MESSAGE_ID_DECODE_FRAME_INVALID_PARAMETERS) row(D3D12_MESSAGE_ID_DEPRECATED_API) \
    row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_MISMATCHING_COMMAND_LIST_TYPE) row(D3D12_MESSAGE_ID_COMMAND_LIST_DESCRIPTOR_TABLE_NOT_SET) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_ROOT_CONSTANT_BUFFER_VIEW_NOT_SET) row(D3D12_MESSAGE_ID_COMMAND_LIST_ROOT_SHADER_RESOURCE_VIEW_NOT_SET) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_ROOT_UNORDERED_ACCESS_VIEW_NOT_SET) row(D3D12_MESSAGE_ID_DISCARD_INVALID_SUBRESOURCE_RANGE) \
    row(D3D12_MESSAGE_ID_DISCARD_ONE_SUBRESOURCE_FOR_MIPS_WITH_RECTS) row(D3D12_MESSAGE_ID_DISCARD_NO_RECTS_FOR_NON_TEXTURE2D) \
    row(D3D12_MESSAGE_ID_COPY_ON_SAME_SUBRESOURCE) row(D3D12_MESSAGE_ID_SETRESIDENCYPRIORITY_INVALID_PAGEABLE) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_UNSUPPORTED) row(D3D12_MESSAGE_ID_STATIC_DESCRIPTOR_INVALID_DESCRIPTOR_CHANGE) \
    row(D3D12_MESSAGE_ID_DATA_STATIC_DESCRIPTOR_INVALID_DATA_CHANGE) \
    row(D3D12_MESSAGE_ID_DATA_STATIC_WHILE_SET_AT_EXECUTE_DESCRIPTOR_INVALID_DATA_CHANGE) \
    row(D3D12_MESSAGE_ID_EXECUTE_BUNDLE_STATIC_DESCRIPTOR_DATA_STATIC_NOT_SET) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_RESOURCE_ACCESS_OUT_OF_BOUNDS) row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_SAMPLER_MODE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATE_FENCE_INVALID_FLAGS) row(D3D12_MESSAGE_ID_RESOURCE_BARRIER_DUPLICATE_SUBRESOURCE_TRANSITIONS) \
    row(D3D12_MESSAGE_ID_SETRESIDENCYPRIORITY_INVALID_PRIORITY) row(D3D12_MESSAGE_ID_CREATE_DESCRIPTOR_HEAP_LARGE_NUM_DESCRIPTORS) \
    row(D3D12_MESSAGE_ID_BEGIN_EVENT) row(D3D12_MESSAGE_ID_END_EVENT) row(D3D12_MESSAGE_ID_CREATEDEVICE_DEBUG_LAYER_STARTUP_OPTIONS) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_DEPTHBOUNDSTEST_UNSUPPORTED) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_DUPLICATE_SUBOBJECT) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_UNKNOWN_SUBOBJECT) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_ZERO_SIZE_STREAM) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_INVALID_STREAM) row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_CANNOT_DEDUCE_TYPE) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_STATIC_DESCRIPTOR_RESOURCE_DIMENSION_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_QUEUE_INSUFFICIENT_PRIVILEGE_FOR_GLOBAL_REALTIME) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_QUEUE_INSUFFICIENT_HARDWARE_SUPPORT_FOR_GLOBAL_REALTIME) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_ARCHITECTURE) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_NULL_DST) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_DST_RESOURCE_DIMENSION) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_DST_RANGE_OUT_OF_BOUNDS) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_NULL_SRC) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_SRC_RESOURCE_DIMENSION) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_SRC_RANGE_OUT_OF_BOUNDS) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_OFFSET_ALIGNMENT) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_NULL_DEPENDENT_RESOURCES) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_NULL_DEPENDENT_SUBRESOURCE_RANGES) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_DEPENDENT_RESOURCE) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_DEPENDENT_SUBRESOURCE_RANGE) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_DEPENDENT_SUBRESOURCE_OUT_OF_BOUNDS) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_DEPENDENT_RANGE_OUT_OF_BOUNDS) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_ZERO_DEPENDENCIES) row(D3D12_MESSAGE_ID_DEVICE_CREATE_SHARED_HANDLE_INVALIDARG) \
    row(D3D12_MESSAGE_ID_DESCRIPTOR_HANDLE_WITH_INVALID_RESOURCE) row(D3D12_MESSAGE_ID_SETDEPTHBOUNDS_INVALIDARGS) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_RESOURCE_STATE_IMPRECISE) row(D3D12_MESSAGE_ID_COMMAND_LIST_PIPELINE_STATE_NOT_SET) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_SHADER_MODEL_MISMATCH) row(D3D12_MESSAGE_ID_OBJECT_ACCESSED_WHILE_STILL_IN_USE) \
    row(D3D12_MESSAGE_ID_PROGRAMMABLE_MSAA_UNSUPPORTED) row(D3D12_MESSAGE_ID_SETSAMPLEPOSITIONS_INVALIDARGS) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCEREGION_INVALID_RECT) row(D3D12_MESSAGE_ID_CREATE_VIDEODECODECOMMANDQUEUE) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEOPROCESSCOMMANDLIST) row(D3D12_MESSAGE_ID_CREATE_VIDEOPROCESSCOMMANDQUEUE) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEODECODECOMMANDQUEUE) row(D3D12_MESSAGE_ID_LIVE_VIDEOPROCESSCOMMANDLIST) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOPROCESSCOMMANDQUEUE) row(D3D12_MESSAGE_ID_DESTROY_VIDEODECODECOMMANDQUEUE) \
    row(D3D12_MESSAGE_ID_DESTROY_VIDEOPROCESSCOMMANDLIST) row(D3D12_MESSAGE_ID_DESTROY_VIDEOPROCESSCOMMANDQUEUE) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEOPROCESSOR) row(D3D12_MESSAGE_ID_CREATE_VIDEOPROCESSSTREAM) row(D3D12_MESSAGE_ID_LIVE_VIDEOPROCESSOR) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOPROCESSSTREAM) row(D3D12_MESSAGE_ID_DESTROY_VIDEOPROCESSOR) row(D3D12_MESSAGE_ID_DESTROY_VIDEOPROCESSSTREAM) \
    row(D3D12_MESSAGE_ID_PROCESS_FRAME_INVALID_PARAMETERS) row(D3D12_MESSAGE_ID_COPY_INVALIDLAYOUT) row(D3D12_MESSAGE_ID_CREATE_CRYPTO_SESSION) \
    row(D3D12_MESSAGE_ID_CREATE_CRYPTO_SESSION_POLICY) row(D3D12_MESSAGE_ID_CREATE_PROTECTED_RESOURCE_SESSION) \
    row(D3D12_MESSAGE_ID_LIVE_CRYPTO_SESSION) row(D3D12_MESSAGE_ID_LIVE_CRYPTO_SESSION_POLICY) row(D3D12_MESSAGE_ID_LIVE_PROTECTED_RESOURCE_SESSION) \
    row(D3D12_MESSAGE_ID_DESTROY_CRYPTO_SESSION) row(D3D12_MESSAGE_ID_DESTROY_CRYPTO_SESSION_POLICY) \
    row(D3D12_MESSAGE_ID_DESTROY_PROTECTED_RESOURCE_SESSION) row(D3D12_MESSAGE_ID_PROTECTED_RESOURCE_SESSION_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_FENCE_INVALIDOPERATION) row(D3D12_MESSAGE_ID_CREATEQUERY_HEAP_COPY_QUEUE_TIMESTAMPS_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_SAMPLEPOSITIONS_MISMATCH_DEFERRED) row(D3D12_MESSAGE_ID_SAMPLEPOSITIONS_MISMATCH_RECORDTIME_ASSUMEDFROMFIRSTUSE) \
    row(D3D12_MESSAGE_ID_SAMPLEPOSITIONS_MISMATCH_RECORDTIME_ASSUMEDFROMCLEAR) row(D3D12_MESSAGE_ID_CREATE_VIDEODECODERHEAP) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEODECODERHEAP) row(D3D12_MESSAGE_ID_DESTROY_VIDEODECODERHEAP) \
    row(D3D12_MESSAGE_ID_OPENEXISTINGHEAP_INVALIDARG_RETURN) row(D3D12_MESSAGE_ID_OPENEXISTINGHEAP_OUTOFMEMORY_RETURN) \
    row(D3D12_MESSAGE_ID_OPENEXISTINGHEAP_INVALIDADDRESS) row(D3D12_MESSAGE_ID_OPENEXISTINGHEAP_INVALIDHANDLE) \
    row(D3D12_MESSAGE_ID_WRITEBUFFERIMMEDIATE_INVALID_DEST) row(D3D12_MESSAGE_ID_WRITEBUFFERIMMEDIATE_INVALID_MODE) \
    row(D3D12_MESSAGE_ID_WRITEBUFFERIMMEDIATE_INVALID_ALIGNMENT) row(D3D12_MESSAGE_ID_WRITEBUFFERIMMEDIATE_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_SETVIEWINSTANCEMASK_INVALIDARGS) row(D3D12_MESSAGE_ID_VIEW_INSTANCING_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_VIEW_INSTANCING_INVALIDARGS) row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_MISMATCH_DECODE_REFERENCE_ONLY_FLAG) \
    row(D3D12_MESSAGE_ID_COPYRESOURCE_MISMATCH_DECODE_REFERENCE_ONLY_FLAG) row(D3D12_MESSAGE_ID_CREATE_VIDEO_DECODE_HEAP_CAPS_FAILURE) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEO_DECODE_HEAP_CAPS_UNSUPPORTED) row(D3D12_MESSAGE_ID_VIDEO_DECODE_SUPPORT_INVALID_INPUT) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEO_DECODER_UNSUPPORTED) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_METADATA_ERROR) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_VIEW_INSTANCING_VERTEX_SIZE_EXCEEDED) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_RUNTIME_INTERNAL_ERROR) row(D3D12_MESSAGE_ID_NO_VIDEO_API_SUPPORT) \
    row(D3D12_MESSAGE_ID_VIDEO_PROCESS_SUPPORT_INVALID_INPUT) row(D3D12_MESSAGE_ID_CREATE_VIDEO_PROCESSOR_CAPS_FAILURE) \
    row(D3D12_MESSAGE_ID_VIDEO_PROCESS_SUPPORT_UNSUPPORTED_FORMAT) row(D3D12_MESSAGE_ID_VIDEO_DECODE_FRAME_INVALID_ARGUMENT) \
    row(D3D12_MESSAGE_ID_ENQUEUE_MAKE_RESIDENT_INVALID_FLAGS) row(D3D12_MESSAGE_ID_OPENEXISTINGHEAP_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_VIDEO_PROCESS_FRAMES_INVALID_ARGUMENT) row(D3D12_MESSAGE_ID_VIDEO_DECODE_SUPPORT_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATE_COMMANDRECORDER) row(D3D12_MESSAGE_ID_LIVE_COMMANDRECORDER) row(D3D12_MESSAGE_ID_DESTROY_COMMANDRECORDER) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_RECORDER_VIDEO_NOT_SUPPORTED) row(D3D12_MESSAGE_ID_CREATE_COMMAND_RECORDER_INVALID_SUPPORT_FLAGS) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_RECORDER_INVALID_FLAGS) row(D3D12_MESSAGE_ID_CREATE_COMMAND_RECORDER_MORE_RECORDERS_THAN_LOGICAL_PROCESSORS) \
    row(D3D12_MESSAGE_ID_CREATE_COMMANDPOOL) row(D3D12_MESSAGE_ID_LIVE_COMMANDPOOL) row(D3D12_MESSAGE_ID_DESTROY_COMMANDPOOL) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_POOL_INVALID_FLAGS) row(D3D12_MESSAGE_ID_CREATE_COMMAND_LIST_VIDEO_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_COMMAND_RECORDER_SUPPORT_FLAGS_MISMATCH) row(D3D12_MESSAGE_ID_COMMAND_RECORDER_CONTENTION) \
    row(D3D12_MESSAGE_ID_COMMAND_RECORDER_USAGE_WITH_CREATECOMMANDLIST_COMMAND_LIST) \
    row(D3D12_MESSAGE_ID_COMMAND_ALLOCATOR_USAGE_WITH_CREATECOMMANDLIST1_COMMAND_LIST) row(D3D12_MESSAGE_ID_CANNOT_EXECUTE_EMPTY_COMMAND_LIST) \
    row(D3D12_MESSAGE_ID_CANNOT_RESET_COMMAND_POOL_WITH_OPEN_COMMAND_LISTS) row(D3D12_MESSAGE_ID_CANNOT_USE_COMMAND_RECORDER_WITHOUT_CURRENT_TARGET) \
    row(D3D12_MESSAGE_ID_CANNOT_CHANGE_COMMAND_RECORDER_TARGET_WHILE_RECORDING) row(D3D12_MESSAGE_ID_COMMAND_POOL_SYNC) \
    row(D3D12_MESSAGE_ID_EVICT_UNDERFLOW) row(D3D12_MESSAGE_ID_CREATE_META_COMMAND) row(D3D12_MESSAGE_ID_LIVE_META_COMMAND) \
    row(D3D12_MESSAGE_ID_DESTROY_META_COMMAND) row(D3D12_MESSAGE_ID_COPYBUFFERREGION_INVALID_DST_RESOURCE) \
    row(D3D12_MESSAGE_ID_COPYBUFFERREGION_INVALID_SRC_RESOURCE) row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_DST_RESOURCE) \
    row(D3D12_MESSAGE_ID_ATOMICCOPYBUFFER_INVALID_SRC_RESOURCE) row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_NULL_BUFFER) \
    row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_NULL_RESOURCE_DESC) row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_INVALID_BUFFER_DIMENSION) \
    row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_INVALID_BUFFER_FLAGS) row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_INVALID_BUFFER_OFFSET) \
    row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_INVALID_RESOURCE_DIMENSION) \
    row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_INVALID_RESOURCE_FLAGS) row(D3D12_MESSAGE_ID_CREATEPLACEDRESOURCEONBUFFER_OUTOFMEMORY_RETURN) \
    row(D3D12_MESSAGE_ID_CANNOT_CREATE_GRAPHICS_AND_VIDEO_COMMAND_RECORDER) row(D3D12_MESSAGE_ID_UPDATETILEMAPPINGS_POSSIBLY_MISMATCHING_PROPERTIES) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_LIST_INVALID_COMMAND_LIST_TYPE) \
    row(D3D12_MESSAGE_ID_CLEARUNORDEREDACCESSVIEW_INCOMPATIBLE_WITH_STRUCTURED_BUFFERS) \
    row(D3D12_MESSAGE_ID_COMPUTE_ONLY_DEVICE_OPERATION_UNSUPPORTED) row(D3D12_MESSAGE_ID_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INVALID) \
    row(D3D12_MESSAGE_ID_EMIT_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_INVALID) \
    row(D3D12_MESSAGE_ID_COPY_RAYTRACING_ACCELERATION_STRUCTURE_INVALID) row(D3D12_MESSAGE_ID_DISPATCH_RAYS_INVALID) \
    row(D3D12_MESSAGE_ID_GET_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO_INVALID) row(D3D12_MESSAGE_ID_CREATE_LIFETIMETRACKER) \
    row(D3D12_MESSAGE_ID_LIVE_LIFETIMETRACKER) row(D3D12_MESSAGE_ID_DESTROY_LIFETIMETRACKER) row(D3D12_MESSAGE_ID_DESTROYOWNEDOBJECT_OBJECTNOTOWNED) \
    row(D3D12_MESSAGE_ID_CREATE_TRACKEDWORKLOAD) row(D3D12_MESSAGE_ID_LIVE_TRACKEDWORKLOAD) row(D3D12_MESSAGE_ID_DESTROY_TRACKEDWORKLOAD) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_ERROR) row(D3D12_MESSAGE_ID_META_COMMAND_ID_INVALID) row(D3D12_MESSAGE_ID_META_COMMAND_UNSUPPORTED_PARAMS) \
    row(D3D12_MESSAGE_ID_META_COMMAND_FAILED_ENUMERATION) row(D3D12_MESSAGE_ID_META_COMMAND_PARAMETER_SIZE_MISMATCH) \
    row(D3D12_MESSAGE_ID_UNINITIALIZED_META_COMMAND) row(D3D12_MESSAGE_ID_META_COMMAND_INVALID_GPU_VIRTUAL_ADDRESS) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEOENCODECOMMANDLIST) row(D3D12_MESSAGE_ID_LIVE_VIDEOENCODECOMMANDLIST) \
    row(D3D12_MESSAGE_ID_DESTROY_VIDEOENCODECOMMANDLIST) row(D3D12_MESSAGE_ID_CREATE_VIDEOENCODECOMMANDQUEUE) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOENCODECOMMANDQUEUE) row(D3D12_MESSAGE_ID_DESTROY_VIDEOENCODECOMMANDQUEUE) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEOMOTIONESTIMATOR) row(D3D12_MESSAGE_ID_LIVE_VIDEOMOTIONESTIMATOR) \
    row(D3D12_MESSAGE_ID_DESTROY_VIDEOMOTIONESTIMATOR) row(D3D12_MESSAGE_ID_CREATE_VIDEOMOTIONVECTORHEAP) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOMOTIONVECTORHEAP) row(D3D12_MESSAGE_ID_DESTROY_VIDEOMOTIONVECTORHEAP) \
    row(D3D12_MESSAGE_ID_MULTIPLE_TRACKED_WORKLOADS) row(D3D12_MESSAGE_ID_MULTIPLE_TRACKED_WORKLOAD_PAIRS) \
    row(D3D12_MESSAGE_ID_OUT_OF_ORDER_TRACKED_WORKLOAD_PAIR) row(D3D12_MESSAGE_ID_CANNOT_ADD_TRACKED_WORKLOAD) \
    row(D3D12_MESSAGE_ID_INCOMPLETE_TRACKED_WORKLOAD_PAIR) row(D3D12_MESSAGE_ID_CREATE_STATE_OBJECT_ERROR) \
    row(D3D12_MESSAGE_ID_GET_SHADER_IDENTIFIER_ERROR) row(D3D12_MESSAGE_ID_GET_SHADER_STACK_SIZE_ERROR) \
    row(D3D12_MESSAGE_ID_GET_PIPELINE_STACK_SIZE_ERROR) row(D3D12_MESSAGE_ID_SET_PIPELINE_STACK_SIZE_ERROR) \
    row(D3D12_MESSAGE_ID_GET_SHADER_IDENTIFIER_SIZE_INVALID) row(D3D12_MESSAGE_ID_CHECK_DRIVER_MATCHING_IDENTIFIER_INVALID) \
    row(D3D12_MESSAGE_ID_CHECK_DRIVER_MATCHING_IDENTIFIER_DRIVER_REPORTED_ISSUE) row(D3D12_MESSAGE_ID_RENDER_PASS_INVALID_RESOURCE_BARRIER) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_DISALLOWED_API_CALLED) row(D3D12_MESSAGE_ID_RENDER_PASS_CANNOT_NEST_RENDER_PASSES) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_CANNOT_END_WITHOUT_BEGIN) row(D3D12_MESSAGE_ID_RENDER_PASS_CANNOT_CLOSE_COMMAND_LIST) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_GPU_WORK_WHILE_SUSPENDED) row(D3D12_MESSAGE_ID_RENDER_PASS_MISMATCHING_SUSPEND_RESUME) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_NO_PRIOR_SUSPEND_WITHIN_EXECUTECOMMANDLISTS) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_NO_SUBSEQUENT_RESUME_WITHIN_EXECUTECOMMANDLISTS) row(D3D12_MESSAGE_ID_TRACKED_WORKLOAD_COMMAND_QUEUE_MISMATCH) \
    row(D3D12_MESSAGE_ID_TRACKED_WORKLOAD_NOT_SUPPORTED) row(D3D12_MESSAGE_ID_RENDER_PASS_MISMATCHING_NO_ACCESS) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_UNSUPPORTED_RESOLVE) row(D3D12_MESSAGE_ID_CLEARUNORDEREDACCESSVIEW_INVALID_RESOURCE_PTR) \
    row(D3D12_MESSAGE_ID_WINDOWS7_FENCE_OUTOFORDER_SIGNAL) row(D3D12_MESSAGE_ID_WINDOWS7_FENCE_OUTOFORDER_WAIT) \
    row(D3D12_MESSAGE_ID_VIDEO_CREATE_MOTION_ESTIMATOR_INVALID_ARGUMENT) row(D3D12_MESSAGE_ID_VIDEO_CREATE_MOTION_VECTOR_HEAP_INVALID_ARGUMENT) \
    row(D3D12_MESSAGE_ID_ESTIMATE_MOTION_INVALID_ARGUMENT) row(D3D12_MESSAGE_ID_RESOLVE_MOTION_VECTOR_HEAP_INVALID_ARGUMENT) \
    row(D3D12_MESSAGE_ID_GETGPUVIRTUALADDRESS_INVALID_HEAP_TYPE) row(D3D12_MESSAGE_ID_SET_BACKGROUND_PROCESSING_MODE_INVALID_ARGUMENT) \
    row(D3D12_MESSAGE_ID_CREATE_COMMAND_LIST_INVALID_COMMAND_LIST_TYPE_FOR_FEATURE_LEVEL) row(D3D12_MESSAGE_ID_CREATE_VIDEOEXTENSIONCOMMAND) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOEXTENSIONCOMMAND) row(D3D12_MESSAGE_ID_DESTROY_VIDEOEXTENSIONCOMMAND) \
    row(D3D12_MESSAGE_ID_INVALID_VIDEO_EXTENSION_COMMAND_ID) row(D3D12_MESSAGE_ID_VIDEO_EXTENSION_COMMAND_INVALID_ARGUMENT) \
    row(D3D12_MESSAGE_ID_CREATE_ROOT_SIGNATURE_NOT_UNIQUE_IN_DXIL_LIBRARY) row(D3D12_MESSAGE_ID_VARIABLE_SHADING_RATE_NOT_ALLOWED_WITH_TIR) \
    row(D3D12_MESSAGE_ID_GEOMETRY_SHADER_OUTPUTTING_BOTH_VIEWPORT_ARRAY_INDEX_AND_SHADING_RATE_NOT_SUPPORTED_ON_DEVICE) \
    row(D3D12_MESSAGE_ID_RSSETSHADING_RATE_INVALID_SHADING_RATE) row(D3D12_MESSAGE_ID_RSSETSHADING_RATE_SHADING_RATE_NOT_PERMITTED_BY_CAP) \
    row(D3D12_MESSAGE_ID_RSSETSHADING_RATE_INVALID_COMBINER) row(D3D12_MESSAGE_ID_RSSETSHADINGRATEIMAGE_REQUIRES_TIER_2) \
    row(D3D12_MESSAGE_ID_RSSETSHADINGRATE_REQUIRES_TIER_1) row(D3D12_MESSAGE_ID_SHADING_RATE_IMAGE_INCORRECT_FORMAT) \
    row(D3D12_MESSAGE_ID_SHADING_RATE_IMAGE_INCORRECT_ARRAY_SIZE) row(D3D12_MESSAGE_ID_SHADING_RATE_IMAGE_INCORRECT_MIP_LEVEL) \
    row(D3D12_MESSAGE_ID_SHADING_RATE_IMAGE_INCORRECT_SAMPLE_COUNT) row(D3D12_MESSAGE_ID_SHADING_RATE_IMAGE_INCORRECT_SAMPLE_QUALITY) \
    row(D3D12_MESSAGE_ID_NON_RETAIL_SHADER_MODEL_WONT_VALIDATE) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_AS_ROOT_SIGNATURE_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_MS_ROOT_SIGNATURE_MISMATCH) row(D3D12_MESSAGE_ID_ADD_TO_STATE_OBJECT_ERROR) \
    row(D3D12_MESSAGE_ID_CREATE_PROTECTED_RESOURCE_SESSION_INVALID_ARGUMENT) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_MS_PSO_DESC_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEPIPELINESTATE_MS_INCOMPLETE_TYPE) row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_AS_NOT_MS_MISMATCH) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_MS_NOT_PS_MISMATCH) \
    row(D3D12_MESSAGE_ID_NONZERO_SAMPLER_FEEDBACK_MIP_REGION_WITH_INCOMPATIBLE_FORMAT) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_INPUTLAYOUT_SHADER_MISMATCH) row(D3D12_MESSAGE_ID_EMPTY_DISPATCH) \
    row(D3D12_MESSAGE_ID_RESOURCE_FORMAT_REQUIRES_SAMPLER_FEEDBACK_CAPABILITY) row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_MAP_INVALID_MIP_REGION) \
    row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_MAP_INVALID_DIMENSION) row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_MAP_INVALID_SAMPLE_COUNT) \
    row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_MAP_INVALID_SAMPLE_QUALITY) row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_MAP_INVALID_LAYOUT) \
    row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_MAP_REQUIRES_UNORDERED_ACCESS_FLAG) row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_CREATE_UAV_NULL_ARGUMENTS) \
    row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_UAV_REQUIRES_SAMPLER_FEEDBACK_CAPABILITY) \
    row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_CREATE_UAV_REQUIRES_FEEDBACK_MAP_FORMAT) row(D3D12_MESSAGE_ID_CREATEMESHSHADER_INVALIDSHADERBYTECODE) \
    row(D3D12_MESSAGE_ID_CREATEMESHSHADER_OUTOFMEMORY) row(D3D12_MESSAGE_ID_CREATEMESHSHADERWITHSTREAMOUTPUT_INVALIDSHADERTYPE) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_SAMPLER_FEEDBACK_TRANSCODE_INVALID_FORMAT) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_SAMPLER_FEEDBACK_INVALID_MIP_LEVEL_COUNT) \
    row(D3D12_MESSAGE_ID_RESOLVESUBRESOURCE_SAMPLER_FEEDBACK_TRANSCODE_ARRAY_SIZE_MISMATCH) \
    row(D3D12_MESSAGE_ID_SAMPLER_FEEDBACK_CREATE_UAV_MISMATCHING_TARGETED_RESOURCE) row(D3D12_MESSAGE_ID_CREATEMESHSHADER_OUTPUTEXCEEDSMAXSIZE) \
    row(D3D12_MESSAGE_ID_CREATEMESHSHADER_GROUPSHAREDEXCEEDSMAXSIZE) \
    row(D3D12_MESSAGE_ID_VERTEX_SHADER_OUTPUTTING_BOTH_VIEWPORT_ARRAY_INDEX_AND_SHADING_RATE_NOT_SUPPORTED_ON_DEVICE) \
    row(D3D12_MESSAGE_ID_MESH_SHADER_OUTPUTTING_BOTH_VIEWPORT_ARRAY_INDEX_AND_SHADING_RATE_NOT_SUPPORTED_ON_DEVICE) \
    row(D3D12_MESSAGE_ID_CREATEMESHSHADER_MISMATCHEDASMSPAYLOADSIZE) row(D3D12_MESSAGE_ID_CREATE_ROOT_SIGNATURE_UNBOUNDED_STATIC_DESCRIPTORS) \
    row(D3D12_MESSAGE_ID_CREATEAMPLIFICATIONSHADER_INVALIDSHADERBYTECODE) row(D3D12_MESSAGE_ID_CREATEAMPLIFICATIONSHADER_OUTOFMEMORY) \
    row(D3D12_MESSAGE_ID_CREATE_SHADERCACHESESSION) row(D3D12_MESSAGE_ID_LIVE_SHADERCACHESESSION) row(D3D12_MESSAGE_ID_DESTROY_SHADERCACHESESSION) \
    row(D3D12_MESSAGE_ID_CREATESHADERCACHESESSION_INVALIDARGS) row(D3D12_MESSAGE_ID_CREATESHADERCACHESESSION_DISABLED) \
    row(D3D12_MESSAGE_ID_CREATESHADERCACHESESSION_ALREADYOPEN) row(D3D12_MESSAGE_ID_SHADERCACHECONTROL_DEVELOPERMODE) \
    row(D3D12_MESSAGE_ID_SHADERCACHECONTROL_INVALIDFLAGS) row(D3D12_MESSAGE_ID_SHADERCACHECONTROL_STATEALREADYSET) \
    row(D3D12_MESSAGE_ID_SHADERCACHECONTROL_IGNOREDFLAG) row(D3D12_MESSAGE_ID_SHADERCACHESESSION_STOREVALUE_ALREADYPRESENT) \
    row(D3D12_MESSAGE_ID_SHADERCACHESESSION_STOREVALUE_HASHCOLLISION) row(D3D12_MESSAGE_ID_SHADERCACHESESSION_STOREVALUE_CACHEFULL) \
    row(D3D12_MESSAGE_ID_SHADERCACHESESSION_FINDVALUE_NOTFOUND) row(D3D12_MESSAGE_ID_SHADERCACHESESSION_CORRUPT) \
    row(D3D12_MESSAGE_ID_SHADERCACHESESSION_DISABLED) row(D3D12_MESSAGE_ID_OVERSIZED_DISPATCH) row(D3D12_MESSAGE_ID_CREATE_VIDEOENCODER) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOENCODER) row(D3D12_MESSAGE_ID_DESTROY_VIDEOENCODER) row(D3D12_MESSAGE_ID_CREATE_VIDEOENCODERHEAP) \
    row(D3D12_MESSAGE_ID_LIVE_VIDEOENCODERHEAP) row(D3D12_MESSAGE_ID_DESTROY_VIDEOENCODERHEAP) \
    row(D3D12_MESSAGE_ID_COPYTEXTUREREGION_MISMATCH_ENCODE_REFERENCE_ONLY_FLAG) row(D3D12_MESSAGE_ID_COPYRESOURCE_MISMATCH_ENCODE_REFERENCE_ONLY_FLAG) \
    row(D3D12_MESSAGE_ID_ENCODE_FRAME_INVALID_PARAMETERS) row(D3D12_MESSAGE_ID_ENCODE_FRAME_UNSUPPORTED_PARAMETERS) \
    row(D3D12_MESSAGE_ID_RESOLVE_ENCODER_OUTPUT_METADATA_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_RESOLVE_ENCODER_OUTPUT_METADATA_UNSUPPORTED_PARAMETERS) row(D3D12_MESSAGE_ID_CREATE_VIDEO_ENCODER_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEO_ENCODER_UNSUPPORTED_PARAMETERS) row(D3D12_MESSAGE_ID_CREATE_VIDEO_ENCODER_HEAP_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_CREATE_VIDEO_ENCODER_HEAP_UNSUPPORTED_PARAMETERS) row(D3D12_MESSAGE_ID_CREATECOMMANDLIST_NULL_COMMANDALLOCATOR) \
    row(D3D12_MESSAGE_ID_CLEAR_UNORDERED_ACCESS_VIEW_INVALID_DESCRIPTOR_HANDLE) row(D3D12_MESSAGE_ID_DESCRIPTOR_HEAP_NOT_SHADER_VISIBLE) \
    row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_BLENDOP_WARNING) row(D3D12_MESSAGE_ID_CREATEBLENDSTATE_BLENDOPALPHA_WARNING) \
    row(D3D12_MESSAGE_ID_WRITE_COMBINE_PERFORMANCE_WARNING) row(D3D12_MESSAGE_ID_RESOLVE_QUERY_INVALID_QUERY_STATE) \
    row(D3D12_MESSAGE_ID_SETPRIVATEDATA_NO_ACCESS) row(D3D12_MESSAGE_ID_COMMAND_LIST_STATIC_DESCRIPTOR_SAMPLER_MODE_MISMATCH) \
    row(D3D12_MESSAGE_ID_GETCOPYABLEFOOTPRINTS_UNSUPPORTED_BUFFER_WIDTH) row(D3D12_MESSAGE_ID_CREATEMESHSHADER_TOPOLOGY_MISMATCH) \
    row(D3D12_MESSAGE_ID_VRS_SUM_COMBINER_REQUIRES_CAPABILITY) row(D3D12_MESSAGE_ID_SETTING_SHADING_RATE_FROM_MS_REQUIRES_CAPABILITY) \
    row(D3D12_MESSAGE_ID_SHADERCACHESESSION_SHADERCACHEDELETE_NOTSUPPORTED) row(D3D12_MESSAGE_ID_SHADERCACHECONTROL_SHADERCACHECLEAR_NOTSUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_STATE_IGNORED) row(D3D12_MESSAGE_ID_UNUSED_CROSS_EXECUTE_SPLIT_BARRIER) \
    row(D3D12_MESSAGE_ID_DEVICE_OPEN_SHARED_HANDLE_ACCESS_DENIED) row(D3D12_MESSAGE_ID_INCOMPATIBLE_BARRIER_VALUES) \
    row(D3D12_MESSAGE_ID_INCOMPATIBLE_BARRIER_ACCESS) row(D3D12_MESSAGE_ID_INCOMPATIBLE_BARRIER_SYNC) \
    row(D3D12_MESSAGE_ID_INCOMPATIBLE_BARRIER_LAYOUT) row(D3D12_MESSAGE_ID_INCOMPATIBLE_BARRIER_TYPE) \
    row(D3D12_MESSAGE_ID_OUT_OF_BOUNDS_BARRIER_SUBRESOURCE_RANGE) row(D3D12_MESSAGE_ID_INCOMPATIBLE_BARRIER_RESOURCE_DIMENSION) \
    row(D3D12_MESSAGE_ID_SET_SCISSOR_RECTS_INVALID_RECT) row(D3D12_MESSAGE_ID_SHADING_RATE_SOURCE_REQUIRES_DIMENSION_TEXTURE2D) \
    row(D3D12_MESSAGE_ID_BUFFER_BARRIER_SUBREGION_OUT_OF_BOUNDS) row(D3D12_MESSAGE_ID_UNSUPPORTED_BARRIER_LAYOUT) \
    row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_INVALID_PARAMETERS) row(D3D12_MESSAGE_ID_ENHANCED_BARRIERS_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_LEGACY_BARRIER_VALIDATION_FORCED_ON) row(D3D12_MESSAGE_ID_EMPTY_ROOT_DESCRIPTOR_TABLE) \
    row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_ELEMENT_OFFSET_UNALIGNED) row(D3D12_MESSAGE_ID_ALPHA_BLEND_FACTOR_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_BARRIER_INTEROP_INVALID_LAYOUT) row(D3D12_MESSAGE_ID_BARRIER_INTEROP_INVALID_STATE) \
    row(D3D12_MESSAGE_ID_GRAPHICS_PIPELINE_STATE_DESC_ZERO_SAMPLE_MASK) row(D3D12_MESSAGE_ID_INDEPENDENT_STENCIL_REF_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INDEPENDENT_MASKS_UNSUPPORTED) row(D3D12_MESSAGE_ID_TEXTURE_BARRIER_SUBRESOURCES_OUT_OF_BOUNDS) \
    row(D3D12_MESSAGE_ID_NON_OPTIMAL_BARRIER_ONLY_EXECUTE_COMMAND_LISTS) row(D3D12_MESSAGE_ID_EXECUTE_INDIRECT_ZERO_COMMAND_COUNT) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_INCOMPATIBLE_TEXTURE_LAYOUT) row(D3D12_MESSAGE_ID_DYNAMIC_INDEX_BUFFER_STRIP_CUT_NOT_SUPPORTED) \
    row(D3D12_MESSAGE_ID_PRIMITIVE_TOPOLOGY_TRIANGLE_FANS_NOT_SUPPORTED) row(D3D12_MESSAGE_ID_CREATE_SAMPLER_COMPARISON_FUNC_IGNORED) \
    row(D3D12_MESSAGE_ID_CREATEHEAP_INVALIDHEAPTYPE) row(D3D12_MESSAGE_ID_CREATERESOURCEANDHEAP_INVALIDHEAPTYPE) \
    row(D3D12_MESSAGE_ID_DYNAMIC_DEPTH_BIAS_NOT_SUPPORTED) row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_NON_WHOLE_DYNAMIC_DEPTH_BIAS) \
    row(D3D12_MESSAGE_ID_DYNAMIC_DEPTH_BIAS_FLAG_MISSING) row(D3D12_MESSAGE_ID_DYNAMIC_DEPTH_BIAS_NO_PIPELINE) \
    row(D3D12_MESSAGE_ID_DYNAMIC_INDEX_BUFFER_STRIP_CUT_FLAG_MISSING) row(D3D12_MESSAGE_ID_DYNAMIC_INDEX_BUFFER_STRIP_CUT_NO_PIPELINE) \
    row(D3D12_MESSAGE_ID_NONNORMALIZED_COORDINATE_SAMPLING_NOT_SUPPORTED) row(D3D12_MESSAGE_ID_INVALID_CAST_TARGET) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_COMMANDLIST_INVALID_END_STATE) row(D3D12_MESSAGE_ID_RENDER_PASS_COMMANDLIST_INVALID_START_STATE) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_MISMATCHING_ACCESS) row(D3D12_MESSAGE_ID_RENDER_PASS_MISMATCHING_LOCAL_PRESERVE_PARAMETERS) \
    row(D3D12_MESSAGE_ID_RENDER_PASS_LOCAL_PRESERVE_RENDER_PARAMETERS_ERROR) row(D3D12_MESSAGE_ID_RENDER_PASS_LOCAL_DEPTH_STENCIL_ERROR) \
    row(D3D12_MESSAGE_ID_DRAW_POTENTIALLY_OUTSIDE_OF_VALID_RENDER_AREA) row(D3D12_MESSAGE_ID_CREATERASTERIZERSTATE_INVALID_LINERASTERIZATIONMODE) \
    row(D3D12_MESSAGE_ID_CREATERESOURCE_INVALIDALIGNMENT_SMALLRESOURCE) row(D3D12_MESSAGE_ID_GENERIC_DEVICE_OPERATION_UNSUPPORTED) \
    row(D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_RENDER_TARGET_WRONG_WRITE_MASK) row(D3D12_MESSAGE_ID_PROBABLE_PIX_EVENT_LEAK) \
    row(D3D12_MESSAGE_ID_PIX_EVENT_UNDERFLOW) row(D3D12_MESSAGE_ID_RECREATEAT_INVALID_TARGET) row(D3D12_MESSAGE_ID_RECREATEAT_INSUFFICIENT_SUPPORT) \
    row(D3D12_MESSAGE_ID_GPU_BASED_VALIDATION_STRUCTURED_BUFFER_STRIDE_MISMATCH) row(D3D12_MESSAGE_ID_DISPATCH_GRAPH_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_TARGET_FORMAT_INVALID) row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_TARGET_DIMENSION_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_SOURCE_COLOR_FORMAT_INVALID) row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_SOURCE_DEPTH_FORMAT_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_EXPOSURE_SCALE_FORMAT_INVALID) row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_ENGINE_CREATE_FLAGS_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_EXTENSION_INTERNAL_LOAD_FAILURE) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_EXTENSION_INTERNAL_ENGINE_CREATION_ERROR) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_EXTENSION_INTERNAL_UPSCALER_CREATION_ERROR) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_EXTENSION_INTERNAL_UPSCALER_EXECUTION_ERROR) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_REGION_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_TIME_DELTA_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_REQUIRED_TEXTURE_IS_NULL) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_MOTION_VECTORS_FORMAT_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_FLAGS_INVALID) row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_FORMAT_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_EXPOSURE_SCALE_TEXTURE_SIZE_INVALID) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_VARIANT_INDEX_OUT_OF_BOUNDS) row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_VARIANT_ID_NOT_FOUND) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_DUPLICATE_VARIANT_ID) row(D3D12_MESSAGE_ID_DIRECTSR_OUT_OF_MEMORY) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_UNEXPECTED_TEXTURE_IS_IGNORED) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EVICT_UNDERFLOW) row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_OPTIONAL_TEXTURE_IS_NULL) \
    row(D3D12_MESSAGE_ID_DIRECTSR_SUPERRES_UPSCALER_EXECUTE_INVALID_CAMERA_JITTER) row(D3D12_MESSAGE_ID_CREATE_STATE_OBJECT_WARNING) \
    row(D3D12_MESSAGE_ID_GUID_TEXTURE_LAYOUT_UNSUPPORTED) row(D3D12_MESSAGE_ID_RESOLVE_ENCODER_INPUT_PARAM_LAYOUT_INVALID_PARAMETERS) \
    row(D3D12_MESSAGE_ID_INVALID_BARRIER_ACCESS) row(D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INSTANCE_COUNT_ZERO) \
    row(D3D12_MESSAGE_ID_DESCRIPTOR_HEAP_NOT_SET_BEFORE_ROOT_SIGNATURE_WITH_DIRECTLY_INDEXED_FLAG) \
    row(D3D12_MESSAGE_ID_DIFFERENT_DESCRIPTOR_HEAP_SET_AFTER_ROOT_SIGNATURE_WITH_DIRECTLY_INDEXED_FLAG) row(D3D12_MESSAGE_ID_D3D12_MESSAGES_END) \
    row(D3D12_MESSAGE_SEVERITY_CORRUPTION) row(D3D12_MESSAGE_SEVERITY_ERROR) row(D3D12_MESSAGE_SEVERITY_WARNING) row(D3D12_MESSAGE_SEVERITY_INFO) \
    row(D3D12_MESSAGE_SEVERITY_MESSAGE) row(D3D12_META_COMMAND_PARAMETER_FLAG_INPUT) row(D3D12_META_COMMAND_PARAMETER_FLAG_OUTPUT) \
    row(D3D12_META_COMMAND_PARAMETER_STAGE_CREATION) row(D3D12_META_COMMAND_PARAMETER_STAGE_INITIALIZATION) \
    row(D3D12_META_COMMAND_PARAMETER_STAGE_EXECUTION) row(D3D12_META_COMMAND_PARAMETER_TYPE_FLOAT) row(D3D12_META_COMMAND_PARAMETER_TYPE_UINT64) \
    row(D3D12_META_COMMAND_PARAMETER_TYPE_GPU_VIRTUAL_ADDRESS) row(D3D12_META_COMMAND_PARAMETER_TYPE_CPU_DESCRIPTOR_HANDLE_HEAP_TYPE_CBV_SRV_UAV) \
    row(D3D12_META_COMMAND_PARAMETER_TYPE_GPU_DESCRIPTOR_HANDLE_HEAP_TYPE_CBV_SRV_UAV) row(D3D12_MULTIPLE_FENCE_WAIT_FLAG_NONE) \
    row(D3D12_MULTIPLE_FENCE_WAIT_FLAG_ANY) row(D3D12_MULTIPLE_FENCE_WAIT_FLAG_ALL) row(D3D12_MULTISAMPLE_QUALITY_LEVELS_FLAG_NONE) \
    row(D3D12_MULTISAMPLE_QUALITY_LEVELS_FLAG_TILED_RESOURCE) row(D3D12_NODE_OVERRIDES_TYPE_NONE) row(D3D12_NODE_OVERRIDES_TYPE_BROADCASTING_LAUNCH) \
    row(D3D12_NODE_OVERRIDES_TYPE_COALESCING_LAUNCH) row(D3D12_NODE_OVERRIDES_TYPE_THREAD_LAUNCH) row(D3D12_NODE_OVERRIDES_TYPE_COMMON_COMPUTE) \
    row(D3D12_NODE_TYPE_SHADER) row(D3D12_PIPELINE_STATE_FLAG_NONE) row(D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG) \
    row(D3D12_PIPELINE_STATE_FLAG_DYNAMIC_DEPTH_BIAS) row(D3D12_PIPELINE_STATE_FLAG_DYNAMIC_INDEX_BUFFER_STRIP_CUT) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_ROOT_SIGNATURE) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PS) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_HS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_GS) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_CS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_STREAM_OUTPUT) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_BLEND) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_MASK) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_INPUT_LAYOUT) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_IB_STRIP_CUT_VALUE) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_PRIMITIVE_TOPOLOGY) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RENDER_TARGET_FORMATS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL_FORMAT) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_SAMPLE_DESC) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_NODE_MASK) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_CACHED_PSO) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_FLAGS) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_VIEW_INSTANCING) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_AS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL2) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER1) row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_RASTERIZER2) \
    row(D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MAX_VALID) row(D3D12_PREDICATION_OP_EQUAL_ZERO) row(D3D12_PREDICATION_OP_NOT_EQUAL_ZERO) \
    row(D3D12_PRIMITIVE_TOPOLOGY_TYPE_UNDEFINED) row(D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT) row(D3D12_PRIMITIVE_TOPOLOGY_TYPE_LINE) \
    row(D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE) row(D3D12_PRIMITIVE_TOPOLOGY_TYPE_PATCH) row(D3D12_PROGRAMMABLE_SAMPLE_POSITIONS_TIER_NOT_SUPPORTED) \
    row(D3D12_PROGRAMMABLE_SAMPLE_POSITIONS_TIER_1) row(D3D12_PROGRAMMABLE_SAMPLE_POSITIONS_TIER_2) row(D3D12_PROGRAM_TYPE_GENERIC_PIPELINE) \
    row(D3D12_PROGRAM_TYPE_RAYTRACING_PIPELINE) row(D3D12_PROGRAM_TYPE_WORK_GRAPH) row(D3D12_PROTECTED_RESOURCE_SESSION_FLAG_NONE) \
    row(D3D12_PROTECTED_RESOURCE_SESSION_SUPPORT_FLAG_NONE) row(D3D12_PROTECTED_RESOURCE_SESSION_SUPPORT_FLAG_SUPPORTED) \
    row(D3D12_PROTECTED_SESSION_STATUS_OK) row(D3D12_PROTECTED_SESSION_STATUS_INVALID) row(D3D12_QUERY_HEAP_TYPE_OCCLUSION) \
    row(D3D12_QUERY_HEAP_TYPE_TIMESTAMP) row(D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS) row(D3D12_QUERY_HEAP_TYPE_SO_STATISTICS) \
    row(D3D12_QUERY_HEAP_TYPE_VIDEO_DECODE_STATISTICS) row(D3D12_QUERY_HEAP_TYPE_COPY_QUEUE_TIMESTAMP) row(D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS1) \
    row(D3D12_QUERY_TYPE_OCCLUSION) row(D3D12_QUERY_TYPE_BINARY_OCCLUSION) row(D3D12_QUERY_TYPE_TIMESTAMP) row(D3D12_QUERY_TYPE_PIPELINE_STATISTICS) \
    row(D3D12_QUERY_TYPE_SO_STATISTICS_STREAM0) row(D3D12_QUERY_TYPE_SO_STATISTICS_STREAM1) row(D3D12_QUERY_TYPE_SO_STATISTICS_STREAM2) \
    row(D3D12_QUERY_TYPE_SO_STATISTICS_STREAM3) row(D3D12_QUERY_TYPE_VIDEO_DECODE_STATISTICS) row(D3D12_QUERY_TYPE_PIPELINE_STATISTICS1) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_NONE) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_MINIMIZE_MEMORY) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_CLONE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_COMPACT) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_VISUALIZATION_DECODE_FOR_TOOLS) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_SERIALIZE) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_DESERIALIZE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_COMPACTED_SIZE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_TOOLS_VISUALIZATION) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_SERIALIZATION) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_CURRENT_SIZE) \
    row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL) \
    row(D3D12_RAYTRACING_GEOMETRY_FLAG_NONE) row(D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE) \
    row(D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANYHIT_INVOCATION) row(D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES) \
    row(D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS) row(D3D12_RAYTRACING_INSTANCE_FLAG_NONE) \
    row(D3D12_RAYTRACING_INSTANCE_FLAG_TRIANGLE_CULL_DISABLE) row(D3D12_RAYTRACING_INSTANCE_FLAG_TRIANGLE_FRONT_COUNTERCLOCKWISE) \
    row(D3D12_RAYTRACING_INSTANCE_FLAG_FORCE_OPAQUE) row(D3D12_RAYTRACING_INSTANCE_FLAG_FORCE_NON_OPAQUE) row(D3D12_RAYTRACING_PIPELINE_FLAG_NONE) \
    row(D3D12_RAYTRACING_PIPELINE_FLAG_SKIP_TRIANGLES) row(D3D12_RAYTRACING_PIPELINE_FLAG_SKIP_PROCEDURAL_PRIMITIVES) \
    row(D3D12_RAYTRACING_TIER_NOT_SUPPORTED) row(D3D12_RAYTRACING_TIER_1_0) row(D3D12_RAYTRACING_TIER_1_1) row(D3D12_RAY_FLAG_NONE) \
    row(D3D12_RAY_FLAG_FORCE_OPAQUE) row(D3D12_RAY_FLAG_FORCE_NON_OPAQUE) row(D3D12_RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH) \
    row(D3D12_RAY_FLAG_SKIP_CLOSEST_HIT_SHADER) row(D3D12_RAY_FLAG_CULL_BACK_FACING_TRIANGLES) row(D3D12_RAY_FLAG_CULL_FRONT_FACING_TRIANGLES) \
    row(D3D12_RAY_FLAG_CULL_OPAQUE) row(D3D12_RAY_FLAG_CULL_NON_OPAQUE) row(D3D12_RAY_FLAG_SKIP_TRIANGLES) \
    row(D3D12_RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES) row(D3D12_RECREATE_AT_TIER_NOT_SUPPORTED) row(D3D12_RECREATE_AT_TIER_1) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_DISCARD) row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_PRESERVE) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_CLEAR) row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_NO_ACCESS) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_PRESERVE_LOCAL_RENDER) row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_PRESERVE_LOCAL_SRV) \
    row(D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE_PRESERVE_LOCAL_UAV) row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_DISCARD) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_PRESERVE) row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_RESOLVE) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_NO_ACCESS) row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_PRESERVE_LOCAL_RENDER) \
    row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_PRESERVE_LOCAL_SRV) row(D3D12_RENDER_PASS_ENDING_ACCESS_TYPE_PRESERVE_LOCAL_UAV) \
    row(D3D12_RENDER_PASS_FLAG_NONE) row(D3D12_RENDER_PASS_FLAG_ALLOW_UAV_WRITES) row(D3D12_RENDER_PASS_FLAG_SUSPENDING_PASS) \
    row(D3D12_RENDER_PASS_FLAG_RESUMING_PASS) row(D3D12_RENDER_PASS_FLAG_BIND_READ_ONLY_DEPTH) row(D3D12_RENDER_PASS_FLAG_BIND_READ_ONLY_STENCIL) \
    row(D3D12_RENDER_PASS_TIER_0) row(D3D12_RENDER_PASS_TIER_1) row(D3D12_RENDER_PASS_TIER_2) row(D3D12_RESIDENCY_FLAG_NONE) \
    row(D3D12_RESIDENCY_FLAG_DENY_OVERBUDGET) row(D3D12_RESIDENCY_PRIORITY_MINIMUM) row(D3D12_RESIDENCY_PRIORITY_LOW) \
    row(D3D12_RESIDENCY_PRIORITY_NORMAL) row(D3D12_RESIDENCY_PRIORITY_HIGH) row(D3D12_RESIDENCY_PRIORITY_MAXIMUM) row(D3D12_RESOLVE_MODE_DECOMPRESS) \
    row(D3D12_RESOLVE_MODE_MIN) row(D3D12_RESOLVE_MODE_MAX) row(D3D12_RESOLVE_MODE_AVERAGE) row(D3D12_RESOLVE_MODE_ENCODE_SAMPLER_FEEDBACK) \
    row(D3D12_RESOLVE_MODE_DECODE_SAMPLER_FEEDBACK) row(D3D12_RESOURCE_BARRIER_FLAG_NONE) row(D3D12_RESOURCE_BARRIER_FLAG_BEGIN_ONLY) \
    row(D3D12_RESOURCE_BARRIER_FLAG_END_ONLY) row(D3D12_RESOURCE_BARRIER_TYPE_TRANSITION) row(D3D12_RESOURCE_BARRIER_TYPE_ALIASING) \
    row(D3D12_RESOURCE_BARRIER_TYPE_UAV) row(D3D12_RESOURCE_BINDING_TIER_1) row(D3D12_RESOURCE_BINDING_TIER_2) row(D3D12_RESOURCE_BINDING_TIER_3) \
    row(D3D12_RESOURCE_DIMENSION_UNKNOWN) row(D3D12_RESOURCE_DIMENSION_BUFFER) row(D3D12_RESOURCE_DIMENSION_TEXTURE1D) \
    row(D3D12_RESOURCE_DIMENSION_TEXTURE2D) row(D3D12_RESOURCE_DIMENSION_TEXTURE3D) row(D3D12_RESOURCE_FLAG_NONE) \
    row(D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET) row(D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL) row(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) \
    row(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE) row(D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER) row(D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS) \
    row(D3D12_RESOURCE_FLAG_VIDEO_DECODE_REFERENCE_ONLY) row(D3D12_RESOURCE_FLAG_VIDEO_ENCODE_REFERENCE_ONLY) \
    row(D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE) row(D3D12_RESOURCE_HEAP_TIER_1) row(D3D12_RESOURCE_HEAP_TIER_2) \
    row(D3D12_RESOURCE_STATE_COMMON) row(D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER) row(D3D12_RESOURCE_STATE_INDEX_BUFFER) \
    row(D3D12_RESOURCE_STATE_RENDER_TARGET) row(D3D12_RESOURCE_STATE_UNORDERED_ACCESS) row(D3D12_RESOURCE_STATE_DEPTH_WRITE) \
    row(D3D12_RESOURCE_STATE_DEPTH_READ) row(D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE) row(D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE) \
    row(D3D12_RESOURCE_STATE_STREAM_OUT) row(D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT) row(D3D12_RESOURCE_STATE_COPY_DEST) \
    row(D3D12_RESOURCE_STATE_COPY_SOURCE) row(D3D12_RESOURCE_STATE_RESOLVE_DEST) row(D3D12_RESOURCE_STATE_RESOLVE_SOURCE) \
    row(D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE) row(D3D12_RESOURCE_STATE_SHADING_RATE_SOURCE) \
    row(D3D12_RESOURCE_STATE_RESERVED_INTERNAL_8000) row(D3D12_RESOURCE_STATE_RESERVED_INTERNAL_4000) \
    row(D3D12_RESOURCE_STATE_RESERVED_INTERNAL_100000) row(D3D12_RESOURCE_STATE_RESERVED_INTERNAL_40000000) \
    row(D3D12_RESOURCE_STATE_RESERVED_INTERNAL_80000000) row(D3D12_RESOURCE_STATE_GENERIC_READ) row(D3D12_RESOURCE_STATE_ALL_SHADER_RESOURCE) \
    row(D3D12_RESOURCE_STATE_PRESENT) row(D3D12_RESOURCE_STATE_PREDICATION) row(D3D12_RESOURCE_STATE_VIDEO_DECODE_READ) \
    row(D3D12_RESOURCE_STATE_VIDEO_DECODE_WRITE) row(D3D12_RESOURCE_STATE_VIDEO_PROCESS_READ) row(D3D12_RESOURCE_STATE_VIDEO_PROCESS_WRITE) \
    row(D3D12_RESOURCE_STATE_VIDEO_ENCODE_READ) row(D3D12_RESOURCE_STATE_VIDEO_ENCODE_WRITE) row(D3D12_RLDO_NONE) row(D3D12_RLDO_SUMMARY) \
    row(D3D12_RLDO_DETAIL) row(D3D12_RLDO_IGNORE_INTERNAL) row(D3D12_ROOT_DESCRIPTOR_FLAG_NONE) row(D3D12_ROOT_DESCRIPTOR_FLAG_DATA_VOLATILE) \
    row(D3D12_ROOT_DESCRIPTOR_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE) row(D3D12_ROOT_DESCRIPTOR_FLAG_DATA_STATIC) \
    row(D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE) row(D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS) row(D3D12_ROOT_PARAMETER_TYPE_CBV) \
    row(D3D12_ROOT_PARAMETER_TYPE_SRV) row(D3D12_ROOT_PARAMETER_TYPE_UAV) row(D3D12_ROOT_SIGNATURE_FLAG_NONE) \
    row(D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT) row(D3D12_ROOT_SIGNATURE_FLAG_DENY_VERTEX_SHADER_ROOT_ACCESS) \
    row(D3D12_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS) row(D3D12_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS) \
    row(D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS) row(D3D12_ROOT_SIGNATURE_FLAG_DENY_PIXEL_SHADER_ROOT_ACCESS) \
    row(D3D12_ROOT_SIGNATURE_FLAG_ALLOW_STREAM_OUTPUT) row(D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE) \
    row(D3D12_ROOT_SIGNATURE_FLAG_DENY_AMPLIFICATION_SHADER_ROOT_ACCESS) row(D3D12_ROOT_SIGNATURE_FLAG_DENY_MESH_SHADER_ROOT_ACCESS) \
    row(D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED) row(D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED) \
    row(D3D12_RTV_DIMENSION_UNKNOWN) row(D3D12_RTV_DIMENSION_BUFFER) row(D3D12_RTV_DIMENSION_TEXTURE1D) row(D3D12_RTV_DIMENSION_TEXTURE1DARRAY) \
    row(D3D12_RTV_DIMENSION_TEXTURE2D) row(D3D12_RTV_DIMENSION_TEXTURE2DARRAY) row(D3D12_RTV_DIMENSION_TEXTURE2DMS) \
    row(D3D12_RTV_DIMENSION_TEXTURE2DMSARRAY) row(D3D12_RTV_DIMENSION_TEXTURE3D) row(D3D12_SAMPLER_FEEDBACK_TIER_NOT_SUPPORTED) \
    row(D3D12_SAMPLER_FEEDBACK_TIER_0_9) row(D3D12_SAMPLER_FEEDBACK_TIER_1_0) row(D3D12_SAMPLER_FLAG_NONE) row(D3D12_SAMPLER_FLAG_UINT_BORDER_COLOR) \
    row(D3D12_SAMPLER_FLAG_NON_NORMALIZED_COORDINATES) row(D3D12_SERIALIZED_DATA_RAYTRACING_ACCELERATION_STRUCTURE) \
    row(D3D12_SET_WORK_GRAPH_FLAG_NONE) row(D3D12_SET_WORK_GRAPH_FLAG_INITIALIZE) row(D3D12_SHADER_CACHE_CONTROL_FLAG_DISABLE) \
    row(D3D12_SHADER_CACHE_CONTROL_FLAG_ENABLE) row(D3D12_SHADER_CACHE_CONTROL_FLAG_CLEAR) row(D3D12_SHADER_CACHE_FLAG_NONE) \
    row(D3D12_SHADER_CACHE_FLAG_DRIVER_VERSIONED) row(D3D12_SHADER_CACHE_FLAG_USE_WORKING_DIR) \
    row(D3D12_SHADER_CACHE_KIND_FLAG_IMPLICIT_D3D_CACHE_FOR_DRIVER) row(D3D12_SHADER_CACHE_KIND_FLAG_IMPLICIT_D3D_CONVERSIONS) \
    row(D3D12_SHADER_CACHE_KIND_FLAG_IMPLICIT_DRIVER_MANAGED) row(D3D12_SHADER_CACHE_KIND_FLAG_APPLICATION_MANAGED) \
    row(D3D12_SHADER_CACHE_MODE_MEMORY) row(D3D12_SHADER_CACHE_MODE_DISK) row(D3D12_SHADER_CACHE_SUPPORT_NONE) \
    row(D3D12_SHADER_CACHE_SUPPORT_SINGLE_PSO) row(D3D12_SHADER_CACHE_SUPPORT_LIBRARY) row(D3D12_SHADER_CACHE_SUPPORT_AUTOMATIC_INPROC_CACHE) \
    row(D3D12_SHADER_CACHE_SUPPORT_AUTOMATIC_DISK_CACHE) row(D3D12_SHADER_CACHE_SUPPORT_DRIVER_MANAGED_CACHE) \
    row(D3D12_SHADER_CACHE_SUPPORT_SHADER_CONTROL_CLEAR) row(D3D12_SHADER_CACHE_SUPPORT_SHADER_SESSION_DELETE) \
    row(D3D12_SHADER_COMPONENT_MAPPING_FROM_MEMORY_COMPONENT_0) row(D3D12_SHADER_COMPONENT_MAPPING_FROM_MEMORY_COMPONENT_1) \
    row(D3D12_SHADER_COMPONENT_MAPPING_FROM_MEMORY_COMPONENT_2) row(D3D12_SHADER_COMPONENT_MAPPING_FROM_MEMORY_COMPONENT_3) \
    row(D3D12_SHADER_COMPONENT_MAPPING_FORCE_VALUE_0) row(D3D12_SHADER_COMPONENT_MAPPING_FORCE_VALUE_1) row(D3D12_SHADER_MIN_PRECISION_SUPPORT_NONE) \
    row(D3D12_SHADER_MIN_PRECISION_SUPPORT_10_BIT) row(D3D12_SHADER_MIN_PRECISION_SUPPORT_16_BIT) row(D3D12_SHVER_PIXEL_SHADER) \
    row(D3D12_SHVER_VERTEX_SHADER) row(D3D12_SHVER_GEOMETRY_SHADER) row(D3D12_SHVER_HULL_SHADER) row(D3D12_SHVER_DOMAIN_SHADER) \
    row(D3D12_SHVER_COMPUTE_SHADER) row(D3D12_SHVER_LIBRARY) row(D3D12_SHVER_RAY_GENERATION_SHADER) row(D3D12_SHVER_INTERSECTION_SHADER) \
    row(D3D12_SHVER_ANY_HIT_SHADER) row(D3D12_SHVER_CLOSEST_HIT_SHADER) row(D3D12_SHVER_MISS_SHADER) row(D3D12_SHVER_CALLABLE_SHADER) \
    row(D3D12_SHVER_MESH_SHADER) row(D3D12_SHVER_AMPLIFICATION_SHADER) row(D3D12_SHVER_NODE_SHADER) row(D3D12_SHVER_RESERVED0) \
    row(D3D12_SHADER_VISIBILITY_ALL) row(D3D12_SHADER_VISIBILITY_VERTEX) row(D3D12_SHADER_VISIBILITY_HULL) row(D3D12_SHADER_VISIBILITY_DOMAIN) \
    row(D3D12_SHADER_VISIBILITY_GEOMETRY) row(D3D12_SHADER_VISIBILITY_PIXEL) row(D3D12_SHADER_VISIBILITY_AMPLIFICATION) \
    row(D3D12_SHADER_VISIBILITY_MESH) row(D3D12_SHADING_RATE_1X1) row(D3D12_SHADING_RATE_1X2) row(D3D12_SHADING_RATE_2X1) row(D3D12_SHADING_RATE_2X2) \
    row(D3D12_SHADING_RATE_2X4) row(D3D12_SHADING_RATE_4X2) row(D3D12_SHADING_RATE_4X4) row(D3D12_SHADING_RATE_COMBINER_PASSTHROUGH) \
    row(D3D12_SHADING_RATE_COMBINER_OVERRIDE) row(D3D12_SHADING_RATE_COMBINER_MIN) row(D3D12_SHADING_RATE_COMBINER_MAX) \
    row(D3D12_SHADING_RATE_COMBINER_SUM) row(D3D12_SHARED_RESOURCE_COMPATIBILITY_TIER_0) row(D3D12_SHARED_RESOURCE_COMPATIBILITY_TIER_1) \
    row(D3D12_SHARED_RESOURCE_COMPATIBILITY_TIER_2) row(D3D12_SRV_DIMENSION_UNKNOWN) row(D3D12_SRV_DIMENSION_BUFFER) \
    row(D3D12_SRV_DIMENSION_TEXTURE1D) row(D3D12_SRV_DIMENSION_TEXTURE1DARRAY) row(D3D12_SRV_DIMENSION_TEXTURE2D) \
    row(D3D12_SRV_DIMENSION_TEXTURE2DARRAY) row(D3D12_SRV_DIMENSION_TEXTURE2DMS) row(D3D12_SRV_DIMENSION_TEXTURE2DMSARRAY) \
    row(D3D12_SRV_DIMENSION_TEXTURE3D) row(D3D12_SRV_DIMENSION_TEXTURECUBE) row(D3D12_SRV_DIMENSION_TEXTURECUBEARRAY) \
    row(D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE) row(D3D12_STANDARD_MULTISAMPLE_PATTERN) row(D3D12_CENTER_MULTISAMPLE_PATTERN) \
    row(D3D12_STATE_OBJECT_FLAG_NONE) row(D3D12_STATE_OBJECT_FLAG_ALLOW_LOCAL_DEPENDENCIES_ON_EXTERNAL_DEFINITIONS) \
    row(D3D12_STATE_OBJECT_FLAG_ALLOW_EXTERNAL_DEPENDENCIES_ON_LOCAL_DEFINITIONS) row(D3D12_STATE_OBJECT_FLAG_ALLOW_STATE_OBJECT_ADDITIONS) \
    row(D3D12_STATE_OBJECT_TYPE_COLLECTION) row(D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE) row(D3D12_STATE_OBJECT_TYPE_EXECUTABLE) \
    row(D3D12_STATE_SUBOBJECT_TYPE_STATE_OBJECT_CONFIG) row(D3D12_STATE_SUBOBJECT_TYPE_GLOBAL_ROOT_SIGNATURE) \
    row(D3D12_STATE_SUBOBJECT_TYPE_LOCAL_ROOT_SIGNATURE) row(D3D12_STATE_SUBOBJECT_TYPE_NODE_MASK) row(D3D12_STATE_SUBOBJECT_TYPE_DXIL_LIBRARY) \
    row(D3D12_STATE_SUBOBJECT_TYPE_EXISTING_COLLECTION) row(D3D12_STATE_SUBOBJECT_TYPE_SUBOBJECT_TO_EXPORTS_ASSOCIATION) \
    row(D3D12_STATE_SUBOBJECT_TYPE_DXIL_SUBOBJECT_TO_EXPORTS_ASSOCIATION) row(D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_SHADER_CONFIG) \
    row(D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG) row(D3D12_STATE_SUBOBJECT_TYPE_HIT_GROUP) \
    row(D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG1) row(D3D12_STATE_SUBOBJECT_TYPE_WORK_GRAPH) \
    row(D3D12_STATE_SUBOBJECT_TYPE_STREAM_OUTPUT) row(D3D12_STATE_SUBOBJECT_TYPE_BLEND) row(D3D12_STATE_SUBOBJECT_TYPE_SAMPLE_MASK) \
    row(D3D12_STATE_SUBOBJECT_TYPE_RASTERIZER) row(D3D12_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL) row(D3D12_STATE_SUBOBJECT_TYPE_INPUT_LAYOUT) \
    row(D3D12_STATE_SUBOBJECT_TYPE_IB_STRIP_CUT_VALUE) row(D3D12_STATE_SUBOBJECT_TYPE_PRIMITIVE_TOPOLOGY) \
    row(D3D12_STATE_SUBOBJECT_TYPE_RENDER_TARGET_FORMATS) row(D3D12_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL_FORMAT) \
    row(D3D12_STATE_SUBOBJECT_TYPE_SAMPLE_DESC) row(D3D12_STATE_SUBOBJECT_TYPE_FLAGS) row(D3D12_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL1) \
    row(D3D12_STATE_SUBOBJECT_TYPE_VIEW_INSTANCING) row(D3D12_STATE_SUBOBJECT_TYPE_GENERIC_PROGRAM) row(D3D12_STATE_SUBOBJECT_TYPE_DEPTH_STENCIL2) \
    row(D3D12_STATE_SUBOBJECT_TYPE_MAX_VALID) row(D3D12_STATIC_BORDER_COLOR_TRANSPARENT_BLACK) row(D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK) \
    row(D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE) row(D3D12_STATIC_BORDER_COLOR_OPAQUE_BLACK_UINT) row(D3D12_STATIC_BORDER_COLOR_OPAQUE_WHITE_UINT) \
    row(D3D12_STENCIL_OP_KEEP) row(D3D12_STENCIL_OP_ZERO) row(D3D12_STENCIL_OP_REPLACE) row(D3D12_STENCIL_OP_INCR_SAT) row(D3D12_STENCIL_OP_DECR_SAT) \
    row(D3D12_STENCIL_OP_INVERT) row(D3D12_STENCIL_OP_INCR) row(D3D12_STENCIL_OP_DECR) row(D3D12_TEXTURE_ADDRESS_MODE_WRAP) \
    row(D3D12_TEXTURE_ADDRESS_MODE_MIRROR) row(D3D12_TEXTURE_ADDRESS_MODE_CLAMP) row(D3D12_TEXTURE_ADDRESS_MODE_BORDER) \
    row(D3D12_TEXTURE_ADDRESS_MODE_MIRROR_ONCE) row(D3D12_TEXTURE_BARRIER_FLAG_NONE) row(D3D12_TEXTURE_BARRIER_FLAG_DISCARD) \
    row(D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX) row(D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT) row(D3D12_TEXTURE_LAYOUT_UNKNOWN) \
    row(D3D12_TEXTURE_LAYOUT_ROW_MAJOR) row(D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE) row(D3D12_TEXTURE_LAYOUT_64KB_STANDARD_SWIZZLE) \
    row(D3D12_TILED_RESOURCES_TIER_NOT_SUPPORTED) row(D3D12_TILED_RESOURCES_TIER_1) row(D3D12_TILED_RESOURCES_TIER_2) \
    row(D3D12_TILED_RESOURCES_TIER_3) row(D3D12_TILED_RESOURCES_TIER_4) row(D3D12_TILE_COPY_FLAG_NONE) row(D3D12_TILE_COPY_FLAG_NO_HAZARD) \
    row(D3D12_TILE_COPY_FLAG_LINEAR_BUFFER_TO_SWIZZLED_TILED_RESOURCE) row(D3D12_TILE_COPY_FLAG_SWIZZLED_TILED_RESOURCE_TO_LINEAR_BUFFER) \
    row(D3D12_TILE_MAPPING_FLAG_NONE) row(D3D12_TILE_MAPPING_FLAG_NO_HAZARD) row(D3D12_TILE_RANGE_FLAG_NONE) row(D3D12_TILE_RANGE_FLAG_NULL) \
    row(D3D12_TILE_RANGE_FLAG_SKIP) row(D3D12_TILE_RANGE_FLAG_REUSE_SINGLE_TILE) row(D3D12_TRI_STATE_UNKNOWN) row(D3D12_TRI_STATE_FALSE) \
    row(D3D12_TRI_STATE_TRUE) row(D3D12_UAV_DIMENSION_UNKNOWN) row(D3D12_UAV_DIMENSION_BUFFER) row(D3D12_UAV_DIMENSION_TEXTURE1D) \
    row(D3D12_UAV_DIMENSION_TEXTURE1DARRAY) row(D3D12_UAV_DIMENSION_TEXTURE2D) row(D3D12_UAV_DIMENSION_TEXTURE2DARRAY) \
    row(D3D12_UAV_DIMENSION_TEXTURE2DMS) row(D3D12_UAV_DIMENSION_TEXTURE2DMSARRAY) row(D3D12_UAV_DIMENSION_TEXTURE3D) \
    row(D3D12_VARIABLE_SHADING_RATE_TIER_NOT_SUPPORTED) row(D3D12_VARIABLE_SHADING_RATE_TIER_1) row(D3D12_VARIABLE_SHADING_RATE_TIER_2) \
    row(D3D12_VIEW_INSTANCING_FLAG_NONE) row(D3D12_VIEW_INSTANCING_FLAG_ENABLE_VIEW_INSTANCE_MASKING) row(D3D12_VIEW_INSTANCING_TIER_NOT_SUPPORTED) \
    row(D3D12_VIEW_INSTANCING_TIER_1) row(D3D12_VIEW_INSTANCING_TIER_2) row(D3D12_VIEW_INSTANCING_TIER_3) row(D3D12_WAVE_MMA_TIER_NOT_SUPPORTED) \
    row(D3D12_WAVE_MMA_TIER_1_0) row(D3D12_WORK_GRAPHS_TIER_NOT_SUPPORTED) row(D3D12_WORK_GRAPHS_TIER_1_0) row(D3D12_WORK_GRAPH_FLAG_NONE) \
    row(D3D12_WORK_GRAPH_FLAG_INCLUDE_ALL_AVAILABLE_NODES) row(D3D12_WRITEBUFFERIMMEDIATE_MODE_DEFAULT) row(D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_IN) \
    row(D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_OUT) row(D3D_ROOT_SIGNATURE_VERSION_1) row(D3D_ROOT_SIGNATURE_VERSION_1_0) \
    row(D3D_ROOT_SIGNATURE_VERSION_1_1) row(D3D_ROOT_SIGNATURE_VERSION_1_2) row(D3D_SHADER_MODEL_NONE) row(D3D_SHADER_MODEL_5_1) \
    row(D3D_SHADER_MODEL_6_0) row(D3D_SHADER_MODEL_6_1) row(D3D_SHADER_MODEL_6_2) row(D3D_SHADER_MODEL_6_3) row(D3D_SHADER_MODEL_6_4) \
    row(D3D_SHADER_MODEL_6_5) row(D3D_SHADER_MODEL_6_6) row(D3D_SHADER_MODEL_6_7) row(D3D_SHADER_MODEL_6_8) row(D3D_SHADER_MODEL_6_9) \
    row(D3D_HIGHEST_SHADER_MODEL) row(D3D12_16BIT_INDEX_STRIP_CUT_VALUE) row(D3D12_32BIT_INDEX_STRIP_CUT_VALUE) row(D3D12_8BIT_INDEX_STRIP_CUT_VALUE) \
    row(D3D12_ANISOTROPIC_FILTERING_BIT) row(D3D12_APPEND_ALIGNED_ELEMENT) row(D3D12_ARRAY_AXIS_ADDRESS_RANGE_BIT_COUNT) \
    row(D3D12_CLIP_OR_CULL_DISTANCE_COUNT) row(D3D12_CLIP_OR_CULL_DISTANCE_ELEMENT_COUNT) row(D3D12_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT) \
    row(D3D12_COMMONSHADER_CONSTANT_BUFFER_COMPONENTS) row(D3D12_COMMONSHADER_CONSTANT_BUFFER_COMPONENT_BIT_COUNT) \
    row(D3D12_COMMONSHADER_CONSTANT_BUFFER_HW_SLOT_COUNT) row(D3D12_COMMONSHADER_CONSTANT_BUFFER_PARTIAL_UPDATE_EXTENTS_BYTE_ALIGNMENT) \
    row(D3D12_COMMONSHADER_CONSTANT_BUFFER_REGISTER_COMPONENTS) row(D3D12_COMMONSHADER_CONSTANT_BUFFER_REGISTER_COUNT) \
    row(D3D12_COMMONSHADER_CONSTANT_BUFFER_REGISTER_READS_PER_INST) row(D3D12_COMMONSHADER_CONSTANT_BUFFER_REGISTER_READ_PORTS) \
    row(D3D12_COMMONSHADER_FLOWCONTROL_NESTING_LIMIT) row(D3D12_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_COMPONENTS) \
    row(D3D12_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_COUNT) row(D3D12_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_READS_PER_INST) \
    row(D3D12_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_READ_PORTS) row(D3D12_COMMONSHADER_IMMEDIATE_VALUE_COMPONENT_BIT_COUNT) \
    row(D3D12_COMMONSHADER_INPUT_RESOURCE_REGISTER_COMPONENTS) row(D3D12_COMMONSHADER_INPUT_RESOURCE_REGISTER_COUNT) \
    row(D3D12_COMMONSHADER_INPUT_RESOURCE_REGISTER_READS_PER_INST) row(D3D12_COMMONSHADER_INPUT_RESOURCE_REGISTER_READ_PORTS) \
    row(D3D12_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT) row(D3D12_COMMONSHADER_SAMPLER_REGISTER_COMPONENTS) \
    row(D3D12_COMMONSHADER_SAMPLER_REGISTER_COUNT) row(D3D12_COMMONSHADER_SAMPLER_REGISTER_READS_PER_INST) \
    row(D3D12_COMMONSHADER_SAMPLER_REGISTER_READ_PORTS) row(D3D12_COMMONSHADER_SAMPLER_SLOT_COUNT) row(D3D12_COMMONSHADER_SUBROUTINE_NESTING_LIMIT) \
    row(D3D12_COMMONSHADER_TEMP_REGISTER_COMPONENTS) row(D3D12_COMMONSHADER_TEMP_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_COMMONSHADER_TEMP_REGISTER_COUNT) row(D3D12_COMMONSHADER_TEMP_REGISTER_READS_PER_INST) row(D3D12_COMMONSHADER_TEMP_REGISTER_READ_PORTS) \
    row(D3D12_COMMONSHADER_TEXCOORD_RANGE_REDUCTION_MAX) row(D3D12_COMMONSHADER_TEXCOORD_RANGE_REDUCTION_MIN) \
    row(D3D12_COMMONSHADER_TEXEL_OFFSET_MAX_NEGATIVE) row(D3D12_COMMONSHADER_TEXEL_OFFSET_MAX_POSITIVE) \
    row(D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT) row(D3D12_CS_4_X_BUCKET00_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET00_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET01_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET01_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET02_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET02_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET03_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET03_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET04_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET04_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET05_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET05_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET06_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET06_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET07_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET07_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET08_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET08_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET09_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET09_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET10_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET10_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET11_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET11_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET12_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET12_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET13_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET13_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET14_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET14_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_BUCKET15_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) \
    row(D3D12_CS_4_X_BUCKET15_MAX_NUM_THREADS_PER_GROUP) row(D3D12_CS_4_X_DISPATCH_MAX_THREAD_GROUPS_IN_Z_DIMENSION) \
    row(D3D12_CS_4_X_RAW_UAV_BYTE_ALIGNMENT) row(D3D12_CS_4_X_THREAD_GROUP_MAX_THREADS_PER_GROUP) row(D3D12_CS_4_X_THREAD_GROUP_MAX_X) \
    row(D3D12_CS_4_X_THREAD_GROUP_MAX_Y) row(D3D12_CS_4_X_UAV_REGISTER_COUNT) row(D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION) \
    row(D3D12_CS_TGSM_REGISTER_COUNT) row(D3D12_CS_TGSM_REGISTER_READS_PER_INST) row(D3D12_CS_TGSM_RESOURCE_REGISTER_COMPONENTS) \
    row(D3D12_CS_TGSM_RESOURCE_REGISTER_READ_PORTS) row(D3D12_CS_THREADGROUPID_REGISTER_COMPONENTS) row(D3D12_CS_THREADGROUPID_REGISTER_COUNT) \
    row(D3D12_CS_THREADIDINGROUPFLATTENED_REGISTER_COMPONENTS) row(D3D12_CS_THREADIDINGROUPFLATTENED_REGISTER_COUNT) \
    row(D3D12_CS_THREADIDINGROUP_REGISTER_COMPONENTS) row(D3D12_CS_THREADIDINGROUP_REGISTER_COUNT) row(D3D12_CS_THREADID_REGISTER_COMPONENTS) \
    row(D3D12_CS_THREADID_REGISTER_COUNT) row(D3D12_CS_THREAD_GROUP_MAX_THREADS_PER_GROUP) row(D3D12_CS_THREAD_GROUP_MAX_X) \
    row(D3D12_CS_THREAD_GROUP_MAX_Y) row(D3D12_CS_THREAD_GROUP_MAX_Z) row(D3D12_CS_THREAD_GROUP_MIN_X) row(D3D12_CS_THREAD_GROUP_MIN_Y) \
    row(D3D12_CS_THREAD_GROUP_MIN_Z) row(D3D12_CS_THREAD_LOCAL_TEMP_REGISTER_POOL) row(D3D12_DEFAULT_BLEND_FACTOR_ALPHA) \
    row(D3D12_DEFAULT_BLEND_FACTOR_BLUE) row(D3D12_DEFAULT_BLEND_FACTOR_GREEN) row(D3D12_DEFAULT_BLEND_FACTOR_RED) \
    row(D3D12_DEFAULT_BORDER_COLOR_COMPONENT) row(D3D12_DEFAULT_DEPTH_BIAS) row(D3D12_DEFAULT_DEPTH_BIAS_CLAMP) row(D3D12_DEFAULT_MAX_ANISOTROPY) \
    row(D3D12_DEFAULT_MIP_LOD_BIAS) row(D3D12_DEFAULT_MSAA_RESOURCE_PLACEMENT_ALIGNMENT) row(D3D12_DEFAULT_RENDER_TARGET_ARRAY_INDEX) \
    row(D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT) row(D3D12_DEFAULT_SAMPLE_MASK) row(D3D12_DEFAULT_SCISSOR_ENDX) row(D3D12_DEFAULT_SCISSOR_ENDY) \
    row(D3D12_DEFAULT_SCISSOR_STARTX) row(D3D12_DEFAULT_SCISSOR_STARTY) row(D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING) \
    row(D3D12_DEFAULT_SLOPE_SCALED_DEPTH_BIAS) row(D3D12_DEFAULT_STENCIL_READ_MASK) row(D3D12_DEFAULT_STENCIL_REFERENCE) \
    row(D3D12_DEFAULT_STENCIL_WRITE_MASK) row(D3D12_DEFAULT_VIEWPORT_AND_SCISSORRECT_INDEX) row(D3D12_DEFAULT_VIEWPORT_HEIGHT) \
    row(D3D12_DEFAULT_VIEWPORT_MAX_DEPTH) row(D3D12_DEFAULT_VIEWPORT_MIN_DEPTH) row(D3D12_DEFAULT_VIEWPORT_TOPLEFTX) \
    row(D3D12_DEFAULT_VIEWPORT_TOPLEFTY) row(D3D12_DEFAULT_VIEWPORT_WIDTH) row(D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND) \
    row(D3D12_DRIVER_RESERVED_REGISTER_SPACE_VALUES_END) row(D3D12_DRIVER_RESERVED_REGISTER_SPACE_VALUES_START) \
    row(D3D12_DS_INPUT_CONTROL_POINTS_MAX_TOTAL_SCALARS) row(D3D12_DS_INPUT_CONTROL_POINT_REGISTER_COMPONENTS) \
    row(D3D12_DS_INPUT_CONTROL_POINT_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_DS_INPUT_CONTROL_POINT_REGISTER_COUNT) \
    row(D3D12_DS_INPUT_CONTROL_POINT_REGISTER_READS_PER_INST) row(D3D12_DS_INPUT_CONTROL_POINT_REGISTER_READ_PORTS) \
    row(D3D12_DS_INPUT_DOMAIN_POINT_REGISTER_COMPONENTS) row(D3D12_DS_INPUT_DOMAIN_POINT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_DS_INPUT_DOMAIN_POINT_REGISTER_COUNT) row(D3D12_DS_INPUT_DOMAIN_POINT_REGISTER_READS_PER_INST) \
    row(D3D12_DS_INPUT_DOMAIN_POINT_REGISTER_READ_PORTS) row(D3D12_DS_INPUT_PATCH_CONSTANT_REGISTER_COMPONENTS) \
    row(D3D12_DS_INPUT_PATCH_CONSTANT_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_DS_INPUT_PATCH_CONSTANT_REGISTER_COUNT) \
    row(D3D12_DS_INPUT_PATCH_CONSTANT_REGISTER_READS_PER_INST) row(D3D12_DS_INPUT_PATCH_CONSTANT_REGISTER_READ_PORTS) \
    row(D3D12_DS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENTS) row(D3D12_DS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_DS_INPUT_PRIMITIVE_ID_REGISTER_COUNT) row(D3D12_DS_INPUT_PRIMITIVE_ID_REGISTER_READS_PER_INST) \
    row(D3D12_DS_INPUT_PRIMITIVE_ID_REGISTER_READ_PORTS) row(D3D12_DS_OUTPUT_REGISTER_COMPONENTS) row(D3D12_DS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_DS_OUTPUT_REGISTER_COUNT) row(D3D12_FILTER_REDUCTION_TYPE_MASK) row(D3D12_FILTER_REDUCTION_TYPE_SHIFT) row(D3D12_FILTER_TYPE_MASK) \
    row(D3D12_FLOAT16_FUSED_TOLERANCE_IN_ULP) row(D3D12_FLOAT32_MAX) row(D3D12_FLOAT32_TO_INTEGER_TOLERANCE_IN_ULP) \
    row(D3D12_FLOAT_TO_SRGB_EXPONENT_DENOMINATOR) row(D3D12_FLOAT_TO_SRGB_EXPONENT_NUMERATOR) row(D3D12_FLOAT_TO_SRGB_OFFSET) \
    row(D3D12_FLOAT_TO_SRGB_SCALE_1) row(D3D12_FLOAT_TO_SRGB_SCALE_2) row(D3D12_FLOAT_TO_SRGB_THRESHOLD) row(D3D12_FTOI_INSTRUCTION_MAX_INPUT) \
    row(D3D12_FTOI_INSTRUCTION_MIN_INPUT) row(D3D12_FTOU_INSTRUCTION_MAX_INPUT) row(D3D12_FTOU_INSTRUCTION_MIN_INPUT) \
    row(D3D12_GS_INPUT_INSTANCE_ID_READS_PER_INST) row(D3D12_GS_INPUT_INSTANCE_ID_READ_PORTS) row(D3D12_GS_INPUT_INSTANCE_ID_REGISTER_COMPONENTS) \
    row(D3D12_GS_INPUT_INSTANCE_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_GS_INPUT_INSTANCE_ID_REGISTER_COUNT) \
    row(D3D12_GS_INPUT_PRIM_CONST_REGISTER_COMPONENTS) row(D3D12_GS_INPUT_PRIM_CONST_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_GS_INPUT_PRIM_CONST_REGISTER_COUNT) row(D3D12_GS_INPUT_PRIM_CONST_REGISTER_READS_PER_INST) \
    row(D3D12_GS_INPUT_PRIM_CONST_REGISTER_READ_PORTS) row(D3D12_GS_INPUT_REGISTER_COMPONENTS) row(D3D12_GS_INPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_GS_INPUT_REGISTER_COUNT) row(D3D12_GS_INPUT_REGISTER_READS_PER_INST) row(D3D12_GS_INPUT_REGISTER_READ_PORTS) \
    row(D3D12_GS_INPUT_REGISTER_VERTICES) row(D3D12_GS_MAX_INSTANCE_COUNT) row(D3D12_GS_MAX_OUTPUT_VERTEX_COUNT_ACROSS_INSTANCES) \
    row(D3D12_GS_OUTPUT_ELEMENTS) row(D3D12_GS_OUTPUT_REGISTER_COMPONENTS) row(D3D12_GS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_GS_OUTPUT_REGISTER_COUNT) row(D3D12_HS_CONTROL_POINT_PHASE_INPUT_REGISTER_COUNT) row(D3D12_HS_CONTROL_POINT_PHASE_OUTPUT_REGISTER_COUNT) \
    row(D3D12_HS_CONTROL_POINT_REGISTER_COMPONENTS) row(D3D12_HS_CONTROL_POINT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_HS_CONTROL_POINT_REGISTER_READS_PER_INST) row(D3D12_HS_CONTROL_POINT_REGISTER_READ_PORTS) \
    row(D3D12_HS_FORK_PHASE_INSTANCE_COUNT_UPPER_BOUND) row(D3D12_HS_INPUT_FORK_INSTANCE_ID_REGISTER_COMPONENTS) \
    row(D3D12_HS_INPUT_FORK_INSTANCE_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_HS_INPUT_FORK_INSTANCE_ID_REGISTER_COUNT) \
    row(D3D12_HS_INPUT_FORK_INSTANCE_ID_REGISTER_READS_PER_INST) row(D3D12_HS_INPUT_FORK_INSTANCE_ID_REGISTER_READ_PORTS) \
    row(D3D12_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_COMPONENTS) row(D3D12_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_COUNT) row(D3D12_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_READS_PER_INST) \
    row(D3D12_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_READ_PORTS) row(D3D12_HS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENTS) \
    row(D3D12_HS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_HS_INPUT_PRIMITIVE_ID_REGISTER_COUNT) \
    row(D3D12_HS_INPUT_PRIMITIVE_ID_REGISTER_READS_PER_INST) row(D3D12_HS_INPUT_PRIMITIVE_ID_REGISTER_READ_PORTS) \
    row(D3D12_HS_JOIN_PHASE_INSTANCE_COUNT_UPPER_BOUND) row(D3D12_HS_MAXTESSFACTOR_LOWER_BOUND) row(D3D12_HS_MAXTESSFACTOR_UPPER_BOUND) \
    row(D3D12_HS_OUTPUT_CONTROL_POINTS_MAX_TOTAL_SCALARS) row(D3D12_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_COMPONENTS) \
    row(D3D12_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_COUNT) \
    row(D3D12_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_READS_PER_INST) row(D3D12_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_READ_PORTS) \
    row(D3D12_HS_OUTPUT_PATCH_CONSTANT_REGISTER_COMPONENTS) row(D3D12_HS_OUTPUT_PATCH_CONSTANT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_HS_OUTPUT_PATCH_CONSTANT_REGISTER_COUNT) row(D3D12_HS_OUTPUT_PATCH_CONSTANT_REGISTER_READS_PER_INST) \
    row(D3D12_HS_OUTPUT_PATCH_CONSTANT_REGISTER_READ_PORTS) row(D3D12_HS_OUTPUT_PATCH_CONSTANT_REGISTER_SCALAR_COMPONENTS) \
    row(D3D12_IA_DEFAULT_INDEX_BUFFER_OFFSET_IN_BYTES) row(D3D12_IA_DEFAULT_PRIMITIVE_TOPOLOGY) row(D3D12_IA_DEFAULT_VERTEX_BUFFER_OFFSET_IN_BYTES) \
    row(D3D12_IA_INDEX_INPUT_RESOURCE_SLOT_COUNT) row(D3D12_IA_INSTANCE_ID_BIT_COUNT) row(D3D12_IA_INTEGER_ARITHMETIC_BIT_COUNT) \
    row(D3D12_IA_PATCH_MAX_CONTROL_POINT_COUNT) row(D3D12_IA_PRIMITIVE_ID_BIT_COUNT) row(D3D12_IA_VERTEX_ID_BIT_COUNT) \
    row(D3D12_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT) row(D3D12_IA_VERTEX_INPUT_STRUCTURE_ELEMENTS_COMPONENTS) \
    row(D3D12_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT) row(D3D12_INFO_QUEUE_DEFAULT_MESSAGE_COUNT_LIMIT) row(D3D12_INTEGER_DIVIDE_BY_ZERO_QUOTIENT) \
    row(D3D12_INTEGER_DIVIDE_BY_ZERO_REMAINDER) row(D3D12_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL) row(D3D12_KEEP_UNORDERED_ACCESS_VIEWS) \
    row(D3D12_LINEAR_GAMMA) row(D3D12_MAG_FILTER_SHIFT) row(D3D12_MAJOR_VERSION) row(D3D12_MAX_BORDER_COLOR_COMPONENT) row(D3D12_MAX_DEPTH) \
    row(D3D12_MAX_LIVE_STATIC_SAMPLERS) row(D3D12_MAX_MAXANISOTROPY) row(D3D12_MAX_MULTISAMPLE_SAMPLE_COUNT) row(D3D12_MAX_POSITION_VALUE) \
    row(D3D12_MAX_ROOT_COST) row(D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_1) row(D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_2) \
    row(D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE) row(D3D12_MAX_TEXTURE_DIMENSION_2_TO_EXP) row(D3D12_MAX_VIEW_INSTANCE_COUNT) \
    row(D3D12_MINOR_VERSION) row(D3D12_MIN_BORDER_COLOR_COMPONENT) row(D3D12_MIN_DEPTH) row(D3D12_MIN_FILTER_SHIFT) row(D3D12_MIN_MAXANISOTROPY) \
    row(D3D12_MIP_FILTER_SHIFT) row(D3D12_MIP_LOD_BIAS_MAX) row(D3D12_MIP_LOD_BIAS_MIN) row(D3D12_MIP_LOD_FRACTIONAL_BIT_COUNT) \
    row(D3D12_MIP_LOD_RANGE_BIT_COUNT) row(D3D12_MULTISAMPLE_ANTIALIAS_LINE_WIDTH) row(D3D12_NONSAMPLE_FETCH_OUT_OF_RANGE_ACCESS_RESULT) \
    row(D3D12_OS_RESERVED_REGISTER_SPACE_VALUES_END) row(D3D12_OS_RESERVED_REGISTER_SPACE_VALUES_START) row(D3D12_PACKED_TILE) \
    row(D3D12_PIXEL_ADDRESS_RANGE_BIT_COUNT) row(D3D12_PREVIEW_SDK_VERSION) row(D3D12_PRE_SCISSOR_PIXEL_ADDRESS_RANGE_BIT_COUNT) \
    row(D3D12_PS_CS_UAV_REGISTER_COMPONENTS) row(D3D12_PS_CS_UAV_REGISTER_COUNT) row(D3D12_PS_CS_UAV_REGISTER_READS_PER_INST) \
    row(D3D12_PS_CS_UAV_REGISTER_READ_PORTS) row(D3D12_PS_FRONTFACING_DEFAULT_VALUE) row(D3D12_PS_FRONTFACING_FALSE_VALUE) \
    row(D3D12_PS_FRONTFACING_TRUE_VALUE) row(D3D12_PS_INPUT_REGISTER_COMPONENTS) row(D3D12_PS_INPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_PS_INPUT_REGISTER_COUNT) row(D3D12_PS_INPUT_REGISTER_READS_PER_INST) row(D3D12_PS_INPUT_REGISTER_READ_PORTS) \
    row(D3D12_PS_LEGACY_PIXEL_CENTER_FRACTIONAL_COMPONENT) row(D3D12_PS_OUTPUT_DEPTH_REGISTER_COMPONENTS) \
    row(D3D12_PS_OUTPUT_DEPTH_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_PS_OUTPUT_DEPTH_REGISTER_COUNT) row(D3D12_PS_OUTPUT_MASK_REGISTER_COMPONENTS) \
    row(D3D12_PS_OUTPUT_MASK_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_PS_OUTPUT_MASK_REGISTER_COUNT) row(D3D12_PS_OUTPUT_REGISTER_COMPONENTS) \
    row(D3D12_PS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_PS_OUTPUT_REGISTER_COUNT) row(D3D12_PS_PIXEL_CENTER_FRACTIONAL_COMPONENT) \
    row(D3D12_RAW_UAV_SRV_BYTE_ALIGNMENT) row(D3D12_RAYTRACING_AABB_BYTE_ALIGNMENT) row(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT) \
    row(D3D12_RAYTRACING_INSTANCE_DESCS_BYTE_ALIGNMENT) row(D3D12_RAYTRACING_MAX_ATTRIBUTE_SIZE_IN_BYTES) \
    row(D3D12_RAYTRACING_MAX_DECLARABLE_TRACE_RECURSION_DEPTH) row(D3D12_RAYTRACING_MAX_GEOMETRIES_PER_BOTTOM_LEVEL_ACCELERATION_STRUCTURE) \
    row(D3D12_RAYTRACING_MAX_INSTANCES_PER_TOP_LEVEL_ACCELERATION_STRUCTURE) \
    row(D3D12_RAYTRACING_MAX_PRIMITIVES_PER_BOTTOM_LEVEL_ACCELERATION_STRUCTURE) row(D3D12_RAYTRACING_MAX_RAY_GENERATION_SHADER_THREADS) \
    row(D3D12_RAYTRACING_MAX_SHADER_RECORD_STRIDE) row(D3D12_RAYTRACING_SHADER_RECORD_BYTE_ALIGNMENT) \
    row(D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT) row(D3D12_RAYTRACING_TRANSFORM3X4_BYTE_ALIGNMENT) row(D3D12_REQ_BLEND_OBJECT_COUNT_PER_DEVICE) \
    row(D3D12_REQ_BUFFER_RESOURCE_TEXEL_COUNT_2_TO_EXP) row(D3D12_REQ_CONSTANT_BUFFER_ELEMENT_COUNT) \
    row(D3D12_REQ_DEPTH_STENCIL_OBJECT_COUNT_PER_DEVICE) row(D3D12_REQ_DRAWINDEXED_INDEX_COUNT_2_TO_EXP) row(D3D12_REQ_DRAW_VERTEX_COUNT_2_TO_EXP) \
    row(D3D12_REQ_FILTERING_HW_ADDRESSABLE_RESOURCE_DIMENSION) row(D3D12_REQ_GS_INVOCATION_32BIT_OUTPUT_COMPONENT_LIMIT) \
    row(D3D12_REQ_IMMEDIATE_CONSTANT_BUFFER_ELEMENT_COUNT) row(D3D12_REQ_MAXANISOTROPY) row(D3D12_REQ_MIP_LEVELS) \
    row(D3D12_REQ_MULTI_ELEMENT_STRUCTURE_SIZE_IN_BYTES) row(D3D12_REQ_RASTERIZER_OBJECT_COUNT_PER_DEVICE) \
    row(D3D12_REQ_RENDER_TO_BUFFER_WINDOW_WIDTH) row(D3D12_REQ_RESOURCE_SIZE_IN_MEGABYTES_EXPRESSION_A_TERM) \
    row(D3D12_REQ_RESOURCE_SIZE_IN_MEGABYTES_EXPRESSION_B_TERM) row(D3D12_REQ_RESOURCE_SIZE_IN_MEGABYTES_EXPRESSION_C_TERM) \
    row(D3D12_REQ_RESOURCE_VIEW_COUNT_PER_DEVICE_2_TO_EXP) row(D3D12_REQ_SAMPLER_OBJECT_COUNT_PER_DEVICE) row(D3D12_REQ_SUBRESOURCES) \
    row(D3D12_REQ_TEXTURE1D_ARRAY_AXIS_DIMENSION) row(D3D12_REQ_TEXTURE1D_U_DIMENSION) row(D3D12_REQ_TEXTURE2D_ARRAY_AXIS_DIMENSION) \
    row(D3D12_REQ_TEXTURE2D_U_OR_V_DIMENSION) row(D3D12_REQ_TEXTURE3D_U_V_OR_W_DIMENSION) row(D3D12_REQ_TEXTURECUBE_DIMENSION) \
    row(D3D12_RESINFO_INSTRUCTION_MISSING_COMPONENT_RETVAL) row(D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES) row(D3D12_RS_SET_SHADING_RATE_COMBINER_COUNT) \
    row(D3D12_SDK_VERSION) row(D3D12_SHADER_COMPONENT_MAPPING_ALWAYS_SET_BIT_AVOIDING_ZEROMEM_MISTAKES) row(D3D12_SHADER_COMPONENT_MAPPING_MASK) \
    row(D3D12_SHADER_COMPONENT_MAPPING_SHIFT) row(D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES) row(D3D12_SHADER_MAJOR_VERSION) \
    row(D3D12_SHADER_MAX_INSTANCES) row(D3D12_SHADER_MAX_INTERFACES) row(D3D12_SHADER_MAX_INTERFACE_CALL_SITES) row(D3D12_SHADER_MAX_TYPES) \
    row(D3D12_SHADER_MINOR_VERSION) row(D3D12_SHADING_RATE_VALID_MASK) row(D3D12_SHADING_RATE_X_AXIS_SHIFT) row(D3D12_SHIFT_INSTRUCTION_PAD_VALUE) \
    row(D3D12_SHIFT_INSTRUCTION_SHIFT_VALUE_BIT_COUNT) row(D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT) row(D3D12_SMALL_MSAA_RESOURCE_PLACEMENT_ALIGNMENT) \
    row(D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT) row(D3D12_SO_BUFFER_MAX_STRIDE_IN_BYTES) row(D3D12_SO_BUFFER_MAX_WRITE_WINDOW_IN_BYTES) \
    row(D3D12_SO_BUFFER_SLOT_COUNT) row(D3D12_SO_DDI_REGISTER_INDEX_DENOTING_GAP) row(D3D12_SO_NO_RASTERIZED_STREAM) \
    row(D3D12_SO_OUTPUT_COMPONENT_COUNT) row(D3D12_SO_STREAM_COUNT) row(D3D12_SPEC_DATE_DAY) row(D3D12_SPEC_DATE_MONTH) row(D3D12_SPEC_DATE_YEAR) \
    row(D3D12_SPEC_VERSION) row(D3D12_SRGB_GAMMA) row(D3D12_SRGB_TO_FLOAT_DENOMINATOR_1) row(D3D12_SRGB_TO_FLOAT_DENOMINATOR_2) \
    row(D3D12_SRGB_TO_FLOAT_EXPONENT) row(D3D12_SRGB_TO_FLOAT_OFFSET) row(D3D12_SRGB_TO_FLOAT_THRESHOLD) row(D3D12_SRGB_TO_FLOAT_TOLERANCE_IN_ULP) \
    row(D3D12_STANDARD_COMPONENT_BIT_COUNT) row(D3D12_STANDARD_COMPONENT_BIT_COUNT_DOUBLED) \
    row(D3D12_STANDARD_MAXIMUM_ELEMENT_ALIGNMENT_BYTE_MULTIPLE) row(D3D12_STANDARD_PIXEL_COMPONENT_COUNT) row(D3D12_STANDARD_PIXEL_ELEMENT_COUNT) \
    row(D3D12_STANDARD_VECTOR_SIZE) row(D3D12_STANDARD_VERTEX_ELEMENT_COUNT) row(D3D12_STANDARD_VERTEX_TOTAL_COMPONENT_COUNT) \
    row(D3D12_SUBPIXEL_FRACTIONAL_BIT_COUNT) row(D3D12_SUBTEXEL_FRACTIONAL_BIT_COUNT) row(D3D12_SYSTEM_RESERVED_REGISTER_SPACE_VALUES_END) \
    row(D3D12_SYSTEM_RESERVED_REGISTER_SPACE_VALUES_START) row(D3D12_TESSELLATOR_MAX_EVEN_TESSELLATION_FACTOR) \
    row(D3D12_TESSELLATOR_MAX_ISOLINE_DENSITY_TESSELLATION_FACTOR) row(D3D12_TESSELLATOR_MAX_ODD_TESSELLATION_FACTOR) \
    row(D3D12_TESSELLATOR_MAX_TESSELLATION_FACTOR) row(D3D12_TESSELLATOR_MIN_EVEN_TESSELLATION_FACTOR) \
    row(D3D12_TESSELLATOR_MIN_ISOLINE_DENSITY_TESSELLATION_FACTOR) row(D3D12_TESSELLATOR_MIN_ODD_TESSELLATION_FACTOR) \
    row(D3D12_TEXEL_ADDRESS_RANGE_BIT_COUNT) row(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT) row(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT) \
    row(D3D12_TILED_RESOURCE_TILE_SIZE_IN_BYTES) row(D3D12_TRACKED_WORKLOAD_MAX_INSTANCES) row(D3D12_UAV_COUNTER_PLACEMENT_ALIGNMENT) \
    row(D3D12_UAV_SLOT_COUNT) row(D3D12_UNBOUND_MEMORY_ACCESS_RESULT) row(D3D12_VIDEO_DECODE_MAX_ARGUMENTS) \
    row(D3D12_VIDEO_DECODE_MAX_HISTOGRAM_COMPONENTS) row(D3D12_VIDEO_DECODE_MIN_BITSTREAM_OFFSET_ALIGNMENT) \
    row(D3D12_VIDEO_DECODE_MIN_HISTOGRAM_OFFSET_ALIGNMENT) row(D3D12_VIDEO_DECODE_STATUS_MACROBLOCKS_AFFECTED_UNKNOWN) \
    row(D3D12_VIDEO_ENCODER_AV1_INVALID_DPB_RESOURCE_INDEX) row(D3D12_VIDEO_ENCODER_AV1_MAX_TILE_COLS) row(D3D12_VIDEO_ENCODER_AV1_MAX_TILE_ROWS) \
    row(D3D12_VIDEO_ENCODER_AV1_SUPERRES_DENOM_MIN) row(D3D12_VIDEO_ENCODER_AV1_SUPERRES_NUM) row(D3D12_VIDEO_PROCESS_MAX_FILTERS) \
    row(D3D12_VIDEO_PROCESS_STEREO_VIEWS) row(D3D12_VIEWPORT_AND_SCISSORRECT_MAX_INDEX) row(D3D12_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE) \
    row(D3D12_VIEWPORT_BOUNDS_MAX) row(D3D12_VIEWPORT_BOUNDS_MIN) row(D3D12_VS_INPUT_REGISTER_COMPONENTS) \
    row(D3D12_VS_INPUT_REGISTER_COMPONENT_BIT_COUNT) row(D3D12_VS_INPUT_REGISTER_COUNT) row(D3D12_VS_INPUT_REGISTER_READS_PER_INST) \
    row(D3D12_VS_INPUT_REGISTER_READ_PORTS) row(D3D12_VS_OUTPUT_REGISTER_COMPONENTS) row(D3D12_VS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D12_VS_OUTPUT_REGISTER_COUNT) row(D3D12_WHQL_CONTEXT_COUNT_FOR_RESOURCE_LIMIT) row(D3D12_WHQL_DRAWINDEXED_INDEX_COUNT_2_TO_EXP) \
    row(D3D12_WHQL_DRAW_VERTEX_COUNT_2_TO_EXP) row(D3D12_WORK_GRAPHS_BACKING_MEMORY_ALIGNMENT_IN_BYTES) row(D3D12_WORK_GRAPHS_MAX_NODE_DEPTH) \
    row(D3D_SHADER_REQUIRES_ADVANCED_TEXTURE_OPS) row(D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_DESCRIPTOR_HEAP_RESOURCE) \
    row(D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_GROUP_SHARED) row(D3D_SHADER_REQUIRES_ATOMIC_INT64_ON_TYPED_RESOURCE) \
    row(D3D_SHADER_REQUIRES_BARYCENTRICS) row(D3D_SHADER_REQUIRES_DERIVATIVES_IN_MESH_AND_AMPLIFICATION_SHADERS) \
    row(D3D_SHADER_REQUIRES_INNER_COVERAGE) row(D3D_SHADER_REQUIRES_INT64_OPS) row(D3D_SHADER_REQUIRES_NATIVE_16BIT_OPS) \
    row(D3D_SHADER_REQUIRES_RAYTRACING_TIER_1_1) row(D3D_SHADER_REQUIRES_RESOURCE_DESCRIPTOR_HEAP_INDEXING) row(D3D_SHADER_REQUIRES_ROVS) \
    row(D3D_SHADER_REQUIRES_SAMPLER_DESCRIPTOR_HEAP_INDEXING) row(D3D_SHADER_REQUIRES_SAMPLER_FEEDBACK) \
    row(D3D_SHADER_REQUIRES_SAMPLE_CMP_GRADIENT_OR_BIAS) row(D3D_SHADER_REQUIRES_SHADING_RATE) row(D3D_SHADER_REQUIRES_STENCIL_REF) \
    row(D3D_SHADER_REQUIRES_TYPED_UAV_LOAD_ADDITIONAL_FORMATS) row(D3D_SHADER_REQUIRES_VIEWPORT_AND_RT_ARRAY_INDEX_FROM_ANY_SHADER_FEEDING_RASTERIZER) \
    row(D3D_SHADER_REQUIRES_VIEW_ID) row(D3D_SHADER_REQUIRES_WAVE_MMA) row(D3D_SHADER_REQUIRES_WAVE_OPS) \
    row(D3D_SHADER_REQUIRES_WRITEABLE_MSAA_TEXTURES) row(LUID_DEFINED) \

#endif
