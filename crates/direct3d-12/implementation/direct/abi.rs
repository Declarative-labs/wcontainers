//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The C tables of this API's interfaces, and its library's exports.

use wcontainers_component_object_model_direct::{Interface, Raw, UnknownTable};

/// `ID3D12CommandAllocator`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct CommandAllocatorTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) command_allocator_reset: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `CommandAllocatorTable` lays out `ID3D12CommandAllocator` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12CommandAllocator"
)]
unsafe impl Interface for CommandAllocatorTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12CommandList`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct CommandListTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) command_list_get_type: unsafe extern "system" fn(Raw) -> i32,
}

// SAFETY: `CommandListTable` lays out `ID3D12CommandList` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12CommandList"
)]
unsafe impl Interface for CommandListTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12CommandQueue`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct CommandQueueTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) command_queue_update_tile_mappings: unsafe extern "system" fn(
        Raw,
        Raw,
        u32,
        *mut u8,
        *mut u8,
        Raw,
        u32,
        *mut u8,
        *mut u8,
        *mut u8,
        i32,
    ),
    pub(crate) command_queue_copy_tile_mappings:
        unsafe extern "system" fn(Raw, Raw, *mut u8, Raw, *mut u8, *mut u8, i32),
    pub(crate) command_queue_execute_command_lists: unsafe extern "system" fn(Raw, u32, *const Raw),
    pub(crate) command_queue_set_marker: unsafe extern "system" fn(Raw, u32, *mut u8, u32),
    pub(crate) command_queue_begin_event: unsafe extern "system" fn(Raw, u32, *mut u8, u32),
    pub(crate) command_queue_end_event: unsafe extern "system" fn(Raw),
    pub(crate) command_queue_signal: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub(crate) command_queue_wait: unsafe extern "system" fn(Raw, Raw, u64) -> i32,
    pub(crate) command_queue_get_timestamp_frequency:
        unsafe extern "system" fn(Raw, *mut u8) -> i32,
    pub(crate) command_queue_get_clock_calibration:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) command_queue_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> *mut u8,
}

