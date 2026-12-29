//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Where each entry of each table of direct3d-12 and each field of each of its structures lies, as its glues have them, by documented names.
//!
//! The crate's own files are compiled again here, so that it ships no list a test alone reads. The C between the glues says where the header has each.

#[expect(dead_code, reason = "the tables alone are read here")]
#[path = "../../abi.rs"]
mod abi;
#[path = "../../data.rs"]
mod data;

#[allow(unused_imports, reason = "the crate may lay out no structure")]
use {abi::*, core::mem::offset_of, data::*};

/// Writes down where each entry of each table lies.
macro_rules! entries {
    ($($table:ident of $interface:ident { $($of:ident::$method:ident is $entry:ident,)* })*) => {
        &[$($((stringify!($interface), concat!(stringify!($of), "::", stringify!($method)), offset_of!($table, $entry)),)*)*]
    };
}

/// Writes down how each structure is laid out.
macro_rules! layouts {
    ($($mirror:ident of $structure:ident { $($field:ident at $($path:ident).+,)* })*) => {
        &[$((stringify!($structure), [size_of::<$mirror>(), align_of::<$mirror>()], &[$((stringify!($field), offset_of!($mirror, $($path).+)),)*]),)*]
    };
}

/// Each entry of each table: the table's interface, the method's documented path, and how many bytes into the table it is.
pub const ENTRIES: &[(&str, &str, usize)] = entries! {
    CommandAllocatorTable of ID3D12CommandAllocator {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12CommandAllocator::Reset is command_allocator_reset,
    }
    CommandListTable of ID3D12CommandList {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12CommandList::GetType is command_list_get_type,
    }
    CommandQueueTable of ID3D12CommandQueue {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12CommandQueue::UpdateTileMappings is command_queue_update_tile_mappings,
        ID3D12CommandQueue::CopyTileMappings is command_queue_copy_tile_mappings,
        ID3D12CommandQueue::ExecuteCommandLists is command_queue_execute_command_lists,
        ID3D12CommandQueue::SetMarker is command_queue_set_marker,
        ID3D12CommandQueue::BeginEvent is command_queue_begin_event,
        ID3D12CommandQueue::EndEvent is command_queue_end_event,
        ID3D12CommandQueue::Signal is command_queue_signal,
        ID3D12CommandQueue::Wait is command_queue_wait,
        ID3D12CommandQueue::GetTimestampFrequency is command_queue_get_timestamp_frequency,
        ID3D12CommandQueue::GetClockCalibration is command_queue_get_clock_calibration,
        ID3D12CommandQueue::GetDesc is command_queue_get_desc,
    }
    DescriptorHeapTable of ID3D12DescriptorHeap {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12DescriptorHeap::GetDesc is descriptor_heap_get_desc,
        ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart is descriptor_heap_get_cpu_descriptor_handle_for_heap_start,
        ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart is descriptor_heap_get_gpu_descriptor_handle_for_heap_start,
    }
    DeviceTable of ID3D12Device {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12Device::GetNodeCount is device_get_node_count,
        ID3D12Device::CreateCommandQueue is device_create_command_queue,
        ID3D12Device::CreateCommandAllocator is device_create_command_allocator,
        ID3D12Device::CreateGraphicsPipelineState is device_create_graphics_pipeline_state,
        ID3D12Device::CreateComputePipelineState is device_create_compute_pipeline_state,
        ID3D12Device::CreateCommandList is device_create_command_list,
        ID3D12Device::CheckFeatureSupport is device_check_feature_support,
        ID3D12Device::CreateDescriptorHeap is device_create_descriptor_heap,
        ID3D12Device::GetDescriptorHandleIncrementSize is device_get_descriptor_handle_increment_size,
        ID3D12Device::CreateRootSignature is device_create_root_signature,
        ID3D12Device::CreateConstantBufferView is device_create_constant_buffer_view,
        ID3D12Device::CreateShaderResourceView is device_create_shader_resource_view,
        ID3D12Device::CreateUnorderedAccessView is device_create_unordered_access_view,
        ID3D12Device::CreateRenderTargetView is device_create_render_target_view,
        ID3D12Device::CreateDepthStencilView is device_create_depth_stencil_view,
        ID3D12Device::CreateSampler is device_create_sampler,
        ID3D12Device::CopyDescriptors is device_copy_descriptors,
        ID3D12Device::CopyDescriptorsSimple is device_copy_descriptors_simple,
        ID3D12Device::GetResourceAllocationInfo is device_get_resource_allocation_info,
        ID3D12Device::GetCustomHeapProperties is device_get_custom_heap_properties,
        ID3D12Device::CreateCommittedResource is device_create_committed_resource,
        ID3D12Device::CreateHeap is device_create_heap,
        ID3D12Device::CreatePlacedResource is device_create_placed_resource,
        ID3D12Device::CreateReservedResource is device_create_reserved_resource,
        ID3D12Device::CreateSharedHandle is device_create_shared_handle,
        ID3D12Device::OpenSharedHandle is device_open_shared_handle,
        ID3D12Device::OpenSharedHandleByName is device_open_shared_handle_by_name,
        ID3D12Device::MakeResident is device_make_resident,
        ID3D12Device::Evict is device_evict,
        ID3D12Device::CreateFence is device_create_fence,
        ID3D12Device::GetDeviceRemovedReason is device_get_device_removed_reason,
        ID3D12Device::GetCopyableFootprints is device_get_copyable_footprints,
        ID3D12Device::CreateQueryHeap is device_create_query_heap,
        ID3D12Device::SetStablePowerState is device_set_stable_power_state,
        ID3D12Device::CreateCommandSignature is device_create_command_signature,
        ID3D12Device::GetResourceTiling is device_get_resource_tiling,
        ID3D12Device::GetAdapterLuid is device_get_adapter_luid,
    }
    DeviceChildTable of ID3D12DeviceChild {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
    }
    FenceTable of ID3D12Fence {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12Fence::GetCompletedValue is fence_get_completed_value,
        ID3D12Fence::SetEventOnCompletion is fence_set_event_on_completion,
        ID3D12Fence::Signal is fence_signal,
    }
    GraphicsCommandListTable of ID3D12GraphicsCommandList {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12CommandList::GetType is command_list_get_type,
        ID3D12GraphicsCommandList::Close is graphics_command_list_close,
        ID3D12GraphicsCommandList::Reset is graphics_command_list_reset,
        ID3D12GraphicsCommandList::ClearState is graphics_command_list_clear_state,
        ID3D12GraphicsCommandList::DrawInstanced is graphics_command_list_draw_instanced,
        ID3D12GraphicsCommandList::DrawIndexedInstanced is graphics_command_list_draw_indexed_instanced,
        ID3D12GraphicsCommandList::Dispatch is graphics_command_list_dispatch,
        ID3D12GraphicsCommandList::CopyBufferRegion is graphics_command_list_copy_buffer_region,
        ID3D12GraphicsCommandList::CopyTextureRegion is graphics_command_list_copy_texture_region,
        ID3D12GraphicsCommandList::CopyResource is graphics_command_list_copy_resource,
        ID3D12GraphicsCommandList::CopyTiles is graphics_command_list_copy_tiles,
        ID3D12GraphicsCommandList::ResolveSubresource is graphics_command_list_resolve_subresource,
        ID3D12GraphicsCommandList::IASetPrimitiveTopology is graphics_command_list_ia_set_primitive_topology,
        ID3D12GraphicsCommandList::RSSetViewports is graphics_command_list_rs_set_viewports,
        ID3D12GraphicsCommandList::RSSetScissorRects is graphics_command_list_rs_set_scissor_rects,
        ID3D12GraphicsCommandList::OMSetBlendFactor is graphics_command_list_om_set_blend_factor,
        ID3D12GraphicsCommandList::OMSetStencilRef is graphics_command_list_om_set_stencil_ref,
        ID3D12GraphicsCommandList::SetPipelineState is graphics_command_list_set_pipeline_state,
        ID3D12GraphicsCommandList::ResourceBarrier is graphics_command_list_resource_barrier,
        ID3D12GraphicsCommandList::ExecuteBundle is graphics_command_list_execute_bundle,
        ID3D12GraphicsCommandList::SetDescriptorHeaps is graphics_command_list_set_descriptor_heaps,
        ID3D12GraphicsCommandList::SetComputeRootSignature is graphics_command_list_set_compute_root_signature,
        ID3D12GraphicsCommandList::SetGraphicsRootSignature is graphics_command_list_set_graphics_root_signature,
        ID3D12GraphicsCommandList::SetComputeRootDescriptorTable is graphics_command_list_set_compute_root_descriptor_table,
        ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable is graphics_command_list_set_graphics_root_descriptor_table,
        ID3D12GraphicsCommandList::SetComputeRoot32BitConstant is graphics_command_list_set_compute_root32_bit_constant,
        ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant is graphics_command_list_set_graphics_root32_bit_constant,
        ID3D12GraphicsCommandList::SetComputeRoot32BitConstants is graphics_command_list_set_compute_root32_bit_constants,
        ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants is graphics_command_list_set_graphics_root32_bit_constants,
        ID3D12GraphicsCommandList::SetComputeRootConstantBufferView is graphics_command_list_set_compute_root_constant_buffer_view,
        ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView is graphics_command_list_set_graphics_root_constant_buffer_view,
        ID3D12GraphicsCommandList::SetComputeRootShaderResourceView is graphics_command_list_set_compute_root_shader_resource_view,
        ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView is graphics_command_list_set_graphics_root_shader_resource_view,
        ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView is graphics_command_list_set_compute_root_unordered_access_view,
        ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView is graphics_command_list_set_graphics_root_unordered_access_view,
        ID3D12GraphicsCommandList::IASetIndexBuffer is graphics_command_list_ia_set_index_buffer,
        ID3D12GraphicsCommandList::IASetVertexBuffers is graphics_command_list_ia_set_vertex_buffers,
        ID3D12GraphicsCommandList::SOSetTargets is graphics_command_list_so_set_targets,
        ID3D12GraphicsCommandList::OMSetRenderTargets is graphics_command_list_om_set_render_targets,
        ID3D12GraphicsCommandList::ClearDepthStencilView is graphics_command_list_clear_depth_stencil_view,
        ID3D12GraphicsCommandList::ClearRenderTargetView is graphics_command_list_clear_render_target_view,
        ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint is graphics_command_list_clear_unordered_access_view_uint,
        ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat is graphics_command_list_clear_unordered_access_view_float,
        ID3D12GraphicsCommandList::DiscardResource is graphics_command_list_discard_resource,
        ID3D12GraphicsCommandList::BeginQuery is graphics_command_list_begin_query,
        ID3D12GraphicsCommandList::EndQuery is graphics_command_list_end_query,
        ID3D12GraphicsCommandList::ResolveQueryData is graphics_command_list_resolve_query_data,
        ID3D12GraphicsCommandList::SetPredication is graphics_command_list_set_predication,
        ID3D12GraphicsCommandList::SetMarker is graphics_command_list_set_marker,
        ID3D12GraphicsCommandList::BeginEvent is graphics_command_list_begin_event,
        ID3D12GraphicsCommandList::EndEvent is graphics_command_list_end_event,
        ID3D12GraphicsCommandList::ExecuteIndirect is graphics_command_list_execute_indirect,
    }
    ObjectTable of ID3D12Object {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
    }
    PageableTable of ID3D12Pageable {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
    }
    PipelineStateTable of ID3D12PipelineState {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12PipelineState::GetCachedBlob is pipeline_state_get_cached_blob,
    }
    QueryHeapTable of ID3D12QueryHeap {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
    }
    ResourceTable of ID3D12Resource {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
        ID3D12Resource::Map is resource_map,
        ID3D12Resource::Unmap is resource_unmap,
        ID3D12Resource::GetDesc is resource_get_desc,
        ID3D12Resource::GetGPUVirtualAddress is resource_get_gpu_virtual_address,
        ID3D12Resource::WriteToSubresource is resource_write_to_subresource,
        ID3D12Resource::ReadFromSubresource is resource_read_from_subresource,
        ID3D12Resource::GetHeapProperties is resource_get_heap_properties,
    }
    RootSignatureTable of ID3D12RootSignature {
        ID3D12Object::GetPrivateData is object_get_private_data,
        ID3D12Object::SetPrivateData is object_set_private_data,
        ID3D12Object::SetPrivateDataInterface is object_set_private_data_interface,
        ID3D12Object::SetName is object_set_name,
        ID3D12DeviceChild::GetDevice is device_child_get_device,
    }
};