// SAFETY: `CommandQueueTable` lays out `ID3D12CommandQueue` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12CommandQueue"
)]
unsafe impl Interface for CommandQueueTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12DescriptorHeap`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DescriptorHeapTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) descriptor_heap_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> *mut u8,
    pub(crate) descriptor_heap_get_cpu_descriptor_handle_for_heap_start:
        unsafe extern "system" fn(Raw, *mut u8) -> *mut u8,
    pub(crate) descriptor_heap_get_gpu_descriptor_handle_for_heap_start:
        unsafe extern "system" fn(Raw, *mut u8) -> *mut u8,
}

// SAFETY: `DescriptorHeapTable` lays out `ID3D12DescriptorHeap` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12DescriptorHeap"
)]
unsafe impl Interface for DescriptorHeapTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12Device`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DeviceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_get_node_count: unsafe extern "system" fn(Raw) -> u32,
    pub(crate) device_create_command_queue:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_command_allocator:
        unsafe extern "system" fn(Raw, i32, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_graphics_pipeline_state:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_compute_pipeline_state:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_command_list:
        unsafe extern "system" fn(Raw, u32, i32, Raw, Raw, *const u8, *mut Raw) -> i32,
    pub(crate) device_check_feature_support:
        unsafe extern "system" fn(Raw, i32, *mut u8, u32) -> i32,
    pub(crate) device_create_descriptor_heap:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_get_descriptor_handle_increment_size:
        unsafe extern "system" fn(Raw, i32) -> u32,
    pub(crate) device_create_root_signature:
        unsafe extern "system" fn(Raw, u32, *const u8, usize, *const u8, *mut Raw) -> i32,
    pub(crate) device_create_constant_buffer_view: unsafe extern "system" fn(Raw, *mut u8, u64),
    pub(crate) device_create_shader_resource_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, u64),
    pub(crate) device_create_unordered_access_view:
        unsafe extern "system" fn(Raw, Raw, Raw, *mut u8, u64),
    pub(crate) device_create_render_target_view:
        unsafe extern "system" fn(Raw, Raw, *const u8, u64),
    pub(crate) device_create_depth_stencil_view: unsafe extern "system" fn(Raw, Raw, *mut u8, u64),
    pub(crate) device_create_sampler: unsafe extern "system" fn(Raw, *mut u8, u64),
    pub(crate) device_copy_descriptors:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8, u32, *mut u8, *mut u8, i32),
    pub(crate) device_copy_descriptors_simple: unsafe extern "system" fn(Raw, u32, u64, u64, i32),
    pub(crate) device_get_resource_allocation_info:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, *mut u8) -> *mut u8,
    pub(crate) device_get_custom_heap_properties:
        unsafe extern "system" fn(Raw, *mut u8, u32, i32) -> *mut u8,
    pub(crate) device_create_committed_resource: unsafe extern "system" fn(
        Raw,
        *const u8,
        i32,
        *const u8,
        i32,
        *const u8,
        *const u8,
        *mut Raw,
    ) -> i32,
    pub(crate) device_create_heap: unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_create_placed_resource:
        unsafe extern "system" fn(Raw, Raw, u64, *mut u8, i32, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_create_reserved_resource:
        unsafe extern "system" fn(Raw, *mut u8, i32, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) device_create_shared_handle:
        unsafe extern "system" fn(Raw, Raw, *mut u8, u32, *const u8, *mut u8) -> i32,
    pub(crate) device_open_shared_handle:
        unsafe extern "system" fn(Raw, usize, *mut u8, *mut u8) -> i32,
    pub(crate) device_open_shared_handle_by_name:
        unsafe extern "system" fn(Raw, *const u8, u32, *mut u8) -> i32,
    pub(crate) device_make_resident: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) device_evict: unsafe extern "system" fn(Raw, u32, *mut u8) -> i32,
    pub(crate) device_create_fence:
        unsafe extern "system" fn(Raw, u64, i32, *const u8, *mut Raw) -> i32,
    pub(crate) device_get_device_removed_reason: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) device_get_copyable_footprints: unsafe extern "system" fn(
        Raw,
        *const u8,
        u32,
        u32,
        u64,
        *mut u8,
        *mut u8,
        *mut u8,
        *mut u8,
    ),
    pub(crate) device_create_query_heap:
        unsafe extern "system" fn(Raw, *const u8, *const u8, *mut Raw) -> i32,
    pub(crate) device_set_stable_power_state: unsafe extern "system" fn(Raw, i32) -> i32,
    pub(crate) device_create_command_signature:
        unsafe extern "system" fn(Raw, *mut u8, Raw, *mut u8, *mut u8) -> i32,
    pub(crate) device_get_resource_tiling:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, *mut u8, *mut u8, u32, *mut u8),
    pub(crate) device_get_adapter_luid: unsafe extern "system" fn(Raw, *mut u8) -> *mut u8,
}

// SAFETY: `DeviceTable` lays out `ID3D12Device` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12Device"
)]
unsafe impl Interface for DeviceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12DeviceChild`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct DeviceChildTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
}

// SAFETY: `DeviceChildTable` lays out `ID3D12DeviceChild` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12DeviceChild"
)]
unsafe impl Interface for DeviceChildTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12Fence`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct FenceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) fence_get_completed_value: unsafe extern "system" fn(Raw) -> u64,
    pub(crate) fence_set_event_on_completion: unsafe extern "system" fn(Raw, u64, usize) -> i32,
    pub(crate) fence_signal: unsafe extern "system" fn(Raw, u64) -> i32,
}

// SAFETY: `FenceTable` lays out `ID3D12Fence` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12Fence"
)]
unsafe impl Interface for FenceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12GraphicsCommandList`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct GraphicsCommandListTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) command_list_get_type: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) graphics_command_list_close: unsafe extern "system" fn(Raw) -> i32,
    pub(crate) graphics_command_list_reset: unsafe extern "system" fn(Raw, Raw, Raw) -> i32,
    pub(crate) graphics_command_list_clear_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) graphics_command_list_draw_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, u32),
    pub(crate) graphics_command_list_draw_indexed_instanced:
        unsafe extern "system" fn(Raw, u32, u32, u32, i32, u32),
    pub(crate) graphics_command_list_dispatch: unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) graphics_command_list_copy_buffer_region:
        unsafe extern "system" fn(Raw, Raw, u64, Raw, u64, u64),
    pub(crate) graphics_command_list_copy_texture_region:
        unsafe extern "system" fn(Raw, *const u8, u32, u32, u32, *const u8, *const u8),
    pub(crate) graphics_command_list_copy_resource: unsafe extern "system" fn(Raw, Raw, Raw),
    pub(crate) graphics_command_list_copy_tiles:
        unsafe extern "system" fn(Raw, Raw, *mut u8, *mut u8, Raw, u64, i32),
    pub(crate) graphics_command_list_resolve_subresource:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u32, i32),
    pub(crate) graphics_command_list_ia_set_primitive_topology: unsafe extern "system" fn(Raw, i32),
    pub(crate) graphics_command_list_rs_set_viewports: unsafe extern "system" fn(Raw, u32, *mut u8),
    pub(crate) graphics_command_list_rs_set_scissor_rects:
        unsafe extern "system" fn(Raw, u32, *mut u8),
    pub(crate) graphics_command_list_om_set_blend_factor: unsafe extern "system" fn(Raw, *mut u8),
    pub(crate) graphics_command_list_om_set_stencil_ref: unsafe extern "system" fn(Raw, u32),
    pub(crate) graphics_command_list_set_pipeline_state: unsafe extern "system" fn(Raw, Raw),
    pub(crate) graphics_command_list_resource_barrier:
        unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) graphics_command_list_execute_bundle: unsafe extern "system" fn(Raw, Raw),
    pub(crate) graphics_command_list_set_descriptor_heaps:
        unsafe extern "system" fn(Raw, u32, *const Raw),
    pub(crate) graphics_command_list_set_compute_root_signature:
        unsafe extern "system" fn(Raw, Raw),
    pub(crate) graphics_command_list_set_graphics_root_signature:
        unsafe extern "system" fn(Raw, Raw),
    pub(crate) graphics_command_list_set_compute_root_descriptor_table:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_graphics_root_descriptor_table:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_compute_root32_bit_constant:
        unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) graphics_command_list_set_graphics_root32_bit_constant:
        unsafe extern "system" fn(Raw, u32, u32, u32),
    pub(crate) graphics_command_list_set_compute_root32_bit_constants:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8, u32),
    pub(crate) graphics_command_list_set_graphics_root32_bit_constants:
        unsafe extern "system" fn(Raw, u32, u32, *mut u8, u32),
    pub(crate) graphics_command_list_set_compute_root_constant_buffer_view:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_graphics_root_constant_buffer_view:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_compute_root_shader_resource_view:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_graphics_root_shader_resource_view:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_compute_root_unordered_access_view:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_set_graphics_root_unordered_access_view:
        unsafe extern "system" fn(Raw, u32, u64),
    pub(crate) graphics_command_list_ia_set_index_buffer: unsafe extern "system" fn(Raw, *const u8),
    pub(crate) graphics_command_list_ia_set_vertex_buffers:
        unsafe extern "system" fn(Raw, u32, u32, *const u8),
    pub(crate) graphics_command_list_so_set_targets:
        unsafe extern "system" fn(Raw, u32, u32, *const u8),
    pub(crate) graphics_command_list_om_set_render_targets:
        unsafe extern "system" fn(Raw, u32, *const u8, i32, *const u8),
    pub(crate) graphics_command_list_clear_depth_stencil_view:
        unsafe extern "system" fn(Raw, u64, i32, f32, u8, u32, *mut u8),
    pub(crate) graphics_command_list_clear_render_target_view:
        unsafe extern "system" fn(Raw, u64, *const u8, u32, *const u8),
    pub(crate) graphics_command_list_clear_unordered_access_view_uint:
        unsafe extern "system" fn(Raw, u64, u64, Raw, *mut u8, u32, *mut u8),
    pub(crate) graphics_command_list_clear_unordered_access_view_float:
        unsafe extern "system" fn(Raw, u64, u64, Raw, *mut u8, u32, *mut u8),
    pub(crate) graphics_command_list_discard_resource: unsafe extern "system" fn(Raw, Raw, *mut u8),
    pub(crate) graphics_command_list_begin_query: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) graphics_command_list_end_query: unsafe extern "system" fn(Raw, Raw, i32, u32),
    pub(crate) graphics_command_list_resolve_query_data:
        unsafe extern "system" fn(Raw, Raw, i32, u32, u32, Raw, u64),
    pub(crate) graphics_command_list_set_predication: unsafe extern "system" fn(Raw, Raw, u64, i32),
    pub(crate) graphics_command_list_set_marker: unsafe extern "system" fn(Raw, u32, *mut u8, u32),
    pub(crate) graphics_command_list_begin_event: unsafe extern "system" fn(Raw, u32, *mut u8, u32),
    pub(crate) graphics_command_list_end_event: unsafe extern "system" fn(Raw),
    pub(crate) graphics_command_list_execute_indirect:
        unsafe extern "system" fn(Raw, Raw, u32, Raw, u64, Raw, u64),
}

// SAFETY: `GraphicsCommandListTable` lays out `ID3D12GraphicsCommandList` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12GraphicsCommandList"
)]
unsafe impl Interface for GraphicsCommandListTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12Object`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct ObjectTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
}