/// Each structure: its documented name, its size and alignment, and where each of its fields lies.
pub const LAYOUTS: &[(&str, [usize; 2], &[(&str, usize)])] = layouts! {
    WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout of D3D12_DESCRIPTOR_HEAP_DESC { Type at type_, NumDescriptors at num_descriptors, Flags at flags, NodeMask at node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout of D3D12_COMMAND_QUEUE_DESC { Type at type_, Priority at priority, Flags at flags, NodeMask at node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout of D3D12_SHADER_BYTECODE { pShaderBytecode at shader_bytecode, BytecodeLength at bytecode_length, }
    WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout of D3D12_SO_DECLARATION_ENTRY { Stream at stream, SemanticName at semantic_name, SemanticIndex at semantic_index, StartComponent at start_component, ComponentCount at component_count, OutputSlot at output_slot, }
    WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout of D3D12_STREAM_OUTPUT_DESC { pSODeclaration at so_declaration, NumEntries at num_entries, pBufferStrides at buffer_strides, NumStrides at num_strides, RasterizedStream at rasterized_stream, }
    WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout of D3D12_RENDER_TARGET_BLEND_DESC { BlendEnable at blend_enable, LogicOpEnable at logic_op_enable, SrcBlend at src_blend, DestBlend at dest_blend, BlendOp at blend_op, SrcBlendAlpha at src_blend_alpha, DestBlendAlpha at dest_blend_alpha, BlendOpAlpha at blend_op_alpha, LogicOp at logic_op, RenderTargetWriteMask at render_target_write_mask, }
    WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout of D3D12_BLEND_DESC { AlphaToCoverageEnable at alpha_to_coverage_enable, IndependentBlendEnable at independent_blend_enable, RenderTarget at render_target, }
    WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout of D3D12_RASTERIZER_DESC { FillMode at fill_mode, CullMode at cull_mode, FrontCounterClockwise at front_counter_clockwise, DepthBias at depth_bias, DepthBiasClamp at depth_bias_clamp, SlopeScaledDepthBias at slope_scaled_depth_bias, DepthClipEnable at depth_clip_enable, MultisampleEnable at multisample_enable, AntialiasedLineEnable at antialiased_line_enable, ForcedSampleCount at forced_sample_count, ConservativeRaster at conservative_raster, }
    WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout of D3D12_DEPTH_STENCILOP_DESC { StencilFailOp at stencil_fail_op, StencilDepthFailOp at stencil_depth_fail_op, StencilPassOp at stencil_pass_op, StencilFunc at stencil_func, }
    WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout of D3D12_DEPTH_STENCIL_DESC { DepthEnable at depth_enable, DepthWriteMask at depth_write_mask, DepthFunc at depth_func, StencilEnable at stencil_enable, StencilReadMask at stencil_read_mask, StencilWriteMask at stencil_write_mask, FrontFace at front_face, BackFace at back_face, }
    WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout of D3D12_INPUT_ELEMENT_DESC { SemanticName at semantic_name, SemanticIndex at semantic_index, Format at format, InputSlot at input_slot, AlignedByteOffset at aligned_byte_offset, InputSlotClass at input_slot_class, InstanceDataStepRate at instance_data_step_rate, }
    WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout of D3D12_INPUT_LAYOUT_DESC { pInputElementDescs at input_element_descs, NumElements at num_elements, }
    WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout of DXGI_SAMPLE_DESC { Count at count, Quality at quality, }
    WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout of D3D12_CACHED_PIPELINE_STATE { pCachedBlob at cached_blob, CachedBlobSizeInBytes at cached_blob_size_in_bytes, }
    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout of D3D12_GRAPHICS_PIPELINE_STATE_DESC { pRootSignature at root_signature, VS at vs, PS at ps, DS at ds, HS at hs, GS at gs, StreamOutput at stream_output, BlendState at blend_state, SampleMask at sample_mask, RasterizerState at rasterizer_state, DepthStencilState at depth_stencil_state, InputLayout at input_layout, IBStripCutValue at ib_strip_cut_value, PrimitiveTopologyType at primitive_topology_type, NumRenderTargets at num_render_targets, RTVFormats at rtv_formats, DSVFormat at dsv_format, SampleDesc at sample_desc, NodeMask at node_mask, CachedPSO at cached_pso, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout of D3D12_COMPUTE_PIPELINE_STATE_DESC { pRootSignature at root_signature, CS at cs, NodeMask at node_mask, CachedPSO at cached_pso, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout of D3D12_BUFFER_SRV { FirstElement at first_element, NumElements at num_elements, StructureByteStride at structure_byte_stride, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout of D3D12_TEX1D_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout of D3D12_TEX1D_ARRAY_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, FirstArraySlice at first_array_slice, ArraySize at array_size, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout of D3D12_TEX2D_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, PlaneSlice at plane_slice, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout of D3D12_TEX2D_ARRAY_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, FirstArraySlice at first_array_slice, ArraySize at array_size, PlaneSlice at plane_slice, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout of D3D12_TEX2DMS_SRV { UnusedField_NothingToDefine at unused_field_nothing_to_define, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout of D3D12_TEX2DMS_ARRAY_SRV { FirstArraySlice at first_array_slice, ArraySize at array_size, }
    WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout of D3D12_TEX3D_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout of D3D12_TEXCUBE_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout of D3D12_TEXCUBE_ARRAY_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, First2DArrayFace at first_2d_array_face, NumCubes at num_cubes, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout of D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV { Location at location, }
    WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout of D3D12_SHADER_RESOURCE_VIEW_DESC { Format at format, ViewDimension at view_dimension, Shader4ComponentMapping at shader4_component_mapping, Buffer at anonymous.buffer, Texture1D at anonymous.texture_1d, Texture1DArray at anonymous.texture_1d_array, Texture2D at anonymous.texture_2d, Texture2DArray at anonymous.texture_2d_array, Texture2DMS at anonymous.texture_2dms, Texture2DMSArray at anonymous.texture_2dms_array, Texture3D at anonymous.texture_3d, TextureCube at anonymous.texture_cube, TextureCubeArray at anonymous.texture_cube_array, RaytracingAccelerationStructure at anonymous.raytracing_acceleration_structure, }
    WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout of D3D12_BUFFER_RTV { FirstElement at first_element, NumElements at num_elements, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout of D3D12_TEX1D_RTV { MipSlice at mip_slice, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout of D3D12_TEX1D_ARRAY_RTV { MipSlice at mip_slice, FirstArraySlice at first_array_slice, ArraySize at array_size, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout of D3D12_TEX2D_RTV { MipSlice at mip_slice, PlaneSlice at plane_slice, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout of D3D12_TEX2D_ARRAY_RTV { MipSlice at mip_slice, FirstArraySlice at first_array_slice, ArraySize at array_size, PlaneSlice at plane_slice, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout of D3D12_TEX2DMS_RTV { UnusedField_NothingToDefine at unused_field_nothing_to_define, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout of D3D12_TEX2DMS_ARRAY_RTV { FirstArraySlice at first_array_slice, ArraySize at array_size, }
    WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout of D3D12_TEX3D_RTV { MipSlice at mip_slice, FirstWSlice at first_w_slice, WSize at w_size, }
    WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout of D3D12_RENDER_TARGET_VIEW_DESC { Format at format, ViewDimension at view_dimension, Buffer at anonymous.buffer, Texture1D at anonymous.texture_1d, Texture1DArray at anonymous.texture_1d_array, Texture2D at anonymous.texture_2d, Texture2DArray at anonymous.texture_2d_array, Texture2DMS at anonymous.texture_2dms, Texture2DMSArray at anonymous.texture_2dms_array, Texture3D at anonymous.texture_3d, }
    WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout of D3D12_HEAP_PROPERTIES { Type at type_, CPUPageProperty at cpu_page_property, MemoryPoolPreference at memory_pool_preference, CreationNodeMask at creation_node_mask, VisibleNodeMask at visible_node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout of D3D12_RESOURCE_DESC { Dimension at dimension, Alignment at alignment, Width at width, Height at height, DepthOrArraySize at depth_or_array_size, MipLevels at mip_levels, Format at format, SampleDesc at sample_desc, Layout at layout, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout of D3D12_DEPTH_STENCIL_VALUE { Depth at depth, Stencil at stencil, }
    WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout of D3D12_CLEAR_VALUE { Format at format, Color at anonymous.color, DepthStencil at anonymous.depth_stencil, }
    WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout of D3D12_SUBRESOURCE_FOOTPRINT { Format at format, Width at width, Height at height, Depth at depth, RowPitch at row_pitch, }
    WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout of D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset at offset, Footprint at footprint, }
    WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout of D3D12_QUERY_HEAP_DESC { Type at type_, Count at count, NodeMask at node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout of D3D12_TEXTURE_COPY_LOCATION { pResource at resource, Type at type_, PlacedFootprint at anonymous.placed_footprint, SubresourceIndex at anonymous.subresource_index, }
    WindowsWin32GraphicsDirect3d12D3d12BoxLayout of D3D12_BOX { left at left, top at top, front at front, right at right, bottom at bottom, back at back, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout of D3D12_RESOURCE_TRANSITION_BARRIER { pResource at resource, Subresource at subresource, StateBefore at state_before, StateAfter at state_after, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout of D3D12_RESOURCE_ALIASING_BARRIER { pResourceBefore at resource_before, pResourceAfter at resource_after, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout of D3D12_RESOURCE_UAV_BARRIER { pResource at resource, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout of D3D12_RESOURCE_BARRIER { Type at type_, Flags at flags, Transition at anonymous, Aliasing at anonymous, UAV at anonymous, }
    WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout of D3D12_INDEX_BUFFER_VIEW { BufferLocation at buffer_location, SizeInBytes at size_in_bytes, Format at format, }
    WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout of D3D12_VERTEX_BUFFER_VIEW { BufferLocation at buffer_location, SizeInBytes at size_in_bytes, StrideInBytes at stride_in_bytes, }
    WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout of D3D12_STREAM_OUTPUT_BUFFER_VIEW { BufferLocation at buffer_location, SizeInBytes at size_in_bytes, BufferFilledSizeLocation at buffer_filled_size_location, }
    WindowsWin32FoundationRectLayout of RECT { left at left, top at top, right at right, bottom at bottom, }
    WindowsWin32GraphicsDirect3d12D3d12RangeLayout of D3D12_RANGE { Begin at begin, End at end, }
};