// SAFETY: `ObjectTable` lays out `ID3D12Object` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12Object"
)]
unsafe impl Interface for ObjectTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12Pageable`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct PageableTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
}

// SAFETY: `PageableTable` lays out `ID3D12Pageable` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12Pageable"
)]
unsafe impl Interface for PageableTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12PipelineState`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct PipelineStateTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) pipeline_state_get_cached_blob: unsafe extern "system" fn(Raw, *mut u8) -> i32,
}

// SAFETY: `PipelineStateTable` lays out `ID3D12PipelineState` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12PipelineState"
)]
unsafe impl Interface for PipelineStateTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12QueryHeap`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct QueryHeapTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
}

// SAFETY: `QueryHeapTable` lays out `ID3D12QueryHeap` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12QueryHeap"
)]
unsafe impl Interface for QueryHeapTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12Resource`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct ResourceTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
    pub(crate) resource_map: unsafe extern "system" fn(Raw, u32, *const u8, *mut u8) -> i32,
    pub(crate) resource_unmap: unsafe extern "system" fn(Raw, u32, *const u8),
    pub(crate) resource_get_desc: unsafe extern "system" fn(Raw, *mut u8) -> *mut u8,
    pub(crate) resource_get_gpu_virtual_address: unsafe extern "system" fn(Raw) -> u64,
    pub(crate) resource_write_to_subresource:
        unsafe extern "system" fn(Raw, u32, *mut u8, *mut u8, u32, u32) -> i32,
    pub(crate) resource_read_from_subresource:
        unsafe extern "system" fn(Raw, *mut u8, u32, u32, u32, *mut u8) -> i32,
    pub(crate) resource_get_heap_properties:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
}

// SAFETY: `ResourceTable` lays out `ID3D12Resource` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12Resource"
)]
unsafe impl Interface for ResourceTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// `ID3D12RootSignature`'s table of entry points, in the metadata's order; every entry is a function (none is null).
#[repr(C)]
pub(crate) struct RootSignatureTable {
    pub(crate) unknown: UnknownTable,
    pub(crate) object_get_private_data:
        unsafe extern "system" fn(Raw, *mut u8, *mut u8, *mut u8) -> i32,
    pub(crate) object_set_private_data:
        unsafe extern "system" fn(Raw, *mut u8, u32, *mut u8) -> i32,
    pub(crate) object_set_private_data_interface:
        unsafe extern "system" fn(Raw, *mut u8, Raw) -> i32,
    pub(crate) object_set_name: unsafe extern "system" fn(Raw, *const u8) -> i32,
    pub(crate) device_child_get_device: unsafe extern "system" fn(Raw, *mut u8, *mut u8) -> i32,
}

// SAFETY: `RootSignatureTable` lays out `ID3D12RootSignature` as the metadata orders its methods, after IUnknown's three; its objects
// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.
#[expect(
    unsafe_code,
    reason = "the layout and threads of the table of ID3D12RootSignature"
)]
unsafe impl Interface for RootSignatureTable {
    fn unknown(&self) -> &UnknownTable {
        &self.unknown
    }
}

/// Writes down where each entry of each table lies.
macro_rules! entries {
    ($($table:ident of $interface:literal { $($method:literal is $entry:ident,)* })*) => {
        &[$($(($interface, $method, core::mem::offset_of!($table, $entry)),)*)*]
    };
}

/// Where each entry of each table lies: the table's interface, the method's documented path, and how many bytes into the table it is.
/// The C between the glues (tests/documented) says where the header puts each.
pub const ENTRIES: &[(&str, &str, usize)] = entries! {
    CommandAllocatorTable of "ID3D12CommandAllocator" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12CommandAllocator::Reset" is command_allocator_reset,
    }
    CommandListTable of "ID3D12CommandList" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12CommandList::GetType" is command_list_get_type,
    }
    CommandQueueTable of "ID3D12CommandQueue" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12CommandQueue::UpdateTileMappings" is command_queue_update_tile_mappings,
        "ID3D12CommandQueue::CopyTileMappings" is command_queue_copy_tile_mappings,
        "ID3D12CommandQueue::ExecuteCommandLists" is command_queue_execute_command_lists,
        "ID3D12CommandQueue::SetMarker" is command_queue_set_marker,
        "ID3D12CommandQueue::BeginEvent" is command_queue_begin_event,
        "ID3D12CommandQueue::EndEvent" is command_queue_end_event,
        "ID3D12CommandQueue::Signal" is command_queue_signal,
        "ID3D12CommandQueue::Wait" is command_queue_wait,
        "ID3D12CommandQueue::GetTimestampFrequency" is command_queue_get_timestamp_frequency,
        "ID3D12CommandQueue::GetClockCalibration" is command_queue_get_clock_calibration,
        "ID3D12CommandQueue::GetDesc" is command_queue_get_desc,
    }
    DescriptorHeapTable of "ID3D12DescriptorHeap" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12DescriptorHeap::GetDesc" is descriptor_heap_get_desc,
        "ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart" is descriptor_heap_get_cpu_descriptor_handle_for_heap_start,
        "ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart" is descriptor_heap_get_gpu_descriptor_handle_for_heap_start,
    }
    DeviceTable of "ID3D12Device" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12Device::GetNodeCount" is device_get_node_count,
        "ID3D12Device::CreateCommandQueue" is device_create_command_queue,
        "ID3D12Device::CreateCommandAllocator" is device_create_command_allocator,
        "ID3D12Device::CreateGraphicsPipelineState" is device_create_graphics_pipeline_state,
        "ID3D12Device::CreateComputePipelineState" is device_create_compute_pipeline_state,
        "ID3D12Device::CreateCommandList" is device_create_command_list,
        "ID3D12Device::CheckFeatureSupport" is device_check_feature_support,
        "ID3D12Device::CreateDescriptorHeap" is device_create_descriptor_heap,
        "ID3D12Device::GetDescriptorHandleIncrementSize" is device_get_descriptor_handle_increment_size,
        "ID3D12Device::CreateRootSignature" is device_create_root_signature,
        "ID3D12Device::CreateConstantBufferView" is device_create_constant_buffer_view,
        "ID3D12Device::CreateShaderResourceView" is device_create_shader_resource_view,
        "ID3D12Device::CreateUnorderedAccessView" is device_create_unordered_access_view,
        "ID3D12Device::CreateRenderTargetView" is device_create_render_target_view,
        "ID3D12Device::CreateDepthStencilView" is device_create_depth_stencil_view,
        "ID3D12Device::CreateSampler" is device_create_sampler,
        "ID3D12Device::CopyDescriptors" is device_copy_descriptors,
        "ID3D12Device::CopyDescriptorsSimple" is device_copy_descriptors_simple,
        "ID3D12Device::GetResourceAllocationInfo" is device_get_resource_allocation_info,
        "ID3D12Device::GetCustomHeapProperties" is device_get_custom_heap_properties,
        "ID3D12Device::CreateCommittedResource" is device_create_committed_resource,
        "ID3D12Device::CreateHeap" is device_create_heap,
        "ID3D12Device::CreatePlacedResource" is device_create_placed_resource,
        "ID3D12Device::CreateReservedResource" is device_create_reserved_resource,
        "ID3D12Device::CreateSharedHandle" is device_create_shared_handle,
        "ID3D12Device::OpenSharedHandle" is device_open_shared_handle,
        "ID3D12Device::OpenSharedHandleByName" is device_open_shared_handle_by_name,
        "ID3D12Device::MakeResident" is device_make_resident,
        "ID3D12Device::Evict" is device_evict,
        "ID3D12Device::CreateFence" is device_create_fence,
        "ID3D12Device::GetDeviceRemovedReason" is device_get_device_removed_reason,
        "ID3D12Device::GetCopyableFootprints" is device_get_copyable_footprints,
        "ID3D12Device::CreateQueryHeap" is device_create_query_heap,
        "ID3D12Device::SetStablePowerState" is device_set_stable_power_state,
        "ID3D12Device::CreateCommandSignature" is device_create_command_signature,
        "ID3D12Device::GetResourceTiling" is device_get_resource_tiling,
        "ID3D12Device::GetAdapterLuid" is device_get_adapter_luid,
    }
    DeviceChildTable of "ID3D12DeviceChild" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
    }
    FenceTable of "ID3D12Fence" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12Fence::GetCompletedValue" is fence_get_completed_value,
        "ID3D12Fence::SetEventOnCompletion" is fence_set_event_on_completion,
        "ID3D12Fence::Signal" is fence_signal,
    }
    GraphicsCommandListTable of "ID3D12GraphicsCommandList" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12CommandList::GetType" is command_list_get_type,
        "ID3D12GraphicsCommandList::Close" is graphics_command_list_close,
        "ID3D12GraphicsCommandList::Reset" is graphics_command_list_reset,
        "ID3D12GraphicsCommandList::ClearState" is graphics_command_list_clear_state,
        "ID3D12GraphicsCommandList::DrawInstanced" is graphics_command_list_draw_instanced,
        "ID3D12GraphicsCommandList::DrawIndexedInstanced" is graphics_command_list_draw_indexed_instanced,
        "ID3D12GraphicsCommandList::Dispatch" is graphics_command_list_dispatch,
        "ID3D12GraphicsCommandList::CopyBufferRegion" is graphics_command_list_copy_buffer_region,
        "ID3D12GraphicsCommandList::CopyTextureRegion" is graphics_command_list_copy_texture_region,
        "ID3D12GraphicsCommandList::CopyResource" is graphics_command_list_copy_resource,
        "ID3D12GraphicsCommandList::CopyTiles" is graphics_command_list_copy_tiles,
        "ID3D12GraphicsCommandList::ResolveSubresource" is graphics_command_list_resolve_subresource,
        "ID3D12GraphicsCommandList::IASetPrimitiveTopology" is graphics_command_list_ia_set_primitive_topology,
        "ID3D12GraphicsCommandList::RSSetViewports" is graphics_command_list_rs_set_viewports,
        "ID3D12GraphicsCommandList::RSSetScissorRects" is graphics_command_list_rs_set_scissor_rects,
        "ID3D12GraphicsCommandList::OMSetBlendFactor" is graphics_command_list_om_set_blend_factor,
        "ID3D12GraphicsCommandList::OMSetStencilRef" is graphics_command_list_om_set_stencil_ref,
        "ID3D12GraphicsCommandList::SetPipelineState" is graphics_command_list_set_pipeline_state,
        "ID3D12GraphicsCommandList::ResourceBarrier" is graphics_command_list_resource_barrier,
        "ID3D12GraphicsCommandList::ExecuteBundle" is graphics_command_list_execute_bundle,
        "ID3D12GraphicsCommandList::SetDescriptorHeaps" is graphics_command_list_set_descriptor_heaps,
        "ID3D12GraphicsCommandList::SetComputeRootSignature" is graphics_command_list_set_compute_root_signature,
        "ID3D12GraphicsCommandList::SetGraphicsRootSignature" is graphics_command_list_set_graphics_root_signature,
        "ID3D12GraphicsCommandList::SetComputeRootDescriptorTable" is graphics_command_list_set_compute_root_descriptor_table,
        "ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable" is graphics_command_list_set_graphics_root_descriptor_table,
        "ID3D12GraphicsCommandList::SetComputeRoot32BitConstant" is graphics_command_list_set_compute_root32_bit_constant,
        "ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant" is graphics_command_list_set_graphics_root32_bit_constant,
        "ID3D12GraphicsCommandList::SetComputeRoot32BitConstants" is graphics_command_list_set_compute_root32_bit_constants,
        "ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants" is graphics_command_list_set_graphics_root32_bit_constants,
        "ID3D12GraphicsCommandList::SetComputeRootConstantBufferView" is graphics_command_list_set_compute_root_constant_buffer_view,
        "ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView" is graphics_command_list_set_graphics_root_constant_buffer_view,
        "ID3D12GraphicsCommandList::SetComputeRootShaderResourceView" is graphics_command_list_set_compute_root_shader_resource_view,
        "ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView" is graphics_command_list_set_graphics_root_shader_resource_view,
        "ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView" is graphics_command_list_set_compute_root_unordered_access_view,
        "ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView" is graphics_command_list_set_graphics_root_unordered_access_view,
        "ID3D12GraphicsCommandList::IASetIndexBuffer" is graphics_command_list_ia_set_index_buffer,
        "ID3D12GraphicsCommandList::IASetVertexBuffers" is graphics_command_list_ia_set_vertex_buffers,
        "ID3D12GraphicsCommandList::SOSetTargets" is graphics_command_list_so_set_targets,
        "ID3D12GraphicsCommandList::OMSetRenderTargets" is graphics_command_list_om_set_render_targets,
        "ID3D12GraphicsCommandList::ClearDepthStencilView" is graphics_command_list_clear_depth_stencil_view,
        "ID3D12GraphicsCommandList::ClearRenderTargetView" is graphics_command_list_clear_render_target_view,
        "ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint" is graphics_command_list_clear_unordered_access_view_uint,
        "ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat" is graphics_command_list_clear_unordered_access_view_float,
        "ID3D12GraphicsCommandList::DiscardResource" is graphics_command_list_discard_resource,
        "ID3D12GraphicsCommandList::BeginQuery" is graphics_command_list_begin_query,
        "ID3D12GraphicsCommandList::EndQuery" is graphics_command_list_end_query,
        "ID3D12GraphicsCommandList::ResolveQueryData" is graphics_command_list_resolve_query_data,
        "ID3D12GraphicsCommandList::SetPredication" is graphics_command_list_set_predication,
        "ID3D12GraphicsCommandList::SetMarker" is graphics_command_list_set_marker,
        "ID3D12GraphicsCommandList::BeginEvent" is graphics_command_list_begin_event,
        "ID3D12GraphicsCommandList::EndEvent" is graphics_command_list_end_event,
        "ID3D12GraphicsCommandList::ExecuteIndirect" is graphics_command_list_execute_indirect,
    }
    ObjectTable of "ID3D12Object" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
    }
    PageableTable of "ID3D12Pageable" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
    }
    PipelineStateTable of "ID3D12PipelineState" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12PipelineState::GetCachedBlob" is pipeline_state_get_cached_blob,
    }
    QueryHeapTable of "ID3D12QueryHeap" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
    }
    ResourceTable of "ID3D12Resource" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
        "ID3D12Resource::Map" is resource_map,
        "ID3D12Resource::Unmap" is resource_unmap,
        "ID3D12Resource::GetDesc" is resource_get_desc,
        "ID3D12Resource::GetGPUVirtualAddress" is resource_get_gpu_virtual_address,
        "ID3D12Resource::WriteToSubresource" is resource_write_to_subresource,
        "ID3D12Resource::ReadFromSubresource" is resource_read_from_subresource,
        "ID3D12Resource::GetHeapProperties" is resource_get_heap_properties,
    }
    RootSignatureTable of "ID3D12RootSignature" {
        "ID3D12Object::GetPrivateData" is object_get_private_data,
        "ID3D12Object::SetPrivateData" is object_set_private_data,
        "ID3D12Object::SetPrivateDataInterface" is object_set_private_data_interface,
        "ID3D12Object::SetName" is object_set_name,
        "ID3D12DeviceChild::GetDevice" is device_child_get_device,
    }
};

/// The library's exports, as C calls them.
#[derive(Clone, Copy)]
pub struct Library {
    pub d_3d12_create_device: unsafe extern "system" fn(Raw, i32, *const u8, *mut Raw) -> i32,
}
